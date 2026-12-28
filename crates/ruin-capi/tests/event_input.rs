//! Application-owned input survives the C event reader without lossy OTHER events.
#![allow(unsafe_code)]
use ruin_capi::ffi::{RUIN_CHANGE_FAILED, RUIN_CHANGED, ruin_last_status};
use ruin_capi::{density::*, document::*, domain::*, events::*, ffi::*, input::*};
#[test]
fn custom_input_exports_keys_context_and_borrowed_utf8() {
    // SAFETY: the test owns the document; all input strings and output pointers are live,
    // and borrowed event text is read only before the update that releases it.
    unsafe {
        let doc = ruin_document_from_html(
            c"<body style='margin:0'><button id=b navkeys=app style='width:100px;height:80px'>B</button></body>"
                .as_ptr(),
            RUIN_NUL,
        );
        assert!(!doc.is_null());
        ruin_document_update(doc, 400, 300, 2.0);
        let b = ruin_document_element(doc, c"b".as_ptr(), RUIN_NUL);
        assert_eq!(ruin_document_focus(doc, 2, b), RUIN_CHANGED);
        ruin_document_set_input_user(doc, 2);
        ruin_document_set_event_log(doc, true);
        ruin_document_set_time(doc, 0.25);
        let utf8 = "Éclair";
        ruin_document_text(doc, utf8.as_ptr().cast(), utf8.len());
        let mut text = RuinEvent::default();
        assert!(ruin_document_event(doc, 0, &mut text));
        assert_eq!(
            (text.kind, text.node, text.user, text.time),
            (RUIN_EVENT_TEXT, b, 2, 0.25)
        );
        ruin_document_key(
            doc,
            c"ArrowDown".as_ptr(),
            RUIN_NUL,
            c"ArrowDown".as_ptr(),
            RUIN_NUL,
            RUIN_PRESS_DOWN,
            RUIN_MOD_SHIFT,
        );
        let mut key = RuinEvent::default();
        assert!(ruin_document_event(doc, 1, &mut key));
        assert_eq!((key.kind, key.key, key.shift), (RUIN_EVENT_KEY, RUIN_NAV_DOWN, 1));
        ruin_document_pointer_down(doc, 10.0, 12.0, RUIN_BUTTON_SECONDARY);
        let mut context = RuinEvent::default();
        assert!(ruin_document_event(
            doc,
            ruin_document_event_count(doc) - 1,
            &mut context
        ));
        assert_eq!(
            (context.kind, context.x, context.y),
            (RUIN_EVENT_CONTEXT_MENU, 10.0, 12.0)
        );
        assert_eq!(context.keyboard, 0);
        // Appending more events does not invalidate the borrowed Arc payload.
        assert_eq!(
            std::slice::from_raw_parts(text.text.cast::<u8>(), text.text_len),
            utf8.as_bytes()
        );
        ruin_document_update(doc, 400, 300, 2.0);
        assert_eq!(ruin_document_event_count(doc), 0);
        ruin_document_key(
            doc,
            c"F10".as_ptr(),
            RUIN_NUL,
            c"F10".as_ptr(),
            RUIN_NUL,
            RUIN_PRESS_DOWN,
            RUIN_MOD_SHIFT,
        );
        assert_eq!(ruin_document_event_count(doc), 2);
        assert!(ruin_document_event(doc, 0, &mut key));
        assert_eq!(key.key, RUIN_NAV_CONTEXT_MENU);
        assert!(ruin_document_event(doc, 1, &mut context));
        assert_eq!(
            (context.kind, context.node, context.user, context.keyboard),
            (RUIN_EVENT_CONTEXT_MENU, b, 2, 1)
        );
        let mut rect = RuinRect {
            x: 0.0,
            y: 0.0,
            width: 0.0,
            height: 0.0,
        };
        assert_eq!(ruin_document_element_rect(doc, b, &mut rect), RUIN_OK);
        assert_eq!((context.x, context.y), (rect.x, rect.y + rect.height));
        ruin_document_free(doc);
    }
}

#[test]
fn a_touch_beside_a_small_button_is_adjusted_onto_it() {
    // SAFETY: the test owns the document, and every pointer passed is to a live local.
    unsafe {
        let doc = ruin_document_from_html(
            c"<body style='margin:0'><button id=b style='position:absolute;left:100px;top:100px;width:8px;\
              height:8px;padding:0;border:0'></button></body>"
                .as_ptr(),
            RUIN_NUL,
        );
        assert!(!doc.is_null());
        ruin_document_update(doc, 400, 300, 2.0);
        let b = ruin_document_element(doc, c"b".as_ptr(), RUIN_NUL);
        ruin_document_set_event_log(doc, true);
        assert!(ruin_document_touch_adjustment(doc));
        // 4 CSS pixels below it: 8 target pixels at a scale of 2.
        let touch = |phase| RuinPointerEvent {
            phase,
            kind: RUIN_POINTER_TOUCH,
            button: RUIN_BUTTON_PRIMARY,
            id: 1,
            x: 208.0,
            y: 224.0,
            pressure: 0.5,
            time: -1.0,
        };
        assert!(ruin_document_pointer_event(doc, &touch(RUIN_PHASE_DOWN)).taken);
        let mut adjusted = RuinEvent::default();
        assert!(ruin_document_event(doc, 0, &mut adjusted));
        assert_eq!(
            (adjusted.kind, adjusted.node, adjusted.x, adjusted.y),
            (RUIN_EVENT_TOUCH_ADJUSTED, b, 208.0, 224.0)
        );
        let up = ruin_document_pointer_event(doc, &touch(RUIN_PHASE_UP));
        assert_eq!((up.outcome, up.node), (RUIN_OUTCOME_ACTIVATED, b));
        ruin_document_update(doc, 400, 300, 2.0);
        // Turned off, the touch hits only where it lands.
        assert_eq!(ruin_document_set_touch_adjustment(doc, false), RUIN_CHANGED);
        assert!(!ruin_document_touch_adjustment(doc));
        assert!(!ruin_document_pointer_event(doc, &touch(RUIN_PHASE_DOWN)).taken);
        let up = ruin_document_pointer_event(doc, &touch(RUIN_PHASE_UP));
        assert_eq!(up.outcome, RUIN_OUTCOME_IGNORED);
        for i in 0..ruin_document_event_count(doc) {
            let mut e = RuinEvent::default();
            assert!(ruin_document_event(doc, i, &mut e));
            assert_ne!(e.kind, RUIN_EVENT_TOUCH_ADJUSTED);
        }
        ruin_document_free(doc);
        assert!(!ruin_document_touch_adjustment(std::ptr::null_mut()));
    }
}

#[test]
fn c_closes_or_turns_off_a_fields_right_click_menu() {
    let page = std::env::temp_dir().join(format!("ruin-edit-menu-{}.html", std::process::id()));
    let html = "<head><link rel=stylesheet href='ruin:native'></head><body><input id=i value=Ada></body>";
    std::fs::write(&page, html).unwrap();
    let page = page.to_str().unwrap().to_owned();
    // SAFETY: the document lives until it's freed; the literals are valid.
    unsafe {
        let doc = ruin_document_open(page.as_ptr().cast(), page.len());
        assert!(!doc.is_null());
        std::fs::remove_file(&page).unwrap();
        ruin_document_update(doc, 400, 300, 1.0);
        let i = ruin_document_element(doc, c"i".as_ptr(), RUIN_NUL);
        let mut r = RuinRect::default();
        assert_eq!(ruin_document_element_rect(doc, i, &mut r), RUIN_OK);
        let press = RuinPointerEvent {
            phase: RUIN_PHASE_DOWN,
            kind: RUIN_POINTER_MOUSE,
            button: RUIN_BUTTON_SECONDARY,
            id: 0,
            x: r.x + r.width / 2.0,
            y: r.y + r.height / 2.0,
            pressure: 0.5,
            time: -1.0,
        };
        assert!(ruin_document_edit_menu(doc));
        assert!(ruin_document_pointer_event(doc, &press).taken);
        assert!(ruin_document_close_edit_menu(doc));
        assert!(!ruin_document_close_edit_menu(doc));
        assert_eq!(ruin_document_set_edit_menu(doc, false), RUIN_CHANGED);
        assert!(!ruin_document_edit_menu(doc));
        ruin_document_pointer_event(doc, &press);
        assert!(!ruin_document_close_edit_menu(doc));
        ruin_document_free(doc);
        assert!(!ruin_document_edit_menu(std::ptr::null_mut()));
        assert_eq!(
            ruin_document_set_edit_menu(std::ptr::null_mut(), true),
            RUIN_CHANGE_FAILED
        );
        assert_eq!(ruin_last_status(), RUIN_ERROR_NULL);
    }
}
