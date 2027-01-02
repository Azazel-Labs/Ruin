//! Gamepads' button pictures through the C API: which gamepad a player has, and what they play with.

#![allow(unsafe_code)]

use ruin_capi::document::*;
use ruin_capi::domain::*;
use ruin_capi::ffi::*;
use ruin_capi::ffi::{RUIN_CHANGE_FAILED, RUIN_CHANGED, ruin_last_status};
use ruin_capi::input::*;
use ruin_capi::pads::*;

const PAGE: &str = "<body><p>Press <img src='pad:south'></p></body>";

#[test]
fn pads_are_named_and_followed() {
    let identify = |vendor, product, name: &str| {
        // SAFETY: the name is `len` readable bytes.
        unsafe { ruin_pad_identify(vendor, product, RuinStr::of(name)) }
    };
    assert_eq!(identify(0x054c, 0x0ce6, ""), RUIN_PAD_PLAYSTATION);
    assert_eq!(identify(0, 0, "Xbox Wireless Controller"), RUIN_PAD_XBOX);
    assert_eq!(identify(0, 0, "Nintendo Switch Pro Controller"), RUIN_PAD_SWITCH);
    assert_eq!(identify(0, 0, "Steam Deck"), RUIN_PAD_STEAM_DECK);
    assert_eq!(identify(0, 0, "Stick 9000"), RUIN_PAD_GENERIC);
    // SAFETY: the HTML is `len` readable bytes, and `doc` is live until freed once at the end.
    unsafe {
        let doc = ruin_document_from_html(RuinStr::of(PAGE));
        assert!(!doc.is_null());
        ruin_document_update(doc, 300, 200, 1.0);
        assert_eq!(ruin_document_playing_with(doc, 1), RUIN_PAD_NONE);
        assert_eq!(ruin_document_set_pad(doc, 1, RUIN_PAD_PLAYSTATION), RUIN_CHANGED);
        assert_eq!(ruin_document_playing_with(doc, 1), RUIN_PAD_PLAYSTATION);
        ruin_document_pointer_down(doc, 1.0, 1.0, RUIN_BUTTON_PRIMARY);
        assert_eq!(
            ruin_document_playing_with(doc, 1),
            RUIN_PAD_NONE,
            "the mouse was clicked"
        );
        ruin_document_pad_button(doc, 0, RUIN_PRESS_DOWN);
        assert_eq!(ruin_document_playing_with(doc, 1), RUIN_PAD_PLAYSTATION);
        assert_eq!(ruin_document_set_playing_with(doc, 1, RUIN_PAD_NONE), RUIN_CHANGED);
        assert_eq!(ruin_document_playing_with(doc, 1), RUIN_PAD_NONE);
        assert_eq!(ruin_document_set_playing_with(doc, 2, RUIN_PAD_XBOX), RUIN_CHANGED);
        assert_eq!(ruin_document_playing_with(doc, 2), RUIN_PAD_XBOX);
        assert_eq!(ruin_document_set_pad(doc, 2, RUIN_PAD_NONE), RUIN_CHANGED);
        assert_eq!(ruin_document_playing_with(doc, 2), RUIN_PAD_NONE, "it was unplugged");

        assert_eq!(ruin_document_set_pad(doc, 9, RUIN_PAD_XBOX), RUIN_CHANGE_FAILED);
        assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
        assert_eq!(ruin_document_set_pad(doc, 1, 6), RUIN_CHANGE_FAILED);
        assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
        assert_eq!(ruin_document_playing_with(doc, 0), RUIN_PAD_NONE);
        ruin_document_free(doc);
        assert_eq!(ruin_document_playing_with(std::ptr::null_mut(), 1), RUIN_PAD_NONE);
    }
}

#[test]
fn a_pads_buttons_and_axes_have_their_names_order() {
    use ruin::{PadAxis, PadButton};
    for (index, button) in [
        (RUIN_PAD_BUTTON_SOUTH, PadButton::South),
        (RUIN_PAD_BUTTON_EAST, PadButton::East),
        (RUIN_PAD_BUTTON_WEST, PadButton::West),
        (RUIN_PAD_BUTTON_NORTH, PadButton::North),
        (RUIN_PAD_BUTTON_LEFT_BUMPER, PadButton::LeftBumper),
        (RUIN_PAD_BUTTON_RIGHT_BUMPER, PadButton::RightBumper),
        (RUIN_PAD_BUTTON_LEFT_TRIGGER, PadButton::LeftTrigger),
        (RUIN_PAD_BUTTON_RIGHT_TRIGGER, PadButton::RightTrigger),
        (RUIN_PAD_BUTTON_SELECT, PadButton::Select),
        (RUIN_PAD_BUTTON_START, PadButton::Start),
        (RUIN_PAD_BUTTON_LEFT_STICK, PadButton::LeftStick),
        (RUIN_PAD_BUTTON_RIGHT_STICK, PadButton::RightStick),
        (RUIN_PAD_BUTTON_UP, PadButton::Up),
        (RUIN_PAD_BUTTON_DOWN, PadButton::Down),
        (RUIN_PAD_BUTTON_LEFT, PadButton::Left),
        (RUIN_PAD_BUTTON_RIGHT, PadButton::Right),
        (RUIN_PAD_BUTTON_HOME, PadButton::Home),
    ] {
        assert_eq!(PadButton::standard(index as usize), Some(button));
    }
    assert_eq!(
        PadButton::standard(RUIN_PAD_BUTTON_HOME as usize + 1),
        None,
        "all are named"
    );
    for (index, axis) in [
        (RUIN_PAD_AXIS_LEFT_X, PadAxis::LeftX),
        (RUIN_PAD_AXIS_LEFT_Y, PadAxis::LeftY),
        (RUIN_PAD_AXIS_RIGHT_X, PadAxis::RightX),
        (RUIN_PAD_AXIS_RIGHT_Y, PadAxis::RightY),
    ] {
        assert_eq!(PadAxis::standard(index as usize), Some(axis));
    }
    assert_eq!(
        PadAxis::standard(RUIN_PAD_AXIS_RIGHT_Y as usize + 1),
        None,
        "all are named"
    );
}

#[test]
fn a_stick_pushed_down_moves_the_focus_down() {
    let page =
        "<body><button id=a style='display:block'>A</button><button id=b style='display:block'>B</button></body>";
    // SAFETY: the HTML is `len` readable bytes, and `doc` is live until freed once at the end.
    unsafe {
        let doc = ruin_document_from_html(RuinStr::of(page));
        ruin_document_update(doc, 300, 200, 1.0);
        let find = |id: &str| ruin_document_element(doc, RuinStr::of(id));
        let (a, b) = (find("a"), find("b"));
        ruin_document_focus(doc, 1, a);
        ruin_document_pad_axis(doc, RUIN_PAD_AXIS_LEFT_Y, 1.0);
        assert_eq!(ruin_document_focused(doc, 1), b);
        ruin_document_pad_axis(doc, RUIN_PAD_AXIS_LEFT_Y, 0.0);
        ruin_document_pad_axis(doc, RUIN_PAD_AXIS_LEFT_Y, -1.0);
        assert_eq!(ruin_document_focused(doc, 1), a);
        ruin_document_free(doc);
    }
}

#[test]
fn a_finger_on_a_remote_moves_the_focus() {
    let page = "<body style='margin: 0'><button id=a>A</button><button id=b>B</button></body>";
    // SAFETY: the HTML is `len` readable bytes, `doc` is live until freed once at the end, and the outputs are writable.
    unsafe {
        let doc = ruin_document_from_html(RuinStr::of(page));
        ruin_document_update(doc, 300, 200, 2.0);
        let find = |id: &str| ruin_document_element(doc, RuinStr::of(id));
        let (a, b) = (find("a"), find("b"));
        ruin_document_focus(doc, 1, a);
        ruin_document_swipe(doc, 0.0, 0.0);
        ruin_document_swipe(doc, 0.15, 0.0);
        let (mut x, mut y) = (9.0, 9.0);
        assert_eq!(ruin_document_swipe_lean(doc, &raw mut x, &raw mut y), RUIN_OK);
        assert!((x - 0.5).abs() < 0.01 && y == 0.0, "{x} {y}");
        assert_eq!(ruin_document_focused(doc, 1), a);
        assert!(ruin_document_swipe(doc, 0.35, 0.0).taken);
        assert_eq!(ruin_document_focused(doc, 1), b);
        ruin_document_swipe_end(doc);
        assert_eq!(ruin_document_swipe_lean(doc, &raw mut x, std::ptr::null_mut()), RUIN_OK);
        assert_eq!(x, 0.0);
        ruin_document_free(doc);
        assert_ne!(
            ruin_document_swipe_lean(std::ptr::null_mut(), &raw mut x, &raw mut y),
            RUIN_OK
        );
    }
}
