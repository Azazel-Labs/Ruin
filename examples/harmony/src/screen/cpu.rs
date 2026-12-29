//! Drawing with the CPU: Ruin draws what changed into a picture it keeps, which is copied to the window.

use std::sync::Arc;

use ohos_native_window_binding::{NativeBufferFormat, NativeWindow, NativeWindowError};
use ruin::document::{FrameDelta, Mirror};
use ruin::paint::cpu::Renderer;
use ruin::style::values::Color;
use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
use winit::window::Window;

pub struct Painter {
    surface: Option<NativeWindow>,
    renderer: Renderer,
    /// The size of the picture that's on the surface, if one is.
    shown: Option<(u32, u32)>,
}

impl Painter {
    pub fn open(window: &Arc<dyn Window>) -> Result<Painter, String> {
        let mut renderer = Renderer::new();
        renderer.set_backdrop(Color::WHITE);
        let mut painter = Painter {
            surface: None,
            renderer,
            shown: None,
        };
        painter.resume(window)?;
        Ok(painter)
    }

    pub fn resume(&mut self, window: &Arc<dyn Window>) -> Result<(), String> {
        let handle = window.window_handle().map_err(|e| e.to_string())?;
        let RawWindowHandle::OhosNdk(handle) = handle.as_raw() else {
            return Err("the window isn't HarmonyOS's".to_owned());
        };
        let surface = NativeWindow::clone_from_ptr(handle.native_window.as_ptr());
        surface
            .set_format(NativeBufferFormat::RGBA_8888)
            .map_err(|e| e.to_string())?;
        self.surface = Some(surface);
        self.shown = None;
        Ok(())
    }

    pub fn suspend(&mut self) {
        self.surface = None;
    }

    pub fn has_surface(&self) -> bool {
        self.surface.is_some()
    }

    /// Draws the page, `delta` of which changed. Returns whether it's on the surface.
    pub fn draw(&mut self, page: &mut Mirror, delta: &FrameDelta, size: (u32, u32)) -> bool {
        let whole = delta.is_full() || delta.splice().is_some();
        self.renderer.set_view(size, (0.0, 0.0));
        self.renderer
            .render(&page.list, &mut page.glyphs, (!whole).then_some(delta.ranges()));
        let Some(surface) = &self.surface else {
            self.shown = None;
            return false;
        };
        // A page can move with nothing to see of it, as a caret does between two blinks.
        if self.shown == Some(size) && self.renderer.redrawn().len() == 0 {
            return true;
        }
        let shown = self.show(surface, size);
        if let Err(e) = &shown {
            log::error!("the page can't be shown: {e}");
        }
        self.shown = shown.is_ok().then_some(size);
        shown.is_ok()
    }

    /// Copies the whole picture. The system turns between a few buffers, and doesn't say which picture each still has.
    fn show(&self, surface: &NativeWindow, size: (u32, u32)) -> Result<(), NativeWindowError> {
        surface.set_buffer_geometry(size.0 as i32, size.1 as i32)?;
        let mut buffer = surface.request_buffer_unmapped()?;
        let row = buffer.stride_bytes();
        let image = self.renderer.image();
        let picture = image.pixels.chunks_exact(image.width as usize * 4);
        for (to, from) in buffer.try_bytes()?.chunks_exact_mut(row).zip(picture) {
            for (to, from) in to.iter_mut().zip(from) {
                to.write(*from);
            }
        }
        buffer.flush()
    }
}
