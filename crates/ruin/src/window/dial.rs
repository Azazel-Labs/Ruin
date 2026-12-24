//! A dial the user turns to scroll: a watch's crown or bezel, on Wear OS. Android tells an app of it as a scroll of a
//! rotary encoder, which winit takes in and drops, so where there's a dial the window reads the app's input itself, ahead
//! of winit: the dial, and with it the fingers and keys that come in the same queue.

use std::sync::OnceLock;

use winit::event::TouchPhase;
use winit::keyboard::SmolStr;
use winit::platform::android::activity::input::{
    Axis, InputEvent, KeyAction, KeyEvent, KeyMapChar, Keycode, MotionAction, MotionEvent, Source,
};
use winit::platform::android::activity::ndk::configuration::UiModeType;
use winit::platform::android::activity::{AndroidApp, InputStatus};

use crate::window::android;
use crate::window::input::Input;

/// How far a whole step of a dial scrolls, in CSS pixels: what Android's own lists do.
const STEP: f32 = 64.0;

/// Whether the app runs on something with a dial, which it does or doesn't for good.
fn has_dial(app: &AndroidApp) -> bool {
    static DIAL: OnceLock<bool> = OnceLock::new();
    *DIAL.get_or_init(|| app.config().ui_mode_type() == UiModeType::Watch)
}

/// What the dial, screen and buttons did since the last call: nothing where there's no dial, as winit reads the input
/// there. On the window's thread, before winit reads the queue.
pub(crate) fn input() -> Vec<Input> {
    let mut heard = Vec::new();
    let Some(app) = android::app().filter(has_dial) else {
        return heard;
    };
    // There's no queue while the app has no window.
    let Ok(mut events) = app.input_events_iter() else {
        return heard;
    };
    while events.next(|event| match event {
        InputEvent::MotionEvent(motion) => {
            moved(motion, &mut heard);
            InputStatus::Handled
        }
        InputEvent::KeyEvent(key) => pressed(&app, key, &mut heard),
        _ => InputStatus::Unhandled,
    }) {}
    heard
}

fn moved(motion: &MotionEvent<'_>, heard: &mut Vec<Input>) {
    let phase = match motion.action() {
        MotionAction::Scroll if motion.source() == Source::RotaryEncoder => {
            // Positive turned away from the user, which scrolls up.
            let steps: f32 = motion.pointers().map(|p| p.axis_value(Axis::Scroll)).sum();
            heard.push(Input::Dial(-steps * STEP));
            return;
        }
        MotionAction::Down | MotionAction::PointerDown => TouchPhase::Started,
        MotionAction::Up | MotionAction::PointerUp => TouchPhase::Ended,
        MotionAction::Move => TouchPhase::Moved,
        MotionAction::Cancel => TouchPhase::Cancelled,
        _ => return,
    };
    // One finger comes down or lifts at a time; the rest is of all of them.
    let one = matches!(phase, TouchPhase::Started | TouchPhase::Ended).then(|| motion.pointer_index());
    for (i, finger) in motion.pointers().enumerate() {
        if one.is_none_or(|one| one == i) {
            heard.push(Input::Touch {
                id: finger.pointer_id() as u64,
                phase,
                at: (finger.x(), finger.y()),
                force: Some(finger.pressure().clamp(0.0, 1.0)),
            });
        }
    }
}

/// A key, named as winit names it: what a watch's own buttons, its swipe to go back and its keyboard send.
fn pressed(app: &AndroidApp, event: &KeyEvent<'_>, heard: &mut Vec<Input>) -> InputStatus {
    let down = match event.action() {
        KeyAction::Down => true,
        KeyAction::Up => false,
        _ => return InputStatus::Unhandled,
    };
    let (key, code) = match event.key_code() {
        Keycode::Back => ("BrowserBack", "BrowserBack"),
        Keycode::Enter | Keycode::DpadCenter => ("Enter", "Enter"),
        Keycode::Del => ("Backspace", "Backspace"),
        Keycode::ForwardDel => ("Delete", "Delete"),
        Keycode::Tab => ("Tab", "Tab"),
        Keycode::Escape => ("Escape", "Escape"),
        Keycode::DpadUp => ("ArrowUp", "ArrowUp"),
        Keycode::DpadDown => ("ArrowDown", "ArrowDown"),
        Keycode::DpadLeft => ("ArrowLeft", "ArrowLeft"),
        Keycode::DpadRight => ("ArrowRight", "ArrowRight"),
        Keycode::ShiftLeft => ("Shift", "ShiftLeft"),
        Keycode::ShiftRight => ("Shift", "ShiftRight"),
        // The volume, and buttons with no name here, are the system's.
        other => {
            let typed = app
                .device_key_character_map(event.device_id())
                .and_then(|map| map.get(other, event.meta_state()));
            let Ok(KeyMapChar::Unicode(typed)) = typed else {
                return InputStatus::Unhandled;
            };
            let typed = typed.to_string();
            heard.push(Input::Key {
                text: down.then(|| SmolStr::new(&typed)),
                key: typed,
                code: String::new(),
                down,
                repeat: event.repeat_count() > 0,
            });
            return InputStatus::Handled;
        }
    };
    heard.push(Input::Key {
        key: key.to_owned(),
        code: code.to_owned(),
        text: None,
        down,
        repeat: event.repeat_count() > 0,
    });
    InputStatus::Handled
}
