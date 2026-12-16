//! Drawing a sample's canvases into the images `render` and `record` write: on the GPU between the renderer's
//! passes, or on the CPU into the reference renderer's image.

use sprig::gpu::{Renderer, wgpu};
use sprig::paint::DisplayList;
use sprig::paint::cpu::{self, Image};
use sprig::text::GlyphSource;

use crate::samples::{CanvasDraw, Canvases};

/// `list` (in device pixels, `scale` to a CSS pixel) drawn on the GPU into a new image, `canvases` drawing its
/// canvases. The renderer must have been made for `Rgba8Unorm`.
pub fn gpu_image(
    renderer: &mut Renderer,
    (device, queue): (&wgpu::Device, &wgpu::Queue),
    list: &DisplayList,
    engine: &mut dyn GlyphSource,
    canvases: Option<&dyn Canvases>,
    scale: f32,
) -> Image {
    let Some(canvases) = canvases else {
        return renderer.render_image(device, queue, list, engine);
    };
    renderer.prepare(device, queue, list, engine);
    let size = (list.size.0.ceil().max(1.0) as u32, list.size.1.ceil().max(1.0) as u32);
    renderer.capture_with(device, queue, size, |draw, encoder| {
        let canvas = CanvasDraw {
            device,
            queue,
            draw,
            time: list.time,
            scale,
        };
        canvases.draw(&canvas, encoder);
    })
}

/// `list` (in device pixels, `scale` to a CSS pixel) drawn on the CPU, `canvases` painting its canvases.
pub fn cpu_image(
    list: &DisplayList,
    engine: &mut dyn GlyphSource,
    canvases: Option<&dyn Canvases>,
    scale: f32,
) -> Image {
    cpu::render_with(list, engine, &mut |slot| {
        canvases.and_then(|c| c.paint(slot, list.time, scale))
    })
}

/// A sample's canvases, for `view`'s window: set once the page's thread has made the app.
pub struct Window(pub std::sync::Arc<std::sync::OnceLock<std::sync::Arc<dyn Canvases>>>);

impl sprig::window::Canvases for Window {
    fn draw(&self, canvas: &sprig::window::CanvasDraw<'_>, encoder: &mut wgpu::CommandEncoder) {
        if let Some(canvases) = self.0.get() {
            let sample = CanvasDraw {
                device: canvas.device,
                queue: canvas.queue,
                draw: canvas.draw,
                time: canvas.time,
                scale: canvas.scale,
            };
            canvases.draw(&sample, encoder);
        }
    }

    fn paint(&self, slot: &cpu::HostSlot, time: f64, scale: f32) -> Option<Image> {
        self.0.get()?.paint(slot, time, scale)
    }
}
