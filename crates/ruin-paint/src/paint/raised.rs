//! How far up an inline element sits from its line's baseline: by its `vertical-align`, and those of the elements it's in.

use super::*;
use crate::layout::{Edge, own_align};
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
        let (by, edge) = self.raise(node);
        let Some(edge) = edge else {
            return Raised { by, lines: Vec::new() };
        };
        // From the first glyph of a font on each line that's in the same element at the edge.
        let mut lines = Vec::new();
        for line in &t.paragraph.lines {
            let mut last = None;
            let raise = t.paragraph.glyphs[line.glyphs.clone()].iter().find_map(|g| {
                if g.glyph == crate::text::INLINE_BOX || last.replace(g.style) == Some(g.style) {
                    return None;
                }
                let (inner, at) = self.raise(t.node_of(g.style)?);
                let y = g.y - t.moved(g.cluster as usize).1;
                (at == Some(edge)).then_some(line.baseline - y - inner + by)
            });
            lines.extend(raise.map(|by| (line.glyphs.start, by)));
        }
        Raised { by: 0.0, lines }
    }

    /// How far up inline element `node` is by its `vertical-align` and those of the elements it's in, out to one at the
    /// top or bottom of its line, if it's in one, or the line.
    fn raise(&mut self, node: NodeId) -> (f32, Option<NodeId>) {
        let styles = self.styles;
        let (mut by, mut node) = (0.0, node);
        while let Some(style) = styles.get(node).filter(|s| s.display.is_inline()) {
            let Some(parent) = self.tree.node(node).parent() else {
                break;
            };
            if style.vertical_align != VerticalAlign::Baseline {
                let Some(outer) = styles.get(parent) else { break };
                let own = own_align(self.engine, style, outer, false);
                if own.edge != Edge::None {
                    return (by, Some(node));
                }
                by += own.raise;
            }
            node = parent;
        }
        (by, None)
    }

    /// The element that has the lines `lines` through the text of `node`: that one, or one it's in.
    pub(crate) fn decorating(&self, node: NodeId, lines: &[Option<Arc<Decoration>>; 3]) -> NodeId {
        let mut by = node;
        while let Some(parent) = self.tree.node(by).parent().filter(|&p| self.has_lines(p, lines)) {
            if !self.styles.get(by).is_some_and(|s| s.display.is_inline()) {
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
