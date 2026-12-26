//! Form controls: checkboxes and radio buttons checked, and the options selects choose. A text field's, slider's
//! or select's value is [`ruin_document_value`](crate::document::ruin_document_value)'s.

use crate::document::{RUIN_NO_NODE, RuinDocument, RuinNode, handle_of};
use crate::ffi::with;

/// Whether a checkbox or radio button is checked: 1 when it is, 0 when it isn't, -1 for a node that's neither.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
#[cfg_attr(abi, fails(-1))]
pub unsafe extern "C" fn ruin_document_checked(doc: *mut RuinDocument, node: RuinNode) -> i32 {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with(doc, -1, |d| {
            let n = d.node(node)?;
            Ok(d.doc.checked(n).map_or(-1, i32::from))
        })
    }
}

/// Checks or unchecks a checkbox or radio button, as a script would; checking a radio button unchecks the others
/// of its group. Returns whether it changed (false for a node that's neither).
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_set_checked(doc: *mut RuinDocument, node: RuinNode, checked: bool) -> bool {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with(doc, false, |d| {
            let n = d.node(node)?;
            Ok(d.doc.set_checked(n, checked))
        })
    }
}

/// Whether a form control, or a form with all its controls, is filled in as it asks: 1 when it is, 0 when it isn't
/// (`:invalid` matches), -1 for a node that's neither a control nor a `form`. A control that's never validated (a
/// disabled or read-only one, a plain button) is valid. A click activates an invalid form's button like any other,
/// so ask this before sending what the form says.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
#[cfg_attr(abi, fails(-1))]
pub unsafe extern "C" fn ruin_document_is_valid(doc: *mut RuinDocument, node: RuinNode) -> i32 {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with(doc, -1, |d| {
            let n = d.node(node)?;
            Ok(d.doc.is_valid(n).map_or(-1, i32::from))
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
pub unsafe extern "C" fn ruin_document_selected_option(doc: *mut RuinDocument, node: RuinNode) -> RuinNode {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with(doc, RUIN_NO_NODE, |d| {
            let n = d.node(node)?;
            Ok(d.doc.selected_option(n).map_or(RUIN_NO_NODE, handle_of))
        })
    }
}

/// Chooses an option of the select it's in, as a script would; in a `multiple` select, adds it to those chosen.
/// Returns whether the choice changed (false for a node that isn't an option of a select).
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_select_option(doc: *mut RuinDocument, option: RuinNode) -> bool {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with(doc, false, |d| {
            let n = d.node(option)?;
            Ok(d.doc.select_option(n))
        })
    }
}

/// Whether an option is chosen: 1 when it is, 0 when it isn't, -1 for a node that isn't an option of a select.
/// A `multiple` select's chosen options are those this says 1 for.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
#[cfg_attr(abi, fails(-1))]
pub unsafe extern "C" fn ruin_document_option_selected(doc: *mut RuinDocument, option: RuinNode) -> i32 {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with(doc, -1, |d| {
            let n = d.node(option)?;
            Ok(d.doc.option_selected(n).map_or(-1, i32::from))
        })
    }
}

/// Chooses an option (`selected`) or lets it go, as a script setting its `selected` would: each option of a
/// `multiple` select on its own. In another select, choosing one lets the last go, and letting the chosen one go
/// does nothing. Returns whether the choice changed (false for a node that isn't an option of a select).
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_set_option_selected(
    doc: *mut RuinDocument,
    option: RuinNode,
    selected: bool,
) -> bool {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with(doc, false, |d| {
            let n = d.node(option)?;
            Ok(d.doc.set_option_selected(n, selected))
        })
    }
}

/// Whether a select's list of options is open: 1 when it is, 0 when it isn't, -1 for a node that isn't a select.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
#[cfg_attr(abi, fails(-1))]
pub unsafe extern "C" fn ruin_document_is_open(doc: *mut RuinDocument, node: RuinNode) -> i32 {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with(doc, -1, |d| {
            let n = d.node(node)?;
            Ok(d.doc.is_open(n).map_or(-1, i32::from))
        })
    }
}

/// Whether a checkbox is indeterminate (`:indeterminate`): 1 when it is, 0 when it isn't, -1 for a node that
/// isn't a checkbox.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
#[cfg_attr(abi, fails(-1))]
pub unsafe extern "C" fn ruin_document_indeterminate(doc: *mut RuinDocument, node: RuinNode) -> i32 {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with(doc, -1, |d| {
            let n = d.node(node)?;
            Ok(d.doc.indeterminate(n).map_or(-1, i32::from))
        })
    }
}

/// Makes a checkbox indeterminate or not (`:indeterminate`), as a script's `indeterminate` does; a user toggling
/// it ends it. Returns whether it changed (false for a node that isn't a checkbox).
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_set_indeterminate(doc: *mut RuinDocument, node: RuinNode, on: bool) -> bool {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with(doc, false, |d| {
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

/// Makes an element the document's target (`:target`), as a URL's fragment names one; [`RUIN_NO_NODE`] leaves
/// it with none. A host following a link to `#id` finds the element with `ruin_document_element`. Returns
/// whether the target changed.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_set_target(doc: *mut RuinDocument, node: RuinNode) -> bool {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with(doc, false, |d| {
            let node = if node == RUIN_NO_NODE {
                None
            } else {
                Some(d.node(node)?)
            };
            Ok(d.doc.set_target(node))
        })
    }
}
