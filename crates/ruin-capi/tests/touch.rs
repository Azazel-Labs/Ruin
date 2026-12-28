//! A page's touch controls from C: the gamepad they make, looking around, events, and a player's own places for them.
#![allow(unsafe_code)]
use ruin_capi::ffi::RUIN_CHANGED;
use ruin_capi::{document::*, ffi::*, input::*, pads::*, touch::*};

const PAGE: &std::ffi::CStr = c"<body style='margin:0'>
    <div id=stick touch-control=left-stick touch-dead-zone=0 style='position:absolute;left:0;top:100px;width:100px;height:100px'></div>
    <div id=jump touch-control=south style='position:absolute;left:150px;top:100px;width:50px;height:50px'></div>
    <div id=look touch-control='look gestures' style='position:absolute;left:200px;top:0;width:200px;height:300px'></div>
    </body>";

/// Finger `id` goes down at, moves to or lifts from (`x`, `y`).
unsafe fn finger(doc: *mut RuinDocument, id: u64, phase: u32, x: f32, y: f32) {
    let event = RuinPointerEvent {
        phase,
        kind: RUIN_POINTER_TOUCH,
        id,
        x,
        y,
        time: -1.0,
        ..RuinPointerEvent::default()
    };
    // SAFETY: passed on from the caller, with a live event.
    unsafe { ruin_document_pointer_event(doc, &event) };
}

#[test]
fn touch_controls_are_a_gamepad_and_events() {
    // SAFETY: the test owns the document, and every string and output pointer is live.
    unsafe {
        let doc = ruin_document_from_html(PAGE.as_ptr(), RUIN_NUL);
        // Two target pixels to a CSS one.
        ruin_document_update(doc, 800, 600, 2.0);
        let node = |id: &std::ffi::CStr| ruin_document_element(doc, id.as_ptr(), RUIN_NUL);
        finger(doc, 1, RUIN_PHASE_DOWN, 100.0, 300.0);
        finger(doc, 1, RUIN_PHASE_MOVE, 100.0, 250.0);
        assert!(!ruin_document_take_touch_tick(doc));
        finger(doc, 2, RUIN_PHASE_DOWN, 350.0, 250.0);
        assert!(ruin_document_take_touch_tick(doc) && !ruin_document_take_touch_tick(doc));
        let mut pad = RuinTouchPad::default();
        assert!(ruin_document_touch_pad(doc, 1, &mut pad));
        assert_eq!((pad.buttons, pad.left_x, pad.left_y), (1, 0.0, -0.5));
        assert!(!ruin_document_touch_pad(doc, 9, &mut pad), "there's no player 9");
        let mut events = Vec::new();
        let mut e = RuinTouchEvent::default();
        while ruin_document_take_touch_event(doc, &mut e) {
            events.push((e.node, e.kind, e.button));
        }
        let (stick, jump) = (node(c"stick"), node(c"jump"));
        assert!(events.contains(&(stick, RUIN_TOUCH_DOWN, 0)));
        assert!(events.contains(&(jump, RUIN_TOUCH_DOWN, 0)) && events.contains(&(jump, RUIN_TOUCH_PAD_DOWN, 0)));

        finger(doc, 3, RUIN_PHASE_DOWN, 500.0, 100.0);
        finger(doc, 3, RUIN_PHASE_MOVE, 520.0, 90.0);
        let (mut dx, mut dy) = (0.0, 0.0);
        assert!(ruin_document_take_look(doc, 1, &mut dx, &mut dy));
        assert_eq!((dx, dy), (20.0, -10.0));
        assert!(ruin_document_take_look(doc, 1, &mut dx, &mut dy));
        assert_eq!((dx, dy), (0.0, 0.0));

        for id in 1..=3 {
            finger(doc, id, RUIN_PHASE_UP, 0.0, 0.0);
        }
        assert!(!ruin_document_touch_away(doc));
        assert_eq!(ruin_document_set_playing_with(doc, 1, RUIN_PAD_XBOX), RUIN_CHANGED);
        assert!(ruin_document_touch_away(doc));
        finger(doc, 1, RUIN_PHASE_DOWN, 100.0, 300.0);
        assert!(!ruin_document_touch_away(doc));
        ruin_document_free(doc);
    }
}

#[test]
fn a_players_places_are_read_and_put_back() {
    // SAFETY: as above.
    unsafe {
        let doc = ruin_document_from_html(PAGE.as_ptr(), RUIN_NUL);
        ruin_document_update(doc, 800, 600, 2.0);
        let jump = ruin_document_element(doc, c"jump".as_ptr(), RUIN_NUL);
        let mut place = RuinTouchPlace::default();
        assert!(!ruin_document_touch_place(doc, 0, &mut place));
        assert_eq!(ruin_document_set_touch_editing(doc, true), RUIN_CHANGED);
        finger(doc, 1, RUIN_PHASE_DOWN, 350.0, 250.0);
        finger(doc, 1, RUIN_PHASE_MOVE, 390.0, 220.0);
        finger(doc, 1, RUIN_PHASE_UP, 390.0, 220.0);
        assert!(ruin_document_touch_place(doc, 0, &mut place));
        assert_eq!((place.node, place.x, place.y, place.scale), (jump, 40.0, -30.0, 1.0));
        assert!(!ruin_document_touch_place(doc, 1, &mut place));
        assert_eq!(ruin_document_set_touch_place(doc, jump, 0.0, 0.0, 1.0), RUIN_CHANGED);
        assert!(
            !ruin_document_touch_place(doc, 0, &mut place),
            "it's back where the page has it"
        );
        ruin_document_free(doc);
    }
}
