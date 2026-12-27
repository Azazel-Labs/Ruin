//! The look of Ruin's own components (buttons, fields, windows and the rest), for markup that uses their classes.

use std::ffi::c_char;

use ruin::components::{Flavor, set_flavor};

use crate::document::RuinDocument;
use crate::ffi::{Fail, RuinStatus, utf8, with_status};

/// Installs the shared component theme and a flavor: base, editor, editor-light, app, app-dark or hud.
/// Markup using the component classes can share the immediate-mode UI's styling.
///
/// # Safety
/// `doc` is null or live and exclusively used; `name` is readable for `len` bytes (or `RUIN_NUL`).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_set_theme(
    doc: *mut RuinDocument,
    name: *const c_char,
    len: usize,
) -> RuinStatus {
    // SAFETY: the caller provides a live handle and readable string.
    unsafe {
        with_status(doc, |d| {
            let name = utf8(name, len, "theme")?;
            let flavor = Flavor::from_name(name).ok_or_else(|| Fail::range("unknown component theme"))?;
            set_flavor(&mut d.doc, flavor);
            Ok(())
        })
    }
}
