//! The look of Ruin's own components (buttons, fields, windows and the rest), for markup that uses their classes.

use ruin::components::{Flavor, set_flavor};

use crate::document::RuinDocument;
use crate::ffi::{Fail, RuinChange, RuinStr, utf8, with_change};

/// Installs the shared component theme and a flavor: base, editor, editor-light, app, app-dark or hud.
/// Markup using the component classes can share the immediate-mode UI's styling.
///
/// # Safety
/// `doc` is null or live and exclusively used; `name` is readable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_set_theme(doc: *mut RuinDocument, name: RuinStr) -> RuinChange {
    // SAFETY: the caller provides a live handle and readable string.
    unsafe {
        with_change(doc, |d| {
            let name = utf8(name, "theme")?;
            let flavor = Flavor::from_name(name).ok_or_else(|| Fail::range("unknown component theme"))?;
            Ok(set_flavor(&mut d.doc, flavor))
        })
    }
}
