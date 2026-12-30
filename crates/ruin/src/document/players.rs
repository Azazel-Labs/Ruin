//! UI that belongs to one player: the `player` attribute, and what another player's input may do there.

use crate::Change;
use crate::dom::{NodeId, USERS};

use super::{Document, Input, Pointer, Response, User};

/// What one player's mouse, touch and keyboard may do in UI that belongs to another player (an element with a
/// `player` attribute, and everything in it): see [`Document::set_player_input`]. Gamepads always play as their
/// own player.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PlayerInput {
    /// Anyone's input works anywhere, as the user the host sends it as.
    #[default]
    Shared,
    /// Pressing into another player's UI (a click or a touch) makes that input act as that player from then on:
    /// their hover, press, focus, typing and on-screen keyboard, until it presses into a third player's UI. For
    /// trying every player of a split-screen game from one mouse and keyboard, as in an editor's play mode. The
    /// keyboard's focus stays in its player's UI and in what belongs to no one.
    Follow,
    /// Each player's UI takes only that player's input: another player's pointer doesn't hover or press it, and
    /// their keys don't move the focus into it. For a split-screen game as shipped.
    Owner,
}

/// The players' UI and who each user's input acts as.
#[derive(Debug, Default)]
pub(crate) struct Players {
    mode: PlayerInput,
    /// Whom each user's input acts as, when not themselves ([`PlayerInput::Follow`]).
    acting: [Option<User>; USERS as usize],
}

/// What [`Document::route_player`] made of an input.
pub(crate) enum Routed {
    /// Take it as this user's.
    As(User),
    /// Drop it: it reached into UI another player owns ([`PlayerInput::Owner`]). The response says so.
    Refused(Response),
}

impl Document {
    /// Chooses what one player's mouse, touch and keyboard may do in another player's UI: an element with a
    /// `player` attribute (`player="2"`), and everything in it. [`PlayerInput::Shared`], the default, lets anyone's
    /// input work anywhere; [`PlayerInput::Follow`] makes input act as the player whose UI it presses into;
    /// [`PlayerInput::Owner`] keeps each player's UI to that player's input.
    pub fn set_player_input(&mut self, mode: PlayerInput) -> Change {
        Change::set(&mut self.input.players.mode, mode)
    }

    /// What one player's input may do in another player's UI: see [`Document::set_player_input`].
    pub fn player_input(&self) -> PlayerInput {
        self.input.players.mode
    }

    /// Whom `user`'s mouse, touch and keyboard act as: themselves, the player a host chose
    /// ([`Document::set_acting_as`]), or (with [`PlayerInput::Follow`]) the player whose UI they last pressed
    /// into. A host that shows who's playing shows this.
    pub fn acting_as(&self, user: User) -> User {
        self.input.players.acting[user.index()].unwrap_or(user)
    }

    /// Makes `user`'s mouse, touch and keyboard act as `player`'s from now on, as an editor's menu of players
    /// does: what `user` acted as before lets go of what the pointer hovered and pressed. Their gamepad still
    /// plays as `user`.
    pub fn set_acting_as(&mut self, user: User, player: User) -> Change {
        let before = self.acting_as(user);
        if before != player {
            self.dispatch(before, Input::PointerLeave(Pointer::mouse(-1.0, -1.0)));
        }
        self.input.players.acting[user.index()] = (player != user).then_some(player);
        Change::when(before != player)
    }

    /// The player `node` belongs to: the nearest `player` attribute at or above it, from 1 to 8. `None` for UI
    /// that belongs to no one, which every player's input may use.
    pub fn player_of(&self, node: NodeId) -> Option<User> {
        let name = self.atoms.get("player")?;
        let mut at = Some(node);
        while let Some(n) = at {
            if let Some(value) = self.tree.element(n).and_then(|e| e.attr(name)) {
                return value.value.trim().parse().ok().and_then(User::new);
            }
            at = self.tree.node(n).parent();
        }
        None
    }

    /// Whether `user`'s input may reach `node`, as far as players go: it belongs to them or to no one, or
    /// players share their UI ([`PlayerInput::Shared`]).
    pub(crate) fn player_may_reach(&self, user: User, node: NodeId) -> bool {
        self.input.players.mode == PlayerInput::Shared || self.player_of(node).is_none_or(|p| p == user)
    }

    /// Whom `user`'s `input` is taken as, following a press into another player's UI
    /// ([`PlayerInput::Follow`]), or refusing what reaches into one ([`PlayerInput::Owner`]).
    pub(crate) fn route_player(&mut self, user: User, input: &Input<'_>) -> Routed {
        // A gamepad, or a remote, plays as its own player.
        if matches!(input, Input::Pad { .. } | Input::Axis { .. } | Input::Swipe(_)) {
            return Routed::As(user);
        }
        let mode = self.input.players.mode;
        let acting = self.acting_as(user);
        if mode == PlayerInput::Shared {
            return Routed::As(acting);
        }
        let pointer = match *input {
            Input::PointerDown { pointer, .. } | Input::PointerMove(pointer) => pointer,
            _ => return Routed::As(acting),
        };
        let hit = match self.input.aiming {
            Some(aim) => aim.node,
            None => self.hit_test(pointer.x, pointer.y),
        };
        let owner = hit.and_then(|n| self.player_of(n));
        let Some(owner) = owner.filter(|&o| o != acting) else {
            return Routed::As(acting);
        };
        match (mode, input) {
            (PlayerInput::Follow, Input::PointerDown { .. }) => {
                // The player this input acted as lets go of what they hovered, as when the pointer leaves.
                self.dispatch(acting, Input::PointerLeave(pointer));
                self.input.players.acting[user.index()] = (owner != user).then_some(owner);
                Routed::As(owner)
            }
            (PlayerInput::Follow, _) => Routed::As(acting),
            // Over another player's UI, the pointer is gone from this player's.
            (_, Input::PointerMove(_)) => Routed::Refused(self.dispatch(acting, Input::PointerLeave(pointer))),
            _ => Routed::Refused(Response::IGNORED),
        }
    }
}
