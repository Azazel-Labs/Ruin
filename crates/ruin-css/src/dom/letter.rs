//! `::first-letter` boxes: nodes, as `::before` is, that have the start of a text node, which itself stays whole in the
//! document's structure. And what styles text in a `::first-line`: a node for each element with text in one, which has
//! that style and is never rendered itself.

use super::tree::{NodeId, Tree};

/// The slot of [`Tree::generated`] with the `::first-letter` box.
pub const LETTER: usize = 4;
/// The slot of [`Tree::generated`] with what styles an element's text in its block's `::first-line`.
pub const LINE: usize = 5;

/// Where a `::first-letter` box is and what's in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Letter {
    /// The element whose rules style it.
    pub owner: NodeId,
    /// What it's rendered right before, in the element it's in: the text, or what the text is in.
    pub before: NodeId,
    /// The text node its letter starts, and how many bytes of that are the box's.
    pub text: NodeId,
    pub len: usize,
}

impl Tree {
    /// Makes detached node `node` the `::first-letter` box in element `parent`, where `letter` says: what it says of
    /// a text node is laid out in the box, and only the rest of the text in the text's place.
    pub fn set_first_letter(&mut self, parent: NodeId, node: NodeId, letter: Letter) {
        self.set_generated(parent, LETTER, node);
        self.letters.insert(parent, letter);
    }

    /// Changes what's in the `::first-letter` box in element `parent`.
    pub fn move_first_letter(&mut self, parent: NodeId, letter: Letter) {
        if let Some(l) = self.letters.get_mut(&parent) {
            *l = letter;
        }
    }

    /// The `::first-letter` boxes: what each is in, the box, and what's in it, in no order.
    pub fn first_letters(&self) -> impl Iterator<Item = (NodeId, NodeId, Letter)> + '_ {
        self.letters
            .iter()
            .filter_map(|(&p, &l)| Some((p, self.generated(p)[LETTER]?, l)))
    }

    /// The `::first-letter` box that has the start of text node `text`, and what's in it.
    pub fn letter_of(&self, text: NodeId) -> Option<(NodeId, Letter)> {
        if self.letters.is_empty() {
            return None;
        }
        self.ancestors(text)
            .find_map(|p| self.letters.get(&p).filter(|l| l.text == text).map(|&l| (p, l)))
            .and_then(|(p, l)| Some((self.generated(p)[LETTER]?, l)))
    }

    /// The letter in `node`, if it's a `::first-letter` box.
    pub fn first_letter(&self, node: NodeId) -> Option<Letter> {
        if self.letters.is_empty() {
            return None;
        }
        let p = self.get(node)?.parent?;
        self.letters
            .get(&p)
            .copied()
            .filter(|_| self.generated(p)[LETTER] == Some(node))
    }

    /// `node` and all that goes with it when it's removed: what's under it, and the generated boxes of each, which may
    /// have some of their own.
    pub fn with_generated(&self, node: NodeId) -> Vec<NodeId> {
        let mut all: Vec<NodeId> = self.descendants(node).collect();
        let mut at = 0;
        while self.has_generated()
            && let Some(&n) = all.get(at)
        {
            for g in self.generated(n).into_iter().flatten() {
                all.extend(self.descendants(g));
            }
            at += 1;
        }
        all
    }

    /// Whether `node` stands for an element's text in a `::first-line` (see [`LINE`]).
    pub fn is_first_line(&self, node: NodeId) -> bool {
        let owner = self.get(node).and_then(|n| n.parent());
        owner.is_some_and(|o| self.generated(o)[LINE] == Some(node))
    }

    /// `node`, or the element whose text it stands for in a `::first-line`.
    pub fn out_of_line(&self, node: NodeId) -> NodeId {
        match self.is_first_line(node) {
            true => self.node(node).parent().unwrap_or(node),
            false => node,
        }
    }

    /// How many bytes at the start of text node `node` are laid out in a `::first-letter` box rather than in its own
    /// place: 0 for nearly every text, without reading it.
    #[inline]
    pub fn letter_len(&self, node: NodeId) -> usize {
        match self.letters.is_empty() {
            true => 0,
            false => self.letter_len_of(node),
        }
    }

    #[inline(never)]
    fn letter_len_of(&self, node: NodeId) -> usize {
        let text = self.node(node).text().unwrap_or_default();
        let len = self.letter_of(node).map_or(0, |(_, l)| l.len);
        match text.is_char_boundary(len) {
            true => len,
            false => 0,
        }
    }

    /// The `::first-letter` box in element `parent`, and what it's rendered right before.
    #[inline]
    pub(super) fn letter_in(&self, parent: NodeId) -> Option<(NodeId, NodeId)> {
        if self.letters.is_empty() {
            return None;
        }
        Some((self.generated(parent)[LETTER]?, self.letters.get(&parent)?.before))
    }
}
