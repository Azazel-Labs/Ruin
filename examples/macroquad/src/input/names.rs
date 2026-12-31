//! macroquad's keys and buttons, by the names a browser gives them.

use macroquad::miniquad::{KeyCode, KeyMods, MouseButton};
use ruin::{Button, Modifiers};

pub(super) fn button(button: MouseButton) -> Option<Button> {
    match button {
        MouseButton::Left => Some(Button::Primary),
        MouseButton::Middle => Some(Button::Middle),
        MouseButton::Right => Some(Button::Secondary),
        MouseButton::Unknown => None,
    }
}

/// The modifier keys held once `key` went down or came up, of which `before` were held. macroquad's `mods` are from
/// before that on some platforms and after it on others, and on the web leave out the Command key.
pub(super) fn modifiers(before: Modifiers, key: KeyCode, mods: KeyMods, down: bool) -> Modifiers {
    use KeyCode as K;
    let meta = mods.logo || (super::WEB && before.meta);
    let mut now = Modifiers::NONE
        .with_shift(mods.shift)
        .with_ctrl(mods.ctrl)
        .with_alt(mods.alt)
        .with_meta(meta);
    match key {
        K::LeftShift | K::RightShift => now.shift = down,
        K::LeftControl | K::RightControl => now.ctrl = down,
        K::LeftAlt | K::RightAlt => now.alt = down,
        K::LeftSuper | K::RightSuper => now.meta = down,
        _ => {}
    }
    now
}

/// What `key` typed on the web, where macroquad's JavaScript has the quote and slash keys type `'` and `/` with Shift
/// held too.
pub(super) fn web_char(c: char, key: Option<KeyCode>, shift: bool) -> char {
    match (c, key) {
        ('\'', Some(KeyCode::Apostrophe)) if shift => '"',
        ('/', Some(KeyCode::Slash)) if shift => '?',
        _ => c,
    }
}

/// A key's `key` and `code`, as a browser's keyboard event has them. macroquad says which key it is by its place on a
/// US keyboard, whatever the layout, so that's whose `key` this has: what's typed comes as text of its own.
pub(super) fn key(key: KeyCode, shift: bool) -> (&'static str, &'static str) {
    use KeyCode as K;
    let types = |plain, shifted, code| (if shift { shifted } else { plain }, code);
    match key {
        K::A => types("a", "A", "KeyA"),
        K::B => types("b", "B", "KeyB"),
        K::C => types("c", "C", "KeyC"),
        K::D => types("d", "D", "KeyD"),
        K::E => types("e", "E", "KeyE"),
        K::F => types("f", "F", "KeyF"),
        K::G => types("g", "G", "KeyG"),
        K::H => types("h", "H", "KeyH"),
        K::I => types("i", "I", "KeyI"),
        K::J => types("j", "J", "KeyJ"),
        K::K => types("k", "K", "KeyK"),
        K::L => types("l", "L", "KeyL"),
        K::M => types("m", "M", "KeyM"),
        K::N => types("n", "N", "KeyN"),
        K::O => types("o", "O", "KeyO"),
        K::P => types("p", "P", "KeyP"),
        K::Q => types("q", "Q", "KeyQ"),
        K::R => types("r", "R", "KeyR"),
        K::S => types("s", "S", "KeyS"),
        K::T => types("t", "T", "KeyT"),
        K::U => types("u", "U", "KeyU"),
        K::V => types("v", "V", "KeyV"),
        K::W => types("w", "W", "KeyW"),
        K::X => types("x", "X", "KeyX"),
        K::Y => types("y", "Y", "KeyY"),
        K::Z => types("z", "Z", "KeyZ"),
        K::Key0 => types("0", ")", "Digit0"),
        K::Key1 => types("1", "!", "Digit1"),
        K::Key2 => types("2", "@", "Digit2"),
        K::Key3 => types("3", "#", "Digit3"),
        K::Key4 => types("4", "$", "Digit4"),
        K::Key5 => types("5", "%", "Digit5"),
        K::Key6 => types("6", "^", "Digit6"),
        K::Key7 => types("7", "&", "Digit7"),
        K::Key8 => types("8", "*", "Digit8"),
        K::Key9 => types("9", "(", "Digit9"),
        K::Space => types(" ", " ", "Space"),
        K::Apostrophe => types("'", "\"", "Quote"),
        K::Comma => types(",", "<", "Comma"),
        K::Minus => types("-", "_", "Minus"),
        K::Period => types(".", ">", "Period"),
        K::Slash => types("/", "?", "Slash"),
        K::Semicolon => types(";", ":", "Semicolon"),
        K::Equal => types("=", "+", "Equal"),
        K::LeftBracket => types("[", "{", "BracketLeft"),
        K::Backslash => types("\\", "|", "Backslash"),
        K::RightBracket => types("]", "}", "BracketRight"),
        K::GraveAccent => types("`", "~", "Backquote"),
        K::Escape => ("Escape", "Escape"),
        K::Enter => ("Enter", "Enter"),
        K::Tab => ("Tab", "Tab"),
        K::Backspace => ("Backspace", "Backspace"),
        K::Insert => ("Insert", "Insert"),
        K::Delete => ("Delete", "Delete"),
        K::Right => ("ArrowRight", "ArrowRight"),
        K::Left => ("ArrowLeft", "ArrowLeft"),
        K::Down => ("ArrowDown", "ArrowDown"),
        K::Up => ("ArrowUp", "ArrowUp"),
        K::PageUp => ("PageUp", "PageUp"),
        K::PageDown => ("PageDown", "PageDown"),
        K::Home => ("Home", "Home"),
        K::End => ("End", "End"),
        K::CapsLock => ("CapsLock", "CapsLock"),
        K::ScrollLock => ("ScrollLock", "ScrollLock"),
        K::NumLock => ("NumLock", "NumLock"),
        K::PrintScreen => ("PrintScreen", "PrintScreen"),
        K::Pause => ("Pause", "Pause"),
        K::F1 => ("F1", "F1"),
        K::F2 => ("F2", "F2"),
        K::F3 => ("F3", "F3"),
        K::F4 => ("F4", "F4"),
        K::F5 => ("F5", "F5"),
        K::F6 => ("F6", "F6"),
        K::F7 => ("F7", "F7"),
        K::F8 => ("F8", "F8"),
        K::F9 => ("F9", "F9"),
        K::F10 => ("F10", "F10"),
        K::F11 => ("F11", "F11"),
        K::F12 => ("F12", "F12"),
        K::F13 => ("F13", "F13"),
        K::F14 => ("F14", "F14"),
        K::F15 => ("F15", "F15"),
        K::F16 => ("F16", "F16"),
        K::F17 => ("F17", "F17"),
        K::F18 => ("F18", "F18"),
        K::F19 => ("F19", "F19"),
        K::F20 => ("F20", "F20"),
        K::F21 => ("F21", "F21"),
        K::F22 => ("F22", "F22"),
        K::F23 => ("F23", "F23"),
        K::F24 => ("F24", "F24"),
        K::Kp0 => ("0", "Numpad0"),
        K::Kp1 => ("1", "Numpad1"),
        K::Kp2 => ("2", "Numpad2"),
        K::Kp3 => ("3", "Numpad3"),
        K::Kp4 => ("4", "Numpad4"),
        K::Kp5 => ("5", "Numpad5"),
        K::Kp6 => ("6", "Numpad6"),
        K::Kp7 => ("7", "Numpad7"),
        K::Kp8 => ("8", "Numpad8"),
        K::Kp9 => ("9", "Numpad9"),
        K::KpDecimal => (".", "NumpadDecimal"),
        K::KpDivide => ("/", "NumpadDivide"),
        K::KpMultiply => ("*", "NumpadMultiply"),
        K::KpSubtract => ("-", "NumpadSubtract"),
        K::KpAdd => ("+", "NumpadAdd"),
        K::KpEnter => ("Enter", "NumpadEnter"),
        K::KpEqual => ("=", "NumpadEqual"),
        K::LeftShift => ("Shift", "ShiftLeft"),
        K::LeftControl => ("Control", "ControlLeft"),
        K::LeftAlt => ("Alt", "AltLeft"),
        K::LeftSuper => ("Meta", "MetaLeft"),
        K::RightShift => ("Shift", "ShiftRight"),
        K::RightControl => ("Control", "ControlRight"),
        K::RightAlt => ("Alt", "AltRight"),
        K::RightSuper => ("Meta", "MetaRight"),
        K::Menu => ("ContextMenu", "ContextMenu"),
        // Android's back button closes what Escape does.
        K::Back => ("Escape", "BrowserBack"),
        K::World1 | K::World2 | K::F25 | K::Unknown => ("Unidentified", ""),
    }
}
