//! What the window tells the page, taken out of the system's events so it can go to another thread: keys named as
//! a browser names them, the input method's composition, and files dragged over the window or dropped on it.

use std::path::PathBuf;
use std::time::Instant;

use crate::document::{Button, ColorScheme, EdgeInsets, ScreenDensity, User};
use winit::dpi::PhysicalSize;
use winit::event::{DeviceEvent, ElementState as Press, Ime, MouseButton, MouseScrollDelta, TouchPhase, WindowEvent};
use winit::keyboard::{Key, KeyCode, ModifiersState, NamedKey, PhysicalKey, SmolStr};
use winit::window::{ImePurpose, Theme, Window};

use crate::window::pads::PadEvent;
use crate::window::{density, system};

/// Files the system drags over the window, or dropped on it, not yet told to the page in full.
#[derive(Debug, Default)]
pub(crate) struct FileDrag {
    pub(crate) hovered: Vec<PathBuf>,
    /// Whether the page was told of the hovered files.
    pub(crate) told: bool,
    pub(crate) dropped: Vec<PathBuf>,
    pub(crate) dropped_at: Option<Instant>,
}

/// What the window tells the page, taken out of the system's events so it can go to another thread.
#[derive(Clone, Debug)]
pub(crate) enum Input {
    /// The window's inner size in device pixels, device pixels per CSS pixel, and the screen's density.
    Resized {
        size: (u32, u32),
        scale: f32,
        density: ScreenDensity,
    },
    /// The window moved, maybe to another screen: that screen's density.
    Density(ScreenDensity),
    Modifiers(ModifiersState),
    /// A key, named as a browser names it: `key` for what it means on the layout, `code` for where it is.
    Key {
        key: String,
        code: String,
        /// What it types, if anything.
        text: Option<SmolStr>,
        down: bool,
        repeat: bool,
    },
    Wheel(MouseScrollDelta),
    /// The mouse, in window pixels, or `None` when it left the window.
    Cursor(Option<(f32, f32)>),
    /// A mouse button going down or up.
    Button {
        button: Button,
        down: bool,
    },
    /// A finger on a touch screen, in window pixels, and how hard it presses (0 to 1) if the system knows.
    Touch {
        id: u64,
        phase: TouchPhase,
        at: (f32, f32),
        force: Option<f32>,
    },
    /// News of a player's gamepad.
    #[allow(dead_code, reason = "a build that reads no gamepads makes none")]
    Pad {
        user: User,
        event: PadEvent,
    },
    /// A touchpad's gesture, in window pixels: a pan, a pinch's scale, a rotation clockwise in degrees.
    Gesture {
        pan: (f32, f32),
        scale: f32,
        rotation: f32,
    },
    /// An input method's composition so far, and the bytes of it its cursor selects.
    Preedit(String, Option<(usize, usize)>),
    /// What an input method committed.
    Commit(String),
    /// The window lost the keyboard: presses let go unclicked.
    Blur,
    /// The window got the keyboard.
    Focused,
    /// A car's control knob left the page: nothing on it has the focus.
    #[cfg_attr(not(target_os = "android"), allow(dead_code))]
    Unfocus,
    /// The system's light or dark setting, as the window opened or since it changed.
    Scheme(ColorScheme),
    /// The window opened with the CPU drawing it, which clips at white.
    Clipped,
    /// How far in from each edge of the window the system's bars and cutouts reach, in device pixels.
    SafeArea(EdgeInsets),
    /// The text size the user asks the system for, over its usual size.
    TextScale(f32),
    /// The rest of the system's settings, as the window opened or since one changed.
    Settings(crate::window::settings::Settings),
    /// Whether the screen is round, and whether it's dimmed and seldom drawn: a watch's.
    Screen {
        round: bool,
        dimmed: bool,
    },
    /// A dial turned, as a watch's crown or bezel is: how far it scrolls, in CSS pixels, positive down.
    #[cfg_attr(not(target_os = "android"), allow(dead_code))]
    Dial(f32),
    /// The window's close button, or the system, asked it to close.
    CloseRequested,
    /// How far the mouse itself moved, in the system's units, whatever the cursor did.
    Motion(f64, f64),
    /// One of the files being dragged over the window (the system tells them one by one).
    HoveredFile(PathBuf),
    /// One of the files dropped on the window.
    DroppedFile(PathBuf),
    /// The files being dragged over the window left it.
    FileDragLeft,
    /// The system wants the window drawn again.
    Redraw,
}

impl Input {
    /// What `event` tells the page, if anything.
    pub(crate) fn of(event: &WindowEvent, window: &Window) -> Option<Input> {
        let resized = |size: PhysicalSize<u32>, scale: f64| Input::Resized {
            size: (size.width.max(1), size.height.max(1)),
            scale: scale as f32,
            density: density::of_window(window),
        };
        let gesture = |pan: (f32, f32), scale: f32, rotation: f32| Input::Gesture { pan, scale, rotation };
        Some(match event {
            WindowEvent::Resized(size) => resized(*size, window.scale_factor()),
            WindowEvent::ScaleFactorChanged { scale_factor, .. } => resized(system::size(window), *scale_factor),
            WindowEvent::Moved(_) => Input::Density(density::of_window(window)),
            WindowEvent::ModifiersChanged(m) => Input::Modifiers(m.state()),
            WindowEvent::KeyboardInput { event, .. } => Input::Key {
                key: key_name(&event.logical_key),
                code: code_name(event.physical_key),
                text: event.text.clone(),
                down: event.state == Press::Pressed,
                repeat: event.repeat,
            },
            WindowEvent::Ime(Ime::Preedit(text, cursor)) => Input::Preedit(text.clone(), *cursor),
            WindowEvent::Ime(Ime::Commit(text)) => Input::Commit(text.clone()),
            WindowEvent::Ime(Ime::Disabled) => Input::Preedit(String::new(), None),
            WindowEvent::MouseWheel { delta, .. } => Input::Wheel(*delta),
            WindowEvent::CursorMoved { position, .. } => Input::Cursor(Some((position.x as f32, position.y as f32))),
            WindowEvent::CursorLeft { .. } => Input::Cursor(None),
            WindowEvent::MouseInput { state, button, .. } => Input::Button {
                button: match button {
                    MouseButton::Left => Button::Primary,
                    MouseButton::Right => Button::Secondary,
                    MouseButton::Middle => Button::Middle,
                    MouseButton::Back => Button::Back,
                    MouseButton::Forward => Button::Forward,
                    MouseButton::Other(_) => return None,
                },
                down: *state == Press::Pressed,
            },
            WindowEvent::Touch(t) => Input::Touch {
                id: t.id,
                phase: t.phase,
                at: (t.location.x as f32, t.location.y as f32),
                force: t.force.map(|f| f.normalized().clamp(0.0, 1.0) as f32),
            },
            WindowEvent::PinchGesture { delta, .. } if delta.is_finite() => {
                gesture((0.0, 0.0), 1.0 + *delta as f32, 0.0)
            }
            // The system's rotations are counterclockwise; the page's, clockwise.
            WindowEvent::RotationGesture { delta, .. } => gesture((0.0, 0.0), 1.0, -*delta),
            WindowEvent::PanGesture { delta, .. } => gesture((delta.x, delta.y), 1.0, 0.0),
            WindowEvent::Focused(false) => Input::Blur,
            WindowEvent::Focused(true) => Input::Focused,
            WindowEvent::ThemeChanged(theme) => Input::scheme(*theme),
            WindowEvent::CloseRequested => Input::CloseRequested,
            WindowEvent::HoveredFile(path) => Input::HoveredFile(path.clone()),
            WindowEvent::DroppedFile(path) => Input::DroppedFile(path.clone()),
            WindowEvent::HoveredFileCancelled => Input::FileDragLeft,
            WindowEvent::RedrawRequested => Input::Redraw,
            _ => return None,
        })
    }
}

impl Input {
    pub(crate) fn scheme(theme: Theme) -> Input {
        Input::Scheme(match theme {
            Theme::Light => ColorScheme::Light,
            Theme::Dark => ColorScheme::Dark,
        })
    }

    /// The modifiers held after this input when `held` were before it, if it changes them: what a phone's keyboard
    /// tells only through the keys themselves.
    pub(crate) fn modifiers(&self, held: ModifiersState) -> Option<ModifiersState> {
        let now = match self {
            Input::Key { key, down, .. } => {
                let which = match key.as_str() {
                    "Shift" => ModifiersState::SHIFT,
                    "Control" => ModifiersState::CONTROL,
                    "Alt" => ModifiersState::ALT,
                    "Meta" => ModifiersState::SUPER,
                    _ => return None,
                };
                if *down { held | which } else { held & !which }
            }
            // Their keys are let go of elsewhere.
            Input::Blur => ModifiersState::empty(),
            _ => return None,
        };
        (now != held).then_some(now)
    }

    /// What a device's own event tells the app, if anything: how far the mouse moved.
    pub(crate) fn of_device(event: &DeviceEvent) -> Option<Input> {
        match event {
            DeviceEvent::MouseMotion { delta } => Some(Input::Motion(delta.0, delta.1)),
            _ => None,
        }
    }
}

/// A key's meaning as a browser's `KeyboardEvent.key` names it.
fn key_name(key: &Key) -> String {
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

/// Where a key is, as a browser's `KeyboardEvent.code` names it.
pub(crate) fn code_name(key: PhysicalKey) -> String {
    match key {
        PhysicalKey::Code(KeyCode::SuperLeft) => "MetaLeft".to_owned(),
        PhysicalKey::Code(KeyCode::SuperRight) => "MetaRight".to_owned(),
        PhysicalKey::Code(code) => format!("{code:?}"),
        PhysicalKey::Unidentified(_) => String::new(),
    }
}

/// What winit is told a field being typed into is for: a password, a field whose words aren't corrected (a
/// code, an address, a number: winit's nearest is a terminal's), or ordinary text. winit takes no more of
/// [`ruin::document::TextInputHints`] than this: the mode's keys, the Enter key's label and capitalizing are
/// the system keyboard's own on a desktop, and `inputmode=none` leaves the input method on there, as a
/// physical keyboard still types and composes.
pub(super) fn ime_purpose(hints: crate::document::TextInputHints) -> ImePurpose {
    if hints.secret {
        ImePurpose::Password
    } else if !hints.autocorrect {
        ImePurpose::Terminal
    } else {
        ImePurpose::Normal
    }
}
