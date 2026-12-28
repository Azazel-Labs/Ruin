//! Controls the host draws itself, in its own world with its own renderer: an element styled `appearance:
//! host(name)`, for a name the host claimed. The page keeps its layout, value, states, focus, keys and
//! accessibility; the host draws it from what [`ruin_document_take_look_change`] says after each update, and says
//! what its own pointer is on with [`ruin_document_point_on`]. See `ruin::Document::claim_look`.

#![cfg_attr(abi, flags(RuinControlStates = RUIN_CONTROL_*))]
#![cfg_attr(abi, values(RuinLookChange = RUIN_LOOK_*, RuinTrackKind = RUIN_TRACK_*))]

use std::ffi::c_char;

use crate::document::{FAILED, RuinDocument, RuinNode, RuinRect, RuinResponse, handle_of};
use crate::effect_shapes::pack;
use crate::ffi::{Fail, RuinStatus, RuinStr, keep, put, status, utf8, with, with_status};
use crate::input::{RUIN_PHASE_CANCEL, RUIN_PHASE_DOWN, RUIN_PHASE_LEAVE, RUIN_PHASE_MOVE, RUIN_PHASE_UP, button_of};
use ruin::document::{ControlTrack, HostControl, LookChange, Pointing};
use ruin::{ElementState, Rect};

/// A user's pointer is on the control (`:hover`).
pub const RUIN_CONTROL_HOVER: u32 = 1;
/// It's pressed (`:active`).
pub const RUIN_CONTROL_ACTIVE: u32 = 2;
/// It has the focus (`:focus`).
pub const RUIN_CONTROL_FOCUS: u32 = 4;
/// It has the focus and should look it: the user came by keyboard or gamepad (`:focus-visible`).
pub const RUIN_CONTROL_FOCUS_VISIBLE: u32 = 8;
/// A checkbox or radio button that's checked (`:checked`).
pub const RUIN_CONTROL_CHECKED: u32 = 16;
/// It's neither checked nor unchecked (`:indeterminate`).
pub const RUIN_CONTROL_INDETERMINATE: u32 = 32;
/// It takes no input (`:disabled`).
pub const RUIN_CONTROL_DISABLED: u32 = 64;
/// An arrow or the stick just found nowhere to go from it (`:nav-blocked`).
pub const RUIN_CONTROL_NAV_BLOCKED: u32 = 128;

/// The control is new, or something of it changed.
pub const RUIN_LOOK_DRAWN: u32 = 0;
/// The control isn't the host's to draw any more (removed, `display: none`, another look): `node` alone says which.
pub const RUIN_LOOK_GONE: u32 = 1;

/// A control the host draws, as the last update has it.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RuinControl {
    pub node: RuinNode,
    /// The look the page asks for, until the next call on the document.
    pub look: RuinStr,
    /// [`RUIN_LOOK_DRAWN`] or [`RUIN_LOOK_GONE`].
    #[cfg_attr(abi, values(RuinLookChange))]
    pub change: u32,
    /// How it's being used: `RUIN_CONTROL_*`, added together.
    #[cfg_attr(abi, values(RuinControlStates))]
    pub state: u32,
    /// Its value, from 0 at its lowest to 1 at its highest: a slider's, a gauge's `aria-valuenow`, 0 or 1 for a
    /// checkbox; -1 for one that has none.
    pub value: f32,
    /// Whether any of it is to be seen, not scrolled out or hidden: `shown` has which part.
    pub visible: bool,
    /// Where it is on the page, in target pixels.
    pub rect: RuinRect,
    /// The part of `rect` that scrolling and clipping leave; empty when `visible` is false.
    pub shown: RuinRect,
}

impl Default for RuinControl {
    fn default() -> RuinControl {
        RuinControl {
            node: 0,
            look: RuinStr::EMPTY,
            change: RUIN_LOOK_DRAWN,
            state: 0,
            value: -1.0,
            visible: false,
            rect: RuinRect::default(),
            shown: RuinRect::default(),
        }
    }
}

fn state_bits(c: &HostControl) -> u32 {
    let bits = [
        (ElementState::HOVER, RUIN_CONTROL_HOVER),
        (ElementState::ACTIVE, RUIN_CONTROL_ACTIVE),
        (ElementState::FOCUS, RUIN_CONTROL_FOCUS),
        (ElementState::FOCUS_VISIBLE, RUIN_CONTROL_FOCUS_VISIBLE),
        (ElementState::CHECKED, RUIN_CONTROL_CHECKED),
        (ElementState::INDETERMINATE, RUIN_CONTROL_INDETERMINATE),
        (ElementState::NAV_BLOCKED_UP, RUIN_CONTROL_NAV_BLOCKED),
        (ElementState::NAV_BLOCKED_RIGHT, RUIN_CONTROL_NAV_BLOCKED),
        (ElementState::NAV_BLOCKED_DOWN, RUIN_CONTROL_NAV_BLOCKED),
        (ElementState::NAV_BLOCKED_LEFT, RUIN_CONTROL_NAV_BLOCKED),
    ];
    let on = bits.iter().filter(|(s, _)| c.state.contains(*s));
    let disabled = if c.disabled { RUIN_CONTROL_DISABLED } else { 0 };
    on.fold(disabled, |all, (_, bit)| all | bit)
}

/// `c` for C, its look's name kept in `out`.
fn control(c: &HostControl, scale: f32, out: &mut String) -> RuinControl {
    let rect = |r: Rect| RuinRect {
        x: r.x * scale,
        y: r.y * scale,
        width: r.w * scale,
        height: r.h * scale,
    };
    RuinControl {
        node: handle_of(c.node),
        look: keep(out, &c.look),
        change: RUIN_LOOK_DRAWN,
        state: state_bits(c),
        value: c.value.unwrap_or(-1.0),
        visible: c.shown.is_some(),
        rect: rect(c.rect),
        shown: c.shown.map(rect).unwrap_or_default(),
    }
}

/// Says the host draws the look `name`: elements styled `appearance: host(name)` are laid out
/// and Ruin paints nothing of them, from the next update. An element that asks for a look nobody claims is drawn as any
/// other, with a warning that names the look. [`ruin_document_release_look`] gives it back.
///
/// # Safety
///
/// `doc` is null or a live document; `name` is readable for `len` bytes (or `RUIN_NUL`).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_claim_look(
    doc: *mut RuinDocument,
    name: *const c_char,
    len: usize,
) -> RuinStatus {
    // SAFETY: the caller promises `doc` is null or live, and `name` readable.
    unsafe {
        with_status(doc, |d| {
            let name = utf8(name, len, "look")?;
            if name.is_empty() {
                return Err(Fail::range("a look needs a name"));
            }
            d.doc.claim_look(name);
            Ok(())
        })
    }
}

/// Gives back the look `name`, which the host claimed with [`ruin_document_claim_look`] and draws no more: from the next
/// update Ruin draws the elements that ask for it. One that wasn't claimed changes nothing.
///
/// # Safety
///
/// `doc` is null or a live document; `name` is readable for `len` bytes (or `RUIN_NUL`).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_release_look(
    doc: *mut RuinDocument,
    name: *const c_char,
    len: usize,
) -> RuinStatus {
    // SAFETY: the caller promises `doc` is null or live, and `name` readable.
    unsafe {
        with_status(doc, |d| {
            d.doc.release_look(utf8(name, len, "look")?);
            Ok(())
        })
    }
}

/// Takes into `out` a change to the controls the host draws: one that's new, that changed (its state, its value,
/// where it is, a custom property it may read), or that's gone. False when none is left, which is at once while nothing
/// changes: a host calls it after each update until it's false. Changes wait until they're taken, and a control that
/// changed twice meanwhile comes once, as it is now.
///
/// # Safety
///
/// `doc` is null or a live document, and `out` null or writable.
#[unsafe(no_mangle)]
#[cfg_attr(abi, required(out))]
pub unsafe extern "C" fn ruin_document_take_look_change(doc: *mut RuinDocument, out: *mut RuinControl) -> bool {
    // SAFETY: the caller promises a live handle and writable output where non-null.
    unsafe {
        with(doc, false, |d| {
            let out = out.as_mut().ok_or_else(|| Fail::null("out"))?;
            if d.look_changes.is_empty() {
                d.look_changes.extend(d.doc.take_look_changes());
            }
            while let Some(change) = d.look_changes.pop_front() {
                *out = match change {
                    // As it is now, when the host left it waiting through an update.
                    LookChange::Drawn(c) => match d.doc.host_control(c.node) {
                        Some(c) => control(&c, d.scale, &mut d.out),
                        None => continue,
                    },
                    LookChange::Gone(n) => RuinControl {
                        node: handle_of(n),
                        change: RUIN_LOOK_GONE,
                        ..RuinControl::default()
                    },
                    _ => continue,
                };
                return Ok(true);
            }
            Ok(false)
        })
    }
}

/// Reads control `node` into `out` as the last update has it: false when the host doesn't draw it.
///
/// # Safety
///
/// `doc` is null or a live document, and `out` null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_host_control(
    doc: *mut RuinDocument,
    node: RuinNode,
    out: *mut RuinControl,
) -> bool {
    // SAFETY: the caller promises a live handle and writable output where non-null.
    unsafe {
        with(doc, false, |d| {
            let n = d.node(node)?;
            let Some(c) = d.doc.host_control(n) else {
                return Ok(false);
            };
            put(out, control(&c, d.scale, &mut d.out));
            Ok(true)
        })
    }
}

/// The mouse of the current input user is on element `node`, wherever the page has it: what a host that finds what
/// its pointer is on in its own world (a line trace) sends in place of `ruin_document_pointer_move` and the rest.
/// `node` is 0 on nothing. `across` and `down` are how far along the element it is, from 0 to 1: a slider takes the
/// first as its value; on a button neither matters. `phase` is [`RUIN_PHASE_MOVE`], [`RUIN_PHASE_DOWN`],
/// [`RUIN_PHASE_UP`], [`RUIN_PHASE_LEAVE`] or [`RUIN_PHASE_CANCEL`], and `button` which button went down or up. The
/// element is hovered, pressed, focused, dragged and clicked as the mouse would. Send a held control's moves with its
/// own node until the button comes up: a click is a button that comes up on what it went down on. A hidden element,
/// or one behind an open `aria-modal` dialog, takes nothing.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
#[cfg_attr(abi, values(phase = RuinPhase, button = RuinButton))]
pub unsafe extern "C" fn ruin_document_point_on(
    doc: *mut RuinDocument,
    node: RuinNode,
    across: f32,
    down: f32,
    phase: u32,
    button: u32,
) -> RuinResponse {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with(doc, FAILED, |d| {
            let mut n = if node == 0 { None } else { Some(d.node(node)?) };
            let what = match phase {
                RUIN_PHASE_MOVE => Pointing::Move,
                RUIN_PHASE_DOWN => Pointing::Press(button_of(button)?),
                RUIN_PHASE_UP => Pointing::Release(button_of(button)?),
                RUIN_PHASE_LEAVE => {
                    n = None;
                    Pointing::Move
                }
                RUIN_PHASE_CANCEL => Pointing::Cancel,
                p => return Err(Fail::range(format!("{p} isn't a pointer phase"))),
            };
            let r = d.doc.point_on(d.user, n, (across, down), what);
            Ok(d.response(r))
        })
    }
}

/// Says where element `node` is seen, in target pixels, when that isn't where it's laid out: a control the host draws in
/// its world. The arrow keys and the gamepad then go to it and from it by where it's seen, a box anchored to it
/// (`position-anchor`) is beside it there, and a screen reader finds it there. Null puts it back. Say so again whenever
/// the camera or the control moves.
///
/// # Safety
///
/// `doc` is null or a live document; `rect` is null or readable.
#[unsafe(no_mangle)]
#[cfg_attr(abi, optional(rect))]
pub unsafe extern "C" fn ruin_document_place_control(
    doc: *mut RuinDocument,
    node: RuinNode,
    rect: *const RuinRect,
) -> RuinStatus {
    // SAFETY: the caller promises `doc` is null or live, and `rect` null or readable; `as_ref` turns null into `None`.
    unsafe {
        with_status(doc, |d| {
            let n = d.node(node)?;
            let seen = match rect.as_ref() {
                Some(r) => {
                    if ![r.x, r.y, r.width, r.height].iter().all(|v| v.is_finite()) {
                        return Err(Fail::range("a control's place must be finite"));
                    }
                    let s = d.scale;
                    Some(Rect::new(r.x / s, r.y / s, r.width / s, r.height / s))
                }
                None => None,
            };
            d.doc.place_control(n, seen);
            Ok(())
        })
    }
}

/// Reads custom property `name` (`--` and all) of an element as a number, a length in CSS pixels, as the last update
/// computed it: part way through a transition, for one that's registered (`@property`) and transitions. False when it
/// isn't set or isn't a number.
///
/// # Safety
///
/// `doc` is null or a live document; `name` is readable for `len` bytes (or `RUIN_NUL`); `out` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_custom_number(
    doc: *mut RuinDocument,
    node: RuinNode,
    name: *const c_char,
    len: usize,
    out: *mut f32,
) -> bool {
    // SAFETY: the caller promises `doc` is null or live, `name` readable, and `out` null or writable.
    unsafe {
        with(doc, false, |d| {
            let n = d.node(node)?;
            let name = utf8(name, len, "property name")?;
            Ok(d.doc.custom_number(n, name).map(|v| put(out, v)).is_some())
        })
    }
}

/// Reads custom property `name` (`--` and all) of an element as a color, straight RGBA8 with red in the low byte: see
/// [`ruin_document_custom_number`]. False when it isn't set or isn't a color.
///
/// # Safety
///
/// `doc` is null or a live document; `name` is readable for `len` bytes (or `RUIN_NUL`); `out` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_custom_color(
    doc: *mut RuinDocument,
    node: RuinNode,
    name: *const c_char,
    len: usize,
    out: *mut u32,
) -> bool {
    // SAFETY: the caller promises `doc` is null or live, `name` readable, and `out` null or writable.
    unsafe {
        with(doc, false, |d| {
            let n = d.node(node)?;
            let name = utf8(name, len, "property name")?;
            Ok(d.doc.custom_color(n, name).map(|c| put(out, pack(c))).is_some())
        })
    }
}

/// Straight, from `origin` to `first`: a fader.
pub const RUIN_TRACK_LINE: u32 = 0;
/// About a hinge at `origin`: a lever, a dial. `first` is the axis, `second` goes from the hinge to the handle at 0, and
/// it turns `degrees` about the axis to where it is at 1, the way `second` turns toward `first` × `second`.
pub const RUIN_TRACK_ARC: u32 = 1;
/// Over a flat face whose top left corner is `origin`: a pad, a joystick. `first` is its top edge from there, and
/// `second` its left edge.
pub const RUIN_TRACK_PAD: u32 = 2;

/// The path a control's handle takes, in the host's own units and axes.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RuinControlTrack {
    /// [`RUIN_TRACK_LINE`], [`RUIN_TRACK_ARC`] or [`RUIN_TRACK_PAD`].
    #[cfg_attr(abi, values(RuinTrackKind))]
    pub kind: u32,
    /// Zero.
    pub reserved: u32,
    pub origin: [f64; 3],
    pub first: [f64; 3],
    pub second: [f64; 3],
    pub degrees: f64,
}

/// Where a ray lands along a track.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RuinTrackPoint {
    /// How far along it, from 0 to 1, as [`ruin_document_point_on`] takes them; `down` is 0.5 but for a pad.
    pub across: f32,
    pub down: f32,
}

/// # Safety
///
/// `track` is null or readable.
unsafe fn track_of(track: *const RuinControlTrack) -> Result<ControlTrack, Fail> {
    // SAFETY: the caller promises `track` is null or readable; `as_ref` turns null into `None`.
    let t = *unsafe { track.as_ref() }.ok_or_else(|| Fail::null("track"))?;
    Ok(match t.kind {
        RUIN_TRACK_LINE => ControlTrack::Line {
            from: t.origin,
            to: t.first,
        },
        RUIN_TRACK_ARC => ControlTrack::Arc {
            pivot: t.origin,
            axis: t.first,
            start: t.second,
            degrees: t.degrees,
        },
        RUIN_TRACK_PAD => ControlTrack::Pad {
            corner: t.origin,
            across: t.first,
            down: t.second,
        },
        k => return Err(Fail::range(format!("{k} isn't a kind of track"))),
    })
}

/// Where along `track` a ray from `origin` along `dir` points (three numbers each), into `at`: the place on the track
/// seen nearest the ray, so a drag past an end stays at it. `at` holds where the control is now going in, which decides
/// when a track is seen edge on, and stays when the ray can't say.
///
/// # Safety
///
/// `track` is null or readable, `origin` and `dir` are each null or readable for three numbers, and `at` is null or
/// writable and initialized.
#[unsafe(no_mangle)]
#[cfg_attr(abi, inout(at), count(origin = 3, dir = 3))]
pub unsafe extern "C" fn ruin_control_track_at(
    track: *const RuinControlTrack,
    origin: *const f64,
    dir: *const f64,
    at: *mut RuinTrackPoint,
) -> RuinStatus {
    status(|| {
        // SAFETY: the caller promises each pointer null or good for what's read and written through it.
        unsafe {
            let track = track_of(track)?;
            let three = |p: *const f64, name| p.cast::<[f64; 3]>().as_ref().copied().ok_or_else(|| Fail::null(name));
            let (origin, dir) = (three(origin, "origin")?, three(dir, "dir")?);
            let at = at.as_mut().ok_or_else(|| Fail::null("at"))?;
            (at.across, at.down) = track.at(origin, dir, (at.across, at.down));
            Ok(())
        }
    })
}

/// Where a control's handle is at a place along its track, into `out` (three numbers): what a host that moves a mesh
/// along the track itself draws it at.
///
/// # Safety
///
/// `track` is null or readable, and `out` is null or writable for three numbers.
#[unsafe(no_mangle)]
#[cfg_attr(abi, required(out), count(out = 3))]
pub unsafe extern "C" fn ruin_control_track_point(
    track: *const RuinControlTrack,
    at: RuinTrackPoint,
    out: *mut f64,
) -> RuinStatus {
    status(|| {
        // SAFETY: the caller promises each pointer null or good for what's read and written through it.
        unsafe {
            let point = track_of(track)?.point((at.across, at.down));
            let out = out.cast::<[f64; 3]>().as_mut().ok_or_else(|| Fail::null("out"))?;
            *out = point;
            Ok(())
        }
    })
}
