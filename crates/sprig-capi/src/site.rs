//! Where in the app's code a widget or a node was built, for the inspector: C's `__FILE__`, `__LINE__` and
//! `__func__` (`SPRIG_HERE`), or C++20's `std::source_location` (`sprig_site()`). Widgets built from C record
//! no site but the ones given here; the inspector shows a widget without one as part of the nearest around it
//! that has one.

use std::borrow::Cow;
use std::ffi::c_char;

use sprig::CodeSite;

use crate::document::{SprigDocument, SprigNode};
use crate::ffi::{Fail, SPRIG_ERROR_STATE, SPRIG_NUL, SprigStatus, SprigStr, keep, put, utf8, with, with_status};
use crate::immediate::{SprigUi, with_ui};

/// A place in the app's code: `file` and `function` are NUL-terminated (`function` may be null), `line` is
/// one-based, and `column` is one-based or 0 when unknown. Sprig copies the strings.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct SprigSite {
    pub file: *const c_char,
    pub line: u32,
    pub column: u32,
    pub function: *const c_char,
}

/// The site's strings, copied.
///
/// # Safety
///
/// The strings are null or NUL-terminated and readable for the call.
unsafe fn code_site(site: SprigSite) -> Result<CodeSite, Fail> {
    // SAFETY: the caller promises NUL-terminated, readable strings or null.
    let (file, function) = unsafe {
        (
            utf8(site.file, SPRIG_NUL, "site file")?,
            utf8(site.function, SPRIG_NUL, "site function")?,
        )
    };
    if file.is_empty() {
        return Err(Fail::null("site file"));
    }
    Ok(CodeSite {
        file: Cow::Owned(file.to_owned()),
        line: site.line,
        column: site.column,
        function: (!function.is_empty()).then(|| Cow::Owned(function.to_owned())),
    })
}

/// Says where in the app's code the next widget of `ui` is built: `sprig_ui_site(ui, SPRIG_HERE)`, or
/// `SPRIG_UI_SITE(ui)`. The inspector shows it as where the widget was built.
///
/// # Safety
///
/// `ui` is the current callback's builder, and the site's strings are null or NUL-terminated and readable for
/// the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sprig_ui_site(ui: *mut SprigUi, site: SprigSite) -> SprigStatus {
    // SAFETY: the caller supplies the scoped builder and readable strings, as described above.
    unsafe {
        with_ui(ui, SPRIG_ERROR_STATE, |ui, _error| {
            ui.site(code_site(site)?);
            Ok(crate::ffi::SPRIG_OK)
        })
    }
}

/// Records that the app's code at `site` built `node`, for the inspector: `sprig_document_set_site(doc, node,
/// SPRIG_HERE)`. Copies keep their original's site; it changes nothing drawn.
///
/// # Safety
///
/// `doc` is null or a live document, and the site's strings are null or NUL-terminated and readable for the
/// call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sprig_document_set_site(
    doc: *mut SprigDocument,
    node: SprigNode,
    site: SprigSite,
) -> SprigStatus {
    // SAFETY: the caller promises `doc` is null or live, and readable strings.
    unsafe {
        with_status(doc, |d| {
            let n = d.node(node)?;
            d.doc.set_site(n, code_site(site)?);
            Ok(())
        })
    }
}

/// The file the app's code that built `node` is in, with its line and column put in `line` and `column` (each
/// may be null); empty, with 0s, when no site was recorded. Valid until the next call on `doc` that returns a
/// string.
///
/// # Safety
///
/// `doc` is null or a live document; `line` and `column` are null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sprig_document_site(
    doc: *mut SprigDocument,
    node: SprigNode,
    line: *mut u32,
    column: *mut u32,
) -> SprigStr {
    // SAFETY: the caller promises `doc` is null or live, and writable or null outputs.
    unsafe {
        put(line, 0);
        put(column, 0);
        with(doc, SprigStr::EMPTY, |d| {
            let n = d.node(node)?;
            let SprigDocument { doc, out, .. } = d;
            Ok(match doc.site(n) {
                Some(site) => {
                    put(line, site.line);
                    put(column, site.column);
                    keep(out, &site.file)
                }
                None => SprigStr::EMPTY,
            })
        })
    }
}
