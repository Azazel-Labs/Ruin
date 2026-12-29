//! Playing with one switch: the focus goes from control to control by itself ([`InputTimes::scan`]), and one button, key
//! or switch presses the control it's on.
//!
//! [`InputTimes::scan`]: super::InputTimes::scan

use super::{Input, Response, keys};
use crate::document::access::Role;
use crate::document::controls::Kind;
use crate::document::focus::{FocusFrom, Key, KeyOutcome, User};
use crate::document::{Document, NodeId, NodeKind, PadButton};
use crate::hash::FastMap;

/// How many times the focus goes around with no press before it stops, until the next one: a player who has put the
/// switch down isn't read the menu for ever.
const LAPS: u32 = 3;

/// Where one player's scan is.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Scan {
    /// When it goes on; `None` from a press or a move until the clock's next step, which the wait is counted from.
    next: Option<f64>,
    /// What had the focus when it was last looked at: when something else moved it, the wait starts again.
    at: Option<NodeId>,
    /// How many times it has been around with no press.
    laps: u32,
    /// Whether it has stopped, until a press.
    paused: bool,
    /// The slider or list box whose value it steps through, instead of going on to the next control.
    adjusting: Option<NodeId>,
    /// What's held down now: its repeats do nothing, and nor does its end.
    pressing: Option<Switch>,
    /// Whether there was nothing to go to.
    nothing: bool,
}

/// What presses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Switch {
    Key(Key),
    South,
}

/// The switch `input` presses or lets go, and whether it goes down.
fn switch(input: &Input<'_>) -> Option<(Switch, bool)> {
    let (key, down) = match *input {
        Input::Key(k) => (keys::action(k.key, k.code, k.mods)?.0, k.down),
        Input::Nav { key, down, .. } => (key, down),
        Input::Pad {
            button: PadButton::South,
            down,
        } => return Some((Switch::South, down)),
        _ => return None,
    };
    matches!(key, Key::Space | Key::Enter).then_some((Switch::Key(key), down))
}

impl Document {
    /// Starts `user`'s scan again from where their focus is, or stops it when it's off.
    pub(super) fn start_scan(&mut self, user: User) {
        let u = user.index();
        self.input.scans[u] = Scan {
            at: self.focused(user),
            ..Scan::default()
        };
        if self.input.times[u].scan > 0.0 {
            self.wake_at(self.media.time);
        }
    }

    /// The page was laid out: a scan that had nothing to go to looks again.
    pub(crate) fn scan_laid_out(&mut self) {
        for user in User::ALL {
            if self.input.scans[user.index()].nothing && self.scan_next(user, None).is_some() {
                self.start_scan(user);
            }
        }
    }

    /// What `input` does for a player who scans, when it's their switch: `None` when it isn't, or when it's the page's or
    /// the game's as ever.
    pub(super) fn scan_press(&mut self, user: User, input: Input<'_>) -> Option<Response> {
        let u = user.index();
        if self.input.times[u].scan <= 0.0 {
            return None;
        }
        if matches!(input, Input::Blur) {
            self.start_scan(user);
            return None;
        }
        let (switch, down) = switch(&input)?;
        let taken = Response::taken(KeyOutcome::Pressed);
        if self.input.scans[u].pressing == Some(switch) {
            if !down {
                self.input.scans[u].pressing = None;
                self.wake_at(self.media.time);
            }
            return Some(taken);
        }
        if !down {
            return None;
        }
        // Space types in a field, and Enter sends its form.
        let on = self.focused(user).filter(|_| self.editing(user).is_none());
        let was = self.input.scans[u];
        let resumes = was.paused && !was.nothing;
        let scan = &mut self.input.scans[u];
        (scan.next, scan.laps, scan.paused) = (None, 0, false);
        self.wake_at(self.media.time);
        if resumes {
            self.input.scans[u].pressing = Some(switch);
            return Some(taken);
        }
        // What nothing on the page takes is the game's, and a control of the app's own knows what its keys do.
        let on = on.filter(|&n| self.behavior_of(n).is_none())?;
        self.input.scans[u].pressing = Some(switch);
        if self.steps_values(on) {
            let scan = &mut self.input.scans[u];
            scan.adjusting = if was.adjusting == Some(on) { None } else { Some(on) };
            return Some(taken);
        }
        let nav = |key, down| Input::Nav {
            key,
            down,
            shift: false,
        };
        let button = self.tag_name(on) == Some("button") || self.is_check(on) || self.is_scroll_control(on);
        let r = if button {
            self.input_as(user, nav(Key::Space, true));
            self.input_as(user, nav(Key::Space, false))
        } else {
            let r = self.input_as(user, nav(Key::Enter, true));
            self.input_as(user, nav(Key::Enter, false));
            r
        };
        Some(Response { taken: true, ..r })
    }

    /// Whether `node` has values the scan steps through once it's pressed: a slider or a list box.
    fn steps_values(&self, node: NodeId) -> bool {
        self.control_kind(node) == Some(Kind::Range) || self.select_shape(node).is_some_and(|(list, _)| list)
    }

    /// Goes on with every scan that's due by `now`.
    pub(super) fn advance_scans(&mut self, now: f64) {
        for user in User::ALL {
            let u = user.index();
            let every = self.input.times[u].scan;
            if every <= 0.0 {
                continue;
            }
            let focused = self.focused(user);
            let scan = &mut self.input.scans[u];
            if scan.at != focused {
                *scan = Scan {
                    at: focused,
                    pressing: scan.pressing,
                    ..Scan::default()
                };
            }
            if scan.paused || scan.nothing || scan.pressing.is_some() {
                continue;
            }
            // (No later than a whole wait from now, when the clock has gone back.)
            let due = scan.next.unwrap_or(f64::INFINITY).min(now + every);
            scan.next = Some(due);
            if now >= due {
                self.scan_step(user);
                let at = self.focused(user);
                let scan = &mut self.input.scans[u];
                (scan.at, scan.next) = (at, Some(now + every));
                if scan.laps >= LAPS {
                    self.pause_scan(user);
                }
            }
            let scan = self.input.scans[u];
            if let Some(next) = scan.next.filter(|_| !scan.paused && !scan.nothing) {
                self.wake_at(next);
            }
        }
    }

    /// Stops `user`'s scan until they press: a list it has open closes, and a slider stays where it is.
    fn pause_scan(&mut self, user: User) {
        if self.focused(user).is_some_and(|n| self.is_open(n) == Some(true)) {
            self.nav_by_clock(user, Key::Escape);
        }
        let scan = &mut self.input.scans[user.index()];
        (scan.paused, scan.adjusting, scan.laps) = (true, None, 0);
    }

    /// One step of `user`'s scan: on to the next value of the slider or list box they pressed, the next option of the
    /// select they opened, or the next control.
    fn scan_step(&mut self, user: User) {
        let u = user.index();
        let on = self.focused(user);
        let adjusting = self.input.scans[u].adjusting.filter(|&n| Some(n) == on);
        if let Some(n) = adjusting.filter(|&n| self.control_kind(n) == Some(Kind::Range)) {
            if !matches!(self.nav_by_clock(user, Key::PageUp), KeyOutcome::Edited(_)) {
                self.nav_by_clock(user, Key::Home);
                self.input.scans[u].laps += 1;
            }
            debug_assert!(self.tree.get(n).is_some());
            return;
        }
        if let Some(n) = adjusting.or(on.filter(|&n| self.is_open(n) == Some(true))) {
            let before = self.active_option(n);
            self.nav_by_clock(user, Key::Down);
            if self.active_option(n) == before {
                self.nav_by_clock(user, Key::Home);
                self.input.scans[u].laps += 1;
            }
            return;
        }
        let Some((n, around)) = self.scan_next(user, on) else {
            self.input.scans[u].nothing = true;
            return;
        };
        self.input.scans[u].laps += u32::from(around);
        if Some(n) != on {
            self.focus(user, Some(n), FocusFrom::Keyboard);
            self.scroll_into_view(n);
            let out = KeyOutcome::Focused(n);
            self.cue_outcome(user, out);
            self.user_changed(out);
            self.log_by_clock(user, out);
        }
    }

    /// The control a scan goes to from `from` (the first, from none), and whether that's around to the start again. It's
    /// the Tab key's order, with what only the arrow keys reach: each radio button of a group, each item of a menu.
    fn scan_next(&self, user: User, from: Option<NodeId>) -> Option<(NodeId, bool)> {
        let t = self.tags();
        let mut stops: Vec<(bool, i32, usize, NodeId)> = Vec::new();
        for (at, n) in self.tree.focus_order(self.tree.root()).enumerate() {
            if !matches!(self.tree.node(n).kind, NodeKind::Element(_)) {
                continue;
            }
            let Some(i) = self.tab_index(n, &t) else { continue };
            if (i >= 0 || self.pressed_by_scan(n)) && self.shown(n, &t) && self.reachable(user, n) {
                stops.push(if i > 0 { (false, i, at, n) } else { (true, 0, at, n) });
            }
        }
        stops.sort_unstable_by_key(|&(last, i, at, _)| (last, i, at));
        let first = stops.first()?.3;
        let Some(from) = from else {
            return Some((first, false));
        };
        let next = match stops.iter().position(|s| s.3 == from) {
            Some(k) => stops.get(k + 1),
            // One that isn't a stop itself: what follows it on the page.
            None => {
                let order: FastMap<NodeId, usize> = (self.tree.focus_order(self.tree.root()).enumerate())
                    .map(|(at, n)| (n, at))
                    .collect();
                let at = order.get(&from).copied().unwrap_or(0);
                stops.iter().find(|s| s.0 && s.2 > at)
            }
        };
        Some(next.map_or((first, true), |s| (s.3, false)))
    }

    /// Whether `node`, which the Tab key passes by (`tabindex="-1"`), is something to press: a menu's item, a tab, an
    /// option, a button. A dialog or a heading that a script gives the focus isn't.
    fn pressed_by_scan(&self, node: NodeId) -> bool {
        let Some(tag) = self.tag_name(node) else { return false };
        if matches!(tag, "button" | "input" | "select" | "textarea")
            || (tag == "a" && self.attr(node, "href").is_some())
        {
            return true;
        }
        self.element_role(node, tag).is_some_and(|r| {
            matches!(
                r,
                Role::Button
                    | Role::Link
                    | Role::MenuItem
                    | Role::MenuItemCheckBox
                    | Role::MenuItemRadio
                    | Role::ListBoxOption
                    | Role::Tab
                    | Role::RadioButton
                    | Role::CheckBox
                    | Role::Switch
                    | Role::TreeItem
                    | Role::GridCell
            )
        })
    }
}

#[cfg(test)]
mod tests;
