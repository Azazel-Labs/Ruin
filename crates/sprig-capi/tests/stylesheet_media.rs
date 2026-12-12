//! Markup stylesheet media uses the same CSS-pixel viewport and mutation path through C.
#![allow(unsafe_code)]
use sprig_capi::{document::*, ffi::*};

#[test]
fn stylesheet_media_resizes_and_mutates_through_the_c_api() {
    // SAFETY: document remains live until freed; C literals and output rectangle are valid for every call.
    unsafe {
        let doc = sprig_document_from_html(c"<style>#c {width:10px;height:10px}</style><style id='s' media='(width >= 600px)'>#c {width:40px}</style><div id='c'></div>".as_ptr(), SPRIG_NUL);
        assert!(!doc.is_null());
        let c = sprig_document_element(doc, c"c".as_ptr(), SPRIG_NUL);
        let s = sprig_document_element(doc, c"s".as_ptr(), SPRIG_NUL);
        let mut rect = SprigRect::default();
        // Target pixels / scale determine media's CSS-pixel viewport.
        for (pixels, scale, expected) in [(800, 1.0, 40.0), (800, 2.0, 20.0), (1200, 2.0, 80.0)] {
            sprig_document_update(doc, pixels, 600, scale);
            assert_eq!(sprig_document_element_rect(doc, c, &mut rect), SPRIG_OK);
            assert_eq!(rect.width, expected);
        }
        assert_eq!(
            sprig_document_set_attr(doc, s, c"media".as_ptr(), SPRIG_NUL, c"print".as_ptr(), SPRIG_NUL),
            SPRIG_OK
        );
        sprig_document_update(doc, 800, 600, 1.0);
        assert_eq!(sprig_document_element_rect(doc, c, &mut rect), SPRIG_OK);
        assert_eq!(rect.width, 10.0);
        assert_eq!(
            sprig_document_set_attr(doc, s, c"media".as_ptr(), SPRIG_NUL, std::ptr::null(), 0),
            SPRIG_OK
        );
        sprig_document_update(doc, 800, 600, 1.0);
        assert_eq!(sprig_document_element_rect(doc, c, &mut rect), SPRIG_OK);
        assert_eq!(rect.width, 40.0);
        sprig_document_free(doc);
    }
}
