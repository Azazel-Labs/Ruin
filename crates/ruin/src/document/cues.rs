//! Feedback for what a user's input did, for an app's or game's sounds (and rumble): the cues
//! ([`Document::take_cues`]), the `:nav-blocked` state an arrow with nowhere to go leaves on the focused element,
//! and starting an element's keyframe animations again ([`Document::restart_animations`]).
//!
//! Ruin plays no sound itself. The cues say what happened in the words a sound designer uses (the focus moved,
//! it hit a wall, something was confirmed or changed, a list opened), each once, so the host plays one sound for
//! each and nothing else.

use crate::Change;
use std::collections::VecDeque;

use crate::dom::{ElementState, NodeId, USERS};

use crate::document::{Document, Event, EventKind, Input, Key, KeyOutcome, User};

/// Something a user's input did that a sound answers: see [`Document::take_cues`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cue {
    /// Whose input it was.
    pub user: User,
    /// The element it's about: where the focus went, or stayed; what was confirmed, changed, opened or closed.
    pub node: NodeId,
    /// What happened.
    pub kind: CueKind,
}

/// What a [`Cue`] was.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum CueKind {
    /// The user's focus moved by a key or the gamepad: an arrow, Tab, the d-pad or the stick, held or not. A
    /// click's focus makes none (its [`CueKind::Confirm`] does).
    Move,
    /// An arrow, the d-pad or the stick found nowhere to go `toward`: the focus stays on the element, which
    /// matches `:nav-blocked` ([`KeyOutcome::Blocked`]). One for each hit: a key or a d-pad held against the
    /// wall makes one as it gets there, not one for each repeat.
    Blocked { toward: Key },
    /// A button or link was activated, or Enter submitted a text field: by a click, a key or the gamepad.
    Confirm,
    /// A control's value changed: a checkbox or radio button, a slider, a select's choice. Typing in a text
    /// field makes none.
    Change,
    /// A select's list of options opened.
    Open,
    /// A select's list of options closed, chosen from or not.
    Close,
}

/// How many cues wait for a host that doesn't take them; past it, the oldest go.
const QUEUED: usize = 256;

/// The cues waiting, while they're kept.
#[derive(Debug, Default)]
pub(crate) struct Cues {
    on: bool,
    list: VecDeque<Cue>,
}

/// The element state an arrow blocked that way sets.
fn side(toward: Key) -> Option<ElementState> {
    Some(match toward {
        Key::Up => ElementState::NAV_BLOCKED_UP,
        Key::Right => ElementState::NAV_BLOCKED_RIGHT,
        Key::Down => ElementState::NAV_BLOCKED_DOWN,
        Key::Left => ElementState::NAV_BLOCKED_LEFT,
        _ => return None,
    })
}

impl Document {
    /// Turns cues on or off: while they're on, input (and a held direction's repeats) queue a [`Cue`] for each
    /// thing a sound answers, for [`Document::take_cues`]. Off, nothing is queued and what was is dropped.
    pub fn set_cues(&mut self, on: bool) -> Change {
        if !on {
            self.cues.list.clear();
        }
        Change::set(&mut self.cues.on, on)
    }

    /// Takes the cues queued since the last take, oldest first, for the host to play a sound for each. Unlike
    /// [`Document::events`], they're kept until taken, across updates, as a held direction's repeats come in
    /// with [`Document::set_time`]; one reader takes them. Each is taken as the iterator yields it, so one
    /// `next()` takes one and leaves the rest. Past 256 untaken, the oldest go.
    pub fn take_cues(&mut self) -> impl Iterator<Item = Cue> + '_ {
        std::iter::from_fn(|| self.cues.list.pop_front())
    }

    /// Queues a cue of the app's own, in turn with the page's: a menu of its own opening, say. Nothing while
    /// cues are off.
    pub fn push_cue(&mut self, cue: Cue) {
        if !self.cues.on {
            return;
        }
        if self.cues.list.len() == QUEUED {
            self.cues.list.pop_front();
        }
        self.cues.list.push_back(cue);
    }

    /// Starts element `node`'s keyframe animations (and its `::before`'s and `::after`'s) again from their
    /// beginning, delays and all, at the next update: to shake it again while its style still names the shake.
    /// Returns false, doing nothing, when `node` isn't an element on the page.
    pub fn restart_animations(&mut self, node: NodeId) -> bool {
        if self.tree.element(node).is_none() {
            return false;
        }
        self.tree.touch(node, crate::dom::Touch::Restarted);
        for n in std::iter::once(node).chain(self.tree.generated(node).into_iter().flatten()) {
            if !self.animating.restart.contains(&n) {
                self.animating.restart.push(n);
            }
        }
        true
    }

    /// [`Document::key_down`] for a key that may be a held key's `repeat`: works out `:nav-blocked`, the
    /// blocked event and the cues of what it did.
    pub(crate) fn key_down_from(&mut self, user: User, key: Key, shift: bool, repeat: bool) -> KeyOutcome {
        let mut out = self.key_down_outcome(user, key, shift);
        if out == KeyOutcome::Ignored && key == Key::Escape && self.escape_overlay(user) {
            out = KeyOutcome::Pressed;
        }
        match out {
            KeyOutcome::Blocked { node, toward, .. } => self.nav_hit(user, node, toward, repeat),
            _ => self.set_blocked(user, None),
        }
        self.user_changed(out);
        self.act_on(user, out);
        self.cue_outcome(user, out);
        out
    }

    /// The focus of `user`'s on `node` was blocked `toward`. A repeat against the same wall changes nothing;
    /// a new hit sets `:nav-blocked`, logs [`EventKind::NavBlocked`], queues [`CueKind::Blocked`], and starts
    /// the element's animations again if it was already blocked, so its shake plays once more.
    fn nav_hit(&mut self, user: User, node: NodeId, toward: Key, repeat: bool) {
        let was = self.users[user.index()].blocked;
        if repeat && was == Some((node, toward)) {
            return;
        }
        if was.is_some_and(|(n, _)| n == node) {
            self.restart_animations(node);
        }
        self.set_blocked(user, Some((node, toward)));
        if self.events.enabled() {
            let kind = EventKind::NavBlocked { toward };
            self.emit_event(Event::new(user, node, kind));
        }
        self.push_cue(Cue {
            user,
            node,
            kind: CueKind::Blocked { toward },
        });
    }

    /// Puts `user`'s blocked focus on `blocked` (`None`: off), and the elements' `:nav-blocked` with it.
    pub(crate) fn set_blocked(&mut self, user: User, blocked: Option<(NodeId, Key)>) {
        let was = std::mem::replace(&mut self.users[user.index()].blocked, blocked);
        if was == blocked {
            return;
        }
        for node in [was, blocked].into_iter().flatten().map(|(n, _)| n) {
            for toward in [Key::Up, Key::Right, Key::Down, Key::Left] {
                // On while any user's focus there is blocked that way.
                let on = (1..=USERS).any(|i| {
                    let u = User::new(i).expect("a user");
                    self.users[u.index()].blocked == Some((node, toward))
                });
                if let Some(state) = side(toward) {
                    self.set_state(node, state, on);
                }
            }
        }
    }

    /// Queues the cue a key's, or a click's, outcome makes, if it makes one.
    pub(crate) fn cue_outcome(&mut self, user: User, out: KeyOutcome) {
        if !self.cues.on {
            return;
        }
        let (node, kind) = match out {
            KeyOutcome::Focused(n) => (n, CueKind::Move),
            KeyOutcome::Activated(n) | KeyOutcome::Submitted(n) => (n, CueKind::Confirm),
            KeyOutcome::Edited(n) if !self.is_text_field(n) => (n, CueKind::Change),
            _ => return,
        };
        self.push_cue(Cue { user, node, kind });
    }

    /// The selects open now, while cues are kept: what an input opens or closes is told from them.
    pub(crate) fn cue_selects(&self) -> Option<Vec<NodeId>> {
        self.cues.on.then(|| self.open_selects())
    }

    /// Queues the cues of what an input of `user`'s did that keys don't already cue: a click's outcome, and the
    /// selects it opened or closed (`before` were open before it).
    pub(crate) fn cue_input(&mut self, user: User, input: &Input<'_>, out: KeyOutcome, before: Option<Vec<NodeId>>) {
        let Some(before) = before else { return };
        // Keys, the gamepad's buttons and swipes cue in `key_down_from`; a click's focus is no move.
        if !matches!(
            input,
            Input::Key(_) | Input::Nav { .. } | Input::Pad { .. } | Input::Axis { .. } | Input::Swipe(_)
        ) && !matches!(out, KeyOutcome::Focused(_))
        {
            self.cue_outcome(user, out);
        }
        let after = self.open_selects();
        let closed = before
            .iter()
            .filter(|n| !after.contains(n))
            .map(|&n| (n, CueKind::Close));
        let opened = after
            .iter()
            .filter(|n| !before.contains(n))
            .map(|&n| (n, CueKind::Open));
        let cues: Vec<_> = closed.chain(opened).collect();
        for (node, kind) in cues {
            self.push_cue(Cue { user, node, kind });
        }
    }
}
