//! Extending a document from a C host: events of its own on elements, custom states for `:state()`, custom
//! properties it registers, and reading an element's computed custom property back.

#![cfg_attr(abi, flags(RuinDefineFlags = RUIN_DEFINE_*))]

use crate::document::{RuinDocument, RuinNode};
use crate::ffi::{Fail, RuinChange, RuinStatus, RuinStr, keep, second, utf8, with, with_change, with_status};
use ruin::Inherits;
use std::ffi::c_char;

/// Raises an event of the host's own on `node` for the current input user (as
/// `ruin_document_set_input_user` set it), logged as `RUIN_EVENT_CUSTOM` with `name` and `detail`: a control of
/// the host's own tells the page what it did, as `on:knob-change` reads it from Rust. Returns false when the event
/// log is off, so nothing was logged. Fails with [`RUIN_ERROR_RANGE`](crate::ffi::RUIN_ERROR_RANGE) when `node`
/// isn't an element, or `name` has no hyphen in it (which keeps it apart from Ruin's own events) or has
/// whitespace.
///
/// # Safety
///
/// `doc` is null or a live document; `name` and `detail` are each readable for their lengths (or `RUIN_NUL`).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_emit(
    doc: *mut RuinDocument,
    node: RuinNode,
    name: *const c_char,
    name_len: usize,
    detail: *const c_char,
    detail_len: usize,
) -> bool {
    // SAFETY: the caller promises `doc` is null or live, and the strings readable.
    unsafe {
        with(doc, false, |d| {
            let n = d.node(node)?;
            let name = utf8(name, name_len, "event name")?;
            let detail = utf8(detail, detail_len, "event detail")?;
            if d.doc.tree().element(n).is_none() {
                return Err(Fail::range("node is not an element"));
            }
            if !name.contains('-') || name.contains(char::is_whitespace) {
                return Err(Fail::range(format!(
                    "event name `{name}` needs a hyphen and no whitespace, as `knob-change` has"
                )));
            }
            Ok(d.doc.emit(d.user, n, name, detail))
        })
    }
}

/// Turns custom state `state` on or off for an element, as a custom element's `states` set does on the web:
/// `my-dial:state(open)` matches while it's on, and the next update restyles what it changes. Fails with
/// [`RUIN_ERROR_RANGE`](crate::ffi::RUIN_ERROR_RANGE) when `node` isn't an element, or `state` is empty or has
/// whitespace or parentheses.
///
/// # Safety
///
/// `doc` is null or a live document; `state` is readable for `len` bytes (or `RUIN_NUL`).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_set_custom_state(
    doc: *mut RuinDocument,
    node: RuinNode,
    state: *const c_char,
    len: usize,
    on: bool,
) -> RuinChange {
    // SAFETY: the caller promises `doc` is null or live, and `state` readable.
    unsafe {
        with_change(doc, |d| {
            let n = d.node(node)?;
            let state = utf8(state, len, "state")?;
            if d.doc.tree().element(n).is_none() {
                return Err(Fail::range("node is not an element"));
            }
            if !valid_state(state) {
                return Err(Fail::range(format!(
                    "custom state `{state}` must be a name, with no whitespace or parentheses"
                )));
            }
            Ok(d.doc.set_custom_state(n, state, on))
        })
    }
}

/// Whether custom state `state` is on for `node`, as `ruin_document_set_custom_state` set it.
///
/// # Safety
///
/// `doc` is null or a live document; `state` is readable for `len` bytes (or `RUIN_NUL`).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_has_custom_state(
    doc: *mut RuinDocument,
    node: RuinNode,
    state: *const c_char,
    len: usize,
) -> bool {
    // SAFETY: the caller promises `doc` is null or live, and `state` readable.
    unsafe {
        with(doc, false, |d| {
            let n = d.node(node)?;
            let state = utf8(state, len, "state")?;
            Ok(d.doc.has_custom_state(n, state))
        })
    }
}

fn valid_state(state: &str) -> bool {
    !state.is_empty() && !state.contains(|c: char| c.is_whitespace() || c == '(' || c == ')')
}

/// Reads custom property `name` (`--` and all) of an element as the last update computed it: what `var()`
/// would put in its place, after `@property` initial values and inheritance. A null result pointer means the
/// element has no such property, or wasn't styled. The result lasts until the next call on the document. Fails
/// with [`RUIN_ERROR_STATE`](crate::ffi::RUIN_ERROR_STATE) before the first update.
///
/// # Safety
///
/// `doc` is null or a live document; `name` is readable for `len` bytes (or `RUIN_NUL`).
#[unsafe(no_mangle)]
#[cfg_attr(abi, returns(optional))]
pub unsafe extern "C" fn ruin_document_custom_property(
    doc: *mut RuinDocument,
    node: RuinNode,
    name: *const c_char,
    len: usize,
) -> RuinStr {
    // SAFETY: the caller promises `doc` is null or live, and `name` readable.
    unsafe {
        with(doc, RuinStr::EMPTY, |d| {
            let n = d.node(node)?;
            let name = utf8(name, len, "property name")?;
            let frame = d.doc.current().ok_or_else(|| {
                Fail::new(
                    crate::ffi::RUIN_ERROR_STATE,
                    "the document has no frame yet: call ruin_document_update first",
                )
            })?;
            let value = frame.styles.get(n).and_then(|s| s.custom_property(name));
            Ok(match value {
                Some(v) => keep(&mut d.out, v),
                None => RuinStr::EMPTY,
            })
        })
    }
}

/// Whether a registered custom property's value passes to an element's children.
pub type RuinInherits = u32;
/// Each element has the initial value unless it's given one.
pub const RUIN_INHERITS_NO: RuinInherits = 0;
/// An element has its parent's unless it's given one.
pub const RUIN_INHERITS_YES: RuinInherits = 1;

/// Registers custom property `name` (`--` and all) as an `@property` rule does: with `syntax` as its `syntax`
/// descriptor writes it (`"<length>"`, `"<color>"`, `"*"`), whether it inherits, and its initial value (null for
/// none, which only `"*"` allows). It wins over the page's `@property` rules of the same name; the next update
/// styles the page anew. Fails with [`RUIN_ERROR_RANGE`](crate::ffi::RUIN_ERROR_RANGE), and the reason in
/// `ruin_last_error`, when the name, the syntax or the initial value is wrong.
///
/// # Safety
///
/// `doc` is null or a live document; `name` and `syntax` are NUL-terminated; `initial` is null or
/// NUL-terminated.
#[unsafe(no_mangle)]
#[cfg_attr(abi, optional(initial))]
pub unsafe extern "C" fn ruin_document_register_property(
    doc: *mut RuinDocument,
    name: *const c_char,
    syntax: *const c_char,
    inherits: RuinInherits,
    initial: *const c_char,
) -> RuinStatus {
    // SAFETY: the caller promises `doc` is null or live, and the strings NUL-terminated or (`initial`) null.
    unsafe {
        with_status(doc, |d| {
            if name.is_null() {
                return Err(Fail::null("name"));
            }
            if syntax.is_null() {
                return Err(Fail::null("syntax"));
            }
            let name = utf8(name, crate::ffi::RUIN_NUL, "name")?;
            let syntax = utf8(syntax, crate::ffi::RUIN_NUL, "syntax")?;
            let initial = if initial.is_null() {
                None
            } else {
                Some(utf8(initial, crate::ffi::RUIN_NUL, "initial value")?)
            };
            let inherits = Inherits::when(second(inherits, "RuinInherits")?);
            d.doc
                .register_property(name, syntax, inherits, initial)
                .map_err(|e| Fail::range(e.to_string()))
        })
    }
}

/// For `ruin_document_define_element`: the element takes focus in the Tab order (`tabindex="0"` unless it has a
/// `tabindex`), so the keys pressed on it are logged on it as `RUIN_EVENT_KEY`.
pub const RUIN_DEFINE_FOCUSABLE: u32 = 1;
/// For `ruin_document_define_element`: a press on the element or inside it is the element's, and so is the drag
/// that follows: nothing selects text or starts a drag, and the host reads `RUIN_EVENT_PRESS`, `RUIN_EVENT_DRAG`
/// and `RUIN_EVENT_RELEASE` (with `ruin_document_fraction_in`) to work the control.
pub const RUIN_DEFINE_CAPTURE: u32 = 2;

/// A press taken for the host, which works the control from the event log.
struct Capture;

impl ruin::document::Behavior for Capture {
    fn press(&self, _: &mut ruin::document::Document, _: &ruin::document::Pointed) -> ruin::document::Handled {
        ruin::document::Handled::Taken
    }
}

/// Defines elements named `name` (a custom element name, such as `my-knob`), as `Document::define_element` does
/// from Rust: each in the page, there now or inserted later, is filled in once from `markup` (its template, or null;
/// a `<slot>` in it is where the element's own children go), the definition's style sheet `css` (or null) gives
/// it its default look, under the page's own rules, and `:defined` matches it. `flags` are
/// [`RUIN_DEFINE_FOCUSABLE`] and [`RUIN_DEFINE_CAPTURE`]. Fails with
/// [`RUIN_ERROR_RANGE`](crate::ffi::RUIN_ERROR_RANGE) when the name isn't a custom element name or is defined
/// already, or `flags` has a bit this header doesn't name.
///
/// # Safety
///
/// `doc` is null or a live document; `name` is NUL-terminated; `markup` and `css` are each null or
/// NUL-terminated.
#[unsafe(no_mangle)]
#[cfg_attr(abi, values(flags = RuinDefineFlags), optional(markup, css))]
pub unsafe extern "C" fn ruin_document_define_element(
    doc: *mut RuinDocument,
    name: *const c_char,
    markup: *const c_char,
    css: *const c_char,
    flags: u32,
) -> RuinStatus {
    // SAFETY: the caller promises `doc` is null or live, and the strings NUL-terminated or (but `name`) null.
    unsafe {
        with_status(doc, |d| {
            if name.is_null() {
                return Err(Fail::null("name"));
            }
            if flags & !(RUIN_DEFINE_FOCUSABLE | RUIN_DEFINE_CAPTURE) != 0 {
                return Err(Fail::range(format!("unknown define flags {flags:#x}")));
            }
            let name = utf8(name, crate::ffi::RUIN_NUL, "name")?;
            let mut def = ruin::document::ElementDef::new();
            if !markup.is_null() {
                def = def.template(utf8(markup, crate::ffi::RUIN_NUL, "markup")?);
            }
            if !css.is_null() {
                def = def.css(utf8(css, crate::ffi::RUIN_NUL, "css")?);
            }
            if flags & RUIN_DEFINE_FOCUSABLE != 0 {
                def = def.focusable();
            }
            if flags & RUIN_DEFINE_CAPTURE != 0 {
                def = def.behavior(Capture);
            }
            d.doc.define_element(name, def).map_err(|e| Fail::range(e.to_string()))
        })
    }
}

/// Whether elements named `name` have a definition (`ruin_document_define_element`).
///
/// # Safety
///
/// `doc` is null or a live document; `name` is readable for `len` bytes (or `RUIN_NUL`).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_is_defined(doc: *mut RuinDocument, name: *const c_char, len: usize) -> bool {
    // SAFETY: the caller promises `doc` is null or live, and `name` readable.
    unsafe {
        with(doc, false, |d| {
            let name = utf8(name, len, "name")?;
            Ok(d.doc.is_defined(name))
        })
    }
}
