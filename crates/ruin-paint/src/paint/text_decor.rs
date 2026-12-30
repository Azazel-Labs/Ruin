//! Where decoration lines go (`text-underline-position`, `text-underline-offset`), where they skip the glyphs'
//! ink (`text-decoration-skip-ink`), and emphasis marks (`text-emphasis`).

use super::*;
use crate::layout::Frame;
use crate::style::computed::{EmphasisStyle, SkipInk, TextOrientation, UnderlineMetric, UnderlineSide, WritingMode};
use ruin_css::sort::Sort as _;

/// A font's metrics at a size, in pixels, as decoration lines are placed by them.
pub(crate) struct Placing {
    /// The font's underline's center above the baseline and its thickness.
    pub under: f32,
    pub thickness: f32,
    /// The text's over and under edges, above and below the baseline.
    pub ascent: f32,
    pub descent: f32,
}

/// Where decoration line `kind` (underline, overline, line-through) as thick as `h` has its top, below the
/// baseline (above it, negative). In vertical typographic mode (`vertical`) an underline on the right goes on
/// the over side, and the overline then on the under side.
pub(crate) fn line_top(kind: usize, d: &Decoration, h: f32, m: &Placing, vertical: bool) -> f32 {
    let over = vertical && d.position.side == UnderlineSide::Right;
    match kind {
        // Its offset away from the text, from the over edge.
        0 if over => -m.ascent - d.offset.unwrap_or(0.0) - h,
        // From the top of the font's own underline, a thicker line growing away from the text.
        0 => match (d.position.metric, d.offset) {
            (UnderlineMetric::Auto, Some(o)) => o,
            (UnderlineMetric::Auto | UnderlineMetric::FromFont, o) => -m.under - 0.5 * m.thickness + o.unwrap_or(0.0),
            (UnderlineMetric::Under, o) => m.descent + o.unwrap_or(0.0),
        },
        1 if over => m.descent - h,
        1 => -m.ascent,
        // A third of the ascent up, about half the x-height.
        _ => -m.ascent / 3.0 - 0.5 * h,
    }
}

/// Whether text in this style has emphasis marks.
pub(crate) fn emphasized(style: &ComputedStyle) -> bool {
    !matches!(style.decor().emphasis_style, EmphasisStyle::None)
}

/// Whether a character gets an emphasis mark: not a space, punctuation, nor a control or format character.
fn takes_mark(c: char) -> bool {
    let u = c as u32;
    let punctuation = matches!(
        c,
        '!' | '"'
            | '#'
            | '%'
            | '&'
            | '\''
            | '('
            | ')'
            | '*'
            | ','
            | '-'
            | '.'
            | '/'
            | ':'
            | ';'
            | '?'
            | '@'
            | '['
            | '\\'
            | ']'
            | '_'
            | '{'
            | '}'
            | '\u{a1}'
            | '\u{a7}'
            | '\u{ab}'
            | '\u{b6}'
            | '\u{b7}'
            | '\u{bb}'
            | '\u{bf}'
    ) || matches!(u,
            0x2010..=0x2027 | 0x2030..=0x205e | 0x3001..=0x3003 | 0x3008..=0x3011 | 0x3014..=0x301f | 0x3030
            | 0x303d | 0x30fb | 0xfe10..=0xfe19 | 0xfe30..=0xfe52 | 0xfe54..=0xfe61 | 0xfe63 | 0xfe68 | 0xfe6a
            | 0xfe6b | 0xff01..=0xff03 | 0xff05..=0xff0a | 0xff0c..=0xff0f | 0xff1a | 0xff1b | 0xff1f | 0xff20
            | 0xff3b..=0xff3d | 0xff3f | 0xff5b | 0xff5d | 0xff5f..=0xff65);
    let format = matches!(u, 0xad | 0x600..=0x605 | 0x200b..=0x200f | 0x202a..=0x202e | 0x2060..=0x2064 | 0xfeff);
    !(c.is_whitespace() || c.is_control() || punctuation || format)
}

/// Whether a character is Han, kana, Bopomofo or Hangul, whose ink `text-decoration-skip-ink: auto` doesn't
/// skip: they're dense, and set close to the line.
fn cjk(c: char) -> bool {
    matches!(c as u32,
        0x1100..=0x11ff | 0x2e80..=0x2fdf | 0x3005..=0x3007 | 0x3021..=0x3029 | 0x3038..=0x303b
        | 0x3040..=0x318f | 0x31a0..=0x31bf | 0x31f0..=0x31ff | 0x3400..=0x4dbf | 0x4e00..=0x9fff
        | 0xa960..=0xa97f | 0xac00..=0xd7ff | 0xf900..=0xfaff | 0xff66..=0xffdc | 0x20000..=0x3ffff)
}

/// What of a decoration line across `x0..x1` is under text, into `out`: all but the pictures, controls and inline blocks
/// among `glyphs`, which aren't decorated.
pub(crate) fn beside_boxes(glyphs: &[crate::text::Glyph], [x0, x1]: [f32; 2], out: &mut Vec<[f32; 2]>) {
    out.clear();
    let mut from = x0;
    // Left to right, as a line's glyphs are.
    for g in glyphs
        .iter()
        .filter(|g| g.glyph == crate::text::INLINE_BOX && g.advance > 0.0)
    {
        if g.x > from {
            out.push([from, g.x.min(x1)]);
        }
        from = from.max(g.x + g.advance);
    }
    if from < x1 {
        out.push([from, x1]);
    }
}

impl Builder<'_> {
    /// Whether text `t` is set in vertical typographic mode: lines down the page, its characters as vertical
    /// script sets them rather than turned whole (`sideways`).
    pub(crate) fn vertical_typography(&self, t: &TextLayout) -> bool {
        t.frame != Frame::Page
            && self.styles.get(t.owner).is_some_and(|s| {
                matches!(s.writing_mode, WritingMode::VerticalRl | WritingMode::VerticalLr)
                    && s.text_orientation != TextOrientation::Sideways
            })
    }

    /// Where decoration line `d` across `x0..x1` of line `n` (paragraph x, before its shift), from `top` down to
    /// `bottom` (paragraph y), leaves gaps for the ink of the glyphs it crosses: the x intervals it's drawn
    /// in, into `out`. All of it where it skips none.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn ink_skipped(
        &mut self,
        t: &TextLayout,
        d: &Decoration,
        n: usize,
        [x0, x1]: [f32; 2],
        [top, bottom]: [f32; 2],
        cuts: &[Cut],
        out: &mut Vec<[f32; 2]>,
    ) {
        out.clear();
        out.push([x0, x1]);
        if d.skip_ink == SkipInk::None || d.style == DecorationStyle::Wavy {
            return;
        }
        let p = &t.paragraph;
        let line = &p.lines[n];
        let text = t.content.text.as_str();
        // Ink a whole pixel or the line's thickness away is skipped too, so the gaps show.
        let margin = (bottom - top).max(1.0);
        let mut gaps: Vec<[f32; 2]> = Vec::new();
        for k in line.glyphs.clone() {
            let g = p.glyphs[k];
            if g.glyph == crate::text::INLINE_BOX
                || g.size <= 0.0
                || Cut::hides(cuts, n, k)
                || t.is_upright(k)
                || g.x > x1 + g.size
                || g.x + g.advance < x0 - g.size
            {
                continue;
            }
            if d.skip_ink == SkipInk::Auto
                && text
                    .get(g.cluster as usize..)
                    .and_then(|s| s.chars().next())
                    .is_some_and(cjk)
            {
                continue;
            }
            let (lo, hi) = ((g.y - bottom) / g.size, (g.y - top) / g.size);
            let italic = t
                .content
                .run_styles
                .get(g.style as usize)
                .is_some_and(|r| r.synthetic_italic);
            let skew = if italic { ITALIC_SKEW } else { 0.0 };
            for &[a, b] in self.engine.ink_crossings(g.font, g.glyph, lo, hi).iter() {
                let (a, b) = (a + skew * lo.min(hi), b + skew * hi.max(lo));
                gaps.push([g.x + a * g.size - margin, g.x + b * g.size + margin]);
            }
        }
        if gaps.is_empty() {
            return;
        }
        gaps.order_by(|a, b| a[0].total_cmp(&b[0]));
        out.clear();
        let mut from = x0;
        for [a, b] in gaps {
            if a > from {
                out.push([from, a.min(x1)]);
            }
            from = from.max(b);
            if from >= x1 {
                break;
            }
        }
        if from < x1 {
            out.push([from, x1]);
        }
        // Slivers left between gaps aren't drawn.
        out.retain(|&[a, b]| b - a >= 0.5);
    }

    /// Draws the emphasis marks of text `t`'s characters, each centered on its character over or under it, or
    /// in vertical typographic mode (`vertical`), right or left of it standing upright, on the page.
    pub(crate) fn emphasis_marks(&mut self, t: &TextLayout, vertical: bool) {
        let styles = self.styles;
        if !t.nodes().any(|n| styles.get(n).is_some_and(emphasized)) {
            return;
        }
        let p = &t.paragraph;
        let (ox, oy) = self.text_at(t);
        let text = t.content.text.as_str();
        let cuts = std::mem::take(&mut self.cuts);
        let mut places: Vec<[f32; 2]> = Vec::new();
        let mut line = 0;
        for (i, j) in glyph_runs(p) {
            let first = p.glyphs[i];
            let Some(style) = t
                .node_of(first.style)
                .and_then(|n| styles.get(n))
                .filter(|s| s.visibility == Visibility::Visible)
            else {
                continue;
            };
            let decor = style.decor();
            let Some(mark) = decor.emphasis_style.mark(vertical) else {
                continue;
            };
            let color = decor.emphasis_color.resolve(style.color);
            // Half the text's size, shaped in its font.
            let size = first.size * 0.5;
            let shaped = self.mark(mark, first.font, size);
            let Some(shape_line) = shaped.lines.first() else {
                continue;
            };
            let Some(&mark_glyph) = shaped.glyphs.first() else {
                continue;
            };
            let width = shape_line.width;
            let (m_ascent, m_descent, _) = self.engine.metrics(mark_glyph.font);
            let (ascent, descent, _) = self.engine.metrics(first.font);
            let (ascent, descent) = (ascent * first.size, descent * first.size);
            places.clear();
            let mut k = i;
            while k < j {
                let g = p.glyphs[k];
                // A cluster's glyphs together, as one character.
                let mut end = k + 1;
                let (mut x0, mut x1) = (g.x, g.x + g.advance);
                while end < j && p.glyphs[end].cluster == g.cluster {
                    x0 = x0.min(p.glyphs[end].x);
                    x1 = x1.max(p.glyphs[end].x + p.glyphs[end].advance);
                    end += 1;
                }
                let at = k;
                k = end;
                while line + 1 < p.lines.len() && at >= p.lines[line].glyphs.end {
                    line += 1;
                }
                let marked = text
                    .get(g.cluster as usize..)
                    .and_then(|s| s.chars().next())
                    .is_some_and(takes_mark);
                if !marked || g.glyph == crate::text::INLINE_BOX || Cut::hides(&cuts, line, at) {
                    continue;
                }
                let x = 0.5 * (x0 + x1) + p.lines.get(line).map_or(0.0, |l| t.shift(l));
                if !vertical {
                    // Its em box against the text's over or under edge.
                    let y = if decor.emphasis_position.under {
                        g.y + descent + m_ascent * size
                    } else {
                        g.y - ascent - m_descent * size
                    };
                    places.push([x - 0.5 * width, y]);
                } else {
                    // Upright characters' em boxes are centered on the line's middle.
                    let (over, under) = if t.is_upright(at) {
                        let middle = g.y - 0.5 * (ascent - descent);
                        (middle - 0.5 * g.size, middle + 0.5 * g.size)
                    } else {
                        (g.y - ascent, g.y + descent)
                    };
                    let middle = if decor.emphasis_position.left {
                        under + 0.5 * size
                    } else {
                        over - 0.5 * size
                    };
                    let (px, py) = t.to_page(x, middle);
                    places.push([px - 0.5 * width, py + 0.5 * (m_ascent - m_descent) * size]);
                }
            }
            if places.is_empty() {
                continue;
            }
            let baseline = shape_line.baseline;
            for (a, b) in glyph_runs(&shaped) {
                let font = shaped.glyphs[a].font;
                let glyphs = &shaped.glyphs[a..b];
                let positions = places.iter().flat_map(|&[x, y]| {
                    glyphs.iter().map(move |m| GlyphPos {
                        glyph: m.glyph,
                        x: x + m.x,
                        y: y + m.y - baseline,
                    })
                });
                self.push_glyphs(font, shaped.glyphs[a].size, color, [0.0, 0.0], [ox, oy], positions);
            }
        }
        self.cuts = cuts;
    }

    /// Emphasis mark `mark` shaped in `font` at `size`.
    fn mark(&mut self, mark: &str, font: FontId, size: f32) -> Arc<Paragraph> {
        let run = [crate::text::TextRun {
            features: Default::default(),
            line_height: None,
            range: 0..mark.len(),
            font,
            size,
            style: 0,
            language: Default::default(),
            letter_spacing: 0.0,
            inline_box: None,
            vertical_align: crate::text::VerticalAlign::default(),
            edges: [0.0; 2],
            spaces: Default::default(),
            spacing: Default::default(),
        }];
        let params = ParagraphParams {
            width: None,
            wrap: false,
            break_words: crate::text::BreakWords::Overflowing,
            align: TextAlign::Left,
            metrics: (None).into(),
            base_rtl: Some(false),
            max_lines: None,
            fit: None,
            wrap_style: Default::default(),
        };
        self.engine.layout_shared(mark, &run, &params)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marks_skip_spaces_and_punctuation() {
        for c in ['a', '字', 'あ', '1', '$', '★'] {
            assert!(takes_mark(c), "{c}");
        }
        for c in [' ', '\u{3000}', '、', '。', '「', '!', '.', '\u{200b}', '\n', '—'] {
            assert!(!takes_mark(c), "{c:?}");
        }
    }

    #[test]
    fn underlines_go_where_their_position_and_offset_say() {
        let m = Placing {
            under: -2.0,
            thickness: 1.0,
            ascent: 14.0,
            descent: 4.0,
        };
        let mut d = Decoration {
            style: DecorationStyle::Solid,
            color: Color::BLACK,
            thickness: None,
            font: None,
            offset: None,
            position: Default::default(),
            skip_ink: SkipInk::Auto,
        };
        assert_eq!(line_top(0, &d, 2.0, &m, false), 1.5);
        assert_eq!(line_top(0, &d, 6.0, &m, false), 1.5);
        d.offset = Some(3.0);
        assert_eq!(line_top(0, &d, 2.0, &m, false), 3.0);
        d.position.metric = UnderlineMetric::Under;
        assert_eq!(line_top(0, &d, 2.0, &m, false), 7.0);
        d.position.metric = UnderlineMetric::FromFont;
        assert_eq!(line_top(0, &d, 2.0, &m, false), 4.5);
        // Right of vertical text: on the over side, its offset outward.
        d.position.side = UnderlineSide::Right;
        assert_eq!(line_top(0, &d, 2.0, &m, true), -19.0);
        assert_eq!(line_top(1, &d, 2.0, &m, true), 2.0);
        assert_eq!(line_top(1, &d, 2.0, &m, false), -14.0);
    }
}
