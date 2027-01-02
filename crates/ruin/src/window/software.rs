//! Native CPU rasterization and presentation. This module has no GPU types or initialization path: after a GPU was lost,
//! its pixels may go to the window another way ([`Surface::Copied`]).

use crate::document::{Cmd, DisplayList, GlyphSource, Image, ListChange};
use crate::paint::cpu;
use crate::paint::vision::ColorVision;
use crate::style::values::Color;
use crate::window::gfx::View;
use std::{num::NonZeroU32, ops::Range, sync::Arc};
use winit::raw_window_handle::{HasDisplayHandle, RawDisplayHandle};
use winit::window::Window;

/// What a window's CPU pixels are presented to.
pub(crate) enum Surface {
    Window(softbuffer::Surface<Arc<Window>, Arc<Window>>),
    /// For a window that a GPU drew in before it was lost, where that needs it.
    #[cfg(feature = "window")]
    Copied(Box<crate::window::recover::Copied>),
}

/// A surface for `window`, made on the window's thread.
pub(crate) fn surface(window: &Arc<Window>) -> Result<Surface, String> {
    let context = softbuffer::Context::new(window.clone()).map_err(|e| format!("software display: {e}"))?;
    let surface = softbuffer::Surface::new(&context, window.clone()).map_err(|e| format!("software surface: {e}"))?;
    Ok(Surface::Window(surface))
}

impl Surface {
    /// Sizes it, neither side 0.
    fn resize(&mut self, size: (u32, u32)) -> Result<(), String> {
        match self {
            Surface::Window(surface) => surface
                .resize(NonZeroU32::new(size.0).unwrap(), NonZeroU32::new(size.1).unwrap())
                .map_err(|e| format!("software resize: {e}")),
            #[cfg(feature = "window")]
            Surface::Copied(copied) => copied.resize(size),
        }
    }

    /// Shows what `fill` draws in `window`: a pixel each, 0RGB, rows top to bottom. Not if it's too `late` for it by
    /// then, and it returns whether it did.
    fn draw(
        &mut self,
        window: &Window,
        fill: impl FnOnce(&mut [u32]),
        late: impl Fn() -> bool,
    ) -> Result<bool, String> {
        match self {
            Surface::Window(surface) => {
                let mut buffer = surface.buffer_mut().map_err(|e| format!("software buffer: {e}"))?;
                fill(&mut buffer);
                if late() {
                    return Ok(false);
                }
                window.pre_present_notify();
                buffer.present().map_err(|e| format!("software present: {e}"))?;
                // On X11 the picture waits in softbuffer's connection until something else is asked of the server, which
                // a page at rest may not do for hours: taking the next buffer waits for this one to arrive.
                let x11 = window
                    .display_handle()
                    .is_ok_and(|d| matches!(d.as_raw(), RawDisplayHandle::Xlib(_) | RawDisplayHandle::Xcb(_)));
                if x11 {
                    surface.buffer_mut().map_err(|e| format!("software buffer: {e}"))?;
                }
                Ok(true)
            }
            #[cfg(feature = "window")]
            Surface::Copied(copied) => copied.draw(window, fill).map(|()| true),
        }
    }
}

pub(crate) struct Software {
    /// None while the system has taken the window's surface back ([`Software::suspend`]).
    surface: Option<Surface>,
    window: Arc<Window>,
    size: (u32, u32),
    layers: Layers,
}

/// What's drawn, whatever it's presented to: the page, with the perf overlay and the inspector over it.
pub(super) struct Layers {
    scene: Scene,
    canvases: Option<crate::window::SharedCanvases>,
    /// Whether it draws in place of a GPU that was lost: what only a GPU can draw is left out, not refused.
    stands_in: bool,
    /// How the page's colors are seen, under what's over it.
    vision: Option<ColorVision>,
    perf: Option<Overlay>,
    #[cfg(feature = "inspector")]
    inspector: Option<Overlay>,
}

/// Retain raster caches and collect damage until presentation, including several queued deltas.
pub(super) struct Scene {
    renderer: cpu::Renderer,
    full: bool,
    ranges: Vec<Range<usize>>,
    opaque: bool,
    /// What draws the canvases, and whether the list has any: a list with canvases is drawn whole each frame,
    /// into `hosted`, as the canvases' drawing may change any frame.
    canvases: Option<crate::window::SharedCanvases>,
    hosts: bool,
    /// Whether a canvas nothing here draws is left out, rather than refused.
    pub(super) skips_canvases: bool,
    /// The same for an app's texture without CPU pixels.
    pub(super) skips_textures: bool,
    hosted: Image,
}

impl Scene {
    pub(super) fn new(opaque: bool, canvases: Option<crate::window::SharedCanvases>) -> Self {
        let mut renderer = cpu::Renderer::new();
        if opaque {
            renderer.set_backdrop(Color::WHITE);
        }
        Self {
            renderer,
            full: true,
            ranges: Vec::new(),
            opaque,
            canvases,
            hosts: false,
            skips_canvases: false,
            skips_textures: false,
            hosted: Image::default(),
        }
    }

    pub(super) fn prepare(&mut self, change: ListChange<'_>) -> Result<(), String> {
        let may = (self.canvases.is_some() || self.skips_canvases, self.skips_textures);
        match change {
            ListChange::Time(_) => {}
            ListChange::Full(list) | ListChange::Splice(list, _) => {
                self.hosts = validate(&list.cmds, may)?;
                self.full = true;
                self.ranges.clear();
            }
            ListChange::Patch(list, ranges) => {
                for range in ranges {
                    self.hosts |= validate(&list.cmds[range.clone()], may)?;
                }
                if !self.full {
                    self.ranges.extend_from_slice(ranges);
                }
            }
        }
        Ok(())
    }

    /// Whether canvases are drawn with the page, whole, into `hosted`.
    fn hosting(&self) -> bool {
        self.hosts && self.canvases.is_some()
    }

    pub(super) fn draw(&mut self, list: &DisplayList, glyphs: &mut dyn GlyphSource, view: View, scale: f32) -> &Image {
        if self.hosting()
            && let Some(canvases) = &self.canvases
        {
            let mut image = cpu::render_with(list, glyphs, &mut |slot| canvases.0.paint(slot, list.time, scale));
            if self.opaque {
                image.over(Color::WHITE);
            }
            crop(&image, view, &mut self.hosted);
            self.full = true;
            return &self.hosted;
        }
        self.renderer.set_view(view.0, view.1);
        let changes = (!self.full).then_some(self.ranges.as_slice());
        self.renderer.render(list, glyphs, changes);
        self.full = false;
        self.ranges.clear();
        self.renderer.image()
    }
}

/// Whether `commands` can be drawn here, and whether there's a canvas among them: there may be only when
/// something draws them (`hosted`), and textures without CPU pixels only when `textures` are left out.
fn validate(commands: &[Cmd], (hosted, textures): (bool, bool)) -> Result<bool, String> {
    let mut hosts = false;
    for cmd in commands {
        match cmd {
            Cmd::Host { .. } if hosted => hosts = true,
            Cmd::Host { node, .. } => {
                return Err(format!(
                    "software rendering cannot draw canvas node {node:?}: supply CPU content as an image"
                ));
            }
            Cmd::Image { image, .. } if !textures && !image.has_cpu_pixels() => {
                return Err(format!(
                    "software rendering cannot draw external texture {:?} without a CPU reference image",
                    image.texture_key()
                ));
            }
            _ => {}
        }
    }
    Ok(hosts)
}

/// The part of `page` the window shows at `view`, into `out`: what's past the page's edge is transparent.
fn crop(page: &Image, view: View, out: &mut Image) {
    let ((w, h), origin) = view;
    let (x0, y0) = (origin.0.round() as i64, origin.1.round() as i64);
    out.width = w;
    out.height = h;
    out.pixels.clear();
    out.pixels.resize((w * h * 4) as usize, 0);
    for row in 0..i64::from(h) {
        let y = y0 + row;
        if y < 0 || y >= i64::from(page.height) {
            continue;
        }
        let from = x0.max(0);
        let to = (x0 + i64::from(w)).min(i64::from(page.width));
        if from >= to {
            continue;
        }
        let src = ((y * i64::from(page.width) + from) * 4) as usize;
        let dst = ((row * i64::from(w) + from - x0) * 4) as usize;
        let len = ((to - from) * 4) as usize;
        out.pixels[dst..dst + len].copy_from_slice(&page.pixels[src..src + len]);
    }
}

/// An overlay's document over the page: its display list as the page's thread sent it, and its scene.
struct Overlay {
    mirror: crate::document::Mirror,
    scene: Scene,
}

impl Overlay {
    /// Takes in the overlay's part of a frame: `delta`, and whether it's shown and a new document.
    fn prepare(
        slot: &mut Option<Overlay>,
        (delta, visible, fresh): (&crate::document::FrameDelta, bool, bool),
    ) -> Result<(), String> {
        if !visible {
            *slot = None;
            return Ok(());
        }
        if fresh || slot.is_none() {
            *slot = Some(Overlay {
                mirror: crate::document::Mirror::new(),
                scene: Scene::new(false, None),
            });
        }
        let overlay = slot.as_mut().expect("just made");
        overlay.mirror.apply(delta);
        overlay.scene.prepare(change_of(&overlay.mirror.list, delta))
    }

    /// Draws it over `buffer`, `size` device pixels.
    fn draw(&mut self, buffer: &mut [u32], size: (u32, u32)) {
        let image = self
            .scene
            .draw(&self.mirror.list, &mut self.mirror.glyphs, (size, (0.0, 0.0)), 1.0);
        composite(buffer, image);
    }
}

/// The change to `list` that `delta`, which was just applied to it, made.
pub(super) fn change_of<'a>(list: &'a DisplayList, delta: &'a crate::document::FrameDelta) -> ListChange<'a> {
    if delta.is_full() {
        ListChange::Full(list)
    } else if let Some(edit) = delta.splice() {
        ListChange::Splice(list, edit)
    } else {
        ListChange::Patch(list, delta.ranges())
    }
}

impl Layers {
    pub(super) fn new(options: &crate::window::Options) -> Layers {
        Layers {
            scene: Scene::new(true, options.canvases.clone()),
            canvases: options.canvases.clone(),
            stands_in: false,
            vision: options.color_vision,
            perf: None,
            #[cfg(feature = "inspector")]
            inspector: None,
        }
    }

    /// Those in place of a GPU that was lost, with the overlays it had.
    #[cfg(feature = "window")]
    fn stand_in(canvases: Option<crate::window::SharedCanvases>, overlays: Overlays) -> Layers {
        let overlay = |mirror: Option<crate::document::Mirror>| {
            mirror.map(|mirror| Overlay {
                mirror,
                scene: Scene::new(false, None),
            })
        };
        Layers {
            scene: stand_in_scene(canvases.clone()),
            canvases,
            stands_in: true,
            vision: None,
            perf: overlay(overlays.perf),
            #[cfg(feature = "inspector")]
            inspector: overlay(overlays.inspector),
        }
    }

    #[cfg(feature = "window")]
    fn take_overlays(&mut self) -> Overlays {
        Overlays {
            perf: self.perf.take().map(|o| o.mirror),
            #[cfg(feature = "inspector")]
            inspector: self.inspector.take().map(|o| o.mirror),
        }
    }

    /// The page was read again: its glyphs are another text engine's.
    pub(super) fn forget(&mut self) {
        self.scene = if self.stands_in {
            stand_in_scene(self.canvases.clone())
        } else {
            Scene::new(true, self.canvases.clone())
        };
    }

    pub(super) fn prepare(&mut self, change: ListChange<'_>) -> Result<(), String> {
        self.scene.prepare(change)
    }

    pub(super) fn prepare_perf(&mut self, frame: &crate::window::overlay::OverlayFrame) -> Result<(), String> {
        Overlay::prepare(&mut self.perf, (&frame.delta, frame.visible, frame.fresh))
    }

    #[cfg(feature = "inspector")]
    pub(super) fn prepare_inspector(&mut self, frame: &crate::window::inspector::InspectorFrame) -> Result<(), String> {
        Overlay::prepare(&mut self.inspector, (&frame.delta, frame.visible, frame.fresh))
    }

    /// Draws the page alone.
    pub(super) fn draw(&mut self, list: &DisplayList, glyphs: &mut dyn GlyphSource, view: View, scale: f32) -> &Image {
        self.scene.draw(list, glyphs, view, scale)
    }

    /// Draws what's over the page into `buffer`, `size` device pixels, which has the page, once that has the colors it's
    /// to be seen in.
    pub(super) fn cover(&mut self, buffer: &mut [u32], size: (u32, u32)) {
        if let Some(vision) = self.vision {
            vision.show_buffer(buffer);
        }
        if let Some(perf) = &mut self.perf {
            perf.draw(buffer, size);
        }
        #[cfg(feature = "inspector")]
        if let Some(inspector) = &mut self.inspector {
            inspector.draw(buffer, size);
        }
    }
}

/// For a host that keeps the picture and presents parts of it.
#[cfg(all(feature = "linux-console-kms", target_os = "linux"))]
impl Layers {
    /// Whether there's something over the page, or its colors change.
    pub(super) fn covered(&self) -> bool {
        #[cfg(feature = "inspector")]
        let inspector = self.inspector.is_some();
        #[cfg(not(feature = "inspector"))]
        let inspector = false;
        inspector || self.perf.is_some() || self.vision.is_some()
    }

    /// The page as it was last drawn.
    pub(super) fn picture(&self) -> &Image {
        match self.scene.hosting() {
            true => &self.scene.hosted,
            false => self.scene.renderer.image(),
        }
    }

    /// The parts of it the last drawing changed.
    pub(super) fn redrawn(&self) -> Vec<(u32, u32, u32, u32)> {
        match self.scene.hosting() {
            true => vec![(0, 0, self.scene.hosted.width, self.scene.hosted.height)],
            false => self.scene.renderer.redrawn().collect(),
        }
    }
}

impl Software {
    pub(crate) fn open(window: Arc<Window>, options: &crate::window::Options) -> Result<Self, String> {
        Ok(Self {
            surface: Some(surface(&window)?),
            window,
            size: (0, 0),
            layers: Layers::new(options),
        })
    }

    /// What draws in `window` in place of a GPU that was lost, over it the overlays the GPU had, once it's given a
    /// surface ([`Software::resume`]).
    #[cfg(feature = "window")]
    pub(crate) fn stand_in(
        window: Arc<Window>,
        canvases: Option<crate::window::SharedCanvases>,
        overlays: Overlays,
    ) -> Self {
        Self {
            surface: None,
            window,
            size: (0, 0),
            layers: Layers::stand_in(canvases, overlays),
        }
    }

    /// Whether it has a surface to draw on: not while the system has the window's, nor before it's given one.
    #[cfg(feature = "window")]
    pub(crate) fn has_surface(&self) -> bool {
        self.surface.is_some()
    }

    /// Its overlays, for a GPU that draws from here on.
    #[cfg(feature = "window")]
    pub(crate) fn take_overlays(&mut self) -> Overlays {
        self.layers.take_overlays()
    }

    /// Lets go of the window's surface, which the system is taking back.
    pub(crate) fn suspend(&mut self) {
        self.surface = None;
    }

    /// Presents to `surface` from here on: the window's, given back.
    pub(crate) fn resume(&mut self, surface: Surface) {
        self.surface = Some(surface);
        // It's sized before it's drawn on.
        self.size = (0, 0);
    }

    pub(crate) fn forget(&mut self) {
        self.layers.forget();
    }

    pub(crate) fn prepare(&mut self, change: ListChange<'_>) -> Result<(), String> {
        self.layers.prepare(change)
    }

    pub(crate) fn prepare_perf(&mut self, frame: &crate::window::overlay::OverlayFrame) -> Result<(), String> {
        self.layers.prepare_perf(frame)
    }

    #[cfg(feature = "inspector")]
    pub(crate) fn prepare_inspector(&mut self, frame: &crate::window::inspector::InspectorFrame) -> Result<(), String> {
        self.layers.prepare_inspector(frame)
    }

    /// Draws the page and shows it. Not if it's too `late` for it by then, and it returns whether it did.
    pub(crate) fn present(
        &mut self,
        list: &DisplayList,
        glyphs: &mut dyn GlyphSource,
        view: View,
        late: impl Fn() -> bool,
    ) -> Result<bool, String> {
        let Some(surface) = &mut self.surface else {
            return Ok(true);
        };
        let size = (view.0.0.max(1), view.0.1.max(1));
        if self.size != size {
            surface.resize(size)?;
            self.size = size;
        }
        let scale = self.window.scale_factor() as f32;
        let layers = &mut self.layers;
        let fill = |buffer: &mut [u32]| {
            let image = layers.draw(list, glyphs, (size, view.1), scale);
            for (dest, rgba) in buffer.iter_mut().zip(image.pixels.as_chunks::<4>().0) {
                *dest = (u32::from(rgba[0]) << 16) | (u32::from(rgba[1]) << 8) | u32::from(rgba[2]);
            }
            layers.cover(buffer, size);
        };
        surface.draw(&self.window, fill, late)
    }
}

/// The documents over the page, each as the page's thread sent it, while one renderer hands the window to another.
#[cfg(feature = "window")]
#[derive(Default)]
pub(crate) struct Overlays {
    pub(crate) perf: Option<crate::document::Mirror>,
    #[cfg(feature = "inspector")]
    pub(crate) inspector: Option<crate::document::Mirror>,
}

/// What draws the page in place of a GPU that was lost.
fn stand_in_scene(canvases: Option<crate::window::SharedCanvases>) -> Scene {
    let mut scene = Scene::new(true, canvases);
    (scene.skips_canvases, scene.skips_textures) = (true, true);
    scene
}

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
