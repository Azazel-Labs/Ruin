//! What VS Code's own tests say of `fuzzyScore`, `fuzzyScoreGraceful` and `anyScore`.

use super::*;

/// The word with a `^` before each letter that was found.
fn marked(scorer: &Scorer, word: &str) -> String {
    let mut out = String::new();
    let mut at = 0;
    for c in word.chars() {
        if scorer.found().contains(&at) {
            out.push('^');
        }
        out.push(c);
        at += c.len_utf16();
    }
    out
}

/// Where the letters are in the word, which has a `^` before each that's found.
fn fits(typed: &str, from: usize, can_be_weak: bool, expected: &str, does: bool) {
    let word = if does {
        expected.replace('^', "")
    } else {
        expected.to_owned()
    };
    let mut scorer = Scorer::default();
    let score = scorer.score(&Letters::new(typed), from, &Letters::new(&word), can_be_weak);
    assert_eq!(score.is_some(), does, "{typed:?} in {word:?}");
    if does {
        assert_eq!(marked(&scorer, &word), expected, "{typed:?}");
    }
}

#[test]
fn the_letters_are_found_where_words_begin() {
    for (typed, word, does) in [
        ("tit", "win.^t^i^t", true),
        ("title", "win.^t^i^t^l^e", true),
        ("WordCla", "^W^o^r^dCharacter^C^l^assifier", true),
        ("WordCCla", "^W^o^r^d^Character^C^l^assifier", true),
        ("dete", "\"editor.quickSuggestionsDelay\"", false),
        ("c:\\do", "& '^C^:^\\^D^ocuments and Settings'", true),
        ("c:\\do", "& '^c^:^\\^D^ocuments and Settings'", true),
        ("close", "^css.^lint.imp^ort^Stat^ement", true),
        ("close", "^css.co^l^orDecorator^s.^enable", true),
        ("close", "workbench.quickOpen.^c^l^o^s^eOnFocusOut", true),
        ("highlight", "editorHover^H^i^g^h^l^i^g^h^t", true),
        ("hhighlight", "editor^Hover^H^i^g^h^l^i^g^h^t", true),
        ("dhhighlight", "editorHoverHighlight", false),
        ("-moz", "^-^m^o^z-foo", true),
        ("moz", "-^m^o^z-foo", true),
        ("moz", "-^m^o^z-animation", true),
        ("moza", "-^m^o^z-^animation", true),
        ("ab", "^a^bA", true),
        ("ccm", "^ca^c^melCase", true),
        ("bti", "the_black_knight", false),
        ("ccm", "camelCase", false),
        ("cmcm", "camelCase", false),
        ("BK", "the_^black_^knight", true),
        ("KeyboardLayout=", "KeyboardLayout", false),
        ("LLL", "SVisual^Logger^Logs^List", true),
        ("LLLL", "SVilLoLosLi", false),
        ("LLLL", "SVisualLoggerLogsList", false),
        ("TEdit", "^Text^E^d^i^t", true),
        ("TEdit", "^Text^E^d^i^tor", true),
        ("TEdit", "^Text^e^d^i^t", true),
        ("TEdit", "^text_^e^d^i^t", true),
        ("TEditDit", "^Text^E^d^i^tor^Decorat^ion^Type", true),
        ("TEdit", "^Text^E^d^i^torDecorationType", true),
        ("Tedit", "^Text^E^d^i^t", true),
        ("ba", "?AB?", false),
        ("bkn", "the_^black_^k^night", true),
        ("bt", "the_^black_knigh^t", true),
        ("ccm", "^camel^Casec^m", true),
        ("fdm", "^fin^d^Model", true),
        ("fob", "^f^oo^bar", true),
        ("fobz", "foobar", false),
        ("foobar", "^f^o^o^b^a^r", true),
        ("form", "editor.^f^o^r^matOnSave", true),
        ("g p", "^Git:^ ^Pull", true),
        ("g p", "^Git:^ ^Pull", true),
        ("gip", "^G^it: ^Pull", true),
        ("gip", "^G^it: ^Pull", true),
        ("gp", "^Git: ^Pull", true),
        ("gp", "^Git_Git_^Pull", true),
        ("is", "^Import^Statement", true),
        ("is", "^i^sValid", true),
        ("lowrd", "^l^o^wWo^r^d", true),
        ("myvable", "^m^y^v^aria^b^l^e", true),
        ("no", "", false),
        ("no", "match", false),
        ("ob", "foobar", false),
        ("sl", "^SVisual^LoggerLogsList", true),
        ("sllll", "^SVisua^l^Logger^Logs^List", true),
        ("Three", "HTMLHRElement", false),
        ("Three", "^T^h^r^e^e", true),
        ("fo", "barfoo", false),
        ("fo", "bar_^f^oo", true),
        ("fo", "bar_^F^oo", true),
        ("fo", "bar ^f^oo", true),
        ("fo", "bar.^f^oo", true),
        ("fo", "bar/^f^oo", true),
        ("fo", "bar\\^f^oo", true),
        ("jfjfj", "fjfjfjfjfjfjfjfjfjfjfj", false),
        (
            "jfjfjfjfjfjfjfjfjfj",
            "fjfjfjfjfjfjfjfjfjfjfjfjfjfjfjfjfjfjfjfjfjfjfjfjfjfjfjfjfjfj",
            false,
        ),
        (
            "jfjfjfjfjfjfjfjfjfj",
            "f^J^f^j^f^j^f^j^f^j^f^j^f^j^f^j^f^j^f^jfjfjfjfjfjfjfjfjfjfjfjfjfjfjfjfjfjfjfjfj",
            true,
        ),
        ("baba", "abababab", false),
        ("fsfsfs", "dsafdsafdsafdsafdsafdsafdsafasdfdsa", false),
        (
            "fsfsfsfsfsfsfsf",
            "dsafdsafdsafdsafdsafdsafdsafasdfdsafdsafdsafdsafdsfdsafdsfdfdfasdnfdsajfndsjnafjndsajlknfdsa",
            false,
        ),
        ("f", ":^Foo", true),
        ("f", ":^foo", true),
        (".", "foo^.bar", true),
        ("g", "  ^group", true),
        ("g g", "  groupGroup", false),
        ("g g", "  ^group^ ^Group", true),
        ("zz", "^z^zGroup", true),
        ("zzg", "^z^z^Group", true),
        ("g", "zz^Group", true),
        ("\t\t<", "^\t^\t^</body>", true),
        ("rlut", "result", false),
        ("cno", "^co^ns^ole", true),
        ("foo", "barbarbarbarbarbarbarbarbarbarbarbarbarbarbarbar_^f^o^o", true),
        ("di", "✨^d^iv classname=\"\"></div>", true),
        ("di", "adiv classname=\"\"></^d^iv>", true),
        ("SemanticTokens", "^S^e^m^a^n^t^i^c^T^o^k^e^n^sEdits", true),
        ("lo", "^l^og", true),
        ("i", "machine/{^id}", true),
        ("ok", "^obobobf{o^k}/user", true),
    ] {
        fits(typed, 0, false, word, does);
    }
    for (typed, from, can_be_weak, word, does) in [
        ("Three", 0, true, "H^TML^H^R^El^ement", true),
        ("tor", 0, true, "construc^t^o^r", true),
        ("ur", 0, true, "constr^ucto^r", true),
        ("  ", 2, false, "  group", false),
        ("  g", 2, false, "  ^group", true),
        (" g g", 1, false, "  ^group^ ^Group", true),
        (":p", 1, false, "^prop", true),
        (":p", 2, false, "prop", false),
        (":p", 1, true, "a^prop", true),
        (":p", 1, false, "aprop", false),
        ("\t\t<", 2, false, "\t\t^</body>", true),
        ("\t<", 1, false, "\t^</body>", true),
    ] {
        fits(typed, from, can_be_weak, word, does);
    }
}

#[test]
fn only_the_start_of_what_is_long_counts() {
    let word = "a".repeat(300);
    fits("aaaaaa", 0, false, &format!("^a^a^a^a^a^a{}", "a".repeat(294)), true);
    let mut scorer = Scorer::default();
    assert!(
        scorer
            .score(&Letters::new(&word), 0, &Letters::new(&word), false)
            .is_some()
    );
    let far = format!("f{}_foo", "bar".repeat(50));
    assert!(
        scorer
            .score(&Letters::new("foo"), 0, &Letters::new(&far), false)
            .is_none()
    );
}

#[test]
fn the_best_word_has_the_highest_score() {
    let mut scorer = Scorer::default();
    for (typed, expected, words) in [
        (
            "close",
            2,
            &[
                "css.lint.importStatement",
                "css.colorDecorators.enable",
                "workbench.quickOpen.closeOnFocusOut",
            ][..],
        ),
        ("tor", 2, &["constructor", "Thor", "cTor"]),
        ("cons", 2, &["ArrayBufferConstructor", "Console", "console"]),
        ("Foo", 1, &["foo", "Foo", "foo"]),
        ("onMess", 1, &["onmessage", "onMessage", "onThisMegaEscape"]),
        ("CC", 1, &["camelCase", "CamelCase"]),
        ("cC", 0, &["camelCase", "CamelCase"]),
        ("p", 4, &["parse", "posix", "pafdsa", "path", "p"]),
        ("pa", 0, &["parse", "pafdsa", "path"]),
        (
            "log",
            3,
            &[
                "HTMLOptGroupElement",
                "ScrollLogicalPosition",
                "SVGFEMorphologyElement",
                "log",
                "logger",
            ],
        ),
        ("e", 2, &["AbstractWorker", "ActiveXObject", "else"]),
        (
            "workbench.sideb",
            1,
            &["workbench.editor.defaultSideBySideLayout", "workbench.sideBar.location"],
        ),
        (
            "editor.r",
            2,
            &[
                "diffEditor.renderSideBySide",
                "editor.overviewRulerlanes",
                "editor.renderControlCharacter",
                "editor.renderWhitespace",
            ],
        ),
        ("-mo", 1, &["-ms-ime-mode", "-moz-columns"]),
        (
            "convertModelPosition",
            0,
            &["convertModelPositionToViewPosition", "convertViewToModelPosition"],
        ),
        ("is", 0, &["isValidViewletId", "import statement"]),
        ("title", 1, &["files.trimTrailingWhitespace", "window.title"]),
        ("const", 1, &["constructor", "const", "cuOnstrul"]),
        ("_lines", 1, &["_lineStarts", "_lines"]),
        ("_lines", 1, &["_lineS", "_lines"]),
        ("_lineS", 0, &["_lineS", "_lines"]),
    ] {
        let letters = Letters::new(typed);
        let mut top = (-1000, 0);
        for (i, word) in words.iter().enumerate() {
            if let Some(score) = scorer.score(&letters, 0, &Letters::new(word), false)
                && score > top.0
            {
                top = (score, i);
            }
        }
        assert_eq!(top.1, expected, "{typed:?} in {words:?}");
    }
}

#[test]
fn two_letters_can_be_the_wrong_way_around() {
    for (typed, expected) in [
        ("rlut", "^res^u^l^t"),
        ("cno", "^c^o^nsole"),
        ("cno", "^c^o_^new"),
        ("SemanticTokens", "^S^e^m^a^n^t^i^c^T^o^k^e^n^sEdits"),
    ] {
        let word = expected.replace('^', "");
        let mut scorer = Scorer::default();
        assert!(scorer.with_slips(&Typed::new(typed), 0, &Letters::new(&word)).is_some());
        assert_eq!(marked(&scorer, &word), expected);
    }
}

#[test]
fn what_is_shown_as_found_can_leave_out_the_start() {
    for (typed, expected) in [
        (".lo", "^l^og"),
        (".", "log"),
        ("bar", "foo^b^A^r"),
        ("bar", "foo^b^a^r"),
    ] {
        let word = expected.replace('^', "");
        let mut scorer = Scorer::default();
        scorer.find_any(&Letters::new(typed), 0, &Letters::new(&word));
        assert_eq!(marked(&scorer, &word), expected);
    }
}
