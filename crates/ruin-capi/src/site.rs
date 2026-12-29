//! Where in the app's code a widget or a node was built, for the inspector: C's `__FILE__`, `__LINE__` and
//! `__func__` (`RUIN_HERE`), or C++20's `std::source_location` (`ruin_site()`). Widgets built from C record
//! no site but the ones given here; the inspector shows a widget without one as part of the nearest around it
//! that has one.

use std::borrow::Cow;
use std::ffi::c_char;

use ruin::CodeSite;

use crate::document::{RuinDocument, RuinNode};
use crate::ffi::{Fail, RuinChange, RuinStr, c_str, keep, put, with, with_change};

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

/// The site's file and function: the function is empty when there's none.
///
/// # Safety
///
/// The strings are null or NUL-terminated, and readable and unchanged while they're used.
pub(crate) unsafe fn names<'a>(site: RuinSite) -> Result<(&'a str, &'a str), Fail> {
    // SAFETY: the caller promises NUL-terminated, readable strings or null.
    let (file, function) = unsafe { (c_str(site.file, "site file")?, c_str(site.function, "site function")?) };
    if file.is_empty() {
        return Err(Fail::null("site file"));
    }
    Ok((file, function))
}

/// The site's strings, copied.
///
/// # Safety
///
/// The strings are null or NUL-terminated and readable for the call.
pub(crate) unsafe fn code_site(site: RuinSite) -> Result<CodeSite, Fail> {
    // SAFETY: passed on from the caller.
    let (file, function) = unsafe { names(site) }?;
    Ok(CodeSite {
        file: Cow::Owned(file.to_owned()),
        line: site.line,
        column: site.column,
        function: (!function.is_empty()).then(|| Cow::Owned(function.to_owned())),
    })
}

/// Records that the app's code at `site` built `node`, for the inspector and for
/// [`ruin_document_diagnostics`](crate::document::ruin_document_diagnostics), which tells what's wrong with a node code
/// made at its site: `ruin_document_set_site(doc, node, RUIN_HERE)`. Copies keep their original's site; it changes
/// nothing drawn.
///
/// # Safety
///
/// `doc` is null or a live document, and the site's strings are null or NUL-terminated and readable for the
/// call.
#[unsafe(no_mangle)]
#[cfg_attr(
    abi,
    element(no = "what builds an element says where it's built from, with its language's own way to know")
)]
pub unsafe extern "C" fn ruin_document_set_site(doc: *mut RuinDocument, node: RuinNode, site: RuinSite) -> RuinChange {
    // SAFETY: the caller promises `doc` is null or live, and readable strings.
    unsafe {
        with_change(doc, |d| {
            let n = d.node(node)?;
            Ok(d.doc.set_site(n, code_site(site)?))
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
#[cfg_attr(
    abi,
    out(line, column),
    returns(optional),
    element(no = "for tools: what's shown to a person is in the diagnostics and the inspector")
)]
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
