//! Pages cooked when a game is built: what parsing a page's HTML and CSS gives, as bytes to package beside them, so that
//! opening the page in the game doesn't parse it.
//!
//! ```c
//! // When the game is built, with the library that the game will have: open the page and give it its files, as the game does.
//! RuinDocument *doc = ruin_document_from_html(html, html_len);
//! give_files(doc);
//! report(ruin_document_diagnostics(doc));
//! RuinBytes cooked;
//! ruin_document_cook(doc, &cooked);
//! write_file("menu.html.cooked", cooked.data, cooked.len);
//!
//! // In the game: the same, with those bytes.
//! RuinDocument *doc = ruin_document_from_cooked(html, html_len, cooked, cooked_len);
//! give_files(doc);
//! ```

use std::ffi::c_char;
use std::sync::Arc;

use ruin::Document;
use ruin::cook::{BUILD, Cooked};

use crate::document::{RuinDocument, byte_slice, opened};
use crate::ffi::{Fail, RuinStatus, RuinStr, guard, put, utf8, with, with_status};

/// `len` bytes from `data`, which belong to Ruin: the function that returns them says how long they stay valid.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RuinBytes {
    pub data: *const u8,
    pub len: usize,
}

/// Cooks the page: what parsing its HTML and its style sheets gave, for [`ruin_document_from_cooked`]. Give it its files
/// first ([`ruin_document_wanted_file`](crate::files::ruin_document_wanted_file)), or its style sheets aren't in it. It's
/// the page as it was opened, without what changed on it since. The bytes written to `out` are valid until the document is
/// cooked again or freed.
///
/// Keep nothing cooked across builds of Ruin: cook at each build of the game, or keep [`ruin_cook_build`] with it.
///
/// # Safety
///
/// `doc` is null or a live document; `out` is null or writable.
#[unsafe(no_mangle)]
#[cfg_attr(abi, required(out))]
pub unsafe extern "C" fn ruin_document_cook(doc: *mut RuinDocument, out: *mut RuinBytes) -> RuinStatus {
    // SAFETY: the caller promises `doc` is null or live, and `out` null or writable.
    unsafe {
        with_status(doc, |d| {
            if out.is_null() {
                return Err(Fail::null("out"));
            }
            d.cooked = d.doc.cook();
            let (data, len) = (d.cooked.as_ptr(), d.cooked.len());
            put(out, RuinBytes { data, len });
            Ok(())
        })
    }
}

/// [`ruin_document_from_html`](crate::document::ruin_document_from_html) for a page that was cooked: what
/// [`ruin_document_cook`] gave (`cooked_len` bytes, copied before this returns) is read rather than parse the HTML and the
/// style sheets the page is given. It makes the same page. Whatever isn't what was cooked, to the byte, is parsed, and all
/// of it is when another build of Ruin cooked it or there are no bytes: [`ruin_document_was_cooked`] tells. Returns null on a
/// failure (the HTML isn't UTF-8).
///
/// # Safety
///
/// `html` and `cooked` point to as many readable bytes as their lengths say (`html` to a NUL byte, for `RUIN_NUL`).
#[unsafe(no_mangle)]
#[cfg_attr(abi, returns(owned))]
pub unsafe extern "C" fn ruin_document_from_cooked(
    html: *const c_char,
    len: usize,
    cooked: *const u8,
    cooked_len: usize,
) -> *mut RuinDocument {
    guard(std::ptr::null_mut(), || {
        // SAFETY: the caller promises `len` readable bytes at `html`, and `cooked_len` at `cooked`.
        let (html, cooked) = unsafe { (utf8(html, len, "html")?, byte_slice(cooked, cooked_len, "cooked")?) };
        let cooked = Cooked::read(cooked.to_vec()).ok().map(Arc::new);
        Ok(opened(Document::from_cooked("page.html", html, cooked.as_ref())))
    })
}

/// Whether the page's HTML was read from what was cooked of it, rather than parsed: see [`ruin_document_from_cooked`].
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_was_cooked(doc: *mut RuinDocument) -> bool {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe { with(doc, false, |d| Ok(d.doc.was_cooked())) }
}

/// Which build of Ruin's parser the library has, as a hash of its code: what another one cooked isn't read. For the key of
/// a cache of cooked pages, with the page's own files. Valid for as long as the library is loaded.
#[unsafe(no_mangle)]
#[cfg_attr(abi, fails(never), returns(forever))]
pub extern "C" fn ruin_cook_build() -> RuinStr {
    static TEXT: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    RuinStr::of_terminated(TEXT.get_or_init(|| format!("{BUILD}\0")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document::{ruin_document_free, ruin_document_from_html};
    use crate::ffi::{RUIN_NUL, RUIN_OK};
    use crate::files::{RUIN_FILE_NONE, ruin_document_load_file, ruin_document_wanted_file};

    const HTML: &std::ffi::CStr = c"<link rel=stylesheet href=a.css><p>Hi</p>";
    const CSS: &str = "p { width: 40px }";

    /// Gives the page the one file it names.
    unsafe fn give(doc: *mut RuinDocument) {
        // SAFETY: the test's document is live, and the name is read before the next call.
        unsafe {
            let mut name = RuinStr::EMPTY;
            let kind = ruin_document_wanted_file(doc, &mut name);
            let given = ruin_document_load_file(doc, kind, name.ptr, name.len, CSS.as_ptr(), CSS.len());
            assert_eq!(given, RUIN_OK);
            assert_eq!(ruin_document_wanted_file(doc, &mut name), RUIN_FILE_NONE);
        }
    }

    #[test]
    fn a_page_is_cooked_and_opened_from_that() {
        // SAFETY: each document is live until it's freed here, and the bytes are read while theirs is.
        unsafe {
            let made = ruin_document_from_html(HTML.as_ptr(), RUIN_NUL);
            give(made);
            assert!(!ruin_document_was_cooked(made));
            let mut cooked = RuinBytes {
                data: std::ptr::null(),
                len: 0,
            };
            assert_eq!(ruin_document_cook(made, &mut cooked), RUIN_OK);
            let bytes = std::slice::from_raw_parts(cooked.data, cooked.len).to_vec();
            ruin_document_free(made);
            assert_eq!(
                Cooked::read(bytes.clone()).unwrap().used(),
                (2, 0),
                "the page and its sheet"
            );

            let read = ruin_document_from_cooked(HTML.as_ptr(), RUIN_NUL, bytes.as_ptr(), bytes.len());
            give(read);
            assert!(ruin_document_was_cooked(read));
            assert_eq!((*read).doc.cook(), bytes);
            ruin_document_free(read);

            for not in [&bytes[..bytes.len() - 1], b"another build's", b""] {
                let parsed = ruin_document_from_cooked(HTML.as_ptr(), RUIN_NUL, not.as_ptr(), not.len());
                give(parsed);
                assert!(!ruin_document_was_cooked(parsed));
                assert_eq!((*parsed).doc.cook(), bytes);
                ruin_document_free(parsed);
            }
        }
    }
}
