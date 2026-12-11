//! Document-scoped class handles: register a name once, then query and toggle it without string lookup.

use crate::document::{SprigDocument, SprigNode};
use crate::ffi::{
    Fail, SPRIG_ERROR_FORMAT, SPRIG_ERROR_STATE, SprigStatus, SprigStr, keep, put, utf8, with, with_status,
};
use sprig::{ClassError, ClassId};
use std::ffi::c_char;

/// A copyable class token belonging to one document. All zeroes means no class. Do not edit its fields.
/// It remains valid until that document is freed; it does not keep the document alive. It cannot be used
/// with a different document, even if that document contains the same class name.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SprigClass {
    pub document: u64,
    pub value: u64,
}

const _: () = assert!(size_of::<SprigClass>() == 16);

impl SprigClass {
    const EMPTY: Self = Self { document: 0, value: 0 };
}

pub(crate) fn failure(error: ClassError) -> Fail {
    match error {
        ClassError::InvalidName => Fail::new(SPRIG_ERROR_FORMAT, error.to_string()),
        ClassError::NotAnElement => Fail::new(SPRIG_ERROR_STATE, error.to_string()),
        ClassError::ForeignClass | ClassError::StaleNode => Fail::range(error.to_string()),
    }
}

impl SprigDocument {
    fn class_of(&self, class: SprigClass) -> Result<ClassId, Fail> {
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
/// nonempty and contain no ASCII whitespace. Returns all zeroes on error; `sprig_last_error` explains it.
/// Registration does not change the page or cause redraws. No separate free is needed for class values.
///
/// # Safety
/// `doc` is null or live; `name` points to `len` readable bytes (or is NUL-terminated for `SPRIG_NUL`).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sprig_document_class(doc: *mut SprigDocument, name: *const c_char, len: usize) -> SprigClass {
    // SAFETY: the caller promises a live/null document and readable string.
    unsafe {
        with(doc, SprigClass::EMPTY, |d| {
            let name = utf8(name, len, "class")?;
            let class = d.doc.class(name).map_err(failure)?;
            let index = d.classes.iter().position(|&c| c == class).unwrap_or_else(|| {
                d.classes.push(class);
                d.classes.len() - 1
            });
            Ok(SprigClass {
                document: d.id,
                value: index as u64 + 1,
            })
        })
    }
}

/// Sets one registered class on an element. An unchanged class succeeds without invalidating the frame.
/// A foreign/unregistered class or removed node returns `SPRIG_ERROR_RANGE`; a non-element returns
/// `SPRIG_ERROR_STATE`. Failed calls do not change the page.
///
/// # Safety
/// `doc` is null or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sprig_document_set_class_id(
    doc: *mut SprigDocument,
    node: SprigNode,
    class_id: SprigClass,
    on: bool,
) -> SprigStatus {
    // SAFETY: the caller promises a live/null document.
    unsafe {
        with_status(doc, |d| {
            let class = d.class_of(class_id)?;
            let node = d.node(node)?;
            d.doc.set_class_id(node, class, on).map_err(failure)?;
            Ok(())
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
pub unsafe extern "C" fn sprig_document_has_class_id(
    doc: *mut SprigDocument,
    node: SprigNode,
    class_id: SprigClass,
    out_present: *mut bool,
) -> SprigStatus {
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
pub unsafe extern "C" fn sprig_document_class_name(doc: *mut SprigDocument, class_id: SprigClass) -> SprigStr {
    // SAFETY: the caller promises a live/null document.
    unsafe {
        with(doc, SprigStr::EMPTY, |d| {
            let class = d.class_of(class_id)?;
            let name = d.doc.class_name(class).map_err(failure)?;
            Ok(keep(&mut d.out, name))
        })
    }
}
