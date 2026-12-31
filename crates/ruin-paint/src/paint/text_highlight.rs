//! Drawing marked text (selected, found, misspelled): what's behind it, its shadows, its color and the lines along it.
//!
//! A page may mark a text in thousands of places, as an editor coloring its code does, so each is looked for only in the
//! lines it's on.

use super::*;
use ruin_css::sort::Sort as _;
use std::collections::BTreeSet;

/// The colors a text's highlights give its glyphs: from which byte on, and up to the next's.
#[derive(Debug, Default)]
pub(crate) struct Inks(Vec<(u32, Option<Color>)>);

impl Inks {
    /// Those of `lit`, a text's highlights from the lowest to the topmost: over each byte the topmost's that sets one.
    pub(crate) fn new(lit: &[Highlight]) -> Inks {
        let mut edges: Vec<(u32, bool, usize)> = Vec::new();
        for (k, h) in lit.iter().enumerate().filter(|(_, h)| h.style.ink.is_some()) {
            edges.push((h.range.start, true, k));
            edges.push((h.range.end, false, k));
        }
        edges.order();
        let mut on = BTreeSet::new();
        let at_one_byte = edges.chunk_by(|a, b| a.0 == b.0).map(|edges| {
            for &(_, starts, k) in edges {
                if starts {
                    on.insert(k);
                } else {
                    on.remove(&k);
                }
            }
            (edges[0].0, on.last().and_then(|&k| lit[k].style.ink))
        });
        Inks(at_one_byte.collect())
    }

    /// Whether there are none.
    pub(crate) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The color of the glyph of byte `cluster`; `None` for the text's own.
    pub(crate) fn at(&self, cluster: u32) -> Option<Color> {
        let next = self.0.partition_point(|&(from, _)| from <= cluster);
        self.0[next.checked_sub(1)?].1
    }
}

/// The glyphs highlight `h` covers, as runs next to each other in a line, each with the line's index. In text of both
/// directions what's marked may be drawn with some between that isn't.
fn covered(p: &Paragraph, h: &Highlight) -> Vec<(usize, Range<usize>)> {
    let (from, to) = (h.range.start as usize, h.range.end as usize);
    let first = p.lines.partition_point(|l| l.range.end <= from);
    let last = p.lines.partition_point(|l| l.range.start < to);
    let within = |g: &crate::text::Glyph| h.range.contains(&g.cluster);
    let mut out = Vec::new();
    for n in first..last {
        let mut at = p.lines[n].glyphs.start;
        for run in p.glyphs[p.lines[n].glyphs.clone()].chunk_by(|a, b| within(a) == within(b)) {
            if within(&run[0]) {
                out.push((n, at..at + run.len()));
            }
            at += run.len();
        }
    }
    out
}

impl Builder<'_> {
    /// What's behind text `t`'s highlights: a rectangle on each line, as tall as the line, from the first highlighted
    /// glyph to the last.
    pub(crate) fn highlight_backgrounds(&mut self, t: &TextLayout, lit: &[Highlight]) {
        let (ox, oy) = self.text_at(t);
        let p = &t.paragraph;
        for h in lit {
            let Some(color) = h.style.background.filter(|c| !c.is_transparent()) else {
                continue;
            };
            let covered = covered(p, h);
            for (_, line, glyphs) in covered.into_iter().flat_map(|(_, glyphs)| moved_apart(t, glyphs)) {
                let (_, dy) = t.moved(p.glyphs[glyphs.start].cluster as usize);
                let (mut x0, mut x1) = (f32::INFINITY, f32::NEG_INFINITY);
                for g in &p.glyphs[glyphs] {
                    x0 = x0.min(g.x);
                    x1 = x1.max(g.x + g.advance);
                }
                if x0 < x1 {
                    let rect = Rect::new(ox + x0 + t.shift(line), oy + line.top + dy, x1 - x0, line.height);
                    self.cmds.push(Cmd::Fill {
                        joins: [false; 4],
                        shape: RRect::new(rect, [0.0; 4]),
                        paint: Paint::Solid(color),
                    });
                }
            }
        }
    }

    /// What highlights draw under text `t`'s glyphs, besides backgrounds: shadows, underlines and overlines.
    pub(crate) fn highlight_under(&mut self, t: &TextLayout, lit: &[Highlight], cuts: &[Cut]) {
        for h in lit {
            self.highlight_shadows(t, h, cuts);
            if let Some(d) = &h.style.lines {
                self.highlight_lines(t, h, [d.underline.clone(), d.overline.clone(), None], cuts);
            }
        }
    }

    /// The lines highlights draw over text `t`'s glyphs.
    pub(crate) fn highlight_over(&mut self, t: &TextLayout, lit: &[Highlight], cuts: &[Cut]) {
        for h in lit {
            if let Some(d) = &h.style.lines {
                self.highlight_lines(t, h, [None, None, d.line_through.clone()], cuts);
            }
        }
    }

    /// Glyphs next to each other share a line, whatever their fonts: it's placed by the first's.
    fn highlight_lines(&mut self, t: &TextLayout, h: &Highlight, lines: [Option<Arc<Decoration>>; 3], cuts: &[Cut]) {
        if lines.iter().all(Option::is_none) {
            return;
        }
        let p = &t.paragraph;
        let marked = covered(p, h);
        let Some(first) = marked.first().map(|(_, glyphs)| p.glyphs[glyphs.start]) else {
            return;
        };
        for (_, glyphs) in marked {
            self.decoration(t, glyphs, Some((first.font, first.size)), lines.clone(), cuts);
        }
    }

    fn highlight_shadows(&mut self, t: &TextLayout, h: &Highlight, cuts: &[Cut]) {
        let Some(shadows) = h.style.shadow.as_deref().filter(|s| !s.is_empty()) else {
            return;
        };
        let p = &t.paragraph;
        for (n, glyphs) in covered(p, h) {
            let mut at = glyphs.start;
            for run in p.glyphs[glyphs].chunk_by(|a, b| (a.font, a.size, a.style) == (b.font, b.size, b.style)) {
                self.run_shadows(t, n, at..at + run.len(), shadows, cuts);
                at += run.len();
            }
        }
    }

    /// The `shadows` of `glyphs`, a run of one font, size and style in line `n` of text `t`: the last first, since the
    /// first is on top.
    fn run_shadows(
        &mut self,
        t: &TextLayout,
        n: usize,
        glyphs: Range<usize>,
        shadows: &[crate::style::values::Shadow],
        cuts: &[Cut],
    ) {
        let p = &t.paragraph;
        let (ox, oy) = self.text_at(t);
        let shift = t.shift(&p.lines[n]);
        // In pixels already, as a highlight's style has them.
        let px = |l: Length| if let Length::Px(v) = l { v } else { 0.0 };
        let first = p.glyphs[glyphs.start];
        let skew = self.skew(t, first.style);
        let size = first.size * self.engine.drawn(first.font).1;
        for s in shadows.iter().rev() {
            let color = s.color.resolve(Color::TRANSPARENT);
            if color.is_transparent() {
                continue;
            }
            let (offset, sigma) = ([px(s.x), px(s.y)], px(s.blur).max(0.0) / 2.0);
            // As the text's own shadows are: letters too big for masks of their own are blurred by a filter.
            let filtered = size + 6.0 * sigma > text_shadow::MOST_MASK;
            let (color, blur) = if filtered {
                self.cmds.push(Cmd::PushFilter(Arc::from([FilterStep::ShadowOnly {
                    offset: [0.0; 2],
                    sigma,
                    color,
                }])));
                (Color::rgba(1.0, 1.0, 1.0, 1.0), 0.0)
            } else {
                (color, sigma)
            };
            let positions = glyphs.clone().filter(|&k| !Cut::hides(cuts, n, k)).map(|k| GlyphPos {
                glyph: p.glyphs[k].glyph,
                x: p.glyphs[k].x + shift,
                y: p.glyphs[k].y,
            });
            let origin = [ox + offset[0], oy + offset[1]];
            self.push_glyphs(first.font, first.size, color, [skew, blur], origin, positions);
            if let Some(Cmd::Glyphs { mask, .. }) = self.cmds.last_mut() {
                *mask = !filtered || size <= text_shadow::MOST_MASK;
            }
            if filtered {
                self.cmds.push(Cmd::PopFilter);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::style::HighlightStyle;

    /// Over each byte the color is the topmost highlight's that sets one.
    #[test]
    fn the_topmost_color_shows() {
        let (red, blue) = (Color::from_hex(0xff0000), Color::from_hex(0x0000ff));
        let mark = |range, ink| Highlight {
            text: 0,
            range,
            style: HighlightStyle {
                ink,
                ..HighlightStyle::default()
            },
        };
        let lit = [
            mark(2..8, Some(red)),
            mark(4..6, Some(blue)),
            mark(0..9, None),
            mark(8..9, Some(blue)),
        ];
        let inks = Inks::new(&lit);
        let at: Vec<_> = (0..10).map(|c| inks.at(c)).collect();
        let (r, b) = (Some(red), Some(blue));
        assert_eq!(at, [None, None, r, r, b, b, r, r, b, None]);
        assert!(Inks::new(&lit[2..3]).is_empty());
    }
}
