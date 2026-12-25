//! What the next update styles again: an element whose state or attributes changed, and what its selectors reach.

use super::*;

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
        let deep = self
            .index
            .as_ref()
            .is_some_and(|i| features.iter().any(|&f| i.affects_descendants(f)));
        let mut siblings = crate::style::cascade::SiblingRestyle::default();
        if let Some(index) = &self.index {
            for &feature in features {
                siblings.include(index.affects_siblings(feature));
            }
        }
        self.queue_restyle(node, deep);
        // What a `:has()` above (or before) it finds can change too.
        if let Some(index) = &self.index {
            let mut anchors = Vec::new();
            index.restyle_has(&self.tree, node, features, |n, deep| anchors.push((n, deep)));
            for (n, deep) in anchors {
                self.queue_restyle(n, deep);
            }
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
