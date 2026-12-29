//! Where a line's characters are drawn, left to right or right to left: where a caret between two of them goes, the
//! character nearest a point, and what a selection covers.
//!
//! In a line of both directions, characters that follow one another may be drawn apart. A caret goes at the near side
//! of the character after it, the right side of a right-to-left one, or at the far side of the last one.

use ruin_css::sort::Sort as _;
use std::ops::Range;

use ruin_css::grapheme::{self, Bounds};

use crate::text::{Line, Paragraph};

/// A character as it's drawn on a line.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Letter {
    /// Its bytes in the text.
    pub range: Range<usize>,
    pub left: f32,
    pub right: f32,
    /// Whether it's read from its right side.
    pub rtl: bool,
}

impl Letter {
    /// Where the character before it ends.
    fn near(&self) -> f32 {
        if self.rtl { self.right } else { self.left }
    }

    /// Where the character after it starts.
    fn far(&self) -> f32 {
        if self.rtl { self.left } else { self.right }
    }
}

/// The characters of `line` of `p`, which `text` was laid out as, from the left: in pixels from where its glyphs are
/// placed from. Characters drawn as one glyph, such as Arabic's lam and alef, share its width evenly.
pub(crate) fn letters(p: &Paragraph, line: &Line, text: &str) -> Vec<Letter> {
    let glyphs = &p.glyphs[line.glyphs.clone()];
    let mut out: Vec<Letter> = Vec::with_capacity(glyphs.len());
    // A line starts with a whole character. All of its characters are found at once, not each from its glyph.
    let (from, to) = glyphs.iter().fold((line.range.start, line.range.end), |(a, b), g| {
        (a.min(g.cluster as usize), b.max(g.cluster as usize))
    });
    let from = if from == line.range.start && text.is_char_boundary(from) {
        from
    } else {
        grapheme::floor(text, from)
    };
    let bounds = Bounds::new(text, from, to);
    for g in glyphs {
        let start = bounds.floor(g.cluster as usize);
        let (left, right) = (g.x, g.x + g.advance);
        match out.last_mut() {
            Some(l) if l.range.start == start => (l.left, l.right) = (l.left.min(left), l.right.max(right)),
            _ => out.push(Letter {
                range: start..start,
                left,
                right,
                rtl: line.rtl,
            }),
        }
    }
    // Each ends where the next of the text starts, whichever side that is drawn on.
    let ascending = out.windows(2).all(|w| w[0].range.start < w[1].range.start);
    let mut starts: Vec<usize> = Vec::new();
    if !ascending {
        starts.extend(out.iter().map(|l| l.range.start));
        starts.sort_unstable();
    }
    let mut shared = false;
    for i in 0..out.len() {
        let start = out[i].range.start;
        let next = if ascending {
            out.get(i + 1).map(|l| l.range.start)
        } else {
            starts.get(starts.partition_point(|&s| s <= start)).copied()
        };
        let end = next.unwrap_or(line.range.end).clamp(start, text.len());
        let own = bounds.next(start);
        // What isn't drawn at all, such as the line break that ends a line, has no share of the glyph before it.
        shared |= own < end && text[own..end].chars().any(drawn);
        out[i].range.end = end.max(own);
    }
    if ascending
        && !line.rtl
        && !shared
        && !out
            .iter()
            .any(|l| right_to_left(&text[l.range.clone()]).is_some_and(|r| r))
    {
        return out;
    }
    for i in 0..out.len() {
        let around = |j: Option<usize>| j.and_then(|j| out.get(j)).map(|l| l.range.clone());
        let own = out[i].range.clone();
        // A letter's own direction, or for spaces and punctuation the direction of what they're drawn beside.
        out[i].rtl = right_to_left(&text[own.clone()])
            .or_else(|| match around(Some(i + 1)) {
                Some(r) if r.start == own.end => Some(false),
                Some(r) if r.end == own.start => Some(true),
                _ => None,
            })
            .or_else(|| match around(i.checked_sub(1)) {
                Some(r) if r.end == own.start => Some(false),
                Some(r) if r.start == own.end => Some(true),
                _ => None,
            })
            .unwrap_or(line.rtl);
    }
    if shared { share(out, text, &bounds) } else { out }
}

/// `letters` with each of several characters parted into them.
fn share(letters: Vec<Letter>, text: &str, bounds: &Bounds) -> Vec<Letter> {
    let mut out = Vec::with_capacity(letters.len() + 1);
    for l in letters {
        let mut parts: Vec<Range<usize>> = Vec::new();
        let mut at = l.range.start;
        while at < l.range.end {
            let next = bounds.next(at).min(l.range.end);
            match parts.last_mut() {
                Some(p) if !text[at..next].chars().any(drawn) => p.end = next,
                _ => parts.push(at..next),
            }
            at = next;
        }
        if parts.len() < 2 {
            out.push(l);
            continue;
        }
        if l.rtl {
            parts.reverse();
        }
        let each = (l.right - l.left) / parts.len() as f32;
        out.extend(parts.into_iter().enumerate().map(|(i, range)| Letter {
            range,
            left: l.left + each * i as f32,
            right: l.left + each * (i + 1) as f32,
            rtl: l.rtl,
        }));
    }
    out
}

/// Whether `c` is drawn, or takes up space on a line.
fn drawn(c: char) -> bool {
    !(c.is_control()
        || c.is_whitespace()
        || matches!(c, '\u{ad}' | '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{2069}' | '\u{feff}'))
}

/// Whether character `s` is read from right to left: `None` for spaces, punctuation and the like, which go as the
/// text around them does.
fn right_to_left(s: &str) -> Option<bool> {
    let c = s.chars().next()?;
    // Arabic's digits are read from the left, as all others but N'Ko's and Adlam's are.
    let digit = matches!(c, '\u{660}'..='\u{669}' | '\u{6f0}'..='\u{6f9}') || c.is_ascii_digit();
    if digit {
        return Some(false);
    }
    let script = matches!(c, '\u{590}'..='\u{8ff}' | '\u{fb1d}'..='\u{fdff}' | '\u{fe70}'..='\u{fefc}' | '\u{10800}'..='\u{10fff}' | '\u{1e800}'..='\u{1efff}');
    match (script, c.is_alphanumeric()) {
        (true, true) => Some(true),
        (false, true) => Some(false),
        _ => None,
    }
}

/// Where a caret at byte `at` goes among `letters`, those of a line before its byte `end`: `None` when there are none.
pub(crate) fn caret(letters: &[Letter], at: usize, end: usize) -> Option<f32> {
    let line = || letters.iter().filter(|l| l.range.start < end);
    let after = line()
        .filter(|l| l.range.start >= at && at < end)
        .min_by_key(|l| l.range.start);
    let last = || line().max_by_key(|l| l.range.start);
    after.map(Letter::near).or_else(|| last().map(Letter::far))
}

/// Where the one of `letters` that ends at byte `at` ends.
pub(crate) fn end_of(letters: &[Letter], at: usize) -> Option<f32> {
    letters.iter().find(|l| l.range.end == at).map(Letter::far)
}

/// The place between two of `letters` nearest `x`, a byte of the text: `None` when there are none.
pub(crate) fn nearest(letters: &[Letter], x: f32) -> Option<usize> {
    let l = letters.iter().find(|l| x < l.right).or(letters.last())?;
    let left_half = x < 0.5 * (l.left + l.right);
    Some(if left_half == l.rtl { l.range.end } else { l.range.start })
}

/// Where those of `letters` in `range` are, from the left: a piece for each side by side.
pub(crate) fn pieces(letters: &[Letter], range: Range<usize>) -> Vec<[f32; 2]> {
    let mut out: Vec<[f32; 2]> = Vec::new();
    let mut open = false;
    for l in letters {
        let within = range.contains(&l.range.start);
        match out.last_mut() {
            Some(p) if within && open => p[1] = p[1].max(l.right),
            _ if within => out.push([l.left, l.right]),
            _ => {}
        }
        open = within;
    }
    out
}

/// `pieces`, from the left, with those that touch as one.
pub(crate) fn joined(mut pieces: Vec<[f32; 2]>) -> Vec<[f32; 2]> {
    pieces.retain(|p| p[1] > p[0]);
    pieces.order_by(|a, b| a[0].total_cmp(&b[0]));
    pieces.dedup_by(|b, a| {
        let touch = b[0] <= a[1] + 0.01;
        if touch {
            a[1] = a[1].max(b[1]);
        }
        touch
    });
    pieces
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::style::computed::FontStyle;

    /// Letters 10 pixels wide, drawn in the order `drawn` (each its bytes) has them.
    fn line(text: &str, order: &[&str], rtl: bool) -> Vec<Letter> {
        let font = crate::text::TextEngine::new().choose(&[], 400, FontStyle::Normal).font;
        let glyphs = order.iter().enumerate().map(|(i, s)| crate::text::Glyph {
            font,
            glyph: 1,
            x: 10.0 * i as f32,
            y: 0.0,
            advance: 10.0,
            size: 10.0,
            style: 0,
            cluster: text.find(s).unwrap() as u32,
        });
        let p = Paragraph {
            glyphs: glyphs.collect(),
            ..Paragraph::default()
        };
        let l = Line {
            range: 0..text.len(),
            glyphs: 0..order.len(),
            x: 0.0,
            width: 10.0 * order.len() as f32,
            top: 0.0,
            baseline: 8.0,
            height: 10.0,
            inset: [0.0; 2],
            rtl,
        };
        letters(&p, &l, text)
    }

    #[test]
    fn urdu_is_read_from_the_right() {
        let s = "اردو";
        let l = line(s, &["و", "د", "ر", "ا"], true);
        let carets: Vec<_> = (0..=4).map(|i| caret(&l, 2 * i, s.len()).unwrap()).collect();
        assert_eq!(carets, [40.0, 30.0, 20.0, 10.0, 0.0]);
        assert_eq!(nearest(&l, 100.0), Some(0));
        assert_eq!(
            nearest(&l, 31.0),
            Some(2),
            "the left half of the first letter is nearer the second"
        );
        assert_eq!(nearest(&l, 38.0), Some(0));
        assert_eq!(nearest(&l, -5.0), Some(8));
        assert_eq!(pieces(&l, 2..6), [[10.0, 30.0]]);
    }

    #[test]
    fn a_selection_across_both_directions_is_in_pieces() {
        // Drawn "ab" then Hebrew from the right, as text from left to right has it.
        let s = "ab אבג";
        let l = line(s, &["a", "b", " ", "ג", "ב", "א"], false);
        assert_eq!(
            pieces(&l, 1..5),
            [[10.0, 30.0], [50.0, 60.0]],
            "b, the space and alef, the last drawn"
        );
        assert_eq!(caret(&l, 3, s.len()), Some(60.0), "before alef is its right side");
        assert_eq!(caret(&l, 2, s.len()), Some(20.0));
        assert_eq!(caret(&l, s.len(), s.len()), Some(30.0), "after gimel is its left side");
        // A number in Urdu is read from the left.
        let s = "ا 12 ب";
        let l = line(s, &["ب", " 1", "1", "2", " ب", "ا"], true);
        assert!(
            l.iter()
                .filter(|l| l.range.start == 3 || l.range.start == 4)
                .all(|l| !l.rtl)
        );
    }

    #[test]
    fn letters_drawn_as_one_glyph_share_it() {
        let l = line("office\n", &["o", "ffi", "c", "e"], false);
        assert_eq!(caret(&l, 2, 6), Some(10.0 + 10.0 / 3.0));
        assert_eq!(l.last().unwrap().right, 40.0, "the line break has no share of the e");
        let l = line("لا", &["لا"], true);
        assert_eq!([0, 2, 4].map(|at| caret(&l, at, 4).unwrap()), [10.0, 5.0, 0.0]);
        // A syllable of Hindi is one character, however many letters it's written with.
        let l = line("न्दी", &["न्दी"], false);
        assert_eq!(l.len(), 1);
    }

    #[test]
    fn touching_pieces_are_one() {
        assert_eq!(
            joined(vec![[30.0, 40.0], [0.0, 10.0], [10.0, 20.0], [5.0, 5.0]]),
            [[0.0, 20.0], [30.0, 40.0]]
        );
    }
}
