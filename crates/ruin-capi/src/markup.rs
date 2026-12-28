//! Reading and driving markup from a C host: values, attributes, text and scrolling.
//! These calls share the document used by immediate mode. Change markup outside its owned root.

use crate::document::{RuinDocument, RuinNode, handle_of};
use crate::ffi::{Fail, RuinChange, RuinStatus, RuinStr, finite, keep, put, utf8, with, with_change, with_status};
use ruin::dom::NodeKind;
use std::ffi::c_char;

/// Sets a field or control's value (including textarea, slider and select), returning whether it changed.
/// Unlike changing a value attribute, this changes the live edited value. A non-value node is an error.
///
/// # Safety
/// `doc` is null or live and exclusively used; `text` is readable for `len` bytes (or `RUIN_NUL`).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_set_value(
    doc: *mut RuinDocument,
    node: RuinNode,
    text: *const c_char,
    len: usize,
) -> RuinChange {
    // SAFETY: the caller provides a live handle and readable string.
    unsafe {
        with_change(doc, |d| {
            let n = d.node(node)?;
            let text = utf8(text, len, "value")?;
            if d.doc.value(n).is_none() {
                return Err(Fail::range("node has no editable value"));
            }
            Ok(d.doc.set_value(n, text))
        })
    }
}

/// Reads an element's attribute. A null result pointer means absent; an empty attribute has a nonnull
/// pointer and length zero. The result lasts until the next call on the document.
///
/// # Safety
/// `doc` is null or live and exclusively used; `name` is readable for `len` bytes (or `RUIN_NUL`).
#[unsafe(no_mangle)]
#[cfg_attr(abi, returns(optional))]
pub unsafe extern "C" fn ruin_document_attr(
    doc: *mut RuinDocument,
    node: RuinNode,
    name: *const c_char,
    len: usize,
) -> RuinStr {
    // SAFETY: the caller provides a live handle and readable string.
    unsafe {
        with(doc, RuinStr::EMPTY, |d| {
            let n = d.node(node)?;
            let name = utf8(name, len, "attribute name")?;
            let element = d
                .doc
                .tree()
                .element(n)
                .ok_or_else(|| Fail::range("node is not an element"))?;
            let attr = d.doc.atoms().get(name).and_then(|name| element.attr(name));
            Ok(attr.map_or(RuinStr::EMPTY, |a| keep(&mut d.out, &a.value)))
        })
    }
}

/// Concatenates a node's descendant text in document order (including the node itself if it is text).
/// Does not serialize tags or read a field's edited value; use ruin_document_value for that.
/// The result lasts until the next call on the document.
///
/// # Safety
/// `doc` is null or a live document exclusively used during this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_text_content(doc: *mut RuinDocument, node: RuinNode) -> RuinStr {
    // SAFETY: the caller provides a live, exclusively used document.
    unsafe {
        with(doc, RuinStr::EMPTY, |d| {
            let mut stack = vec![d.node(node)?];
            let mut text = String::new();
            while let Some(n) = stack.pop() {
                if let Some(node) = d.doc.tree().get(n) {
                    if let NodeKind::Text(t) = &node.kind {
                        text.push_str(t);
                    }
                    let start = stack.len();
                    stack.extend(d.doc.tree().children(n));
                    stack[start..].reverse();
                }
            }
            Ok(keep(&mut d.out, &text))
        })
    }
}

/// Scrolls a laid-out container to a target-pixel offset, clamped to its scroll range. Update before the first call
/// and after any change, as with other document edits.
///
/// # Safety
/// `doc` is null or a live document exclusively used during this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_scroll_to(doc: *mut RuinDocument, node: RuinNode, x: f32, y: f32) -> RuinChange {
    // SAFETY: the caller provides a live, exclusively used document.
    unsafe {
        with_change(doc, |d| {
            finite(x)?;
            finite(y)?;
            let n = d.node(node)?;
            Ok(d.doc.scroll_to(n, d.css(x, y)))
        })
    }
}

/// Reads a node's scroll offset in target pixels. `x` and `y` must be writable.
///
/// # Safety
/// `doc` is null or live and exclusively used; output pointers are null or writable floats.
#[unsafe(no_mangle)]
#[cfg_attr(abi, out(x, y), required(x, y))]
pub unsafe extern "C" fn ruin_document_scroll_offset(
    doc: *mut RuinDocument,
    node: RuinNode,
    x: *mut f32,
    y: *mut f32,
) -> RuinStatus {
    // SAFETY: the caller provides a live handle and writable outputs.
    unsafe {
        with_status(doc, |d| {
            let n = d.node(node)?;
            if x.is_null() || y.is_null() {
                return Err(Fail::null("scroll output"));
            }
            let (a, b) = d.doc.scroll_offset(n);
            put(x, a * d.scale);
            put(y, b * d.scale);
            Ok(())
        })
    }
}

/// Whether a mouse pressed at a position of the last updated frame, in target pixels, moves the window the page is in, as
/// on a title bar: the topmost element there has `window-drag: move`. A host with a window of its own asks this before
/// it gives the page a press, and drags the window instead when it's so.
///
/// # Safety
/// `doc` is null or a live document exclusively used during this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_window_drag_at(doc: *mut RuinDocument, x: f32, y: f32) -> bool {
    // SAFETY: the caller provides a live, exclusively used document.
    unsafe {
        with(doc, false, |d| {
            finite(x)?;
            finite(y)?;
            let (x, y) = d.css(x, y);
            Ok(d.doc.window_drag_at(x, y))
        })
    }
}

/// Hit tests the last updated frame at a position in target pixels; zero means no element.
///
/// # Safety
/// `doc` is null or a live document exclusively used during this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_hit_test(doc: *mut RuinDocument, x: f32, y: f32) -> RuinNode {
    // SAFETY: the caller provides a live, exclusively used document.
    unsafe {
        with(doc, 0, |d| {
            finite(x)?;
            finite(y)?;
            let (x, y) = d.css(x, y);
            Ok(d.doc.hit_test(x, y).map_or(0, handle_of))
        })
    }
}
