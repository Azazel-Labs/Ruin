//! Growable UTF-8 strings owned by the host, for immediate-mode text fields. No fixed buffer or truncation.

use ruin::Change;
use std::ffi::c_char;

use crate::ffi::{Handle, RuinChange, RuinStr, free, guard, keep, utf8, with, with_change};

/// A growable UTF-8 value. The host owns it and frees it with [`ruin_string_free`].
pub struct RuinString {
    pub(crate) value: String,
    out: String,
    poisoned: bool,
}

impl Handle for RuinString {
    const NAME: &'static str = "string";
    fn poisoned(&mut self) -> &mut bool {
        &mut self.poisoned
    }
}

/// Copies UTF-8 into a new growable string, or returns null on failure.
///
/// # Safety
/// `text` points to `len` readable bytes, or is NUL-terminated when `len` is `RUIN_NUL`.
#[unsafe(no_mangle)]
#[cfg_attr(abi, returns(owned))]
pub unsafe extern "C" fn ruin_string_new(text: *const c_char, len: usize) -> *mut RuinString {
    guard(std::ptr::null_mut(), || {
        // SAFETY: the caller provides readable text.
        let value = unsafe { utf8(text, len, "text")? }.to_owned();
        Ok(Box::into_raw(Box::new(RuinString {
            value,
            out: String::new(),
            poisoned: false,
        })))
    })
}

/// Frees a string; null does nothing.
///
/// # Safety
/// `text` is null or a live string not in use by another call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_string_free(text: *mut RuinString) {
    // SAFETY: the caller gives ownership of a live string, or null.
    unsafe { free(text) }
}

/// Copies a new UTF-8 value into the string.
///
/// # Safety
/// `text` is null or live and exclusively used; `value` points to `len` readable bytes (or `RUIN_NUL`).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_string_set(text: *mut RuinString, value: *const c_char, len: usize) -> RuinChange {
    // SAFETY: the caller provides the live handle and readable text.
    unsafe {
        with_change(text, |s| {
            Ok(Change::set(&mut s.value, utf8(value, len, "value")?.to_owned()))
        })
    }
}

/// A NUL-terminated copy of the value, valid until the next get or free on this string.
///
/// # Safety
/// `text` is null or a live string used by this call alone.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_string_get(text: *mut RuinString) -> RuinStr {
    // SAFETY: the caller provides a live, exclusively used handle.
    unsafe { with(text, RuinStr::EMPTY, |s| Ok(keep(&mut s.out, &s.value))) }
}
