//! The app's window on HarmonyOS: what the system tells it goes to the page, and what the page wants of the system (its
//! keyboard, another frame) goes back.

use std::cell::Cell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Instant;

use ohos_hilog_binding::log::{Config, init_once};
use openharmony_ability::{AvoidAreaType, OpenHarmonyApp};
use ruin::Viewport;
use ruin::document::{
    Button, ColorScheme, EdgeInsets, EnvVariables, FocusFrom, Input, KeyEvent, MediaPreferences, Modifiers, Pointer,
    Response, User,
};
use winit::application::ApplicationHandler;
use winit::dpi::{PhysicalPosition, PhysicalSize};
use winit::event::{ButtonSource, ElementState, Ime, PointerKind, PointerSource, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::keyboard::{Key, ModifiersState, NamedKey, PhysicalKey};
use winit::window::{
    ImeCapabilities, ImeEnableRequest, ImeHint, ImePurpose, ImeRequest, ImeRequestData, Theme, Window,
    WindowAttributes, WindowId,
};
use winit_ohos::WindowExtOpenHarmony;
use winit_ohos::ability::ability;

use crate::list::Market;
use crate::screen::Screen;

/// What the system runs as it opens the app. It returns at once: the system calls what `run_app` gave it.
#[ability]
fn openharmony_app(app: OpenHarmonyApp) {
    // `hdc shell hilog -T market` shows what the app says.
    init_once(
        Config::default()
            .with_tag("market")
            .with_max_level(log::LevelFilter::Info),
    );
    std::panic::set_hook(Box::new(|panic| log::error!("{panic}")));
    let file = app.base_path().map(|dir| PathBuf::from(dir).join("market.txt"));
    let kept = file.as_ref().and_then(|file| std::fs::read_to_string(file).ok());
    let mut market = Market::new(kept.as_deref());
    // The phone's own fonts and emoji, and its own keyboard.
    market.doc.set_system_fonts(true);
    let typing = Rc::new(Cell::new(false));
    let system = app.clone();
    let started = winit_ohos::EventLoop::from_openharmony_app(app)
        .map(|backend| EventLoop::from_backend(Box::new(backend)))
        .and_then(|event_loop| {
            // Back puts the keyboard away first. Then it's the system's, which leaves the app.
            let (awake, busy) = (event_loop.create_proxy(), typing.clone());
            system.on_back_press_intercept(move || {
                awake.wake_up();
                busy.get()
            });
            event_loop.run_app(Box::new(App {
                market,
                file,
                window: None,
                screen: None,
                opened: Instant::now(),
                modifiers: Modifiers::NONE,
                composing: false,
                typing: None,
                busy: typing,
            }))
        });
    if let Err(e) = started {
        log::error!("the app can't start: {e}");
    }
}

struct App {
    market: Market,
    /// Where the list is kept.
    file: Option<PathBuf>,
    window: Option<Arc<dyn Window>>,
    screen: Option<Screen>,
    opened: Instant,
    modifiers: Modifiers,
    /// The keyboard is composing a word, which it commits itself.
    composing: bool,
    /// The keyboard was asked for, for a caret here.
    typing: Option<Caret>,
    /// The same, for what hears of Back.
    busy: Rc<Cell<bool>>,
}

/// Where the caret is on the window, and how large, in its pixels.
type Caret = (PhysicalPosition<f64>, PhysicalSize<f64>);

impl ApplicationHandler for App {
    fn can_create_surfaces(&mut self, event_loop: &dyn ActiveEventLoop) {
        let window = match self.window.clone() {
            Some(window) => window,
            None => match event_loop.create_window(WindowAttributes::default()) {
                Ok(window) => Arc::from(window),
                Err(e) => return log::error!("there's no window: {e}"),
            },
        };
        let shown = match &mut self.screen {
            Some(screen) => screen.resume(&window),
            None => Screen::open(&window).map(|screen| self.screen = Some(screen)),
        };
        if let Err(e) = shown {
            log::error!("the page can't be drawn: {e}");
        }
        window.request_redraw();
        self.window = Some(window);
    }

    fn destroy_surfaces(&mut self, _: &dyn ActiveEventLoop) {
        if let Some(screen) = &mut self.screen {
            screen.suspend();
        }
    }

    /// Back was pressed.
    fn proxy_wake_up(&mut self, _: &dyn ActiveEventLoop) {
        self.market.doc.focus(User::FIRST, None, FocusFrom::Script);
        if let Some(window) = &self.window {
            window.request_redraw();
        }
    }

    fn window_event(&mut self, event_loop: &dyn ActiveEventLoop, _: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::RedrawRequested => return self.draw(),
            WindowEvent::CloseRequested => return event_loop.exit(),
            WindowEvent::PointerButton {
                state,
                position,
                button,
                ..
            } => self.press(state == ElementState::Pressed, position, &button),
            WindowEvent::PointerMoved { position, source, .. } => {
                let pointer = match source {
                    PointerSource::Touch { finger_id, .. } => self.finger(finger_id.into_raw(), position),
                    _ => self.mouse(position),
                };
                self.input(Input::PointerMove(pointer));
            }
            // A finger that was lifted has gone up already, and this does nothing; one the system took hasn't.
            WindowEvent::PointerLeft {
                position: Some(at),
                kind,
                ..
            } => match kind {
                PointerKind::Touch(finger) => {
                    let pointer = self.finger(finger.into_raw(), at);
                    self.input(Input::PointerCancel(pointer));
                }
                _ => {
                    let pointer = self.mouse(at);
                    self.input(Input::PointerLeave(pointer));
                }
            },
            WindowEvent::ModifiersChanged(held) => {
                let held = held.state();
                let has = |key| held.contains(key);
                self.modifiers = Modifiers::NONE
                    .with_shift(has(ModifiersState::SHIFT))
                    .with_ctrl(has(ModifiersState::CONTROL))
                    .with_alt(has(ModifiersState::ALT))
                    .with_meta(has(ModifiersState::META));
            }
            WindowEvent::KeyboardInput { event, .. } => {
                let down = event.state == ElementState::Pressed;
                let text = event.text.as_deref().filter(|_| down);
                self.key(
                    &key_name(&event.logical_key),
                    &code_name(event.physical_key),
                    text,
                    down,
                    event.repeat,
                );
            }
            WindowEvent::Ime(Ime::Preedit(text, cursor)) => {
                self.composing = !text.is_empty();
                self.input(Input::Compose { text: &text, cursor });
            }
            WindowEvent::Ime(Ime::Commit(text)) => {
                self.composing = false;
                self.input(Input::Text(&text));
            }
            WindowEvent::Focused(false) => {
                self.input(Input::Blur);
            }
            _ => {}
        }
        if let Some(window) = &self.window {
            window.request_redraw();
        }
    }
}

impl App {
    fn input(&mut self, input: Input<'_>) -> Response {
        self.market.doc.input(User::FIRST, input)
    }

    fn now(&self) -> f64 {
        self.opened.elapsed().as_secs_f64()
    }

    /// A place on the window, in CSS pixels.
    fn at(&self, at: PhysicalPosition<f64>) -> (f32, f32) {
        let scale = self.window.as_ref().map_or(1.0, |window| window.scale_factor());
        ((at.x / scale) as f32, (at.y / scale) as f32)
    }

    fn finger(&self, id: usize, at: PhysicalPosition<f64>) -> Pointer {
        let (x, y) = self.at(at);
        Pointer::touch(id as u64, x, y).at_time(self.now())
    }

    fn mouse(&self, at: PhysicalPosition<f64>) -> Pointer {
        let (x, y) = self.at(at);
        Pointer::mouse(x, y).at_time(self.now())
    }

    fn press(&mut self, down: bool, at: PhysicalPosition<f64>, source: &ButtonSource) {
        let (pointer, touch) = match source {
            ButtonSource::Touch { finger_id, .. } => (self.finger(finger_id.into_raw(), at), true),
            _ => (self.mouse(at), false),
        };
        // Someone who put the keyboard away gets it back with a tap on the field they were in.
        if !down && touch && self.typing.is_some() && self.market.doc.text_input_under_tap(User::FIRST).is_some() {
            self.keyboard(false);
        }
        let button = Button::Primary;
        self.input(if down {
            Input::PointerDown { pointer, button }
        } else {
            Input::PointerUp { pointer, button }
        });
    }

    fn key(&mut self, key: &str, code: &str, text: Option<&str>, down: bool, repeat: bool) {
        let event = if down {
            KeyEvent::down(key, code)
        } else {
            KeyEvent::up(key, code)
        };
        self.input(Input::Key(event.with_mods(self.modifiers).repeated(repeat)));
        let typed = text.filter(|t| !self.modifiers.shortcut() && !self.composing && !t.contains(char::is_control));
        if let Some(text) = typed {
            self.input(Input::Text(text));
        }
    }

    /// Tells the page how much of the window the system's bars and keyboard cover, whether it's dark, and how large the user has text.
    fn follow_system(&mut self) {
        let Some(window) = &self.window else { return };
        let scale = window.scale_factor() as f32;
        let covered = window.safe_area();
        let areas = window.openharmony_app().avoid_areas();
        let keyboard = areas
            .get(&AvoidAreaType::Keyboard)
            .map_or(0, |area| area.bottom_rect.height);
        let bars = EdgeInsets {
            top: covered.top as f32 / scale,
            right: covered.right as f32 / scale,
            bottom: covered.bottom as f32 / scale,
            left: covered.left as f32 / scale,
        };
        let text_scale = window.config().font_size_scale as f32;
        let dark = window.theme() == Some(Theme::Dark);
        let doc = &mut self.market.doc;
        doc.set_env_variables(EnvVariables {
            safe_area_inset: EdgeInsets {
                bottom: bars.bottom.max(keyboard as f32 / scale),
                ..bars
            },
            safe_area_max_inset: bars,
            text_scale: if text_scale > 0.0 { text_scale } else { 1.0 },
            ..doc.env_variables()
        });
        doc.set_media_preferences(MediaPreferences {
            color_scheme: if dark { ColorScheme::Dark } else { ColorScheme::Light },
            ..doc.media_preferences()
        });
    }

    fn draw(&mut self) {
        self.follow_system();
        let now = self.now();
        let Some(window) = self.window.clone() else { return };
        let (size, scale) = (window.surface_size(), window.scale_factor() as f32);
        if size.width == 0 || size.height == 0 {
            return;
        }
        self.market.doc.set_time(now);
        let damage = self.market.update(Viewport {
            width: size.width as f32 / scale,
            height: size.height as f32 / scale,
            auto_height: false,
        });
        if let Some(screen) = &mut self.screen {
            screen.draw(&mut self.market.doc, damage, scale, (size.width, size.height));
        }
        self.keyboard(true);
        if let (Some(file), Some(list)) = (&self.file, self.market.news())
            && let Err(e) = std::fs::write(file, list)
        {
            log::error!("the list can't be kept: {e}");
        }
        if self.market.doc.is_animating() || self.screen.as_ref().is_some_and(Screen::is_stale) {
            window.request_redraw();
        }
    }

    /// Shows the phone's keyboard while a field is being typed into, if it's `wanted`, and puts it away otherwise.
    fn keyboard(&mut self, wanted: bool) {
        let Some(window) = &self.window else { return };
        let field = self.market.doc.text_input(User::FIRST).filter(|_| wanted);
        let caret = field.as_ref().map(|field| {
            let scale = window.scale_factor();
            let at = |css: f32| f64::from(css) * scale;
            let (place, size) = ((field.caret.x, field.caret.y), (field.caret.w, field.caret.h));
            let size = PhysicalSize::new(at(size.0).max(1.0), at(size.1));
            (PhysicalPosition::new(at(place.0), at(place.1)), size)
        });
        // Each word with the keyboard is a wait for it, so it only hears what's new.
        if caret == self.typing {
            return;
        }
        let was = std::mem::replace(&mut self.typing, caret);
        self.busy.set(caret.is_some());
        let asked = match (caret, field) {
            (Some((place, size)), Some(field)) => {
                let data = ImeRequestData::default().with_cursor_area(place.into(), size.into());
                if was.is_some() {
                    window.request_ime_update(ImeRequest::Update(data))
                } else {
                    let purpose = if field.hints.secret {
                        ImePurpose::Password
                    } else {
                        ImePurpose::Normal
                    };
                    let data = data.with_hint_and_purpose(ImeHint::NONE, purpose);
                    let can = ImeCapabilities::new().with_cursor_area().with_hint_and_purpose();
                    match ImeEnableRequest::new(can, data) {
                        Some(request) => window.request_ime_update(ImeRequest::Enable(request)),
                        None => Ok(()),
                    }
                }
            }
            _ => window.request_ime_update(ImeRequest::Disable),
        };
        if let Err(e) = asked {
            log::error!("the keyboard can't be asked for: {e}");
        }
    }
}

/// A key's meaning, as a browser names it.
fn key_name(key: &Key) -> String {
    match key {
        Key::Named(NamedKey::Meta) => "Meta".to_owned(),
        // The system's names are the web's.
        Key::Named(named) => format!("{named:?}"),
        Key::Character(c) => c.to_string(),
        Key::Dead(_) => "Dead".to_owned(),
        Key::Unidentified(_) => "Unidentified".to_owned(),
    }
}

/// Where a key is, as a browser names it.
fn code_name(key: PhysicalKey) -> String {
    match key {
        PhysicalKey::Code(code) => format!("{code:?}"),
        PhysicalKey::Unidentified(_) => String::new(),
    }
}
