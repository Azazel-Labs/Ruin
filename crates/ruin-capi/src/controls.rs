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
pub unsafe extern "C" fn ruin_document_is_open(doc: *mut RuinDocument, node: RuinNode) -> i32 {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with(doc, -1, |d| {
            let n = d.node(node)?;
            Ok(d.doc.is_open(n).map_or(-1, i32::from))
        })
    }
}
