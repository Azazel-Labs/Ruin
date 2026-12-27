//! Characters as people count them: Unicode's extended grapheme clusters, so an emoji family, a flag or a letter
//! and its accents is one. The one place Ruin asks unicode-segmentation for them.

use unicode_segmentation::{GraphemeCursor, UnicodeSegmentation};

/// The characters of `s`, in order.
pub fn all(s: &str) -> impl DoubleEndedIterator<Item = &str> {
    s.graphemes(true)
}

/// How many characters `s` has.
pub fn count(s: &str) -> usize {
    if s.is_ascii() && !s.contains('\r') {
        return s.len();
    }
    all(s).count()
}

/// Whether byte `at` of `s` is between two characters, or at an end.
pub fn is_boundary(s: &str, at: usize) -> bool {
    if at == 0 || at >= s.len() {
        return at == 0 || at == s.len();
    }
    let b = s.as_bytes();
    if b[at - 1].is_ascii() && b[at].is_ascii() {
        return b[at - 1] != b'\r' || b[at] != b'\n';
    }
    s.is_char_boundary(at) && GraphemeCursor::new(at, s.len(), true).is_boundary(s, 0).unwrap_or(true)
}

/// The start of the character before byte `at` of `s`, a char boundary: 0 at the start.
pub fn prev(s: &str, at: usize) -> usize {
    GraphemeCursor::new(at, s.len(), true)
        .prev_boundary(s, 0)
        .ok()
        .flatten()
        .unwrap_or(0)
}

/// The end of the character after byte `at` of `s`, a char boundary: the end at the end.
pub fn next(s: &str, at: usize) -> usize {
    GraphemeCursor::new(at, s.len(), true)
        .next_boundary(s, 0)
        .ok()
        .flatten()
        .unwrap_or(s.len())
}

/// `at`, moved into `s` and back to between two characters.
pub fn floor(s: &str, at: usize) -> usize {
    let mut at = at.min(s.len());
    while !s.is_char_boundary(at) {
        at -= 1;
    }
    if is_boundary(s, at) { at } else { prev(s, at) }
}

/// Where the characters of part of a text start and end, found in one pass: asking [`floor`] or [`next`] at each of
/// many places looks back over the text each time, for a flag to the first of all flags in a row.
#[derive(Debug)]
pub struct Bounds {
    /// Each character's start, in order, and the last one's end.
    at: Vec<usize>,
}

impl Bounds {
    /// Of the characters of `s` from the one at byte `start`, the start of a character, to the one at byte `end`.
    pub fn new(s: &str, start: usize, end: usize) -> Self {
        let mut at = Vec::with_capacity(end.saturating_sub(start) + 2);
        at.push(start);
        let mut to = start;
        for c in all(&s[start..]) {
            to += c.len();
            at.push(to);
            if to > end {
                break;
            }
        }
        Bounds { at }
    }

    /// The start of the character byte `at` is in.
    pub fn floor(&self, at: usize) -> usize {
        self.at[self.at.partition_point(|&b| b <= at).saturating_sub(1)]
    }

    /// The end of the character byte `at` is in, or the end of the last.
    pub fn next(&self, at: usize) -> usize {
        self.at[self.at.partition_point(|&b| b <= at).min(self.at.len() - 1)]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A family, a flag, a keycap, a letter with an accent of its own and a Devanagari syllable are one each.
    #[test]
    fn steps_over_whole_characters() {
        for c in [
            "👨\u{200d}👩\u{200d}👧",
            "🇫🇷",
            "1\u{fe0f}\u{20e3}",
            "e\u{301}",
            "नि",
            "👍🏽",
            "a",
            "\r\n",
        ] {
            let s = format!("x{c}y");
            let end = 1 + c.len();
            assert_eq!((next(&s, 1), prev(&s, end)), (end, 1), "{c:?}");
            assert_eq!(count(&s), 3, "{c:?}");
            for at in 0..=s.len() {
                let between = at <= 1 || at >= end;
                assert_eq!(is_boundary(&s, at), between, "{c:?} at {at}");
                assert_eq!(floor(&s, at), if between { at } else { 1 }, "{c:?} at {at}");
            }
        }
        assert_eq!((prev("ab", 0), next("ab", 2), floor("ab", 9)), (0, 2, 2));
        let s = "x🇫🇷🇯🇵🇫e\u{301}\u{323}👍🏽 नि\r\ny";
        for start in (0..=s.len()).filter(|&at| is_boundary(s, at)) {
            for end in start..=s.len() {
                let b = Bounds::new(s, start, end);
                for at in (start..=end).filter(|&at| s.is_char_boundary(at)) {
                    let both = (floor(s, at), next(s, at));
                    assert_eq!((b.floor(at), b.next(at)), both, "{at} in {start}..{end}");
                }
            }
        }
        // Two flags side by side are two.
        assert_eq!(all("🇫🇷🇯🇵").collect::<Vec<_>>(), ["🇫🇷", "🇯🇵"]);
    }
}
