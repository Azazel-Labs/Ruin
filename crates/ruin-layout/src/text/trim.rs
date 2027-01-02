//! Trimming a paragraph's first and last lines to the edges of its text (CSS `text-box-trim` and `text-box-edge`),
//! and the font and glyph edges that takes.

use super::*;
use crate::style::computed::TextOrientation;
use crate::style::values::FontUnits;

/// Which of a paragraph's lines are trimmed, and to what: the first line's top to an over edge, the last line's
/// bottom to an under edge. Trimmed lines are as tall as what's left: glyphs past the edge overflow the paragraph.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LineTrim {
    /// The over edge the first line's top goes to; `None` leaves it.
    pub start: Option<TrimEdge>,
    /// The under edge the last line's bottom goes to; `None` leaves it.
    pub end: Option<TrimEdge>,
}

/// An edge a line is trimmed to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TrimEdge {
    /// Pixels from the line's baseline: above it for an over edge, below it for an under edge.
    Metric(f32),
    /// The ink of the line's glyphs: the top of its tallest (over) or the bottom of its deepest (under). A line
    /// that draws nothing (spaces, inline boxes alone) goes to `fallback`, as [`TrimEdge::Metric`] would.
    Ink { fallback: f32 },
}

impl TrimEdge {
    /// The edge of text `by` times as big.
    fn scaled(self, by: f32) -> TrimEdge {
        match self {
            TrimEdge::Metric(v) => TrimEdge::Metric(v * by),
            TrimEdge::Ink { fallback } => TrimEdge::Ink {
                fallback: fallback * by,
            },
        }
    }

    /// Its kind (0 for none) and pixels, for a cache key.
    fn bits(edge: Option<TrimEdge>) -> (u32, u32) {
        match edge {
            None => (0, 0),
            Some(TrimEdge::Metric(v)) => (1, v.to_bits()),
            Some(TrimEdge::Ink { fallback }) => (2, fallback.to_bits()),
        }
    }
}

impl LineTrim {
    /// Whether it trims nothing.
    pub fn is_none(self) -> bool {
        self.start.is_none() && self.end.is_none()
    }

    /// Whether either side goes to the glyphs' ink, which reading their outlines takes.
    pub fn inks(self) -> bool {
        matches!(self.start, Some(TrimEdge::Ink { .. })) || matches!(self.end, Some(TrimEdge::Ink { .. }))
    }

    /// The trim of a paragraph whose first and last lines' text was fitted by these factors (see [`TextFit`]).
    pub(crate) fn scaled(self, [first, last]: [f32; 2]) -> LineTrim {
        LineTrim {
            start: self.start.map(|e| e.scaled(first)),
            end: self.end.map(|e| e.scaled(last)),
        }
    }

    /// Its kinds and both sides' pixels, for a cache key.
    pub(crate) fn bits(self) -> [u32; 3] {
        let (a, x) = TrimEdge::bits(self.start);
        let (b, y) = TrimEdge::bits(self.end);
        [a | b << 2, x, y]
    }
}

/// A font's edges for [`LineTrim`], in em: each over edge's height above the baseline, each under edge's depth
/// below it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FontEdges {
    /// The text-over and text-under edges: its ascent and descent.
    pub ascent: f32,
    pub descent: f32,
    /// The top of its capitals: what the font says it is, or else its `H`'s.
    pub cap_height: f32,
    /// The top of its lowercase letters: what the font says it is, or else its `x`'s.
    pub x_height: f32,
    /// The ideographic em box's over and under sides: a square em sitting on the text-under edge.
    pub ideographic: [f32; 2],
    /// The ideographic character face's over and under sides: where its `水` (or with none, an ideograph's
    /// usual face, nine tenths of the em box) is inked.
    pub ideographic_ink: [f32; 2],
}

/// The cap height and x-height a font with no `H` or `x` is taken to have, in em (the suggestions in CSS Inline's
/// appendix on synthesizing baselines).
const CAP_HEIGHT: f32 = 0.66;
const X_HEIGHT: f32 = 0.5;

impl TextEngine {
    /// `font`'s edges for trimming lines to (see [`FontEdges`]), worked out the first time a font is asked for.
    pub fn font_edges(&mut self, font: FontId) -> FontEdges {
        if let Some(e) = self.edges.get(&font) {
            return *e;
        }
        let (ascent, descent, _) = self.metrics(font);
        let top = |e: &mut TextEngine, c: char| {
            let glyph = e.fonts.get(font.0 as usize)?.glyph(c)?;
            e.glyph_ink(font, glyph)
        };
        let made = &self.glyphs.fonts()[font.0 as usize];
        let (em, [cap, x]) = (made.made().scale, made.heights());
        let cap_height = cap.unwrap_or_else(|| top(self, 'H').map_or(CAP_HEIGHT * em, |[_, top]| top));
        let x_height = x.unwrap_or_else(|| top(self, 'x').map_or(X_HEIGHT * em, |[_, top]| top));
        let ideographic = [em - descent, descent];
        let ideographic_ink = match top(self, '水') {
            Some([bottom, top]) => [top, -bottom],
            None => [em - descent - 0.05 * em, descent - 0.05 * em],
        };
        let edges = FontEdges {
            ascent,
            descent,
            cap_height,
            x_height,
            ideographic,
            ideographic_ink,
        };
        self.edges.insert(font, edges);
        edges
    }

    /// What `ex`, `ch`, `cap`, `ic` and a normal `lh` are of the font `style` chooses. `ch` and `ic` are how much of its line a `0` and a
    /// `水` take: their height, where they stand upright in a vertical one.
    pub fn font_units(&mut self, style: &crate::style::ComputedStyle) -> FontUnits {
        let font = self.choose_for(style).font;
        let font = self.first_available(font);
        let mut units = self.units_of(font);
        let standing = match style.text_orientation {
            _ if !style.writing_mode.is_vertical() || style.writing_mode.is_sideways() => Standing::Along,
            TextOrientation::Mixed => Standing::Mixed,
            TextOrientation::Upright => Standing::Upright,
            TextOrientation::Sideways => Standing::Along,
        };
        for (unit, c) in [(&mut units.ch, '0'), (&mut units.ic, '水')] {
            if standing == Standing::Along {
                break;
            }
            let has = self.fonts.get(font.0 as usize).is_some_and(|f| f.has_glyph(c));
            if !has {
                // As tall as the em, whichever way it would lie.
                if standing == Standing::Upright {
                    *unit = 1.0;
                }
            } else if self.stands(font, c, standing) {
                *unit = self.formed(font, c, Form::Vertical).tall;
            }
        }
        units
    }

    /// What `ex`, `ch`, `cap` and `ic` are of `font` in a line across the page, worked out the first time it's asked for.
    pub(super) fn units_of(&mut self, font: FontId) -> FontUnits {
        if let Some(units) = self.units.get(&font) {
            return *units;
        }
        let edges = self.font_edges(font);
        let line = self.metrics(font).2;
        let mut advance = |text: &str| {
            let face = self.fonts.get(font.0 as usize)?;
            face.glyph(text.chars().next()?)?;
            Some(self.shaper.shape_line(face, text).width)
        };
        let units = FontUnits {
            ex: edges.x_height,
            ch: advance("0").unwrap_or(FontUnits::DEFAULT.ch),
            cap: edges.cap_height,
            ic: advance("水").unwrap_or(FontUnits::DEFAULT.ic),
            line,
        };
        self.units.insert(font, units);
        units
    }

    /// How far a glyph's outline reaches down and up from its baseline, in em with y up: `None` for a glyph that
    /// draws nothing. Read from its outline once, and kept.
    pub fn glyph_ink(&mut self, font: FontId, glyph: u32) -> Option<[f32; 2]> {
        let key = (font, glyph);
        if let Some(&ink) = self.inks.get(&key) {
            return (!ink[0].is_nan()).then_some(ink);
        }
        let ink = vertical_extent(&self.glyphs.outline(font, glyph));
        self.inks.insert(key, ink.unwrap_or([f32::NAN; 2]));
        ink
    }

    /// Trims `p`'s lines as `trim` asks, reading its glyphs' ink where it goes to that.
    pub(crate) fn trim_paragraph(&mut self, p: &mut Paragraph, trim: LineTrim) {
        if !trim.is_none() {
            trim_lines(p, trim, |font, glyph| self.glyph_ink(font, glyph));
        }
    }
}

/// The lowest and highest y a glyph's outline reaches, curves' extremes included; `None` for no outline.
fn vertical_extent(outline: &Outline) -> Option<[f32; 2]> {
    let mut range = [f32::INFINITY, f32::NEG_INFINITY];
    let mut take = |y: f32| range = [range[0].min(y), range[1].max(y)];
    for segment in outline.iter().flatten() {
        match *segment {
            OutlineSegment::Line([a, b]) => {
                take(a[1]);
                take(b[1]);
            }
            OutlineSegment::Quad([a, b, c]) => {
                take(a[1]);
                take(c[1]);
                // Where its derivative is zero: t = (a - b) / (a - 2b + c).
                let d = a[1] - 2.0 * b[1] + c[1];
                if d != 0.0 {
                    let t = (a[1] - b[1]) / d;
                    if (0.0..=1.0).contains(&t) {
                        let u = 1.0 - t;
                        take(u * u * a[1] + 2.0 * u * t * b[1] + t * t * c[1]);
                    }
                }
            }
            OutlineSegment::Cubic([a, b, c, d]) => {
                take(a[1]);
                take(d[1]);
                // Its derivative over 3 is qa t² + qb t + qc.
                let (qa, qb, qc) = (
                    -a[1] + 3.0 * b[1] - 3.0 * c[1] + d[1],
                    2.0 * (a[1] - 2.0 * b[1] + c[1]),
                    b[1] - a[1],
                );
                let roots: [Option<f32>; 2] = if qa.abs() < 1e-9 {
                    [(qb != 0.0).then(|| -qc / qb), None]
                } else {
                    let disc = qb * qb - 4.0 * qa * qc;
                    if disc < 0.0 {
                        [None, None]
                    } else {
                        let r = disc.sqrt();
                        [Some((-qb + r) / (2.0 * qa)), Some((-qb - r) / (2.0 * qa))]
                    }
                };
                for t in roots.into_iter().flatten().filter(|t| (0.0..=1.0).contains(t)) {
                    let u = 1.0 - t;
                    take(u * u * u * a[1] + 3.0 * u * u * t * b[1] + 3.0 * u * t * t * c[1] + t * t * t * d[1]);
                }
            }
        }
    }
    (range[0] <= range[1]).then_some(range)
}

/// Where the ink of `line`'s glyphs reaches, in the paragraph's y (down): the top of its tallest and the bottom of
/// its deepest, `None` if it draws nothing.
fn line_ink(p: &Paragraph, line: &Line, ink: &mut impl FnMut(FontId, u32) -> Option<[f32; 2]>) -> Option<[f32; 2]> {
    let mut range = [f32::INFINITY, f32::NEG_INFINITY];
    for g in &p.glyphs[line.glyphs.clone()] {
        if g.glyph == INLINE_BOX {
            continue;
        }
        if let Some([bottom, top]) = ink(g.font, g.glyph) {
            range = [range[0].min(g.y - top * g.size), range[1].max(g.y - bottom * g.size)];
        }
    }
    (range[0] <= range[1]).then_some(range)
}

/// Trims `p`'s first line's top and last line's bottom to `trim`'s edges: lines and glyphs move up by what comes
/// off the top, and the paragraph is as tall as its lines then are. `ink` gives a glyph's [`TextEngine::glyph_ink`].
pub(crate) fn trim_lines(p: &mut Paragraph, trim: LineTrim, mut ink: impl FnMut(FontId, u32) -> Option<[f32; 2]>) {
    if p.lines.is_empty() {
        return;
    }
    if let Some(edge) = trim.start {
        let first = &p.lines[0];
        let top = match edge {
            TrimEdge::Metric(v) => first.baseline - v,
            TrimEdge::Ink { fallback } => line_ink(p, first, &mut ink).map_or(first.baseline - fallback, |r| r[0]),
        };
        // What comes off the top (less than nothing grows the line).
        let by = (top - first.top).min(first.height);
        let line_top = first.top;
        for g in &mut p.glyphs {
            g.y -= by;
        }
        for line in p.lines.iter_mut() {
            line.top -= by;
            line.baseline -= by;
        }
        let first = &mut p.lines[0];
        first.height -= by;
        first.top = line_top;
        p.height -= by;
    }
    if let Some(edge) = trim.end {
        let last = p.lines.last().expect("a line");
        let bottom = match edge {
            TrimEdge::Metric(v) => last.baseline + v,
            TrimEdge::Ink { fallback } => line_ink(p, last, &mut ink).map_or(last.baseline + fallback, |r| r[1]),
        };
        let last = p.lines.last_mut().expect("a line");
        last.height = (bottom - last.top).max(0.0);
        p.height = last.top + last.height;
    }
}
