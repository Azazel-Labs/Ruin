//! Quotation generation and locale changes use the shared document path through C.
#![allow(unsafe_code)]
use ruin_capi::ffi::RUIN_CHANGE_FAILED;
use ruin_capi::{document::*, ffi::*};
use std::ffi::CString;

unsafe fn pixels(doc: *mut RuinDocument) -> Vec<u8> {
    // SAFETY: caller supplies a live document; the output lives through copy and is freed once.
    unsafe {
        ruin_document_update(doc, 320, 80, 1.0);
        assert_eq!(ruin_document_diagnostics(doc).len, 0);
        let mut image = RuinImage {
            width: 0,
            height: 0,
            pixels: std::ptr::null_mut(),
            len: 0,
        };
        assert_eq!(ruin_document_render_cpu(doc, &mut image), RUIN_OK);
        let result = std::slice::from_raw_parts(image.pixels, image.len).to_vec();
        ruin_image_free(&mut image);
        result
    }
}
#[test]
fn automatic_marks_follow_c_locale_edits_and_match_explicit_pairs() {
    // SAFETY: all inputs live through their calls, document handles are freed once after use.
    unsafe {
        let doc = ruin_document_from_html(
            c"<div id='root' lang='en'><q>Outer<q>inner</q></q></div>".as_ptr(),
            RUIN_NUL,
        );
        assert!(!doc.is_null());
        let root = ruin_document_element(doc, c"root".as_ptr(), RUIN_NUL);
        let mut previous = None;
        for (language, pairs) in [
            ("en", "'“' '”' '‘' '’'"),
            ("de", "'„' '“' '‚' '‘'"),
            ("ja", "'「' '」' '『' '』'"),
        ] {
            let language = CString::new(language).unwrap();
            assert_ne!(
                ruin_document_set_attr(doc, root, c"lang".as_ptr(), RUIN_NUL, language.as_ptr(), RUIN_NUL),
                RUIN_CHANGE_FAILED
            );
            let html = CString::new(format!(r#"<div style="quotes:{pairs}"><q>Outer<q>inner</q></q></div>"#)).unwrap();
            let reference = ruin_document_from_html(html.as_ptr(), RUIN_NUL);
            assert!(!reference.is_null());
            let actual = pixels(doc);
            assert_eq!(actual, pixels(reference));
            if let Some(last) = previous {
                assert_ne!(actual, last);
            }
            previous = Some(actual);
            ruin_document_free(reference);
        }
        ruin_document_free(doc);
    }
}
