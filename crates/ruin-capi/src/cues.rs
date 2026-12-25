//! UI cues, for the host's sounds: what a user's input did, once each, kept until taken. See `ruin::Cue`.

#![cfg_attr(abi, values(RuinCueKind = RUIN_CUE_*))]


use crate::document::{RuinDocument, RuinNode, handle_of};
use crate::events::nav_code;
use crate::ffi::{Fail, RuinStatus, with, with_status};

/// The focus moved by a key or the gamepad.
pub const RUIN_CUE_MOVE: u32 = 0;
/// An arrow, the d-pad or the stick found nowhere to go: `toward` is the way, [`crate::events::RUIN_NAV_UP`]
/// and the rest. One for each hit, not for a held direction's repeats.
pub const RUIN_CUE_BLOCKED: u32 = 1;
/// A button or link was activated, or Enter submitted a text field.
pub const RUIN_CUE_CONFIRM: u32 = 2;
/// A control's value changed: a checkbox, a radio button, a slider, a select's choice.
pub const RUIN_CUE_CHANGE: u32 = 3;
/// A select's list of options opened.
pub const RUIN_CUE_OPEN: u32 = 4;
/// A select's list of options closed.
pub const RUIN_CUE_CLOSE: u32 = 5;
/// A cue newer than this header knows.
pub const RUIN_CUE_OTHER: u32 = 255;

/// One cue, from [`ruin_document_take_cue`].
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RuinCue {
    /// The element it's about: where the focus went or stayed, what was confirmed, changed, opened or closed.
    pub node: RuinNode,
    /// Whose input it was, from 1.
    pub user: u32,
    /// What happened: `RUIN_CUE_*`.
    #[cfg_attr(abi, values(RuinCueKind))]
    pub kind: u32,
    /// For [`RUIN_CUE_BLOCKED`], the way, a `RUIN_NAV_*` operation; zero otherwise.
    #[cfg_attr(abi, values(RuinNavKey))]
    pub toward: u32,
    /// Zero.
    pub reserved: u32,
}

const _: () = assert!(size_of::<RuinCue>() == 24);

/// Turns cues on or off. While they're on, input (and a held direction's repeats, at
/// `ruin_document_set_time`) queues one for each thing a sound answers; off, nothing is queued and what was
/// is dropped. Past 256 untaken, the oldest go.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_set_cues(doc: *mut RuinDocument, on: bool) -> RuinStatus {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with_status(doc, |d| {
            d.doc.set_cues(on);
            Ok(())
        })
    }
}

/// Takes the oldest cue into `out`: false when none is left. Cues are kept across updates until taken.
///
/// # Safety
///
/// `doc` is null or a live document, and `out` null or writable.
#[unsafe(no_mangle)]
#[cfg_attr(abi, required(out))]
pub unsafe extern "C" fn ruin_document_take_cue(doc: *mut RuinDocument, out: *mut RuinCue) -> bool {
    // SAFETY: the caller promises a live handle and writable output where non-null.
    unsafe {
        with(doc, false, |d| {
            let out = out.as_mut().ok_or_else(|| Fail::null("out"))?;
            let Some(cue) = d.doc.take_cues().next() else {
                return Ok(false);
            };
            let (kind, toward) = match cue.kind {
                ruin::CueKind::Move => (RUIN_CUE_MOVE, 0),
                ruin::CueKind::Blocked { toward } => (RUIN_CUE_BLOCKED, nav_code(toward)),
                ruin::CueKind::Confirm => (RUIN_CUE_CONFIRM, 0),
                ruin::CueKind::Change => (RUIN_CUE_CHANGE, 0),
                ruin::CueKind::Open => (RUIN_CUE_OPEN, 0),
                ruin::CueKind::Close => (RUIN_CUE_CLOSE, 0),
                _ => (RUIN_CUE_OTHER, 0),
            };
            *out = RuinCue {
                node: handle_of(cue.node),
                user: cue.user.number().into(),
                kind,
                toward,
                reserved: 0,
            };
            Ok(true)
        })
    }
}

/// Starts the element's keyframe animations (and its pseudo-elements') again from their first keyframe at the
/// next update, as a shake replays on each hit of a wall. False when `node` isn't an element.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_restart_animations(doc: *mut RuinDocument, node: RuinNode) -> bool {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with(doc, false, |d| {
            let n = d.node(node)?;
            Ok(d.doc.restart_animations(n))
        })
    }
}
