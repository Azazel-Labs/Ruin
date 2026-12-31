//! The boxes of inline elements: a stretch of each line their text is on, out to their padding and borders.

use super::raised::Raised;
use super::*;
use ruin_css::sort::Sort as _;

/// The font metrics (as fractions of the font size) and edges an inline element's line fragments are measured
/// with.
pub(crate) struct SpanEdges {
    pub(crate) ascent: f32,
    pub(crate) descent: f32,
    /// Padding plus border, top, right, bottom, left.
    pub(crate) outer: [f32; 4],
    pub(crate) border: [f32; 4],
    /// The edges of the elements in it that start or end where it does, or have nothing in them, which are in its box:
    /// the glyph each is beside, by the text it's of and in its order, and how wide it is on that one's left and right.
    inner: Vec<(usize, [f32; 2])>,
    raised: Raised,
}

impl SpanEdges {
    /// How far the elements in it reach out from the glyph of the text at `cluster`, to its left and right.
    fn around(&self, cluster: usize) -> [f32; 2] {
        let from = self.inner.partition_point(|(at, _)| *at < cluster);
        let mut sum = [0.0; 2];
        for (_, w) in self.inner[from..].iter().take_while(|(at, _)| *at == cluster) {
            sum = [sum[0] + w[0], sum[1] + w[1]];
        }
        sum
    }
}

/// A stretch of a line of text that's an inline element's: see [`span_fragments`].
pub(crate) struct SpanFragment {
    /// Out to its border edge.
    pub(crate) shape: RRect,
    pub(crate) border: [f32; 4],
    pub(crate) padding: [f32; 4],
    /// Whether the element's left and right edges are its own.
    pub(crate) left: bool,
    pub(crate) right: bool,
    /// The paragraph's glyphs from its first to its last.
    pub(crate) glyphs: Range<usize>,
}

/// The fragments of the inline element of span `span` on `line` of text `t`, which starts at `at`, from the left: around its glyphs there, as
/// tall as its font, out to its border edge and rounded by its radii. Broken over lines, it's sliced: its start edge
/// (padding, border and rounded corners) is only on the line it starts on, its end edge only on the line it ends on.
/// There's one, unless text around it goes between its letters (bidirectional text does): then its left edge is only on
/// the first and its right only on the last. None if it has no glyphs on that line.
pub(crate) fn span_fragments<'a>(
    t: &'a TextLayout,
    at: (f32, f32),
    line: &'a Line,
    span: usize,
    style: &'a ComputedStyle,
    ctx: &'a LengthCtx,
    edges: &'a SpanEdges,
) -> impl Iterator<Item = SpanFragment> + 'a {
    let glyphs = &t.paragraph.glyphs[line.glyphs.clone()];
    let shift = t.shift(line);
    let (dx, dy) = t.moved_span(span);
    // One with a block in it has text before the block and after it.
    let [before, after] = t.content.cut(span);
    let span = &t.content.spans[span];
    let starts = !before && line.range.contains(&span.range.start);
    let end = crate::layout::ends_at(&t.content.text, &span.range);
    let ends = !after && end > 0 && line.range.contains(&(end - 1));
    let (starts, ends) = if style.direction == crate::style::computed::TextDirection::Rtl {
        (ends, starts)
    } else {
        (starts, ends)
    };
    let mut pieces = crate::text::pieces(glyphs, &span.range).peekable();
    // An empty element is only its edges, and those in it, around nothing.
    let sides = f32::from(starts) * edges.outer[3] + f32::from(ends) * edges.outer[1];
    let mut empty = ((sides > 0.0 || !edges.inner.is_empty()) && pieces.peek().is_none())
        .then(|| glyphs.iter().position(|g| span.range.contains(&(g.cluster as usize))))
        .flatten();
    let mut first = true;
    // Spaces a line ends with aren't there, unless they're preserved.
    let text = &t.content.text[line.range.clone()];
    let collapses = |at: usize| {
        let runs = &t.content.runs;
        let run = runs.get(runs.partition_point(|r| r.range.end <= at));
        run.is_none_or(|r| r.spaces == crate::text::SpaceHandling::Hang)
    };
    let gone = text
        .char_indices()
        .rev()
        .take_while(|&(at, c)| crate::layout::is_control(c) || c == ' ' && collapses(line.range.start + at));
    let written = gone.last().map_or(line.range.end, |(at, _)| line.range.start + at);
    std::iter::from_fn(move || {
        loop {
            let (piece, alone) = match pieces.next() {
                Some(piece) => (piece, false),
                None => empty.take().map(|i| (i..i + 1, true))?,
            };
            let left = starts && std::mem::take(&mut first);
            let right = ends && pieces.peek().is_none();
            let mut x0 = f32::INFINITY;
            let mut x1 = f32::NEG_INFINITY;
            for g in &glyphs[piece.clone()] {
                if (g.cluster as usize) < written && span.range.contains(&(g.cluster as usize)) {
                    let x = g.x + shift - t.moved(g.cluster as usize).0 + dx;
                    let [before, after] = edges.around(g.cluster as usize);
                    x0 = x0.min(x - before);
                    x1 = x1.max(x + g.advance + after);
                }
            }
            // Letters set closer than they're wide.
            if x0 > x1 || x0 == x1 && !alone {
                continue;
            }
            let mut border = edges.border;
            let mut padding = [0, 1, 2, 3].map(|s| edges.outer[s] - edges.border[s]);
            let mut outer = edges.outer;
            for (side, kept) in [(3, left), (1, right)] {
                if !kept {
                    (outer[side], border[side], padding[side]) = (0.0, 0.0, 0.0);
                }
            }
            let mut rect = Rect::new(
                at.0 + x0 - outer[3],
                at.1 + line.baseline - edges.raised.on(line) + dy - edges.ascent * style.font_size - outer[0],
                x1 - x0 + outer[1] + outer[3],
                (edges.ascent + edges.descent) * style.font_size + outer[0] + outer[2],
            );
            crisp::snap(style, &mut rect, &mut border, &mut padding);
            // Top-left, top-right, bottom-right, bottom-left.
            let mut r = radii(style, rect, ctx);
            for (corner, kept) in [left, right, right, left].into_iter().enumerate() {
                if !kept {
                    r[corner] = 0.0;
                }
            }
            return Some(SpanFragment {
                shape: RRect::new(rect, r),
                border,
                padding,
                left,
                right,
                glyphs: line.glyphs.start + piece.start..line.glyphs.start + piece.end,
            });
        }
    })
}

impl Builder<'_> {
    /// What inline element `span`'s line fragments are measured with: the ascent and descent of the font its
    /// first glyph is in, and its padding and border widths.
    pub(crate) fn span_edges(&mut self, t: &TextLayout, k: usize, style: &ComputedStyle, ctx: &LengthCtx) -> SpanEdges {
        let (p, span) = (&t.paragraph, &t.content.spans[k]);
        let font = p
            .glyphs
            .iter()
            .find(|g| span.range.contains(&(g.cluster as usize)))
            .map(|g| g.font);
        let (ascent, descent) = font.map_or((0.8, 0.2), |f| {
            let (a, d, _) = self.engine.metrics(f);
            (a, d)
        });
        // Its running padding transitions, as its text was laid out with them.
        let (samples, width) = (&self.styles.layout_samples, laid_width(t));
        let padding = map4([0, 1, 2, 3], |i| {
            crate::layout::inline_padding(span.node, style, i, ctx, samples).at(width)
        });
        let border = map4([0, 1, 2, 3], |i| style.border_px(i, ctx));
        SpanEdges {
            ascent,
            descent,
            outer: map4([0, 1, 2, 3], |i| padding[i] + border[i]),
            border,
            inner: self.inner_edges(t, k),
            raised: self.raised(t, span.node),
        }
    }

    /// The edges in the box of span `k` of the elements in it (see [`SpanEdges::inner`]).
    fn inner_edges(&self, t: &TextLayout, k: usize) -> Vec<(usize, [f32; 2])> {
        let spans = &t.content.spans;
        let end = spans[k].range.end;
        let mut inner = Vec::new();
        // Those in it come right after it.
        for (j, span) in spans.iter().enumerate().skip(k + 1) {
            if span.range.start >= end {
                break;
            }
            let Some(style) = self.styles.get(span.node).filter(|_| !span.range.is_empty()) else {
                continue;
            };
            let [left, right] = self.inline_sides(span.node, style, laid_width(t));
            if (left, right) == (0.0, 0.0) {
                continue;
            }
            // One with a block in it starts before the text, or ends after it.
            let [before, after] = t.content.cut(j);
            let rtl = style.used_direction() == crate::style::computed::TextDirection::Rtl;
            let (starts, ends) = if rtl { (right, left) } else { (left, right) };
            let said = span.range.start..crate::layout::ends_at(&t.content.text, &span.range);
            // At an end of all it has on the line it starts on, or ends on, whichever way that's read.
            for (at, w, none, on_left) in [(said.start, starts, before, !rtl), (said.end - 1, ends, after, rtl)] {
                if w == 0.0 || none {
                    continue;
                }
                let Some(line) = t.paragraph.lines.iter().find(|l| l.range.contains(&at)) else {
                    continue;
                };
                let glyphs = &t.paragraph.glyphs[line.glyphs.clone()];
                let mut pieces = crate::text::pieces(glyphs, &said);
                let beside = if on_left {
                    pieces.next().map(|p| p.start)
                } else {
                    pieces.last().map(|p| p.end - 1)
                };
                // One with nothing in it has something there that has no width.
                let beside = beside.or_else(|| glyphs.iter().position(|g| said.contains(&(g.cluster as usize))));
                if let Some(i) = beside {
                    let side = if on_left { [w, 0.0] } else { [0.0, w] };
                    inner.push((glyphs[i].cluster as usize, side));
                }
            }
        }
        inner.order_by_key(|(at, _)| *at);
        inner
    }

    /// The margin, border and padding of inline element `node` on its left and right, in a block `width` wide.
    fn inline_sides(&self, node: NodeId, style: &ComputedStyle, width: f32) -> [f32; 2] {
        let ctx = self.ctx(style);
        let samples = &self.styles.layout_samples;
        [3, 1].map(|i| crate::layout::inline_side(node, style, i, &ctx, samples).at(width))
    }
}

/// The width of the block that text `t` is in, which percentages in its inline elements are of.
fn laid_width(t: &TextLayout) -> f32 {
    // That and a little, as it was laid out.
    t.align_width
}
