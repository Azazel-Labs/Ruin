//! The event log: what input did to the page's elements, and where its keyframe animations got to, read once a
//! frame instead of acting on each [`SprigResponse`](crate::document::SprigResponse) as it comes.
//!
//! It's off until [`sprig_document_set_event_log`] turns it on. Each input adds what it did; read the events
//! between the input and the next `sprig_document_update`, which starts the next frame's list. Animation events
//! are the last update's, until the next.

use std::ffi::c_char;

use sprig::{AnimationEventKind, EventKind, SceneEvent};

use crate::document::{SprigDocument, SprigNode, handle_of};
use crate::ffi::{Fail, SprigStatus, keep, put, with, with_status};

/// A button or link was activated, by a click, a key or a gamepad.
pub const SPRIG_EVENT_ACTIVATED: u32 = 0;
/// A text field's value changed.
pub const SPRIG_EVENT_EDITED: u32 = 1;
/// Enter in a text field.
pub const SPRIG_EVENT_SUBMITTED: u32 = 2;
/// The user's focus moved to the element.
pub const SPRIG_EVENT_FOCUSED: u32 = 3;
/// The user's primary button (or a touch) went down on the element, at `x`, `y`.
pub const SPRIG_EVENT_PRESS: u32 = 4;
/// The pointer moved to `x`, `y` with the button still down on what it pressed.
pub const SPRIG_EVENT_DRAG: u32 = 5;
/// The press ended: let go, cancelled, or taken over by a scroll or a gesture. Whether it was a click is
/// [`SPRIG_EVENT_ACTIVATED`]'s to say.
pub const SPRIG_EVENT_RELEASE: u32 = 6;
/// The element, `draggable`, started being dragged.
pub const SPRIG_EVENT_DRAG_START: u32 = 7;
/// A drag came over this drop target, which takes it.
pub const SPRIG_EVENT_DRAG_ENTER: u32 = 8;
/// A drag left this drop target, or ended without landing on it.
pub const SPRIG_EVENT_DRAG_LEAVE: u32 = 9;
/// A drag was dropped on this drop target, at `x`, `y`: `sprig_document_dropped_item` has what it carried.
pub const SPRIG_EVENT_DROP: u32 = 10;
/// The element's drag ended: `dropped` says whether on a target that took it.
pub const SPRIG_EVENT_DRAG_END: u32 = 11;
/// A navigation key went down on the focused element.
pub const SPRIG_EVENT_KEY: u32 = 12;
/// The user requested a context menu at `x`, `y`.
pub const SPRIG_EVENT_CONTEXT_MENU: u32 = 13;
/// Committed text for a focused control inside `navkeys="app"`, after native controls.
pub const SPRIG_EVENT_TEXT: u32 = 14;
/// A touch went down beside the element, at `x`, `y`, on nothing that takes taps, and was moved onto it (see
/// `sprig_document_set_touch_adjustment`): the [`SPRIG_EVENT_PRESS`] that follows has the point it was moved to.
pub const SPRIG_EVENT_TOUCH_ADJUSTED: u32 = 15;
/// The mouse wheel turned over the element at `x`, `y`, and nothing under the pointer scrolled by what's left of
/// it, `dx` and `dy` in target pixels: what a map zooms by, or a 3D view's camera moves by.
pub const SPRIG_EVENT_WHEEL: u32 = 16;
/// A pointer event on a node of the scene of the 3D view that's the event's element: `scene_node` is the node and
/// `scene_event` what happened to it, a `SPRIG_SCENE_*` event, with `x`, `y`, `dx` and `dy` as for the
/// element events of the same names.
pub const SPRIG_EVENT_SCENE: u32 = 17;
/// For [`SPRIG_EVENT_SCENE`]: the primary button (or a touch) went down on the node, at `x`, `y`.
pub const SPRIG_SCENE_PRESS: u32 = 0;
/// For [`SPRIG_EVENT_SCENE`]: the pointer moved to `x`, `y` with the button still down on the node it pressed.
pub const SPRIG_SCENE_DRAG: u32 = 1;
/// For [`SPRIG_EVENT_SCENE`]: the press on the node ended.
pub const SPRIG_SCENE_RELEASE: u32 = 2;
/// For [`SPRIG_EVENT_SCENE`]: the node was pressed and let go without a drag: a click, after its release.
pub const SPRIG_SCENE_CLICK: u32 = 3;
/// For [`SPRIG_EVENT_SCENE`]: a context menu was asked for on the node, at `x`, `y`.
pub const SPRIG_SCENE_CONTEXT_MENU: u32 = 4;
/// For [`SPRIG_EVENT_SCENE`]: the wheel turned over the node at `x`, `y`, by `dx` and `dy`.
pub const SPRIG_SCENE_WHEEL: u32 = 5;
/// For [`SPRIG_EVENT_SCENE`]: a scene event newer than this header.
pub const SPRIG_SCENE_OTHER: u32 = 255;
/// Navigation operation `Tab` for [`SPRIG_EVENT_KEY`].
pub const SPRIG_NAV_TAB: u32 = 0;
/// A navigation operation newer than this header.
pub const SPRIG_NAV_OTHER: u32 = 255;
/// Navigation operation `Enter` for [`SPRIG_EVENT_KEY`].
pub const SPRIG_NAV_ENTER: u32 = 1;
/// Navigation operation `Space` for [`SPRIG_EVENT_KEY`].
pub const SPRIG_NAV_SPACE: u32 = 2;
/// Navigation operation `Up` for [`SPRIG_EVENT_KEY`].
pub const SPRIG_NAV_UP: u32 = 3;
/// Navigation operation `Down` for [`SPRIG_EVENT_KEY`].
pub const SPRIG_NAV_DOWN: u32 = 4;
/// Navigation operation `Left` for [`SPRIG_EVENT_KEY`].
pub const SPRIG_NAV_LEFT: u32 = 5;
/// Navigation operation `Right` for [`SPRIG_EVENT_KEY`].
pub const SPRIG_NAV_RIGHT: u32 = 6;
/// Navigation operation `Backspace` for [`SPRIG_EVENT_KEY`].
pub const SPRIG_NAV_BACKSPACE: u32 = 7;
/// Navigation operation `Delete` for [`SPRIG_EVENT_KEY`].
pub const SPRIG_NAV_DELETE: u32 = 8;
/// Navigation operation `Home` for [`SPRIG_EVENT_KEY`].
pub const SPRIG_NAV_HOME: u32 = 9;
/// Navigation operation `End` for [`SPRIG_EVENT_KEY`].
pub const SPRIG_NAV_END: u32 = 10;
/// Navigation operation `Escape` for [`SPRIG_EVENT_KEY`].
pub const SPRIG_NAV_ESCAPE: u32 = 11;
/// Navigation operation `SelectAll` for [`SPRIG_EVENT_KEY`].
pub const SPRIG_NAV_SELECT_ALL: u32 = 12;
/// Navigation operation `PageUp` for [`SPRIG_EVENT_KEY`].
pub const SPRIG_NAV_PAGE_UP: u32 = 13;
/// Navigation operation `PageDown` for [`SPRIG_EVENT_KEY`].
pub const SPRIG_NAV_PAGE_DOWN: u32 = 14;
/// Navigation operation `WordLeft` for [`SPRIG_EVENT_KEY`].
pub const SPRIG_NAV_WORD_LEFT: u32 = 15;
/// Navigation operation `WordRight` for [`SPRIG_EVENT_KEY`].
pub const SPRIG_NAV_WORD_RIGHT: u32 = 16;
/// Navigation operation `BackspaceWord` for [`SPRIG_EVENT_KEY`].
pub const SPRIG_NAV_BACKSPACE_WORD: u32 = 17;
/// Navigation operation `DeleteWord` for [`SPRIG_EVENT_KEY`].
pub const SPRIG_NAV_DELETE_WORD: u32 = 18;
/// Navigation operation `Copy` for [`SPRIG_EVENT_KEY`].
pub const SPRIG_NAV_COPY: u32 = 19;
/// Navigation operation `Cut` for [`SPRIG_EVENT_KEY`].
pub const SPRIG_NAV_CUT: u32 = 20;
/// Navigation operation `Paste` for [`SPRIG_EVENT_KEY`].
pub const SPRIG_NAV_PASTE: u32 = 21;
/// Request a context menu for the focused element.
pub const SPRIG_NAV_CONTEXT_MENU: u32 = 22;
/// Something newer than this header knows.
pub const SPRIG_EVENT_OTHER: u32 = 255;

/// Something one user's input did to an element.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SprigEvent {
    /// The element. For a press, a drag and a release, the deepest element under the pointer when it went down;
    /// look up from it for what matters. It may have been removed since, and then names nothing.
    pub node: SprigNode,
    /// What happened: [`SPRIG_EVENT_ACTIVATED`] and the rest.
    pub kind: u32,
    /// Whose input it was, from 1, as `sprig_document_set_input_user` numbers them.
    pub user: u32,
    /// For [`SPRIG_EVENT_PRESS`], [`SPRIG_EVENT_DRAG`], [`SPRIG_EVENT_DROP`], [`SPRIG_EVENT_CONTEXT_MENU`],
    /// [`SPRIG_EVENT_TOUCH_ADJUSTED`] and [`SPRIG_EVENT_WHEEL`], where, in target pixels.
    pub x: f32,
    pub y: f32,
    /// For [`SPRIG_EVENT_DRAG_END`], 1 when it was dropped on a target that took it.
    pub dropped: u32,
    /// For [`SPRIG_EVENT_KEY`], a `SPRIG_NAV_*` operation; zero otherwise.
    pub key: u32,
    /// For [`SPRIG_EVENT_KEY`], whether Shift was held.
    pub shift: u32,
    /// For [`SPRIG_EVENT_CONTEXT_MENU`], 1 for keyboard invocation; 0 for a pointer.
    /// Keyboard `x`, `y` anchor the focused control, not the pointer.
    pub keyboard: u32,
    /// For [`SPRIG_EVENT_TEXT`], UTF-8 bytes owned by the document, not NUL-terminated.
    /// Valid until the next document update, disabling its log, or freeing it. Copy to retain it.
    pub text: *const c_char,
    pub text_len: usize,
    /// Document clock at text input, in seconds, for type-ahead timeouts.
    pub time: f64,
    /// For [`SPRIG_EVENT_WHEEL`], how far the wheel would have scrolled, down and right positive, in target
    /// pixels.
    pub dx: f32,
    pub dy: f32,
    /// For [`SPRIG_EVENT_SCENE`], the scene's node, as `sprig_scene_add` gave it, and what happened to it: a
    /// `SPRIG_SCENE_*` event.
    pub scene_node: u64,
    pub scene_event: u32,
}

/// A keyframe animation started (its delay over).
pub const SPRIG_ANIMATION_START: u32 = 0;
/// Another of its iterations began.
pub const SPRIG_ANIMATION_ITERATION: u32 = 1;
/// It played to its end.
pub const SPRIG_ANIMATION_END: u32 = 2;
/// It stopped before its end: the element's style no longer names it.
pub const SPRIG_ANIMATION_CANCEL: u32 = 3;
/// Something newer than this header knows.
pub const SPRIG_ANIMATION_OTHER: u32 = 255;
/// A transition was generated, including during its delay.
pub const SPRIG_TRANSITION_RUN: u32 = 0;
/// A transition reached its active interval.
pub const SPRIG_TRANSITION_START: u32 = 1;
/// A transition completed its active interval.
pub const SPRIG_TRANSITION_END: u32 = 2;
/// A transition was interrupted before completion.
pub const SPRIG_TRANSITION_CANCEL: u32 = 3;
/// A transition event newer than this header knows.
pub const SPRIG_TRANSITION_OTHER: u32 = 255;

/// A retained transition notification from the last live update; enable the document event log to read it.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct SprigTransitionEvent {
    pub node: SprigNode,
    /// SPRIG_TRANSITION_RUN, START, END, CANCEL or OTHER.
    pub kind: u32,
    /// Active seconds, excluding delay.
    pub elapsed: f32,
    /// UTF-8 property name followed by NUL; valid until the next call on this document.
    /// Border colors/radii currently report their shared track name, border-color/border-radius.
    pub property: *const c_char,
    pub property_len: usize,
    /// SPRIG_PSEUDO_NONE, BEFORE, AFTER, MARKER, BEFORE_MARKER or AFTER_MARKER.
    pub pseudo: u32,
}

/// Number of transition notifications from the last update. Zero with the event log disabled.
/// # Safety
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sprig_document_transition_event_count(doc: *mut SprigDocument) -> usize {
    // SAFETY: the caller promises a null or live document.
    unsafe { with(doc, 0, |d| Ok(d.doc.transition_events().len())) }
}

/// Read a transition notification. False for a missing index; property text is borrowed until the next call.
/// These are frame notifications, not DOM dispatch or bubbling.
/// # Safety
/// `doc` is null or live; `out` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sprig_document_transition_event(
    doc: *mut SprigDocument,
    index: usize,
    out: *mut SprigTransitionEvent,
) -> bool {
    // SAFETY: the caller promises live handles and writable output where non-null.
    unsafe {
        with(doc, false, |d| {
            let out = out.as_mut().ok_or_else(|| Fail::null("out"))?;
            let Some(e) = d.doc.transition_events().get(index) else {
                return Ok(false);
            };
            let property = keep(&mut d.out, &e.property);
            *out = SprigTransitionEvent {
                node: handle_of(e.node),
                kind: match e.kind {
                    sprig::TransitionEventKind::Run => SPRIG_TRANSITION_RUN,
                    sprig::TransitionEventKind::Start => SPRIG_TRANSITION_START,
                    sprig::TransitionEventKind::End => SPRIG_TRANSITION_END,
                    sprig::TransitionEventKind::Cancel => SPRIG_TRANSITION_CANCEL,
                    _ => SPRIG_TRANSITION_OTHER,
                },
                elapsed: e.elapsed,
                property: property.ptr,
                property_len: property.len,
                pseudo: pseudo_kind(e.pseudo),
            };
            Ok(true)
        })
    }
}

fn pseudo_kind(pseudo: sprig::style::selector::PseudoElement) -> u32 {
    use sprig::style::selector::PseudoElement::*;
    match pseudo {
        None => SPRIG_PSEUDO_NONE,
        Before => SPRIG_PSEUDO_BEFORE,
        After => SPRIG_PSEUDO_AFTER,
        Marker => SPRIG_PSEUDO_MARKER,
        BeforeMarker => SPRIG_PSEUDO_BEFORE_MARKER,
        AfterMarker => SPRIG_PSEUDO_AFTER_MARKER,
    }
}
/// The element itself animates.
pub const SPRIG_PSEUDO_NONE: u32 = 0;
/// The element's `::before` animates.
pub const SPRIG_PSEUDO_BEFORE: u32 = 1;
/// The element's `::after` animates.
pub const SPRIG_PSEUDO_AFTER: u32 = 2;
/// A list item's generated marker.
pub const SPRIG_PSEUDO_MARKER: u32 = 3;
/// The marker of an element's generated before list item.
pub const SPRIG_PSEUDO_BEFORE_MARKER: u32 = 4;
/// The marker of an element's generated after list item.
pub const SPRIG_PSEUDO_AFTER_MARKER: u32 = 5;

/// Where a keyframe animation got to, as CSS's `animationstart`, `animationiteration`, `animationend` and
/// `animationcancel`.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct SprigAnimationEvent {
    /// The element it animates, or the originating element of an animated pseudo-element.
    pub node: SprigNode,
    /// What happened: [`SPRIG_ANIMATION_START`] and the rest.
    pub kind: u32,
    /// Seconds of it played then, not counting its delay (CSS's `elapsedTime`).
    pub elapsed: f32,
    /// Its `@keyframes` rule's name, `name_len` bytes followed by a NUL byte: valid until the next call on the
    /// document.
    pub name: *const c_char,
    pub name_len: usize,
    /// The generated target: [`SPRIG_PSEUDO_NONE`], [`SPRIG_PSEUDO_BEFORE`], [`SPRIG_PSEUDO_AFTER`],
    /// [`SPRIG_PSEUDO_MARKER`], [`SPRIG_PSEUDO_BEFORE_MARKER`] or [`SPRIG_PSEUDO_AFTER_MARKER`].
    pub pseudo: u32,
}

const _: () = assert!(size_of::<SprigEvent>() == 88);
const _: () = assert!(size_of::<SprigAnimationEvent>() == 40);

/// Turns the event log on or off. Turning it off drops what's logged.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sprig_document_set_event_log(doc: *mut SprigDocument, on: bool) -> SprigStatus {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with_status(doc, |d| {
            d.doc.set_event_log(on);
            Ok(())
        })
    }
}

/// How many events input logged since the last update.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sprig_document_event_count(doc: *mut SprigDocument) -> usize {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe { with(doc, 0, |d| Ok(d.doc.events().len())) }
}

/// Writes event `index` (oldest first) of those logged since the last update to `out`. False when there's no
/// such event.
///
/// # Safety
///
/// `doc` is null or a live document; `out` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sprig_document_event(doc: *mut SprigDocument, index: usize, out: *mut SprigEvent) -> bool {
    // SAFETY: the caller promises `doc` is null or live, and `out` null or writable.
    unsafe {
        with(doc, false, |d| {
            let out = out.as_mut().ok_or_else(|| Fail::null("out"))?;
            let Some(e) = d.doc.events().get(index) else {
                return Ok(false);
            };
            let s = d.scale;
            let mut ev = SprigEvent {
                node: handle_of(e.node),
                user: e.user.number().into(),
                ..SprigEvent::default()
            };
            ev.kind = match &e.kind {
                EventKind::Activated => SPRIG_EVENT_ACTIVATED,
                EventKind::Edited => SPRIG_EVENT_EDITED,
                EventKind::Submitted => SPRIG_EVENT_SUBMITTED,
                EventKind::Focused => SPRIG_EVENT_FOCUSED,
                EventKind::Press { x, y } => {
                    (ev.x, ev.y) = (x * s, y * s);
                    SPRIG_EVENT_PRESS
                }
                EventKind::Drag { x, y } => {
                    (ev.x, ev.y) = (x * s, y * s);
                    SPRIG_EVENT_DRAG
                }
                EventKind::TouchAdjusted { x, y } => {
                    (ev.x, ev.y) = (x * s, y * s);
                    SPRIG_EVENT_TOUCH_ADJUSTED
                }
                EventKind::Release => SPRIG_EVENT_RELEASE,
                EventKind::DragStart => SPRIG_EVENT_DRAG_START,
                EventKind::DragEnter => SPRIG_EVENT_DRAG_ENTER,
                EventKind::DragLeave => SPRIG_EVENT_DRAG_LEAVE,
                EventKind::Drop { x, y } => {
                    (ev.x, ev.y) = (x * s, y * s);
                    SPRIG_EVENT_DROP
                }
                EventKind::DragEnd { dropped } => {
                    ev.dropped = (*dropped).into();
                    SPRIG_EVENT_DRAG_END
                }
                EventKind::Key { key, shift } => {
                    ev.key = match key {
                        sprig::Key::Tab => SPRIG_NAV_TAB,
                        sprig::Key::Enter => SPRIG_NAV_ENTER,
                        sprig::Key::Space => SPRIG_NAV_SPACE,
                        sprig::Key::Up => SPRIG_NAV_UP,
                        sprig::Key::Down => SPRIG_NAV_DOWN,
                        sprig::Key::Left => SPRIG_NAV_LEFT,
                        sprig::Key::Right => SPRIG_NAV_RIGHT,
                        sprig::Key::Backspace => SPRIG_NAV_BACKSPACE,
                        sprig::Key::Delete => SPRIG_NAV_DELETE,
                        sprig::Key::Home => SPRIG_NAV_HOME,
                        sprig::Key::End => SPRIG_NAV_END,
                        sprig::Key::Escape => SPRIG_NAV_ESCAPE,
                        sprig::Key::SelectAll => SPRIG_NAV_SELECT_ALL,
                        sprig::Key::PageUp => SPRIG_NAV_PAGE_UP,
                        sprig::Key::PageDown => SPRIG_NAV_PAGE_DOWN,
                        sprig::Key::WordLeft => SPRIG_NAV_WORD_LEFT,
                        sprig::Key::WordRight => SPRIG_NAV_WORD_RIGHT,
                        sprig::Key::BackspaceWord => SPRIG_NAV_BACKSPACE_WORD,
                        sprig::Key::DeleteWord => SPRIG_NAV_DELETE_WORD,
                        sprig::Key::Copy => SPRIG_NAV_COPY,
                        sprig::Key::Cut => SPRIG_NAV_CUT,
                        sprig::Key::Paste => SPRIG_NAV_PASTE,
                        sprig::Key::ContextMenu => SPRIG_NAV_CONTEXT_MENU,
                        _ => SPRIG_NAV_OTHER,
                    };
                    ev.shift = (*shift).into();
                    SPRIG_EVENT_KEY
                }
                EventKind::ContextMenu { x, y, keyboard } => {
                    ev.keyboard = (*keyboard).into();
                    (ev.x, ev.y) = (x * s, y * s);
                    SPRIG_EVENT_CONTEXT_MENU
                }
                EventKind::Wheel { x, y, dx, dy } => {
                    (ev.x, ev.y) = (x * s, y * s);
                    (ev.dx, ev.dy) = (dx * s, dy * s);
                    SPRIG_EVENT_WHEEL
                }
                EventKind::Scene { node, event } => {
                    ev.scene_node = node.to_bits();
                    ev.scene_event = match *event {
                        SceneEvent::Press { x, y } => {
                            (ev.x, ev.y) = (x * s, y * s);
                            SPRIG_SCENE_PRESS
                        }
                        SceneEvent::Drag { x, y } => {
                            (ev.x, ev.y) = (x * s, y * s);
                            SPRIG_SCENE_DRAG
                        }
                        SceneEvent::Release => SPRIG_SCENE_RELEASE,
                        SceneEvent::Click => SPRIG_SCENE_CLICK,
                        SceneEvent::ContextMenu { x, y } => {
                            (ev.x, ev.y) = (x * s, y * s);
                            SPRIG_SCENE_CONTEXT_MENU
                        }
                        SceneEvent::Wheel { x, y, dx, dy } => {
                            (ev.x, ev.y) = (x * s, y * s);
                            (ev.dx, ev.dy) = (dx * s, dy * s);
                            SPRIG_SCENE_WHEEL
                        }
                        _ => SPRIG_SCENE_OTHER,
                    };
                    SPRIG_EVENT_SCENE
                }
                EventKind::Text { text, time } => {
                    ev.text = text.as_ptr().cast();
                    ev.text_len = text.len();
                    ev.time = *time;
                    SPRIG_EVENT_TEXT
                }
                _ => SPRIG_EVENT_OTHER,
            };
            *out = ev;
            Ok(true)
        })
    }
}

/// Writes how far across and down an element's border box the target pixel `x`, `y` is (a press's or a drag's) to
/// `across` and `down`, each from 0 to 1 and held there when it's outside: through the transforms and the scrolls
/// it's drawn under, as hit testing goes, so it's where the pointer is on what's seen. A slider's value or a color
/// square's saturation is read from it, with no pixels to get wrong. Fails with
/// [`SPRIG_ERROR_RANGE`](crate::ffi::SPRIG_ERROR_RANGE) when the element isn't drawn.
///
/// # Safety
///
/// `doc` is null or a live document; `across` and `down` are each null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sprig_document_fraction_in(
    doc: *mut SprigDocument,
    node: SprigNode,
    x: f32,
    y: f32,
    across: *mut f32,
    down: *mut f32,
) -> SprigStatus {
    // SAFETY: the caller promises `doc` is null or live, and `across` and `down` null or writable.
    unsafe {
        with_status(doc, |d| {
            let n = d.node(node)?;
            let s = d.scale;
            let (a, b) = d
                .doc
                .fraction_in(n, x / s, y / s)
                .ok_or_else(|| Fail::range(format!("node {node} isn't drawn")))?;
            put(across, a);
            put(down, b);
            Ok(())
        })
    }
}

/// How many animation events the last update reported.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sprig_document_animation_event_count(doc: *mut SprigDocument) -> usize {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe { with(doc, 0, |d| Ok(d.doc.animation_events().len())) }
}

/// Writes animation event `index` (oldest first) of the last update's to `out`; its name is valid until the next
/// call on the document. False when there's no such event.
///
/// # Safety
///
/// `doc` is null or a live document; `out` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sprig_document_animation_event(
    doc: *mut SprigDocument,
    index: usize,
    out: *mut SprigAnimationEvent,
) -> bool {
    // SAFETY: the caller promises `doc` is null or live, and `out` null or writable.
    unsafe {
        with(doc, false, |d| {
            let out = out.as_mut().ok_or_else(|| Fail::null("out"))?;
            let SprigDocument { doc, out: buffer, .. } = d;
            let Some(e) = doc.animation_events().get(index) else {
                return Ok(false);
            };
            let name = keep(buffer, &e.name);
            *out = SprigAnimationEvent {
                node: handle_of(e.node),
                kind: match e.kind {
                    AnimationEventKind::Start => SPRIG_ANIMATION_START,
                    AnimationEventKind::Iteration => SPRIG_ANIMATION_ITERATION,
                    AnimationEventKind::End => SPRIG_ANIMATION_END,
                    AnimationEventKind::Cancel => SPRIG_ANIMATION_CANCEL,
                    _ => SPRIG_ANIMATION_OTHER,
                },
                elapsed: e.elapsed,
                name: name.ptr,
                name_len: name.len,
                pseudo: pseudo_kind(e.pseudo),
            };
            Ok(true)
        })
    }
}
