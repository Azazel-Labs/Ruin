//! The boxes a scroll container has beside it, `::scroll-button()` and `::scroll-marker-group`, and the
//! `::scroll-marker`s in that group: nodes, as `::before` is, but laid out as siblings of the scroll container. So a
//! box's parent is the scroll container's, and a marker's is its group, while none is among any element's children
//! ([`Tree::children`]), which selectors and scripts see.

use super::Dirty;
use super::tree::{Children, NodeId, Tree};
use crate::hash::FastMap;

/// Which way a scroll button scrolls, on the page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Up,
    Right,
    Down,
    Left,
}

/// The boxes beside one scroll container.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Beside {
    /// Its scroll buttons: to its block start, inline start, inline end and block end, in the order they're laid out.
    pub buttons: [Option<NodeId>; 4],
    /// Which way each scrolls on the page.
    pub sides: [Side; 4],
    /// Its `::scroll-marker-group`.
    pub group: Option<NodeId>,
    /// Whether the group is after it (`scroll-marker-group: after`), past its buttons, not before it.
    pub group_after: bool,
    /// Whether the group's markers are tabs, of which one is a stop of Tab, rather than links.
    pub tabs: bool,
}

impl Default for Beside {
    fn default() -> Self {
        Beside {
            buttons: [None; 4],
            sides: [Side::Up, Side::Left, Side::Right, Side::Down],
            group: None,
            group_after: false,
            tabs: false,
        }
    }
}

impl Beside {
    /// The scroll container `node` and its boxes, as they're laid out.
    fn around(&self, node: NodeId) -> [Option<NodeId>; 7] {
        let [a, b, c, d] = self.buttons;
        let (first, last) = if self.group_after {
            (None, self.group)
        } else {
            (self.group, None)
        };
        [first, Some(node), a, b, c, d, last]
    }

    /// The scroll container `node` and its boxes, as Tab goes through them: its markers and buttons, then what's in it,
    /// wherever they're laid out, as Chrome has it.
    fn focused(&self, node: NodeId) -> [Option<NodeId>; 6] {
        let [a, b, c, d] = self.buttons;
        [self.group, a, b, c, d, Some(node)]
    }

    fn boxes(&self) -> impl Iterator<Item = NodeId> {
        self.buttons.into_iter().chain([self.group]).flatten()
    }
}

/// Every scroll container's boxes.
#[derive(Clone, Debug, Default)]
pub(super) struct Parts {
    /// By scroll container.
    beside: FastMap<NodeId, Beside>,
    /// The scroll container each box is of, and the element each marker is of.
    origin: FastMap<NodeId, NodeId>,
    /// Elements' markers.
    markers: FastMap<NodeId, NodeId>,
    /// Those made since the last frame, which nothing has shown yet.
    new: Vec<NodeId>,
}

impl Tree {
    /// Whether any scroll container has boxes beside it.
    #[inline]
    pub fn has_beside(&self) -> bool {
        !self.parts.beside.is_empty()
    }

    /// The boxes beside scroll container `node`, if it has some.
    #[inline]
    pub fn beside(&self, node: NodeId) -> Option<&Beside> {
        if self.parts.beside.is_empty() {
            return None;
        }
        self.parts.beside.get(&node)
    }

    /// The scroll containers with boxes beside them, in no order.
    pub fn beside_owners(&self) -> impl Iterator<Item = NodeId> + '_ {
        self.parts.beside.keys().copied()
    }

    /// Every box beside a scroll container and every marker in them, in no order.
    pub fn scroll_parts(&self) -> impl Iterator<Item = NodeId> + '_ {
        self.parts.origin.keys().copied()
    }

    /// The element a scroll button, a marker group or a scroll marker is of; `None` for any other node.
    #[inline]
    pub fn scroll_part_of(&self, node: NodeId) -> Option<NodeId> {
        if self.parts.origin.is_empty() {
            return None;
        }
        self.parts.origin.get(&node).copied()
    }

    /// The scroll button, marker group or scroll marker `node` is or is in, and the element that is of.
    pub fn inside_scroll_part(&self, node: NodeId) -> Option<(NodeId, NodeId)> {
        if self.parts.origin.is_empty() {
            return None;
        }
        std::iter::once(node)
            .chain(self.ancestors(node))
            .find_map(|n| Some((n, self.scroll_part_of(n)?)))
    }

    /// The elements with a `::scroll-marker` in a group, and it, in no order.
    pub fn scroll_markers(&self) -> impl Iterator<Item = (NodeId, NodeId)> + '_ {
        self.parts.markers.iter().map(|(&n, &m)| (n, m))
    }

    /// Element `node`'s `::scroll-marker`, if it has one in a group.
    #[inline]
    pub fn scroll_marker(&self, node: NodeId) -> Option<NodeId> {
        if self.parts.markers.is_empty() {
            return None;
        }
        self.parts.markers.get(&node).copied()
    }

    /// The scroll container whose marker group `marker` is in.
    pub fn marker_scroller(&self, marker: NodeId) -> Option<NodeId> {
        self.scroll_part_of(self.get(marker)?.parent()?)
    }

    /// Changes how scroll container `node`'s boxes are ordered and where its buttons scroll.
    pub fn set_beside(&mut self, node: NodeId, change: impl FnOnce(&mut Beside)) {
        change(self.parts.beside.entry(node).or_default());
    }

    /// Puts detached node `part` beside scroll container `node`, as button `slot` of [`Beside::buttons`] or, for 4,
    /// its marker group. The slot must be empty, and `node` in the tree.
    pub fn put_beside(&mut self, node: NodeId, slot: usize, part: NodeId) {
        self.detach(part);
        let b = self.parts.beside.entry(node).or_default();
        let to = if slot < 4 { &mut b.buttons[slot] } else { &mut b.group };
        assert!(to.is_none(), "the box's slot is taken");
        *to = Some(part);
        self.parts.origin.insert(part, node);
        self.parts.new.push(part);
        let parent = self.node(node).parent();
        self.node_mut(part).parent = parent;
        if let Some(p) = parent {
            self.mark(p, Dirty::LAYOUT | Dirty::PAINT);
        }
    }

    /// Notes that `marker`, a node the caller puts in a marker group, is `node`'s.
    pub fn set_scroll_marker(&mut self, node: NodeId, marker: NodeId) {
        self.parts.markers.insert(node, marker);
        self.parts.origin.insert(marker, node);
        self.parts.new.push(marker);
    }

    /// Whether `node` is a scroll button, marker or group that no frame has shown yet: it's made, then styled for how
    /// far its scroll container is scrolled, which is how it first looks rather than a change.
    pub fn is_new_part(&self, node: NodeId) -> bool {
        self.parts.new.contains(&node)
    }

    /// Notes that a frame shows every scroll button, marker and group there is.
    pub fn parts_shown(&mut self) {
        self.parts.new.clear();
    }

    /// Takes a box beside a scroll container out of the tree. Returns whether `id` was one.
    pub(super) fn detach_part(&mut self, id: NodeId, parent: NodeId) -> bool {
        let Some(owner) = self.scroll_part_of(id) else {
            return false;
        };
        let Some(b) = self.parts.beside.get_mut(&owner) else {
            return false;
        };
        let Some(slot) = b.buttons.iter_mut().chain([&mut b.group]).find(|s| **s == Some(id)) else {
            return false;
        };
        *slot = None;
        if b.boxes().next().is_none() {
            self.parts.beside.remove(&owner);
        }
        self.parts.origin.remove(&id);
        self.node_mut(id).parent = None;
        self.mark(parent, Dirty::LAYOUT | Dirty::PAINT);
        true
    }

    /// The boxes beside `child` go where it was put, in `parent`.
    #[inline]
    pub(super) fn carry_parts(&mut self, child: NodeId, parent: NodeId) {
        if let Some(b) = self.beside(child).copied() {
            for part in b.boxes() {
                self.node_mut(part).parent = Some(parent);
            }
        }
    }

    /// Removes what's beside `node`, which is being removed, and its marker; or forgets what it was the marker of.
    pub(super) fn remove_parts(&mut self, node: NodeId) {
        if self.parts.origin.is_empty() {
            return;
        }
        if let Some(owner) = self.parts.origin.remove(&node)
            && self.parts.markers.get(&owner) == Some(&node)
        {
            self.parts.markers.remove(&owner);
        }
        let marker = self.parts.markers.get(&node).copied();
        let boxes: Vec<NodeId> = self.beside(node).copied().iter().flat_map(Beside::boxes).collect();
        for part in boxes.into_iter().chain(marker) {
            if self.get(part).is_some() {
                self.remove(part);
            }
        }
        self.parts.markers.remove(&node);
        self.parts.beside.remove(&node);
    }

    /// What's rendered in element `id`, in order: its marker and `::before`, its children, each with the boxes
    /// beside it, its `::after` and `::backdrop`, and what's on its way out of it; and a `::first-letter` box before
    /// what has the letter.
    #[inline]
    pub fn rendered(&self, id: NodeId) -> Rendered<'_> {
        let [before, after, marker, backdrop, ..] = self.generated(id);
        let letter = self.letter_in(id);
        Rendered {
            tree: self,
            plain: letter.is_none() && !self.has_beside(),
            first: [marker, before],
            children: self.children(id),
            around: [None; 7],
            at: 7,
            last: [after, backdrop],
            leaving: self.leaving(id).iter(),
            letter,
        }
    }

    /// Element `id`'s children, each with the boxes beside it: what's [`Tree::rendered`] in it but for its own
    /// generated boxes.
    pub fn children_beside(&self, id: NodeId) -> Rendered<'_> {
        Rendered {
            first: [None; 2],
            last: [None; 2],
            leaving: [].iter(),
            letter: None,
            ..self.rendered(id)
        }
    }

    /// What's rendered after `id` in its parent (see [`Tree::rendered`]): its next sibling, with the parent's
    /// generated boxes first and last, and scroll containers' boxes beside them.
    #[inline]
    pub fn next_rendered(&self, id: NodeId) -> Option<NodeId> {
        let n = self.node(id);
        if !self.has_generated() && !self.has_beside() {
            return n.next_sibling();
        }
        let Some(p) = n.parent() else { return n.next_sibling() };
        let Some((letter, before)) = self.letter_in(p) else {
            return self.next_in(id, p);
        };
        if letter == id {
            return Some(before);
        }
        self.next_in(id, p).map(|n| if n == before { letter } else { n })
    }

    /// What's rendered after `id` in its parent `p`, but for a `::first-letter` box.
    fn next_in(&self, id: NodeId, p: NodeId) -> Option<NodeId> {
        let [before, after, marker, backdrop, ..] = self.generated(p);
        let first = || self.node(p).first_child().map(|c| self.first_beside(c));
        // What's on its way out comes last.
        let leaving = self.leaving(p);
        let last = backdrop.or_else(|| leaving.first().copied());
        let after_children = after.or(last);
        if marker == Some(id) {
            return before.or_else(first).or(after_children);
        }
        if before == Some(id) {
            return first().or(after_children);
        }
        if after == Some(id) {
            return last;
        }
        if backdrop == Some(id) {
            return leaving.first().copied();
        }
        if let Some(at) = leaving.iter().position(|&n| n == id) {
            return leaving.get(at + 1).copied();
        }
        // A box beside a scroll container, or the scroll container, goes on to the next of those.
        let owner = self
            .scroll_part_of(id)
            .filter(|&o| self.beside(o).is_some_and(|b| b.boxes().any(|b| b == id)))
            .unwrap_or(id);
        if let Some(b) = self.beside(owner) {
            let around = b.around(owner);
            let at = around.iter().position(|&n| n == Some(id)).unwrap_or(around.len());
            if let Some(next) = around[at..].iter().skip(1).flatten().next() {
                return Some(*next);
            }
        }
        self.node(owner)
            .next_sibling()
            .map(|c| self.first_beside(c))
            .or(after_children)
    }

    /// The first of `child` and the boxes beside it.
    fn first_beside(&self, child: NodeId) -> NodeId {
        self.beside(child)
            .and_then(|b| b.around(child).into_iter().flatten().next())
            .unwrap_or(child)
    }

    /// `root`'s elements, and the boxes beside scroll containers with the markers in them, in the order Tab goes
    /// through them: a scroll container's boxes are before it.
    pub fn focus_order(&self, root: NodeId) -> impl Iterator<Item = NodeId> + '_ {
        let plain = (!self.has_beside()).then(|| self.descendants(root));
        let mut stack = if plain.is_none() { vec![root] } else { Vec::new() };
        let walk = std::iter::from_fn(move || {
            let n = stack.pop()?;
            let at = stack.len();
            for c in self.children(n) {
                match self.beside(c) {
                    Some(b) => stack.extend(b.focused(c).into_iter().flatten()),
                    None => stack.push(c),
                }
            }
            stack[at..].reverse();
            Some(n)
        });
        plain.into_iter().flatten().chain(walk)
    }
}

/// An element's children with its generated boxes around them: [`Tree::rendered`].
#[derive(Clone)]
pub struct Rendered<'a> {
    tree: &'a Tree,
    /// Whether nothing comes between the children: no boxes beside any, and no `::first-letter` box.
    plain: bool,
    first: [Option<NodeId>; 2],
    children: Children<'a>,
    /// The boxes beside the last child, and itself, from `at` still to come.
    around: [Option<NodeId>; 7],
    at: usize,
    last: [Option<NodeId>; 2],
    /// What's on its way out of the element ([`Tree::leaving`]).
    leaving: std::slice::Iter<'a, NodeId>,
    /// A `::first-letter` box still to come, and what it comes right before.
    letter: Option<(NodeId, NodeId)>,
}

impl Iterator for Rendered<'_> {
    type Item = NodeId;

    #[inline]
    fn next(&mut self) -> Option<NodeId> {
        if !self.plain {
            return self.next_among();
        }
        if self.first != [None, None] {
            return self.first[0].take().or_else(|| self.first[1].take());
        }
        self.children.next().or_else(|| self.next_last())
    }
}

impl Rendered<'_> {
    /// What's next once the children are done.
    #[inline]
    fn next_last(&mut self) -> Option<NodeId> {
        let [after, backdrop] = &mut self.last;
        after
            .take()
            .or_else(|| backdrop.take())
            .or_else(|| self.leaving.next().copied())
    }

    /// What's next when more than the children may be.
    #[inline(never)]
    fn next_among(&mut self) -> Option<NodeId> {
        let next = self.next_box()?;
        let Some((letter, _)) = self.letter.filter(|&(_, before)| before == next) else {
            return Some(next);
        };
        // The box, and then this again.
        self.letter = None;
        if self.at == 0 || self.around[self.at - 1] != Some(next) {
            (self.around, self.at) = ([None; 7], 7);
            self.around[6] = Some(next);
        }
        self.at -= 1;
        Some(letter)
    }

    fn next_box(&mut self) -> Option<NodeId> {
        if self.first != [None, None] {
            return self.first[0].take().or_else(|| self.first[1].take());
        }
        loop {
            while self.at < 7 {
                self.at += 1;
                if let Some(n) = self.around[self.at - 1] {
                    return Some(n);
                }
            }
            let Some(child) = self.children.next() else {
                return self.next_last();
            };
            let Some(b) = self.tree.beside(child) else {
                return Some(child);
            };
            (self.around, self.at) = (b.around(child), 0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::{NodeKind, Span};
    use super::*;

    fn text(t: &mut Tree, s: &str) -> NodeId {
        t.create(NodeKind::Text(s.into()), Span::default())
    }

    #[test]
    fn boxes_beside_a_scroll_container_are_rendered_as_its_siblings() {
        let mut t = Tree::new();
        let r = t.root();
        let [p, before, scroller, item, after, start, end, group, marker] =
            ["p", "b", "s", "i", "a", "<", ">", "g", "m"].map(|s| text(&mut t, s));
        t.append(r, p);
        for n in [before, scroller, after] {
            t.append(p, n);
        }
        t.append(scroller, item);
        t.put_beside(scroller, 1, start);
        t.put_beside(scroller, 2, end);
        t.put_beside(scroller, 4, group);
        t.set_beside(scroller, |b| b.group_after = true);
        t.append(group, marker);
        t.set_scroll_marker(item, marker);
        assert_eq!(t.children(p).collect::<Vec<_>>(), [before, scroller, after]);
        let all = [before, scroller, start, end, group, after];
        assert_eq!(t.rendered(p).collect::<Vec<_>>(), all);
        let walked: Vec<_> = std::iter::successors(Some(before), |&n| t.next_rendered(n)).collect();
        assert_eq!(walked, all);
        assert_eq!(
            t.focus_order(r).skip(2).collect::<Vec<_>>(),
            [before, group, marker, start, end, scroller, item, after]
        );
        assert_eq!(t.inside_scroll_part(marker), Some((marker, item)));
        assert_eq!(t.marker_scroller(marker), Some(scroller));
        // Before it, the group comes first.
        t.set_beside(scroller, |b| b.group_after = false);
        assert_eq!(
            t.rendered(p).collect::<Vec<_>>(),
            [before, group, scroller, start, end, after]
        );
        // They move with it, and go with it; a marker goes with its element.
        t.append(r, scroller);
        assert_eq!(t.rendered(r).collect::<Vec<_>>(), [p, group, scroller, start, end]);
        assert_eq!(t.node(start).parent(), Some(r));
        t.remove(item);
        assert!(t.get(marker).is_none() && t.get(group).is_some());
        t.remove(scroller);
        assert!([start, end, group].iter().all(|&n| t.get(n).is_none()) && !t.has_beside());
        assert_eq!(t.scroll_parts().count(), 0);
    }

    #[test]
    fn a_first_letter_is_rendered_right_before_what_its_text_is_in() {
        use crate::dom::{LETTER, Letter};
        let mut t = Tree::new();
        let r = t.root();
        let [p, a, scroller, z, letter, start, group, quote, end] =
            ["p", "a", "s", "z", "l", "<", "g", "q", "e"].map(|s| text(&mut t, s));
        t.append(r, p);
        for n in [a, scroller, z] {
            t.append(p, n);
        }
        t.put_beside(scroller, 1, start);
        t.put_beside(scroller, 4, group);
        let of = |before| Letter {
            owner: p,
            before,
            text: scroller,
            len: 1,
        };
        t.set_first_letter(p, letter, of(scroller));
        let all = [a, group, letter, scroller, start, z];
        assert_eq!(t.rendered(p).collect::<Vec<_>>(), all);
        let walked: Vec<_> = std::iter::successors(Some(a), |&n| t.next_rendered(n)).collect();
        assert_eq!(walked, all);
        assert_eq!(t.children_beside(p).collect::<Vec<_>>(), [a, group, scroller, start, z]);
        // Before a child with no boxes, and before the element's own generated boxes.
        t.remove(start);
        t.remove(group);
        t.set_generated(p, 0, quote);
        t.set_generated(p, 1, end);
        for (before, all) in [
            (quote, [letter, quote, a, scroller, z, end]),
            (a, [quote, letter, a, scroller, z, end]),
            (z, [quote, a, scroller, letter, z, end]),
            (end, [quote, a, scroller, z, letter, end]),
        ] {
            t.move_first_letter(p, of(before));
            assert_eq!(t.rendered(p).collect::<Vec<_>>(), all);
            let walked: Vec<_> = std::iter::successors(Some(all[0]), |&n| t.next_rendered(n)).collect();
            assert_eq!(walked, all);
        }
        // Only the text it's from starts later, and only while the letter is there.
        assert_eq!([t.letter_len(scroller), t.letter_len(a)], [1, 0]);
        assert_eq!(t.generated(p)[LETTER], Some(letter));
        t.remove(letter);
        assert_eq!(t.letter_len(scroller), 0);
        assert_eq!(t.rendered(p).collect::<Vec<_>>(), [quote, a, scroller, z, end]);
    }
}
