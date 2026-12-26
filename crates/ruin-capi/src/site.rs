//! Where in the app's code a widget or a node was built, for the inspector: C's `__FILE__`, `__LINE__` and
//! `__func__` (`RUIN_HERE`), or C++20's `std::source_location` (`ruin_site()`). Widgets built from C record
//! no site but the ones given here; the inspector shows a widget without one as part of the nearest around it
//! that has one.

use std::borrow::Cow;
use std::ffi::c_char;

use ruin::CodeSite;

use crate::document::{RuinDocument, RuinNode};
use crate::ffi::{Fail, RUIN_ERROR_STATE, RUIN_NUL, RuinStatus, RuinStr, keep, put, utf8, with, with_status};
use crate::immediate::{RuinUi, with_ui};

/// A place in the app's code: `file` and `function` are NUL-terminated (`function` may be null), `line` is
/// one-based, and `column` is one-based or 0 when unknown. Ruin copies the strings.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RuinSite {
    pub file: *const c_char,
    pub line: u32,
    pub column: u32,
    #[cfg_attr(abi, optional)]
    pub function: *const c_char,
}

/// The site's strings, copied.
///
/// # Safety
///
/// The strings are null or NUL-terminated and readable for the call.
unsafe fn code_site(site: RuinSite) -> Result<CodeSite, Fail> {
    // SAFETY: the caller promises NUL-terminated, readable strings or null.
    let (file, function) = unsafe {
        (
            utf8(site.file, RUIN_NUL, "site file")?,
            utf8(site.function, RUIN_NUL, "site function")?,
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

/// Says where in the app's code the next widget of `ui` is built: `ruin_ui_site(ui, RUIN_HERE)`, or
/// `RUIN_UI_SITE(ui)`. The inspector shows it as where the widget was built.
///
/// # Safety
///
/// `ui` is the current callback's builder, and the site's strings are null or NUL-terminated and readable for
/// the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_ui_site(ui: *mut RuinUi, site: RuinSite) -> RuinStatus {
    // SAFETY: the caller supplies the scoped builder and readable strings, as described above.
    unsafe {
        with_ui(ui, RUIN_ERROR_STATE, |ui, _error| {
            ui.site(code_site(site)?);
            Ok(crate::ffi::RUIN_OK)
        })
    }
}

/// Records that the app's code at `site` built `node`, for the inspector: `ruin_document_set_site(doc, node,
/// RUIN_HERE)`. Copies keep their original's site; it changes nothing drawn.
///
/// # Safety
///
/// `doc` is null or a live document, and the site's strings are null or NUL-terminated and readable for the
/// call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_set_site(doc: *mut RuinDocument, node: RuinNode, site: RuinSite) -> RuinStatus {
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
#[cfg_attr(abi, out(line, column), returns(optional))]
pub unsafe extern "C" fn ruin_document_site(
    doc: *mut RuinDocument,
    node: RuinNode,
    line: *mut u32,
    column: *mut u32,
) -> RuinStr {
    // SAFETY: the caller promises `doc` is null or live, and writable or null outputs.
    unsafe {
        put(line, 0);
        put(column, 0);
        with(doc, RuinStr::EMPTY, |d| {
            let n = d.node(node)?;
            let RuinDocument { doc, out, .. } = d;
            Ok(match doc.site(n) {
                Some(site) => {
                    put(line, site.line);
                    put(column, site.column);
                    keep(out, &site.file)
                }
                None => RuinStr::EMPTY,
            })
        })
    }
}
