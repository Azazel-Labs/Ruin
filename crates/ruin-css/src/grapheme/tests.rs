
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
