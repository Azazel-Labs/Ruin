//! Gamepads on the standard layout. The d-pad and the left stick move the focus (repeating while held: after
//! 0.4 seconds, then every 0.1), South activates (pressing a button while it's held, as Space does), East goes
//! back (closing an on-screen keyboard, leaving a field), the bumpers step through the Tab order, the triggers
//! page, and the right stick scrolls. While a field is edited, West deletes and North types a space, as on a
//! console's keyboard. The rest (Start, Select, Home, the sticks pressed in) are the host's. An element the app
//! defined, focused, has the buttons and sticks first (`Behavior::pad`, `Behavior::stick`).

use super::{PadAxis, PadButton, Response, Stick};
use crate::document::focus::{Key, KeyOutcome, User};
use crate::document::{Document, NodeId};

/// How long a held direction waits before it repeats, and then between repeats.
const FIRST_REPEAT: f64 = 0.4;
const REPEAT: f64 = 0.1;
/// How far the left stick goes before it's a direction, and how far back before it's let go.
const STICK_ON: f32 = 0.5;
const STICK_OFF: f32 = 0.3;
/// The right stick's dead zone, and how fast it scrolls at full tilt, in pixels a second.
const DEAD_ZONE: f32 = 0.15;
const SCROLL_SPEED: f32 = 1600.0;

/// One user's gamepad.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Pad {
    /// The direction held (by the d-pad or the left stick), and when it next repeats.
    held: Option<(Key, f64)>,
    left: (f32, f32),
    /// The direction the left stick is held in.
    stick: Option<Key>,
    right: (f32, f32),
    /// The right stick, past its dead zone, while it scrolls.
    scroll: (f32, f32),
    /// Whether South pressed a button, to activate as it comes up.
    south: bool,
}

impl Pad {
    pub(super) fn moving(&self) -> bool {
        self.held.is_some() || self.scroll != (0.0, 0.0)
    }
}

/// `v` past the dead zone, from 0 to 1.
fn live(v: f32) -> f32 {
    if v.abs() < DEAD_ZONE {
        0.0
    } else {
        v.signum() * (v.abs() - DEAD_ZONE) / (1.0 - DEAD_ZONE)
    }
}

impl Document {
    pub(super) fn pad_button(&mut self, user: User, button: PadButton, down: bool) -> Response {
        let u = user.index();
        let editing = self.editing(user).is_some();
        let dir = match button {
            PadButton::Up => Some(Key::Up),
            PadButton::Down => Some(Key::Down),
            PadButton::Left => Some(Key::Left),
            PadButton::Right => Some(Key::Right),
            _ => None,
        };
        // A direction let go stops repeating, whoever takes it; an up the page took the down of is the page's.
        if !down && let Some(key) = dir {
            let pad = &mut self.input.pads[u];
            if pad.held.is_some_and(|(k, _)| k == key) {
                pad.held = None;
            }
        }
        let pages_own = !down && button == PadButton::South && self.input.pads[u].south;
        if !pages_own && let Some(r) = self.behavior_pad(user, button, down) {
            return r;
        }
        if let Some(key) = dir {
            let pad = &mut self.input.pads[u];
            if down {
                pad.held = Some((key, self.media.time + FIRST_REPEAT));
                return self.nav_key_down(user, key, false, false);
            }
            return Response::IGNORED;
        }
        match button {
            PadButton::South if down => {
                if self
                    .focused(user)
                    .is_some_and(|n| self.is_button(n) || self.is_scroll_control(n))
                {
                    self.input.pads[u].south = true;
                    return self.nav_key_down(user, Key::Space, false, false);
                }
                self.nav_key_down(user, Key::Enter, false, false)
            }
            PadButton::South if std::mem::take(&mut self.input.pads[u].south) => {
                self.nav(user, Key::Space, false, false, false)
            }
            PadButton::East if down => self.nav_key_down(user, Key::Escape, false, false),
            PadButton::West if down && editing => self.nav_key_down(user, Key::Backspace, false, false),
            PadButton::North if down && editing => {
                let field = self.editing(user);
                let edited = self.insert_text(user, " ");
                Response::key(match field {
                    Some(f) if edited => KeyOutcome::Edited(f),
                    Some(f) => KeyOutcome::Caret(f),
                    None => KeyOutcome::Ignored,
                })
            }
            PadButton::LeftBumper | PadButton::RightBumper if down => {
                self.nav_key_down(user, Key::Tab, button == PadButton::LeftBumper, false)
            }
            PadButton::LeftTrigger if down => self.nav_key_down(user, Key::PageUp, false, false),
            PadButton::RightTrigger if down => self.nav_key_down(user, Key::PageDown, false, false),
            _ => Response::IGNORED,
        }
    }

    /// Whether `node` is a `button`, which South presses as Space does.
    fn is_button(&self, node: NodeId) -> bool {
        let button = self.atoms.get("button");
        self.tree.element(node).is_some_and(|e| Some(e.tag) == button)
    }

    pub(super) fn pad_axis(&mut self, user: User, axis: PadAxis, value: f32) -> Response {
        let pad = &mut self.input.pads[user.index()];
        let value = if value.is_finite() { value.clamp(-1.0, 1.0) } else { 0.0 };
        match axis {
            PadAxis::LeftX => pad.left.0 = value,
            PadAxis::LeftY => pad.left.1 = value,
            PadAxis::RightX => pad.right.0 = value,
            PadAxis::RightY => pad.right.1 = value,
        }
        let right = matches!(axis, PadAxis::RightX | PadAxis::RightY);
        let (stick, (x, y)) = if right {
            (Stick::Right, pad.right)
        } else {
            (Stick::Left, pad.left)
        };
        // A focused element the app defined aims with it: it neither moves the focus nor scrolls meanwhile.
        if let Some(r) = self.behavior_stick(user, stick, x, y) {
            let pad = &mut self.input.pads[user.index()];
            if right {
                pad.scroll = (0.0, 0.0);
            } else if let Some(was) = pad.stick.take()
                && pad.held.is_some_and(|(k, _)| k == was)
            {
                pad.held = None;
            }
            return r;
        }
        let pad = &mut self.input.pads[user.index()];
        if right {
            pad.scroll = (live(pad.right.0), live(pad.right.1));
            return Response::IGNORED;
        }
        let (x, y) = pad.left;
        let far = x.abs().max(y.abs());
        let toward = if x.abs() > y.abs() {
            if x < 0.0 { Key::Left } else { Key::Right }
        } else if y < 0.0 {
            Key::Up
        } else {
            Key::Down
        };
        let dir = if far >= STICK_ON {
            Some(toward)
        } else if far >= STICK_OFF {
            pad.stick
        } else {
            None
        };
        if dir == pad.stick {
            return Response::IGNORED;
        }
        let was = std::mem::replace(&mut pad.stick, dir);
        match dir {
            Some(key) => {
                pad.held = Some((key, self.media.time + FIRST_REPEAT));
                self.nav_key_down(user, key, false, false)
            }
            None => {
                if was.is_some() && pad.held.map(|(k, _)| k) == was {
                    pad.held = None;
                }
                Response::IGNORED
            }
        }
    }

    /// `key` of `user`'s going down from a gamepad or a screen reader: what the keyboard's does, logged for the
    /// focused element as the keyboard's is.
    pub(crate) fn nav_key_down(&mut self, user: User, key: Key, shift: bool, repeat: bool) -> Response {
        self.show_focus(user);
        if self.events.enabled()
            && let Some(node) = self.focused(user)
        {
            let kind = crate::document::EventKind::Key { key, shift };
            self.emit_event(crate::document::Event::new(user, node, kind));
        }
        self.nav(user, key, true, shift, repeat)
    }

    /// Repeats held directions that are due by `now`, and scrolls by the right sticks for `dt` seconds.
    pub(super) fn advance_pads(&mut self, now: f64, dt: f32) {
        for u in 0..self.input.pads.len() {
            let Some(user) = User::new(u as u8 + 1) else { continue };
            let pad = self.input.pads[u];
            if let Some((key, next)) = pad.held
                && now >= next
            {
                self.input.pads[u].held = Some((key, now + REPEAT));
                // What a repeat does is the next frame's, as it comes in with the clock.
                self.events.carry = true;
                let r = self.nav_key_down(user, key, false, true);
                self.tell_step(user, r.outcome);
                self.events.carry = false;
            }
            if pad.scroll != (0.0, 0.0) {
                let speed = |v: f32| v.signum() * v * v * SCROLL_SPEED * dt;
                let delta = (speed(pad.scroll.0), speed(pad.scroll.1));
                let rest = self.scroll_focused(user, delta);
                self.leave_unscrolled(rest);
            }
        }
    }

    /// Tells event triggers and the log what a step of `user`'s did that no [`Document::input`] answers for (one taken
    /// with the clock, or before the last of an input's): the focus moved on, or a slider stepped on.
    pub(super) fn tell_step(&mut self, user: User, out: KeyOutcome) {
        let (node, kind) = match out {
            KeyOutcome::Focused(node) => (node, crate::document::EventKind::Focused),
            KeyOutcome::Edited(node) => {
                self.trigger_edit(user, node);
                (node, crate::document::EventKind::Edited)
            }
            _ => return,
        };
        if self.events.enabled() {
            self.emit_event(crate::document::Event::new(user, node, kind));
        }
    }

    /// Scrolls what `user` has focused, or points at, by `delta`; returns what's left for the host's view of the page.
    pub(super) fn scroll_focused(&mut self, user: User, delta: (f32, f32)) -> (f32, f32) {
        let from = self.focused(user).or(self.hovered(user));
        match self.scroller_from(from, delta) {
            (Some(n), reach) => {
                let rest = self.scroll_taking(n, reach, true);
                self.past_scrollers(n, rest)
            }
            (None, reach) => reach,
        }
    }

    /// Leaves `rest` of a scroll with the clock for [`Document::take_unscrolled`].
    pub(super) fn leave_unscrolled(&mut self, rest: (f32, f32)) {
        let page = &mut self.input.pointers.unscrolled;
        page.0 += rest.0;
        page.1 += rest.1;
    }
}
