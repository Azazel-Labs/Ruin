//! Document-scoped class handles: register a name once, then query and toggle it without string lookup.

use crate::document::{RuinDocument, RuinNode};
use crate::ffi::{
    Fail, RUIN_ERROR_FORMAT, RUIN_ERROR_STATE, RuinChange, RuinStatus, RuinStr, keep, put, utf8, with, with_change,
    with_status,
};
use ruin::Change;
use ruin::{ClassError, ClassId};

/// A copyable class token belonging to one document. All zeroes means no class. Do not edit its fields.
/// It remains valid until that document is freed; it does not keep the document alive. It cannot be used
/// with a different document, even if that document contains the same class name.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RuinClass {
    pub document: u64,
    pub value: u64,
}

const _: () = assert!(size_of::<RuinClass>() == 16);

impl RuinClass {
    const EMPTY: Self = Self { document: 0, value: 0 };
}

pub(crate) fn failure(error: ClassError) -> Fail {
    match error {
        ClassError::InvalidName => Fail::new(RUIN_ERROR_FORMAT, error.to_string()),
        ClassError::NotAnElement => Fail::new(RUIN_ERROR_STATE, error.to_string()),
        ClassError::ForeignClass | ClassError::StaleNode => Fail::range(error.to_string()),
    }
}

impl RuinDocument {
    fn class_of(&self, class: RuinClass) -> Result<ClassId, Fail> {
        let index = class.value.checked_sub(1).and_then(|n| usize::try_from(n).ok());
        if class.document != self.id {
            return Err(Fail::range("the class handle belongs to another document"));
        }
        index
            .and_then(|i| self.classes.get(i))
            .copied()
            .ok_or_else(|| Fail::range("the class handle is not registered in this document"))
    }
}

/// Registers one case-sensitive class token. Repeated registration returns the same value. Names must be
/// nonempty and contain no ASCII whitespace. Returns all zeroes on error; `ruin_last_error` explains it.
/// Registration does not change the page or cause redraws. No separate free is needed for class values.
///
/// # Safety
/// `doc` is null or live; `name` is readable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_class(doc: *mut RuinDocument, name: RuinStr) -> RuinClass {
    // SAFETY: the caller promises a live/null document and readable string.
    unsafe {
        with(doc, RuinClass::EMPTY, |d| {
            let name = utf8(name, "class")?;
            let class = d.doc.class(name).map_err(failure)?;
            let index = d.classes.iter().position(|&c| c == class).unwrap_or_else(|| {
                d.classes.push(class);
                d.classes.len() - 1
            });
            Ok(RuinClass {
                document: d.id,
                value: index as u64 + 1,
            })
        })
    }
}

/// Sets one registered class on an element. A class it had already is `RUIN_UNCHANGED`, and repaints nothing. A
/// foreign/unregistered class or a removed node fails with `RUIN_ERROR_RANGE`, a node that isn't an element with
/// `RUIN_ERROR_STATE`, and the page stays as it was.
///
/// # Safety
/// `doc` is null or live.
#[unsafe(no_mangle)]
#[cfg_attr(abi, element(method))]
pub unsafe extern "C" fn ruin_document_set_class_id(
    doc: *mut RuinDocument,
    node: RuinNode,
    class_id: RuinClass,
    on: bool,
) -> RuinChange {
    // SAFETY: the caller promises a live/null document.
    unsafe {
        with_change(doc, |d| {
            let class = d.class_of(class_id)?;
            let node = d.node(node)?;
            Ok(Change::when(
                d.doc.set_class_id(node, class, on).result().map_err(failure)?,
            ))
        })
    }
}

/// Whether an element has class `name`: false for a class it doesn't have, and when it fails, which `ruin_last_error`
/// says. For asking again and again, register the class with `ruin_document_class` and use
/// `ruin_document_has_class_id`.
///
/// # Safety
/// `doc` is null or live; `name` is readable.
#[unsafe(no_mangle)]
#[cfg_attr(abi, element(method))]
pub unsafe extern "C" fn ruin_document_has_class(doc: *mut RuinDocument, node: RuinNode, name: RuinStr) -> bool {
    // SAFETY: the caller promises a live/null document and readable string.
    unsafe {
        with(doc, false, |d| {
            let name = utf8(name, "class")?;
            let node = d.node(node)?;
            let class = d.doc.class(name).map_err(failure)?;
            d.doc.has_class_id(node, class).map_err(failure)
        })
    }
}

/// Reads whether an element has a registered class. On success, writes the result to `out_present` if it
/// is non-null. On failure, leaves the output unchanged. Rejects foreign class handles and removed/non-element
/// nodes. The returned status distinguishes an absent class from invalid input.
///
/// # Safety
/// `doc` is null or live; `out_present` is null or points to a writable bool.
#[unsafe(no_mangle)]
#[cfg_attr(abi, element(method))]
pub unsafe extern "C" fn ruin_document_has_class_id(
    doc: *mut RuinDocument,
    node: RuinNode,
    class_id: RuinClass,
    out_present: *mut bool,
) -> RuinStatus {
    // SAFETY: the caller promises a live/null document and a writable/null output.
    unsafe {
        with_status(doc, |d| {
            let class = d.class_of(class_id)?;
            let node = d.node(node)?;
            let present = d.doc.has_class_id(node, class).map_err(failure)?;
            put(out_present, present);
            Ok(())
        })
    }
}

/// The registered name. Empty on error; valid until the next call on the document.
///
/// # Safety
/// `doc` is null or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_class_name(doc: *mut RuinDocument, class_id: RuinClass) -> RuinStr {
    // SAFETY: the caller promises a live/null document.
    unsafe {
        with(doc, RuinStr::EMPTY, |d| {
            let class = d.class_of(class_id)?;
            let name = d.doc.class_name(class).map_err(failure)?;
            Ok(keep(&mut d.out, name))
        })
    }
}
