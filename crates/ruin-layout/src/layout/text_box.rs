//! `text-box-trim` and `text-box-edge`: which text leaf holds a block's first or last formatted line, and the edges
//! its lines are trimmed to (see [`crate::text::LineTrim`]).

use super::*;
use crate::style::computed::{BorderStyle, TextBoxEdge, TextEdge};
use crate::style::values::Length;
use crate::text::{LineTrim, TrimEdge};

/// How many leaves look around themselves for a trim before the page's styles are looked through for one.
const TRIM_LOOKS: u32 = 32;
/// [`Builder::trim_looks`] when no style asks for a trim.
const NONE_TRIMS: u32 = u32::MAX;

impl Builder<'_> {
    /// How a leaf of `owner`'s made of `run`, in its owner's font `font`, trims its lines: its first line's top
    /// when it's the first formatted line of a block asking for `trim-start` (its own owner, or a block it's first
    /// in with no padding or border between), its last line's bottom likewise for `trim-end`. The edges are the
    /// innermost such block's `text-box-edge`, in the owner's font (its root inline box's).
    pub(crate) fn leaf_trim(&mut self, owner: NodeId, run: &Run, font: FontId) -> LineTrim {
        if self.asks_no_trim(owner) {
            return LineTrim::default();
        }
        let start = self.trimmed(owner, run, false);
        let end = self.trimmed(owner, run, true);
        if start.is_none() && end.is_none() {
            return LineTrim::default();
        }
        let style = self.styles.get(owner).expect("owner style");
        let size = style.font_size;
        let e = self.engine.font_edges(font);
        let over = |edge: TextBoxEdge| match edge.over {
            TextEdge::Text | TextEdge::Alphabetic => TrimEdge::Metric(e.ascent * size),
            TextEdge::Cap => TrimEdge::Metric(e.cap_height * size),
            TextEdge::Ex => TrimEdge::Metric(e.x_height * size),
            TextEdge::Ideographic => TrimEdge::Metric(e.ideographic[0] * size),
            TextEdge::IdeographicInk => TrimEdge::Metric(e.ideographic_ink[0] * size),
            TextEdge::Ink => TrimEdge::Ink {
                fallback: e.ascent * size,
            },
        };
        let under = |edge: TextBoxEdge| match edge.under {
            TextEdge::Text | TextEdge::Cap | TextEdge::Ex => TrimEdge::Metric(e.descent * size),
            TextEdge::Alphabetic => TrimEdge::Metric(0.0),
            TextEdge::Ideographic => TrimEdge::Metric(e.ideographic[1] * size),
            TextEdge::IdeographicInk => TrimEdge::Metric(e.ideographic_ink[1] * size),
            TextEdge::Ink => TrimEdge::Ink {
                fallback: e.descent * size,
            },
        };
        LineTrim {
            start: start.map(over),
            end: end.map(under),
        }
    }

    /// Whether neither `owner` nor any element around it asks for a trim, as on most pages: a look up from it, without
    /// their children, says so. The next such leaf's look stops at one this one's went by.
    /// At the [`TRIM_LOOKS`]th, every style is looked through once: when none asks, no leaf after needs a look.
    pub(crate) fn asks_no_trim(&mut self, owner: NodeId) -> bool {
        if self.trim_looks == NONE_TRIMS {
            return true;
        }
        self.trim_looks += 1;
        if self.trim_looks == TRIM_LOOKS && !self.styles.any(|s| s.text_box.trim.start() || s.text_box.trim.end()) {
            self.trim_looks = NONE_TRIMS;
            return true;
        }
        for n in std::iter::once(owner).chain(self.tree.ancestors(owner)) {
            if self.untrimmed == Some(n) {
                return true;
            }
            let trim = self.styles.get(n).map(|s| s.text_box.trim);
            if trim.is_some_and(|t| t.start() || t.end()) {
                return false;
            }
        }
        // Past the element's parent, which its siblings share but the next card's leaves don't.
        self.untrimmed = self.tree.ancestors(owner).nth(1);
        true
    }

    /// The `text-box-edge` of the innermost block asking to trim the side of a leaf's lines that the start of
    /// its `run` (or its end) is on, if the leaf holds that block's first (or
    /// last) formatted line. When a box around asks, each box looked through is noted (see
    /// [`NodeInfo::trim_chain`]), the one that stops the walk too: a change to any of them lays the tree out again.
    fn trimmed(&mut self, owner: NodeId, run: &Run, end: bool) -> Option<TextBoxEdge> {
        let asks = |s: &ComputedStyle| {
            if end {
                s.text_box.trim.end()
            } else {
                s.text_box.trim.start()
            }
        };
        let wanted = std::iter::once(owner)
            .chain(self.tree.ancestors(owner))
            .any(|n| self.styles.get(n).is_some_and(asks));
        if !wanted {
            return None;
        }
        let (mut block, mut child) = (owner, None);
        let mut chain: Vec<usize> = Vec::new();
        let leads = |block, child: Option<NodeId>| match child {
            Some(child) => self.leads(block, child, end),
            None => self.run_leads(block, run, end),
        };
        let found = loop {
            let Some(style) = self.styles.get(block) else {
                break None;
            };
            chain.push(block.index());
            // Vertical lines are trimmed across, not up and down: Ruin leaves them.
            if style.writing_mode.is_vertical() || !leads(block, child) {
                break None;
            }
            if asks(style) {
                break Some(style.text_box.edge);
            }
            // Its padding or border comes between the line and any block around it; and trimming doesn't reach
            // through flex, grid or replaced boxes, or out of a box out of flow.
            let side = if end { 2 } else { 0 };
            let padded = !matches!(style.padding[side], Length::Px(0.0));
            let bordered = style.border_style[side] != BorderStyle::None && style.border_width[side] != Length::Px(0.0);
            let block_container = matches!(style.display.inner(), Display::Block | Display::FlowRoot);
            if padded
                || bordered
                || !block_container
                || style.display.is_inline_box()
                || style.float != Float::None
                || style.position.out_of_flow()
            {
                break None;
            }
            // A block in an inline element splits it. The block participates directly in the outer
            // block's flow, but text before or after it in any split ancestor can supply that edge's line.
            let mut parent = self.styles.box_parent(self.tree, block);
            while let Some(inline) = parent.filter(|&p| {
                self.styles
                    .get(p)
                    .is_some_and(|s| s.display.is_inline() && !beside_lines(s))
            }) {
                chain.push(inline.index());
                if !self.leads(inline, block, end) {
                    parent = None;
                    break;
                }
                block = inline;
                parent = self.styles.box_parent(self.tree, inline);
            }
            let Some(parent) = parent else { break None };
            if !self
                .styles
                .get(parent)
                .is_some_and(|p| matches!(p.display.inner(), Display::Block | Display::FlowRoot))
            {
                break None;
            }
            (block, child) = (parent, Some(block));
        };
        for n in chain {
            if let Some(info) = self.built.info.get_mut(n) {
                info.trim_chain = true;
            }
        }
        found
    }

    /// Whether `text-indent` indents the leaf of `block` (styled `style`) of `run`: the block's first
    /// line is in it.
    #[inline]
    pub(crate) fn indents(&self, block: NodeId, run: &Run, style: &ComputedStyle) -> bool {
        let spacing = style.text_spacing();
        (spacing.indent != 0.0 || spacing.indent_fraction != 0.0) && self.run_leads(block, run, false)
    }

    /// Whether `child` comes first (or with `end`, last) of `block`'s rendered children that hold a line or are
    /// boxes in its flow: floats, boxes out of flow and collapsible white space don't count.
    pub(crate) fn leads(&self, block: NodeId, child: NodeId, end: bool) -> bool {
        let counts = |n: NodeId| -> bool {
            match &self.tree.node(n).kind {
                NodeKind::Text(t) => {
                    let t = &t.as_bytes()[self.tree.letter_len(n)..];
                    let around = self.tree.node(n).parent().unwrap_or(block);
                    let collapses = self.styles.get(around).is_none_or(|s| {
                        matches!(
                            s.white_space.collapse,
                            WhiteSpaceCollapse::Collapse
                                | WhiteSpaceCollapse::PreserveBreaks
                                | WhiteSpaceCollapse::Discard
                        )
                    });
                    !(collapses && t.iter().all(|b| matches!(b, b' ' | b'\t' | b'\n' | b'\r' | b'\x0c')))
                }
                NodeKind::Element(_) => self.styles.get(n).is_some_and(|s| {
                    s.display != Display::None
                        && s.marker != Some(crate::style::lists::Position::Outside)
                        && s.float == Float::None
                        && !s.position.out_of_flow()
                }),
                NodeKind::Document => false,
            }
        };
        if end {
            // Nothing after it counts: a look from it forward, which stops at the first that does.
            !std::iter::successors(self.styles.next_laid(self.tree, child), |&n| {
                self.styles.next_laid(self.tree, n)
            })
            .any(counts)
        } else {
            self.styles.laid_in(self.tree, block).find(|&n| n == child || counts(n)) == Some(child)
        }
    }
}
