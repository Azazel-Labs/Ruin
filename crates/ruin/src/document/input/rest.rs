//! Pressing without a button: a pointer that rests on a control for [`InputTimes::rest`] presses it, for eyes or a head
//! that move the pointer, and for hands that can move a mouse but not press it.
//!
//! [`InputTimes::rest`]: super::InputTimes::rest

use super::{Button, Input, Pointer, PointerKind};
use crate::document::focus::User;
use crate::document::{Document, NodeId};
use crate::layout::Rect;

/// What one player's pointer rests on.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Rest {
    on: Option<NodeId>,
    /// When it presses; `None` until the clock's next step, which the wait is counted from.
    due: Option<f64>,
    /// Where the control lay that it pressed last: it presses nothing until the pointer has moved out of there.
    pressed: Option<Rect>,
}

impl Document {
    /// Starts counting anew for `user`.
    pub(super) fn start_rest(&mut self, user: User) {
        self.input.rests[user.index()] = Rest::default();
    }

    /// Counts from now on when `input` moved `user`'s pointer onto a control. What comes to lie under a pointer that
    /// doesn't move isn't pressed: a dialog may open right there.
    pub(super) fn note_rest(&mut self, user: User, input: &Input<'_>) {
        let u = user.index();
        if self.input.times[u].rest <= 0.0 {
            return;
        }
        match input {
            Input::PointerMove(p) if p.kind != PointerKind::Touch => {
                let rest = &mut self.input.rests[u];
                if rest.pressed.is_some_and(|r| r.contains(p.x, p.y)) {
                    return;
                }
                rest.pressed = None;
                let on = self.hovered_control(user).filter(|_| !self.users[u].button_down);
                if on != self.input.rests[u].on {
                    let rest = &mut self.input.rests[u];
                    (rest.on, rest.due) = (on, None);
                    if on.is_some() {
                        self.wake_at(self.media.time);
                    }
                }
            }
            // A press of the player's own is the one they wanted.
            Input::PointerDown { pointer, .. } => {
                let at = self.hovered_control(user).and_then(|n| self.drawn_rect(n));
                self.input.rests[u] = Rest {
                    pressed: at.filter(|_| pointer.kind != PointerKind::Touch),
                    ..Rest::default()
                };
            }
            Input::PointerLeave(_) | Input::PointerCancel(_) | Input::Blur => self.input.rests[u] = Rest::default(),
            _ => {}
        }
    }

    /// Presses what pointers have rested on for long enough by `now`.
    pub(super) fn advance_rests(&mut self, now: f64) {
        for user in User::ALL {
            let u = user.index();
            let wait = self.input.times[u].rest;
            let Some(on) = self.input.rests[u].on.filter(|_| wait > 0.0) else {
                continue;
            };
            // The page moved on under it.
            if self.hovered_control(user) != Some(on) {
                self.input.rests[u].on = None;
                continue;
            }
            // (No later than a whole wait from now, when the clock has gone back.)
            let due = self.input.rests[u].due.unwrap_or(f64::INFINITY).min(now + wait);
            self.input.rests[u].due = Some(due);
            if now < due {
                self.wake_at(due);
                continue;
            }
            let hovers = |(p, down): &(Pointer, bool)| p.kind != PointerKind::Touch && !down;
            let Some((mut pointer, _)) = self.pointers(user).find(hovers) else {
                self.start_rest(user);
                continue;
            };
            pointer.time = now;
            self.input.rests[u] = Rest {
                pressed: self.drawn_rect(on),
                ..Rest::default()
            };
            let button = Button::Primary;
            // What it does is the next frame's, as it comes in with the clock.
            self.events.carry = true;
            for input in [
                Input::PointerDown { pointer, button },
                Input::PointerUp { pointer, button },
            ] {
                self.input.aiming = self.users[u].aim;
                self.input_as(user, input);
            }
            self.events.carry = false;
        }
    }
}

#[cfg(test)]
mod tests;
