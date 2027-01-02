//! The event log: what input did to the page's elements, and where its keyframe animations got to, read once a
//! frame instead of acting on each [`RuinResponse`](crate::document::RuinResponse) as it comes.
//!
//! It's kept from the start; [`ruin_document_set_event_log`] turns it off. Each input adds what it did; read the events
//! between the input and the next `ruin_document_update`, which starts the next frame's list. Animation events
//! are the last update's, until the next.

#![cfg_attr(abi, values(RuinEventKind = RUIN_EVENT_*, RuinSceneEventKind = RUIN_SCENE_*, RuinNavKey = RUIN_NAV_*))]
#![cfg_attr(abi, values(RuinTransitionEventKind = RUIN_TRANSITION_*, RuinAnimationEventKind = RUIN_ANIMATION_*))]
#![cfg_attr(abi, values(RuinPseudo = RUIN_PSEUDO_*))]

use ruin::{AnimationEventKind, EventKind, SceneEvent};

use crate::document::{RuinDocument, RuinNode, handle_of};
use crate::ffi::{Fail, RuinChange, RuinStatus, RuinStr, keep, put, with, with_change, with_status};
use crate::input::mod_bits;

/// A button or link was activated, by a click, a key or a gamepad.
pub const RUIN_EVENT_ACTIVATED: u32 = 0;
/// A text field's value changed.
pub const RUIN_EVENT_EDITED: u32 = 1;
/// Enter in a text field.
pub const RUIN_EVENT_SUBMITTED: u32 = 2;
/// The user's focus moved to the element.
pub const RUIN_EVENT_FOCUSED: u32 = 3;
/// The user's primary button (or a touch) went down on the element, at `x`, `y`.
pub const RUIN_EVENT_PRESS: u32 = 4;
/// The pointer moved to `x`, `y` with the button still down on what it pressed.
pub const RUIN_EVENT_DRAG: u32 = 5;
/// The press ended: let go, cancelled, or taken over by a scroll or a gesture. Whether it was a click is
/// [`RUIN_EVENT_CLICKED`]'s to say.
pub const RUIN_EVENT_RELEASE: u32 = 6;
/// The element, `draggable`, started being dragged.
pub const RUIN_EVENT_DRAG_START: u32 = 7;
/// A drag came over this drop target, which takes it.
pub const RUIN_EVENT_DRAG_ENTER: u32 = 8;
/// A drag left this drop target, or ended without landing on it.
pub const RUIN_EVENT_DRAG_LEAVE: u32 = 9;
/// A drag was dropped on this drop target, at `x`, `y`: `ruin_document_dropped_item` has what it carried.
pub const RUIN_EVENT_DROP: u32 = 10;
/// The element's drag ended: `dropped` says whether on a target that took it.
pub const RUIN_EVENT_DRAG_END: u32 = 11;
/// A navigation key went down on the focused element.
pub const RUIN_EVENT_KEY: u32 = 12;
/// The user requested a context menu at `x`, `y`.
pub const RUIN_EVENT_CONTEXT_MENU: u32 = 13;
/// Committed text for a focused control inside `navkeys="app"`, after native controls.
pub const RUIN_EVENT_TEXT: u32 = 14;
/// A touch went down beside the element, at `x`, `y`, on nothing that takes taps, and was moved onto it (see
/// `ruin_document_set_touch_adjustment`): the [`RUIN_EVENT_PRESS`] that follows has the point it was moved to.
pub const RUIN_EVENT_TOUCH_ADJUSTED: u32 = 15;
/// The mouse wheel turned over the element at `x`, `y`, and nothing under the pointer scrolled by what's left of
/// it, `dx` and `dy` in target pixels: what a map zooms by, or a 3D view's camera moves by.
pub const RUIN_EVENT_WHEEL: u32 = 16;
/// A pointer event on a node of the scene of the 3D view that's the event's element: `scene_node` is the node and
/// `scene_event` what happened to it, a `RUIN_SCENE_*` event, with `x`, `y`, `dx` and `dy` as for the
/// element events of the same names.
pub const RUIN_EVENT_SCENE: u32 = 17;
/// An arrow, the d-pad or the stick found nowhere to go from the focused element, which now matches
/// `:nav-blocked`: `key` is the way, [`RUIN_NAV_UP`] and the rest. Once for each hit, not for a held key's repeats.
pub const RUIN_EVENT_NAV_BLOCKED: u32 = 18;
/// An event of the host's or the page's own, raised by `ruin_document_emit` (or `Document::emit` from Rust):
/// `name` says which, and `text` carries its detail.
pub const RUIN_EVENT_CUSTOM: u32 = 19;
/// A dialog or popover opened: by `ruin_document_show_modal` and its kin, or a button that names it.
pub const RUIN_EVENT_OPENED: u32 = 20;
/// A dialog or popover isn't open any more: by the same, Escape, or a press outside it.
pub const RUIN_EVENT_HIDDEN: u32 = 21;
/// A dialog is closing because the user pressed Escape or outside it, not by one of its buttons. A
/// [`RUIN_EVENT_CLOSE`] follows.
pub const RUIN_EVENT_CANCEL: u32 = 22;
/// A dialog closed: `ruin_document_dialog_return_value` has what with.
pub const RUIN_EVENT_CLOSE: u32 = 23;
/// The user's primary button (or a tap) went down and was let go on the element, at `x`, `y`: on anything, not only what
/// does something by itself. `count` is 2 for the second of a double click. A button's [`RUIN_EVENT_ACTIVATED`] follows,
/// which a key or a gamepad gives it as well, so a button listens for that one.
pub const RUIN_EVENT_CLICKED: u32 = 24;
/// A key of the keyboard, whichever it is, went down or came up (`down`) on the focused element, or on the body when
/// nothing is: `text` is what it means on the user's layout (`a`, `Enter`) and `name` which key it is (`KeyA`), as
/// `ruin_document_key` was given them. A navigation key has its operation in `key`, and a [`RUIN_EVENT_KEY`] follows on
/// what's focused as it goes down; the others have [`RUIN_NAV_OTHER`].
pub const RUIN_EVENT_KEYBOARD: u32 = 25;
/// For [`RUIN_EVENT_SCENE`]: the primary button (or a touch) went down on the node, at `x`, `y`.
pub const RUIN_SCENE_PRESS: u32 = 0;
/// For [`RUIN_EVENT_SCENE`]: the pointer moved to `x`, `y` with the button still down on the node it pressed.
pub const RUIN_SCENE_DRAG: u32 = 1;
/// For [`RUIN_EVENT_SCENE`]: the press on the node ended.
pub const RUIN_SCENE_RELEASE: u32 = 2;
/// For [`RUIN_EVENT_SCENE`]: the node was pressed and let go without a drag: a click, after its release.
pub const RUIN_SCENE_CLICK: u32 = 3;
/// For [`RUIN_EVENT_SCENE`]: a context menu was asked for on the node, at `x`, `y`.
pub const RUIN_SCENE_CONTEXT_MENU: u32 = 4;
/// For [`RUIN_EVENT_SCENE`]: the wheel turned over the node at `x`, `y`, by `dx` and `dy`.
pub const RUIN_SCENE_WHEEL: u32 = 5;
/// For [`RUIN_EVENT_SCENE`]: a scene event newer than this header.
pub const RUIN_SCENE_OTHER: u32 = 255;
/// Navigation operation `Tab` for [`RUIN_EVENT_KEY`].
pub const RUIN_NAV_TAB: u32 = 0;
/// A navigation operation newer than this header.
pub const RUIN_NAV_OTHER: u32 = 255;
/// Navigation operation `Enter` for [`RUIN_EVENT_KEY`].
pub const RUIN_NAV_ENTER: u32 = 1;
/// Navigation operation `Space` for [`RUIN_EVENT_KEY`].
pub const RUIN_NAV_SPACE: u32 = 2;
/// Navigation operation `Up` for [`RUIN_EVENT_KEY`].
pub const RUIN_NAV_UP: u32 = 3;
/// Navigation operation `Down` for [`RUIN_EVENT_KEY`].
pub const RUIN_NAV_DOWN: u32 = 4;
/// Navigation operation `Left` for [`RUIN_EVENT_KEY`].
pub const RUIN_NAV_LEFT: u32 = 5;
/// Navigation operation `Right` for [`RUIN_EVENT_KEY`].
pub const RUIN_NAV_RIGHT: u32 = 6;
/// Navigation operation `Backspace` for [`RUIN_EVENT_KEY`].
pub const RUIN_NAV_BACKSPACE: u32 = 7;
/// Navigation operation `Delete` for [`RUIN_EVENT_KEY`].
pub const RUIN_NAV_DELETE: u32 = 8;
/// Navigation operation `Home` for [`RUIN_EVENT_KEY`].
pub const RUIN_NAV_HOME: u32 = 9;
/// Navigation operation `End` for [`RUIN_EVENT_KEY`].
pub const RUIN_NAV_END: u32 = 10;
/// Navigation operation `Escape` for [`RUIN_EVENT_KEY`].
pub const RUIN_NAV_ESCAPE: u32 = 11;
/// Navigation operation `SelectAll` for [`RUIN_EVENT_KEY`].
pub const RUIN_NAV_SELECT_ALL: u32 = 12;
/// Navigation operation `PageUp` for [`RUIN_EVENT_KEY`].
pub const RUIN_NAV_PAGE_UP: u32 = 13;
/// Navigation operation `PageDown` for [`RUIN_EVENT_KEY`].
pub const RUIN_NAV_PAGE_DOWN: u32 = 14;
/// Navigation operation `WordLeft` for [`RUIN_EVENT_KEY`].
pub const RUIN_NAV_WORD_LEFT: u32 = 15;
/// Navigation operation `WordRight` for [`RUIN_EVENT_KEY`].
pub const RUIN_NAV_WORD_RIGHT: u32 = 16;
/// Navigation operation `BackspaceWord` for [`RUIN_EVENT_KEY`].
pub const RUIN_NAV_BACKSPACE_WORD: u32 = 17;
/// Navigation operation `DeleteWord` for [`RUIN_EVENT_KEY`].
pub const RUIN_NAV_DELETE_WORD: u32 = 18;
/// Navigation operation `Copy` for [`RUIN_EVENT_KEY`].
pub const RUIN_NAV_COPY: u32 = 19;
/// Navigation operation `Cut` for [`RUIN_EVENT_KEY`].
pub const RUIN_NAV_CUT: u32 = 20;
/// Navigation operation `Paste` for [`RUIN_EVENT_KEY`].
pub const RUIN_NAV_PASTE: u32 = 21;
/// Request a context menu for the focused element.
pub const RUIN_NAV_CONTEXT_MENU: u32 = 22;
/// Something newer than this header knows.
pub const RUIN_EVENT_OTHER: u32 = 255;

/// Something one user's input did to an element. A later release may add fields after the last, which is why
/// [`ruin_document_event`] asks for its size.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RuinEvent {
    /// The element. For a press, a drag and a release, the deepest element under the pointer when it went down;
    /// `id` says what it's in. It may have been removed since, and then names nothing.
    pub node: RuinNode,
    /// What happened: [`RUIN_EVENT_ACTIVATED`] and the rest.
    #[cfg_attr(abi, values(RuinEventKind))]
    pub kind: u32,
    /// Whose input it was, from 1, as `ruin_document_set_input_user` numbers them.
    pub user: u32,
    /// For [`RUIN_EVENT_PRESS`], [`RUIN_EVENT_DRAG`], [`RUIN_EVENT_CLICKED`], [`RUIN_EVENT_DROP`],
    /// [`RUIN_EVENT_CONTEXT_MENU`], [`RUIN_EVENT_TOUCH_ADJUSTED`] and [`RUIN_EVENT_WHEEL`], where, in target pixels.
    pub x: f32,
    pub y: f32,
    /// For [`RUIN_EVENT_DRAG_END`], 1 when it was dropped on a target that took it.
    pub dropped: u32,
    /// For [`RUIN_EVENT_KEY`] and [`RUIN_EVENT_KEYBOARD`], a `RUIN_NAV_*` operation; for [`RUIN_EVENT_NAV_BLOCKED`], the
    /// way it was blocked; zero otherwise.
    #[cfg_attr(abi, values(RuinNavKey))]
    pub key: u32,
    /// For [`RUIN_EVENT_KEY`], whether Shift was held.
    pub shift: u32,
    /// For [`RUIN_EVENT_CONTEXT_MENU`], 1 for keyboard invocation; 0 for a pointer.
    /// Keyboard `x`, `y` anchor the focused control, not the pointer.
    pub keyboard: u32,
    /// For [`RUIN_EVENT_TEXT`], for [`RUIN_EVENT_CUSTOM`]'s detail and [`RUIN_EVENT_KEYBOARD`]'s key, UTF-8 bytes owned by
    /// the document, not NUL-terminated.
    /// Valid until the next document update, disabling its log, or freeing it. Copy to retain it.
    pub text: RuinStr,
    /// Document clock at text input, in seconds, for type-ahead timeouts.
    pub time: f64,
    /// For [`RUIN_EVENT_WHEEL`], how far the wheel would have scrolled, down and right positive, in target
    /// pixels.
    pub dx: f32,
    pub dy: f32,
    /// For [`RUIN_EVENT_SCENE`], the scene's node, as `ruin_scene_add` gave it, and what happened to it: a
    /// `RUIN_SCENE_*` event.
    pub scene_node: u64,
    #[cfg_attr(abi, values(RuinSceneEventKind))]
    pub scene_event: u32,
    /// The modifier keys the user held when it happened, [`RUIN_MOD_SHIFT`](crate::input::RUIN_MOD_SHIFT) and the
    /// rest, or'd, as `ruin_document_key` last said: for a click that adds to a selection.
    #[cfg_attr(abi, values(RuinMods))]
    pub mods: u32,
    /// For [`RUIN_EVENT_CUSTOM`], its name, and for [`RUIN_EVENT_KEYBOARD`], which key it is, as `text` is held: UTF-8
    /// bytes owned by the document, not NUL-terminated.
    pub name: RuinStr,
    /// The `id` of the element or, when it has none, of the nearest one around it that has: `buy` for the picture
    /// in `<button id=buy>`. So `ruin_str_is(e.id, "buy")` says which button it was. Empty when none has one, or the
    /// element is gone by now. Held as `text` is.
    pub id: RuinStr,
    /// For [`RUIN_EVENT_CLICKED`], which click in a row it was: 2 for the second of a double click, 3 for a third, and
    /// then from 1 again.
    pub count: u32,
    /// For [`RUIN_EVENT_KEYBOARD`], 1 when the key went down and 0 when it came up.
    pub down: u32,
    /// For [`RUIN_EVENT_KEYBOARD`], 1 when it's the key repeating while it's held.
    pub repeat: u32,
}

/// The smallest `size` that [`ruin_document_event`] takes: a [`RuinEvent`]'s in the first release that asked.
const FIRST_EVENT_SIZE: usize = std::mem::offset_of!(RuinEvent, id) + size_of::<RuinStr>();

/// A navigation key's `RUIN_NAV_*` number.
pub(crate) fn nav_code(key: ruin::Key) -> u32 {
    match key {
        ruin::Key::Tab => RUIN_NAV_TAB,
        ruin::Key::Enter => RUIN_NAV_ENTER,
        ruin::Key::Space => RUIN_NAV_SPACE,
        ruin::Key::Up => RUIN_NAV_UP,
        ruin::Key::Down => RUIN_NAV_DOWN,
        ruin::Key::Left => RUIN_NAV_LEFT,
        ruin::Key::Right => RUIN_NAV_RIGHT,
        ruin::Key::Backspace => RUIN_NAV_BACKSPACE,
        ruin::Key::Delete => RUIN_NAV_DELETE,
        ruin::Key::Home => RUIN_NAV_HOME,
        ruin::Key::End => RUIN_NAV_END,
        ruin::Key::Escape => RUIN_NAV_ESCAPE,
        ruin::Key::SelectAll => RUIN_NAV_SELECT_ALL,
        ruin::Key::PageUp => RUIN_NAV_PAGE_UP,
        ruin::Key::PageDown => RUIN_NAV_PAGE_DOWN,
        ruin::Key::WordLeft => RUIN_NAV_WORD_LEFT,
        ruin::Key::WordRight => RUIN_NAV_WORD_RIGHT,
        ruin::Key::BackspaceWord => RUIN_NAV_BACKSPACE_WORD,
        ruin::Key::DeleteWord => RUIN_NAV_DELETE_WORD,
        ruin::Key::Copy => RUIN_NAV_COPY,
        ruin::Key::Cut => RUIN_NAV_CUT,
        ruin::Key::Paste => RUIN_NAV_PASTE,
        ruin::Key::ContextMenu => RUIN_NAV_CONTEXT_MENU,
        _ => RUIN_NAV_OTHER,
    }
}

/// A keyframe animation started (its delay over).
pub const RUIN_ANIMATION_START: u32 = 0;
/// Another of its iterations began.
pub const RUIN_ANIMATION_ITERATION: u32 = 1;
/// It played to its end.
pub const RUIN_ANIMATION_END: u32 = 2;
/// It stopped before its end: the element's style no longer names it.
pub const RUIN_ANIMATION_CANCEL: u32 = 3;
/// Something newer than this header knows.
pub const RUIN_ANIMATION_OTHER: u32 = 255;
/// A transition was generated, including during its delay.
pub const RUIN_TRANSITION_RUN: u32 = 0;
/// A transition reached its active interval.
pub const RUIN_TRANSITION_START: u32 = 1;
/// A transition completed its active interval.
pub const RUIN_TRANSITION_END: u32 = 2;
/// A transition was interrupted before completion.
pub const RUIN_TRANSITION_CANCEL: u32 = 3;
/// A transition event newer than this header knows.
pub const RUIN_TRANSITION_OTHER: u32 = 255;

/// A retained transition notification from the last live update.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RuinTransitionEvent {
    pub node: RuinNode,
    /// RUIN_TRANSITION_RUN, START, END, CANCEL or OTHER.
    #[cfg_attr(abi, values(RuinTransitionEventKind))]
    pub kind: u32,
    /// Active seconds, excluding delay.
    pub elapsed: f32,
    /// UTF-8 property name followed by NUL; valid until the next call on this document.
    pub property: RuinStr,
    /// RUIN_PSEUDO_NONE, BEFORE, AFTER, MARKER, BEFORE_MARKER or AFTER_MARKER.
    #[cfg_attr(abi, values(RuinPseudo))]
    pub pseudo: u32,
}

/// Number of transition notifications from the last update. Zero with the event log disabled.
/// # Safety
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_transition_event_count(doc: *mut RuinDocument) -> usize {
    // SAFETY: the caller promises a null or live document.
    unsafe { with(doc, 0, |d| Ok(d.doc.transition_events().len())) }
}

/// Read a transition notification. False for a missing index; property text is borrowed until the next call.
/// These are frame notifications, not DOM dispatch or bubbling.
/// # Safety
/// `doc` is null or live; `out` is null or writable.
#[unsafe(no_mangle)]
#[cfg_attr(abi, required(out))]
pub unsafe extern "C" fn ruin_document_transition_event(
    doc: *mut RuinDocument,
    index: usize,
    out: *mut RuinTransitionEvent,
) -> bool {
    // SAFETY: the caller promises live handles and writable output where non-null.
    unsafe {
        with(doc, false, |d| {
            let out = out.as_mut().ok_or_else(|| Fail::null("out"))?;
            let Some(e) = d.doc.transition_events().get(index) else {
                return Ok(false);
            };
            let property = keep(&mut d.out, &e.property);
            *out = RuinTransitionEvent {
                node: handle_of(e.node),
                kind: match e.kind {
                    ruin::TransitionEventKind::Run => RUIN_TRANSITION_RUN,
                    ruin::TransitionEventKind::Start => RUIN_TRANSITION_START,
                    ruin::TransitionEventKind::End => RUIN_TRANSITION_END,
                    ruin::TransitionEventKind::Cancel => RUIN_TRANSITION_CANCEL,
                    _ => RUIN_TRANSITION_OTHER,
                },
                elapsed: e.elapsed,
                property,
                pseudo: pseudo_kind(e.pseudo),
            };
            Ok(true)
        })
    }
}

fn pseudo_kind(pseudo: ruin::style::selector::PseudoElement) -> u32 {
    use ruin::style::selector::PseudoElement::*;
    match pseudo {
        None => RUIN_PSEUDO_NONE,
        Before => RUIN_PSEUDO_BEFORE,
        After => RUIN_PSEUDO_AFTER,
        Marker => RUIN_PSEUDO_MARKER,
        BeforeMarker => RUIN_PSEUDO_BEFORE_MARKER,
        AfterMarker => RUIN_PSEUDO_AFTER_MARKER,
        // None of these animates: a placeholder and a control's parts are elements, which do themselves.
        Selection | TargetText | SpellingError | GrammarError | Highlight => RUIN_PSEUDO_NONE,
        Placeholder | FirstLetter | FirstLine | ControlPart | Scrollbar => RUIN_PSEUDO_NONE,
        ScrollMarkerGroup => RUIN_PSEUDO_SCROLL_MARKER_GROUP,
        ScrollMarker => RUIN_PSEUDO_SCROLL_MARKER,
        ScrollButtonBlockStart => RUIN_PSEUDO_SCROLL_BUTTON_BLOCK_START,
        ScrollButtonInlineStart => RUIN_PSEUDO_SCROLL_BUTTON_INLINE_START,
        ScrollButtonInlineEnd => RUIN_PSEUDO_SCROLL_BUTTON_INLINE_END,
        ScrollButtonBlockEnd => RUIN_PSEUDO_SCROLL_BUTTON_BLOCK_END,
        // Only selectors name buttons by their side of the page, or all at once.
        ScrollButtonUp | ScrollButtonRight | ScrollButtonDown | ScrollButtonLeft | ScrollButtons => RUIN_PSEUDO_NONE,
        Backdrop => RUIN_PSEUDO_BACKDROP,
        // None is left: a test goes through them all.
        _ => RUIN_PSEUDO_NONE,
    }
}
/// The element itself animates.
pub const RUIN_PSEUDO_NONE: u32 = 0;
/// The element's `::before` animates.
pub const RUIN_PSEUDO_BEFORE: u32 = 1;
/// The element's `::after` animates.
pub const RUIN_PSEUDO_AFTER: u32 = 2;
/// A list item's generated marker.
pub const RUIN_PSEUDO_MARKER: u32 = 3;
/// The marker of an element's generated before list item.
pub const RUIN_PSEUDO_BEFORE_MARKER: u32 = 4;
/// The marker of an element's generated after list item.
pub const RUIN_PSEUDO_AFTER_MARKER: u32 = 5;
/// A scroll container's `::scroll-marker-group`.
pub const RUIN_PSEUDO_SCROLL_MARKER_GROUP: u32 = 6;
/// The element's `::scroll-marker`.
pub const RUIN_PSEUDO_SCROLL_MARKER: u32 = 7;
/// A scroll container's `::scroll-button()` to its block start, inline start, inline end and block end.
pub const RUIN_PSEUDO_SCROLL_BUTTON_BLOCK_START: u32 = 12;
pub const RUIN_PSEUDO_SCROLL_BUTTON_INLINE_START: u32 = 13;
pub const RUIN_PSEUDO_SCROLL_BUTTON_INLINE_END: u32 = 14;
pub const RUIN_PSEUDO_SCROLL_BUTTON_BLOCK_END: u32 = 15;
/// The `::backdrop` of a modal dialog or popover.
pub const RUIN_PSEUDO_BACKDROP: u32 = 16;

/// Where a keyframe animation got to, as CSS's `animationstart`, `animationiteration`, `animationend` and
/// `animationcancel`.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RuinAnimationEvent {
    /// The element it animates, or the originating element of an animated pseudo-element.
    pub node: RuinNode,
    /// What happened: [`RUIN_ANIMATION_START`] and the rest.
    #[cfg_attr(abi, values(RuinAnimationEventKind))]
    pub kind: u32,
    /// Seconds of it played then, not counting its delay (CSS's `elapsedTime`).
    pub elapsed: f32,
    /// Its `@keyframes` rule's name, followed by a NUL byte: valid until the next call on the document.
    pub name: RuinStr,
    /// The generated target: [`RUIN_PSEUDO_NONE`], [`RUIN_PSEUDO_BEFORE`], [`RUIN_PSEUDO_AFTER`],
    /// [`RUIN_PSEUDO_MARKER`], [`RUIN_PSEUDO_BEFORE_MARKER`] or [`RUIN_PSEUDO_AFTER_MARKER`].
    #[cfg_attr(abi, values(RuinPseudo))]
    pub pseudo: u32,
}

const _: () = assert!(cfg!(not(target_pointer_width = "64")) || size_of::<RuinEvent>() == 136);
const _: () = assert!(cfg!(not(target_pointer_width = "64")) || size_of::<RuinAnimationEvent>() == 40);

/// Turns the event log off, or on again: it's on from the start. Turning it off drops what's logged, for every reader.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_set_event_log(doc: *mut RuinDocument, on: bool) -> RuinChange {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe { with_change(doc, |d| Ok(d.doc.set_event_log(on))) }
}

/// How many events input logged since the last update.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_event_count(doc: *mut RuinDocument) -> usize {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe { with(doc, 0, |d| Ok(d.doc.events().len())) }
}

/// Writes event `index` (oldest first) of those logged since the last update to `out`, which is `size` bytes: pass
/// `sizeof` your event, `ruin_document_event(doc, i, &e, sizeof e)`. False when there's no such event.
///
/// A later release may add fields to the end of [`RuinEvent`]. A program built before that has a smaller one, and only
/// what it has room for is written. In one built after, the fields this library doesn't know are zero.
///
/// # Safety
///
/// `doc` is null or a live document; `out` is null or `size` writable bytes.
#[unsafe(no_mangle)]
#[cfg_attr(abi, required(out))]
pub unsafe extern "C" fn ruin_document_event(
    doc: *mut RuinDocument,
    index: usize,
    out: *mut RuinEvent,
    size: usize,
) -> bool {
    // SAFETY: the caller promises `doc` is null or live, and `out` null or `size` writable bytes.
    unsafe {
        with(doc, false, |d| {
            if out.is_null() {
                return Err(Fail::null("out"));
            }
            if size < FIRST_EVENT_SIZE {
                return Err(Fail::range(format!(
                    "`size` is {size}, less than a RuinEvent's {FIRST_EVENT_SIZE}: pass sizeof the event, not of a pointer to it"
                )));
            }
            let Some(e) = d.doc.events().get(index) else {
                return Ok(false);
            };
            let s = d.scale;
            let mut ev = RuinEvent {
                node: handle_of(e.node),
                user: e.user.number().into(),
                mods: mod_bits(e.mods),
                id: RuinStr::of(d.doc.closest_id(e.node).unwrap_or("")),
                ..RuinEvent::default()
            };
            ev.kind = match &e.kind {
                EventKind::Activated => RUIN_EVENT_ACTIVATED,
                EventKind::Edited => RUIN_EVENT_EDITED,
                EventKind::Submitted => RUIN_EVENT_SUBMITTED,
                EventKind::Focused => RUIN_EVENT_FOCUSED,
                EventKind::Press { x, y } => {
                    (ev.x, ev.y) = (x * s, y * s);
                    RUIN_EVENT_PRESS
                }
                EventKind::Drag { x, y } => {
                    (ev.x, ev.y) = (x * s, y * s);
                    RUIN_EVENT_DRAG
                }
                EventKind::TouchAdjusted { x, y } => {
                    (ev.x, ev.y) = (x * s, y * s);
                    RUIN_EVENT_TOUCH_ADJUSTED
                }
                EventKind::Release => RUIN_EVENT_RELEASE,
                EventKind::Clicked { x, y, count } => {
                    (ev.x, ev.y) = (x * s, y * s);
                    ev.count = (*count).into();
                    RUIN_EVENT_CLICKED
                }
                EventKind::DragStart => RUIN_EVENT_DRAG_START,
                EventKind::DragEnter => RUIN_EVENT_DRAG_ENTER,
                EventKind::DragLeave => RUIN_EVENT_DRAG_LEAVE,
                EventKind::Drop { x, y } => {
                    (ev.x, ev.y) = (x * s, y * s);
                    RUIN_EVENT_DROP
                }
                EventKind::DragEnd { dropped } => {
                    ev.dropped = (*dropped).into();
                    RUIN_EVENT_DRAG_END
                }
                EventKind::Key { key, shift } => {
                    ev.key = nav_code(*key);
                    ev.shift = (*shift).into();
                    RUIN_EVENT_KEY
                }
                EventKind::Keyboard {
                    key,
                    code,
                    down,
                    repeat,
                    nav,
                } => {
                    (ev.text, ev.name) = (RuinStr::of(key), RuinStr::of(code));
                    (ev.down, ev.repeat) = ((*down).into(), (*repeat).into());
                    ev.key = nav.map_or(RUIN_NAV_OTHER, nav_code);
                    RUIN_EVENT_KEYBOARD
                }
                EventKind::NavBlocked { toward } => {
                    ev.key = nav_code(*toward);
                    RUIN_EVENT_NAV_BLOCKED
                }
                EventKind::Toggle { open: true } => RUIN_EVENT_OPENED,
                EventKind::Toggle { open: false } => RUIN_EVENT_HIDDEN,
                EventKind::Cancel => RUIN_EVENT_CANCEL,
                EventKind::Close => RUIN_EVENT_CLOSE,
                EventKind::ContextMenu { x, y, keyboard } => {
                    ev.keyboard = (*keyboard).into();
                    (ev.x, ev.y) = (x * s, y * s);
                    RUIN_EVENT_CONTEXT_MENU
                }
                EventKind::Wheel { x, y, dx, dy } => {
                    (ev.x, ev.y) = (x * s, y * s);
                    (ev.dx, ev.dy) = (dx * s, dy * s);
                    RUIN_EVENT_WHEEL
                }
                EventKind::Scene { node, event } => {
                    ev.scene_node = node.to_bits();
                    ev.scene_event = match *event {
                        SceneEvent::Press { x, y } => {
                            (ev.x, ev.y) = (x * s, y * s);
                            RUIN_SCENE_PRESS
                        }
                        SceneEvent::Drag { x, y } => {
                            (ev.x, ev.y) = (x * s, y * s);
                            RUIN_SCENE_DRAG
                        }
                        SceneEvent::Release => RUIN_SCENE_RELEASE,
                        SceneEvent::Click => RUIN_SCENE_CLICK,
                        SceneEvent::ContextMenu { x, y } => {
                            (ev.x, ev.y) = (x * s, y * s);
                            RUIN_SCENE_CONTEXT_MENU
                        }
                        SceneEvent::Wheel { x, y, dx, dy } => {
                            (ev.x, ev.y) = (x * s, y * s);
                            (ev.dx, ev.dy) = (dx * s, dy * s);
                            RUIN_SCENE_WHEEL
                        }
                        _ => RUIN_SCENE_OTHER,
                    };
                    RUIN_EVENT_SCENE
                }
                EventKind::Text { text, time } => {
                    ev.text = RuinStr::of(text);
                    ev.time = *time;
                    RUIN_EVENT_TEXT
                }
                EventKind::Custom { name, detail } => {
                    ev.name = RuinStr::of(name);
                    ev.text = RuinStr::of(detail);
                    RUIN_EVENT_CUSTOM
                }
                _ => RUIN_EVENT_OTHER,
            };
            // As bytes: the caller's event may end sooner than this one, or later.
            let known = size.min(size_of::<RuinEvent>());
            let bytes = out.cast::<u8>();
            std::ptr::copy_nonoverlapping((&raw const ev).cast::<u8>(), bytes, known);
            bytes.add(known).write_bytes(0, size - known);
            Ok(true)
        })
    }
}

/// Writes how far across and down an element's border box the target pixel `x`, `y` is (a press's or a drag's) to
/// `across` and `down`, each from 0 to 1 and held there when it's outside: through the transforms and the scrolls
/// it's drawn under, as hit testing goes, so it's where the pointer is on what's seen. A slider's value or a color
/// square's saturation is read from it, with no pixels to get wrong. Fails with
/// [`RUIN_ERROR_RANGE`](crate::ffi::RUIN_ERROR_RANGE) when the element isn't drawn.
///
/// # Safety
///
/// `doc` is null or a live document; `across` and `down` are each null or writable.
#[unsafe(no_mangle)]
#[cfg_attr(abi, out(across, down), element(method = fraction_at))]
pub unsafe extern "C" fn ruin_document_fraction_in(
    doc: *mut RuinDocument,
    node: RuinNode,
    x: f32,
    y: f32,
    across: *mut f32,
    down: *mut f32,
) -> RuinStatus {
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
pub unsafe extern "C" fn ruin_document_animation_event_count(doc: *mut RuinDocument) -> usize {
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
#[cfg_attr(abi, required(out))]
pub unsafe extern "C" fn ruin_document_animation_event(
    doc: *mut RuinDocument,
    index: usize,
    out: *mut RuinAnimationEvent,
) -> bool {
    // SAFETY: the caller promises `doc` is null or live, and `out` null or writable.
    unsafe {
        with(doc, false, |d| {
            let out = out.as_mut().ok_or_else(|| Fail::null("out"))?;
            let RuinDocument { doc, out: buffer, .. } = d;
            let Some(e) = doc.animation_events().get(index) else {
                return Ok(false);
            };
            let name = keep(buffer, &e.name);
            *out = RuinAnimationEvent {
                node: handle_of(e.node),
                kind: match e.kind {
                    AnimationEventKind::Start => RUIN_ANIMATION_START,
                    AnimationEventKind::Iteration => RUIN_ANIMATION_ITERATION,
                    AnimationEventKind::End => RUIN_ANIMATION_END,
                    AnimationEventKind::Cancel => RUIN_ANIMATION_CANCEL,
                    _ => RUIN_ANIMATION_OTHER,
                },
                elapsed: e.elapsed,
                name,
                pseudo: pseudo_kind(e.pseudo),
            };
            Ok(true)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ruin::style::selector::PseudoElement;

    /// A new pseudo-element either has a number of its own here, or is put in the list of those that never animate.
    #[test]
    fn every_pseudo_element_that_animates_has_a_number_of_its_own() {
        use PseudoElement::*;
        let without = [
            None,
            Selection,
            Placeholder,
            ScrollButtonUp,
            ScrollButtonRight,
            ScrollButtonDown,
            ScrollButtonLeft,
            FirstLetter,
            FirstLine,
            TargetText,
            SpellingError,
            GrammarError,
            Highlight,
            ScrollButtons,
            ControlPart,
            Scrollbar,
        ];
        let of = |code: fn(u32) -> bool| {
            PseudoElement::ALL
                .iter()
                .copied()
                .filter(move |&p| code(pseudo_kind(p)))
        };
        assert_eq!(of(|c| c == RUIN_PSEUDO_NONE).collect::<Vec<_>>(), without);
        let mut codes: Vec<u32> = of(|c| c != RUIN_PSEUDO_NONE).map(pseudo_kind).collect();
        codes.sort_unstable();
        codes.dedup();
        assert_eq!(codes.len(), PseudoElement::ALL.len() - without.len());
    }
}
