
use super::{Punctuation, first_letter, punctuation};

#[test]
fn a_first_letter_has_the_punctuation_around_it() {
    for (text, letter) in [
        ("Once", "O"),
        ("  \n Once", "  \n O"),
        ("“Once” more", "“O"),
        ("«\u{a0}Bonjour", "«\u{a0}B"),
        ("(a) first", "(a)"),
        ("A. B", "A."),
        ("I-beam", "I"),
        ("f(x)", "f"),
        ("e\u{301}t", "e\u{301}"),
        ("👨\u{200d}👩\u{200d}👧 us", "👨\u{200d}👩\u{200d}👧"),
        ("$5", "$"),
        ("— he said", "— h"),
        ("—\n  he said", "—\n  h"),
        ("¿Qué?", "¿Q"),
        ("T‘est", "T‘"),
        ("T\u{a0}»est", "T"),
        ("T\u{2003}.est", "T\u{2003}."),
        ("T.\u{2003}est", "T."),
        ("「東京」", "「東"),
        ("༼ཨ༽", "༼ཨ༽"),
        ("x", "x"),
        ("“ ", "“"),
        ("...", "..."),
        ("IJs", "I"),
    ] {
        assert_eq!(
            first_letter(text, false, false).map(|n| &text[..n]),
            Some(letter),
            "{text:?}"
        );
    }
    for text in ["", " \n", "\u{a0}A", " \u{a0}A", "\u{2003}A", "\u{3000}東"] {
        assert_eq!(first_letter(text, false, false), None, "{text:?}");
    }
}

#[test]
fn lines_and_languages_matter() {
    assert_eq!(first_letter("  A", true, false), Some(3));
    assert_eq!(first_letter("\nA", true, false), None);
    assert_eq!(first_letter("—\nA", true, false), Some(3));
    for (text, len) in [("IJsselmeer", 2), ("ijs", 2), ("“IJs”", 5), ("Ijotalen", 1), ("Jij", 1)] {
        assert_eq!(first_letter(text, false, true), Some(len), "{text:?}");
    }
}

#[test]
fn punctuation_is_unicodes() {
    for (c, kind) in [
        ('!', Some(Punctuation::Other)),
        ('-', Some(Punctuation::Opens)),
        ('~', None),
        ('a', None),
        ('\u{80}', None),
        ('¡', Some(Punctuation::Other)),
        ('–', Some(Punctuation::Opens)),
        ('\u{2044}', None),
        ('〔', Some(Punctuation::Opens)),
        ('〕', Some(Punctuation::Other)),
        ('\u{10100}', Some(Punctuation::Other)),
        ('é', None),
        ('\u{10ffff}', None),
    ] {
        assert_eq!(punctuation(c), kind, "{c:?}");
    }
}
