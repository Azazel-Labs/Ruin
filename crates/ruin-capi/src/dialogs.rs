//! Dialogs and popovers: `<dialog>` and `popover` elements opened over the page, as a `<button>` that names them does
//! without the host. With the event log on, `RUIN_EVENT_OPENED`, `RUIN_EVENT_HIDDEN`, `RUIN_EVENT_CANCEL` and
//! `RUIN_EVENT_CLOSE` say when.

use ruin::dom::NodeId;

use crate::document::{RUIN_NO_NODE, RuinDocument, RuinNode};
use crate::domain::user_of;
use crate::ffi::{Fail, RuinChange, RuinStr, keep, utf8, with, with_change};

/// The element `node` names, or none for [`RUIN_NO_NODE`].
fn maybe(d: &RuinDocument, node: RuinNode) -> Result<Option<NodeId>, Fail> {
    (node != RUIN_NO_NODE).then(|| d.node(node)).transpose()
}

/// Opens dialog `node` over the whole page for `user` (1 to 8). No user can use anything else until it closes: it
/// matches `:modal`, `::backdrop` covers the rest, and the focus goes into it. `RUIN_UNCHANGED` is that it was open
/// like this already. It fails for what isn't a `dialog`, isn't on the page, or is open in another way.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
#[cfg_attr(abi, element(method))]
pub unsafe extern "C" fn ruin_document_show_modal(doc: *mut RuinDocument, user: u32, node: RuinNode) -> RuinChange {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with_change(doc, |d| {
            let (user, n) = (user_of(user)?, d.node(node)?);
            Ok(d.doc.show_modal(user, n))
        })
    }
}

/// Opens dialog `node` where it is in the page, which stays usable, and moves `user`'s focus into it. It answers as
/// [`ruin_document_show_modal`] does.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
#[cfg_attr(abi, element(method))]
pub unsafe extern "C" fn ruin_document_show_dialog(doc: *mut RuinDocument, user: u32, node: RuinNode) -> RuinChange {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with_change(doc, |d| {
            let (user, n) = (user_of(user)?, d.node(node)?);
            Ok(d.doc.show_dialog(user, n))
        })
    }
}

/// Closes dialog `node`, giving the focus back to what had it. `value` is what [`ruin_document_dialog_return_value`]
/// then says; one with a null `ptr` leaves what it said. `RUIN_UNCHANGED` is that it wasn't open.
///
/// # Safety
///
/// `doc` is null or a live document; `value` is readable.
#[unsafe(no_mangle)]
#[cfg_attr(abi, optional(value), element(method))]
pub unsafe extern "C" fn ruin_document_close_dialog(
    doc: *mut RuinDocument,
    user: u32,
    node: RuinNode,
    value: RuinStr,
) -> RuinChange {
    // SAFETY: the caller promises `doc` is null or live, and the text readable.
    unsafe {
        with_change(doc, |d| {
            let (user, n) = (user_of(user)?, d.node(node)?);
            let value = if value.ptr.is_null() {
                None
            } else {
                Some(utf8(value, "value")?)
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
#[cfg_attr(abi, element(get))]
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

/// Whether `node` is a dialog that's open over the page and holds the users in it (`:modal`).
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
#[cfg_attr(abi, element(get))]
pub unsafe extern "C" fn ruin_document_is_modal(doc: *mut RuinDocument, node: RuinNode) -> bool {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with(doc, false, |d| {
            let n = d.node(node)?;
            Ok(d.doc.is_modal(n))
        })
    }
}

/// Shows popover `node`, an element with `popover`, over the page, closing the others it takes the place of. `invoker`
/// is the button it's shown for, or [`RUIN_NO_NODE`]: a press on that leaves it open, for the button to close.
/// `RUIN_UNCHANGED` is that it was shown already. It fails for what has no `popover`, isn't on the page, or is a
/// dialog that's open as one.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
#[cfg_attr(abi, optional(invoker), element(method))]
pub unsafe extern "C" fn ruin_document_show_popover(
    doc: *mut RuinDocument,
    user: u32,
    node: RuinNode,
    invoker: RuinNode,
) -> RuinChange {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with_change(doc, |d| {
            let (user, n, invoker) = (user_of(user)?, d.node(node)?, maybe(d, invoker)?);
            Ok(d.doc.show_popover(user, n, invoker))
        })
    }
}

/// Hides popover `node`, and those shown from it. `RUIN_UNCHANGED` is that it wasn't shown.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
#[cfg_attr(abi, element(method))]
pub unsafe extern "C" fn ruin_document_hide_popover(doc: *mut RuinDocument, user: u32, node: RuinNode) -> RuinChange {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with_change(doc, |d| {
            let (user, n) = (user_of(user)?, d.node(node)?);
            Ok(d.doc.hide_popover(user, n))
        })
    }
}

/// Shows popover `node` when it's hidden, for `invoker` or [`RUIN_NO_NODE`], and hides it when it's shown. Returns
/// whether it's shown now.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
#[cfg_attr(abi, optional(invoker), element(method))]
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
            Ok(d.doc.toggle_popover(user, n, invoker))
        })
    }
}

/// Whether `node` is a popover that's shown (`:popover-open`).
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
#[cfg_attr(abi, element(get))]
pub unsafe extern "C" fn ruin_document_is_popover_open(doc: *mut RuinDocument, node: RuinNode) -> bool {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with(doc, false, |d| {
            let n = d.node(node)?;
            Ok(d.doc.is_popover_open(n))
        })
    }
}
