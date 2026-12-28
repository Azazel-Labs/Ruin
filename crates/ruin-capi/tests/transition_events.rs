#![allow(unsafe_code)]
use ruin_capi::{document::*, events::*, ffi::*, tree::*};

#[test]
fn border_longhands_report_separate_names_and_completion_times() {
    // SAFETY: handles are exclusively owned; borrowed property names are copied before updates.
    unsafe {
        let doc = ruin_document_from_html(c"<style>#a{width:30px;height:20px;border:4px solid black;transition:border-top-color 1s linear,border-left-color 2s linear}#a.on{border-color:white}</style><div id='a'></div>".as_ptr(), RUIN_NUL);
        assert_ne!(ruin_document_update(doc, 100, 100, 1.0), RUIN_DAMAGE_ERROR);
        let node = ruin_document_element(doc, c"a".as_ptr(), RUIN_NUL);
        ruin_document_set_event_log(doc, true);
        ruin_document_set_attr(doc, node, c"class".as_ptr(), RUIN_NUL, c"on".as_ptr(), RUIN_NUL);
        ruin_document_update(doc, 100, 100, 1.0);
        assert_eq!(ruin_document_transition_event_count(doc), 4);
        for (time, name) in [(1.0, "border-top-color"), (2.0, "border-left-color")] {
            ruin_document_set_time(doc, time);
            ruin_document_update(doc, 100, 100, 1.0);
            assert_eq!(ruin_document_transition_event_count(doc), 1);
            let mut event = RuinTransitionEvent::default();
            assert!(ruin_document_transition_event(doc, 0, &mut event));
            assert_eq!(
                (event.node, event.kind, event.elapsed),
                (node, RUIN_TRANSITION_END, time as f32)
            );
            assert_eq!(
                std::slice::from_raw_parts(event.property.cast::<u8>(), event.property_len),
                name.as_bytes()
            );
        }
        ruin_document_free(doc);
    }
}

#[test]
fn radius_longhands_report_separate_names_and_completion_times() {
    // SAFETY: handles are exclusively owned; borrowed property names are copied before updates.
    unsafe {
        let doc = ruin_document_from_html(c"<style>#a{width:30px;height:20px;border:4px solid black;transition:border-top-left-radius 1s linear,border-bottom-left-radius 2s linear}#a.on{border-radius:60px}</style><div id='a'></div>".as_ptr(), RUIN_NUL);
        assert_ne!(ruin_document_update(doc, 100, 100, 1.0), RUIN_DAMAGE_ERROR);
        let node = ruin_document_element(doc, c"a".as_ptr(), RUIN_NUL);
        ruin_document_set_event_log(doc, true);
        ruin_document_set_attr(doc, node, c"class".as_ptr(), RUIN_NUL, c"on".as_ptr(), RUIN_NUL);
        ruin_document_update(doc, 100, 100, 1.0);
        assert_eq!(ruin_document_transition_event_count(doc), 4);
        for (time, name) in [(1.0, "border-top-left-radius"), (2.0, "border-bottom-left-radius")] {
            ruin_document_set_time(doc, time);
            ruin_document_update(doc, 100, 100, 1.0);
            assert_eq!(ruin_document_transition_event_count(doc), 1);
            let mut event = RuinTransitionEvent::default();
            assert!(ruin_document_transition_event(doc, 0, &mut event));
            assert_eq!(
                (event.node, event.kind, event.elapsed),
                (node, RUIN_TRANSITION_END, time as f32)
            );
            assert_eq!(
                std::slice::from_raw_parts(event.property.cast::<u8>(), event.property_len),
                name.as_bytes()
            );
        }
        ruin_document_free(doc);
    }
}

#[test]
fn transition_reader_reports_pseudo_targets_and_borrowed_property_names() {
    // SAFETY: the test exclusively owns the document and reads borrowed names before further calls.
    unsafe {
        let doc = ruin_document_from_html(c"<style>#a::before{content:'x';opacity:0;transition:opacity 2s linear 1s}#a.on::before{opacity:1}</style><div id=a></div>".as_ptr(), RUIN_NUL);
        ruin_document_update(doc, 500, 300, 2.0);
        let node = ruin_document_element(doc, c"a".as_ptr(), RUIN_NUL);
        ruin_document_set_event_log(doc, true);
        ruin_document_set_attr(doc, node, c"class".as_ptr(), RUIN_NUL, c"on".as_ptr(), RUIN_NUL);
        ruin_document_update(doc, 500, 300, 2.0);
        assert_eq!(ruin_document_transition_event_count(doc), 1);
        let mut event = RuinTransitionEvent::default();
        assert!(ruin_document_transition_event(doc, 0, &mut event));
        assert_eq!(
            (event.node, event.kind, event.pseudo, event.elapsed),
            (node, RUIN_TRANSITION_RUN, RUIN_PSEUDO_BEFORE, 0.0)
        );
        assert_eq!(
            std::slice::from_raw_parts(event.property.cast::<u8>(), event.property_len),
            b"opacity"
        );
        assert!(!ruin_document_transition_event(doc, 1, &mut event));
        assert!(!ruin_document_transition_event(doc, 0, std::ptr::null_mut()));
        ruin_document_set_time(doc, 1.0);
        ruin_document_update(doc, 500, 300, 2.0);
        assert!(ruin_document_transition_event(doc, 0, &mut event));
        assert_eq!((event.kind, event.elapsed), (RUIN_TRANSITION_START, 0.0));
        ruin_document_set_time(doc, 1.5);
        ruin_document_remove(doc, node);
        ruin_document_update(doc, 500, 300, 2.0);
        assert!(ruin_document_transition_event(doc, 0, &mut event));
        assert_eq!(
            (event.node, event.kind, event.elapsed),
            (node, RUIN_TRANSITION_CANCEL, 0.5)
        );
        ruin_document_set_event_log(doc, false);
        assert_eq!(ruin_document_transition_event_count(doc), 0);
        ruin_document_free(doc);
        assert_eq!(ruin_document_transition_event_count(std::ptr::null_mut()), 0);
    }
}
