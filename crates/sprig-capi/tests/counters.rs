//! Counter mutations use the ordinary C markup and frame update path.
#![allow(unsafe_code)]
use sprig_capi::{document::*, ffi::*};
use std::ffi::CString;
unsafe fn pixels(doc: *mut SprigDocument) -> Vec<u8> {
    // SAFETY: live document, writable output, copy pixels before freeing their one allocation.
    unsafe {
        sprig_document_update(doc, 320, 100, 1.0);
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
fn page(style: &str) -> CString {
    CString::new(format!(r#"<style>.row{{counter-increment:n -1}}.row::before{{content:counter(n) '. '}}</style><main id="root" style="{style}"><div class="row">First</div><div class="row">Second</div><div class="row">Third</div></main>"#)).unwrap()
}
#[test]
fn counters_update_through_c_and_match_fresh_reference_frames() {
    // SAFETY: strings and handles stay live for all calls and each allocation is freed once.
    unsafe {
        let initial = page("counter-reset:n 4");
        let doc = sprig_document_from_html(initial.as_ptr(), SPRIG_NUL);
        assert!(!doc.is_null());
        let root = sprig_document_element(doc, c"root".as_ptr(), SPRIG_NUL);
        let mut previous = None;
        for style in [
            "counter-reset:n 4",
            "counter-reset:n 101",
            "counter-reset:reversed(n)",
            "counter-reset:n -8",
        ] {
            let value = CString::new(style).unwrap();
            assert_eq!(
                sprig_document_set_attr(doc, root, c"style".as_ptr(), SPRIG_NUL, value.as_ptr(), SPRIG_NUL),
                SPRIG_OK
            );
            let html = page(style);
            let fresh = sprig_document_from_html(html.as_ptr(), SPRIG_NUL);
            assert!(!fresh.is_null());
            let actual = pixels(doc);
            assert_eq!(actual, pixels(fresh));
            if let Some(last) = previous {
                assert_ne!(actual, last);
            }
            previous = Some(actual);
            sprig_document_free(fresh);
        }
        sprig_document_free(doc);
    }
}
