//! Godot's input events as Ruin's: the mouse, the wheel, fingers, keys and the text they type, and gamepads, and the cursor
//! shape and clipboard back.

use godot::classes::control::CursorShape;
use godot::classes::{
    DisplayServer, Input as GodotInput, InputEvent, InputEventJoypadButton, InputEventJoypadMotion, InputEventKey,
    InputEventMouse, InputEventMouseButton, InputEventMouseMotion, InputEventScreenDrag, InputEventScreenTouch,
};
use godot::global::{JoyAxis, JoyButton, Key, MouseButton};
use godot::obj::EngineEnum;
use godot::prelude::*;
use ruin::{Button, Input, KeyEvent, Modifiers, PadAxis, PadButton, PadKind, Pointer, User, WHEEL_LINE};

pub struct InputResult {
    pub taken: bool,
    pub outcome: ruin::KeyOutcome,
}

/// Shows the buttons of gamepad `device` on the page, or of none.
pub fn show_pad(page: &mut crate::page::Page, device: Option<i32>) {
    if page.pad == device {
        return;
    }
    page.pad = device;
    let kind = device.map(|device| {
        let input = GodotInput::singleton();
        let info = input.get_joy_info(device);
        let id = |key: &str| {
            let id = info.get(key).and_then(|v| v.to_string().parse().ok());
            id.unwrap_or(0)
        };
        let name = input.get_joy_name(device).to_string();
        PadKind::identify(id("vendor_id"), id("product_id"), &name)
    });
    page.doc.set_pad(User::FIRST, kind);
}

/// Shows the buttons of a gamepad that's there: the one shown while it is, else the first.
pub fn find_pad(page: &mut crate::page::Page) {
    let pads = GodotInput::singleton().get_connected_joypads();
    let there = |device: i32| pads.iter_shared().any(|d| d == i64::from(device));
    let first = pads.iter_shared().next().and_then(|d| i32::try_from(d).ok());
    let device = page.pad.filter(|&d| there(d)).or(first);
    show_pad(page, device);
}

/// Whether Godot made `event` from another: the mouse from a touch (which it does unless a project says not to), or a
/// touch from the mouse.
pub fn is_emulated(event: &Gd<InputEvent>) -> bool {
    // InputEvent.DEVICE_ID_EMULATION.
    event.get_device() == -1
}

/// Whether `event`, of the mouse or a finger, is over something of the page's.
pub fn is_over_ui(page: &crate::page::Page, event: &Gd<InputEvent>, scale: f32) -> bool {
    let mouse = event.clone().try_cast::<InputEventMouse>().map(|m| m.get_position());
    let touch = event
        .clone()
        .try_cast::<InputEventScreenTouch>()
        .map(|t| t.get_position());
    let drag = event
        .clone()
        .try_cast::<InputEventScreenDrag>()
        .map(|d| d.get_position());
    let Ok(p) = mouse.or(touch).or(drag) else { return false };
    page.covers(p.x / scale, p.y / scale)
}

/// Presses the element of `page` that has the key or the gamepad's button in `event` as its `accesskey`: `None` for an event
/// that's neither.
pub fn press_access_key(page: &mut crate::page::Page, event: &Gd<InputEvent>) -> Option<InputResult> {
    if crate::touch::is_ours(event) {
        return None;
    }
    if let Ok(k) = event.clone().try_cast::<InputEventKey>() {
        let (key, code, mods) = (key_of(&k), code_name(k.get_physical_keycode()), mods_of(&k));
        let down = k.is_pressed().then(|| KeyEvent::down(&key, code))?;
        return Some(page.access_key(Input::Key(down.with_mods(mods).repeated(k.is_echo()))));
    }
    let b = event.clone().try_cast::<InputEventJoypadButton>().ok()?;
    let button = pad_button(b.get_button_index()).filter(|_| b.is_pressed())?;
    Some(page.access_key(Input::Pad { button, down: true }))
}

fn mods_of(k: &Gd<InputEventKey>) -> Modifiers {
    Modifiers::NONE
        .with_shift(k.is_shift_pressed())
        .with_ctrl(k.is_ctrl_pressed())
        .with_alt(k.is_alt_pressed())
        .with_meta(k.is_meta_pressed())
}

/// The character a key types.
fn typed_by(k: &Gd<InputEventKey>) -> Option<char> {
    char::from_u32(k.get_unicode()).filter(|c| !c.is_control())
}

fn key_of(k: &Gd<InputEventKey>) -> String {
    key_name(k.get_keycode(), typed_by(k))
}

/// Takes in what `event` says of what the player plays with, wherever in the game it goes.
pub fn follow(page: &mut crate::page::Page, event: &Gd<InputEvent>) {
    if crate::touch::is_ours(event) {
        return;
    }
    let mut playing = page.doc.playing(User::FIRST);
    if let Ok(k) = event.clone().try_cast::<InputEventKey>() {
        if k.is_pressed() {
            playing.take(&Input::Key(KeyEvent::down(&key_of(&k), "")));
        }
    } else if let Ok(b) = event.clone().try_cast::<InputEventJoypadButton>() {
        if b.is_pressed() {
            show_pad(page, Some(b.get_device()));
            playing = page.doc.playing(User::FIRST);
            playing.use_pad();
        }
    } else if let Ok(m) = event.clone().try_cast::<InputEventJoypadMotion>() {
        if m.get_axis_value().abs() >= 0.5 {
            show_pad(page, Some(m.get_device()));
            playing = page.doc.playing(User::FIRST);
            playing.use_pad();
        }
    } else if let Ok(t) = event.clone().try_cast::<InputEventScreenTouch>()
        && t.is_pressed()
        && !is_emulated(event)
    {
        let (pointer, button) = (Pointer::touch(0, 0.0, 0.0), Button::Primary);
        playing.take(&Input::PointerDown { pointer, button });
    }
    page.doc.set_playing(User::FIRST, playing);
}

/// Sends `event` to `doc`, with positions in the view's pixels turned into CSS pixels by `scale`: the responses
/// of what it sent (none for an event Ruin has no use for).
pub fn forward(doc: &mut crate::page::Page, event: &Gd<InputEvent>, scale: f32) -> Vec<InputResult> {
    let css = |p: Vector2| (p.x / scale, p.y / scale);
    if crate::touch::is_ours(event) {
        return Vec::new();
    }
    let finger = |index: i32, p: Vector2| {
        let (x, y) = css(p);
        Pointer::touch(u64::from(index.unsigned_abs()), x, y)
    };
    if let Ok(t) = event.clone().try_cast::<InputEventScreenTouch>() {
        let (pointer, button) = (finger(t.get_index(), t.get_position()), Button::Primary);
        return vec![doc.input(if t.is_canceled() {
            Input::PointerCancel(pointer)
        } else if t.is_pressed() {
            Input::PointerDown { pointer, button }
        } else {
            Input::PointerUp { pointer, button }
        })];
    }
    if let Ok(d) = event.clone().try_cast::<InputEventScreenDrag>() {
        return vec![doc.input(Input::PointerMove(finger(d.get_index(), d.get_position())))];
    }
    if let Ok(m) = event.clone().try_cast::<InputEventMouseMotion>() {
        let (x, y) = css(m.get_position());
        return vec![doc.input(Input::PointerMove(Pointer::mouse(x, y)))];
    }
    if let Ok(b) = event.clone().try_cast::<InputEventMouseButton>() {
        let (x, y) = css(b.get_position());
        let index = b.get_button_index();
        // A notch is `factor` of one on a touchpad's fine scrolling; 0 means a whole one.
        let notches = if b.get_factor() > 0.0 { b.get_factor() } else { 1.0 };
        let line = notches * WHEEL_LINE;
        let wheel = match index {
            MouseButton::WHEEL_UP => Some((0.0, -line)),
            MouseButton::WHEEL_DOWN => Some((0.0, line)),
            MouseButton::WHEEL_LEFT => Some((-line, 0.0)),
            MouseButton::WHEEL_RIGHT => Some((line, 0.0)),
            _ => None,
        };
        if let Some((dx, dy)) = wheel {
            if !b.is_pressed() {
                return Vec::new();
            }
            // Shift turns a vertical wheel sideways, as browsers on Windows and Linux do.
            let (dx, dy) = if b.is_shift_pressed() && dx == 0.0 {
                (dy, 0.0)
            } else {
                (dx, dy)
            };
            let moved = doc.input(Input::PointerMove(Pointer::mouse(x, y)));
            return vec![moved, doc.input(Input::Wheel { dx, dy })];
        }
        let button = match index {
            MouseButton::LEFT => Button::Primary,
            MouseButton::RIGHT => Button::Secondary,
            MouseButton::MIDDLE => Button::Middle,
            MouseButton::XBUTTON1 => Button::Back,
            MouseButton::XBUTTON2 => Button::Forward,
            _ => return Vec::new(),
        };
        let pointer = Pointer::mouse(x, y);
        let input = if b.is_pressed() {
            Input::PointerDown { pointer, button }
        } else {
            Input::PointerUp { pointer, button }
        };
        return vec![doc.input(input)];
    }
    if let Ok(k) = event.clone().try_cast::<InputEventKey>() {
        let (mods, typed, key) = (mods_of(&k), typed_by(&k), key_of(&k));
        let code = code_name(k.get_physical_keycode());
        let event = if k.is_pressed() {
            KeyEvent::down(&key, code)
        } else {
            KeyEvent::up(&key, code)
        };
        let mut out = vec![doc.input(Input::Key(event.with_mods(mods).repeated(k.is_echo())))];
        // The text a key types follows it, unless Ctrl or Command made it a shortcut.
        if let Some(c) = typed.filter(|_| k.is_pressed() && !mods.ctrl && !mods.meta) {
            let mut buf = [0u8; 4];
            out.push(doc.input(Input::Text(c.encode_utf8(&mut buf))));
        }
        return out;
    }
    if let Ok(b) = event.clone().try_cast::<InputEventJoypadButton>() {
        let down = b.is_pressed();
        if down {
            show_pad(doc, Some(b.get_device()));
        }
        return pad_button(b.get_button_index())
            .map(|button| doc.input(Input::Pad { button, down }))
            .into_iter()
            .collect();
    }
    if let Ok(m) = event.clone().try_cast::<InputEventJoypadMotion>() {
        let value = m.get_axis_value();
        if value.abs() >= 0.5 {
            show_pad(doc, Some(m.get_device()));
        }
        return pad_axis(m.get_axis())
            .map(|axis| doc.input(Input::Axis { axis, value }))
            .into_iter()
            .collect();
    }
    Vec::new()
}

fn pad_button(button: JoyButton) -> Option<PadButton> {
    Some(match button {
        JoyButton::A => PadButton::South,
        JoyButton::B => PadButton::East,
        JoyButton::X => PadButton::West,
        JoyButton::Y => PadButton::North,
        JoyButton::LEFT_SHOULDER => PadButton::LeftBumper,
        JoyButton::RIGHT_SHOULDER => PadButton::RightBumper,
        JoyButton::BACK => PadButton::Select,
        JoyButton::START => PadButton::Start,
        JoyButton::GUIDE => PadButton::Home,
        JoyButton::LEFT_STICK => PadButton::LeftStick,
        JoyButton::RIGHT_STICK => PadButton::RightStick,
        JoyButton::DPAD_UP => PadButton::Up,
        JoyButton::DPAD_DOWN => PadButton::Down,
        JoyButton::DPAD_LEFT => PadButton::Left,
        JoyButton::DPAD_RIGHT => PadButton::Right,
        _ => return None,
    })
}

fn pad_axis(axis: JoyAxis) -> Option<PadAxis> {
    Some(match axis {
        JoyAxis::LEFT_X => PadAxis::LeftX,
        JoyAxis::LEFT_Y => PadAxis::LeftY,
        JoyAxis::RIGHT_X => PadAxis::RightX,
        JoyAxis::RIGHT_Y => PadAxis::RightY,
        _ => return None,
    })
}

/// What a key means, as the UI Events spec names it: the character it types, or the key's name.
fn key_name(key: Key, typed: Option<char>) -> String {
    let named = match key {
        Key::ESCAPE => "Escape",
        Key::TAB | Key::BACKTAB => "Tab",
        Key::BACKSPACE => "Backspace",
        Key::ENTER | Key::KP_ENTER => "Enter",
        Key::INSERT => "Insert",
        Key::DELETE => "Delete",
        Key::PAUSE => "Pause",
        Key::PRINT => "PrintScreen",
        Key::HOME => "Home",
        Key::END => "End",
        Key::LEFT => "ArrowLeft",
        Key::UP => "ArrowUp",
        Key::RIGHT => "ArrowRight",
        Key::DOWN => "ArrowDown",
        Key::PAGEUP => "PageUp",
        Key::PAGEDOWN => "PageDown",
        Key::SHIFT => "Shift",
        Key::CTRL => "Control",
        Key::META => "Meta",
        Key::ALT => "Alt",
        Key::CAPSLOCK => "CapsLock",
        Key::NUMLOCK => "NumLock",
        Key::SCROLLLOCK => "ScrollLock",
        Key::MENU => "ContextMenu",
        k if (Key::F1.ord()..=Key::F12.ord()).contains(&k.ord()) => {
            return format!("F{}", k.ord() - Key::F1.ord() + 1);
        }
        _ => "",
    };
    if !named.is_empty() {
        return named.to_owned();
    }
    if let Some(c) = typed {
        return c.to_string();
    }
    // A shortcut's letter (Ctrl+A types nothing): Godot's key codes for letters and digits are their ASCII.
    match u8::try_from(key.ord()) {
        Ok(b) if b.is_ascii_alphanumeric() || b == b' ' => (b as char).to_ascii_lowercase().to_string(),
        _ => "Unidentified".to_owned(),
    }
}

/// Which key it is on a US keyboard, as the UI Events spec names it: Godot's physical key codes are the US
/// layout's.
fn code_name(key: Key) -> &'static str {
    const LETTERS: [&str; 26] = [
        "KeyA", "KeyB", "KeyC", "KeyD", "KeyE", "KeyF", "KeyG", "KeyH", "KeyI", "KeyJ", "KeyK", "KeyL", "KeyM", "KeyN",
        "KeyO", "KeyP", "KeyQ", "KeyR", "KeyS", "KeyT", "KeyU", "KeyV", "KeyW", "KeyX", "KeyY", "KeyZ",
    ];
    const DIGITS: [&str; 10] = [
        "Digit0", "Digit1", "Digit2", "Digit3", "Digit4", "Digit5", "Digit6", "Digit7", "Digit8", "Digit9",
    ];
    let ord = key.ord();
    if (Key::A.ord()..=Key::Z.ord()).contains(&ord) {
        return LETTERS[(ord - Key::A.ord()) as usize];
    }
    if (Key::KEY_0.ord()..=Key::KEY_9.ord()).contains(&ord) {
        return DIGITS[(ord - Key::KEY_0.ord()) as usize];
    }
    match key {
        Key::SPACE => "Space",
        Key::ENTER => "Enter",
        Key::KP_ENTER => "NumpadEnter",
        Key::TAB | Key::BACKTAB => "Tab",
        Key::BACKSPACE => "Backspace",
        Key::ESCAPE => "Escape",
        Key::DELETE => "Delete",
        Key::INSERT => "Insert",
        Key::HOME => "Home",
        Key::END => "End",
        Key::PAGEUP => "PageUp",
        Key::PAGEDOWN => "PageDown",
        Key::LEFT => "ArrowLeft",
        Key::RIGHT => "ArrowRight",
        Key::UP => "ArrowUp",
        Key::DOWN => "ArrowDown",
        Key::SHIFT => "ShiftLeft",
        Key::CTRL => "ControlLeft",
        Key::ALT => "AltLeft",
        Key::META => "MetaLeft",
        Key::MINUS => "Minus",
        Key::EQUAL => "Equal",
        Key::COMMA => "Comma",
        Key::PERIOD => "Period",
        Key::SLASH => "Slash",
        Key::SEMICOLON => "Semicolon",
        Key::APOSTROPHE => "Quote",
        Key::BRACKETLEFT => "BracketLeft",
        Key::BRACKETRIGHT => "BracketRight",
        Key::BACKSLASH => "Backslash",
        Key::QUOTELEFT => "Backquote",
        _ => "",
    }
}

/// Godot's cursor shape for a CSS `cursor` value.
pub fn cursor_shape(css: &str) -> CursorShape {
    match css {
        "pointer" => CursorShape::POINTING_HAND,
        "text" | "vertical-text" => CursorShape::IBEAM,
        "wait" => CursorShape::WAIT,
        "progress" => CursorShape::BUSY,
        "crosshair" | "cell" => CursorShape::CROSS,
        "move" | "all-scroll" => CursorShape::MOVE,
        "grab" | "grabbing" => CursorShape::DRAG,
        "not-allowed" | "no-drop" => CursorShape::FORBIDDEN,
        "help" | "context-menu" => CursorShape::HELP,
        "ew-resize" | "e-resize" | "w-resize" | "col-resize" => CursorShape::HSIZE,
        "ns-resize" | "n-resize" | "s-resize" | "row-resize" => CursorShape::VSIZE,
        "nesw-resize" | "ne-resize" | "sw-resize" => CursorShape::BDIAGSIZE,
        "nwse-resize" | "nw-resize" | "se-resize" => CursorShape::FDIAGSIZE,
        _ => CursorShape::ARROW,
    }
}

/// The system clipboard, through Godot's DisplayServer, for [`Document::set_clipboard`].
pub struct GodotClipboard;

impl ruin::Clipboard for GodotClipboard {
    fn get_text(&mut self) -> Option<String> {
        let ds = DisplayServer::singleton();
        ds.clipboard_has().then(|| ds.clipboard_get().to_string())
    }

    fn set_text(&mut self, text: &str) {
        DisplayServer::singleton().clipboard_set(text);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_have_their_ui_events_names() {
        assert_eq!(key_name(Key::LEFT, None), "ArrowLeft");
        assert_eq!(key_name(Key::F5, None), "F5");
        assert_eq!(key_name(Key::A, Some('A')), "A");
        assert_eq!(key_name(Key::A, None), "a");
        assert_eq!(key_name(Key::NONE, None), "Unidentified");
        assert_eq!(code_name(Key::Q), "KeyQ");
        assert_eq!(code_name(Key::KEY_7), "Digit7");
        assert_eq!(code_name(Key::SPACE), "Space");
    }

    #[test]
    fn pads_map_to_the_standard_layout() {
        assert_eq!(pad_button(JoyButton::A), Some(PadButton::South));
        assert_eq!(pad_button(JoyButton::DPAD_LEFT), Some(PadButton::Left));
        assert_eq!(pad_button(JoyButton::PADDLE1), None);
        assert_eq!(pad_axis(JoyAxis::LEFT_Y), Some(PadAxis::LeftY));
        assert_eq!(pad_axis(JoyAxis::TRIGGER_LEFT), None);
    }

    #[test]
    fn cursors_map_to_shapes() {
        assert_eq!(cursor_shape("pointer"), CursorShape::POINTING_HAND);
        assert_eq!(cursor_shape("auto"), CursorShape::ARROW);
    }
}
