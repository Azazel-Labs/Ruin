//! Inline boxes in text: how each is lined up in its line, and lines of nothing but one, such as a button's under a
//! paragraph, of which a page has many alike.

use super::*;
use crate::style::computed::VerticalAlign;

/// What the text of a line of nothing but an inline box depends on, besides whose it is: the computed styles of its
/// block and the box, by their addresses, and whether it's the first in its block.
pub(crate) type BoxLineKey = (usize, usize, bool);

/// The text of the last line of nothing but an inline box.
pub(crate) struct BoxLine {
    pub(crate) key: BoxLineKey,
    pub(crate) line: LeafContent,
}

impl Builder<'_> {
    /// The key of `owner`'s leaf of `run`, when the run is an inline box alone and the leaf depends on nothing else.
    pub(crate) fn box_line_key(&mut self, owner: NodeId, run: (NodeId, NodeId)) -> Option<BoxLineKey> {
        if run.0 != run.1 || self.math.is_some() {
            return None;
        }
        let (block, inline) = (self.styles.get(owner)?, self.styles.get(run.0)?);
        if !inline.display.is_inline_box() || !joins_runs(inline) || !self.asks_no_trim(owner) {
            return None;
        }
        let first = self.tree.rendered(owner).next() == Some(run.0);
        let at = |s: &ComputedStyle| std::ptr::from_ref(s) as usize;
        Some((at(block), at(inline), first))
    }

    /// `owner`'s leaf of inline box `node` alone, as [`Builder::leaf_content`] would make it, when the last such leaf
    /// was alike: as that one is, but for whose it is.
    pub(crate) fn box_line(&mut self, key: BoxLineKey, owner: NodeId, node: NodeId) -> Option<LeafContent> {
        let last = self.box_line.as_ref().filter(|l| l.key == key)?.line.clone();
        let mut content = self.spare_content();
        let c = Arc::get_mut(&mut content).expect("not shared");
        c.clone_from(&last.content);
        c.run_styles.iter_mut().for_each(|s| s.node = owner);
        self.scratch.clear();
        self.scratch.objects.push(node);
        Some(LeafContent { content, ..last })
    }

    /// An element's own `vertical-align` (`style`), against its parent's baseline and font (`parent`): for an
    /// inline box (`boxed`), with the shares of its height left to when it's sized; for an element of text, worked
    /// out in its own font.
    pub(crate) fn own_align(&mut self, style: &ComputedStyle, parent: &ComputedStyle, boxed: bool) -> RunAlign {
        let size = parent.font_size;
        let mut a = RunAlign::default();
        match style.vertical_align {
            VerticalAlign::Baseline => {}
            VerticalAlign::Sub => a.raise = -size / 5.0,
            VerticalAlign::Super => a.raise = size / 3.0,
            VerticalAlign::Px(px) => a.raise = px,
            VerticalAlign::Percent(p) => a.raise = p / 100.0 * self.line_metrics(style).2,
            // Half an x-height of the parent's font above the baseline.
            VerticalAlign::Middle => {
                let font = self.engine.choose_for(parent).font;
                a.raise = self.engine.font_edges(font).x_height / 2.0 * size;
                a.ascent = -0.5;
                a.descent = 0.5;
            }
            VerticalAlign::TextTop => {
                a.raise = self.line_metrics(parent).0;
                a.ascent = -1.0;
            }
            VerticalAlign::TextBottom => {
                a.raise = -self.line_metrics(parent).1;
                a.descent = 1.0;
            }
            VerticalAlign::Top => a.edge = Edge::Top,
            VerticalAlign::Bottom => a.edge = Edge::Bottom,
        }
        if !boxed && (a.ascent != 0.0 || a.descent != 0.0) {
            let (ascent, descent, _) = self.line_metrics(style);
            a.raise += a.ascent * ascent + a.descent * descent;
            (a.ascent, a.descent) = (0.0, 0.0);
        }
        a
    }
}
