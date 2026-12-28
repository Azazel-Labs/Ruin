//! View transitions through the C boundary.
#![allow(unsafe_code)]
use ruin_capi::ffi::RUIN_CHANGED;
use ruin_capi::{document::*, ffi::*, view_transition::*};

#[test]
fn a_page_changes_with_a_transition_and_without() {
    // SAFETY: the document is live until freed, and every string is NUL-terminated or empty.
    unsafe {
        let html = "<html><head><style>html:active-view-transition-type(back) #a { width: 30px }</style></head>\
            <body><div id='a'>text</div></body></html>";
        let doc = ruin_document_from_html(RuinStr::of(html));
        assert!(!ruin_document_start_view_transition(doc, RuinStr::EMPTY), "no frame");
        ruin_document_update(doc, 200, 100, 1.0);
        let node = ruin_document_element(doc, RuinStr::of("a"));
        assert!(!ruin_document_in_view_transition(doc));
        assert!(ruin_document_start_view_transition(doc, RuinStr::of("far back")));
        assert_eq!(ruin_document_set_class(doc, node, RuinStr::of("b"), true), RUIN_CHANGED);
        ruin_document_update(doc, 200, 100, 1.0);
        assert!(ruin_document_in_view_transition(doc));
        assert!(ruin_document_is_animating(doc));
        let mut rect = RuinRect::default();
        assert_eq!(ruin_document_element_rect(doc, node, &mut rect), RUIN_OK);
        assert_eq!(rect.width, 30.0, "its types are the page's to match");
        assert!(ruin_document_skip_view_transition(doc));
        assert!(!ruin_document_skip_view_transition(doc));
        ruin_document_update(doc, 200, 100, 1.0);
        assert!(!ruin_document_in_view_transition(doc) && !ruin_document_is_animating(doc));
        assert!(!ruin_document_start_view_transition(
            std::ptr::null_mut(),
            RuinStr::EMPTY
        ));
        ruin_document_free(doc);
    }
}
