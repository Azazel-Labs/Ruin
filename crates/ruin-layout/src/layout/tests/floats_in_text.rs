//! Floats among a block's text: beside the line they're met in, which stays one line.

use super::*;

const CSS: &str = "body { margin: 0 } #p { font: 16px/20px inter; width: 300px } i { width: 50px; height: 30px }";

fn laid(html: &str, css: &str) -> Page {
    page(html, &format!("{CSS} {css}"), fixed(400.0, 300.0))
}

/// The lines of the only text there is: each one's words, and how far in floats beside it reach.
fn lines(p: &Page) -> Vec<(String, [f32; 2])> {
    let [t] = &p.result.texts[..] else {
        panic!("one text, not {}", p.result.texts.len());
    };
    let lines = t.paragraph.lines.iter();
    lines
        .map(|l| (t.content.text[l.range.clone()].trim().to_string(), l.inset))
        .collect()
}

#[test]
fn a_float_after_words_goes_beside_their_line() {
    let p = laid(
        r#"<p id="p">one two <i id="f"></i> three</p>"#,
        "p { margin: 0 } i { float: left }",
    );
    assert_eq!(lines(&p), [("one two three".to_string(), [50.0, 0.0])]);
    assert_eq!(p.by_id("f").rect, Rect::new(0.0, 0.0, 50.0, 30.0));
    let p = laid(
        r#"<p id="p">one two <i id="f"></i> three</p>"#,
        "p { margin: 0 } i { float: right }",
    );
    assert_eq!(lines(&p), [("one two three".to_string(), [0.0, 50.0])]);
    assert_eq!(p.by_id("f").rect, Rect::new(250.0, 0.0, 50.0, 30.0));
    // The block is as tall as its line: a float hangs out of it.
    assert_eq!(p.by_id("p").rect.h, 20.0);
}

#[test]
fn a_float_goes_under_a_line_it_does_not_fit_on() {
    let css = "p { margin: 0 } i { float: left; width: 250px }";
    let p = laid(r#"<p id="p">one two three <i id="f"></i> four</p>"#, css);
    assert_eq!(p.by_id("f").rect, Rect::new(0.0, 20.0, 250.0, 30.0));
    assert_eq!(lines(&p), [("one two three four".to_string(), [0.0; 2])]);
}

#[test]
fn a_float_met_on_a_later_line_starts_there() {
    let css = "#p { margin: 0; width: 100px } i { float: right; width: 20px }";
    let p = laid(
        r#"<p id="p">one two three four <i id="f"></i> five six seven eight</p>"#,
        css,
    );
    let lines = lines(&p);
    let at = lines.iter().position(|l| l.0.contains("four")).unwrap();
    assert!(at > 0);
    assert_eq!(p.by_id("f").rect, Rect::new(80.0, 20.0 * at as f32, 20.0, 30.0));
    for (i, (_, inset)) in lines.iter().enumerate() {
        assert_eq!(
            *inset,
            [0.0, if (at..at + 2).contains(&i) { 20.0 } else { 0.0 }],
            "line {i}"
        );
    }
}

#[test]
fn floats_in_inline_elements_leave_them_whole() {
    let css = "#p { margin: 0 } i { float: left }";
    let html = r#"<p id="p">one <b>two <i id="f"></i><i id="g"></i> three</b> four</p>"#;
    let p = laid(html, css);
    assert_eq!(lines(&p), [("one two three four".to_string(), [100.0, 0.0])]);
    assert_eq!((p.by_id("f").rect.x, p.by_id("g").rect.x), (0.0, 50.0));
    // After a line break, a float is on the next line.
    let p = laid(r#"<p id="p">one<br><i id="f"></i>two</p>"#, css);
    assert_eq!(p.by_id("f").rect.y, 20.0);
    // With no text, floats are only floats.
    let p = laid(r#"<p id="p"> <b><i id="f"></i></b> </p>"#, css);
    assert_eq!((p.by_id("f").rect.y, p.by_id("p").rect.h), (0.0, 0.0));
}

#[test]
fn a_box_as_wide_as_its_content_has_room_for_the_floats_in_its_text() {
    let css = "#p { width: max-content; float: left } i { float: right }";
    let with = laid(r#"<div id="p">one <i id="f"></i> two</div>"#, css);
    let bare = laid(r#"<div id="p">one two</div>"#, css);
    assert!((with.by_id("p").rect.w - bare.by_id("p").rect.w - 50.0).abs() < 0.01);
    assert_eq!(lines(&with).len(), 1);
    // A float before the text counts too.
    let before = laid(r#"<div id="p"><i id="f"></i>one two</div>"#, css);
    assert_eq!(before.by_id("p").rect, with.by_id("p").rect);
    // Below the floats it clears, or behind them with a width of its own, it adds nothing to them.
    let float = with.by_id("f").rect.w;
    for style in ["clear: both", "width: 10px"] {
        let html = format!(r#"<div id="p"><i id="f"></i><p style="{style}">i</p></div>"#);
        let below = laid(&html, css);
        assert!((below.by_id("p").rect.w - float).abs() < 0.01, "{style}");
    }
    // A float holds the floats in it.
    assert_eq!(with.by_id("p").rect.h, 30.0);
}

#[test]
fn text_after_a_block_goes_on_beside_a_float_in_the_text_before_it() {
    let css = "#p { margin: 0 } i { float: left }";
    let p = laid(
        r#"<div id="p">one <i id="f"></i> two<div id="q">three</div></div>"#,
        css,
    );
    assert_eq!(p.result.texts.len(), 2);
    assert_eq!(p.result.texts[1].paragraph.lines[0].inset, [50.0, 0.0]);
}
