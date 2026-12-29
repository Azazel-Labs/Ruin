//! How long input waits, and which button does what, through the C API.

#![allow(unsafe_code)]

use ruin_capi::document::*;
use ruin_capi::domain::*;
use ruin_capi::ffi::*;
use ruin_capi::input::*;
use ruin_capi::pads::*;
use ruin_capi::times::*;

const PAGE: &str = "<style>button { display: block; width: 100px; height: 20px }</style><body>\
                    <button id=a>A</button><button id=b>B</button><img src='pad:north'></body>";

fn focused(doc: *mut RuinDocument) -> u64 {
    // SAFETY: `doc` is live.
    unsafe { ruin_document_focused(doc, 1) }
}

#[test]
fn a_player_sets_how_long_input_waits() {
    // SAFETY: the texts are `len` readable bytes, and `doc` is live until freed once at the end.
    unsafe {
        let doc = ruin_document_from_html(RuinStr::of(PAGE));
        assert_eq!(ruin_document_input_time(doc, 1, RUIN_TIME_FIRST_REPEAT), 0.4);
        assert_eq!(ruin_document_input_time(doc, 1, RUIN_TIME_REPEAT), 0.1);
        for time in [RUIN_TIME_HOLD, RUIN_TIME_MULTI_CLICK] {
            assert_eq!(ruin_document_input_time(doc, 1, time), 0.5);
        }
        for time in [RUIN_TIME_AGAIN, RUIN_TIME_REST, RUIN_TIME_SCAN] {
            assert_eq!(ruin_document_input_time(doc, 1, time), 0.0);
        }
        assert_eq!(ruin_document_set_input_time(doc, 1, RUIN_TIME_HOLD, 1.5), RUIN_CHANGED);
        assert_eq!(
            ruin_document_set_input_time(doc, 1, RUIN_TIME_HOLD, 1.5),
            RUIN_UNCHANGED
        );
        assert_eq!(ruin_document_input_time(doc, 1, RUIN_TIME_HOLD), 1.5);
        assert_eq!(
            ruin_document_input_time(doc, 2, RUIN_TIME_HOLD),
            0.5,
            "it's one player's"
        );
        assert_eq!(ruin_document_set_input_time(doc, 1, RUIN_TIME_HOLD, -1.0), RUIN_CHANGED);
        assert_eq!(ruin_document_input_time(doc, 1, RUIN_TIME_HOLD), 0.5, "the usual one");
        for (user, time) in [(9, RUIN_TIME_HOLD), (1, 7)] {
            assert_eq!(ruin_document_set_input_time(doc, user, time, 1.0), RUIN_CHANGE_FAILED);
            assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
        }

        // With one switch, the focus goes round by itself.
        assert_eq!(ruin_document_set_input_time(doc, 1, RUIN_TIME_SCAN, 1.0), RUIN_CHANGED);
        ruin_document_update(doc, 300, 200, 1.0);
        let at = |t: f64| {
            ruin_document_set_time(doc, t);
            ruin_document_update(doc, 300, 200, 1.0);
            focused(doc)
        };
        let (_, first, second) = (at(0.1), at(1.2), at(2.3));
        assert!(first != RUIN_NO_NODE && second != RUIN_NO_NODE && first != second);
        ruin_document_free(doc);
        assert_eq!(ruin_document_input_time(std::ptr::null_mut(), 1, RUIN_TIME_HOLD), 0.0);
    }
}

#[test]
fn a_button_does_another_s_job() {
    // SAFETY: as above.
    unsafe {
        let doc = ruin_document_from_html(RuinStr::of(PAGE));
        ruin_document_update(doc, 300, 200, 1.0);
        let (north, south) = (RUIN_PAD_BUTTON_NORTH, RUIN_PAD_BUTTON_SOUTH);
        assert_eq!(ruin_document_pad_button_does(doc, 1, north), north);
        assert_eq!(ruin_document_set_pad_button(doc, 1, north, south), RUIN_CHANGED);
        assert_eq!(ruin_document_set_pad_button(doc, 1, north, south), RUIN_UNCHANGED);
        assert_eq!(ruin_document_pad_button_does(doc, 1, north), south);
        assert_eq!(ruin_document_pad_button_does(doc, 2, north), north);
        assert_eq!(ruin_document_set_pad_button(doc, 1, north, north), RUIN_CHANGED);
        assert_eq!(ruin_document_pad_button_does(doc, 1, north), north);
        for (user, index, does) in [(9, north, south), (1, 17, south), (1, north, 17)] {
            assert_eq!(ruin_document_set_pad_button(doc, user, index, does), RUIN_CHANGE_FAILED);
            assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
        }
        assert_eq!(
            ruin_document_pad_button_does(doc, 1, 17),
            17,
            "what isn't a button is itself"
        );
        ruin_document_free(doc);
        assert_eq!(ruin_document_pad_button_does(std::ptr::null_mut(), 1, north), north);
    }
}
