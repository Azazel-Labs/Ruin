
use super::*;

const PRESS: PadEvent = PadEvent::Button {
    button: PadButton::South,
    down: true,
};

fn user(n: u8) -> User {
    User::new(n).unwrap()
}

fn did(places: &mut Places, act: impl FnOnce(&mut Places, &mut Said)) -> Said {
    let mut said = Vec::new();
    act(places, &mut said);
    said
}

#[test]
fn each_gamepad_is_a_player_and_keeps_its_place() {
    let mut p = Places::new(Gamepads::Players);
    let now = |k| PadEvent::Now(Some(k));
    let first = did(&mut p, |p, s| p.connected(0, PadKind::Xbox, s));
    assert_eq!(first, [(user(1), now(PadKind::Xbox))]);
    assert_eq!(
        did(&mut p, |p, s| p.connected(0, PadKind::Xbox, s)),
        [],
        "told of twice"
    );
    let second = did(&mut p, |p, s| p.connected(1, PadKind::PlayStation, s));
    assert_eq!(second, [(user(2), now(PadKind::PlayStation))]);
    assert_eq!(did(&mut p, |p, s| p.used(1, PRESS, s)), [(user(2), PRESS)]);
    assert_eq!(
        did(&mut p, |p, s| p.disconnected(0, s)),
        [(user(1), PadEvent::Now(None))]
    );
    assert_eq!(did(&mut p, |p, s| p.used(0, PRESS, s)), []);
    // Player 2 stays player 2, and the first is player 1 again.
    assert_eq!(did(&mut p, |p, s| p.used(1, PRESS, s)), [(user(2), PRESS)]);
    let back = did(&mut p, |p, s| p.connected(0, PadKind::Xbox, s));
    assert_eq!(back, [(user(1), now(PadKind::Xbox))]);
    // A third gamepad has a free place, not an unplugged one's owner's when they're back.
    did(&mut p, |p, s| p.disconnected(0, s));
    let third = did(&mut p, |p, s| p.connected(2, PadKind::Switch, s));
    assert_eq!(third, [(user(1), now(PadKind::Switch))]);
    let back = did(&mut p, |p, s| p.connected(0, PadKind::Xbox, s));
    assert_eq!(back, [(user(3), now(PadKind::Xbox))]);
}

#[test]
fn the_ninth_gamepad_plays_no_one() {
    let mut p = Places::new(Gamepads::Players);
    for id in 0..8 {
        assert_eq!(did(&mut p, |p, s| p.connected(id, PadKind::Xbox, s)).len(), 1);
    }
    assert_eq!(did(&mut p, |p, s| p.connected(8, PadKind::Xbox, s)), []);
    assert_eq!(did(&mut p, |p, s| p.used(8, PRESS, s)), []);
    assert_eq!(did(&mut p, |p, s| p.disconnected(8, s)), []);
}

#[test]
fn one_player_plays_with_the_gamepad_they_pick_up() {
    let mut p = Places::new(Gamepads::OnePlayer);
    let now = |k| PadEvent::Now(k);
    did(&mut p, |p, s| p.connected(0, PadKind::SteamDeck, s));
    assert_eq!(did(&mut p, |p, s| p.connected(1, PadKind::PlayStation, s)), []);
    let nudge = |value| PadEvent::Axis {
        axis: PadAxis::LeftX,
        value,
    };
    assert_eq!(did(&mut p, |p, s| p.used(1, nudge(0.2), s)), []);
    let taken_up = did(&mut p, |p, s| p.used(1, PRESS, s));
    assert_eq!(taken_up, [(user(1), now(Some(PadKind::PlayStation))), (user(1), PRESS)]);
    assert_eq!(did(&mut p, |p, s| p.used(1, nudge(0.2), s)), [(user(1), nudge(0.2))]);
    let left = did(&mut p, |p, s| p.disconnected(1, s));
    assert_eq!(left, [(user(1), now(Some(PadKind::SteamDeck)))]);
    assert_eq!(did(&mut p, |p, s| p.disconnected(0, s)), [(user(1), now(None))]);
}
