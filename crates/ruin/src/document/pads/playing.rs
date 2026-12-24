//! Which gamepad a player has, and whether they play with it or with the keyboard and mouse.

use super::PadKind;
use crate::document::{Document, Input, PointerKind, User};

/// How far a mouse goes before it's in use, in pixels: a pad's rumble can shake the desk it's on.
const MOUSE_MOVED: f32 = 8.0;
/// How far a stick goes before its pad is in use: a worn one never rests at 0.
const STICK_MOVED: f32 = 0.5;

/// What a player plays with: a gamepad, or the keyboard and mouse, whichever they used last.
///
/// A document keeps one for each player, by the input it gets. A host whose pages don't all get the player's input (a
/// HUD whose game has the pad, several pages on a screen) keeps one of its own instead, tells it of all the input
/// ([`PlayingWith::take`]), and gives it to every page ([`Document::set_playing`]).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PlayingWith {
    /// The pad they have, as the host says.
    pad: Option<PadKind>,
    /// What they used last; before that, the pad if they have one.
    last: Option<Used>,
    /// Where the mouse was when first seen since the pad was last used.
    mouse: Option<(f32, f32)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Used {
    Pad,
    Keys,
}

impl PlayingWith {
    /// The pad they have, plugged in or in their hands; `None` for none.
    pub fn pad(&self) -> Option<PadKind> {
        self.pad
    }

    /// They have another pad than before, or none.
    pub fn set_pad(&mut self, pad: Option<PadKind>) {
        self.pad = pad;
        if pad.is_none() {
            self.last = None;
        }
    }

    /// They used the pad they have.
    pub fn use_pad(&mut self) {
        (self.last, self.mouse) = (Some(Used::Pad), None);
    }

    /// They used the keyboard or mouse.
    pub fn use_keys(&mut self) {
        self.last = Some(Used::Keys);
    }

    /// The gamepad they play with, or `None` for the keyboard and mouse: see [`Document::playing_with`].
    pub fn with(&self) -> Option<PadKind> {
        match self.last {
            Some(Used::Pad) => Some(self.pad.unwrap_or_default()),
            Some(Used::Keys) => None,
            None => self.pad,
        }
    }

    /// Takes in what `input` says of what's in the player's hands.
    pub fn take(&mut self, input: &Input<'_>) {
        // A Steam Deck's trackpads and screen move the mouse: it's still a Deck in their hands.
        let deck = self.pad == Some(PadKind::SteamDeck);
        match input {
            Input::Pad { down: true, .. } => self.use_pad(),
            Input::Axis { value, .. } if value.abs() >= STICK_MOVED => self.use_pad(),
            Input::Key(k) if k.down => self.use_keys(),
            Input::PointerDown { pointer, .. } if pointer.kind == PointerKind::Mouse && !deck => self.use_keys(),
            Input::Wheel { .. } if !deck => self.use_keys(),
            Input::PointerMove(p) if p.kind == PointerKind::Mouse && !deck => {
                let (x, y) = *self.mouse.get_or_insert((p.x, p.y));
                if (p.x - x).hypot(p.y - y) > MOUSE_MOVED {
                    self.use_keys();
                }
            }
            _ => {}
        }
    }
}

impl Document {
    /// Says which gamepad `user` has, for a host that reads gamepads: when one is plugged in, picked up or, with
    /// `None`, unplugged. The pictures of its buttons on the page (`<img src="pad:south">`) are that kind's while they
    /// play with it: see [`Document::playing_with`]. [`PadKind::identify`] tells the kind from what the system says of
    /// it.
    pub fn set_pad(&mut self, user: User, pad: Option<PadKind>) {
        let mut playing = self.playing(user);
        playing.set_pad(pad);
        self.set_playing(user, playing);
    }

    /// The gamepad `user` plays with, or `None` when it's the keyboard and mouse: whichever they used last, by the
    /// input the host sends ([`Document::input`]). One plugged in and not used yet is played with; one never named by
    /// [`Document::set_pad`] is [`PadKind::Generic`]. A key pressed, or the mouse clicked or moved, means the keyboard
    /// and mouse, but for a Steam Deck's trackpads, which are its mouse. Touch changes nothing.
    pub fn playing_with(&self, user: User) -> Option<PadKind> {
        self.input.playing[user.index()].with()
    }

    /// What `user` plays with, by the input the document got.
    pub fn playing(&self, user: User) -> PlayingWith {
        self.input.playing[user.index()]
    }

    /// Says what `user` plays with, for a host that knows of more input than it sends this page: see [`PlayingWith`].
    pub fn set_playing(&mut self, user: User, playing: PlayingWith) {
        let before = std::mem::replace(&mut self.input.playing[user.index()], playing);
        if playing.with() != before.with() {
            self.pads_changed();
        }
    }

    /// Takes in what `input` says `user` plays with.
    pub(crate) fn track_playing(&mut self, user: User, input: &Input<'_>) {
        let mut playing = self.playing(user);
        playing.take(input);
        self.set_playing(user, playing);
    }

    /// What the players play with, from the page this one replaces.
    pub(crate) fn keep_playing_from(&mut self, old: &Document) {
        self.input.playing = old.input.playing;
        self.pads_changed();
    }

    /// Shows the buttons' pictures of what's played with now.
    pub(crate) fn pads_changed(&mut self) {
        if self.shows_pads() {
            self.find_shown();
        }
    }
}

#[cfg(test)]
mod tests {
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
}
