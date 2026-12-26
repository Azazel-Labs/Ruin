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
        // Two flags side by side are two.
        assert_eq!(all("🇫🇷🇯🇵").collect::<Vec<_>>(), ["🇫🇷", "🇯🇵"]);
    }
}
