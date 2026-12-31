//! How far up an inline element sits from its line's baseline: by its `vertical-align`, and those of the elements it's in.

use super::*;
use crate::dom::LINE;
use crate::layout::{AlignOf, Edge, own_align};
use crate::style::computed::VerticalAlign;

/// How far an inline element's baseline is above its line's.
#[derive(Default)]
pub(crate) struct Raised {
    by: f32,
    /// In an element at the top or bottom of its line, which is as far up as the line is tall: how far on each line
    /// its text is on, by the line's first glyph.
    lines: Vec<(usize, f32)>,
}

impl Raised {
    /// How far on `line`.
    pub(crate) fn on(&self, line: &Line) -> f32 {
        self.lines
            .iter()
            .find(|(at, _)| *at == line.glyphs.start)
            .map_or(self.by, |(_, by)| *by)
    }
}

impl Builder<'_> {
    /// How far up the baseline of inline element `node` of text `t` is.
    pub(crate) fn raised(&mut self, t: &TextLayout, node: NodeId) -> Raised {
        let (by, edge) = self.raise(node, false);
        // The first line, where it has a style of its own.
        let own = self.tree.generated(t.owner)[LINE].filter(|&n| t.content.spans.first().is_some_and(|s| s.node == n));
        let first = own.and_then(|_| t.paragraph.lines.first());
        let mut lines = Vec::new();
        if let Some(line) = first {
            let (by, edge) = self.raise(node, true);
            let by = edge.map_or(Some(by), |e| self.raised_on(t, line, (by, e), true));
            lines.extend(by.map(|by| (line.glyphs.start, by)));
        }
        let Some(edge) = edge else {
            return Raised { by, lines };
        };
        for line in t.paragraph.lines.iter().skip(usize::from(first.is_some())) {
            let by = self.raised_on(t, line, (by, edge), false);
            lines.extend(by.map(|by| (line.glyphs.start, by)));
        }
        Raised { by: 0.0, lines }
    }

    /// How far up something `by` above element `edge`, which is at an edge of `line` of `t`, is above the line's baseline:
    /// from the first glyph of a font there that's in the same element. `first` as [`Self::raise`] has it.
    fn raised_on(&mut self, t: &TextLayout, line: &Line, (by, edge): (f32, NodeId), first: bool) -> Option<f32> {
        let mut last = None;
        t.paragraph.glyphs[line.glyphs.clone()].iter().find_map(|g| {
            if g.glyph == crate::text::INLINE_BOX || last.replace(g.style) == Some(g.style) {
                return None;
            }
            let (inner, at) = self.raise(t.node_of(g.style)?, first);
            let y = g.y - t.moved(g.cluster as usize).1;
            (at == Some(edge)).then_some(line.baseline - y - inner + by)
        })
    }

    /// How far up inline element `node` is by its `vertical-align` and those of the elements it's in, out to one at the
    /// top or bottom of its line, if it's in one, or the line. In the `first` line, it goes by the styles they have there.
    fn raise(&mut self, node: NodeId, first: bool) -> (f32, Option<NodeId>) {
        let (styles, tree) = (self.styles, self.tree);
        let of = |n: NodeId| styles.get(tree.generated(n)[LINE].filter(|_| first).unwrap_or(n));
        let parent = |n: NodeId| tree.node(n).parent();
        // What has an element's style in the first line stands for it.
        let line = parent(node).filter(|&p| first && tree.generated(p)[LINE] == Some(node));
        let (mut by, mut node) = (0.0, line.unwrap_or(node));
        let lines = |n: NodeId, s: &ComputedStyle| match first && tree.generated(n)[LINE].is_some() {
            true => s.display.is_inline(),
            false => in_line(styles, tree, n),
        };
        while let Some(style) = of(node).filter(|s| lines(node, s)) {
            // The line itself is in its block, whatever that is.
            let block = first && !in_line(styles, tree, node);
            let outer = if block {
                styles.get(node)
            } else {
                parent(node).and_then(of)
            };
            let Some(outer) = outer else { break };
            if style.vertical_align != VerticalAlign::Baseline && !styles.unboxed(node) {
                let own = own_align(self.engine, style, outer, AlignOf::Text);
                if own.edge != Edge::None {
                    return (by, Some(node));
                }
                by += own.raise;
            }
            let Some(p) = parent(node).filter(|_| !block) else {
                break;
            };
            node = p;
        }
        (by, None)
    }

    /// The element that has the lines `lines` through the text of `node`: that one, or one it's in.
    pub(crate) fn decorating(&self, node: NodeId, lines: &[Option<Arc<Decoration>>; 3]) -> NodeId {
        let mut by = node;
        while let Some(parent) = self.tree.node(by).parent().filter(|&p| self.has_lines(p, lines)) {
            // Lines an element gives itself are its own, though they look like those of what it's in.
            let own = |s: &ComputedStyle| {
                let on = s.text_decoration_line;
                let on = [on.underline, on.overline, on.line_through];
                lines.iter().zip(on).any(|(line, on)| on && line.is_some())
            };
            if !in_line(self.styles, self.tree, by) || self.styles.get(by).is_some_and(own) {
                break;
            }
            by = parent;
        }
        by
    }

    /// Whether the text of `node` has some of the lines `lines` through it, or some just like them: a change to an
    /// element gives it lines of its own again, and leaves those it's in or that are in it with what they had.
    pub(crate) fn has_lines(&self, node: NodeId, lines: &[Option<Arc<Decoration>>; 3]) -> bool {
        let same = |(a, b): (&Option<Arc<Decoration>>, &Option<Arc<Decoration>>)| {
            a.as_ref().zip(b.as_ref()).is_some_and(|(a, b)| a == b)
        };
        self.styles.get(node).is_some_and(|s| {
            let own = [
                &s.decorations.underline,
                &s.decorations.overline,
                &s.decorations.line_through,
            ];
            lines.iter().zip(own).any(same)
        })
    }
}

/// Whether `node` is among the text of the block it's in: an inline element, but not one that's an item of a flexbox or a
/// grid, or an element with no box of its own that's laid out in either.
fn in_line(styles: &Styles, tree: &Tree, node: NodeId) -> bool {
    let inline = styles.unboxed(node) || styles.get(node).is_some_and(|s| s.display.is_inline());
    let around = || styles.box_parent(tree, node).and_then(|p| styles.get(p));
    inline && around().is_some_and(|p| p.display.lays_out_text())
}
