//! Application-owned input survives the C event reader without lossy OTHER events.
#![allow(unsafe_code)]
use ruin_capi::ffi::{RUIN_CHANGE_FAILED, RUIN_CHANGED, ruin_last_status};
use ruin_capi::{controls::*, density::*, document::*, domain::*, events::*, ffi::*, input::*, markup::*};
/// What a borrowed string says, read while its document still has it.
fn bytes<'a>(RuinStr { ptr, len }: RuinStr) -> &'a [u8] {
    // SAFETY: each test reads it before the call that frees it.
    unsafe { std::slice::from_raw_parts(ptr.cast(), len) }
}

#[test]
fn custom_input_exports_keys_context_and_borrowed_utf8() {
    // SAFETY: the test owns the document; all input strings and output pointers are live,
    // and borrowed event text is read only before the update that releases it.
    unsafe {
        let doc = ruin_document_from_html(RuinStr::of(
            "<body style='margin:0'><button id=b navkeys=app style='width:100px;height:80px'>B</button></body>",
        ));
        assert!(!doc.is_null());
        ruin_document_update(doc, 400, 300, 2.0);
        let b = ruin_document_element(doc, RuinStr::of("b"));
        assert_eq!(ruin_document_focus(doc, 2, b), RUIN_CHANGED);
        ruin_document_set_input_user(doc, 2);
        ruin_document_set_event_log(doc, true);
        ruin_document_set_time(doc, 0.25);
        let utf8 = "Éclair";
        ruin_document_text(doc, RuinStr::of(utf8));
        let mut text = RuinEvent::default();
        assert!(ruin_document_event(doc, 0, &mut text, size_of::<RuinEvent>()));
        assert_eq!(
            (text.kind, text.node, text.user, text.time),
            (RUIN_EVENT_TEXT, b, 2, 0.25)
        );
        ruin_document_key(
            doc,
            RuinStr::of("ArrowDown"),
            RuinStr::of("ArrowDown"),
            RUIN_PRESS_DOWN,
            RUIN_MOD_SHIFT,
        );
        let mut key = RuinEvent::default();
        // After the key itself, which everything is told.
        assert!(ruin_document_event(doc, 1, &mut key, size_of::<RuinEvent>()));
        assert_eq!((key.kind, key.key, key.down), (RUIN_EVENT_KEYBOARD, RUIN_NAV_DOWN, 1));
        assert!(ruin_document_event(doc, 2, &mut key, size_of::<RuinEvent>()));
        assert_eq!((key.kind, key.key, key.shift), (RUIN_EVENT_KEY, RUIN_NAV_DOWN, 1));
        assert_eq!((key.mods, text.mods), (RUIN_MOD_SHIFT, 0), "as each happened");
        ruin_document_pointer_down(doc, 10.0, 12.0, RUIN_BUTTON_SECONDARY);
        let mut context = RuinEvent::default();
        assert!(ruin_document_event(
            doc,
            ruin_document_event_count(doc) - 1,
            &mut context,
            size_of::<RuinEvent>()
        ));
        assert_eq!(
            (context.kind, context.x, context.y),
            (RUIN_EVENT_CONTEXT_MENU, 10.0, 12.0)
        );
        assert_eq!(context.keyboard, 0);
        // Appending more events does not invalidate the borrowed Arc payload.
        assert_eq!(
            std::slice::from_raw_parts(text.text.ptr.cast::<u8>(), text.text.len),
            utf8.as_bytes()
        );
        ruin_document_update(doc, 400, 300, 2.0);
        assert_eq!(ruin_document_event_count(doc), 0);
        ruin_document_key(
            doc,
            RuinStr::of("F10"),
            RuinStr::of("F10"),
            RUIN_PRESS_DOWN,
            RUIN_MOD_SHIFT,
        );
        assert_eq!(ruin_document_event_count(doc), 3);
        assert!(ruin_document_event(doc, 1, &mut key, size_of::<RuinEvent>()));
        assert_eq!(key.key, RUIN_NAV_CONTEXT_MENU);
        assert!(ruin_document_event(doc, 2, &mut context, size_of::<RuinEvent>()));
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
fn an_event_says_which_named_element_it_was_in() {
    // SAFETY: the test owns the document; borrowed text is read before the next update.
    unsafe {
        let doc = ruin_document_from_html(RuinStr::of(
            "<body style='margin:0'><div id=buy style='width:100px;height:80px'><b style='display:block;height:80px'>\
              Buy</b></div><p style='margin:0;height:40px'>Coins</p></body>",
        ));
        ruin_document_update(doc, 400, 300, 1.0);
        ruin_document_set_event_log(doc, true);
        let buy = ruin_document_element(doc, RuinStr::of("buy"));
        let press = |x, y| {
            ruin_document_pointer_down(doc, x, y, RUIN_BUTTON_PRIMARY);
            ruin_document_pointer_up(doc, x, y, RUIN_BUTTON_PRIMARY);
            (0..ruin_document_event_count(doc))
                .filter_map(|i| {
                    let mut e = RuinEvent::default();
                    ruin_document_event(doc, i, &mut e, size_of::<RuinEvent>()).then_some(e)
                })
                .rfind(|e| e.kind == RUIN_EVENT_PRESS)
                .expect("a press")
        };
        let on_text = press(10.0, 10.0);
        assert_ne!(on_text.node, buy, "the press is on what's in it");
        assert_eq!(bytes(on_text.id), b"buy");
        assert_eq!(bytes(press(10.0, 100.0).id), b"", "nothing there has an id");
        ruin_document_free(doc);
    }
}

#[test]
fn an_event_is_read_by_programs_built_before_and_after_the_library() {
    // SAFETY: the test owns the document, and each buffer is at least as long as the size passed with it.
    unsafe {
        let doc = ruin_document_from_html(RuinStr::of(
            "<body style='margin:0'><button id=b style='width:100px;height:80px'>B</button></body>",
        ));
        ruin_document_update(doc, 400, 300, 1.0);
        ruin_document_set_event_log(doc, true);
        ruin_document_pointer_down(doc, 10.0, 10.0, RUIN_BUTTON_PRIMARY);
        // One built with a later header has a longer event: what this library doesn't know is zero.
        #[repr(C)]
        struct Later {
            now: RuinEvent,
            more: [u64; 2],
        }
        let mut later = Later {
            now: RuinEvent::default(),
            more: [7, 7],
        };
        assert!(ruin_document_event(doc, 0, (&raw mut later).cast(), size_of::<Later>()));
        assert_ne!(later.now.node, 0);
        assert_eq!(later.more, [0, 0]);
        // The size of a pointer, passed by mistake, writes nothing.
        let mut e = RuinEvent::default();
        assert!(!ruin_document_event(doc, 0, &mut e, size_of::<*mut RuinEvent>()));
        assert_eq!((ruin_last_status(), e.node), (RUIN_ERROR_RANGE, 0));
        ruin_document_free(doc);
    }
}

#[test]
fn a_touch_beside_a_small_button_is_adjusted_onto_it() {
    // SAFETY: the test owns the document, and every pointer passed is to a live local.
    unsafe {
        let doc = ruin_document_from_html(RuinStr::of(
            "<body style='margin:0'><button id=b style='position:absolute;left:100px;top:100px;width:8px;\
              height:8px;padding:0;border:0'></button></body>",
        ));
        assert!(!doc.is_null());
        ruin_document_update(doc, 400, 300, 2.0);
        let b = ruin_document_element(doc, RuinStr::of("b"));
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
        assert!(ruin_document_event(doc, 0, &mut adjusted, size_of::<RuinEvent>()));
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
            assert!(ruin_document_event(doc, i, &mut e, size_of::<RuinEvent>()));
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
        let doc = ruin_document_open(RuinStr::of(&page));
        assert!(!doc.is_null());
        std::fs::remove_file(&page).unwrap();
        ruin_document_update(doc, 400, 300, 1.0);
        let i = ruin_document_element(doc, RuinStr::of("i"));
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

#[test]
fn a_double_click_keys_and_a_form_that_is_not_filled_in_are_told() {
    // SAFETY: the test owns the document, and every pointer passed is to a live local.
    unsafe {
        let doc = ruin_document_from_html(RuinStr::of(
            "<body style='margin:0'><form id=f><div id=card style='height:40px'>Card</div>\
              <input id=name required><button id=go>Go</button></form></body>",
        ));
        ruin_document_update(doc, 400, 300, 2.0);
        let element = |id| ruin_document_element(doc, RuinStr::of(id));
        let (form, card, name, go) = (element("f"), element("card"), element("name"), element("go"));
        ruin_document_set_event_log(doc, true);
        for _ in 0..2 {
            ruin_document_pointer_down(doc, 20.0, 20.0, RUIN_BUTTON_PRIMARY);
            ruin_document_pointer_up(doc, 20.0, 20.0, RUIN_BUTTON_PRIMARY);
        }
        let of = |kind| {
            let all = (0..ruin_document_event_count(doc)).map(|i| {
                let mut e = RuinEvent::default();
                assert!(ruin_document_event(doc, i, &mut e, size_of::<RuinEvent>()));
                e
            });
            all.filter(|e| e.kind == kind).collect::<Vec<_>>()
        };
        let clicks = of(RUIN_EVENT_CLICKED);
        let clicks: Vec<_> = clicks.iter().map(|e| (e.node, e.x, e.y, e.count)).collect();
        assert_eq!(clicks, [(card, 20.0, 20.0, 1), (card, 20.0, 20.0, 2)]);

        let (key, code) = (RuinStr::of("F5"), RuinStr::of("F5"));
        ruin_document_key(doc, key, code, RUIN_PRESS_DOWN, RUIN_MOD_SHIFT);
        ruin_document_key(doc, key, code, RUIN_PRESS_UP, RUIN_MOD_SHIFT);
        let keys = of(RUIN_EVENT_KEYBOARD);
        assert_eq!(
            keys.iter().map(|e| (e.down, e.repeat, e.key)).collect::<Vec<_>>(),
            [(1, 0, RUIN_NAV_OTHER), (0, 0, RUIN_NAV_OTHER)]
        );
        assert_eq!((bytes(keys[0].text), bytes(keys[0].name)), (&b"F5"[..], &b"F5"[..]));
        assert_eq!(keys[0].mods, RUIN_MOD_SHIFT);

        assert_eq!(ruin_document_submits_form(doc, go), form);
        assert_eq!(ruin_document_submits_form(doc, card), RUIN_NO_NODE);
        assert!(!ruin_document_report_validity(doc, form));
        assert_eq!(ruin_document_focused(doc, 1), name);
        ruin_document_set_value(doc, name, RuinStr::of("Ada"));
        assert!(ruin_document_report_validity(doc, form));
        ruin_document_free(doc);
    }
}
