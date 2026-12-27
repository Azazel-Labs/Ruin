//! The way back: each directional move of a user's focus is remembered, so the opposite direction returns
//! where it came from rather than to whatever is nearest that way. Down from a key to a wide space bar and up
//! again lands on the key it left, not the one over the bar's middle; right from a menu into a long panel and
//! left again goes back to the menu item.

use crate::dom::NodeId;

use crate::document::{Document, Key, User};

/// How many moves back are remembered.
const DEPTH: usize = 8;

/// One user's directional moves, newest last, while the focus stays where the last one left it.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Trail {
    /// Where each move left from, and the way it went (0 up, 1 right, 2 down, 3 left).
    steps: [Option<(NodeId, u8)>; DEPTH],
    len: u8,
    /// Where the last move left the focus: the trail holds only while the focus is still there.
    at: Option<NodeId>,
}

/// The way `key` goes, if it's an arrow.
fn way(key: Key) -> Option<u8> {
    Some(match key {
        Key::Up => 0,
        Key::Right => 1,
        Key::Down => 2,
        Key::Left => 3,
        _ => return None,
    })
}

impl Trail {
    /// The move back from `from` going `toward`: where the last move came from, when it went the opposite way.
    fn back(&self, from: NodeId, toward: Key) -> Option<NodeId> {
        let w = way(toward)?;
        if self.at != Some(from) || self.len == 0 {
            return None;
        }
        let (node, went) = self.steps[self.len as usize - 1]?;
        (went == (w + 2) % 4).then_some(node)
    }

    /// Remembers a move from `from` to `to` going `toward`, forgetting the oldest when it's full.
    fn push(&mut self, from: NodeId, to: NodeId, toward: Key) {
        let Some(w) = way(toward) else {
            return;
        };
        if self.at != Some(from) {
            *self = Trail::default();
        }
        if self.len as usize == DEPTH {
            self.steps.copy_within(1.., 0);
            self.len -= 1;
        }
        self.steps[self.len as usize] = Some((from, w));
        self.len += 1;
        self.at = Some(to);
    }

    /// Forgets the moves once the focus goes anywhere but where the last one left it.
    pub(crate) fn follow(&mut self, focused: Option<NodeId>) {
        if self.at != focused {
            *self = Trail::default();
        }
    }

    /// Takes the last move off, the focus back at `to`.
    fn pop(&mut self, to: NodeId) {
        self.len = self.len.saturating_sub(1);
        self.steps[self.len as usize] = None;
        self.at = Some(to);
    }
}

impl Document {
    /// Where `user`'s focus goes back to from `from` going `toward`, if their last directional move came the
    /// opposite way and what it left can still take the focus there (`can`). Taken off the trail.
    pub(crate) fn trail_back(
        &mut self,
        user: User,
        from: NodeId,
        toward: Key,
        can: impl Fn(&Document, NodeId) -> bool,
    ) -> Option<NodeId> {
        let back = self.trails[user.index()].back(from, toward)?;
        if self.tree.get(back).is_none() || !can(self, back) {
            self.trails[user.index()] = Trail::default();
            return None;
        }
        self.trails[user.index()].pop(back);
        Some(back)
    }

    /// Whether [`Document::trail_back`] would go back to something in `container`.
    pub(crate) fn trail_leads_into(&self, user: User, from: NodeId, toward: Key, container: NodeId) -> bool {
        self.trails[user.index()]
            .back(from, toward)
            .is_some_and(|n| self.tree.get(n).is_some() && self.tree.is_inside(n, container))
    }

    /// Remembers that `user`'s focus moved from `from` to `to` going `toward`.
    pub(crate) fn trail_moved(&mut self, user: User, from: NodeId, to: NodeId, toward: Key) {
        self.trails[user.index()].push(from, to, toward);
    }
}
