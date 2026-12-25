//! View transitions: one page becoming another.

use crate::document::RuinDocument;
use crate::ffi::{utf8, with};
use std::ffi::c_char;

/// Shows what the host changes in the page next as a view transition: call it, change the page (put another screen in it,
/// sort a list, set a class), and update as ever. The page as it's drawn now fades into the page as the update has it, and
/// elements with a `view-transition-name` travel to where the one with their name is then. The page's rules for
/// `::view-transition-group()` and the rest say how. `types` are names with spaces between them for
/// `:active-view-transition-type()` to tell one kind of change from another (`"back"`), or empty.
///
/// The page is what it has become from the next update on: input goes to it as it is, and nothing waits for the transition's
/// end. One started while another runs goes on from what's drawn then. Returns `false`, with nothing started, before the
/// first update: there's nothing to go from.
///
/// # Safety
///
/// `doc` is null or a live document; `types` points to `len` readable bytes (or is NUL-terminated for `RUIN_NUL`).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_start_view_transition(
    doc: *mut RuinDocument,
    types: *const c_char,
    len: usize,
) -> bool {
    // SAFETY: the caller promises a live/null document and readable string.
    unsafe {
        with(doc, false, |d| {
            let types: Vec<&str> = utf8(types, len, "types")?.split_ascii_whitespace().collect();
            Ok(d.doc.start_view_transition(&types))
        })
    }
}

/// Ends the view transition that's starting or running: the page is drawn as it is from the next update on. Returns
/// whether there was one.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_skip_view_transition(doc: *mut RuinDocument) -> bool {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe { with(doc, false, |d| Ok(d.doc.skip_view_transition())) }
}

/// Whether a view transition is starting or running.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_in_view_transition(doc: *mut RuinDocument) -> bool {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe { with(doc, false, |d| Ok(d.doc.in_view_transition())) }
}
