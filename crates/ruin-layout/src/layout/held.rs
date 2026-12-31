//! Inline elements that are the containing block of absolutely positioned boxes in them: one with `position: relative`,
//! say (CSS 2.2 10.1).

use super::*;
use crate::flow;

/// An inline element that's the containing block of what's in it.
#[derive(Clone, Copy)]
pub(crate) struct Holder {
    pub(crate) node: NodeId,
    /// Where it sits in its line.
    pub(crate) align: RunAlign,
}

/// The inline elements in a leaf's text that are the containing block of boxes in it.
pub(crate) struct Holders {
    /// For each of the leaf's floats and positioned boxes, which of `holders` it, or a box in it, is placed in, or
    /// `u32::MAX`; then the same for its inline boxes, up to the last that is in one.
    of: Vec<u32>,
    holders: Vec<Area>,
}

/// What the box of one is measured with.
#[derive(Clone)]
pub(crate) struct Area {
    node: NodeId,
    /// Its bytes in the text.
    range: Range<usize>,
    /// Its padding: top, right, bottom, left.
    padding: [OfWidth; 4],
    /// How far above and below its line's baseline its font reaches: `None` for its line's own top and bottom.
    reach: Option<[f32; 2]>,
}

impl Holders {
    /// The one that holds the leaf's `i`th box, or what's in it.
    pub(crate) fn by(&self, i: usize) -> Option<Area> {
        self.holders.get(*self.of.get(i)? as usize).cloned()
    }

    /// The byte of the text it starts at.
    pub(crate) fn start(&self, i: usize) -> Option<usize> {
        Some(self.holders.get(*self.of.get(i)? as usize)?.range.start)
    }
}

impl Builder<'_> {
    /// Which of the inline elements `spans` of the text in `b` hold boxes in it, if any does.
    pub(crate) fn held(&mut self, b: &InlineBuilder, spans: &[InlineSpan]) -> Option<Arc<Holders>> {
        if b.boxes_held.is_empty() && b.floats.iter().all(|f| f.2.is_none()) {
            return None;
        }
        let mut held = Holders {
            of: Vec::with_capacity(b.floats.len()),
            holders: Vec::new(),
        };
        let all = b.floats.iter().enumerate().filter_map(|(i, f)| Some((i, f.2?)));
        let boxes = b.boxes_held.iter().map(|&(i, h)| (b.floats.len() + i, h));
        for (i, holder) in all.chain(boxes) {
            let known = held.holders.iter().position(|a| a.node == holder.node);
            let known = known.or_else(|| {
                let span = spans.iter().find(|s| s.node == holder.node)?;
                let area = self.area(holder, span)?;
                held.holders.push(area);
                Some(held.holders.len() - 1)
            });
            held.of.resize(i, u32::MAX);
            held.of.push(known.map_or(u32::MAX, |k| k as u32));
        }
        Some(Arc::new(held))
    }

    /// What the box of `holder`, whose text is `span`, is measured with.
    fn area(&mut self, holder: Holder, span: &InlineSpan) -> Option<Area> {
        let node = self.styling(holder.node);
        let style = self.styles.get(node)?;
        // DEBT(until `Builder::inline_edges` follows the writing mode): in vertical text it's as tall as its lines, unpadded.
        let level = !style.writing_mode.is_vertical();
        let ctx = style.length_ctx(self.styles.root, (self.viewport.width, self.viewport.height));
        let samples = &self.styles.layout_samples;
        let padding = [0, 1, 2, 3].map(|i| inline_padding(node, style, i, &ctx, samples));
        let font = self.engine.choose_for(style).font;
        let (ascent, descent, _) = self.engine.metrics(font);
        let raise = holder.align.raise;
        let reach = [ascent * style.font_size + raise, descent * style.font_size - raise];
        Some(Area {
            node: holder.node,
            range: span.range.clone(),
            padding: if level { padding } else { [OfWidth::ZERO; 4] },
            reach: (level && holder.align.edge == Edge::None).then_some(reach),
        })
    }
}

impl Leaf {
    /// The box that `held` takes, laid out `width` wide beside `bands`, as the containing block of an absolutely
    /// positioned box in it: from where its first line's part starts to where its last line's ends, around its font's
    /// height there, out to its padding.
    pub(crate) fn held_area(
        &mut self,
        engine: &mut TextEngine,
        width: f32,
        bands: &[crate::text::Band],
        held: &Area,
    ) -> Option<flow::Rect<f32>> {
        let range = held.range.clone();
        let moved = self.moved(width);
        // Of its own spans, without what styles its first line.
        let own = self.first().map_or(&self.content, |f| &f.rest);
        let span = own.spans.iter().position(|s| s.node == held.node)?;
        let by = moves::moved_span(&moved, &own.spans, span);
        let params = self.params(Some(width + 1e-3), crate::text::TextAlign::Left);
        let p = self.laid(engine, &params, bands);
        // Each line it's on, and how far across that line its part reaches.
        // Its glyphs' own `position: relative` doesn't move its box, but its own and that of those around it do.
        let mut parts = p.lines.iter().filter_map(|line| {
            let shift = line.shift(width + 1e-3, self.align) + by.0;
            let glyphs = p.glyphs[line.glyphs.clone()].iter();
            let mine = glyphs.filter(|g| range.contains(&(g.cluster as usize)));
            let (left, right) = mine.fold((f32::INFINITY, f32::NEG_INFINITY), |(l, r), g| {
                let x = g.x + shift - moves::moved_at(&moved, g.cluster as usize).0;
                (l.min(x), r.max(x + g.advance))
            });
            (left <= right).then_some((line, left, right))
        });
        let (first, start, first_end) = parts.next()?;
        let (last, last_start, end) = parts.next_back().unwrap_or((first, start, first_end));
        // Its start is the first part's, and its end the last's, at the right in right-to-left text.
        let (left, right) = if first.rtl {
            (last_start, first_end)
        } else {
            (start, end)
        };
        let (top, bottom) = match held.reach {
            Some([up, down]) => (first.baseline - up, last.baseline + down),
            None => (first.top, last.top + last.height),
        };
        let padding = held.padding.map(|p| p.at(width + 1e-3));
        let (left, down) = (left - padding[3], by.1 * self.down());
        Some(flow::Rect {
            left,
            right: (right + padding[1]).max(left),
            top: top + down - padding[0],
            bottom: bottom + down + padding[2],
        })
    }
}
