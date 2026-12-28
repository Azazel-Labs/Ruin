//! Players' UI through the C API: the `player` attribute, what other players' input may do there, and whom each
//! user's input acts as.

#![allow(unsafe_code)]

use ruin_capi::document::*;
use ruin_capi::ffi::*;
use ruin_capi::ffi::{RUIN_CHANGE_FAILED, RUIN_CHANGED, ruin_last_status};
use ruin_capi::input::*;
use ruin_capi::players::*;

const PAGE: &str = "<body style='margin: 0'>\
    <div player=2 id=two style='height: 50px'><button id=b style='height: 50px'>B</button></div>\
    <button id=free>Free</button></body>";

#[test]
fn players_input_modes_and_acting_as() {
    // SAFETY: the HTML is `len` readable bytes, each id is, and `doc` is live until freed once at the end.
    unsafe {
        let doc = ruin_document_from_html(PAGE.as_ptr().cast(), PAGE.len());
        assert!(!doc.is_null());
        ruin_document_update(doc, 300, 200, 1.0);
        let id = |s: &str| ruin_document_element(doc, s.as_ptr().cast(), s.len());
        assert_eq!(ruin_document_player_of(doc, id("b")), 2);
        assert_eq!(ruin_document_player_of(doc, id("free")), 0);

        assert_eq!(ruin_document_player_input(doc), RUIN_PLAYER_INPUT_SHARED);
        assert_eq!(ruin_document_set_player_input(doc, 3), RUIN_CHANGE_FAILED);
        assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
        assert_eq!(
            ruin_document_set_player_input(doc, RUIN_PLAYER_INPUT_FOLLOW),
            RUIN_CHANGED
        );
        assert_eq!(ruin_document_player_input(doc), RUIN_PLAYER_INPUT_FOLLOW);

        // Pressing into player 2's UI makes the mouse act as player 2.
        assert_eq!(ruin_document_acting_as(doc, 1), 1);
        ruin_document_pointer_move(doc, 10.0, 10.0);
        ruin_document_pointer_down(doc, 10.0, 10.0, RUIN_BUTTON_PRIMARY);
        ruin_document_pointer_up(doc, 10.0, 10.0, RUIN_BUTTON_PRIMARY);
        assert_eq!(ruin_document_acting_as(doc, 1), 2);

        // A host's menu of players sets it, and back.
        assert_eq!(ruin_document_set_acting_as(doc, 1, 3), RUIN_CHANGED);
        assert_eq!(ruin_document_acting_as(doc, 1), 3);
        assert_eq!(ruin_document_set_acting_as(doc, 1, 1), RUIN_CHANGED);
        assert_eq!(ruin_document_acting_as(doc, 1), 1);
        assert_eq!(ruin_document_set_acting_as(doc, 1, 9), RUIN_CHANGE_FAILED);
        assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
        assert_eq!(ruin_document_acting_as(doc, 0), 0);

        assert_eq!(
            ruin_document_set_player_input(doc, RUIN_PLAYER_INPUT_OWNER),
            RUIN_CHANGED
        );
        assert_eq!(ruin_document_player_input(doc), RUIN_PLAYER_INPUT_OWNER);
        ruin_document_free(doc);
        // A null document fails softly.
        assert_eq!(
            ruin_document_player_input(std::ptr::null_mut()),
            RUIN_PLAYER_INPUT_SHARED
        );
        assert_eq!(ruin_document_player_of(std::ptr::null_mut(), RUIN_NO_NODE), 0);
    }
}
