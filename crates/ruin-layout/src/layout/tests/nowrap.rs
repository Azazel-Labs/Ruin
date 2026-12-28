//! Text of which a part doesn't wrap, spaces and tabs at the ends of lines, and line breaks at the end of a text.

use super::*;

const CSS: &str = "body { margin: 0 } div { font-size: 16px; line-height: 20px }";

fn laid(html: &str, css: &str) -> Page {
    page(html, &format!("{CSS} {css}"), fixed(400.0, 300.0))
}

/// What each line of the text of `#p` says.
fn lines(p: &Page) -> Vec<String> {
    let owner = p.by_id("p").node;
    let t = p.result.texts.iter().find(|t| t.owner == owner).expect("text");
    let text = t.content.text.as_str();
    t.paragraph
        .lines
        .iter()
        .map(|l| text[l.range.clone()].to_string())
        .collect()
}

fn height(p: &Page) -> f32 {
    p.by_id("p").rect.h
}

#[test]
fn a_line_break_at_the_end_adds_no_line() {
    for (html, css, want) in [
        ("x<br>", "", 1),
        ("<br>", "", 1),
        ("x<br><br>", "", 2),
        ("<b>x<br></b>", "", 1),
        ("x\n", "#p { white-space: pre }", 1),
        ("\n\n\n", "#p { white-space: pre-wrap }", 3),
        ("x\n ", "#p { white-space: pre-line }", 1),
        ("x\n ", "#p { white-space: pre-wrap }", 2),
    ] {
        let p = laid(&format!(r#"<div id="p">{html}</div>"#), css);
        assert_eq!(height(&p), 20.0 * want as f32, "{html:?} {css}");
    }
}

#[test]
fn a_part_that_does_not_wrap_stays_on_a_line() {
    let css = "#p { width: 60px } b { font-weight: inherit; white-space: nowrap }";
    let p = laid(r#"<div id="p">aa <b>bbb ccc ddd</b> ee</div>"#, css);
    assert_eq!(lines(&p), ["aa ", "bbb ccc ddd ", "ee"]);
    // The space after it wraps, whichever of the two that collapsed stays.
    let p = laid(r#"<div id="p">aa <b>bbb ccc ddd </b> ee</div>"#, css);
    assert_eq!(lines(&p), ["aa ", "bbb ccc ddd ", "ee"]);
    // The other way around: a part that wraps in a text that doesn't.
    let css = "#p { width: 60px; white-space: nowrap } b { font-weight: inherit; white-space: normal }";
    let p = laid(r#"<div id="p">aa <b>bbb ccc ddd</b> ee</div>"#, css);
    let all = lines(&p);
    assert!(all.len() > 1 && all[0].starts_with("aa bbb"), "{all:?}");
    // At its narrowest it's as wide as the part that stays together.
    let css = "#p { width: min-content } b, #q { white-space: nowrap; font-weight: inherit } #q { width: max-content }";
    let html = r#"<div id="p">a <b>bbb ccc</b> d</div><div id="q">bbb ccc</div>"#;
    let p = laid(html, css);
    assert!((p.by_id("p").rect.w - p.by_id("q").rect.w).abs() < 0.05);
}

#[test]
fn kept_spaces_count_at_a_forced_break_and_hang_at_others() {
    let width = |text: &str, css: &str| {
        let css = format!("#p {{ white-space: pre-wrap; {css} }}");
        laid(&format!(r#"<div id="p">{text}</div>"#), &css).by_id("p").rect.w
    };
    assert!(width("aa   ", "width: max-content") > width("aa", "width: max-content") + 5.0);
    assert_eq!(width("aa   ", "width: min-content"), width("aa", "width: min-content"));
}
