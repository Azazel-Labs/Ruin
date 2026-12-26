//! A car's control knob, on Android Automotive OS: turned, it goes from one control of the page to the next; pushed to a
//! side, to the one there; pressed, it presses it; and the car's Back button lets go of the page.
//!
//! The car's own knob service moves its focus among Android's views and tells an app nothing of the knob until a
//! view asks for it ("direct manipulation"), so the window's view does, and lets go again on Back. What's then told
//! comes with the rest of the app's input ([`dial`](crate::window::dial)).

use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};

use winit::event::WindowEvent;
use winit::platform::android::activity::input::Keycode;
use winit::platform::android::activity::ndk::configuration::UiModeType;
use winit::platform::android::activity::{AndroidApp, InputStatus};

use crate::window::android;
use crate::window::input::Input;

/// Whether the knob is on the page, rather than on the car's own bars.
static HELD: AtomicBool = AtomicBool::new(false);

/// Whether the app runs in a car, which it does or doesn't for good.
pub(crate) fn is_car(app: &AndroidApp) -> bool {
    static CAR: OnceLock<bool> = OnceLock::new();
    *CAR.get_or_init(|| app.config().ui_mode_type() == UiModeType::Car)
}

/// Asks the car for its knob when the window gets the keyboard: it's had at once when the knob opened the app, and from
/// its first press on the page when a finger did.
pub(crate) fn heard(event: &WindowEvent) {
    if !matches!(event, WindowEvent::Focused(true)) {
        return;
    }
    HELD.store(false, Ordering::Relaxed);
    if let Some(app) = android::app().filter(is_car) {
        android::take_knob(&app, true);
    }
}

fn tap(key: &str, down: bool) -> Input {
    Input::Key {
        key: key.to_owned(),
        code: key.to_owned(),
        text: None,
        down,
        repeat: false,
    }
}

/// A finger came down: the knob starts from there, and its press presses nothing till it has gone somewhere.
pub(crate) fn touched() {
    HELD.store(false, Ordering::Relaxed);
}

/// Goes `steps` controls on, or back.
pub(crate) fn turned(steps: i32, heard: &mut Vec<Input>) {
    HELD.store(true, Ordering::Relaxed);
    let back = steps < 0;
    heard.extend(back.then(|| tap("Shift", true)));
    for _ in 0..steps.unsigned_abs() {
        heard.extend([tap("Tab", true), tap("Tab", false)]);
    }
    heard.extend(back.then(|| tap("Shift", false)));
}

/// What the knob makes of a key. `None` when it's the page's.
pub(crate) fn key(app: &AndroidApp, code: Keycode, down: bool, heard: &mut Vec<Input>) -> Option<InputStatus> {
    /// Whether the press that's down was taken, so its release is too.
    static TAKEN: AtomicBool = AtomicBool::new(false);
    if !matches!(code, Keycode::DpadCenter | Keycode::Back) {
        if matches!(
            code,
            Keycode::DpadUp | Keycode::DpadDown | Keycode::DpadLeft | Keycode::DpadRight
        ) {
            HELD.store(true, Ordering::Relaxed);
        }
        return None;
    }
    if !down {
        return TAKEN.swap(false, Ordering::Relaxed).then_some(InputStatus::Handled);
    }
    let held = HELD.load(Ordering::Relaxed);
    if code == Keycode::Back {
        if !held {
            return None;
        }
        HELD.store(false, Ordering::Relaxed);
        android::take_knob(app, false);
        heard.push(Input::Unfocus);
    } else {
        // Asked for again each time, as a touch or the car may have taken it since.
        android::take_knob(app, true);
        if held {
            return None;
        }
        turned(1, heard);
    }
    TAKEN.store(true, Ordering::Relaxed);
    Some(InputStatus::Handled)
}
