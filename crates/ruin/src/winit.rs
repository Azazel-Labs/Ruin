//! A page in a winit window of your own, in two calls: [`WindowInput::input`] gives the page what the window hears, and
//! [`WindowInput::show`] gives the window the cursor and the input method the page wants. (`ruin::window` opens a
//! window that does all of this itself.)
//!
//! ```no_run
//! use ruin::winit::WindowInput;
//! use ruin::winit::winit::{event::WindowEvent, window::Window};
//! use ruin::{Document, Viewport};
//!
//! struct Game { window: Window, page: Document, input: WindowInput, start: std::time::Instant }
//!
//! impl Game {
//!     // From your ApplicationHandler's `window_event`.
//!     fn window_event(&mut self, event: &WindowEvent) {
//!         let heard = self.input.input(&mut self.page, event);
//!         if !heard.taken {
//!             // The page has no use for it: it's the game's.
//!         }
//!     }
//!
//!     fn frame(&mut self) {
//!         let size = self.window.inner_size().to_logical(self.window.scale_factor());
//!         self.page.set_time(self.start.elapsed().as_secs_f64());
//!         self.page.update(Viewport { width: size.width, height: size.height, auto_height: false });
//!         self.input.show(&self.page, &self.window);
//!         // Draw it: `ruin::gpu::Renderer::update` with a wgpu device.
//!     }
//! }
//! ```

pub use winit;

use winit::dpi::{PhysicalPosition, PhysicalSize};
use winit::event::{ElementState, Ime, MouseButton, MouseScrollDelta, TouchPhase, WindowEvent};
use winit::keyboard::{Key, KeyCode, ModifiersState, NamedKey, PhysicalKey};
use winit::window::{CursorIcon, ImePurpose, Window};

use crate::document::{
    Button, Document, Gesture, Input, InputMode, KeyEvent, KeyOutcome, Modifiers, Pointer, Response, TextInputHints,
    User, WHEEL_LINE,
};

/// Whether this is a phone, which has no other keyboard than its input method's.
pub(crate) const PHONE: bool = cfg!(any(target_os = "android", target_os = "ios"));

/// What a window told a page so far, and what the page asked of the window: one for each page in a window.
#[derive(Clone, Debug)]
pub struct WindowInput {
    /// The window's pixels for each of the page's: the window's scale factor, which it follows. For a page you zoom,
    /// set it after each [`WindowEvent::ScaleFactorChanged`] too.
    pub scale: f32,
    /// Where the page's top left corner is in the window, in the window's pixels: (0, 0) unless you draw it elsewhere,
    /// or scrolled.
    pub origin: (f32, f32),
    /// Whose mouse, keyboard and fingers they are.
    pub user: User,
    cursor: Option<(f32, f32)>,
    modifiers: ModifiersState,
    composing: bool,
    shown: String,
    asked: Option<Asked>,
}

/// What the window's input method was asked for.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Asked {
    purpose: ImePurpose,
    on: bool,
    /// The caret's place in the window, and its size.
    caret: (i32, i32, u32, u32),
}

impl WindowInput {
    /// For a page that fills a window whose [`scale_factor`](Window::scale_factor) is `scale_factor`.
    pub fn new(scale_factor: f64) -> WindowInput {
        WindowInput {
            scale: scale_factor as f32,
            origin: (0.0, 0.0),
            user: User::FIRST,
            cursor: None,
            modifiers: ModifiersState::empty(),
            composing: false,
            shown: String::new(),
            asked: None,
        }
    }

    /// Gives `page` what `event` tells it: the mouse, wheel, fingers and a touchpad's gestures, keys and what they
    /// type, an input method's text, and the window losing the keyboard. Set the page's time first
    /// ([`Document::set_time`]), which tells a double click from two.
    ///
    /// The answer's `taken` says whether the page had a use for it, or it's the game's, and `outcome` what's yours to
    /// do: the page has [`Document::set_clipboard`] for copying and pasting. What the page has no part in is not taken:
    /// the window's size, say, and files dragged over it, which winit tells without their place.
    pub fn input(&mut self, page: &mut Document, event: &WindowEvent) -> Response {
        let user = self.user;
        match event {
            WindowEvent::ScaleFactorChanged { scale_factor, .. } => {
                self.scale = *scale_factor as f32;
                Response::IGNORED
            }
            WindowEvent::ModifiersChanged(m) => {
                self.modifiers = m.state();
                Response::IGNORED
            }
            WindowEvent::KeyboardInput { event, .. } => {
                let (key, code) = (key_name(&event.logical_key), code_name(event.physical_key));
                let down = event.state == ElementState::Pressed;
                self.key(page, &key, &code, event.text.as_deref(), down, event.repeat)
            }
            WindowEvent::Ime(Ime::Preedit(text, cursor)) => self.compose(page, text, *cursor),
            WindowEvent::Ime(Ime::Disabled) => self.compose(page, "", None),
            WindowEvent::Ime(Ime::Commit(text)) => {
                self.composing = false;
                page.input(user, Input::Text(text))
            }
            WindowEvent::Ime(Ime::Enabled) => Response::IGNORED,
            WindowEvent::MouseWheel { delta, .. } => {
                let (dx, dy) = wheel(*delta, self.scale);
                page.input(user, Input::Wheel { dx, dy })
            }
            WindowEvent::CursorMoved { position, .. } => {
                let (x, y) = self.on_page(position.x, position.y);
                self.cursor = Some((x, y));
                page.input(user, Input::PointerMove(Pointer::mouse(x, y)))
            }
            WindowEvent::CursorLeft { .. } => {
                let (x, y) = self.cursor.take().unwrap_or_default();
                page.input(user, Input::PointerLeave(Pointer::mouse(x, y)))
            }
            WindowEvent::MouseInput { state, button, .. } => {
                let (Some((x, y)), Some(button)) = (self.cursor, mouse_button(*button)) else {
                    return Response::IGNORED;
                };
                let pointer = Pointer::mouse(x, y);
                page.input(
                    user,
                    match state {
                        ElementState::Pressed => Input::PointerDown { pointer, button },
                        ElementState::Released => Input::PointerUp { pointer, button },
                    },
                )
            }
            WindowEvent::Touch(t) => {
                let (x, y) = self.on_page(t.location.x, t.location.y);
                let mut pointer = Pointer::touch(t.id, x, y);
                if let Some(force) = t.force {
                    pointer = pointer.with_pressure(force.normalized().clamp(0.0, 1.0) as f32);
                }
                let button = Button::Primary;
                page.input(
                    user,
                    match t.phase {
                        TouchPhase::Started => Input::PointerDown { pointer, button },
                        TouchPhase::Moved => Input::PointerMove(pointer),
                        TouchPhase::Ended => Input::PointerUp { pointer, button },
                        TouchPhase::Cancelled => Input::PointerCancel(pointer),
                    },
                )
            }
            WindowEvent::PinchGesture { delta, .. } if delta.is_finite() => {
                self.gesture(page, |g| g.with_scale(1.0 + *delta as f32))
            }
            // The system's turns are counterclockwise; the page's, clockwise.
            WindowEvent::RotationGesture { delta, .. } => self.gesture(page, |g| g.with_rotation(-*delta)),
            WindowEvent::PanGesture { delta, .. } => {
                let s = self.scale;
                self.gesture(page, |g| g.with_pan(delta.x / s, delta.y / s))
            }
            WindowEvent::Focused(false) => {
                self.composing = false;
                page.input(user, Input::Blur)
            }
            _ => Response::IGNORED,
        }
    }

    /// Gives `window` what `page` wants of it, when that changed: the mouse's cursor, and the input method, on at the
    /// caret while a field is being typed into. Call it after the page's update. Only one page of a window can have
    /// these: the one under the mouse, say.
    pub fn show(&mut self, page: &Document, window: &Window) {
        let cursor = page.cursor(self.user);
        if cursor != self.shown {
            window.set_cursor_visible(cursor != "none");
            if cursor != "none" {
                window.set_cursor(cursor.parse::<CursorIcon>().unwrap_or_default());
            }
            self.shown.clear();
            self.shown.push_str(cursor);
        }
        let asks = self.asks(page);
        if asks == self.asked {
            return;
        }
        let kind = |a: Option<Asked>| a.map(|a| (a.purpose, a.on));
        if kind(asks) != kind(self.asked) {
            window.set_ime_allowed(asks.is_some_and(|a| a.on));
            if let Some(a) = asks {
                window.set_ime_purpose(a.purpose);
            }
        }
        if let Some(Asked { on: true, caret, .. }) = asks {
            let (x, y, w, h) = caret;
            window.set_ime_cursor_area(PhysicalPosition::new(x, y), PhysicalSize::new(w, h));
        }
        self.asked = asks;
    }

    /// What `page` wants of the input method, while a field is being typed into.
    fn asks(&self, page: &Document) -> Option<Asked> {
        let typing = page.text_input(self.user)?;
        // A phone's is the keyboard on the screen, which the field can ask not to have.
        if PHONE && typing.hints.mode == InputMode::None {
            return None;
        }
        let (s, (left, top), c) = (self.scale, self.origin, typing.caret);
        let purpose = ime_purpose(typing.hints);
        Some(Asked {
            purpose,
            // A password is typed, not composed.
            on: PHONE || purpose != ImePurpose::Password,
            caret: (
                (left + c.x * s).round() as i32,
                (top + c.y * s).round() as i32,
                (c.w * s).ceil().max(1.0) as u32,
                (c.h * s).ceil().max(1.0) as u32,
            ),
        })
    }

    fn on_page(&self, x: f64, y: f64) -> (f32, f32) {
        let (left, top) = self.origin;
        ((x as f32 - left) / self.scale, (y as f32 - top) / self.scale)
    }

    fn gesture(&self, page: &mut Document, with: impl Fn(Gesture) -> Gesture) -> Response {
        let Some((x, y)) = self.cursor else {
            return Response::IGNORED;
        };
        page.input(self.user, Input::Gesture(with(Gesture::at(x, y))))
    }

    fn compose(&mut self, page: &mut Document, text: &str, cursor: Option<(usize, usize)>) -> Response {
        let r = page.input(self.user, Input::Compose { text, cursor });
        self.composing = !text.is_empty() && r.taken;
        r
    }

    /// A key, and then what it types.
    fn key(
        &mut self,
        page: &mut Document,
        key: &str,
        code: &str,
        text: Option<&str>,
        down: bool,
        repeat: bool,
    ) -> Response {
        // Where the system tells of modifiers only by their keys.
        if PHONE {
            self.modifiers = modifiers_after(self.modifiers, key, down).unwrap_or(self.modifiers);
        }
        let mods = modifiers(self.modifiers);
        let event = if down {
            KeyEvent::down(key, code)
        } else {
            KeyEvent::up(key, code)
        };
        let pressed = page.input(self.user, Input::Key(event.with_mods(mods).repeated(repeat)));
        let Some(text) = typed(text, key, down, mods, self.composing) else {
            return pressed;
        };
        let mut r = page.input(self.user, Input::Text(text));
        r.taken |= pressed.taken;
        if r.outcome == KeyOutcome::Ignored {
            r.outcome = pressed.outcome;
        }
        r
    }
}

/// winit's modifiers as the page has them.
pub(crate) fn modifiers(m: ModifiersState) -> Modifiers {
    Modifiers::NONE
        .with_shift(m.shift_key())
        .with_ctrl(m.control_key())
        .with_alt(m.alt_key())
        .with_meta(m.super_key())
}

/// The modifiers held once `key` went down or up, when `held` were before it. `None` if it's no modifier.
pub(crate) fn modifiers_after(held: ModifiersState, key: &str, down: bool) -> Option<ModifiersState> {
    let which = match key {
        "Shift" => ModifiersState::SHIFT,
        "Control" => ModifiersState::CONTROL,
        "Alt" => ModifiersState::ALT,
        "Meta" => ModifiersState::SUPER,
        _ => return None,
    };
    Some(if down { held | which } else { held & !which })
}

/// The part of a key's `text` that goes to the page after the key: none for a shortcut, or for a key that's part of an
/// input method's composition, which commits its own.
pub(crate) fn typed<'a>(
    text: Option<&'a str>,
    key: &str,
    down: bool,
    mods: Modifiers,
    composing: bool,
) -> Option<&'a str> {
    text.filter(|t| down && !mods.shortcut() && !composing && key != "Process" && !t.chars().any(char::is_control))
}

/// How far a wheel scrolls the page, in its own pixels. The system's are positive up; the page's, down.
pub(crate) fn wheel(delta: MouseScrollDelta, scale: f32) -> (f32, f32) {
    match delta {
        MouseScrollDelta::LineDelta(x, y) => (-x * WHEEL_LINE, -y * WHEEL_LINE),
        MouseScrollDelta::PixelDelta(p) => (-p.x as f32 / scale, -p.y as f32 / scale),
    }
}

/// `None` for a button that the page knows nothing of.
pub fn mouse_button(button: MouseButton) -> Option<Button> {
    Some(match button {
        MouseButton::Left => Button::Primary,
        MouseButton::Right => Button::Secondary,
        MouseButton::Middle => Button::Middle,
        MouseButton::Back => Button::Back,
        MouseButton::Forward => Button::Forward,
        MouseButton::Other(_) => return None,
    })
}

/// A key's meaning as the page takes it ([`KeyEvent::key`]) and a browser's `KeyboardEvent.key` names it.
pub fn key_name(key: &Key) -> String {
    match key {
        Key::Named(NamedKey::Space) => " ".to_owned(),
        Key::Named(NamedKey::Super | NamedKey::Meta) => "Meta".to_owned(),
        // The system's names are the web's.
        Key::Named(named) => format!("{named:?}"),
        // iOS types its keyboard's Return as the character it adds.
        Key::Character(c) if c == "\n" => "Enter".to_owned(),
        Key::Character(c) => c.to_string(),
        Key::Dead(_) => "Dead".to_owned(),
        Key::Unidentified(_) => "Unidentified".to_owned(),
    }
}

/// Where a key is, as the page takes it ([`KeyEvent::code`]) and a browser's `KeyboardEvent.code` names it. Empty for a
/// key winit doesn't know.
pub fn code_name(key: PhysicalKey) -> String {
    match key {
        PhysicalKey::Code(KeyCode::SuperLeft) => "MetaLeft".to_owned(),
        PhysicalKey::Code(KeyCode::SuperRight) => "MetaRight".to_owned(),
        PhysicalKey::Code(code) => format!("{code:?}"),
        PhysicalKey::Unidentified(_) => String::new(),
    }
}

/// What winit is told a field being typed into is for: a password, a field whose words aren't corrected (a
/// code, an address, a number: winit's nearest is a terminal's), or ordinary text. winit takes no more of
/// [`TextInputHints`] than this: the mode's keys, the Enter key's label and capitalizing are
/// the system keyboard's own on a desktop, and `inputmode=none` leaves the input method on there, as a
/// physical keyboard still types and composes.
pub(crate) fn ime_purpose(hints: TextInputHints) -> ImePurpose {
    if hints.secret {
        ImePurpose::Password
    } else if !hints.autocorrect {
        ImePurpose::Terminal
    } else {
        ImePurpose::Normal
    }
}

#[cfg(test)]
mod tests;
