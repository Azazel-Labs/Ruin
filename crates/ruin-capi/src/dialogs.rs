//! Dialogs and popovers: `<dialog>` and `popover` elements opened over the page, as a `<button>` that names them does
//! without the host. With the event log on, `RUIN_EVENT_OPENED`, `RUIN_EVENT_HIDDEN`, `RUIN_EVENT_CANCEL` and
//! `RUIN_EVENT_CLOSE` say when.

use std::ffi::c_char;

use ruin::dom::NodeId;

use crate::document::{RUIN_NO_NODE, RuinDocument, RuinNode};
use crate::domain::user_of;
use crate::ffi::{Fail, RuinStr, keep, utf8, with};

/// The element `node` names, or none for [`RUIN_NO_NODE`].
fn maybe(d: &RuinDocument, node: RuinNode) -> Result<Option<NodeId>, Fail> {
    (node != RUIN_NO_NODE).then(|| d.node(node)).transpose()
}

/// Opens dialog `node` over the whole page for `user` (1 to 8), who and every other user can use nothing else until it
/// closes: it matches `:modal`, `::backdrop` covers the rest, and the focus goes into it. Returns whether it opened:
/// not when it was open, or isn't a `dialog`.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_show_modal(doc: *mut RuinDocument, user: u32, node: RuinNode) -> bool {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with(doc, false, |d| {
            let (user, n) = (user_of(user)?, d.node(node)?);
            Ok(d.doc.show_modal(user, n))
        })
    }
}

/// Opens dialog `node` where it is in the page, which stays usable, and moves `user`'s focus into it. Returns whether
/// it opened.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_show_dialog(doc: *mut RuinDocument, user: u32, node: RuinNode) -> bool {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with(doc, false, |d| {
            let (user, n) = (user_of(user)?, d.node(node)?);
            Ok(d.doc.show_dialog(user, n))
        })
    }
}

/// Closes dialog `node`, giving the focus back to what had it. `value` is what [`ruin_document_dialog_return_value`]
/// then says; null leaves what it said. Returns whether it was open.
///
/// # Safety
///
/// `doc` is null or a live document; `value` is null or points to as many readable bytes as its length says.
#[unsafe(no_mangle)]
#[cfg_attr(abi, optional(value))]
pub unsafe extern "C" fn ruin_document_close_dialog(
    doc: *mut RuinDocument,
    user: u32,
    node: RuinNode,
    value: *const c_char,
    value_len: usize,
) -> bool {
    // SAFETY: the caller promises `doc` is null or live, and the text readable.
    unsafe {
        with(doc, false, |d| {
            let (user, n) = (user_of(user)?, d.node(node)?);
            let value = match value.is_null() {
                true => None,
                false => Some(utf8(value, value_len, "value")?),
            };
            Ok(d.doc.close_dialog(user, n, value))
        })
    }
}

/// What dialog `node` was last closed with: the `value` of the button that did it, or what the host gave. Valid until
/// the next call on the document.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_dialog_return_value(doc: *mut RuinDocument, node: RuinNode) -> RuinStr {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with(doc, RuinStr::EMPTY, |d| {
            let n = d.node(node)?;
            let RuinDocument { doc, out, .. } = d;
            Ok(keep(out, doc.dialog_return_value(n)))
        })
    }
}

/// Whether `node` is a dialog that's open and holds the users in it (`:modal`).
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_is_modal(doc: *mut RuinDocument, node: RuinNode) -> bool {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with(doc, false, |d| {
            let n = d.node(node)?;
            Ok(d.doc.is_modal(n))
        })
    }
}

/// Opens what form control `node` has to choose its value from, for `user`: a date input's calendar, a color input's
/// sliders, or a select's list. Returns whether it opened: not when it's disabled or `readonly`, is open, or has none.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_show_picker(doc: *mut RuinDocument, user: u32, node: RuinNode) -> bool {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with(doc, false, |d| {
            let (user, n) = (user_of(user)?, d.node(node)?);
            Ok(d.doc.show_picker(user, n))
        })
    }
}

/// Shows popover `node`, an element with `popover`, over the page, closing the others it takes the place of. `invoker`
/// is what it's shown for, which has the focus back when it closes, or [`RUIN_NO_NODE`]. Returns whether it opened.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_show_popover(
    doc: *mut RuinDocument,
    user: u32,
    node: RuinNode,
    invoker: RuinNode,
) -> bool {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with(doc, false, |d| {
            let (user, n, invoker) = (user_of(user)?, d.node(node)?, maybe(d, invoker)?);
            Ok(d.doc.show_popover(user, n, invoker))
        })
    }
}

/// Hides popover `node`, and those shown from it. Returns whether it was open.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_hide_popover(doc: *mut RuinDocument, user: u32, node: RuinNode) -> bool {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with(doc, false, |d| {
            let (user, n) = (user_of(user)?, d.node(node)?);
            Ok(d.doc.hide_popover(user, n))
        })
    }
}

/// Shows popover `node` when it's hidden, for `invoker` or [`RUIN_NO_NODE`], and hides it when it's open. Returns whether
/// it's open now.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_toggle_popover(
    doc: *mut RuinDocument,
    user: u32,
    node: RuinNode,
    invoker: RuinNode,
) -> bool {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with(doc, false, |d| {
            let (user, n, invoker) = (user_of(user)?, d.node(node)?, maybe(d, invoker)?);
            d.doc.toggle_popover(user, n, invoker);
            Ok(d.doc.is_popover_open(n))
        })
    }
}

/// Whether `node` is a popover that's open (`:popover-open`).
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_is_popover_open(doc: *mut RuinDocument, node: RuinNode) -> bool {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with(doc, false, |d| {
            let n = d.node(node)?;
            Ok(d.doc.is_popover_open(n))
        })
    }
}
