//! What the next update restyles: the elements a change can have given another style.

use super::*;
use crate::dom::ElementState;
use crate::style::cascade::SiblingRestyle;

impl Document {
    /// Records that `node` must be restyled at the next update, with its whole subtree when selectors test any
    /// of `features` from an ancestor's position.
    pub(crate) fn restyle_from(&mut self, node: NodeId, features: &[Feature]) {
        // A scroll button, a marker or their group is styled with the element it's of, by that element's rules.
        if let Some(owner) = self.tree.scroll_part_of(node) {
            self.queue_restyle(owner, false);
            return;
        }
        if let Some(&f) = features.first() {
            self.history.cause(node, f.into());
        }
        let mut siblings = SiblingRestyle::default();
        let (mut deep, mut anchors) = (false, Vec::new());
        if let Some(index) = &self.index {
            for &feature in features {
                deep |= index.affects_descendants(feature);
                siblings.include(index.affects_siblings(feature));
            }
            // What a `:has()` above (or before) it finds can change too.
            index.restyle_has(&self.tree, node, features, |n, deep| anchors.push((n, deep)));
        }
        self.queue_reached(node, deep, siblings, anchors);
    }

    /// [`Document::restyle_from`] after `state` changed on `node`, and nothing else of it: only what's styled by that state
    /// of an element such as this one is restyled with it.
    pub(crate) fn restyle_state(&mut self, node: NodeId, state: ElementState) {
        if let Some(owner) = self.tree.scroll_part_of(node) {
            self.queue_restyle(owner, false);
            return;
        }
        self.history.cause(node, Feature::State.into());
        let (mut siblings, mut deep, mut anchors) = (SiblingRestyle::default(), false, Vec::new());
        if let Some(index) = &self.index {
            (siblings, deep) = index.state_reach(&self.tree, node, state);
            index.restyle_has_state(&self.tree, node, state, |n, deep| anchors.push((n, deep)));
        }
        self.queue_reached(node, deep, siblings, anchors);
    }

    /// Has `node` restyled, with all it holds when `deep`, those of its siblings that `siblings` says, and `anchors`, each
    /// with whether all that it holds is too.
    fn queue_reached(&mut self, node: NodeId, deep: bool, siblings: SiblingRestyle, anchors: Vec<(NodeId, bool)>) {
        self.queue_restyle(node, deep);
        for (n, deep) in anchors {
            self.queue_restyle(n, deep);
        }
        for (forward, mut left) in [(true, siblings.following), (false, siblings.preceding)] {
            let next = |tree: &Tree, node| {
                if forward {
                    tree.node(node).next_sibling()
                } else {
                    tree.node(node).prev_sibling()
                }
            };
            let mut cur = next(&self.tree, node);
            while left > 0 {
                let Some(n) = cur else { break };
                cur = next(&self.tree, n);
                if self.tree.element(n).is_some() {
                    self.queue_restyle(n, siblings.deep);
                    left -= 1;
                }
            }
        }
    }

    /// Whether the next update has styles to compute: something restyled, added or moved since the last.
    pub(crate) fn style_pending(&self) -> bool {
        !self.restyle.is_empty() || !self.splices.is_empty() || self.restructured || self.index.is_none()
    }

    pub(crate) fn queue_restyle(&mut self, node: NodeId, deep: bool) {
        match self.restyle_at.get(&node) {
            Some(&at) => self.restyle[at as usize].deep |= deep,
            None => {
                self.restyle_at.insert(node, self.restyle.len() as u32);
                self.restyle.push(RestyleRoot { node, deep });
            }
        }
    }
}
