//! Spreading a line's characters out to fill its width, as `ruby-align: space-between` and `space-around` do.

use crate::text::{Glyph, Line, Paragraph, TextAlign, paragraph_id};

/// Aligns line `line` of glyphs `glyphs` (left-aligned, as laid out) in `width` as `align` has it: for a spreading
/// alignment ([`TextAlign::distributes`]), the room the line leaves is shared out among its justification
/// opportunities, where text may be spaced apart: after each space, and before and after each CJK character
/// (an ideograph, kana, hangul or a full-width form), as `text-justify: auto` has them. `space-between` gives each
/// opportunity a share; `space-around` gives one more share, half before the line and half after it. A line with
/// no opportunities, or no room to spare, is centered. Other alignments move the line as [`Line::shift`] does.
pub fn distribute(glyphs: &mut [Glyph], line: &mut Line, text: &str, width: f32, align: TextAlign) {
    let [left, right] = line.inset;
    let room = width - left - right;
    let extra = room - line.width;
    // Where the shares go: the glyphs each starts after one (ruby text is a few characters).
    let at: Vec<usize> = if align.distributes() && extra > 0.0 {
        gaps(glyphs, text, line.range.end).collect()
    } else {
        Vec::new()
    };
    let opportunities = at.len();
    if opportunities == 0 {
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
    if align != TextAlign::Left {
        out.id = paragraph_id();
        let Paragraph { glyphs, lines, .. } = &mut out;
        for line in &mut *lines {
            distribute(&mut glyphs[line.glyphs.clone()], line, text, width, align);
        }
    }
    out
}

/// The indices of the glyphs that start after a justification opportunity, in `glyphs`' order: where one glyph's
/// cluster gives way to the next's and either is a CJK character or the first is a space. Trailing spaces (at or
/// past the line's last character, `end`) have none.
fn gaps<'a>(glyphs: &'a [Glyph], text: &'a str, end: usize) -> impl Iterator<Item = usize> + 'a {
    let char_at = move |g: &Glyph| text.get(g.cluster as usize..).and_then(|s| s.chars().next());
    // The last glyph that isn't a trailing space: no opportunity is after it.
    let last = glyphs
        .iter()
        .rposition(|g| (g.cluster as usize) < end && !char_at(g).is_some_and(char::is_whitespace));
    glyphs.windows(2).enumerate().filter_map(move |(i, w)| {
        let (a, b) = (&w[0], &w[1]);
        if a.cluster == b.cluster || last.is_none_or(|l| i + 1 > l) {
            return None;
        }
        let (ca, cb) = (char_at(a), char_at(b));
        let opens = ca.is_some_and(|c| c == ' ' || c == '\u{3000}' || cjk(c)) || cb.is_some_and(cjk);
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
