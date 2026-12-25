//! Drawing highlighted text: what's behind it, its shadows, its color and the lines through it.

use super::*;
use crate::layout::TextLayout;
use crate::text::Paragraph;

/// The color the topmost highlight that sets one draws the glyph of byte `cluster` in.
pub(crate) fn ink_at(lit: &[Highlight], cluster: u32) -> Option<Color> {
    lit.iter()
        .rev()
        .filter(|h| h.range.contains(&cluster))
        .find_map(|h| h.style.color)
}

/// A paragraph's glyph runs (see [`glyph_runs`]), cut where the color a highlight gives them changes: each with that
/// color, `None` for the text's own.
pub(crate) fn ink_runs<'a>(
    p: &'a Paragraph,
    lit: &'a [Highlight],
) -> impl Iterator<Item = (usize, usize, Option<Color>)> + 'a {
    let mut runs = glyph_runs(p);
    let colored = lit.iter().any(|h| h.style.color.is_some());
    let mut rest = (0, 0);
    std::iter::from_fn(move || {
        if rest.0 == rest.1 {
            rest = runs.next()?;
        }
        let (i, j) = rest;
        if !colored {
            rest.0 = j;
            return Some((i, j, None));
        }
        let ink = ink_at(lit, p.glyphs[i].cluster);
        let end = (i + 1..j)
            .find(|&k| ink_at(lit, p.glyphs[k].cluster) != ink)
            .unwrap_or(j);
        rest.0 = end;
        Some((i, end, ink))
    })
}

/// The runs of glyphs of one font and size that highlight `h` covers.
fn covered<'a>(p: &'a Paragraph, h: &'a Highlight) -> impl Iterator<Item = (usize, usize)> + 'a {
    let within = |k: &usize| h.range.contains(&p.glyphs[*k].cluster);
    glyph_runs(p).flat_map(move |(i, j)| {
        let mut at = i;
        std::iter::from_fn(move || {
            let start = (at..j).find(within)?;
            at = (start..j).find(|k| !within(k)).unwrap_or(j);
            Some((start, at))
        })
    })
}

impl Builder<'_> {
    /// What's behind text `t`'s highlights: a rectangle on each line, as tall as the line, from the first
    /// highlighted glyph to the last.
    pub(crate) fn highlight_backgrounds(&mut self, t: &TextLayout, lit: &[Highlight]) {
        let (ox, oy) = self.text_at(t);
        let p = &t.paragraph;
        for h in lit {
            let Some(color) = h.style.background.filter(|c| !c.is_transparent()) else {
                continue;
            };
            for line in &p.lines {
                let shift = t.shift(line);
                let (mut x0, mut x1) = (f32::INFINITY, f32::NEG_INFINITY);
                for g in &p.glyphs[line.glyphs.clone()] {
                    if h.range.contains(&g.cluster) {
                        x0 = x0.min(g.x + shift);
                        x1 = x1.max(g.x + shift + g.advance);
                    }
                }
                if x0 < x1 {
                    let rect = Rect::new(ox + x0, oy + line.top, x1 - x0, line.height);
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

    fn highlight_lines(&mut self, t: &TextLayout, h: &Highlight, lines: [Option<Arc<Decoration>>; 3], cuts: &[Cut]) {
        if lines.iter().all(Option::is_none) {
            return;
        }
        let p = &t.paragraph;
        let mut by = None;
        // Glyphs next to each other share a line, whatever their fonts: it's placed by the first's.
        let mut joined: Option<Range<usize>> = None;
        for (i, j) in covered(p, h) {
            let by = *by.get_or_insert((p.glyphs[i].font, p.glyphs[i].size));
            match &mut joined {
                Some(r) if r.end == i => r.end = j,
                r => {
                    if let Some(done) = r.replace(i..j) {
                        self.decoration(t, done, by, lines.clone(), cuts);
                    }
                }
            }
        }
        if let Some((last, by)) = joined.zip(by) {
            self.decoration(t, last, by, lines, cuts);
        }
    }

    fn highlight_shadows(&mut self, t: &TextLayout, h: &Highlight, cuts: &[Cut]) {
        if h.style.shadow.is_empty() {
            return;
        }
        let p = &t.paragraph;
        let (ox, oy) = self.text_at(t);
        for (i, j) in covered(p, h) {
            let first = p.glyphs[i];
            let Some(style) = self.run_style(t, first.style) else {
                continue;
            };
            let ink = h.style.color.unwrap_or_else(|| style.text_color());
            let (ctx, skew) = (self.ctx(style), self.skew(t, first.style));
            for s in h.style.shadow.iter().rev() {
                let color = s.color.resolve(ink);
                if color.is_transparent() {
                    continue;
                }
                let offset = [px(s.x, &ctx), px(s.y, &ctx)];
                let blur = px(s.blur, &ctx).max(0.0) / 2.0;
                let mut line = 0;
                let positions = p.glyphs[i..j].iter().enumerate().filter_map(|(k, g)| {
                    while line + 1 < p.lines.len() && i + k >= p.lines[line].glyphs.end {
                        line += 1;
                    }
                    (!Cut::hides(cuts, line, i + k)).then(|| GlyphPos {
                        glyph: g.glyph,
                        x: g.x + p.lines.get(line).map_or(0.0, |l| t.shift(l)),
                        y: g.y,
                    })
                });
                let origin = [ox + offset[0], oy + offset[1]];
                self.push_glyphs(first.font, first.size, color, [skew, blur], origin, positions);
                if let Some(Cmd::Glyphs { mask, .. }) = self.cmds.last_mut() {
                    *mask = true;
                }
            }
        }
    }
}
