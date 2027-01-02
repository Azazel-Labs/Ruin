//! Spreading a line's characters out to fill its width, as `ruby-align: space-between` and `space-around` and
//! `text-align: justify` do.

use crate::text::{Glyph, Line, Paragraph, TextAlign, paragraph_id};

/// Lines justified, or aligned one way and the last line another (CSS `text-align`, `text-align-last` and
/// `text-justify`), sides resolved to physical ones.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Justify {
    /// How each line but the last is set: the last of the paragraph, and each before a forced break.
    pub lines: LineAlign,
    /// How the last line is set.
    pub last: LineAlign,
    /// Where a line to justify goes when it has no justification opportunities: the start side, left or right.
    pub start: LineAlign,
    /// Where text may be spaced apart.
    pub by: JustifyBy,
}

/// How a line of a [`Justify`] paragraph is set.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LineAlign {
    Left,
    Right,
    Center,
    /// Spread to fill its width at its justification opportunities.
    Justify,
}

/// Where a justified line may be spaced apart (CSS `text-justify`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum JustifyBy {
    /// After each space, and before and after each CJK character.
    #[default]
    Auto,
    /// After each word separator (`inter-word`).
    Words,
    /// Between every two clusters (`inter-character`).
    Characters,
}

impl Justify {
    /// How `line` of `text` is set: as the last line if it ends its paragraph or the text.
    fn line(&self, line: &Line, text: &str) -> LineAlign {
        let end = line.range.end.min(text.len());
        let last = end >= text.len()
            || text[..end].ends_with('\n')
            || text[end..].starts_with('\n')
            || text[end..].starts_with('\u{2029}');
        if last { self.last } else { self.lines }
    }
}

impl LineAlign {
    /// The alignment that moves a line whole as it is set, or `start` for one to justify.
    pub(crate) fn whole(self, start: LineAlign) -> TextAlign {
        match self {
            LineAlign::Left => TextAlign::Left,
            LineAlign::Right => TextAlign::Right,
            LineAlign::Center => TextAlign::Center,
            LineAlign::Justify => start.whole(LineAlign::Left),
        }
    }
}

/// Aligns line `line` of glyphs `glyphs` (left-aligned, as laid out) in `width` as `align` has it: for a spreading
/// alignment ([`TextAlign::distributes`]), the room the line leaves is shared out among its justification
/// opportunities, where text may be spaced apart: after each space, and before and after each CJK character
/// (an ideograph, kana, hangul or a full-width form), as `text-justify: auto` has them. `space-between` gives each
/// opportunity a share; `space-around` gives one more share, half before the line and half after it. A line with
/// no opportunities, or no room to spare, is centered. Other alignments move the line as [`Line::shift`] does. A
/// [`TextAlign::Justify`] line is set as its [`Justify`] says, justified with its `by` opportunities, and put at
/// its start when it has none.
pub fn distribute(glyphs: &mut [Glyph], line: &mut Line, text: &str, width: f32, align: TextAlign) {
    let (align, by) = match align {
        TextAlign::Justify(j) => match j.line(line, text) {
            LineAlign::Justify => (TextAlign::SpaceBetween, Some(j)),
            other => (other.whole(j.start), None),
        },
        other => (other, None),
    };
    let [left, right] = line.inset;
    let room = width - left - right;
    let extra = room - line.width;
    // Where the shares go: the glyphs each starts after one (ruby text is a few characters).
    let at: Vec<usize> = if align.distributes() && extra > 0.0 {
        gaps(glyphs, text, line.range.end, by.map_or(JustifyBy::Auto, |j| j.by)).collect()
    } else {
        Vec::new()
    };
    let opportunities = at.len();
    if opportunities == 0 {
        // A justified line with none is at its start; a ruby's is centered.
        let align = by.map_or(align, |j| j.start.whole(LineAlign::Left));
        let shift = line.shift(width, align);
        for g in glyphs.iter_mut() {
            g.x += shift;
        }
        line.x += shift;
        return;
    }
    let (share, start) = match align {
        TextAlign::SpaceAround => {
            let share = extra / (opportunities + 1) as f32;
            (share, left + 0.5 * share)
        }
        _ => (extra / opportunities as f32, left),
    };
    // Each glyph moves by the shares of the opportunities before it: a glyph's cluster is where it gains one.
    let shift = start - line.x;
    let mut before = 0usize;
    for (i, g) in glyphs.iter_mut().enumerate() {
        if at.get(before) == Some(&i) {
            before += 1;
        }
        g.x += shift + share * before as f32;
    }
    line.x = start;
    line.width += share * opportunities as f32;
}

/// A paragraph laid out unwrapped or at `width` (left-aligned, left to right), set in a box `width` wide (the
/// widest line's if `None`) and aligned as `align` has it (see [`distribute`]): what laying it out there would give.
pub fn align_paragraph(p: &Paragraph, text: &str, width: Option<f32>, align: TextAlign) -> Paragraph {
    let width = width.unwrap_or(p.content_width);
    let mut out = p.clone();
    // A left-aligned line moves only when it's right to left and too long (see `Line::shift`).
    if align != TextAlign::Left || out.lines.iter().any(|l| l.rtl) {
        out.id = paragraph_id();
        let Paragraph { glyphs, lines, .. } = &mut out;
        for line in &mut *lines {
            distribute(&mut glyphs[line.glyphs.clone()], line, text, width, align);
        }
    }
    out
}

/// The indices of the glyphs that start after a justification opportunity, in `glyphs`' order: where one glyph's
/// cluster gives way to the next's and either is a CJK character or the first is a space (`by` words: the first is
/// a word separator; by characters: any). Trailing spaces (at or past the line's last character, `end`) have none.
fn gaps<'a>(glyphs: &'a [Glyph], text: &'a str, end: usize, by: JustifyBy) -> impl Iterator<Item = usize> + 'a {
    let char_at = move |g: &Glyph| text.get(g.cluster as usize..).and_then(|s| s.chars().next());
    // Where the last character that isn't a trailing space is: no opportunity is after it. In right-to-left text the
    // spaces after it are the first glyphs.
    let last = (glyphs.iter())
        .filter(|g| (g.cluster as usize) < end && !char_at(g).is_some_and(char::is_whitespace))
        .map(|g| g.cluster)
        .max();
    glyphs.windows(2).enumerate().filter_map(move |(i, w)| {
        let (a, b) = (&w[0], &w[1]);
        if a.cluster == b.cluster || last.is_none_or(|l| a.cluster.max(b.cluster) > l) {
            return None;
        }
        let (ca, cb) = (char_at(a), char_at(b));
        let opens = match by {
            JustifyBy::Auto => ca.is_some_and(|c| c == ' ' || c == '\u{3000}' || cjk(c)) || cb.is_some_and(cjk),
            JustifyBy::Words => ca.is_some_and(crate::text::spacing::separates_words),
            JustifyBy::Characters => true,
        };
        opens.then_some(i + 1)
    })
}

/// Whether `c` is set apart from its neighbors when CJK text is justified: an ideograph, kana, hangul, bopomofo or
/// a full-width form.
fn cjk(c: char) -> bool {
    matches!(
        c as u32,
        0x1100..=0x11FF
            | 0x2E80..=0x2FDF
            | 0x3040..=0x30FF
            | 0x3100..=0x312F
            | 0x3130..=0x318F
            | 0x31A0..=0x31FF
            | 0x3400..=0x4DBF
            | 0x4E00..=0x9FFF
            | 0xAC00..=0xD7AF
            | 0xF900..=0xFAFF
            | 0xFF00..=0xFFEF
            | 0x20000..=0x3FFFF
    )
}
