//! How long input waits, for each player: for someone who can't press quickly, steadily, or with more than one switch.

#![cfg_attr(abi, values(RuinInputTime = RUIN_TIME_*))]

use ruin::InputTime;

use crate::document::RuinDocument;
use crate::domain::user_of;
use crate::ffi::{Fail, RuinChange, with, with_change};

/// How long a gamepad's direction is held before it repeats: 0.4 seconds.
pub const RUIN_TIME_FIRST_REPEAT: u32 = 0;
/// Then, how long between repeats: 0.1.
pub const RUIN_TIME_REPEAT: u32 = 1;
/// How long a touch is held still before it selects the word under it, or is a long press on a game's own touch
/// control: 0.5.
pub const RUIN_TIME_HOLD: u32 = 2;
/// How soon a second click has to come to make a double click: 0.5.
pub const RUIN_TIME_MULTI_CLICK: u32 = 3;
/// How soon after a button, key or finger let go a second press of it is taken for a shaking hand's, and ignored: 0,
/// which ignores none. Ignoring quick presses, there are no quick double clicks either.
pub const RUIN_TIME_AGAIN: u32 = 4;
/// How long a mouse, a pen, or eyes or a head that move the pointer rest on a control before that presses it: 0, which
/// never does.
pub const RUIN_TIME_REST: u32 = 5;
/// How long the focus stays on each control before it goes on to the next by itself, for someone who plays with one
/// switch: 0, which leaves it where it is. Space, Enter or a gamepad's South button then presses the control it's on.
pub const RUIN_TIME_SCAN: u32 = 6;

fn which(time: u32) -> Result<InputTime, Fail> {
    let found = InputTime::ALL.get(time as usize).copied();
    found.ok_or_else(|| Fail::range(format!("{time} isn't one of input's times")))
}

/// Sets how long, in seconds, the input of `user` (1 to 8) waits before it means something: `time` is one of the
/// `RUIN_TIME_*`. 0 turns it off, and a negative time (or one that's no number) goes back to the usual one. A reload
/// with `ruin_document_keep_state_from` keeps it. What the page does by itself then, such as the press of a pointer that
/// rested, comes in its events (`ruin_document_event`), not as an input's response. Fails with RUIN_ERROR_RANGE for a
/// user or a time there isn't.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
#[cfg_attr(abi, values(time = RuinInputTime))]
pub unsafe extern "C" fn ruin_document_set_input_time(
    doc: *mut RuinDocument,
    user: u32,
    time: u32,
    seconds: f64,
) -> RuinChange {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with_change(doc, |d| {
            let (user, time) = (user_of(user)?, which(time)?);
            let times = d.doc.input_times(user).with(time, seconds);
            Ok(d.doc.set_input_times(user, times))
        })
    }
}

/// How long, in seconds, the input of `user` (1 to 8) waits: `time` is one of the `RUIN_TIME_*`. 0 for a null or unusable
/// document, and for a user or a time there isn't.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
#[cfg_attr(abi, values(time = RuinInputTime))]
pub unsafe extern "C" fn ruin_document_input_time(doc: *mut RuinDocument, user: u32, time: u32) -> f64 {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe { with(doc, 0.0, |d| Ok(d.doc.input_times(user_of(user)?).get(which(time)?))) }
}
