//! What Bevy calls keys, buttons and sticks, in Ruin's terms.

use bevy::input::keyboard::{Key, KeyCode};
use bevy::input::mouse::MouseButton;
use bevy::prelude::{GamepadAxis, GamepadButton};
use ruin::{Button, PadAxis, PadButton};

/// What a key means, as a browser's `KeyboardEvent.key` names it.
pub(super) fn key(key: &Key) -> String {
    match key {
        Key::Character(c) => c.to_string(),
        Key::Space => " ".to_owned(),
        Key::Super | Key::Meta => "Meta".to_owned(),
        Key::Dead(_) => "Dead".to_owned(),
        Key::Unidentified(_) => "Unidentified".to_owned(),
        // The rest have the web's names.
        named => format!("{named:?}"),
    }
}

/// Where a key is, as a browser's `KeyboardEvent.code` names it: empty when the system can't say.
pub(super) fn code(code: KeyCode) -> String {
    match code {
        KeyCode::Unidentified(_) => String::new(),
        KeyCode::SuperLeft => "MetaLeft".to_owned(),
        KeyCode::SuperRight => "MetaRight".to_owned(),
        code => format!("{code:?}"),
    }
}

pub(super) fn button(button: MouseButton) -> Option<Button> {
    Some(match button {
        MouseButton::Left => Button::Primary,
        MouseButton::Right => Button::Secondary,
        MouseButton::Middle => Button::Middle,
        MouseButton::Back => Button::Back,
        MouseButton::Forward => Button::Forward,
        MouseButton::Other(_) => return None,
    })
}

pub(super) fn pad_button(button: GamepadButton) -> Option<PadButton> {
    Some(match button {
        GamepadButton::South => PadButton::South,
        GamepadButton::East => PadButton::East,
        GamepadButton::North => PadButton::North,
        GamepadButton::West => PadButton::West,
        // Bevy's triggers are numbered from the top: the first is the bumper.
        GamepadButton::LeftTrigger => PadButton::LeftBumper,
        GamepadButton::RightTrigger => PadButton::RightBumper,
        GamepadButton::LeftTrigger2 => PadButton::LeftTrigger,
        GamepadButton::RightTrigger2 => PadButton::RightTrigger,
        GamepadButton::Select => PadButton::Select,
        GamepadButton::Start => PadButton::Start,
        GamepadButton::Mode => PadButton::Home,
        GamepadButton::LeftThumb => PadButton::LeftStick,
        GamepadButton::RightThumb => PadButton::RightStick,
        GamepadButton::DPadUp => PadButton::Up,
        GamepadButton::DPadDown => PadButton::Down,
        GamepadButton::DPadLeft => PadButton::Left,
        GamepadButton::DPadRight => PadButton::Right,
        _ => return None,
    })
}

/// A stick's axis, and what to multiply its value by: up is positive in Bevy, and down in Ruin, as in a browser.
pub(super) fn pad_axis(axis: GamepadAxis) -> Option<(PadAxis, f32)> {
    Some(match axis {
        GamepadAxis::LeftStickX => (PadAxis::LeftX, 1.0),
        GamepadAxis::LeftStickY => (PadAxis::LeftY, -1.0),
        GamepadAxis::RightStickX => (PadAxis::RightX, 1.0),
        GamepadAxis::RightStickY => (PadAxis::RightY, -1.0),
        _ => return None,
    })
}
