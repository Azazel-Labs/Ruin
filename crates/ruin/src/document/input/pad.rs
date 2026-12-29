//! Gamepads on the standard layout. The d-pad and the left stick move the focus (repeating while held, as
//! the player's `InputTimes` say), South activates (pressing a button while it's held, as Space does), East goes
//! back (closing an on-screen keyboard, leaving a field), the bumpers step through the Tab order, the triggers
//! page, and the right stick scrolls. While a field is edited, West deletes and North types a space, as on a
//! console's keyboard. The rest (Start, Select, Home, the sticks pressed in) are the host's. An element the app
//! defined, focused, has the buttons and sticks first (`Behavior::pad`, `Behavior::stick`).

use super::{PadAxis, PadButton, Response, Stick};
use crate::Change;
use crate::document::focus::{Key, KeyOutcome, User};
use crate::document::{Document, NodeId};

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
            if down {
                self.hold_direction(user, key);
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
                self.hold_direction(user, key);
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
        if self.events.enabled()
            && let Some(node) = self.focused(user)
        {
            let kind = crate::document::EventKind::Key { key, shift };
            self.emit_event(crate::document::Event::new(user, node, kind));
        }
        self.nav(user, key, true, shift, repeat)
    }

    /// `key` of `user`'s going down as the clock moves on, with no input: a held direction's repeat, or a step of a
    /// scan. What it does is the next frame's.
    pub(super) fn nav_by_clock(&mut self, user: User, key: Key) -> KeyOutcome {
        self.events.carry = true;
        let out = self.nav_key_down(user, key, false, true).outcome;
        if let KeyOutcome::Edited(node) = out {
            self.trigger_edit(user, node);
        }
        self.events.carry = false;
        self.log_by_clock(user, out);
        out
    }

    /// Logs what `user`'s input did as the clock moved on, for the next frame: the focus went on, or a slider did.
    pub(super) fn log_by_clock(&mut self, user: User, out: KeyOutcome) {
        let did = match out {
            KeyOutcome::Focused(node) => Some((node, crate::document::EventKind::Focused)),
            KeyOutcome::Edited(node) => Some((node, crate::document::EventKind::Edited)),
            _ => None,
        };
        if let Some((node, kind)) = did
            && self.events.enabled()
        {
            self.events.carry = true;
            self.emit_event(crate::document::Event::new(user, node, kind));
            self.events.carry = false;
        }
    }

    /// `key`, a direction, is held from now: it repeats when `user`'s directions do.
    fn hold_direction(&mut self, user: User, key: Key) {
        let repeats = self.input.times[user.index()].repeats();
        self.input.pads[user.index()].held = repeats.map(|(first, _)| (key, self.media.time + first));
    }

    /// The direction `user` holds repeats no more.
    pub(super) fn stop_repeating(&mut self, user: User) {
        self.input.pads[user.index()].held = None;
    }

    /// Has `user`'s gamepad button `button` do what `does` does on the page: a player who can't reach the shoulder
    /// buttons moves through the page with the face buttons, say, and one with a single switch presses with whichever
    /// button that is. Set a button to itself to undo it. Two buttons may do the same, and what no button does any
    /// longer can't be done with the pad: give the button that lost its place the other's.
    ///
    /// The pictures of buttons on the page follow: `<img src="pad:south">` shows the button that does what South does.
    /// It's for the page alone. The host sends the buttons as they are, and has its own say in what they do in its game.
    ///
    /// ```
    /// use ruin::document::{Document, PadButton, User};
    /// let mut doc = Document::from_html("menu.html", "<button>Play</button>");
    /// // Confirm and back, the other way round.
    /// doc.set_pad_button(User::FIRST, PadButton::East, PadButton::South);
    /// doc.set_pad_button(User::FIRST, PadButton::South, PadButton::East);
    /// assert_eq!(doc.pad_button_does(User::FIRST, PadButton::East), PadButton::South);
    /// ```
    pub fn set_pad_button(&mut self, user: User, button: PadButton, does: PadButton) -> Change {
        let u = user.index();
        if self.pad_button_does(user, button) == does {
            return Change::Unchanged;
        }
        self.input.buttons[u][button as usize] = (does != button).then_some(does);
        // One that's down has nothing to let go any more.
        self.input.pads[u] = Pad::default();
        self.release_space(user);
        self.pads_changed();
        Change::Changed
    }

    /// What `user`'s gamepad button `button` does on the page: itself, unless [`Document::set_pad_button`] changed it.
    pub fn pad_button_does(&self, user: User, button: PadButton) -> PadButton {
        self.input.buttons[user.index()][button as usize].unwrap_or(button)
    }

    /// The button that does what `does` does for `user`: itself when it still does, else the first that does.
    /// `does` when none does.
    pub(crate) fn pad_button_for(&self, user: User, does: PadButton) -> PadButton {
        let mut all = std::iter::once(does).chain(PadButton::ALL);
        all.find(|&b| self.pad_button_does(user, b) == does).unwrap_or(does)
    }

    /// Repeats held directions that are due by `now`, and scrolls by the right sticks for `dt` seconds.
    pub(super) fn advance_pads(&mut self, now: f64, dt: f32) {
        for u in 0..self.input.pads.len() {
            let Some(user) = User::new(u as u8 + 1) else { continue };
            let pad = self.input.pads[u];
            if let Some((key, next)) = pad.held
                && now >= next
            {
                let next = self.input.times[u].repeats();
                self.input.pads[u].held = next.map(|(_, every)| (key, now + every));
                self.nav_by_clock(user, key);
            }
            if pad.scroll != (0.0, 0.0) {
                let speed = |v: f32| v.signum() * v * v * SCROLL_SPEED * dt;
                let delta = (speed(pad.scroll.0), speed(pad.scroll.1));
                let from = self.focused(user).or(self.hovered(user));
                let rest = match self.scroller_from(from, delta) {
                    (Some(n), reach) => {
                        let rest = self.scroll_taking(n, reach, true);
                        self.past_scrollers(n, rest)
                    }
                    (None, reach) => reach,
                };
                let page = &mut self.input.pointers.unscrolled;
                page.0 += rest.0;
                page.1 += rest.1;
            }
        }
    }
}
