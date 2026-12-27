//! The editor as nice-plug sees it: a window it opens in the host's, and tells of sizes and parameters.

use std::error::Error;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

use baseview::host::{Host, HostCallbacks, HostMainThreadCaller};
use baseview::{HandlerError, Window, WindowSettings, WindowSize};
use nice_plug_core::context::gui::GuiContext;
use nice_plug_core::editor::dpi::{LogicalSize, NativeSize, Size};
use nice_plug_core::editor::{
    Editor, EditorHandle, HostMethods, Modifiers, ParentWindowHandle, ResizeHint, SpawnedEditor, VirtualKeyCode,
};
use nice_plug_core::params::Params;
use nice_plug_core::params::persist::PersistentField;
use ruin::document::Key;

use crate::loaded;
use crate::page::Page;
use crate::view::View;

/// The smallest and biggest an editor gets, of its page's own size.
const SMALLEST: f32 = 0.5;
const BIGGEST: f32 = 3.0;

/// How big the user has the editor, of its page's own size: 1 at first. Put it in the plugin's parameters with
/// `#[persist = "editor-size"]`, and a song remembers it.
#[derive(Clone, Debug)]
pub struct EditorSize(Arc<Zoom>);

#[derive(Debug)]
struct Zoom {
    /// `f32`s, as bits: the user's zoom, the screen's scale where the window is, and what baseview calls that.
    zoom: AtomicU32,
    screen: AtomicU32,
    said: AtomicU32,
}

impl Default for EditorSize {
    fn default() -> EditorSize {
        let one = || AtomicU32::new(1f32.to_bits());
        let (zoom, screen, said) = (one(), one(), one());
        EditorSize(Arc::new(Zoom { zoom, screen, said }))
    }
}

impl EditorSize {
    fn zoom(&self) -> f32 {
        f32::from_bits(self.0.zoom.load(Ordering::Relaxed))
    }

    fn screen(&self) -> f32 {
        f32::from_bits(self.0.screen.load(Ordering::Relaxed))
    }

    fn set_zoom(&self, zoom: f32) {
        let zoom = if zoom.is_finite() {
            zoom.clamp(SMALLEST, BIGGEST)
        } else {
            1.0
        };
        self.0.zoom.store(zoom.to_bits(), Ordering::Relaxed);
    }

    /// The window opened, `size` big, for a page `page` CSS pixels big. How big it came out tells the screen's scale:
    /// baseview sizes it by the real one, but on Windows, in a host that suggests none, says it's 1.
    pub(crate) fn opened(&self, size: WindowSize, page: (f32, f32)) {
        let screen = size.physical.width as f32 / (page.0 * self.zoom());
        if screen.is_finite() && screen > 0.0 {
            self.0.screen.store(screen.to_bits(), Ordering::Relaxed);
        }
        self.0
            .said
            .store((size.scale_factor as f32).to_bits(), Ordering::Relaxed);
    }

    /// The window is `size` now: the user made it so, or it's on another screen.
    pub(crate) fn resized(&self, size: WindowSize, page: (f32, f32)) {
        let said = size.scale_factor as f32;
        let before = f32::from_bits(self.0.said.swap(said.to_bits(), Ordering::Relaxed));
        let screen = self.screen() * said / before;
        self.0.screen.store(screen.to_bits(), Ordering::Relaxed);
        let across = size.physical.width as f32 / page.0;
        let down = size.physical.height as f32 / page.1;
        self.set_zoom(across.min(down) / screen);
    }

    fn logical(&self, page: (f32, f32)) -> LogicalSize<f64> {
        let zoom = f64::from(self.zoom());
        LogicalSize::new(f64::from(page.0) * zoom, f64::from(page.1) * zoom)
    }
}

impl PersistentField<'_, f32> for EditorSize {
    fn set(&self, zoom: f32) {
        self.set_zoom(zoom);
    }

    fn map<F: Fn(&f32) -> R, R>(&self, f: F) -> R {
        f(&self.zoom())
    }
}

/// What the host's calls leave for the window to do.
#[derive(Default)]
pub(crate) struct Mail {
    /// Something changed: the window needn't wait for its next look.
    pub news: AtomicBool,
    /// A field is being typed in: the editing keys a host kept for itself are the field's.
    pub typing: AtomicBool,
    /// Those keys, with whether Shift was down.
    pub keys: Mutex<Vec<(Key, bool)>>,
}

/// An editor that shows a [`Page`].
pub struct RuinEditor<P: Params> {
    page: Arc<Page<P>>,
    params: Arc<P>,
    size: EditorSize,
}

impl<P: Params> RuinEditor<P> {
    /// The editor of a plugin with these `params`, for `Plugin::editor`.
    pub fn new(page: Page<P>, params: Arc<P>, size: EditorSize) -> RuinEditor<P> {
        RuinEditor {
            page: Arc::new(page),
            params,
            size,
        }
    }
}

impl<P: Params> Editor for RuinEditor<P> {
    type Handle = Handle;

    fn spawn(
        &self,
        parent: Option<ParentWindowHandle>,
        wait_for_parent: bool,
        fallback_scale_factor: Option<f64>,
        gui_context: GuiContext,
        host: Option<HostMethods>,
    ) -> Result<SpawnedEditor<Handle>, Box<dyn Error>> {
        loaded::keep();
        let settings = WindowSettings::new()
            .with_size(self.size.logical(self.page.size))
            .with_resizable(true)
            .with_parent(parent.as_ref())
            .with_wait_for_parent(wait_for_parent)
            .with_fallback_scale_factor(fallback_scale_factor);
        let mail = Arc::new(Mail::default());
        let (page, params, size) = (self.page.clone(), self.params.clone(), self.size.clone());
        let letters = mail.clone();
        let window = Window::create_with_host(
            settings,
            move |window| View::new(window, page, params, size, letters, gui_context),
            host.map(host_of),
        )?;
        let handle = Handle {
            mail,
            page: self.page.size,
            size: self.size.clone(),
        };
        Ok(SpawnedEditor { handle, window })
    }

    fn size(&self) -> NativeSize<u32> {
        let size = Size::Logical(self.size.logical(self.page.size));
        NativeSize::from_size(size, f64::from(self.size.screen()))
    }

    fn resize_hint(&self) -> ResizeHint {
        let (width, height) = self.page.size;
        let of = |zoom: f32| Some(LogicalSize::new(width * zoom, height * zoom));
        ResizeHint {
            preserve_aspect_ratio: true,
            ..ResizeHint::RESIZABLE
                .with_aspect_ratio(width as u32, height as u32)
                .with_min_max_logical_size(of(SMALLEST), of(BIGGEST))
        }
    }
}

/// An open editor.
pub struct Handle {
    mail: Arc<Mail>,
    page: (f32, f32),
    size: EditorSize,
}

impl Handle {
    fn news(&self) {
        self.mail.news.store(true, Ordering::Relaxed);
    }
}

impl EditorHandle for Handle {
    type Window = Window;
    type Error = baseview::Error;

    fn run_until_closed(window: Window) -> Result<(), baseview::Error> {
        window.run_until_closed()
    }

    fn set_parent(&self, parent: ParentWindowHandle, window: &Window) -> Result<(), baseview::Error> {
        window.set_parent(&parent)
    }

    fn show(&self, window: &Window) -> Result<(), baseview::Error> {
        window.show()
    }

    fn hide(&self, window: &Window) -> Result<(), baseview::Error> {
        window.hide()
    }

    fn set_size(&self, new_size: NativeSize<u32>, window: &Window) -> Result<(), baseview::Error> {
        window.resize(baseview::dpi::NativeSize {
            width: new_size.width,
            height: new_size.height,
        })
    }

    fn adjust_size(&self, wanted: NativeSize<u32>, _: &Window) -> Option<NativeSize<u32>> {
        // Of any shape: a host may keep its own window as the user has it, and what wouldn't fit there is cut off.
        let of = |zoom: f32| {
            let size = LogicalSize::new(f64::from(self.page.0 * zoom), f64::from(self.page.1 * zoom));
            NativeSize::<u32>::from_size(Size::Logical(size), f64::from(self.size.screen()))
        };
        let (least, most) = (of(SMALLEST), of(BIGGEST));
        Some(NativeSize::new(
            wanted.width.clamp(least.width, most.width),
            wanted.height.clamp(least.height, most.height),
        ))
    }

    fn set_fallback_scale_factor(&self, scale_factor: f64, window: &Window) -> Result<(), baseview::Error> {
        window.suggest_fallback_scale_factor(scale_factor)
    }

    fn host_main_thread_callback(&self, window: &Window) {
        window.host_main_thread_callback();
    }

    fn on_virtual_key_from_host(&self, key: VirtualKeyCode, down: bool, modifiers: Modifiers) -> bool {
        if !self.mail.typing.load(Ordering::Relaxed) {
            return false;
        }
        let Some(key) = editing_key(key) else { return false };
        if down && let Ok(mut keys) = self.mail.keys.lock() {
            keys.push((key, modifiers.contains(Modifiers::SHIFT)));
        }
        self.news();
        true
    }

    fn state_changed(&self) {
        self.news();
    }

    fn param_value_changed(&self, _: &str, _: f32) {
        self.news();
    }

    fn param_modulation_changed(&self, _: &str, _: f32) {}
}

/// What a key a host kept from the window does in a field.
fn editing_key(key: VirtualKeyCode) -> Option<Key> {
    Some(match key {
        VirtualKeyCode::Backspace => Key::Backspace,
        VirtualKeyCode::Delete => Key::Delete,
        VirtualKeyCode::Return | VirtualKeyCode::NumpadEnter => Key::Enter,
        VirtualKeyCode::Escape => Key::Escape,
        VirtualKeyCode::ArrowLeft => Key::Left,
        VirtualKeyCode::ArrowRight => Key::Right,
        VirtualKeyCode::Home => Key::Home,
        VirtualKeyCode::End => Key::End,
        _ => return None,
    })
}

/// nice-plug's way to the host as baseview has it: the same calls, by other names.
fn host_of(host: HostMethods) -> Host {
    struct Callbacks(Box<dyn nice_plug_core::editor::HostCallbacks>);
    impl HostCallbacks for Callbacks {
        fn request_resize(&mut self, new_size: WindowSize) -> Result<(), HandlerError> {
            self.0
                .request_resize(new_size.physical.into(), new_size.scale_factor)
                .map_err(HandlerError::from_boxed)
        }

        fn destroyed(&mut self) {
            self.0.destroyed();
        }
    }
    struct Caller(Box<dyn nice_plug_core::editor::HostMainThreadCaller>);
    impl HostMainThreadCaller for Caller {
        fn call_main_thread(&mut self) {
            self.0.call_main_thread();
        }
    }
    Host::new()
        .with_callbacks(Callbacks(host.callbacks))
        .with_main_thread(Caller(host.main_thread_caller))
}

#[cfg(test)]
mod tests {
    use baseview::dpi::PhysicalSize;

    use super::*;

    #[test]
    fn a_song_keeps_the_editors_size() {
        let (page, size) = ((900.0, 600.0), EditorSize::default());
        assert_eq!(size.logical(page), LogicalSize::new(900.0, 600.0));
        // On a screen at 150%, whether baseview says so or not.
        for said in [1.0, 1.5] {
            size.set(1.0);
            let window = |width, height| WindowSize::from_physical(PhysicalSize::new(width, height), said);
            size.opened(window(1350, 900), page);
            assert_eq!((size.zoom(), size.screen()), (1.0, 1.5));
            // Wider than the page.
            size.resized(window(2700, 1350), page);
            assert_eq!(size.map(|zoom| *zoom), 1.5);
            assert_eq!(size.logical(page), LogicalSize::new(1350.0, 900.0));
            // Closed, and opened again.
            size.opened(window(2025, 1350), page);
            assert_eq!((size.zoom(), size.screen()), (1.5, 1.5));
        }
        // On to a screen at 300%.
        size.resized(WindowSize::from_physical(PhysicalSize::new(4050, 2700), 3.0), page);
        assert_eq!((size.zoom(), size.screen()), (1.5, 3.0));
        size.set(f32::NAN);
        assert_eq!(size.zoom(), 1.0);
        size.set(90.0);
        assert_eq!(size.zoom(), BIGGEST);
    }
}
