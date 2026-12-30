#![allow(unsafe_code)]
//! A host's own events, custom states and custom properties, from C.
use ruin_capi::ffi::RUIN_CHANGED;
use ruin_capi::{custom::*, document::*, events::*, ffi::*, input::*, markup::*};

fn bytes<'a>(RuinStr { ptr, len }: RuinStr) -> &'a [u8] {
    // SAFETY: the tests read strings the document holds until its next call.
    unsafe { std::slice::from_raw_parts(ptr.cast::<u8>(), len) }
}

#[test]
fn a_host_raises_events_of_its_own_and_reads_them_back() {
    // SAFETY: handles are exclusively owned; borrowed strings are read before the next call.
    unsafe {
        let doc = ruin_document_from_html(RuinStr::of("<my-knob id='k' steps='5'><span>x</span></my-knob>"));
        let knob = ruin_document_element(doc, RuinStr::of("k"));
        // With the log off nothing is kept.
        ruin_document_set_event_log(doc, false);
        assert!(!ruin_document_emit(
            doc,
            knob,
            RuinStr::of("knob-change"),
            RuinStr::of("0.75")
        ));
        ruin_document_set_event_log(doc, true);
        assert!(ruin_document_emit(
            doc,
            knob,
            RuinStr::of("knob-change"),
            RuinStr::of("0.75")
        ));
        // A name with no hyphen is one of Ruin's own.
        assert!(!ruin_document_emit(doc, knob, RuinStr::of("change"), RuinStr::EMPTY));
        assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
        assert_eq!(ruin_document_event_count(doc), 1);
        let mut e = RuinEvent::default();
        assert!(ruin_document_event(doc, 0, &mut e, size_of::<RuinEvent>()));
        assert_eq!((e.node, e.kind, e.user), (knob, RUIN_EVENT_CUSTOM, 1));
        assert_eq!(bytes(e.name), b"knob-change");
        assert_eq!(bytes(e.text), b"0.75");
        ruin_document_free(doc);
    }
}

#[test]
fn custom_states_and_properties_read_back_after_an_update() {
    // SAFETY: handles are exclusively owned; borrowed strings are read before the next call.
    unsafe {
        let doc = ruin_document_from_html(RuinStr::of(
            "<style>my-dial { --look: plain } my-dial:state(open) { --look: open; --size: 3em }</style><my-dial id='d'></my-dial>",
        ));
        assert_eq!(
            ruin_document_register_property(
                doc,
                RuinStr::of("--size"),
                RuinStr::of("<length>"),
                RUIN_INHERITS_NO,
                RuinStr::of("2px")
            ),
            RUIN_OK
        );
        assert_eq!(
            ruin_document_register_property(
                doc,
                RuinStr::of("--bad"),
                RuinStr::of("<length>"),
                RUIN_INHERITS_NO,
                RuinStr::EMPTY
            ),
            RUIN_ERROR_RANGE
        );
        let dial = ruin_document_element(doc, RuinStr::of("d"));
        let look = |doc| {
            let s = ruin_document_custom_property(doc, dial, RuinStr::of("--look"));
            bytes(s).to_vec()
        };
        // Before the first update there's nothing computed to read.
        assert!(
            ruin_document_custom_property(doc, dial, RuinStr::of("--look"))
                .ptr
                .is_null()
        );
        assert_eq!(ruin_last_status(), RUIN_ERROR_STATE);
        assert_ne!(ruin_document_update(doc, 100, 100, 1.0), RUIN_DAMAGE_ERROR);
        assert_eq!(look(doc), b"plain");
        let size = ruin_document_custom_property(doc, dial, RuinStr::of("--size"));
        assert_eq!(bytes(size), b"2px");
        assert!(
            ruin_document_custom_property(doc, dial, RuinStr::of("--none"))
                .ptr
                .is_null()
        );

        assert_eq!(
            ruin_document_set_custom_state(doc, dial, RuinStr::of("open"), true),
            RUIN_CHANGED
        );
        assert!(ruin_document_has_custom_state(doc, dial, RuinStr::of("open")));
        assert_ne!(
            ruin_document_set_custom_state(doc, dial, RuinStr::of("a b"), true),
            RUIN_CHANGED
        );
        assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
        ruin_document_update(doc, 100, 100, 1.0);
        assert_eq!(look(doc), b"open");
        // A registered length computes to pixels.
        let size = ruin_document_custom_property(doc, dial, RuinStr::of("--size"));
        assert_eq!(bytes(size), b"48px");
        assert_eq!(
            ruin_document_set_custom_state(doc, dial, RuinStr::of("open"), false),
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
        let doc = ruin_document_from_html(RuinStr::of(
            "<style>body { margin: 0 }</style><my-knob id='k'><b>knob</b></my-knob>",
        ));
        assert_eq!(
            ruin_document_define_element(
                doc,
                RuinStr::of("my-knob"),
                RuinStr::of("<i class='face'></i><slot></slot>"),
                RuinStr::of("my-knob { display: block; width: 50px; height: 20px }"),
                RUIN_DEFINE_FOCUSABLE | RUIN_DEFINE_CAPTURE,
            ),
            RUIN_OK
        );
        assert!(ruin_document_is_defined(doc, RuinStr::of("my-knob")));
        assert_eq!(
            ruin_document_define_element(doc, RuinStr::of("knob"), RuinStr::EMPTY, RuinStr::EMPTY, 0),
            RUIN_ERROR_RANGE
        );
        assert_eq!(
            ruin_document_define_element(doc, RuinStr::of("my-other"), RuinStr::EMPTY, RuinStr::EMPTY, 4),
            RUIN_ERROR_RANGE
        );
        let knob = ruin_document_element(doc, RuinStr::of("k"));
        let tab = ruin_document_attr(doc, knob, RuinStr::of("tabindex"));
        assert_eq!(bytes(tab), b"0");
        assert_ne!(ruin_document_update(doc, 100, 100, 1.0), RUIN_DAMAGE_ERROR);
        ruin_document_set_event_log(doc, true);
        ruin_document_pointer_move(doc, 10.0, 10.0);
        ruin_document_pointer_down(doc, 10.0, 10.0, RUIN_BUTTON_PRIMARY);
        ruin_document_pointer_move(doc, 40.0, 10.0);
        let kinds: Vec<u32> = (0..ruin_document_event_count(doc))
            .map(|i| {
                let mut e = RuinEvent::default();
                assert!(ruin_document_event(doc, i, &mut e, size_of::<RuinEvent>()));
                e.kind
            })
            .collect();
        assert!(kinds.contains(&RUIN_EVENT_PRESS), "{kinds:?}");
        assert!(kinds.contains(&RUIN_EVENT_DRAG), "{kinds:?}");
        ruin_document_free(doc);
    }
}
