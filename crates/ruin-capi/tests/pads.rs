//! Gamepads' button pictures through the C API: which gamepad a player has, and what they play with.

#![allow(unsafe_code)]

use ruin_capi::document::*;
use ruin_capi::ffi::*;
use ruin_capi::input::*;
use ruin_capi::pads::*;

const PAGE: &str = "<body><p>Press <img src='pad:south'></p></body>";

#[test]
fn pads_are_named_and_followed() {
    let identify = |vendor, product, name: &str| {
        // SAFETY: the name is `len` readable bytes.
        unsafe { ruin_pad_identify(vendor, product, name.as_ptr().cast(), name.len()) }
    };
    assert_eq!(identify(0x054c, 0x0ce6, ""), RUIN_PAD_PLAYSTATION);
    assert_eq!(identify(0, 0, "Xbox Wireless Controller"), RUIN_PAD_XBOX);
    assert_eq!(identify(0, 0, "Nintendo Switch Pro Controller"), RUIN_PAD_SWITCH);
    assert_eq!(identify(0, 0, "Steam Deck"), RUIN_PAD_STEAM_DECK);
    assert_eq!(identify(0, 0, "Stick 9000"), RUIN_PAD_GENERIC);
    // SAFETY: the HTML is `len` readable bytes, and `doc` is live until freed once at the end.
    unsafe {
        let doc = ruin_document_from_html(PAGE.as_ptr().cast(), PAGE.len());
        assert!(!doc.is_null());
        ruin_document_update(doc, 300, 200, 1.0);
        assert_eq!(ruin_document_playing_with(doc, 1), RUIN_PAD_NONE);
        assert_eq!(ruin_document_set_pad(doc, 1, RUIN_PAD_PLAYSTATION), RUIN_OK);
        assert_eq!(ruin_document_playing_with(doc, 1), RUIN_PAD_PLAYSTATION);
        ruin_document_pointer_down(doc, 1.0, 1.0, RUIN_BUTTON_PRIMARY);
        assert_eq!(
            ruin_document_playing_with(doc, 1),
            RUIN_PAD_NONE,
            "the mouse was clicked"
        );
        ruin_document_pad_button(doc, 0, true);
        assert_eq!(ruin_document_playing_with(doc, 1), RUIN_PAD_PLAYSTATION);
        assert_eq!(ruin_document_set_playing_with(doc, 1, RUIN_PAD_NONE), RUIN_OK);
        assert_eq!(ruin_document_playing_with(doc, 1), RUIN_PAD_NONE);
        assert_eq!(ruin_document_set_playing_with(doc, 2, RUIN_PAD_XBOX), RUIN_OK);
        assert_eq!(ruin_document_playing_with(doc, 2), RUIN_PAD_XBOX);
        assert_eq!(ruin_document_set_pad(doc, 2, RUIN_PAD_NONE), RUIN_OK);
        assert_eq!(ruin_document_playing_with(doc, 2), RUIN_PAD_NONE, "it was unplugged");

        assert_eq!(ruin_document_set_pad(doc, 9, RUIN_PAD_XBOX), RUIN_ERROR_RANGE);
        assert_eq!(ruin_document_set_pad(doc, 1, 6), RUIN_ERROR_RANGE);
        assert_eq!(ruin_document_playing_with(doc, 0), RUIN_PAD_NONE);
        ruin_document_free(doc);
        assert_eq!(ruin_document_playing_with(std::ptr::null_mut(), 1), RUIN_PAD_NONE);
    }
}
