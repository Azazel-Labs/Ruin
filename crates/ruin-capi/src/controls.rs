//! Form controls: checkboxes and radio buttons checked, and the options selects choose. A text field's, slider's
//! or select's value is [`ruin_document_value`](crate::document::ruin_document_value)'s.

use crate::document::{RUIN_NO_NODE, RuinDocument, RuinNode, handle_of};
use crate::ffi::{Fail, RuinChange, with, with_change};

/// Whether a checkbox or radio button is checked. False for a node that's neither, which
/// [`ruin_last_error`](crate::ffi::ruin_last_error) says.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
#[cfg_attr(abi, element(get))]
pub unsafe extern "C" fn ruin_document_checked(doc: *mut RuinDocument, node: RuinNode) -> bool {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with(doc, false, |d| {
            let n = d.node(node)?;
            d.doc
                .checked(n)
                .ok_or_else(|| Fail::range(format!("node {node} is neither a checkbox nor a radio button")))
        })
    }
}

/// Checks or unchecks a checkbox or radio button, as a script would; checking a radio button unchecks the others of
/// its group. Fails for a node that's neither.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
#[cfg_attr(abi, element(set))]
pub unsafe extern "C" fn ruin_document_set_checked(
    doc: *mut RuinDocument,
    node: RuinNode,
    checked: bool,
) -> RuinChange {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with_change(doc, |d| {
            let n = d.node(node)?;
            Ok(d.doc.set_checked(n, checked))
        })
    }
}

/// Whether a form control, or a form with all its controls, is filled in as it asks: false when `:invalid` matches it,
/// and for a node that's neither a control nor a `form`, which [`ruin_last_error`](crate::ffi::ruin_last_error) says. A
/// control that's never validated (a disabled or read-only one, a plain button) is valid. A click activates an invalid
/// form's button like any other, so ask this before sending what the form says.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
#[cfg_attr(abi, element(get))]
pub unsafe extern "C" fn ruin_document_is_valid(doc: *mut RuinDocument, node: RuinNode) -> bool {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with(doc, false, |d| {
            let n = d.node(node)?;
            d.doc
                .is_valid(n)
                .ok_or_else(|| Fail::range(format!("node {node} is neither a form control nor a form")))
        })
    }
}

/// The form that `node` submits: the one a button is in when it's for that (not `type="button"` or `"reset"`, and not
/// disabled), and the one a text field is in, for Enter in it. [`RUIN_NO_NODE`] for anything else. Ruin sends a form nowhere
/// but to close its dialog: on [`RUIN_EVENT_ACTIVATED`](crate::events::RUIN_EVENT_ACTIVATED) or
/// [`RUIN_EVENT_SUBMITTED`](crate::events::RUIN_EVENT_SUBMITTED), ask this, then [`ruin_document_report_validity`], and
/// read what the form says.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
#[cfg_attr(abi, element(get))]
pub unsafe extern "C" fn ruin_document_submits_form(doc: *mut RuinDocument, node: RuinNode) -> RuinNode {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with(doc, RUIN_NO_NODE, |d| {
            let n = d.node(node)?;
            Ok(d.doc.submits_form(n).map_or(RUIN_NO_NODE, handle_of))
        })
    }
}

/// [`ruin_document_is_valid`], which also shows the current user what isn't filled in as it asks, as HTML's
/// `reportValidity()` does: every invalid control matches `:user-invalid`, and the first gets the focus and is scrolled to.
/// True for what's neither a control nor a form, as nothing is wrong with it.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
#[cfg_attr(abi, element(method))]
pub unsafe extern "C" fn ruin_document_report_validity(doc: *mut RuinDocument, node: RuinNode) -> bool {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with(doc, false, |d| {
            let n = d.node(node)?;
            Ok(d.doc.report_validity(d.user, n))
        })
    }
}

/// The option a select has chosen (the first, when it's `multiple`): [`RUIN_NO_NODE`] when it has none, or the
/// node isn't a select.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
#[cfg_attr(abi, element(get))]
pub unsafe extern "C" fn ruin_document_selected_option(doc: *mut RuinDocument, node: RuinNode) -> RuinNode {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with(doc, RUIN_NO_NODE, |d| {
            let n = d.node(node)?;
            Ok(d.doc.selected_option(n).map_or(RUIN_NO_NODE, handle_of))
        })
    }
}

/// Chooses an option of the select it's in, as a script would; in a `multiple` select, adds it to those chosen. Fails
/// for a node that isn't an option of a select.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
#[cfg_attr(abi, element(method = select))]
pub unsafe extern "C" fn ruin_document_select_option(doc: *mut RuinDocument, option: RuinNode) -> RuinChange {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with_change(doc, |d| {
            let n = d.node(option)?;
            Ok(d.doc.select_option(n))
        })
    }
}

/// Whether an option is chosen; a `multiple` select can have several that are. False for a node that isn't an option of a
/// select, which [`ruin_last_error`](crate::ffi::ruin_last_error) says.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
#[cfg_attr(abi, element(get = selected))]
pub unsafe extern "C" fn ruin_document_option_selected(doc: *mut RuinDocument, option: RuinNode) -> bool {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with(doc, false, |d| {
            let n = d.node(option)?;
            d.doc
                .option_selected(n)
                .ok_or_else(|| Fail::range(format!("node {option} is not an option of a select")))
        })
    }
}

/// Chooses an option (`selected`) or lets it go, as a script setting its `selected` would: each option of a
/// `multiple` select on its own. In another select, choosing one lets the last go, and letting the chosen one go does
/// nothing. Fails for a node that isn't an option of a select.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
#[cfg_attr(abi, element(set = selected))]
pub unsafe extern "C" fn ruin_document_set_option_selected(
    doc: *mut RuinDocument,
    option: RuinNode,
    selected: bool,
) -> RuinChange {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with_change(doc, |d| {
            let n = d.node(option)?;
            Ok(d.doc.set_option_selected(n, selected))
        })
    }
}

/// Whether a select's list of options is open. False for a node that isn't a select, which
/// [`ruin_last_error`](crate::ffi::ruin_last_error) says.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
#[cfg_attr(abi, element(get = is_select_open))]
pub unsafe extern "C" fn ruin_document_is_open(doc: *mut RuinDocument, node: RuinNode) -> bool {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with(doc, false, |d| {
            let n = d.node(node)?;
            d.doc
                .is_open(n)
                .ok_or_else(|| Fail::range(format!("node {node} is not a select")))
        })
    }
}

/// Whether a checkbox is indeterminate (`:indeterminate`). False for a node that isn't a checkbox, which
/// [`ruin_last_error`](crate::ffi::ruin_last_error) says.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
#[cfg_attr(abi, element(get))]
pub unsafe extern "C" fn ruin_document_indeterminate(doc: *mut RuinDocument, node: RuinNode) -> bool {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with(doc, false, |d| {
            let n = d.node(node)?;
            d.doc
                .indeterminate(n)
                .ok_or_else(|| Fail::range(format!("node {node} is not a checkbox")))
        })
    }
}

/// Makes a checkbox indeterminate or not (`:indeterminate`), as a script's `indeterminate` does; a user toggling it
/// ends it. Fails for a node that isn't a checkbox.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
#[cfg_attr(abi, element(set))]
pub unsafe extern "C" fn ruin_document_set_indeterminate(
    doc: *mut RuinDocument,
    node: RuinNode,
    on: bool,
) -> RuinChange {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with_change(doc, |d| {
            let n = d.node(node)?;
            Ok(d.doc.set_indeterminate(n, on))
        })
    }
}

/// The document's target element (`:target`), or [`RUIN_NO_NODE`] when it has none.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_target(doc: *mut RuinDocument) -> RuinNode {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with(doc, RUIN_NO_NODE, |d| {
            Ok(d.doc.target().map_or(RUIN_NO_NODE, handle_of))
        })
    }
}

/// Makes an element the document's target (`:target`), as a URL's fragment names one; [`RUIN_NO_NODE`] leaves it with
/// none. A host following a link to `#id` finds the element with `ruin_document_element`.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
#[cfg_attr(abi, element(method = make_target))]
pub unsafe extern "C" fn ruin_document_set_target(doc: *mut RuinDocument, node: RuinNode) -> RuinChange {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with_change(doc, |d| {
            let node = if node == RUIN_NO_NODE {
                None
            } else {
                Some(d.node(node)?)
            };
            Ok(d.doc.set_target(node))
        })
    }
}
