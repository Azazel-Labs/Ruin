//! UI that belongs to a player (`player="n"`), and what another player's input may do there
//! (`Document::set_player_input`).

use super::*;
use crate::document::{Button, Input, Key, PadButton, PlayerInput, Pointer, User};

const PAGE: &str = r#"<style>
body {margin:0} section {position:absolute; top:0; width:200px; height:100px}
#v1 {left:0} #v3 {left:300px} input, button {position:absolute; width:80px; height:20px; margin:0}
#name1, #name3 {left:10px; top:10px} #ok1, #ok3 {left:100px; top:10px} #shared {left:600px; top:10px}
</style>
<section id='v1' player='1'><input id='name1'><button id='ok1'>OK</button></section>
<section id='v3' player='3'><input id='name3'><button id='ok3'>OK</button></section>
<button id='shared'>Shared</button>"#;

const P1: User = User::FIRST;

fn user(n: u8) -> User {
    User::new(n).unwrap()
}

fn page(mode: PlayerInput) -> Document {
    let mut doc = Document::from_html("players", PAGE);
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    doc.set_player_input(mode);
    doc.update(viewport());
    doc
}

fn id(doc: &Document, name: &str) -> NodeId {
    doc.element_by_id(name).unwrap()
}

fn click(doc: &mut Document, by: User, x: f32, y: f32) {
    let pointer = Pointer::mouse(x, y);
    doc.input(by, Input::PointerMove(pointer));
    let button = Button::Primary;
    doc.input(by, Input::PointerDown { pointer, button });
    doc.input(by, Input::PointerUp { pointer, button });
    doc.update(viewport());
}

fn tab(doc: &mut Document, by: User) {
    doc.input(
        by,
        Input::Nav {
            key: Key::Tab,
            down: true,
            shift: false,
        },
    );
    doc.input(
        by,
        Input::Nav {
            key: Key::Tab,
            down: false,
            shift: false,
        },
    );
    doc.update(viewport());
}

/// An element and all it holds belong to the nearest `player` above them; past 8, or not a number, to no one.
#[test]
fn ui_belongs_to_the_nearest_player_above_it() {
    let mut doc = page(PlayerInput::Shared);
    assert_eq!(doc.player_of(id(&doc, "name3")), Some(user(3)));
    assert_eq!(doc.player_of(id(&doc, "v1")), Some(P1));
    assert_eq!(doc.player_of(id(&doc, "shared")), None);
    let v3 = id(&doc, "v3");
    doc.set_attr(v3, "player", Some("9"));
    assert_eq!(doc.player_of(id(&doc, "name3")), None);
}

/// Shared, the default: player 1's click in player 3's view is player 1's, as before.
#[test]
fn shared_ui_takes_anyones_input_as_their_own() {
    let mut doc = page(PlayerInput::Shared);
    click(&mut doc, P1, 320.0, 20.0);
    assert_eq!(doc.focused(P1), Some(id(&doc, "name3")));
    assert_eq!(doc.focused(user(3)), None);
    assert_eq!(doc.acting_as(P1), P1);
}

/// Follow: a press in player 3's view acts as player 3 from then on (their focus, their Tab order), until a press
/// in another player's view; a press in what belongs to no one keeps whom it acts as, and gamepads stay their own.
#[test]
fn following_input_acts_as_the_player_whose_ui_it_presses() {
    let mut doc = page(PlayerInput::Follow);
    click(&mut doc, P1, 20.0, 20.0);
    assert_eq!(doc.focused(P1), Some(id(&doc, "name1")));

    click(&mut doc, P1, 320.0, 20.0);
    assert_eq!(doc.acting_as(P1), user(3));
    assert_eq!(doc.focused(user(3)), Some(id(&doc, "name3")));
    // Player 1 keeps their own focus: only the input moved.
    assert_eq!(doc.focused(P1), Some(id(&doc, "name1")));
    // Their keys are player 3's now, and the Tab order stays in player 3's UI and what's no one's.
    tab(&mut doc, P1);
    assert_eq!(doc.focused(user(3)), Some(id(&doc, "ok3")));
    tab(&mut doc, P1);
    assert_eq!(doc.focused(user(3)), Some(id(&doc, "shared")));
    tab(&mut doc, P1);
    assert_eq!(doc.focused(user(3)), Some(id(&doc, "name3")));
    assert_eq!(doc.focused(P1), Some(id(&doc, "name1")));

    click(&mut doc, P1, 610.0, 20.0);
    assert_eq!(doc.acting_as(P1), user(3), "what's no one's keeps whom input acts as");
    assert_eq!(doc.focused(user(3)), Some(id(&doc, "shared")));

    // A gamepad plays as its own player.
    doc.input(
        P1,
        Input::Pad {
            button: PadButton::South,
            down: true,
        },
    );
    doc.input(
        P1,
        Input::Pad {
            button: PadButton::South,
            down: false,
        },
    );
    assert_eq!(doc.focused(P1), Some(id(&doc, "name1")));

    click(&mut doc, P1, 110.0, 20.0);
    assert_eq!(doc.acting_as(P1), P1);
    assert_eq!(doc.focused(P1), Some(id(&doc, "ok1")));
}

/// Owner: player 1's input can't press, hover or Tab into player 3's view, while player 3's own can.
#[test]
fn owned_ui_takes_its_players_input_alone() {
    let mut doc = page(PlayerInput::Owner);
    click(&mut doc, P1, 320.0, 20.0);
    assert_eq!(doc.focused(P1), None);
    assert_eq!(doc.focused(user(3)), None);
    assert_eq!(doc.hovered(P1), None);

    click(&mut doc, P1, 20.0, 20.0);
    for _ in 0..4 {
        tab(&mut doc, P1);
        let at = doc.focused(P1).unwrap();
        assert_ne!(doc.player_of(at), Some(user(3)), "player 1's Tab reached player 3's UI");
    }

    click(&mut doc, user(3), 320.0, 20.0);
    assert_eq!(doc.focused(user(3)), Some(id(&doc, "name3")));
}

/// A host's menu of players: `set_acting_as` moves a user's input to another player, and back.
#[test]
fn a_host_chooses_whom_input_acts_as() {
    let mut doc = page(PlayerInput::Follow);
    doc.set_acting_as(P1, user(3));
    tab(&mut doc, P1);
    assert_eq!(doc.focused(user(3)), Some(id(&doc, "name3")));
    assert_eq!(doc.focused(P1), None);
    doc.set_acting_as(P1, P1);
    assert_eq!(doc.acting_as(P1), P1);
    tab(&mut doc, P1);
    assert_eq!(doc.focused(P1), Some(id(&doc, "name1")));
}
