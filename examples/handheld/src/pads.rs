//! The buttons. A handheld's own are a gamepad to the system, as is one plugged into it, and all of them are the one
//! player's.

use ruin::PadKind;

#[cfg(any(windows, target_os = "macos", all(target_os = "linux", target_env = "gnu")))]
mod read;
#[cfg(any(windows, target_os = "macos", all(target_os = "linux", target_env = "gnu")))]
pub use read::start;

/// What the player did.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Press {
    /// The buttons are now this kind's.
    Now(Option<PadKind>),
    Button(ruin::PadButton, bool),
    Axis(ruin::PadAxis, f32),
}

/// Whether the button that says yes is the one to the right, as on Nintendo's, and not the one below.
pub fn yes_is_east(kind: Option<PadKind>) -> bool {
    kind == Some(PadKind::Switch)
}

/// Without gilrs, which has no part for these systems.
#[cfg(not(any(windows, target_os = "macos", all(target_os = "linux", target_env = "gnu"))))]
pub fn start(_: impl FnMut(Press) -> bool + Send + 'static) {
    eprintln!("this build reads no buttons");
}
