//! Quotation generation and locale changes use the shared document path through C.
#![allow(unsafe_code)]
use ruin_capi::ffi::RUIN_CHANGE_FAILED;
use ruin_capi::{document::*, ffi::*};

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
        let doc = ruin_document_from_html(RuinStr::of("<div id='root' lang='en'><q>Outer<q>inner</q></q></div>"));
        assert!(!doc.is_null());
        let root = ruin_document_element(doc, RuinStr::of("root"));
        let mut previous = None;
        for (language, pairs) in [
            ("en", "'“' '”' '‘' '’'"),
            ("de", "'„' '“' '‚' '‘'"),
            ("ja", "'「' '」' '『' '』'"),
        ] {
            assert_ne!(
                ruin_document_set_attr(doc, root, RuinStr::of("lang"), RuinStr::of(language)),
                RUIN_CHANGE_FAILED
            );
            let html = format!(r#"<div style="quotes:{pairs}"><q>Outer<q>inner</q></q></div>"#);
            let reference = ruin_document_from_html(RuinStr::of(&html));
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
