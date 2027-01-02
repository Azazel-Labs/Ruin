//! Markup stylesheet media uses the same CSS-pixel viewport and mutation path through C.
#![allow(unsafe_code)]
use ruin_capi::ffi::RUIN_CHANGED;
use ruin_capi::{document::*, ffi::*};

#[test]
fn stylesheet_media_resizes_and_mutates_through_the_c_api() {
    // SAFETY: document remains live until freed; C literals and output rectangle are valid for every call.
    unsafe {
        let doc = ruin_document_from_html(RuinStr::of(
            "<style>#c {width:10px;height:10px}</style><style id='s' media='(width >= 600px)'>#c {width:40px}</style><div id='c'></div>",
        ));
        assert!(!doc.is_null());
        let c = ruin_document_element(doc, RuinStr::of("c"));
        let s = ruin_document_element(doc, RuinStr::of("s"));
        let mut rect = RuinRect::default();
        // Target pixels / scale determine media's CSS-pixel viewport.
        for (pixels, scale, expected) in [(800, 1.0, 40.0), (800, 2.0, 20.0), (1200, 2.0, 80.0)] {
            ruin_document_update(doc, pixels, 600, scale);
            assert_eq!(ruin_document_element_rect(doc, c, &mut rect), RUIN_OK);
            assert_eq!(rect.width, expected);
        }
        assert_eq!(
            ruin_document_set_attr(doc, s, RuinStr::of("media"), RuinStr::of("print")),
            RUIN_CHANGED
        );
        ruin_document_update(doc, 800, 600, 1.0);
        assert_eq!(ruin_document_element_rect(doc, c, &mut rect), RUIN_OK);
        assert_eq!(rect.width, 10.0);
        assert_eq!(
            ruin_document_set_attr(doc, s, RuinStr::of("media"), RuinStr::EMPTY),
            RUIN_CHANGED
        );
        ruin_document_update(doc, 800, 600, 1.0);
        assert_eq!(ruin_document_element_rect(doc, c, &mut rect), RUIN_OK);
        assert_eq!(rect.width, 40.0);
        ruin_document_free(doc);
    }
}
