//! Where words and Chinese, Japanese and Korean text break: `line-break`, `word-break` and the text's language.

use super::*;

/// `text` in a box `width` wide: what each of its lines says, the widest line, and the box's width.
fn laid(attrs: &str, css: &str, text: &str, width: &str) -> (Vec<String>, f32, f32) {
    let p = page(
        &format!("<div id='p' {attrs}>{text}</div>"),
        &format!("body {{ margin: 0 }} #p {{ width: {width}; font-size: 16px; {css} }}"),
        fixed(4000.0, 300.0),
    );
    let t = &p.result.texts[0];
    let said = t.content.text.as_str();
    let lines = &t.paragraph.lines;
    let words = lines.iter().map(|l| said[l.range.clone()].trim_end().to_string());
    let widest = lines.iter().map(|l| l.width).fold(0.0, f32::max);
    (words.collect(), widest, p.by_id("p").rect.w)
}

/// `text` broken wherever it may be.
fn lines(attrs: &str, css: &str, text: &str) -> String {
    laid(attrs, css, text, "0").0.join("|")
}

#[test]
fn line_break_says_what_may_start_a_line() {
    for (attrs, css, text, want) in [
        ("", "", "字々字ー字", "字々|字ー|字"),
        ("lang='ja'", "line-break: strict", "字ぁ字〜字", "字ぁ|字〜|字"),
        ("lang='ja'", "line-break: normal", "字ぁ字〜字", "字ぁ|字|〜|字"),
        ("lang='JA-jp'", "line-break: normal", "字〜字", "字|〜|字"),
        ("", "line-break: normal", "字〜字", "字〜|字"),
        ("lang='en'", "line-break: loose", "字ぁ字々字！", "字|ぁ|字|々|字！"),
        ("lang='zh-Hans'", "line-break: loose", "字々字！", "字|々|字|！"),
        ("", "line-break: anywhere", "a b!", "a|b|!"),
    ] {
        assert_eq!(lines(attrs, css, text), want, "{attrs} {css}: {text}");
    }
}

#[test]
fn the_nearest_language_counts() {
    let css = "line-break: loose";
    let inside = |outer: &str, inner: &str| lines(outer, css, &format!("字！<b {inner}>字！</b>"));
    assert_eq!(inside("lang='ja'", ""), "字|！|字|！");
    assert_eq!(inside("lang='ja'", "lang='ko'"), "字|！|字！");
    assert_eq!(inside("lang='ko'", "lang='ja'"), "字！|字|！");
    assert_eq!(inside("lang='ja'", "lang=''"), "字|！|字！");
}

#[test]
fn word_break_keeps_words_whole_or_breaks_them() {
    for (css, text, want) in [
        ("", "한국어 문장", "한|국|어|문|장"),
        ("word-break: keep-all", "한국어 문장", "한국어|문장"),
        ("word-break: keep-all", "日本語、文章", "日本語、|文章"),
        // Punctuation stays with its letter.
        ("word-break: break-all", "ab, (c) d.", "a|b,|(c)|d."),
        ("word-break: normal", "well-known a/b", "well-|known|a/|b"),
    ] {
        assert_eq!(lines("", css, text), want, "{css}: {text}");
    }
}

/// The min-content width is the widest line's, however it's worked out: from the text laid out unwrapped, or by the
/// line breaker for text it can't be told from.
#[test]
fn the_min_content_width_is_the_widest_unbreakable_part() {
    for css in ["", "word-break: keep-all", "word-break: break-all", "line-break: loose"] {
        for text in [
            "well-known words, and a/b",
            "日本語、文章 mixed 한국어 (字)",
            "a <b style='padding: 0 9px'>padded-bold</b> word",
            "one <b style='word-break: keep-all'>한국어 문장</b> 문장",
            "<span dir='rtl'>שלום-לכם</span> עולם",
            "x\u{ad}yyyy zz",
            "a  b\u{200b}cc",
            "\u{200d}joiners\u{200d} \u{200d}at\u{200d} \u{200d}edges\u{200d}",
        ] {
            let (_, widest, _) = laid("", css, text, "0");
            let (_, _, width) = laid("", css, text, "min-content");
            assert!((width - widest).abs() < 0.02, "{css}: {text}: {width}, not {widest}");
        }
    }
}
