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

#[test]
fn a_float_in_text_that_does_not_wrap_goes_under_all_of_it() {
    let css = "#p { margin: 0; width: 120px } i { float: right } b { white-space: nowrap; font-weight: 400 }";
    let html = r#"<p id="p">one <b>two <i id="f"></i> three four five</b></p>"#;
    let p = laid(html, css);
    assert_eq!(p.by_id("f").rect.y, 40.0);
    assert_eq!(
        lines(&p),
        [
            ("one".to_string(), [0.0; 2]),
            ("two three four five".to_string(), [0.0; 2])
        ]
    );
    // One that has room for the float beside it keeps it there.
    let p = laid(html, "#p { margin: 0 } i { float: right } b { white-space: nowrap }");
    assert_eq!(p.by_id("f").rect.y, 0.0);
}

#[test]
fn boxes_that_size_themselves_go_under_a_float_they_do_not_fit_beside() {
    let css = "#p { width: 200px } i { float: left; width: 120px; height: 30px } td { padding: 0 }
               table { border-spacing: 0 } canvas { display: block }";
    // A table is as wide as its cells, whatever it asks for.
    let table = |w: f32| {
        format!(
            r#"<div id="p"><i></i><table id="t" style="width: 10px"><tr><td><div style="width: {w}px; height: 5px"></div></td></tr></table></div>"#
        )
    };
    assert_eq!(
        laid(&table(70.0), css).by_id("t").rect,
        Rect::new(120.0, 0.0, 70.0, 5.0)
    );
    assert_eq!(laid(&table(90.0), css).by_id("t").rect, Rect::new(0.0, 30.0, 90.0, 5.0));
    // A picture has no lines to shorten, so it's beside a float or under it.
    let picture = |w: u32| format!(r#"<div id="p"><i></i><canvas id="t" width="{w}" height="5"></canvas></div>"#);
    assert_eq!(
        laid(&picture(70), css).by_id("t").rect,
        Rect::new(120.0, 0.0, 70.0, 5.0)
    );
    assert_eq!(laid(&picture(90), css).by_id("t").rect, Rect::new(0.0, 30.0, 90.0, 5.0));
}

#[test]
fn a_float_with_no_width_takes_no_room() {
    let css = "#p { width: 200px } i { float: left; width: 0; height: 30px } #t { overflow: hidden; height: 5px }";
    let p = laid(r#"<div id="p"><i></i><div id="t"></div></div>"#, css);
    assert_eq!(p.by_id("t").rect, Rect::new(0.0, 0.0, 200.0, 5.0));
    // What clears it still goes under it.
    let p = laid(
        r#"<div id="p"><i></i><div id="t" style="clear: left"></div></div>"#,
        css,
    );
    assert_eq!(p.by_id("t").rect.y, 30.0);
}

#[test]
fn a_break_that_clears_goes_on_under_the_floats() {
    let css = "i { float: left } b { float: right; width: 20px; height: 70px } #o { margin: 0 }";
    let y = |html: &str, id: &str| laid(html, css).by_id(id).rect.y;
    // The attribute, and the property.
    let html = |br: &str| format!(r#"<div id="p"><i></i><b></b>one{br}<em id="x">two</em></div><p id="o">on</p>"#);
    for (br, top) in [
        ("<br>", 20.0),
        ("<br clear='left'>", 30.0),
        ("<br clear='RIGHT'>", 70.0),
        ("<br clear='all'>", 70.0),
        ("<br style='clear: both'>", 70.0),
        ("<br clear='all' style='clear: none'>", 20.0),
    ] {
        let p = laid(&html(br), css);
        let line = p.result.texts.iter().find(|t| t.content.text.contains("two")).unwrap();
        let y = line.rect.y
            + line
                .paragraph
                .lines
                .iter()
                .find(|l| line.content.text[l.range.clone()].contains("two"))
                .unwrap()
                .top;
        assert_eq!(y, top, "{br}");
    }
    // At the end of its box, which is as tall as the floats then, and in an inline element, which is split around it.
    assert_eq!(y(r#"<div id="p">one<br></div><i></i><p id="o">on</p>"#, "o"), 20.0);
    assert_eq!(
        y(r#"<div id="p"><i></i>one<br clear="all"></div><p id="o">on</p>"#, "o"),
        30.0
    );
    let html = r#"<div id="p"><i></i><u>one<br clear="all">two <s>three<br clear="all"></s></u></div><p id="o">on</p>"#;
    assert_eq!(y(html, "o"), 50.0);
    // On a line of its own, it's as tall as one.
    assert_eq!(
        y(r#"<div id="p">one<br><br clear="all"></div><p id="o">on</p>"#, "o"),
        40.0
    );
}

#[test]
fn what_clears_a_float_goes_right_under_it_beside_those_on_the_other_side() {
    let css = "#p { width: 150px; display: flow-root } i { width: 50px; height: 50px } \
               .l { float: left; clear: left } .r { float: right; clear: right }";
    // Floats at the right 40 and 90 down leave room at the left from 50 down. A float goes no higher than one before it.
    let floats = r#"<i class="l"></i><div style="height: 40px"></div><i class="r"></i><i class="r"></i>"#;
    let below = |html: &str| laid(&format!(r#"<div id="p">{floats}{html}</div>"#), css);
    let p = below(r#"<i class="l" id="l"></i><i class="r" id="r"></i>"#);
    assert_eq!((p.by_id("l").rect.x, p.by_id("l").rect.y), (0.0, 90.0));
    assert_eq!((p.by_id("r").rect.x, p.by_id("r").rect.y), (100.0, 140.0));
    // A box that keeps clear of floats may.
    let p = below(r#"<div id="b" style="clear: left; display: flow-root; height: 20px"></div>"#);
    assert_eq!((p.by_id("b").rect.y, p.by_id("b").rect.w), (50.0, 100.0));
}
