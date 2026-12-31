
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
