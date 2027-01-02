//! What goes over what in a text, when an inline element's background or border is over text before it: a line's over the
//! line above, where lines are close or padding is tall, or over its own line's where a negative margin or
//! `position: relative` puts it. CSS draws a text line by line, and each line's elements in the order they're in the
//! page, each on what came before. In most text nothing shows of that, so backgrounds are drawn first, all of them, and
//! then the glyphs, in fewer commands. Where it does show, the text is drawn in [`Part`]s.

use super::*;
use crate::style::values::LengthAuto;
use ruin_css::sort::Sort as _;

/// A part of a text: the fragments of inline elements that are over the parts before it, then its glyphs.
#[derive(Default)]
pub(crate) struct Part {
    /// Each by its element's span and its line.
    pub(crate) fragments: Vec<(usize, usize)>,
    pub(crate) glyphs: Vec<Range<usize>>,
}

impl Builder<'_> {
    /// The parts text `t` is drawn in, in order: none when it's drawn in one.
    pub(crate) fn text_parts(&mut self, t: &TextLayout) -> Vec<Part> {
        let styles = self.styles;
        let p = &t.paragraph;
        let spans = &t.content.spans;
        if spans.is_empty() || (p.lines.len() < 2 && !t.is_moved() && !spans.iter().any(|s| self.pulled(s.node))) {
            return Vec::new();
        }
        let shown = |b: &Self, node| {
            styles
                .get(node)
                .filter(|s| s.visibility == Visibility::Visible && (span_decorated(s) || b.has_tracks(node)))
        };
        let mut over = Vec::new();
        let mut before = false;
        let mut tallest = None;
        for (k, span) in spans.iter().enumerate() {
            before |= self.pulled(span.node);
            if span.range.is_empty() {
                continue;
            }
            let Some(style) = shown(self, span.node) else {
                continue;
            };
            let sampled = self.sampled(span.node, style, (0.0, 0.0));
            let style = sampled.as_deref().unwrap_or(style);
            let ctx = self.ctx(style);
            let edges = self.span_edges(t, k, style, &ctx);
            let reach = edges.ascent * style.font_size + edges.outer[0] - t.moved_span(k).1;
            for (n, line) in p.lines.iter().enumerate() {
                if line.range.start >= span.range.end || line.range.end <= span.range.start {
                    continue;
                }
                let beside = before || t.is_moved();
                let above = n > 0 && line.baseline - reach < self.ink_ends(t, n - 1);
                if !beside && !above {
                    continue;
                }
                let tallest = *tallest.get_or_insert_with(|| p.glyphs.iter().fold(0.0, |m: f32, g| m.max(g.size)));
                if span_fragments(t, (0.0, 0.0), line, k, style, &ctx, &edges)
                    .any(|f| self.over_text(t, (n, span.range.start), f.shape.rect, tallest))
                {
                    over.push((n, k));
                }
            }
        }
        if over.is_empty() {
            return Vec::new();
        }
        let mut all = Vec::new();
        for (k, span) in spans.iter().enumerate() {
            if span.range.is_empty() || shown(self, span.node).is_none() {
                continue;
            }
            for (n, line) in p.lines.iter().enumerate() {
                if line.range.start < span.range.end && line.range.end > span.range.start {
                    all.push((n, line.range.start.max(span.range.start), k));
                }
            }
        }
        all.order();
        let mut parts = vec![Part::default()];
        let mut from = (0, 0);
        for (n, start, k) in all {
            if over.contains(&(n, k)) {
                let last = parts.last_mut().expect("the first");
                glyphs_between(p, from, (n, start), &mut last.glyphs);
                from = (n, start);
                parts.push(Part::default());
            }
            parts.last_mut().expect("the first").fragments.push((k, n));
        }
        let last = parts.last_mut().expect("the first");
        glyphs_between(p, from, (p.lines.len(), 0), &mut last.glyphs);
        parts
    }

    /// The lowest that what line `n` of text `t` draws may reach, by its fonts.
    fn ink_ends(&self, t: &TextLayout, n: usize) -> f32 {
        let line = &t.paragraph.lines[n];
        let mut font = None;
        let mut low = f32::NEG_INFINITY;
        for g in &t.paragraph.glyphs[line.glyphs.clone()] {
            if g.glyph != crate::text::INLINE_BOX && font != Some((g.font, g.size)) {
                font = Some((g.font, g.size));
                low = low.max(self.engine.metrics(g.font).1 * g.size);
            }
        }
        line.baseline + low + if t.is_moved() { line.height } else { 0.0 }
    }

    /// Whether a negative margin pulls inline element `node`, or what's after it, over what's before it.
    fn pulled(&self, node: NodeId) -> bool {
        self.styles.get(node).is_some_and(|s| {
            s.margin.iter().any(|m| match m {
                // Of a width that isn't at hand, where a share of one is all there is to a margin that's below zero.
                LengthAuto::Length(l) => l.resolve(1000.0, &self.ctx(s)) < 0.0,
                LengthAuto::Auto => false,
            })
        })
    }

    /// Whether what's drawn in `rect`, in the paragraph, on line `n` of text `t` is over text before byte `start` on that
    /// line, or on a line above, its tallest letters as given. What underlines and shadows draw counts as the letters'
    /// whole boxes do.
    fn over_text(&mut self, t: &TextLayout, (n, start): (usize, usize), rect: Rect, tallest: f32) -> bool {
        let p = &t.paragraph;
        for (m, line) in p.lines[..=n].iter().enumerate().rev() {
            if !t.is_moved() && line.baseline + tallest <= rect.y {
                break;
            }
            let shift = t.shift(line);
            for g in &p.glyphs[line.glyphs.clone()] {
                let (x, y) = (g.x + shift, g.y);
                if g.glyph == crate::text::INLINE_BOX
                    || g.size <= 0.0
                    || (m == n && g.cluster as usize >= start)
                    || x >= rect.right()
                    || x + g.advance.max(g.size) <= rect.x
                    || y - 2.0 * g.size >= rect.bottom()
                    || y + g.size <= rect.y
                {
                    continue;
                }
                let Some(style) = t.node_of(g.style).and_then(|node| self.styles.get(node)) else {
                    continue;
                };
                if adorned(style) {
                    let (ascent, descent, _) = self.engine.metrics(g.font);
                    if x + g.advance > rect.x && y - ascent * g.size < rect.bottom() && y + descent * g.size > rect.y {
                        return true;
                    }
                    continue;
                }
                let (lo, hi) = ((y - rect.bottom()) / g.size, (y - rect.y) / g.size);
                // More than rounding.
                let (lo, hi) = (lo + 0.01, hi - 0.01);
                if lo < hi
                    && self
                        .engine
                        .ink_crossings(g.font, g.glyph, lo, hi)
                        .iter()
                        .any(|&[a, b]| x + b * g.size > rect.x + 0.1 && x + a * g.size < rect.right() - 0.1)
                {
                    return true;
                }
            }
        }
        false
    }
}

/// Adds the glyphs of `p` from one place, a line and a byte of the text, to another, in stretches.
fn glyphs_between(p: &Paragraph, from: (usize, usize), to: (usize, usize), out: &mut Vec<Range<usize>>) {
    for (n, line) in p.lines.iter().enumerate().take(to.0 + 1).skip(from.0) {
        for k in line.glyphs.clone() {
            let at = (n, p.glyphs[k].cluster as usize);
            if (n != from.0 || at.1 >= from.1) && at < to {
                match out.last_mut() {
                    Some(last) if last.end == k => last.end = k + 1,
                    _ => out.push(k..k + 1),
                }
            }
        }
    }
}
