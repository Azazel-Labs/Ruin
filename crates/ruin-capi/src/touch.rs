//! Touch game controls: what a page's `touch-control` elements (docs/touch-controls.md) do, for a host that gives the
//! document its touches. Lengths are in target pixels.

#![cfg_attr(abi, values(RuinTouchKind = RUIN_TOUCH_*))]

use crate::document::{RuinDocument, RuinNode, handle_of};
use crate::domain::user_of;
use crate::events::nav_code;
use crate::ffi::{Fail, RuinStatus, with, with_status};
use ruin::{TouchEventKind, TouchPlace};

/// The control is held now. A tick of the phone's motor goes well with it.
pub const RUIN_TOUCH_DOWN: u32 = 0;
/// The control is let go of.
pub const RUIN_TOUCH_UP: u32 = 1;
/// The gamepad's button `button` went down, whichever controls hold it.
pub const RUIN_TOUCH_PAD_DOWN: u32 = 2;
/// The gamepad's button `button` came up.
pub const RUIN_TOUCH_PAD_UP: u32 = 3;
/// A tap on a `gestures` area, at `x`, `y`: the `count`th in a row there, from 1.
pub const RUIN_TOUCH_TAP: u32 = 4;
/// A finger lay still on a `gestures` area for half a second, at `x`, `y`.
pub const RUIN_TOUCH_LONG_PRESS: u32 = 5;
/// A flick across a `gestures` area `toward` an arrow's way, `dx` and `dy` pixels a second.
pub const RUIN_TOUCH_SWIPE: u32 = 6;
/// Two fingers on a `gestures` area, their middle at `x`, `y`, panned by `dx` and `dy`, spread by `scale` and turned by
/// `rotation`.
pub const RUIN_TOUCH_GESTURE: u32 = 7;
/// Something newer than this header knows.
pub const RUIN_TOUCH_OTHER: u32 = 255;

/// What a player's touch controls hold down, as a gamepad has it, from [`ruin_document_touch_pad`].
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RuinTouchPad {
    /// The buttons held, a bit for each: `1 << index`, by its index on the standard layout (0 is the bottom face button).
    pub buttons: u32,
    /// The left stick, from -1 to 1, right and down positive.
    pub left_x: f32,
    pub left_y: f32,
    /// The right stick.
    pub right_x: f32,
    pub right_y: f32,
}

/// Something a finger did on a touch control, from [`ruin_document_take_touch_event`]. What its kind doesn't say is zero.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RuinTouchEvent {
    /// The control: the element with the `touch-control`.
    pub node: RuinNode,
    /// The player whose control it is, from 1.
    pub user: u32,
    /// What happened: `RUIN_TOUCH_*`.
    #[cfg_attr(abi, values(RuinTouchKind))]
    pub kind: u32,
    /// Where, on the page.
    pub x: f32,
    pub y: f32,
    /// How far a gesture panned, or how fast a swipe went.
    pub dx: f32,
    pub dy: f32,
    /// A gesture's scale, as a factor, and its turn, in degrees clockwise.
    pub scale: f32,
    pub rotation: f32,
    /// The gamepad's button, by its index on the standard layout.
    pub button: u32,
    /// How many taps in a row this makes.
    pub count: u32,
    /// The way of a swipe, a `RUIN_NAV_*` arrow.
    #[cfg_attr(abi, values(RuinNavKey))]
    pub toward: u32,
    /// Zero.
    pub reserved: u32,
}

const _: () = assert!(size_of::<RuinTouchEvent>() == 56);

/// Where a player put a touch control, from where its page has it: see [`ruin_document_set_touch_editing`].
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RuinTouchPlace {
    /// The control. Save the place by its `id`, which outlives this run.
    pub node: RuinNode,
    /// How far it's moved right and down.
    pub x: f32,
    pub y: f32,
    /// How large it is, over the page's size.
    pub scale: f32,
    /// Zero.
    pub reserved: u32,
}

const _: () = assert!(size_of::<RuinTouchPlace>() == 24);

/// What the touch controls of `user` (1 to 8) hold down now, into `out`, for the game to read each frame as it does a
/// gamepad. False when `user` isn't one.
///
/// # Safety
///
/// `doc` is null or a live document, and `out` null or writable.
#[unsafe(no_mangle)]
#[cfg_attr(abi, required(out))]
pub unsafe extern "C" fn ruin_document_touch_pad(doc: *mut RuinDocument, user: u32, out: *mut RuinTouchPad) -> bool {
    // SAFETY: the caller promises a live handle and writable output where non-null.
    unsafe {
        with(doc, false, |d| {
            let out = out.as_mut().ok_or_else(|| Fail::null("out"))?;
            let pad = d.doc.touch_pad(user_of(user)?);
            let [left_x, left_y, right_x, right_y] = pad.axes();
            *out = RuinTouchPad {
                buttons: pad.buttons(),
                left_x,
                left_y,
                right_x,
                right_y,
            };
            Ok(true)
        })
    }
}

/// How far the fingers of `user` (1 to 8) moved on their `look` controls since this was last asked, into `dx` and `dy`:
/// what a camera turns by. False when `user` isn't one.
///
/// # Safety
///
/// `doc` is null or a live document, and `dx` and `dy` null or writable.
#[unsafe(no_mangle)]
#[cfg_attr(abi, required(dx, dy), out(dx, dy))]
pub unsafe extern "C" fn ruin_document_take_look(
    doc: *mut RuinDocument,
    user: u32,
    dx: *mut f32,
    dy: *mut f32,
) -> bool {
    // SAFETY: the caller promises a live handle and writable outputs where non-null.
    unsafe {
        with(doc, false, |d| {
            let user = user_of(user)?;
            let dx = dx.as_mut().ok_or_else(|| Fail::null("dx"))?;
            let dy = dy.as_mut().ok_or_else(|| Fail::null("dy"))?;
            let look = d.doc.take_look(user);
            (*dx, *dy) = (look.0 * d.scale, look.1 * d.scale);
            Ok(true)
        })
    }
}

/// Takes the oldest thing a finger did on the touch controls into `out`: false when none is left. They're kept across
/// updates until taken; past 256, the oldest go.
///
/// # Safety
///
/// `doc` is null or a live document, and `out` null or writable.
#[unsafe(no_mangle)]
#[cfg_attr(abi, required(out))]
pub unsafe extern "C" fn ruin_document_take_touch_event(doc: *mut RuinDocument, out: *mut RuinTouchEvent) -> bool {
    // SAFETY: the caller promises a live handle and writable output where non-null.
    unsafe {
        with(doc, false, |d| {
            let out = out.as_mut().ok_or_else(|| Fail::null("out"))?;
            let Some(event) = d.doc.take_touch_event() else {
                return Ok(false);
            };
            let s = d.scale;
            let mut to = RuinTouchEvent {
                node: handle_of(event.node),
                user: event.user.number().into(),
                ..RuinTouchEvent::default()
            };
            to.kind = match event.kind {
                TouchEventKind::Down => RUIN_TOUCH_DOWN,
                TouchEventKind::Up => RUIN_TOUCH_UP,
                TouchEventKind::Pad { button, down } => {
                    to.button = button as u32;
                    if down { RUIN_TOUCH_PAD_DOWN } else { RUIN_TOUCH_PAD_UP }
                }
                TouchEventKind::Tap { x, y, count } => {
                    (to.x, to.y, to.count) = (x * s, y * s, count.into());
                    RUIN_TOUCH_TAP
                }
                TouchEventKind::LongPress { x, y } => {
                    (to.x, to.y) = (x * s, y * s);
                    RUIN_TOUCH_LONG_PRESS
                }
                TouchEventKind::Swipe { toward, vx, vy } => {
                    (to.toward, to.dx, to.dy) = (nav_code(toward), vx * s, vy * s);
                    RUIN_TOUCH_SWIPE
                }
                TouchEventKind::Gesture(g) => {
                    (to.x, to.y) = (g.x * s, g.y * s);
                    (to.dx, to.dy) = (g.pan.0 * s, g.pan.1 * s);
                    (to.scale, to.rotation) = (g.scale, g.rotation);
                    RUIN_TOUCH_GESTURE
                }
                _ => RUIN_TOUCH_OTHER,
            };
            *out = to;
            Ok(true)
        })
    }
}

/// Whether a finger pressed a touch control since this was last asked: a button, a d-pad's direction, or a stick far
/// enough up to lock. For the phone's motor to tick then.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_take_touch_tick(doc: *mut RuinDocument) -> bool {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe { with(doc, false, |d| Ok(d.doc.take_touch_tick())) }
}

/// Whether the players left the touch controls for a gamepad or the keyboard, by the input the page got or what the
/// host said (ruin_document_set_playing_with): the page's root matches `:state(touch-away)`, and `ruin:touch` doesn't
/// show the controls, until a finger touches the page again.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_touch_away(doc: *mut RuinDocument) -> bool {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe { with(doc, false, |d| Ok(d.doc.touch_away())) }
}

/// Lets the players move and resize the touch controls that have an `id`, or stops it: while it's on, a finger drags a
/// control, a second one resizes it, and none of them plays.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_set_touch_editing(doc: *mut RuinDocument, on: bool) -> RuinStatus {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with_status(doc, |d| {
            d.doc.set_touch_editing(on);
            Ok(())
        })
    }
}

/// The `index`th control the players moved or resized, into `out`: false past the last. For the game to save, a set for
/// each shape of screen it plays on.
///
/// # Safety
///
/// `doc` is null or a live document, and `out` null or writable.
#[unsafe(no_mangle)]
#[cfg_attr(abi, required(out))]
pub unsafe extern "C" fn ruin_document_touch_place(
    doc: *mut RuinDocument,
    index: usize,
    out: *mut RuinTouchPlace,
) -> bool {
    // SAFETY: the caller promises a live handle and writable output where non-null.
    unsafe {
        with(doc, false, |d| {
            let out = out.as_mut().ok_or_else(|| Fail::null("out"))?;
            let places = d.doc.touch_places();
            let Some((p, node)) = places.get(index).and_then(|p| Some((p, d.doc.element_by_id(&p.id)?))) else {
                return Ok(false);
            };
            *out = RuinTouchPlace {
                node: handle_of(node),
                x: p.x * d.scale,
                y: p.y * d.scale,
                scale: p.scale,
                reserved: 0,
            };
            Ok(true)
        })
    }
}

/// Puts touch control `node` `x` and `y` from where its page has it, `scale` times as large: what was saved. 0, 0 and 1
/// put it back. Fails with RUIN_ERROR_RANGE for a control with no `id`.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_set_touch_place(
    doc: *mut RuinDocument,
    node: RuinNode,
    x: f32,
    y: f32,
    scale: f32,
) -> RuinStatus {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with_status(doc, |d| {
            let n = d.node(node)?;
            let id = d.doc.attr(n, "id").map(str::to_owned);
            let id = id.ok_or_else(|| Fail::range("the control has no `id`"))?;
            let mut places = d.doc.touch_places();
            places.retain(|p| p.id != id);
            let (x, y) = d.css(x, y);
            places.push(TouchPlace { id, x, y, scale });
            d.doc.set_touch_places(&places);
            Ok(())
        })
    }
}
