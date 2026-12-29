//! Telling that a grid's items fit their columns without measuring how narrow each may be: a box whose every line fits
//! unbroken may surely be that narrow.

use super::view::{Measure, View};
use super::*;

/// How much room to spare an item is left before it's taken to fit without being measured, well past what rounding
/// puts its width out by.
const SPARE: f32 = 0.5;

/// How deep in an item its boxes are looked through.
const DEEP: usize = 8;

impl<M: Measure> View<'_, M> {
    /// The width of the fr share from which every item of grid `n` surely fits in one, if that's been worked out since
    /// anything in the grid last changed (see [`Boxes::unstretch`]).
    pub(crate) fn fits_from(&self, n: NodeId) -> f32 {
        self.node(n).stretch_from
    }

    /// Keeps that no item of grid `n` may need more than `least`.
    pub(crate) fn keep_fits_from(&mut self, n: NodeId, least: f32) {
        self.boxes.nodes[index(n)].stretch_from = least + SPARE;
    }

    /// A width that box `k`'s min-content width is surely no more than, when there's one within `room` and it's
    /// quickly told: that of its widest line, unbroken, with its edges. That's so of a block of blocks, of text, and of
    /// lines of one inline box alone. `None` says nothing.
    ///
    /// Text that has changed is left to be measured, which keeps what it answers (see [`Boxes::watch`]): what the
    /// grid's columns are shared out by.
    pub(crate) fn surely_within(&mut self, k: NodeId, room: f32) -> Option<f32> {
        if self.boxes.vertical || self.boxes.floaters > 0 {
            return None;
        }
        let widest = self.unbroken(k, DEEP)?;
        (widest + SPARE <= room).then_some(widest)
    }

    /// Box `k`'s width with every line in it unbroken: see [`View::surely_within`].
    fn unbroken(&mut self, k: NodeId, deep: usize) -> Option<f32> {
        use crate::flow::{Contain, Dimension, Display, LengthPercentageAuto};
        let node = self.node(k);
        let (kind, len) = (node.kind, node.len as usize);
        if len == 0 && node.watched {
            return None;
        }
        // A text leaf's style is the default.
        let across = if let Kind::Text(_) = kind {
            0.0
        } else {
            let style = self.boxes.style_at(k);
            let own = style.size.width == Dimension::auto() || style.size.width == Dimension::fit_content();
            let unlimited = LengthPercentageAuto::auto();
            if !own
                || style.position.is_out_of_flow()
                || style.min_size.width != unlimited
                || style.max_size.width != unlimited
                || style.item == crate::flow::ItemKind::Replaced
                || style
                    .contain
                    .intersects(Contain::INLINE_SIZE.union(Contain::BLOCK_SIZE))
                || len > 0 && !matches!(kind, Kind::TextBox(..)) && style.display != Display::Block
            {
                return None;
            }
            fixed_edges(style)?.1
        };
        if len == 0 {
            return Some(across + self.measure.unbroken(kind)?);
        }
        let mut widest = 0.0f32;
        if let Kind::Text(_) | Kind::TextBox(..) = kind {
            let edges = self.measure.box_alone(kind)?;
            let &[b] = self.boxes.kids_of(k) else {
                return None;
            };
            widest = edges + self.unbroken_outer(b, deep)?;
        } else {
            if self.boxes.multicol(k).is_some()
                || self.boxes.is_table(k)
                || self.boxes.is_math(k)
                || self.boxes.ruby(k).is_some()
                || self.boxes.custom(k).is_some()
            {
                return None;
            }
            for i in 0..len {
                let c = self.boxes.kids_of(k)[i];
                if self.boxes.style_at(c).display != Display::None {
                    widest = widest.max(self.unbroken_outer(c, deep)?);
                }
            }
        }
        Some(across + widest)
    }

    /// [`View::unbroken`] of a box in another, with its margins.
    fn unbroken_outer(&mut self, k: NodeId, deep: usize) -> Option<f32> {
        let mut margins = 0.0;
        if !matches!(self.node(k).kind, Kind::Text(_)) {
            let m = self.boxes.style_at(k).margin;
            for side in [m.left.into_raw(), m.right.into_raw()] {
                match tag(side) {
                    LENGTH => margins += side.value(),
                    AUTO => {}
                    _ => return None,
                }
            }
        }
        Some(margins + self.unbroken(k, deep.checked_sub(1)?)?)
    }
}
