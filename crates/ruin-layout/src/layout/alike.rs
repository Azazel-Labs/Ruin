//! Leaves alike but for their text or whose they are, of which a page has many (each card's label, and the button on a
//! line of its own): how their text is set is worked out once for them all. And how each inline box is lined up in its
//! line.

use super::*;
use crate::style::computed::VerticalAlign;

/// What a leaf of one plain text, or of nothing but an inline box, depends on besides its characters and whose it is:
/// the computed styles of its block and of the box (0 for a text), by their addresses, and whether it's the first in
/// its block.
pub(crate) type AlikeKey = (usize, usize, bool);

/// A leaf that others may be like.
pub(crate) struct Alike {
    pub(crate) key: AlikeKey,
    pub(crate) leaf: LeafContent,
}

/// How many leaves unlike each other are kept: about as many as a card, a row or a form's line has.
const KEPT: usize = 8;

impl Builder<'_> {
    /// The key of `owner`'s leaf of `run`, when the run is one plain text or an inline box alone and the leaf depends
    /// on nothing else.
    pub(crate) fn alike_key(&mut self, owner: NodeId, run: (NodeId, NodeId)) -> Option<AlikeKey> {
        if run.0 != run.1 || self.math.is_some() {
            return None;
        }
        let block = self.styles.get(owner)?;
        let at = |s: &ComputedStyle| std::ptr::from_ref(s) as usize;
        let inline = match &self.tree.node(run.0).kind {
            // Text that no white-space rule or case changes, so it's in the leaf as it's written.
            NodeKind::Text(t) => {
                let as_written = block.text_transform == TextTransform::None
                    && block.white_space.collapse != WhiteSpaceCollapse::Discard
                    && plain_text(t.as_bytes());
                if !as_written {
                    return None;
                }
                0
            }
            _ => {
                let inline = self.styles.get(run.0)?;
                if !inline.display.is_inline_box() || !joins_runs(inline) {
                    return None;
                }
                at(inline)
            }
        };
        if !self.asks_no_trim(owner) {
            return None;
        }
        let first = self.tree.rendered(owner).next() == Some(run.0);
        Some((at(block), inline, first))
    }

    /// `owner`'s leaf of `node` alone, as [`Builder::leaf_content`] would make it, when one of the last few was alike:
    /// as that one is, but for its text and whose it is.
    pub(crate) fn alike(&mut self, key: AlikeKey, owner: NodeId, node: NodeId) -> Option<LeafContent> {
        let k = self.alikes.iter().position(|l| l.key == key)?;
        let mut content = self.spare_content();
        let c = Arc::get_mut(&mut content).expect("not shared");
        let last = &self.alikes[k].leaf;
        c.runs.clone_from(&last.content.runs);
        c.run_styles.clone_from(&last.content.run_styles);
        c.run_styles.iter_mut().for_each(|s| s.node = owner);
        c.spans.clear();
        c.text.clear();
        self.scratch.clear();
        match &self.tree.node(node).kind {
            NodeKind::Text(t) => {
                c.text.push_small(t);
                c.runs[0].range = 0..t.len();
            }
            _ => {
                c.text.push_str(&last.content.text);
                self.scratch.objects.push(node);
            }
        }
        Some(LeafContent {
            content,
            ..last.clone()
        })
    }

    /// Keeps `leaf` for those after it that are alike, in place of the oldest kept.
    pub(crate) fn keep_alike(&mut self, key: AlikeKey, leaf: LeafContent) {
        if self.alikes.len() == KEPT {
            self.alikes.remove(0);
        }
        self.alikes.push(Alike { key, leaf });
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
