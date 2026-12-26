//! The app's own drawing in a page's `canvas` elements: a game's view under its UI, say.

use std::fmt;
use std::sync::Arc;

use crate::paint::cpu::{HostSlot, Image};

/// What draws a page's `canvas` elements in the window, given in [`Options::canvases`](crate::window::Options::canvases):
/// on the GPU between Ruin's passes, and with the CPU renderer as an image of the same pixels. Called on
/// the thread that draws, so it's `Send` and `Sync`; the app it belongs to may share state with it (a game's
/// world, the camera) through atomics or a lock.
pub trait Canvases: Send + Sync {
    /// Draws `canvas.draw`'s canvas into its target, inside its scissor, in passes recorded on `encoder`. What's
    /// under the canvas is drawn by then; what's over it is drawn after.
    #[cfg(feature = "window")]
    fn draw(&self, canvas: &CanvasDraw<'_>, encoder: &mut wgpu::CommandEncoder);

    /// Called once each GPU frame before Ruin draws anything, on the thread that draws: a game's view drawn
    /// into a texture the page shows as an image ([`AppFrame::set_texture`](crate::window::AppFrame::set_texture)),
    /// recorded on `encoder`, which is submitted with Ruin's passes. Nothing by default.
    #[cfg(feature = "window")]
    fn frame(&self, frame: &CanvasFrame<'_>, encoder: &mut wgpu::CommandEncoder) {
        let _ = (frame, encoder);
    }

    /// The GPU was lost, with everything made on it: its driver crashed or was updated, say. Let go of all of that and
    /// return true, and once the window has a GPU again, [`Canvases::frame`] and [`Canvases::draw`] are called with
    /// its device, to make it anew. Until then the page is drawn on the CPU, its canvases by [`Canvases::paint`]. With
    /// false, the default, the page stays on the CPU, as pipelines of the lost device would stop the program.
    #[cfg(feature = "window")]
    fn gpu_lost(&self) -> bool {
        false
    }

    /// The canvas in `slot` drawn on the CPU, at the page's `time` and `scale` device pixels to a CSS pixel: an
    /// image the size of the slot's region, or `None` (the default) to leave what's under it.
    fn paint(&self, slot: &HostSlot, time: f64, scale: f32) -> Option<Image> {
        let _ = (slot, time, scale);
        None
    }
}

/// A canvas to draw on the GPU, with what to draw it with.
#[cfg(feature = "window")]
pub struct CanvasDraw<'a> {
    pub device: &'a wgpu::Device,
    pub queue: &'a wgpu::Queue,
    pub draw: &'a crate::gpu::HostDraw<'a>,
    /// The page's time, in seconds.
    pub time: f64,
    /// Device pixels to a CSS pixel.
    pub scale: f32,
}

/// A GPU frame about to be drawn: see [`Canvases::frame`].
#[cfg(feature = "window")]
pub struct CanvasFrame<'a> {
    pub device: &'a wgpu::Device,
    pub queue: &'a wgpu::Queue,
    /// The page's time, in seconds.
    pub time: f64,
    /// Device pixels to a CSS pixel.
    pub scale: f32,
    /// The window's inner size, in device pixels.
    pub size: (u32, u32),
}

/// A [`Canvases`] the window's options can hold. Clones share it.
#[derive(Clone)]
pub struct SharedCanvases(pub(crate) Arc<dyn Canvases>);

impl SharedCanvases {
    /// Shares `canvases`.
    pub fn new(canvases: impl Canvases + 'static) -> SharedCanvases {
        SharedCanvases(Arc::new(canvases))
    }
}

impl fmt::Debug for SharedCanvases {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SharedCanvases")
    }
}
