//! A GPU window's first frames: the CPU renderer draws them while the driver compiles the shaders, which takes
//! seconds the first time a machine runs them, and their pixels are copied into the window's surface, which takes
//! no shader. Then the GPU renderer takes the page over ([`Gpu`](crate::window::gpu::Gpu)), and gives it back for
//! as long as the page needs a shader that's still compiling ([`Renderer::ready_for`]).

use crate::document::{DisplayList, GlyphSource, ListChange};
use crate::gpu::{Renderer, wgpu};
use crate::paint::cpu::Image;
use crate::window::gfx::View;
use crate::window::software::Scene;

pub(crate) struct Start {
    scene: Scene,
    /// Whether nothing shows through the window.
    opaque: bool,
    canvases: Option<crate::window::SharedCanvases>,
    /// Whether an app's textures are left out, not waited for: after a loss, the page shows before the app has made
    /// them on the new GPU.
    skips_textures: bool,
    /// The surface's pixels, kept from frame to frame.
    pixels: Vec<u8>,
}

impl Start {
    /// What draws the first frames of a window whose surface is `config`, or `None` where pixels can't be copied
    /// into it: there, the first frame waits for the shaders.
    pub(crate) fn new(
        config: &wgpu::SurfaceConfiguration,
        opaque: bool,
        canvases: Option<crate::window::SharedCanvases>,
        skips_textures: bool,
    ) -> Option<Start> {
        let takes = config.usage.contains(wgpu::TextureUsages::COPY_DST) && swaps_red(config.format).is_some();
        takes.then(|| Start {
            scene: scene(opaque, canvases.clone(), skips_textures),
            opaque,
            canvases,
            skips_textures,
            pixels: Vec::new(),
        })
    }

    /// Takes in a frame's change. An error is what the CPU renderer can't draw, such as an app's texture.
    pub(crate) fn prepare(&mut self, change: ListChange<'_>) -> Result<(), String> {
        self.scene.prepare(change)
    }

    pub(crate) fn forget_glyphs(&mut self) {
        self.scene = scene(self.opaque, self.canvases.clone(), self.skips_textures);
    }

    /// Draws `list` at `view` into the surface's `texture`, `scale` device pixels to a CSS pixel.
    pub(crate) fn draw(
        &mut self,
        queue: &wgpu::Queue,
        texture: &wgpu::Texture,
        (list, glyphs): (&DisplayList, &mut dyn GlyphSource),
        view: View,
        scale: f32,
    ) {
        profiling::scope!("ruin draw start");
        let image = self.scene.draw(list, glyphs, view, scale);
        let size = texture.size();
        if (image.width, image.height) != (size.width, size.height) {
            return;
        }
        surface_pixels(image, swaps_red(texture.format()) == Some(true), &mut self.pixels);
        queue.write_texture(
            texture.as_image_copy(),
            &self.pixels,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(4 * size.width),
                rows_per_image: None,
            },
            size,
        );
    }
}

/// What draws the page meanwhile. A canvas no app draws shows what's under it, as on the GPU.
fn scene(opaque: bool, canvases: Option<crate::window::SharedCanvases>, skips_textures: bool) -> Scene {
    let mut scene = Scene::new(opaque, canvases);
    (scene.skips_canvases, scene.skips_textures) = (true, skips_textures);
    scene
}

/// Takes a frame's change into `start` while it draws, else into the GPU's `renderer`.
pub(crate) fn prepare(
    start: &mut Option<Start>,
    renderer: &mut Renderer,
    (device, queue): (&wgpu::Device, &wgpu::Queue),
    change: ListChange<'_>,
    glyphs: &mut dyn GlyphSource,
) {
    if let Some(first) = start {
        let list = match change {
            ListChange::Full(list) | ListChange::Patch(list, _) | ListChange::Splice(list, _) => Some(list),
            ListChange::Time(_) => None,
        };
        // What the CPU can't draw waits for the shaders.
        if first.prepare(change).is_err()
            && let Some(list) = list
        {
            take_over(start, renderer, (device, queue), list, glyphs);
        }
        return;
    }
    match change {
        ListChange::Time(t) => _ = renderer.set_time(t),
        ListChange::Full(list) => renderer.prepare(device, queue, list, glyphs),
        ListChange::Patch(list, ranges) => {
            renderer.patch(device, queue, list, ranges, glyphs);
            renderer.set_time(list.time);
        }
        ListChange::Splice(list, edit) => {
            renderer.splice(device, queue, list, edit, glyphs);
            renderer.set_time(list.time);
        }
    }
}

/// Before a frame of `list` is drawn: the GPU's `renderer` takes over once it's `ready` for it, and the CPU takes the
/// page back, with what `again` makes, while it isn't. Where the CPU can't, the GPU waits for its shaders.
pub(crate) fn hand_over(
    start: &mut Option<Start>,
    renderer: &mut Renderer,
    gpu: (&wgpu::Device, &wgpu::Queue),
    (list, glyphs): (&DisplayList, &mut dyn GlyphSource),
    ready: bool,
    again: impl FnOnce() -> Option<Start>,
) {
    match (ready, start.is_some()) {
        (true, true) => take_over(start, renderer, gpu, list, glyphs),
        (false, false) => {
            *start = again().and_then(|mut start| start.prepare(ListChange::Full(list)).is_ok().then_some(start));
        }
        _ => {}
    }
}

/// Ends the start: the GPU's `renderer` takes in the whole list, and draws from here on.
pub(crate) fn take_over(
    start: &mut Option<Start>,
    renderer: &mut Renderer,
    (device, queue): (&wgpu::Device, &wgpu::Queue),
    list: &DisplayList,
    glyphs: &mut dyn GlyphSource,
) {
    profiling::scope!("ruin GPU takes over");
    *start = None;
    renderer.prepare(device, queue, list, glyphs);
    renderer.set_time(list.time);
}

/// Whether surfaces of `format` keep blue where RGBA8 keeps red, or `None` when they aren't 8 bits a channel.
fn swaps_red(format: wgpu::TextureFormat) -> Option<bool> {
    match format.remove_srgb_suffix() {
        wgpu::TextureFormat::Rgba8Unorm => Some(false),
        wgpu::TextureFormat::Bgra8Unorm => Some(true),
        _ => None,
    }
}

/// The straight-alpha `image` as the GPU renderer would leave it in a surface, into `out`: premultiplied, red and
/// blue swapped when `swap` is.
fn surface_pixels(image: &Image, swap: bool, out: &mut Vec<u8>) {
    out.clear();
    out.extend_from_slice(&image.pixels);
    for p in out.as_chunks_mut::<4>().0 {
        if p[3] != 255 {
            let a = u32::from(p[3]);
            for c in &mut p[..3] {
                *c = ((u32::from(*c) * a + 127) / 255) as u8;
            }
        }
        if swap {
            p.swap(0, 2);
        }
    }
}

#[cfg(test)]
mod tests;
