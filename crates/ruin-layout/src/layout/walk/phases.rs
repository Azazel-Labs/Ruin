//! What of a block goes over what of the next, where they overlap, as CSS 2.2's appendix E has it: a stacking context
//! draws the backgrounds and borders of all the blocks in it first, however deep, then their floats, then their text and
//! what's in its lines, and then what's positioned.
//!
//! A box's items are drawn with it, so what's drawn after the blocks beside it isn't among its own: it goes up to the box
//! that holds them all ([`Walk::sheds`]). Floats go up from every block they're in, as they reach out of it. What else
//! there is does only from the blocks in one where a negative margin lets them overlap ([`Walk::pulled`]): on every
//! other page the order can't be seen, and what's in a block is drawn, and updated, with it.

use super::*;
use crate::flow::{self, CompactLength, LengthPercentageAuto};
use crate::style::computed::{Display, drawn_whole};

/// How far down the first and last blocks in a block are looked at for a margin that comes out of it.
const DEEPEST: usize = 32;

/// When a box in flow is drawn in the stacking context it's in, among what's in flow there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Phase {
    /// A block's background and border, or a block that's drawn whole.
    Block,
    Float,
    /// Text, and the boxes in its lines.
    Inline,
}

impl Boxes {
    /// Whether any box may have a margin that [pulls](pulls) it over another.
    pub(crate) fn has_pulls(&self) -> bool {
        self.pulls > 0
    }
}

/// Whether a margin is one that pulls a box over what's beside it: by more than the pixel that a border may be laid over
/// another with. One worked out from a percentage and a length isn't looked into.
#[inline]
fn negative(m: LengthPercentageAuto) -> bool {
    let m = m.into_raw();
    match m.tag() {
        CompactLength::LENGTH_TAG => m.value() < -1.0,
        CompactLength::PERCENT_TAG => m.value() < 0.0,
        _ => false,
    }
}

/// Whether a box with this style may be over what comes before or after it, or under it: it has a negative margin up or
/// down, or any way if it floats.
#[inline]
pub(crate) fn pulls(s: &flow::Style) -> bool {
    let m = &s.margin;
    negative(m.top) || negative(m.bottom) || (s.float != flow::Float::None && (negative(m.left) || negative(m.right)))
}

impl Walk<'_> {
    /// Whether what's in `n` may overlap for a negative margin: blocks one of which has one, or anything in a page with
    /// floats, which reach out of the blocks they're in.
    pub(crate) fn pulled(&self, n: flow::NodeId) -> bool {
        let boxes = self.boxes;
        boxes.has_pulls()
            && boxes.style(n).display == flow::Display::Block
            && (boxes.has_floats()
                || boxes.kids_of(n).iter().any(|&k| {
                    !boxes.out_of_flow(k)
                        && !matches!(boxes.kind(k), Kind::Text(_))
                        && (pulls(boxes.style(k)) || self.pulls_out(k, false) || self.pulls_out(k, true))
                }))
    }

    /// Whether the first block in `n`, or the first in that and so on, has a negative margin at its top, which may be `n`'s
    /// own; or the last ones at their bottoms. Or any in `n` has one at its top, which may be more than all that's over it.
    fn pulls_out(&self, mut n: flow::NodeId, last: bool) -> bool {
        let boxes = self.boxes;
        for depth in 0..DEEPEST {
            if boxes.style(n).display != flow::Display::Block || matches!(boxes.kind(n), Kind::Text(_)) {
                return false;
            }
            let kids = boxes.kids_of(n);
            let in_flow = |k: &&flow::NodeId| !boxes.out_of_flow(**k);
            if depth == 0
                && !last
                && (kids.iter().filter(in_flow))
                    .any(|&k| !matches!(boxes.kind(k), Kind::Text(_)) && negative(boxes.style(k).margin.top))
            {
                return true;
            }
            let next = match last {
                true => kids.iter().rev().find(in_flow),
                false => kids.iter().find(in_flow),
            };
            let Some(&next) = next else { return false };
            let m = &boxes.style(next).margin;
            if negative(if last { m.bottom } else { m.top }) {
                return true;
            }
            n = next;
        }
        false
    }

    /// Whether `child` of `node`, with style `s`, is a block in flow that's drawn a part at a time: nothing about it has
    /// what's in it drawn with it, or moved, faded or clipped by itself. Its `z-index` counts if `z`.
    pub(super) fn is_plain_block(
        &self,
        node: flow::NodeId,
        child: flow::NodeId,
        s: Option<&ComputedStyle>,
        z: bool,
    ) -> bool {
        let boxes = self.boxes;
        let (Some(s), Kind::Element(_) | Kind::TextBox(..)) = (s, boxes.kind(child)) else {
            return false;
        };
        let block = match s.display {
            Display::Block | Display::ListItem | Display::FlowRoot | Display::ListItemFlowRoot => true,
            Display::Inline => matches!(boxes.table_mark(child), Some(TableMark::Split { .. })),
            _ => false,
        };
        // An item of a flex row or a grid is drawn as an inline block is, with all that's in it.
        block
            && !matches!(boxes.style(node).display, flow::Display::Flex | flow::Display::Grid)
            && s.float == Float::None
            && self.lets_up(child, s, z)
            && boxes.style(child).display == flow::Display::Block
            && !self.is_only_block(node)
    }

    /// Whether what's positioned in `child`, with style `s`, may be drawn further out: nothing about it has what's in it
    /// drawn with it. Its `z-index` counts if `z`.
    pub(super) fn lets_up(&self, child: flow::NodeId, s: &ComputedStyle, z: bool) -> bool {
        let boxes = self.boxes;
        let (Kind::Element(dom) | Kind::TextBox(dom, _)) = boxes.kind(child) else {
            return false;
        };
        Holds::of(Some(s), z) == Holds::Nothing
            && !drawn_whole(s)
            && !self.claims.apart(child)
            && !self.claims.raised(child)
            && boxes.multicol(child).is_none()
            && boxes.custom(child).is_none()
            && self.tree.is_some_and(|t| t.get(dom).is_some_and(|n| !n.placed))
    }

    /// Whether `node` is the page with nothing but its root element in it, or that with nothing but the `body`: no block
    /// is beside what's in it.
    fn is_only_block(&self, node: flow::NodeId) -> bool {
        let boxes = self.boxes;
        boxes.kids_of(node).len() == 1
            && match boxes.kind(node) {
                Kind::Document => true,
                _ => (boxes.parent(node))
                    .is_some_and(|p| matches!(boxes.kind(p), Kind::Document) && boxes.kids_of(p).len() == 1),
            }
    }

    /// When `item`, in flow, is drawn. One that's positioned stays where it is.
    fn phase(&self, item: &Item) -> Phase {
        let Item::Box(b) = *item else { return Phase::Inline };
        let Some(s) = self.styles.get(self.out.boxes[b].node) else {
            return Phase::Block;
        };
        if s.position.positioned() {
            Phase::Block
        } else if s.float != Float::None {
            Phase::Float
        } else if (s.display.is_inline() || s.display.is_inline_box())
            && !matches!(self.out.table_mark(b), Some(TableMark::Split { .. }))
        {
            Phase::Inline
        } else {
            Phase::Block
        }
    }

    /// Takes what isn't drawn with a block out of its `items`, the last read, up to the box it's in: its floats, and
    /// with `all` everything but the blocks in it. Returns those left.
    pub(super) fn shed(&mut self, items: Range<u32>, all: bool) -> Range<u32> {
        debug_assert_eq!(items.end as usize, self.out.items.len());
        let mut to = items.start;
        for k in items.clone() {
            let item = self.out.items[k as usize];
            let goes = match self.phase(&item) {
                Phase::Block => false,
                Phase::Float => true,
                Phase::Inline => all,
            };
            if goes {
                self.flow.push(item);
            } else {
                self.out.items[to as usize] = item;
                to += 1;
            }
        }
        self.out.items.truncate(to as usize);
        items.start..to
    }

    /// Puts what was read in flow from `from` on in the order it's drawn in: blocks, floats, and text with what's in its
    /// lines.
    pub(super) fn order_phases(&mut self, from: usize) {
        let mut items = std::mem::take(self.flow);
        items[from..].order_by_key(|i| self.phase(i) as u8);
        *self.flow = items;
    }

    /// Puts a table's columns, read in flow from `from` on, before its rows, whose backgrounds and text are drawn over
    /// theirs wherever they are in it.
    pub(super) fn columns_first(&mut self, from: usize) {
        let (styles, out) = (self.styles, &*self.out);
        let after = |item: &Item| match *item {
            Item::Box(b) => !(styles.get(out.boxes[b].node))
                .is_some_and(|s| matches!(s.display, Display::TableColumn | Display::TableColumnGroup)),
            Item::Text(_) => true,
        };
        let items = &mut self.flow[from..];
        if !items.is_sorted_by_key(after) {
            items.order_by_key(after);
        }
    }

    /// Where a box's own text goes among its `items`, whose blocks and floats are drawn under it.
    pub(super) fn text_place(&self, items: Range<u32>) -> usize {
        let list = &self.out.items[items.start as usize..items.end as usize];
        let under = |i: &&Item| match **i {
            Item::Box(b) => {
                self.phase(i) != Phase::Inline
                    && self
                        .styles
                        .get(self.out.boxes[b].node)
                        .is_none_or(|s| !s.position.positioned())
            }
            Item::Text(_) => false,
        };
        items.start as usize + list.iter().take_while(under).count()
    }
}
