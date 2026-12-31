
use super::*;
use crate::document::{Button, KeyEvent, PadAxis, PadButton, Pointer};

const P1: User = User::FIRST;

fn key(doc: &mut Document) {
    doc.input(P1, Input::Key(KeyEvent::down("a", "KeyA")));
}

#[test]
fn a_player_plays_with_what_they_used_last() {
    let mut doc = Document::new();
    assert_eq!(doc.playing_with(P1), None);
    doc.set_pad(P1, Some(PadKind::Xbox));
    let xbox = Some(PadKind::Xbox);
    assert_eq!(doc.playing_with(P1), xbox, "one plugged in is shown before it's used");

    key(&mut doc);
    assert_eq!(doc.playing_with(P1), None);
    assert_eq!(doc.playing(P1).pad(), xbox);

    let axis = PadAxis::LeftX;
    doc.input(P1, Input::Axis { axis, value: 0.2 });
    assert_eq!(doc.playing_with(P1), None, "a stick that drifts isn't used");
    doc.input(P1, Input::Axis { axis, value: 0.7 });
    assert_eq!(doc.playing_with(P1), xbox);

    doc.input(P1, Input::PointerMove(Pointer::mouse(100.0, 100.0)));
    doc.input(P1, Input::PointerMove(Pointer::mouse(104.0, 100.0)));
    assert_eq!(doc.playing_with(P1), xbox, "the desk shook");
    doc.input(P1, Input::PointerMove(Pointer::mouse(140.0, 100.0)));
    assert_eq!(doc.playing_with(P1), None);

    let button = PadButton::South;
    doc.input(P1, Input::Pad { button, down: true });
    doc.set_pad(P1, Some(PadKind::PlayStation));
    assert_eq!(doc.playing_with(P1), Some(PadKind::PlayStation));
    doc.set_pad(P1, None);
    assert_eq!(doc.playing_with(P1), None, "unplugged");
    doc.input(P1, Input::Pad { button, down: true });
    assert_eq!(
        doc.playing_with(P1),
        Some(PadKind::Generic),
        "the host didn't say which"
    );
    assert_eq!(doc.playing_with(User::new(2).unwrap()), None);
}

#[test]
fn a_steam_decks_trackpads_are_the_deck() {
    let mut doc = Document::new();
    doc.set_pad(P1, Some(PadKind::SteamDeck));
    let pointer = Pointer::mouse(300.0, 300.0);
    doc.input(P1, Input::PointerMove(Pointer::mouse(1.0, 1.0)));
    doc.input(P1, Input::PointerMove(pointer));
    let button = Button::Primary;
    doc.input(P1, Input::PointerDown { pointer, button });
    assert_eq!(doc.playing_with(P1), Some(PadKind::SteamDeck));
    key(&mut doc);
    assert_eq!(doc.playing_with(P1), None, "a keyboard is plugged in");
}
