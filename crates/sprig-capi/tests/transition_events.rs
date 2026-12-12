#![allow(unsafe_code)]
use sprig_capi::{document::*, events::*, ffi::*, tree::*};

#[test]
fn border_longhands_report_separate_names_and_completion_times() {
    // SAFETY: handles are exclusively owned; borrowed property names are copied before updates.
    unsafe {
        let doc = sprig_document_from_html(c"<style>#a{width:30px;height:20px;border:4px solid black;transition:border-top-color 1s linear,border-left-color 2s linear}#a.on{border-color:white}</style><div id='a'></div>".as_ptr(), SPRIG_NUL);
        assert_ne!(sprig_document_update(doc, 100, 100, 1.0), SPRIG_DAMAGE_ERROR);
        let node = sprig_document_element(doc, c"a".as_ptr(), SPRIG_NUL);
        sprig_document_set_event_log(doc, true);
        sprig_document_set_attr(doc, node, c"class".as_ptr(), SPRIG_NUL, c"on".as_ptr(), SPRIG_NUL);
        sprig_document_update(doc, 100, 100, 1.0);
        assert_eq!(sprig_document_transition_event_count(doc), 4);
        for (time, name) in [(1.0, "border-top-color"), (2.0, "border-left-color")] {
            sprig_document_set_time(doc, time);
            sprig_document_update(doc, 100, 100, 1.0);
            assert_eq!(sprig_document_transition_event_count(doc), 1);
            let mut event = SprigTransitionEvent::default();
            assert!(sprig_document_transition_event(doc, 0, &mut event));
            assert_eq!(
                (event.node, event.kind, event.elapsed),
                (node, SPRIG_TRANSITION_END, time as f32)
            );
            assert_eq!(
                std::slice::from_raw_parts(event.property.cast::<u8>(), event.property_len),
                name.as_bytes()
            );
        }
        sprig_document_free(doc);
    }
}

#[test]
fn radius_longhands_report_separate_names_and_completion_times() {
    // SAFETY: handles are exclusively owned; borrowed property names are copied before updates.
    unsafe {
        let doc = sprig_document_from_html(c"<style>#a{width:30px;height:20px;border:4px solid black;transition:border-top-left-radius 1s linear,border-bottom-left-radius 2s linear}#a.on{border-radius:60px}</style><div id='a'></div>".as_ptr(), SPRIG_NUL);
        assert_ne!(sprig_document_update(doc, 100, 100, 1.0), SPRIG_DAMAGE_ERROR);
        let node = sprig_document_element(doc, c"a".as_ptr(), SPRIG_NUL);
        sprig_document_set_event_log(doc, true);
        sprig_document_set_attr(doc, node, c"class".as_ptr(), SPRIG_NUL, c"on".as_ptr(), SPRIG_NUL);
        sprig_document_update(doc, 100, 100, 1.0);
        assert_eq!(sprig_document_transition_event_count(doc), 4);
        for (time, name) in [(1.0, "border-top-left-radius"), (2.0, "border-bottom-left-radius")] {
            sprig_document_set_time(doc, time);
            sprig_document_update(doc, 100, 100, 1.0);
            assert_eq!(sprig_document_transition_event_count(doc), 1);
            let mut event = SprigTransitionEvent::default();
            assert!(sprig_document_transition_event(doc, 0, &mut event));
            assert_eq!(
                (event.node, event.kind, event.elapsed),
                (node, SPRIG_TRANSITION_END, time as f32)
            );
            assert_eq!(
                std::slice::from_raw_parts(event.property.cast::<u8>(), event.property_len),
                name.as_bytes()
            );
        }
        sprig_document_free(doc);
    }
}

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
