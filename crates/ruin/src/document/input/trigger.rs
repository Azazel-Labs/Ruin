//! What input did, as Animation Triggers' event functions name it (`event-trigger: --t click()`): kept for the next
//! update, which plays the animations that wait for it. Costs nothing on a page that declares no event trigger.
//!
//! As the draft has it, an event is the element's it happened to, not those around it: the deepest one under the
//! pointer. A click is also its button's or link's, whatever in it was clicked.

use super::{Button, Input, Key, KeyOutcome};
use crate::document::{Document, User};
use crate::dom::{NodeId, USERS};
use crate::style::animation::TriggerEvent;

/// Where a user's pointer and focus are.
#[derive(Clone, Copy, Debug, Default)]
struct Place {
    hovered: Option<NodeId>,
    focused: Option<NodeId>,
    /// The text field they changed and have yet to leave.
    edited: Option<NodeId>,
}

/// Each user's place as event triggers last heard of it: `None` before there were any.
#[derive(Debug, Default)]
pub(super) struct Seen([Option<Place>; USERS as usize]);

/// What a user was at before an input, on a page with event triggers.
pub(super) struct Before {
    hovered: Option<NodeId>,
    pressed: Option<NodeId>,
}

impl Document {
    /// What `user` is at, for [`Document::after_triggers`]; `None` when no trigger would hear of it.
    pub(super) fn before_triggers(&mut self, user: User) -> Option<Before> {
        if !self.animating.event_triggers.listens() {
            return None;
        }
        self.note_place(user);
        Some(Before {
            hovered: self.hovered(user),
            pressed: self.users[user.index()].press_target,
        })
    }

    /// Tells event triggers what `input` did, `outcome` being what came of it.
    pub(super) fn after_triggers(
        &mut self,
        user: User,
        before: Option<Before>,
        input: &Input<'_>,
        outcome: KeyOutcome,
    ) {
        use TriggerEvent as E;
        let Some(before) = before else {
            return;
        };
        let at = self.hovered(user).or(before.hovered);
        // A pointer is over an element before it presses it, and off it only once it lets it go.
        if let Input::PointerUp { button, .. } = input {
            self.trigger_event(before.hovered, E::PointerUp);
            if *button == Button::Primary {
                let clicked = self.clicked(before.pressed, before.hovered);
                let twice = self.input.pointers.clicked_twice(user);
                self.trigger_click(clicked, outcome, twice);
            }
        } else if let KeyOutcome::Activated(_) = outcome {
            self.trigger_click(None, outcome, false);
        }
        self.note_place(user);
        if let Input::PointerDown { .. } = input {
            self.trigger_event(at, E::PointerDown);
        }
        if let Some(key) = pressed_key(input) {
            let to = self.focused(user).or_else(|| self.unfocused_target());
            self.trigger_event(to, E::KeyPress([key.into()].into()));
        }
        match outcome {
            KeyOutcome::Edited(n) => self.trigger_edit(user, n),
            KeyOutcome::Submitted(_) => self.trigger_change(user),
            _ => {}
        }
    }

    /// Tells event triggers that `user` changed the control `n`: by an input, or by a direction held on it.
    pub(super) fn trigger_edit(&mut self, user: User, n: NodeId) {
        if !self.animating.event_triggers.listens() {
            return;
        }
        self.trigger_event(Some(n), TriggerEvent::Input);
        if self.is_text_field(n) {
            if let Some(place) = &mut self.input.triggers.0[user.index()] {
                place.edited = Some(n);
            }
        } else {
            self.trigger_event(Some(n), TriggerEvent::Change);
        }
    }

    /// Tells event triggers where users' pointers and focus went since they last heard, by input or by the app.
    pub(crate) fn note_places(&mut self) {
        if self.animating.event_triggers.listens() {
            for user in User::ALL {
                self.note_place(user);
            }
        }
    }

    /// Where users are as a page gets its first event triggers, which they hear nothing of.
    pub(crate) fn settle_places(&mut self) {
        if self.animating.event_triggers.listens() {
            for user in User::ALL {
                if self.input.triggers.0[user.index()].is_none() {
                    self.note_place(user);
                }
            }
        }
    }

    fn note_place(&mut self, user: User) {
        let seen = self.input.triggers.0[user.index()];
        let (hovered, focused) = (self.hovered(user), self.focused(user));
        let was = seen.unwrap_or(Place {
            hovered,
            focused,
            edited: None,
        });
        if was.focused != focused {
            // Leaving a field takes what was typed.
            self.trigger_change(user);
        }
        let edited = self.input.triggers.0[user.index()].and_then(|p| p.edited);
        self.input.triggers.0[user.index()] = Some(Place {
            hovered,
            focused,
            edited,
        });
        if was.hovered != hovered {
            let chain = |n: Option<NodeId>| -> Vec<NodeId> {
                n.filter(|&n| self.tree.get(n).is_some())
                    .map(|n| std::iter::once(n).chain(self.tree.ancestors(n)).collect())
                    .unwrap_or_default()
            };
            let (from, to) = (chain(was.hovered), chain(hovered));
            for &n in from.iter().filter(|n| !to.contains(n)) {
                self.trigger_event(Some(n), TriggerEvent::PointerLeave);
            }
            for &n in to.iter().rev().filter(|n| !from.contains(n)) {
                self.trigger_event(Some(n), TriggerEvent::PointerEnter);
            }
        }
        if was.focused != focused {
            self.trigger_event(was.focused, TriggerEvent::FocusOut);
            self.trigger_event(focused, TriggerEvent::FocusIn);
        }
    }

    /// A `change()` of the text field `user` edited, if they did.
    fn trigger_change(&mut self, user: User) {
        let edited = self.input.triggers.0[user.index()]
            .as_mut()
            .and_then(|p| p.edited.take());
        self.trigger_event(edited, TriggerEvent::Change);
    }

    fn trigger_event(&mut self, node: Option<NodeId>, event: TriggerEvent) {
        if let Some(node) = node {
            self.animating.event_triggers.happened(node, event);
        }
    }

    /// The element clicked by a press on `down` let go on `up`: the nearest around both.
    pub(super) fn clicked(&self, down: Option<NodeId>, up: Option<NodeId>) -> Option<NodeId> {
        let (down, up) = (down?, up?);
        self.tree.get(down)?;
        std::iter::once(down)
            .chain(self.tree.ancestors(down))
            .find(|&n| self.tree.is_inside(up, n))
    }

    /// A click on `node`, and on the control it activated.
    fn trigger_click(&mut self, node: Option<NodeId>, outcome: KeyOutcome, twice: bool) {
        let control = match outcome {
            KeyOutcome::Activated(n) => (node != Some(n)).then_some(n),
            _ => None,
        };
        for n in [node, control].into_iter().flatten() {
            self.trigger_event(Some(n), TriggerEvent::Click);
            if twice {
                self.trigger_event(Some(n), TriggerEvent::DoubleClick);
            }
        }
    }

    /// What keys go to with nothing focused: the body, or the root element of a page without one.
    pub(super) fn unfocused_target(&self) -> Option<NodeId> {
        self.body().or_else(|| {
            self.tree
                .children(self.tree.root())
                .find(|&n| self.tree.element(n).is_some())
        })
    }
}

/// The key `input` presses, as a browser's `keypress` event has it: one that types something, or Enter.
fn pressed_key<'a>(input: &Input<'a>) -> Option<&'a str> {
    match *input {
        Input::Key(k) if k.down && !k.mods.ctrl && !k.mods.alt && !k.mods.meta => {
            let one = k.key.chars().nth(1).is_none() && !k.key.is_empty();
            (one || k.key == "Enter").then_some(k.key)
        }
        Input::Nav { key, down: true, .. } => match key {
            Key::Enter => Some("Enter"),
            Key::Space => Some(" "),
            _ => None,
        },
        _ => None,
    }
}
