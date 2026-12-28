//! What's wrong in a page, one problem at a time: how bad, its kind, its place and what to do about it, for a host that
//! shows them its own way.
//!
//! ```c
//! uint32_t n = ruin_document_check(doc);
//! RuinProblem p;
//! for (uint32_t i = 0; i < n && ruin_document_problem(doc, i, &p) == RUIN_OK; i++)
//!     printf("%s:%u:%u: %s\n", p.file.ptr, p.line, p.column, p.message.ptr);
//! ```

#![cfg_attr(abi, values(RuinSeverity = RUIN_SEVERITY_*))]

use ruin::{Diagnostic, Document, Severity};

use crate::document::RuinDocument;
use crate::ffi::{Fail, RUIN_ERROR_RANGE, RuinStatus, RuinStr, keep, put, with, with_status};

/// Ruin read the page and ignored this part of it, or it's likely a mistake.
pub const RUIN_SEVERITY_WARNING: u32 = 1;
/// The page didn't mean what it says, or couldn't be read past this point.
pub const RUIN_SEVERITY_ERROR: u32 = 2;

/// A problem in a page ([`ruin_document_problem`]). Its strings end with a NUL byte that their length leaves out.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RuinProblem {
    /// [`RUIN_SEVERITY_WARNING`] or [`RUIN_SEVERITY_ERROR`].
    #[cfg_attr(abi, values(RuinSeverity))]
    pub severity: u32,
    /// Where it starts: the line and the character in it, both from 1.
    pub line: u32,
    pub column: u32,
    /// Where it ends, just past its last character.
    pub end_line: u32,
    pub end_column: u32,
    /// Its kind, which stays the same from version to version: `unknown-property`.
    pub code: RuinStr,
    /// What's wrong, for people to read.
    pub message: RuinStr,
    /// What to do instead, or empty.
    pub help: RuinStr,
    /// The page or style sheet it's in, by the name it was given.
    pub file: RuinStr,
}

/// A problem as it's kept for the host to read: its place, and its strings.
struct Kept {
    severity: u32,
    from: (u32, u32),
    to: (u32, u32),
    /// Its code, message, help and file.
    strings: [String; 4],
}

/// The problems the last [`ruin_document_check`] found.
#[derive(Default)]
pub(crate) struct Problems(Vec<Kept>);

impl Problems {
    fn of(doc: &Document, found: &[Diagnostic]) -> Problems {
        let kept = found.iter().map(|d| {
            let source = doc.sources().get(d.source);
            let help = d.help.as_deref().unwrap_or_default();
            Kept {
                severity: match d.severity {
                    Severity::Warning => RUIN_SEVERITY_WARNING,
                    Severity::Error => RUIN_SEVERITY_ERROR,
                },
                from: source.line_col(d.span.start),
                to: source.line_col(d.span.end.max(d.span.start)),
                strings: [d.code, &d.message, help, &source.name].map(|s| {
                    let mut kept = String::new();
                    keep(&mut kept, s);
                    kept
                }),
            }
        });
        Problems(kept.collect())
    }
}

/// Looks the page over and returns how many problems it has, for [`ruin_document_problem`] to read one by one: those
/// [`ruin_document_diagnostics`](crate::document::ruin_document_diagnostics) lists, and likely mistakes besides, such
/// as a file the page names that it was never given, a class close to one in a rule, characters no font has, or
/// `{{gold}}` on a page no model was bound to. Call it once the page has its files, its model and an update, while you work on the page: it reads all of it, so not each frame.
/// Returns 0 for a null or unusable document too, with the reason in
/// [`ruin_last_error`](crate::ffi::ruin_last_error).
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_check(doc: *mut RuinDocument) -> u32 {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with(doc, 0, |d| {
            let mut found = d.doc.diagnostics();
            if let Some(frame) = d.doc.current() {
                found.extend(frame.diagnostics.iter().cloned());
            }
            found.extend(d.doc.lints());
            #[cfg(feature = "bind")]
            found.extend(ruin::bind::unbound(&d.doc));
            d.problems = Problems::of(&d.doc, &found);
            Ok(d.problems.0.len() as u32)
        })
    }
}

/// Writes problem `index` of those the last [`ruin_document_check`] found to `out`. Its strings are valid until the
/// next check of the document, or until it's freed. Fails with [`RUIN_ERROR_RANGE`] past the last one.
///
/// # Safety
///
/// `doc` is null or a live document; `out` is null or writable.
#[unsafe(no_mangle)]
#[cfg_attr(abi, required(out))]
pub unsafe extern "C" fn ruin_document_problem(
    doc: *mut RuinDocument,
    index: u32,
    out: *mut RuinProblem,
) -> RuinStatus {
    // SAFETY: the caller promises `doc` is null or live, and `out` null or writable.
    unsafe {
        with_status(doc, |d| {
            if out.is_null() {
                return Err(Fail::null("out"));
            }
            let all = &d.problems.0;
            let p = all.get(index as usize).ok_or_else(|| {
                let count = all.len();
                Fail::new(
                    RUIN_ERROR_RANGE,
                    format!("no problem {index}: the last check found {count}"),
                )
            })?;
            let [code, message, help, file] = p.strings.each_ref().map(|s| RuinStr::of_terminated(s));
            put(
                out,
                RuinProblem {
                    severity: p.severity,
                    line: p.from.0,
                    column: p.from.1,
                    end_line: p.to.0,
                    end_column: p.to.1,
                    code,
                    message,
                    help,
                    file,
                },
            );
            Ok(())
        })
    }
}
