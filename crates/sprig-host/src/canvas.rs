//! The app's own drawing in a page's `canvas` elements: a game's view under its UI, say.

use std::fmt;
use std::sync::Arc;

use sprig_paint::cpu::{HostSlot, Image};

/// What draws a page's `canvas` elements in the window, given in [`Options::canvases`](crate::Options::canvases):
/// on the GPU between Sprig's passes, and with the `software` backend as an image of the same pixels. Called on
/// the thread that draws, so it's `Send` and `Sync`; the app it belongs to may share state with it (a game's
/// world, the camera) through atomics or a lock.
pub trait Canvases: Send + Sync {
    /// Draws `canvas.draw`'s canvas into its target, inside its scissor, in passes recorded on `encoder`. What's
    /// under the canvas is drawn by then; what's over it is drawn after.
    #[cfg(feature = "gpu")]
    fn draw(&self, canvas: &CanvasDraw<'_>, encoder: &mut sprig_wgpu::wgpu::CommandEncoder);

    /// The canvas in `slot` drawn on the CPU, at the page's `time` and `scale` device pixels to a CSS pixel: an
    /// image the size of the slot's region, or `None` (the default) to leave what's under it.
    fn paint(&self, slot: &HostSlot, time: f64, scale: f32) -> Option<Image> {
        let _ = (slot, time, scale);
        None
    }
}

/// A canvas to draw on the GPU, with what to draw it with.
#[cfg(feature = "gpu")]
pub struct CanvasDraw<'a> {
    pub device: &'a sprig_wgpu::wgpu::Device,
    pub queue: &'a sprig_wgpu::wgpu::Queue,
    pub draw: &'a sprig_wgpu::HostDraw<'a>,
    /// The page's time, in seconds.
    pub time: f64,
    /// Device pixels to a CSS pixel.
    pub scale: f32,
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
