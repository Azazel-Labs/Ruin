//! Characters standing upright in vertical lines (CSS `text-orientation` and `text-combine-upright`): which do, the
//! forms fonts draw them in there, and the room they take down the line.
//!
//! A vertical line is shaped across the page and turned (see `layout::vertical`). A character that stands takes its
//! height along the line rather than its width, so its span's letter spacing makes up the difference: lines break and
//! boxes fit by what it takes. A run of Han and kana, as tall as they're wide, stays one span.

use super::shaping::reads_nastaliq;
use super::tables::{i16_at, table_at, u16_at};
use super::*;

mod orientations;
#[cfg(test)]
mod tests;

/// How a run's characters stand in the line.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Standing {
    /// Along the line: all text across the page, and what a vertical line turns whole.
    #[default]
    Along,
    /// Upright where their script is written so (Han, kana, Hangul), the rest along the line (`mixed`).
    Mixed,
    /// Every one upright (`upright`).
    Upright,
    /// Together, upright, in the room of one, without their letter spacing (`text-combine-upright: all`).
    Combined,
}

/// A character's `Vertical_Orientation` ([UAX 50](https://www.unicode.org/reports/tr50/)).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Orientation {
    /// Turned with the line.
    R,
    /// Upright.
    U,
    /// Upright, in a form of its own: small kana, commas and full stops, which sit elsewhere in their cell.
    Tu,
    /// Upright in a form of its own; turned with the line in a font without one: brackets and long vowel marks.
    Tr,
}

pub(crate) fn orientation(c: char) -> Orientation {
    let c = c as u32;
    if c < 0xa7 {
        return Orientation::R;
    }
    let ranges = orientations::ORIENTATIONS;
    let i = ranges.partition_point(|&(_, end, _)| end < c);
    match ranges.get(i) {
        Some(&(start, _, o)) if start <= c => o,
        _ => Orientation::R,
    }
}

/// Whether `c` is drawn with the character before it, whatever its own orientation.
pub(crate) fn joins(c: char) -> bool {
    matches!(c as u32,
        0x300..=0x36f | 0x1ab0..=0x1aff | 0x1dc0..=0x1dff | 0x200d | 0x20d0..=0x20ff | 0x302a..=0x302f
        | 0x3099 | 0x309a | 0xfe00..=0xfe0f | 0xfe20..=0xfe2f | 0x1f3fb..=0x1f3ff | 0xe0020..=0xe007f
        | 0xe0100..=0xe01ef)
}

/// Whether `c` is one of the characters a combined cell is shared by: one that's drawn, on its own.
pub(crate) fn takes_share(c: char) -> bool {
    !joins(c) && !invisible(c)
}

/// A form a font may have for a character: the feature that asks for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Form {
    /// Its usual one.
    Plain,
    /// For vertical lines.
    Vertical,
    /// Two, three or four to a cell.
    Half,
    Third,
    Quarter,
}

impl Form {
    /// The form of each of `n` characters combined in one cell.
    pub(crate) fn combined(n: usize) -> Form {
        match n {
            2 => Form::Half,
            3 => Form::Third,
            4 => Form::Quarter,
            _ => Form::Plain,
        }
    }

    fn feature(self) -> Option<[u8; 4]> {
        match self {
            Form::Plain => None,
            Form::Vertical => Some(*b"vert"),
            Form::Half => Some(*b"hwid"),
            Form::Third => Some(*b"twid"),
            Form::Quarter => Some(*b"qwid"),
        }
    }
}

/// A character in a font, in a [`Form`]: its glyph, whether that's another than its usual one, and the room it takes
/// across the page and down it, in em.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Formed {
    pub(crate) glyph: u32,
    pub(crate) own: bool,
    pub(crate) wide: f32,
    pub(crate) tall: f32,
}

/// Where a font's tables of vertical metrics are in its file.
#[derive(Clone, Copy, Debug)]
pub(crate) struct VerticalTables {
    vmtx: usize,
    /// How many glyphs have a height of their own: the rest have the last one's.
    heights: usize,
    vorg: Option<usize>,
    /// Em per font unit, at the size the font is drawn (`size-adjust` and `font-size-adjust`).
    unit: f32,
}

/// The features of characters that stand: what's between two letters across the page isn't down it.
const APART: [[u8; 4]; 4] = [*b"kern", *b"liga", *b"clig", *b"calt"];

impl TextEngine {
    /// Splits `spans` of `text` where characters of `runs` stand upright, each part's letter spacing such that a
    /// character takes its height, or its share of a combined cell, along the line; and asks for their forms.
    pub(crate) fn stand_spans(&mut self, text: &str, runs: &[TextRun], ids: &[FontId], spans: &mut Vec<Span>) {
        if runs.iter().all(|r| r.spacing.standing == Standing::Along) {
            return;
        }
        // The fonts that fall back, looked for once a character needs them.
        let mut extra = None;
        let nastaliq = reads_nastaliq(text, spans);
        let mut asked: Vec<(Form, Range<usize>)> = Vec::new();
        for span in std::mem::take(spans) {
            let run = runs.iter().find(|r| r.range.contains(&span.range.start));
            let (Some(run), Some(t)) = (run, text.get(span.range.clone())) else {
                spans.push(span);
                continue;
            };
            let standing = run.spacing.standing;
            if standing == Standing::Along || span.inline_box.is_some() || run.spacing.tab.is_some() {
                spans.push(span);
                continue;
            }
            if standing == Standing::Combined {
                let all = text.get(run.range.clone()).unwrap_or(t);
                let n = all.chars().filter(|&c| takes_share(c)).count().max(1);
                let form = Form::combined(n);
                let mut wide = 0.0;
                for c in all.chars().filter(|&c| takes_share(c)) {
                    let font = self.font_of(c, ids[span.fonts], text, ids, nastaliq, &mut extra);
                    wide += self.formed(font, c, form).wide * span.size;
                }
                asked.push((form, span.range.clone()));
                spans.push(Span {
                    letter_spacing: (span.size - wide) / n as f32,
                    ..span
                });
                continue;
            }
            let first = spans.len();
            let part = |range: Range<usize>, letter_spacing: f32| Span {
                range,
                letter_spacing,
                edges: [0.0; 2],
                ..span.clone()
            };
            // Where the part being read starts, and its spacing.
            let (mut from, mut spacing) = (span.range.start, None);
            for (i, c) in t.char_indices() {
                let at = span.range.start + i;
                if joins(c) {
                    if let Some((_, r)) = asked.last_mut().filter(|(_, r)| r.end == at) {
                        r.end += c.len_utf8();
                    }
                    continue;
                }
                let font = self.font_of(c, ids[span.fonts], text, ids, nastaliq, &mut extra);
                let mut by = span.letter_spacing;
                if !invisible(c) && self.stands(font, c, standing) {
                    let f = self.formed(font, c, Form::Vertical);
                    by += (f.tall - f.wide) * span.size;
                    let end = at + c.len_utf8();
                    match asked.last_mut() {
                        Some((Form::Vertical, r)) if r.end == at => r.end = end,
                        _ => asked.push((Form::Vertical, at..end)),
                    }
                }
                if let Some(was) = spacing
                    && f32::abs(was - by) > 1e-3
                {
                    spans.push(part(from..at, was));
                    from = at;
                    spacing = Some(by);
                }
                spacing.get_or_insert(by);
            }
            spans.push(part(from..span.range.end, spacing.unwrap_or(span.letter_spacing)));
            spans[first].edges[0] = span.edges[0];
            spans.last_mut().expect("a span").edges[1] = span.edges[1];
        }
        // Before the runs' own, which a page's `font-feature-settings` are among.
        for (form, range) in asked {
            self.ask(form, range);
        }
    }

    /// Asks for `form` over bytes `range` of what's shaped next.
    fn ask(&mut self, form: Form, range: Range<usize>) {
        let on = form.feature().map(|tag| (tag, 1));
        let settings = on.into_iter().chain(APART.map(|tag| (tag, 0)));
        FontFeatures::new(settings).append_to(&mut self.shaper, range);
    }

    /// Whether `c`, drawn in `font`, stands in a line as `standing` says.
    pub(crate) fn stands(&mut self, font: FontId, c: char, standing: Standing) -> bool {
        match standing {
            Standing::Along => false,
            Standing::Upright | Standing::Combined => true,
            Standing::Mixed => match orientation(c) {
                Orientation::R => false,
                Orientation::U | Orientation::Tu => true,
                Orientation::Tr => self.formed(font, c, Form::Vertical).own,
            },
        }
    }

    /// `c` in `font`, in `form` or its usual one where the font has no such form.
    pub(crate) fn formed(&mut self, font: FontId, c: char, form: Form) -> Formed {
        let key = (font, c, form);
        if let Some(&f) = self.forms.get(&key) {
            return f;
        }
        let mut s = [0; 4];
        let s = &*c.encode_utf8(&mut s);
        let features = std::mem::take(&mut self.shaper.features);
        self.ask(form, 0..s.len());
        let f = &self.fonts[font.0 as usize];
        let line = self.shaper.shape_line(f, s);
        let plain = f.glyph(c);
        self.shaper.features = features;
        let glyph = line.glyphs.first().map_or(0, |g| g.glyph);
        let formed = Formed {
            glyph,
            own: glyph != 0 && plain.is_some_and(|p| p != glyph),
            wide: line.width,
            tall: self.standing_metrics(font, glyph).0,
        };
        self.forms.insert(key, formed);
        formed
    }

    /// The hyphen drawn for `hyphen` in `font`: one it lacks (U+2010) is a hyphen-minus.
    pub(crate) fn hyphen_in(&self, font: FontId, hyphen: char) -> char {
        let lacks = hyphen == '\u{2010}' && !self.fonts[font.0 as usize].has_glyph(hyphen);
        if lacks { '-' } else { hyphen }
    }

    /// The font `c` is drawn in, in text in `font`: as [`TextEngine::lay_lines`] looks, in `font`, the rest of its
    /// family's, the built-in, then those that fall back (`extra`, once they're looked for) for `text`, in `ids`.
    fn font_of(
        &mut self,
        c: char,
        font: FontId,
        text: &str,
        ids: &[FontId],
        nastaliq: bool,
        extra: &mut Option<Vec<FontId>>,
    ) -> FontId {
        if self.draws(font, c) {
            return font;
        }
        let builtin = self.instance(self.builtin, 400);
        let own = self
            .segments_of(font)
            .iter()
            .copied()
            .chain([builtin])
            .find(|&f| self.draws(f, c));
        if let Some(f) = own {
            return f;
        }
        if !self.falls_back() {
            return font;
        }
        let extra = extra.get_or_insert_with(|| self.fallbacks_for(text, ids, nastaliq));
        let mut weighted = Vec::with_capacity(extra.len());
        self.fallbacks_at_weight_of(font, extra, &mut weighted);
        weighted.into_iter().find(|&f| self.draws(f, c)).unwrap_or(font)
    }

    /// The middle of a line of `font` at `size`, whose baseline is at `baseline`: its central baseline, halfway between
    /// its font's ascent and descent, whichever font draws the characters.
    #[doc(hidden)]
    pub fn central_baseline(&mut self, font: FontId, baseline: f32, size: f32) -> f32 {
        let (ascent, descent, _) = self.metrics(font);
        baseline - 0.5 * (ascent - descent) * size
    }

    /// Where `g`, character `c` standing upright, is drawn from, when the room it takes down its line starts at `top`,
    /// in the line's middle.
    #[doc(hidden)]
    pub fn stand_at(&mut self, g: &Glyph, c: char, (middle, top): (f32, f32)) -> (f32, f32) {
        let f = self.formed(g.font, c, Form::Vertical);
        let (_, origin) = self.standing_metrics(g.font, g.glyph);
        let (x, y) = (middle - 0.5 * f.wide * g.size, top + origin * g.size);
        // Without a form of the font's, the comma and full stop that sit at the bottom left of their cell across sit at
        // its top right down.
        if !f.own && matches!(c, '\u{3001}' | '\u{3002}' | '\u{FF0C}' | '\u{FF0E}') {
            return (x + 0.5 * g.size, y - 0.5 * g.size);
        }
        (x, y)
    }

    /// The room upright `glyph` takes down its line, and how far below its top its baseline is, in em: from the
    /// font's vertical metrics, or its ascent and descent where it has none, as browsers do.
    pub(crate) fn standing_metrics(&mut self, font: FontId, glyph: u32) -> (f32, f32) {
        let (ascent, descent, _) = self.metrics(font);
        let without = (ascent + descent, ascent);
        let (face, _) = self.instance_of[font.0 as usize];
        let data = self.faces[face].data.clone();
        let index = self.faces[face].index;
        let (_, scale) = self.drawn(font);
        let tables = *self
            .vertical_tables
            .entry(font)
            .or_insert_with(|| VerticalTables::read(&data, index, scale));
        let Some(t) = tables else { return without };
        let Some((tall, bearing)) = t.height(&data, glyph) else {
            return without;
        };
        let origin = match t.origin(&data, glyph) {
            Some(y) => y,
            // The top of its ink, and the room above that.
            None => match self.glyph_ink(font, glyph) {
                Some([_, top]) => top + bearing,
                None => ascent,
            },
        };
        (tall, origin)
    }
}

impl VerticalTables {
    /// Those of the `index`th font in `data`, drawn `scale` as big; `None` for one that has no vertical metrics.
    fn read(data: &[u8], index: u32, scale: f32) -> Option<VerticalTables> {
        let heights = usize::from(u16_at(data, table_at(data, index, b"vhea")? + 34)?);
        let em = u16_at(data, table_at(data, index, b"head")? + 18)?;
        (heights > 0 && em > 0).then_some(VerticalTables {
            vmtx: table_at(data, index, b"vmtx")?,
            heights,
            vorg: table_at(data, index, b"VORG"),
            unit: scale / f32::from(em),
        })
    }

    /// `glyph`'s height and the room above its ink, in em.
    fn height(&self, data: &[u8], glyph: u32) -> Option<(f32, f32)> {
        let glyph = glyph as usize;
        let tall = u16_at(data, self.vmtx + 4 * glyph.min(self.heights - 1))?;
        let bearing = match glyph.checked_sub(self.heights) {
            None => i16_at(data, self.vmtx + 4 * glyph + 2),
            Some(past) => i16_at(data, self.vmtx + 4 * self.heights + 2 * past),
        }?;
        Some((f32::from(tall) * self.unit, f32::from(bearing) * self.unit))
    }

    /// How far `glyph`'s baseline is below its top, in em, where the font says (`VORG`).
    fn origin(&self, data: &[u8], glyph: u32) -> Option<f32> {
        let t = self.vorg?;
        let count = usize::from(u16_at(data, t + 6)?);
        let record = |i: usize| t + 8 + 4 * i;
        let (mut from, mut to) = (0, count);
        while from < to {
            let mid = (from + to) / 2;
            match u32::from(u16_at(data, record(mid))?).cmp(&glyph) {
                std::cmp::Ordering::Equal => return Some(f32::from(i16_at(data, record(mid) + 2)?) * self.unit),
                std::cmp::Ordering::Less => from = mid + 1,
                std::cmp::Ordering::Greater => to = mid,
            }
        }
        Some(f32::from(i16_at(data, t + 4)?) * self.unit)
    }
}
