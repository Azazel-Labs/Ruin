#![allow(unsafe_code)]
//! A host's own events, custom states and custom properties, from C.
use ruin_capi::ffi::RUIN_CHANGED;
use ruin_capi::{custom::*, document::*, events::*, ffi::*, input::*, markup::*};

fn bytes<'a>(ptr: *const std::ffi::c_char, len: usize) -> &'a [u8] {
    // SAFETY: the tests read strings the document holds until its next call.
    unsafe { std::slice::from_raw_parts(ptr.cast::<u8>(), len) }
}

#[test]
fn a_host_raises_events_of_its_own_and_reads_them_back() {
    // SAFETY: handles are exclusively owned; borrowed strings are read before the next call.
    unsafe {
        let doc = ruin_document_from_html(c"<my-knob id='k' steps='5'><span>x</span></my-knob>".as_ptr(), RUIN_NUL);
        let knob = ruin_document_element(doc, c"k".as_ptr(), RUIN_NUL);
        assert!(!ruin_document_emit(
            doc,
            knob,
            c"knob-change".as_ptr(),
            RUIN_NUL,
            c"0.75".as_ptr(),
            RUIN_NUL
        ));
        ruin_document_set_event_log(doc, true);
        assert!(ruin_document_emit(
            doc,
            knob,
            c"knob-change".as_ptr(),
            RUIN_NUL,
            c"0.75".as_ptr(),
            RUIN_NUL
        ));
        // A name with no hyphen is one of Ruin's own.
        assert!(!ruin_document_emit(
            doc,
            knob,
            c"change".as_ptr(),
            RUIN_NUL,
            std::ptr::null(),
            0
        ));
        assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
        assert_eq!(ruin_document_event_count(doc), 1);
        let mut e = RuinEvent::default();
        assert!(ruin_document_event(doc, 0, &mut e));
        assert_eq!((e.node, e.kind, e.user), (knob, RUIN_EVENT_CUSTOM, 1));
        assert_eq!(bytes(e.name, e.name_len), b"knob-change");
        assert_eq!(bytes(e.text, e.text_len), b"0.75");
        ruin_document_free(doc);
    }
}

#[test]
fn custom_states_and_properties_read_back_after_an_update() {
    // SAFETY: handles are exclusively owned; borrowed strings are read before the next call.
    unsafe {
        let doc = ruin_document_from_html(
            c"<style>my-dial { --look: plain } my-dial:state(open) { --look: open; --size: 3em }</style><my-dial id='d'></my-dial>"
                .as_ptr(),
            RUIN_NUL,
        );
        assert_eq!(
            ruin_document_register_property(
                doc,
                c"--size".as_ptr(),
                c"<length>".as_ptr(),
                RUIN_INHERITS_NO,
                c"2px".as_ptr()
            ),
            RUIN_OK
        );
        assert_eq!(
            ruin_document_register_property(
                doc,
                c"--bad".as_ptr(),
                c"<length>".as_ptr(),
                RUIN_INHERITS_NO,
                std::ptr::null()
            ),
            RUIN_ERROR_RANGE
        );
        let dial = ruin_document_element(doc, c"d".as_ptr(), RUIN_NUL);
        let look = |doc| {
            let s = ruin_document_custom_property(doc, dial, c"--look".as_ptr(), RUIN_NUL);
            bytes(s.ptr, s.len).to_vec()
        };
        // Before the first update there's nothing computed to read.
        assert!(
            ruin_document_custom_property(doc, dial, c"--look".as_ptr(), RUIN_NUL)
                .ptr
                .is_null()
        );
        assert_eq!(ruin_last_status(), RUIN_ERROR_STATE);
        assert_ne!(ruin_document_update(doc, 100, 100, 1.0), RUIN_DAMAGE_ERROR);
        assert_eq!(look(doc), b"plain");
        let size = ruin_document_custom_property(doc, dial, c"--size".as_ptr(), RUIN_NUL);
        assert_eq!(bytes(size.ptr, size.len), b"2px");
        assert!(
            ruin_document_custom_property(doc, dial, c"--none".as_ptr(), RUIN_NUL)
                .ptr
                .is_null()
        );

        assert_eq!(
            ruin_document_set_custom_state(doc, dial, c"open".as_ptr(), RUIN_NUL, true),
            RUIN_CHANGED
        );
        assert!(ruin_document_has_custom_state(doc, dial, c"open".as_ptr(), RUIN_NUL));
        assert_ne!(
            ruin_document_set_custom_state(doc, dial, c"a b".as_ptr(), RUIN_NUL, true),
            RUIN_CHANGED
        );
        assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
        ruin_document_update(doc, 100, 100, 1.0);
        assert_eq!(look(doc), b"open");
        // A registered length computes to pixels.
        let size = ruin_document_custom_property(doc, dial, c"--size".as_ptr(), RUIN_NUL);
        assert_eq!(bytes(size.ptr, size.len), b"48px");
        assert_eq!(
            ruin_document_set_custom_state(doc, dial, c"open".as_ptr(), RUIN_NUL, false),
            RUIN_CHANGED
        );
        ruin_document_update(doc, 100, 100, 1.0);
        assert_eq!(look(doc), b"plain");
        ruin_document_free(doc);
    }
}

#[test]
fn a_host_defines_elements_whose_presses_are_its_own() {
    // SAFETY: handles are exclusively owned; borrowed strings are read before the next call.
    unsafe {
        let doc = ruin_document_from_html(
            c"<style>body { margin: 0 }</style><my-knob id='k'><b>knob</b></my-knob>".as_ptr(),
            RUIN_NUL,
        );
        assert_eq!(
            ruin_document_define_element(
                doc,
                c"my-knob".as_ptr(),
                c"<i class='face'></i><slot></slot>".as_ptr(),
                c"my-knob { display: block; width: 50px; height: 20px }".as_ptr(),
                RUIN_DEFINE_FOCUSABLE | RUIN_DEFINE_CAPTURE,
            ),
            RUIN_OK
        );
        assert!(ruin_document_is_defined(doc, c"my-knob".as_ptr(), RUIN_NUL));
        assert_eq!(
            ruin_document_define_element(doc, c"knob".as_ptr(), std::ptr::null(), std::ptr::null(), 0),
            RUIN_ERROR_RANGE
        );
        assert_eq!(
            ruin_document_define_element(doc, c"my-other".as_ptr(), std::ptr::null(), std::ptr::null(), 4),
            RUIN_ERROR_RANGE
        );
        let knob = ruin_document_element(doc, c"k".as_ptr(), RUIN_NUL);
        let tab = ruin_document_attr(doc, knob, c"tabindex".as_ptr(), RUIN_NUL);
        assert_eq!(bytes(tab.ptr, tab.len), b"0");
        assert_ne!(ruin_document_update(doc, 100, 100, 1.0), RUIN_DAMAGE_ERROR);
        ruin_document_set_event_log(doc, true);
        ruin_document_pointer_move(doc, 10.0, 10.0);
        ruin_document_pointer_down(doc, 10.0, 10.0, RUIN_BUTTON_PRIMARY);
        ruin_document_pointer_move(doc, 40.0, 10.0);
        let kinds: Vec<u32> = (0..ruin_document_event_count(doc))
            .map(|i| {
                let mut e = RuinEvent::default();
                assert!(ruin_document_event(doc, i, &mut e));
                e.kind
            })
            .collect();
        assert!(kinds.contains(&RUIN_EVENT_PRESS), "{kinds:?}");
        assert!(kinds.contains(&RUIN_EVENT_DRAG), "{kinds:?}");
        ruin_document_free(doc);
    }
}
