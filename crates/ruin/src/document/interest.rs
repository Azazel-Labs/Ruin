//! What a button or link shows while a user points at it: `interestfor="id"`, HTML's interest invokers. After
//! `interest-delay-start` of being pointed at, or having the focus from a keyboard or gamepad, it has the user's
//! interest and what it names is shown, if that's a popover; `interest-delay-end` after the pointer leaves both, it has
//! lost it. That's a tooltip, or a card that can be pointed into, with no code.
//!
//! Each user has an interest of their own. It's followed as the document updates, by its clock.

use super::*;
use crate::dom::{ElementState, USERS};

/// The delays that are `normal`, in seconds.
const START: f32 = 0.5;
const END: f32 = 0.25;

/// A user's interest in something, or its start.
#[derive(Clone, Copy, Debug)]
struct Interest {
    source: NodeId,
    target: NodeId,
    shown: bool,
    /// When it's shown, or when it's lost, unless something changes before. `None` while it stays as it is: shown and
    /// pointed at, or closed by Escape or a press, and not shown again until the user looks elsewhere.
    at: Option<f64>,
}

/// Every user's interest.
#[derive(Clone, Debug, Default)]
pub(crate) struct Interests {
    users: [Option<Interest>; USERS as usize],
}

impl Interests {
    /// Whether one is to be shown or lost once some time has passed.
    pub(crate) fn waiting(&self) -> bool {
        self.users.iter().flatten().any(|i| i.at.is_some())
    }

    /// What `source` shows, while it has a user's interest.
    pub(crate) fn shown_by(&self, source: NodeId) -> Option<NodeId> {
        let of = |i: &&Interest| i.shown && i.source == source;
        self.users.iter().flatten().find(of).map(|i| i.target)
    }
}

impl Document {
    /// The element `node`'s `interestfor` names, when it's a button or a link that can be used.
    fn interest_target(&self, node: NodeId) -> Option<NodeId> {
        let id = self.attr(node, "interestfor")?;
        let link = matches!(self.tag_name(node), Some("a" | "area")) && self.attr(node, "href").is_some();
        let usable = (link || self.tag_name(node) == Some("button")) && !self.is_disabled(node);
        usable.then(|| self.element_by_id(id))?
    }

    /// What tells of `node` when it's pointed at, if that's a hint.
    pub(crate) fn hint_of(&self, node: NodeId) -> Option<NodeId> {
        let hint = |&t: &NodeId| (self.attr(t, "popover")).is_some_and(|v| v.trim().eq_ignore_ascii_case("hint"));
        self.interest_target(node).filter(hint)
    }

    /// What `user` points at, or has the focus on, that shows something, and that.
    fn interesting(&self, user: User) -> Option<(NodeId, NodeId)> {
        let named = |n: NodeId| {
            let mut up = std::iter::once(n).chain(self.tree.ancestors(n));
            up.find_map(|n| Some((n, self.interest_target(n)?)))
        };
        let focused = || {
            self.focused(user)
                .filter(|&n| self.tree.node(n).state.contains(ElementState::FOCUS_VISIBLE))
        };
        (self
            .hovered(user)
            .filter(|&n| self.tree.get(n).is_some())
            .and_then(named))
        .or_else(|| focused().and_then(named))
    }

    /// Follows what each user points at: starts, shows and loses their interest in it as the clock says.
    pub(crate) fn sync_interests(&mut self) {
        if self.atoms.get("interestfor").is_none() {
            return;
        }
        for user in User::ALL {
            self.sync_interest(user);
        }
    }

    fn sync_interest(&mut self, user: User) {
        let (u, now) = (user.index(), self.time());
        let mut had = self.interests.users[u];
        let found = self.interesting(user);
        if had.is_none() && found.is_none() {
            return;
        }
        if let Some(i) = &mut had {
            let gone = self.tree.get(i.source).is_none() || self.tree.get(i.target).is_none();
            let popover = !gone && self.attr(i.target, "popover").is_some();
            if gone {
                self.lose_interest(user, *i);
                had = None;
            } else if i.shown && popover && !self.is_popover_open(i.target) {
                // Closed by Escape or a press outside: that's the end of it while the user stays there.
                self.lose_interest(user, *i);
                (i.shown, i.at) = (false, None);
            }
        }
        let inside = |doc: &Document, i: &Interest| {
            let on =
                |n: Option<NodeId>| n.is_some_and(|n| doc.tree.get(n).is_some() && doc.tree.is_inside(n, i.target));
            i.shown && (on(doc.hovered(user)) || on(doc.focused(user)))
        };
        let next = match (had, found) {
            // Still there, or pointing into what it shows.
            (Some(i), Some((source, _))) if i.source == source => Some(Interest {
                at: i.at.filter(|_| !i.shown),
                ..i
            }),
            (Some(i), _) if inside(self, &i) => Some(Interest { at: None, ..i }),
            (Some(i), None) if i.shown => {
                let end = self.interest_delay(i.source, false);
                Some(Interest {
                    at: i.at.or(Some(now + f64::from(end))),
                    ..i
                })
            }
            (_, None) => None,
            // Somewhere else: what's shown goes at once.
            (had, Some((source, target))) => {
                if let Some(i) = had.filter(|i| i.shown) {
                    self.end_interest(user, i);
                }
                Some(Interest {
                    source,
                    target,
                    shown: false,
                    at: Some(now + f64::from(self.interest_delay(source, true))),
                })
            }
        };
        self.interests.users[u] = next;
        let Some(i) = next.filter(|i| i.at.is_some_and(|at| at <= now)) else {
            return;
        };
        self.interests.users[u] = if i.shown {
            self.end_interest(user, i);
            None
        } else {
            self.begin_interest(user, i);
            Some(Interest {
                shown: true,
                at: None,
                ..i
            })
        };
    }

    /// `source`'s `interest-delay-start`, or `interest-delay-end`, in seconds.
    fn interest_delay(&self, source: NodeId, start: bool) -> f32 {
        let style = self.current.as_ref().and_then(|(f, _)| f.styles.get(source));
        let set = style.map_or([None; 2], |s| s.decor().interest_delay);
        let (set, normal) = if start { (set[0], START) } else { (set[1], END) };
        set.unwrap_or(normal).max(0.0)
    }

    fn begin_interest(&mut self, user: User, i: Interest) {
        if self.attr(i.target, "popover").is_some() {
            self.show_popover(user, i.target, Some(i.source));
        }
        self.set_state(i.source, ElementState::INTEREST_SOURCE, true);
        self.set_state(i.target, ElementState::INTEREST_TARGET, true);
        self.emit(user, i.target, "interest-start", "");
    }

    fn end_interest(&mut self, user: User, i: Interest) {
        if self.attr(i.target, "popover").is_some() {
            self.hide_popover(user, i.target);
        }
        self.lose_interest(user, i);
    }

    /// Takes in that `user`'s shown interest `i` is over.
    fn lose_interest(&mut self, user: User, i: Interest) {
        if !i.shown {
            return;
        }
        let others = |same: fn(&Interest, &Interest) -> bool| {
            let mut all = self.interests.users.iter().enumerate();
            all.any(|(u, o)| u != user.index() && o.as_ref().is_some_and(|o| o.shown && same(o, &i)))
        };
        let source = others(|o, i| o.source == i.source);
        let target = others(|o, i| o.target == i.target);
        if self.tree.get(i.source).is_some() {
            self.set_state(i.source, ElementState::INTEREST_SOURCE, source);
        }
        if self.tree.get(i.target).is_some() {
            self.set_state(i.target, ElementState::INTEREST_TARGET, target);
            self.emit(user, i.target, "interest-end", "");
        }
    }
}

#[cfg(test)]
mod tests;
