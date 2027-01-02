//! How far a scroll container's content reaches, kept between layouts that change in place, so that a few boxes
//! laid out again in a long list don't mean reading every box in it again.

use crate::dom::NodeId;
use crate::layout::{BoxLayout, Item, LayoutResult, TextLayout};
use crate::style::computed::{Display, Overflow};
use crate::style::{ComputedStyle, Styles};

/// Past this many boxes and texts laid out again, a container's content is read afresh.
const MOST_CHANGED: usize = 64;

/// What [`Extent::measure`] keeps of what it read.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Keep {
    Nothing,
    /// What a change in place needs.
    Parts,
}

/// What a scroll container's scrollable overflow reaches in a layout: the boxes and text it holds, but not what
/// a box inside clips. Kept with which items reach furthest and which items it counts, a layout changed in place
/// is taken in from what changed alone.
#[derive(Debug)]
pub(crate) struct Extent {
    pub node: NodeId,
    right: f32,
    bottom: f32,
    /// The item that reaches furthest on each axis, or `None` when none reaches past the padding box's start.
    right_by: Option<Item>,
    bottom_by: Option<Item>,
    /// The boxes and texts it counts, by index, as bits.
    boxes: Vec<u64>,
    texts: Vec<u64>,
    /// The end padding that comes after its own lines, across and down.
    after: [f32; 2],
    /// Whether it was measured, as a scroll container, in the layout it's kept for.
    valid: bool,
    /// Whether a box in it clips one way alone.
    one_way: bool,
    /// How many changes in place it took in.
    #[cfg(test)]
    pub updates: usize,
}

impl Extent {
    pub fn new(node: NodeId) -> Extent {
        Extent {
            node,
            right: 0.0,
            bottom: 0.0,
            right_by: None,
            bottom_by: None,
            boxes: Vec::new(),
            texts: Vec::new(),
            after: [0.0; 2],
            valid: false,
            one_way: false,
            #[cfg(test)]
            updates: 0,
        }
    }

    /// How far it scrolls on each axis in `layout`, reading everything it holds; `None` when it isn't a scroll
    /// container. With [`Keep::Parts`], it keeps what it needs to take in a change in place (see [`Extent::update`]).
    pub fn measure(&mut self, styles: &Styles, layout: &LayoutResult, keep: Keep) -> Option<(f32, f32)> {
        let keep = keep == Keep::Parts;
        (self.valid, self.one_way) = (false, false);
        let style = styles.get(self.node)?;
        if !crate::paint::scrolls(style) {
            return None;
        }
        let b = layout.box_of(self.node)?;
        let pad = b.padding_box();
        (self.right, self.bottom, self.right_by, self.bottom_by) = (pad.x, pad.y, None, None);
        if keep {
            for (bits, len) in [
                (&mut self.boxes, layout.boxes.len()),
                (&mut self.texts, layout.texts.len()),
            ] {
                bits.clear();
                bits.resize(len.div_ceil(64), 0);
            }
        }
        // The lines of a flex or grid container are in items, whose boxes the layout counts.
        self.after = match style.display {
            _ if layout.past_content(self.node).is_none() => [0.0; 2],
            Display::Flex
            | Display::InlineFlex
            | Display::Grid
            | Display::InlineGrid
            | Display::GridLanes
            | Display::InlineGridLanes => [0.0; 2],
            _ => [b.padding[1], b.padding[2]],
        };
        self.walk(styles, layout, layout.children(b), keep);
        self.valid = keep && !self.one_way;
        Some(range(style, layout, b, self.right, self.bottom))
    }

    /// Takes in a change to `layout` made in place, in the tree it was measured in: the boxes in `moved` and the
    /// texts in `texts` were laid out again, and nothing was restyled. Returns how far it scrolls now, or `None`
    /// when it has to be measured again: it wasn't kept, it moved itself, too much changed, or an item that
    /// reached furthest on an axis reaches less far now.
    pub fn update(
        &mut self,
        styles: &Styles,
        layout: &LayoutResult,
        moved: &[NodeId],
        texts: &[usize],
    ) -> Option<(f32, f32)> {
        if !self.valid || moved.len() + texts.len() > MOST_CHANGED || moved.contains(&self.node) {
            return None;
        }
        self.valid = false;
        // An item that reached furthest and now falls short is caught before another passes it; once one has,
        // what it reached before doesn't matter.
        for &n in moved {
            let i = layout.box_index(n)?;
            if counts(&self.boxes, i)? {
                let r = layout.boxes[i].rect;
                self.retake(Item::Box(i), r.right(), r.bottom())?;
            }
        }
        for &t in texts {
            let text = layout.texts.get(t)?;
            if counts(&self.texts, t)? {
                let (right, bottom) = self.text_reach(text);
                self.retake(Item::Text(t), right, bottom)?;
            }
        }
        self.valid = true;
        #[cfg(test)]
        {
            self.updates += 1;
        }
        let style = styles.get(self.node)?;
        let b = layout.box_of(self.node)?;
        Some(range(style, layout, b, self.right, self.bottom))
    }

    /// Takes in where `item`, laid out again, reaches now; `None` when it reached furthest on an axis and no
    /// longer does, so what reaches furthest isn't known.
    fn retake(&mut self, item: Item, right: f32, bottom: f32) -> Option<()> {
        let short = |by: Option<Item>, was: f32, now: f32| by == Some(item) && (now < was || now.is_nan());
        if short(self.right_by, self.right, right) || short(self.bottom_by, self.bottom, bottom) {
            return None;
        }
        self.take(item, right, bottom);
        Some(())
    }

    fn take(&mut self, item: Item, right: f32, bottom: f32) {
        if right > self.right {
            (self.right, self.right_by) = (right, Some(item));
        }
        if bottom > self.bottom {
            (self.bottom, self.bottom_by) = (bottom, Some(item));
        }
    }

    /// How far a text reaches: its lines may be wider than its box, and the container's own have its end padding after
    /// them.
    fn text_reach(&self, t: &TextLayout) -> (f32, f32) {
        let (mut right, mut bottom) = (t.rect.right(), t.rect.bottom());
        if t.turn().is_some() {
            // Vertical text's lines run down its box.
            bottom = bottom.max(t.rect.y + t.paragraph.content_width);
        } else {
            right = right.max(t.rect.x + t.paragraph.content_width);
        }
        if t.owner == self.node {
            (right, bottom) = (right + self.after[0], bottom + self.after[1]);
        }
        (right, bottom)
    }

    fn walk(&mut self, styles: &Styles, layout: &LayoutResult, items: &[Item], keep: bool) {
        for &item in items {
            match item {
                Item::Box(i) => {
                    let b = &layout.boxes[i];
                    if keep {
                        self.boxes[i / 64] |= 1 << (i % 64);
                    }
                    self.take(item, b.rect.right(), b.rect.bottom());
                    match styles.get(b.node).map_or([false; 2], ComputedStyle::clip_axes) {
                        [false, false] => self.walk(styles, layout, layout.children(b), keep),
                        [true, true] => {}
                        // What's in it reaches out one way alone. That isn't kept item by item, so a change
                        // measures it all again.
                        [x, _] => {
                            let mut inside = Extent::new(b.node);
                            inside.walk(styles, layout, layout.children(b), false);
                            if x {
                                self.take(item, self.right, inside.bottom);
                            } else {
                                self.take(item, inside.right, self.bottom);
                            }
                            self.one_way = true;
                        }
                    }
                }
                Item::Text(t) => {
                    if keep {
                        self.texts[t / 64] |= 1 << (t % 64);
                    }
                    let (right, bottom) = self.text_reach(&layout.texts[t]);
                    self.take(item, right, bottom);
                }
            }
        }
    }
}

/// Whether bit `i` is set; `None` past the end.
fn counts(bits: &[u64], i: usize) -> Option<bool> {
    Some(bits.get(i / 64)? & (1 << (i % 64)) != 0)
}

/// How far box `b`, styled `style`, scrolls with content reaching `right` and `bottom`: to that, and to its end padding
/// past what's in its flow, clear of its scrollbars, on each axis that scrolls. What's over by less than browsers can measure is only rounding,
/// and doesn't scroll.
fn range(style: &ComputedStyle, layout: &LayoutResult, b: &BoxLayout, right: f32, bottom: f32) -> (f32, f32) {
    let pad = b.padding_box();
    let bars = layout.end_bars(b.node);
    let past = [right - pad.right() + bars[0], bottom - pad.bottom() + bars[1]];
    let past = match layout.past_content(b.node) {
        Some(flow) => [past[0].max(flow[0]), past[1].max(flow[1])],
        // Where what's in its flow ends isn't known, so the padding is after everything.
        None => [past[0] + b.padding[1], past[1] + b.padding[2]],
    };
    let axis = |o: Overflow, over: f32| if o.scrolls() && over >= 1.0 / 64.0 { over } else { 0.0 };
    (axis(style.overflow_x, past[0]), axis(style.overflow_y, past[1]))
}
