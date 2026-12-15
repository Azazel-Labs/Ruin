//! Application-owned input survives the C event reader without lossy OTHER events.
#![allow(unsafe_code)]
use sprig_capi::{density::*, document::*, domain::*, events::*, ffi::*, input::*};
#[test]
fn custom_input_exports_keys_context_and_borrowed_utf8() {
    // SAFETY: the test owns the document; all input strings and output pointers are live,
    // and borrowed event text is read only before the update that releases it.
    unsafe {
        let doc = sprig_document_from_html(
            c"<body style='margin:0'><button id=b navkeys=app style='width:100px;height:80px'>B</button></body>"
                .as_ptr(),
            SPRIG_NUL,
        );
        assert!(!doc.is_null());
        sprig_document_update(doc, 400, 300, 2.0);
        let b = sprig_document_element(doc, c"b".as_ptr(), SPRIG_NUL);
        assert!(sprig_document_focus(doc, 2, b));
        sprig_document_set_input_user(doc, 2);
        sprig_document_set_event_log(doc, true);
        sprig_document_set_time(doc, 0.25);
        let utf8 = "Éclair";
        sprig_document_text(doc, utf8.as_ptr().cast(), utf8.len());
        let mut text = SprigEvent::default();
        assert!(sprig_document_event(doc, 0, &mut text));
        assert_eq!(
            (text.kind, text.node, text.user, text.time),
            (SPRIG_EVENT_TEXT, b, 2, 0.25)
        );
        sprig_document_key(
            doc,
            c"ArrowDown".as_ptr(),
            SPRIG_NUL,
            c"ArrowDown".as_ptr(),
            SPRIG_NUL,
            true,
            false,
            SPRIG_MOD_SHIFT,
        );
        let mut key = SprigEvent::default();
        assert!(sprig_document_event(doc, 1, &mut key));
        assert_eq!((key.kind, key.key, key.shift), (SPRIG_EVENT_KEY, SPRIG_NAV_DOWN, 1));
        sprig_document_pointer_down(doc, 10.0, 12.0, SPRIG_BUTTON_SECONDARY);
        let mut context = SprigEvent::default();
        assert!(sprig_document_event(
            doc,
            sprig_document_event_count(doc) - 1,
            &mut context
        ));
        assert_eq!(
            (context.kind, context.x, context.y),
            (SPRIG_EVENT_CONTEXT_MENU, 10.0, 12.0)
        );
        assert_eq!(context.keyboard, 0);
        // Appending more events does not invalidate the borrowed Arc payload.
        assert_eq!(
            std::slice::from_raw_parts(text.text.cast::<u8>(), text.text_len),
            utf8.as_bytes()
        );
        sprig_document_update(doc, 400, 300, 2.0);
        assert_eq!(sprig_document_event_count(doc), 0);
        sprig_document_key(
            doc,
            c"F10".as_ptr(),
            SPRIG_NUL,
            c"F10".as_ptr(),
            SPRIG_NUL,
            true,
            false,
            SPRIG_MOD_SHIFT,
        );
        assert_eq!(sprig_document_event_count(doc), 2);
        assert!(sprig_document_event(doc, 0, &mut key));
        assert_eq!(key.key, SPRIG_NAV_CONTEXT_MENU);
        assert!(sprig_document_event(doc, 1, &mut context));
        assert_eq!(
            (context.kind, context.node, context.user, context.keyboard),
            (SPRIG_EVENT_CONTEXT_MENU, b, 2, 1)
        );
        let mut rect = SprigRect {
            x: 0.0,
            y: 0.0,
            width: 0.0,
            height: 0.0,
        };
        assert_eq!(sprig_document_element_rect(doc, b, &mut rect), SPRIG_OK);
        assert_eq!((context.x, context.y), (rect.x, rect.y + rect.height));
        sprig_document_free(doc);
    }
}

#[test]
fn a_touch_beside_a_small_button_is_adjusted_onto_it() {
    // SAFETY: the test owns the document, and every pointer passed is to a live local.
    unsafe {
        let doc = sprig_document_from_html(
            c"<body style='margin:0'><button id=b style='position:absolute;left:100px;top:100px;width:8px;\
              height:8px;padding:0;border:0'></button></body>"
                .as_ptr(),
            SPRIG_NUL,
        );
        assert!(!doc.is_null());
        sprig_document_update(doc, 400, 300, 2.0);
        let b = sprig_document_element(doc, c"b".as_ptr(), SPRIG_NUL);
        sprig_document_set_event_log(doc, true);
        assert!(sprig_document_touch_adjustment(doc));
        // 4 CSS pixels below it: 8 target pixels at a scale of 2.
        let touch = |phase| SprigPointerEvent {
            phase,
            kind: SPRIG_POINTER_TOUCH,
            button: SPRIG_BUTTON_PRIMARY,
            id: 1,
            x: 208.0,
            y: 224.0,
            pressure: 0.5,
            time: -1.0,
        };
        assert!(sprig_document_pointer_event(doc, &touch(SPRIG_PHASE_DOWN)).taken);
        let mut adjusted = SprigEvent::default();
        assert!(sprig_document_event(doc, 0, &mut adjusted));
        assert_eq!(
            (adjusted.kind, adjusted.node, adjusted.x, adjusted.y),
            (SPRIG_EVENT_TOUCH_ADJUSTED, b, 208.0, 224.0)
        );
        let up = sprig_document_pointer_event(doc, &touch(SPRIG_PHASE_UP));
        assert_eq!((up.outcome, up.node), (SPRIG_OUTCOME_ACTIVATED, b));
        sprig_document_update(doc, 400, 300, 2.0);
        // Turned off, the touch hits only where it lands.
        assert_eq!(sprig_document_set_touch_adjustment(doc, false), SPRIG_OK);
        assert!(!sprig_document_touch_adjustment(doc));
        assert!(!sprig_document_pointer_event(doc, &touch(SPRIG_PHASE_DOWN)).taken);
        let up = sprig_document_pointer_event(doc, &touch(SPRIG_PHASE_UP));
        assert_eq!(up.outcome, SPRIG_OUTCOME_IGNORED);
        for i in 0..sprig_document_event_count(doc) {
            let mut e = SprigEvent::default();
            assert!(sprig_document_event(doc, i, &mut e));
            assert_ne!(e.kind, SPRIG_EVENT_TOUCH_ADJUSTED);
        }
        sprig_document_free(doc);
        assert!(!sprig_document_touch_adjustment(std::ptr::null_mut()));
    }
}
