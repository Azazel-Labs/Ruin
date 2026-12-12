#![allow(unsafe_code)]
use sprig_capi::{document::*, events::*, ffi::*, tree::*};

#[test]
fn transition_reader_reports_pseudo_targets_and_borrowed_property_names() {
    // SAFETY: the test exclusively owns the document and reads borrowed names before further calls.
    unsafe {
        let doc = sprig_document_from_html(c"<style>#a::before{content:'x';opacity:0;transition:opacity 2s linear 1s}#a.on::before{opacity:1}</style><div id=a></div>".as_ptr(), SPRIG_NUL);
        sprig_document_update(doc, 500, 300, 2.0);
        let node = sprig_document_element(doc, c"a".as_ptr(), SPRIG_NUL);
        sprig_document_set_event_log(doc, true);
        sprig_document_set_attr(doc, node, c"class".as_ptr(), SPRIG_NUL, c"on".as_ptr(), SPRIG_NUL);
        sprig_document_update(doc, 500, 300, 2.0);
        assert_eq!(sprig_document_transition_event_count(doc), 1);
        let mut event = SprigTransitionEvent::default();
        assert!(sprig_document_transition_event(doc, 0, &mut event));
        assert_eq!(
            (event.node, event.kind, event.pseudo, event.elapsed),
            (node, SPRIG_TRANSITION_RUN, SPRIG_PSEUDO_BEFORE, 0.0)
        );
        assert_eq!(
            std::slice::from_raw_parts(event.property.cast::<u8>(), event.property_len),
            b"opacity"
        );
        assert!(!sprig_document_transition_event(doc, 1, &mut event));
        assert!(!sprig_document_transition_event(doc, 0, std::ptr::null_mut()));
        sprig_document_set_time(doc, 1.0);
        sprig_document_update(doc, 500, 300, 2.0);
        assert!(sprig_document_transition_event(doc, 0, &mut event));
        assert_eq!((event.kind, event.elapsed), (SPRIG_TRANSITION_START, 0.0));
        sprig_document_set_time(doc, 1.5);
        sprig_document_remove(doc, node);
        sprig_document_update(doc, 500, 300, 2.0);
        assert!(sprig_document_transition_event(doc, 0, &mut event));
        assert_eq!(
            (event.node, event.kind, event.elapsed),
            (node, SPRIG_TRANSITION_CANCEL, 0.5)
        );
        sprig_document_set_event_log(doc, false);
        assert_eq!(sprig_document_transition_event_count(doc), 0);
        sprig_document_free(doc);
        assert_eq!(sprig_document_transition_event_count(std::ptr::null_mut()), 0);
    }
}
