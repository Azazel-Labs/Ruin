//! The boxes a scroll container has beside it, `::scroll-button()` and `::scroll-marker-group`, and in that group
//! the `::scroll-marker` of each element it scrolls, in document order.

use super::*;
use crate::dom::Beside;
use crate::style::computed::{Generated, MarkerGroup, ScrollParts, scroll_sides};

/// The part a `::scroll-marker`'s text is among an element's (see [`ContextState::text`]).
const MARKER: usize = 5;
/// A part with no text from counters or quotes: a button's, a group's or a backdrop's.
pub(super) const NO_PART: usize = usize::MAX;

impl Sync<'_, '_> {
    fn parts_of(&self, node: NodeId) -> Option<Arc<Generated>> {
        let g = self.styles.get(node)?.generated.clone()?;
        g.scroll.is_some().then_some(g)
    }

    /// Makes, restyles and takes away the scroll buttons, marker groups and markers of `owners`, the elements
    /// restyled that have any or had. With `structural` changes, markers may go elsewhere too.
    pub(super) fn scroll_parts(&mut self, owners: &[NodeId], structural: bool) {
        let mut regroup = structural && self.tree.has_beside();
        for &owner in owners {
            let g = self.parts_of(owner);
            let none = ScrollParts::default();
            let want = g.as_deref().and_then(|g| g.scroll.as_deref()).unwrap_or(&none);
            regroup |= want.marker.is_some() || self.tree.scroll_marker(owner).is_some();
            let have = self.tree.beside(owner).copied();
            // Beside the root element there's nowhere to be.
            let holder = self
                .tree
                .node(owner)
                .parent()
                .filter(|&p| self.tree.element(p).is_some());
            let Some(holder) = holder.filter(|_| have.is_some() || *want != none) else {
                continue;
            };
            let have = have.unwrap_or_default();
            for (slot, style) in want.buttons.iter().enumerate() {
                self.put(
                    have.buttons[slot],
                    owner,
                    NO_PART,
                    style.as_ref(),
                    holder,
                    "::scroll-button",
                    |tree, node| tree.put_beside(owner, slot, node),
                );
            }
            let group = self.put(
                have.group,
                owner,
                NO_PART,
                want.group.as_ref(),
                holder,
                "::scroll-marker-group",
                |tree, node| tree.put_beside(owner, 4, node),
            );
            regroup |= group != have.group;
            if self.tree.beside(owner).is_some()
                && let Some(style) = self.styles.get(owner)
            {
                let (sides, snap) = (scroll_sides(style), style.snap());
                let (after, tabs) = (snap.markers == MarkerGroup::After, snap.tabs);
                self.tree.set_beside(owner, |b| {
                    *b = Beside {
                        sides,
                        group_after: after,
                        tabs,
                        ..*b
                    }
                });
                if have.group.is_some()
                    && have.group_after != after
                    && let Some(c) = self.changed.as_mut()
                {
                    c.splices.parent(holder);
                }
            }
        }
        if regroup {
            self.markers();
        }
    }

    /// Puts every element's marker in the group of the nearest scroll container around it with one, in document
    /// order, and takes away those of elements that have none now.
    fn markers(&mut self) {
        let mut gone: Vec<(NodeId, NodeId)> = self.tree.scroll_markers().collect();
        let groups: Vec<(NodeId, NodeId)> = (self.tree.beside_owners())
            .filter_map(|n| Some((n, self.tree.beside(n)?.group?)))
            .collect();
        for (scroller, group) in groups {
            let mut marked = Vec::new();
            let mut stack: Vec<NodeId> = self.tree.children(scroller).collect();
            stack.reverse();
            while let Some(n) = stack.pop() {
                if let Some(g) = self.parts_of(n)
                    && g.scroll.as_ref().is_some_and(|s| s.marker.is_some())
                {
                    marked.push((n, g));
                }
                // What's in a scroll container with a group of its own has its markers there.
                if self.tree.beside(n).is_none_or(|b| b.group.is_none()) {
                    let at = stack.len();
                    stack.extend(self.tree.children(n));
                    stack[at..].reverse();
                }
            }
            let mut last: Option<NodeId> = None;
            for (n, g) in marked {
                gone.retain(|&(owner, _)| owner != n);
                let want = g.scroll.as_ref().and_then(|s| s.marker.as_ref());
                let have = self.tree.scroll_marker(n);
                let Some(marker) = self.put(have, n, MARKER, want, group, "::scroll-marker", |tree, node| {
                    tree.append(group, node);
                    tree.set_scroll_marker(n, node);
                }) else {
                    continue;
                };
                // It follows the marker of the element before.
                let at = self.tree.node(marker);
                let (parent, before) = (at.parent(), at.prev_sibling());
                if parent != Some(group) || before != last {
                    let next = match last {
                        Some(l) => self.tree.node(l).next_sibling(),
                        None => self.tree.node(group).first_child(),
                    };
                    match next {
                        Some(next) => self.tree.insert_before(next, marker),
                        None => self.tree.append(group, marker),
                    }
                    if let Some(c) = self.changed.as_mut() {
                        for p in parent.into_iter().chain([group]) {
                            c.splices.parent(p);
                        }
                    }
                }
                last = Some(marker);
            }
        }
        for (n, marker) in gone {
            let Some(group) = self.tree.get(marker).and_then(|m| m.parent()) else {
                continue;
            };
            self.put(Some(marker), n, MARKER, None, group, "", |_, _| {});
        }
    }
}
