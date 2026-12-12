//! Native CPU rasterization and presentation. This module has no GPU types or initialization path.

use crate::gfx::View;
use sprig_document::{Cmd, DisplayList, GlyphSource, Image, ListChange};
use sprig_paint::cpu;
use sprig_style::values::Color;
use std::{num::NonZeroU32, ops::Range, sync::Arc};
use winit::window::Window;

pub(crate) struct Software {
    surface: softbuffer::Surface<Arc<Window>, Arc<Window>>,
    _context: softbuffer::Context<Arc<Window>>,
    window: Arc<Window>,
    size: (u32, u32),
    scene: Scene,
    #[cfg(feature = "inspector")]
    inspector: Option<Overlay>,
}

/// Retain raster caches and collect damage until presentation, including several queued deltas.
pub(super) struct Scene {
    renderer: cpu::Renderer,
    full: bool,
    ranges: Vec<Range<usize>>,
}

impl Scene {
    fn new(opaque: bool) -> Self {
        let mut renderer = cpu::Renderer::new();
        if opaque {
            renderer.set_backdrop(Color::WHITE);
        }
        Self {
            renderer,
            full: true,
            ranges: Vec::new(),
        }
    }

    fn prepare(&mut self, change: ListChange<'_>) -> Result<(), String> {
        match change {
            ListChange::Time(_) => {}
            ListChange::Full(list) | ListChange::Splice(list, _) => {
                validate(&list.cmds)?;
                self.full = true;
                self.ranges.clear();
            }
            ListChange::Patch(list, ranges) => {
                for range in ranges {
                    validate(&list.cmds[range.clone()])?;
                }
                if !self.full {
                    self.ranges.extend_from_slice(ranges);
                }
            }
        }
        Ok(())
    }

    fn draw(&mut self, list: &DisplayList, glyphs: &mut dyn GlyphSource, view: View) -> &Image {
        self.renderer.set_view(view.0, view.1);
        let changes = (!self.full).then_some(self.ranges.as_slice());
        self.renderer.render(list, glyphs, changes);
        self.full = false;
        self.ranges.clear();
        self.renderer.image()
    }
}

fn validate(commands: &[Cmd]) -> Result<(), String> {
    for cmd in commands {
        match cmd {
            Cmd::Host { node, .. } => {
                return Err(format!(
                    "software rendering cannot draw canvas node {node:?}: supply CPU content as an image"
                ));
            }
            Cmd::Image { image, .. } if !image.has_cpu_pixels() => {
                return Err(format!(
                    "software rendering cannot draw external texture {:?} without a CPU reference image",
                    image.texture_key()
                ));
            }
            _ => {}
        }
    }
    Ok(())
}

#[cfg(feature = "inspector")]
struct Overlay {
    mirror: sprig_document::Mirror,
    scene: Scene,
}

impl Software {
    pub(crate) fn open(window: Arc<Window>) -> Result<Self, String> {
        let context = softbuffer::Context::new(window.clone()).map_err(|e| format!("software display: {e}"))?;
        let surface =
            softbuffer::Surface::new(&context, window.clone()).map_err(|e| format!("software surface: {e}"))?;
        Ok(Self {
            surface,
            _context: context,
            window,
            size: (0, 0),
            scene: Scene::new(true),
            #[cfg(feature = "inspector")]
            inspector: None,
        })
    }

    pub(crate) fn forget(&mut self) {
        self.scene = Scene::new(true);
    }

    pub(crate) fn prepare(&mut self, change: ListChange<'_>) -> Result<(), String> {
        self.scene.prepare(change)
    }

    #[cfg(feature = "inspector")]
    pub(crate) fn prepare_inspector(&mut self, frame: &crate::inspector::InspectorFrame) -> Result<(), String> {
        if !frame.visible {
            self.inspector = None;
            return Ok(());
        }
        if frame.fresh || self.inspector.is_none() {
            self.inspector = Some(Overlay {
                mirror: sprig_document::Mirror::new(),
                scene: Scene::new(false),
            });
        }
        let overlay = self.inspector.as_mut().unwrap();
        overlay.mirror.apply(&frame.delta);
        let list = &overlay.mirror.list;
        let delta = &frame.delta;
        overlay.scene.prepare(if delta.is_full() {
            ListChange::Full(list)
        } else if let Some(edit) = delta.splice() {
            ListChange::Splice(list, edit)
        } else {
            ListChange::Patch(list, delta.ranges())
        })
    }

    pub(crate) fn present(
        &mut self,
        list: &DisplayList,
        glyphs: &mut dyn GlyphSource,
        view: View,
    ) -> Result<(), String> {
        let size = (view.0.0.max(1), view.0.1.max(1));
        if self.size != size {
            self.surface
                .resize(NonZeroU32::new(size.0).unwrap(), NonZeroU32::new(size.1).unwrap())
                .map_err(|e| format!("software resize: {e}"))?;
            self.size = size;
        }
        let image = self.scene.draw(list, glyphs, (size, view.1));
        let mut buffer = self.surface.buffer_mut().map_err(|e| format!("software buffer: {e}"))?;
        for (dest, rgba) in buffer.iter_mut().zip(image.pixels.as_chunks::<4>().0) {
            *dest = (u32::from(rgba[0]) << 16) | (u32::from(rgba[1]) << 8) | u32::from(rgba[2]);
        }
        #[cfg(feature = "inspector")]
        if let Some(overlay) = &mut self.inspector {
            let image = overlay
                .scene
                .draw(&overlay.mirror.list, &mut overlay.mirror.glyphs, (size, (0.0, 0.0)));
            composite(&mut buffer, image);
        }
        self.window.pre_present_notify();
        buffer.present().map_err(|e| format!("software present: {e}"))
    }
}

#[cfg(feature = "inspector")]
fn composite(target: &mut [u32], overlay: &Image) {
    for (dest, rgba) in target.iter_mut().zip(overlay.pixels.as_chunks::<4>().0) {
        let alpha = u32::from(rgba[3]);
        let channel =
            |k: usize, shift: u32| (u32::from(rgba[k]) * alpha + ((*dest >> shift) & 255) * (255 - alpha) + 127) / 255;
        *dest = (channel(0, 16) << 16) | (channel(1, 8) << 8) | channel(2, 0);
    }
}

#[cfg(test)]
mod tests;
