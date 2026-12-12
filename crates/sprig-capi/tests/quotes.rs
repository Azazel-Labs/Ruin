//! Quotation generation and locale changes use the shared document path through C.
#![allow(unsafe_code)]
use sprig_capi::{document::*, ffi::*};
use std::ffi::CString;

unsafe fn pixels(doc: *mut SprigDocument) -> Vec<u8> {
    // SAFETY: caller supplies a live document; the output lives through copy and is freed once.
    unsafe {
        sprig_document_update(doc, 320, 80, 1.0);
        assert_eq!(sprig_document_diagnostics(doc).len, 0);
        let mut image = SprigImage {
            width: 0,
            height: 0,
            pixels: std::ptr::null_mut(),
            len: 0,
        };
        assert_eq!(sprig_document_render_cpu(doc, &mut image), SPRIG_OK);
        let result = std::slice::from_raw_parts(image.pixels, image.len).to_vec();
        sprig_image_free(&mut image);
        result
    }
}
#[test]
fn automatic_marks_follow_c_locale_edits_and_match_explicit_pairs() {
    // SAFETY: all inputs live through their calls, document handles are freed once after use.
    unsafe {
        let doc = sprig_document_from_html(
            c"<div id='root' lang='en'><q>Outer<q>inner</q></q></div>".as_ptr(),
            SPRIG_NUL,
        );
        assert!(!doc.is_null());
        let root = sprig_document_element(doc, c"root".as_ptr(), SPRIG_NUL);
        let mut previous = None;
        for (language, pairs) in [
            ("en", "'“' '”' '‘' '’'"),
            ("de", "'„' '“' '‚' '‘'"),
            ("ja", "'「' '」' '『' '』'"),
        ] {
            let language = CString::new(language).unwrap();
            assert_eq!(
                sprig_document_set_attr(doc, root, c"lang".as_ptr(), SPRIG_NUL, language.as_ptr(), SPRIG_NUL),
                SPRIG_OK
            );
            let html = CString::new(format!(r#"<div style="quotes:{pairs}"><q>Outer<q>inner</q></q></div>"#)).unwrap();
            let reference = sprig_document_from_html(html.as_ptr(), SPRIG_NUL);
            assert!(!reference.is_null());
            let actual = pixels(doc);
            assert_eq!(actual, pixels(reference));
            if let Some(last) = previous {
                assert_ne!(actual, last);
            }
            previous = Some(actual);
            sprig_document_free(reference);
        }
        sprig_document_free(doc);
    }
}
