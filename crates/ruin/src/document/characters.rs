//! Moving through text by characters and words: what the caret's keys, a pointer's clicks and Backspace step over.

use std::ops::Range;

use ruin_css::grapheme::{self, prev};

/// Where Backspace at byte `at` of `s` deletes from, as browsers do: a whole emoji, however many code points it's
/// made of, but of a letter with marks on it the last mark alone, so that a mistyped accent or vowel sign doesn't
/// cost the letter. (Delete, and the caret, take whole characters.)
pub(crate) fn backspace(s: &str, at: usize) -> usize {
    let start = prev(s, at);
    let mut chars = s[start..at].chars();
    let letter = chars.next().is_some_and(char::is_alphabetic);
    match chars.next_back() {
        Some(last) if letter && !matches!(last, '\u{fe00}'..='\u{fe0f}' | '\u{e0100}'..='\u{e01ef}') => {
            at - last.len_utf8()
        }
        _ => start,
    }
}

/// `at`, moved back to a char boundary of `s` and into it.
pub(crate) fn floor(s: &str, at: usize) -> usize {
    let mut at = at.min(s.len());
    while !s.is_char_boundary(at) {
        at -= 1;
    }
    at
}

/// Whether character `c` is part of a word, for moving and deleting by words: as its first code point is, so a
/// letter's marks go with it.
fn wordy(c: &str) -> bool {
    c.chars().next().is_some_and(|c| c.is_alphanumeric() || c == '_')
}

/// Back from byte `at` of `s` while characters are part of words, or aren't.
fn back_over(s: &str, mut at: usize, word: bool) -> usize {
    // One pass: `prev` for each would look back over all flags in a row each time.
    for c in grapheme::all(&s[..at]).rev().take_while(|c| wordy(c) == word) {
        at -= c.len();
    }
    at
}

/// On from byte `at` of `s` while characters are part of words, or aren't.
fn on_over(s: &str, mut at: usize, word: bool) -> usize {
    for c in grapheme::all(&s[at..]).take_while(|c| wordy(c) == word) {
        at += c.len();
    }
    at
}

/// The start of the word before byte `at` of `s`: back over what isn't a word, then over the word.
pub(crate) fn word_start(s: &str, at: usize) -> usize {
    back_over(s, back_over(s, at, false), true)
}

/// The end of the word after byte `at` of `s`: on over what isn't a word, then over the word.
pub(crate) fn word_end(s: &str, at: usize) -> usize {
    on_over(s, on_over(s, at, false), true)
}

/// The word byte `at` of `s` is in or at an end of, or else the next one after it.
pub(crate) fn word_at(s: &str, at: usize) -> Range<usize> {
    let at = grapheme::floor(s, at);
    let word = back_over(s, at, true)..on_over(s, at, true);
    if !word.is_empty() {
        return word;
    }
    let end = word_end(s, at);
    word_start(s, end)..end
}

#[cfg(test)]
mod tests {
    use super::*;

    const FAMILY: &str = "👨\u{200d}👩\u{200d}👧";

    /// Backspace takes a whole emoji, but only the last mark on a letter.
    #[test]
    fn backspace_takes_emoji_whole_and_marks_one_by_one() {
        for whole in ["a", FAMILY, "🇫🇷", "1\u{fe0f}\u{20e3}", "👍🏽", "🅰\u{fe0f}", "é", " "] {
            let s = format!("x{whole}");
            assert_eq!(backspace(&s, s.len()), 1, "{whole:?}");
        }
        let s = "xe\u{301}\u{323}";
        assert_eq!(&s[..backspace(s, s.len())], "xe\u{301}");
        assert_eq!(&s[..backspace(s, 4)], "xe");
        assert_eq!(backspace("", 0), 0);
    }

    /// Words go over the marks on their letters, and stop at an emoji.
    #[test]
    fn words_keep_the_marks_on_their_letters() {
        let s = format!("cafe\u{301}s {FAMILY} हिन्दी");
        let (cafes, hindi) = (7, s.find('ह').unwrap());
        assert_eq!((word_start(&s, cafes), word_end(&s, 0)), (0, cafes));
        assert_eq!((word_at(&s, 2), word_at(&s, cafes)), (0..cafes, 0..cafes));
        assert_eq!(word_end(&s, cafes), s.len());
        assert_eq!(word_start(&s, s.len()), hindi);
        assert_eq!(word_at(&s, cafes + 1), hindi..s.len());
    }
}
