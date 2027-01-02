//! Reading a layout out again when nothing changed but the room there is, as each frame of a window's resize does: every
//! box and text is where it was in the last readout's lists, so only their places and sizes are read, in the order the
//! last whole readout noted ([`Steps`]).

use super::*;

/// What [`Walk::collect`] read, box by box and text by text, when that's all there was to it: no part of it moved into
/// columns, turned, or listed for its gaps, table or marks.
#[derive(Default)]
pub(crate) struct Steps {
    list: Vec<Step>,
    /// Whether the list has all that reading out takes.
    whole: bool,
    /// The layouter's pass it's for, whose result has the boxes and texts it says.
    pub(crate) pass: u64,
}

/// A box or a text read out.
#[derive(Clone, Copy)]
struct Step {
    node: u32,
    /// The box it's placed from, by its index in the result's boxes, or with [`TEXT`] the text, or [`PAGE`]. Below them,
    /// [`REACHES`] and [`INSIDE_REACHES`].
    from: u32,
}

/// What [`Step::from`] has beside an index.
const TEXT: u32 = 1 << 31;
/// It may be the page's bottom (see [`Walk::reach`]).
const REACHES: u32 = 1 << 30;
/// Text in it may be.
const INSIDE_REACHES: u32 = 1 << 29;
const INDEX: u32 = INSIDE_REACHES - 1;
/// The index that stands for the page's corner.
const PAGE: u32 = INDEX;

/// Where what's in box `index` is placed from.
pub(crate) fn from_box(index: usize) -> u32 {
    index as u32
}

/// Where the inline boxes in text `index` are.
pub(crate) fn from_text(index: usize) -> u32 {
    index as u32 | TEXT
}

/// Where the page's own boxes are.
pub(crate) const FROM_PAGE: u32 = PAGE;

impl Steps {
    /// Starts noting the readout of `boxes`, if it's one that can be read again.
    pub(crate) fn start(&mut self, boxes: &Boxes) {
        self.list.clear();
        self.whole = boxes.only_placed();
    }

    /// Notes box or text `node`, placed from `from`, and whether it and the text in it may be the page's bottom.
    #[inline]
    pub(crate) fn note(&mut self, node: crate::flow::NodeId, from: u32, reaches: bool, inside: bool) {
        self.whole &= (from & INDEX) < PAGE || from == PAGE;
        let bits = if reaches { REACHES } else { 0 } | if inside { INSIDE_REACHES } else { 0 };
        self.list.push(Step {
            node: usize::from(node) as u32,
            from: from | bits,
        });
    }

    /// Notes that what's read takes more than the list says.
    #[inline]
    pub(crate) fn part(&mut self) {
        self.whole = false;
    }

    /// Settles whether the list has all of the readout that made `out`.
    pub(crate) fn finish(&mut self, out: &LayoutResult) {
        self.whole &= out.faded.is_empty() && out.continuations.is_empty();
        debug_assert!(
            !self.whole || (out.gaps.is_empty() && out.tables.is_empty() && self.list.len() >= out.boxes.len())
        );
    }

    /// Whether a layout of the same boxes and texts as pass `pass`'s can be read out by the list.
    pub(crate) fn hold(&self, pass: u64) -> bool {
        self.whole && self.pass == pass
    }
}

impl Walk<'_> {
    /// Reads out what `steps` says into a result that has the last one's lists of items, whose boxes are `last`.
    pub(crate) fn again(&mut self, steps: &Steps, last: &[BoxLayout]) {
        let boxes = self.boxes;
        for s in &steps.list {
            let node = crate::flow::NodeId::from(s.node as usize);
            let at = (s.from & INDEX) as usize;
            let (x, y) = if s.from & TEXT != 0 {
                let r = self.out.texts[at].rect;
                (r.x, r.y)
            } else if at == PAGE as usize {
                (0.0, 0.0)
            } else {
                let r = self.out.boxes[at].rect;
                (r.x, r.y)
            };
            let l = boxes.layout(node);
            let rect = Rect::new(x + l.location.x, y + l.location.y, l.size.width, l.size.height);
            if s.from & REACHES != 0 {
                self.bottom = self.bottom.max(rect.bottom() + l.margin.bottom.max(0.0));
            }
            self.clipped = s.from & INSIDE_REACHES == 0;
            let kind = boxes.kind(node);
            if let Kind::Text(i) = kind {
                self.give_room(i as usize, boxes.parent(node).and_then(|p| self.room_in(p)));
                self.text(i as usize, rect, false, None);
                continue;
            }
            let was = &last[self.out.boxes.len()];
            let border = [l.border.top, l.border.right, l.border.bottom, l.border.left];
            let padding = [l.padding.top, l.padding.right, l.padding.bottom, l.padding.left];
            self.out.boxes.push(BoxLayout {
                node: was.node,
                rect,
                border,
                padding,
                children: was.children.clone(),
            });
            if let Kind::TextBox(_, leaf) = kind {
                let leaf = leaf as usize;
                let content = rect.inset(border).inset(padding);
                match self.leaves[leaf].place {
                    None => self.text(leaf, content, true, None),
                    Some(place) => self.flex_text(leaf, content, place, None),
                };
            }
        }
    }

    /// The height of the content box of `node`, when a text alone is in it: an anonymous child as tall as its lines,
    /// which has that room when it's fitted to a box that clips.
    pub(crate) fn room_in(&self, node: crate::flow::NodeId) -> Option<f32> {
        match self.boxes.kids_of(node) {
            [only] if matches!(self.boxes.kind(*only), Kind::Text(_)) => {
                let l = self.boxes.own_layout(node);
                Some(l.size.height - l.padding.top - l.padding.bottom - l.border.top - l.border.bottom)
            }
            _ => None,
        }
    }

    /// Notes the room leaf `i`'s text has, if that's one that asks.
    pub(crate) fn give_room(&mut self, i: usize, room: Option<f32>) {
        if let Some(rare) = &mut self.leaves[i].rare {
            rare.room = room;
        }
    }
}

impl LayoutResult {
    /// Makes this the lists of `last`, a layout of the same boxes and texts, for [`Walk::again`] to place them in.
    pub(crate) fn as_shaped(&mut self, last: &LayoutResult) {
        self.shape = last.shape;
        self.items.clone_from(&last.items);
        self.top = last.top.clone();
        self.by_node.clone_from(&last.by_node);
    }

    /// Whether this was read out by the lists of `other`, the layout before it: the same boxes and texts, each with
    /// the index and the children it has there.
    #[doc(hidden)]
    pub fn same_shape(&self, other: &LayoutResult) -> bool {
        self.shape != self.pass && self.shape == other.shape
    }
}
