//! Drawing a sample's canvases into the images `render` and `record` write: on the GPU between the renderer's
//! passes, or on the CPU into the reference renderer's image.

use ruin::gpu::{Blend, HdrOutput, HostDraw, Renderer, headless_renderer_hdr, wgpu};
use ruin::paint::DisplayList;
use ruin::paint::cpu::{self, Image};
use ruin::text::GlyphSource;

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

/// `list` as an HDR renderer draws it, `canvases` drawing its canvases, and [`HdrOutput`] shows it on a display with
/// nothing past white.
pub fn hdr_image(
    list: &DisplayList,
    engine: &mut dyn GlyphSource,
    canvases: Option<&dyn Canvases>,
    scale: f32,
) -> Result<Image, String> {
    let (device, queue, mut renderer) = headless_renderer_hdr(Blend::Srgb).ok_or("no GPU adapter for --hdr")?;
    let mut output = HdrOutput::new(&device, wgpu::TextureFormat::Rgba8Unorm);
    renderer.prepare(&device, &queue, list, engine);
    let size = (list.size.0.ceil() as u32, list.size.1.ceil() as u32);
    let mut draw = canvases.map(|canvases| {
        let (device, queue) = (&device, &queue);
        move |draw: &HostDraw<'_>, encoder: &mut wgpu::CommandEncoder| {
            let canvas = CanvasDraw {
                device,
                queue,
                draw,
                time: list.time,
                scale,
            };
            canvases.draw(&canvas, encoder);
        }
    });
    let host = draw.as_mut().map(|d| d as &mut dyn FnMut(&HostDraw<'_>, &mut _));
    Ok(output.capture_with(&mut renderer, &device, &queue, size, host))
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

impl ruin::window::Canvases for Window {
    fn draw(&self, canvas: &ruin::window::CanvasDraw<'_>, encoder: &mut wgpu::CommandEncoder) {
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

    fn gpu_lost(&self) -> bool {
        self.0.get().is_none_or(|canvases| canvases.gpu_lost())
    }

    fn paint(&self, slot: &cpu::HostSlot, time: f64, scale: f32) -> Option<Image> {
        self.0.get()?.paint(slot, time, scale)
    }
}
