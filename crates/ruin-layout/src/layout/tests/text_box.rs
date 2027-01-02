//! `text-box-trim` and `text-box-edge`: blocks' first and last lines trimmed to their text's edges.

use super::*;
use crate::style::computed::FontStyle;

const SIZE: f32 = 20.0;

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.05
}

/// The built-in font's edges, in pixels at [`SIZE`].
fn edges() -> crate::text::FontEdges {
    let mut engine = TextEngine::new();
    let font = engine.choose(&[Arc::from("sans-serif")], 400, FontStyle::Normal).font;
    let e = engine.font_edges(font);
    crate::text::FontEdges {
        ascent: e.ascent * SIZE,
        descent: e.descent * SIZE,
        cap_height: e.cap_height * SIZE,
        x_height: e.x_height * SIZE,
        ideographic: e.ideographic.map(|v| v * SIZE),
        ideographic_ink: e.ideographic_ink.map(|v| v * SIZE),
    }
}

fn css(rules: &str) -> String {
    format!("body {{ margin: 0; font-size: 20px; line-height: 40px }} p {{ margin: 0 }} {rules}")
}

/// Where text `s`'s first line's baseline is in the page.
fn baseline(p: &Page, s: &str) -> f32 {
    let t = p.result.texts.iter().find(|t| t.content.text.as_str() == s).unwrap();
    t.rect.y + t.paragraph.lines[0].baseline
}

#[test]
fn a_trimmed_line_is_as_tall_as_its_capitals() {
    let e = edges();
    let p = page(
        r#"<p id="a">Hello</p><p id="b">Hello</p>"#,
        &css("#a { text-box: trim-both cap alphabetic }"),
        fixed(400.0, 300.0),
    );
    let (a, b) = (p.by_id("a").rect, p.by_id("b").rect);
    assert!(close(a.h, e.cap_height), "{a:?} {}", e.cap_height);
    assert!(close(b.y, a.h) && close(b.h, 40.0), "{b:?}");
    // The first line's capitals start at the box's top, and its baseline is its bottom.
    assert!(close(baseline(&p, "Hello"), e.cap_height));
}

#[test]
fn the_shorthand_and_longhands_trim_one_side_each() {
    let e = edges();
    let p = page(
        r#"<p id="a">Hi</p><p id="b">Hi</p><p id="c">Hi</p><p id="d">Hi</p>"#,
        &css(
            "#a { text-box-trim: trim-start } #b { text-box-trim: trim-end } #c { text-box: trim-both }
             #d { text-box: trim-start ex alphabetic }",
        ),
        fixed(400.0, 400.0),
    );
    // Half-leading: the line's 40px less the font's ascent and descent, split.
    let half = (40.0 - e.ascent - e.descent) / 2.0;
    assert!(close(p.by_id("a").rect.h, 40.0 - half), "{:?}", p.by_id("a").rect);
    assert!(close(p.by_id("b").rect.h, 40.0 - half));
    assert!(close(p.by_id("c").rect.h, e.ascent + e.descent));
    assert!(close(p.by_id("d").rect.h, 40.0 - half - (e.ascent - e.x_height)));
}

#[test]
fn a_block_trims_the_lines_of_the_blocks_it_starts_and_ends_with() {
    let e = edges();
    let half = (40.0 - e.ascent - e.descent) / 2.0;
    let p = page(
        r#"<div id="d"><p id="a">First</p><p id="m">Middle</p><p id="z">Last</p></div>
           <div id="pad"><p id="b">Padded</p></div>"#,
        &css("div { text-box: trim-both cap alphabetic } #b { padding-top: 2px }"),
        fixed(400.0, 400.0),
    );
    let top = 40.0 - half - (e.ascent - e.cap_height);
    let bottom = 40.0 - half - e.descent;
    assert!(close(p.by_id("a").rect.h, top), "{:?}", p.by_id("a").rect);
    assert!(close(p.by_id("m").rect.h, 40.0));
    assert!(close(p.by_id("z").rect.h, bottom));
    assert!(close(p.by_id("d").rect.h, top + 40.0 + bottom));
    // Padding between: the paragraph's top isn't the block's first line's. Its bottom still is.
    assert!(
        close(p.by_id("b").rect.h, 2.0 + 40.0 - half - e.descent),
        "{:?}",
        p.by_id("b").rect
    );
}

#[test]
fn a_trim_reaches_the_blocks_that_split_inline_elements() {
    let e = edges();
    let half = (40.0 - e.ascent - e.descent) / 2.0;
    let p = page(
        r#"<div><span><span><p id="a">First</p></span></span>
           <span><p id="m">Middle</p></span><span><p id="z">Last</p></span></div>
           <div><span>Before<p id="b">Inside</p>After</span></div>
           <div><span id="atomic">Text</span></div>"#,
        &css("div { text-box: trim-both cap alphabetic } #atomic { display: inline-block }"),
        fixed(400.0, 400.0),
    );
    assert!(close(p.by_id("a").rect.h, 40.0 - half - (e.ascent - e.cap_height)));
    assert!(close(p.by_id("z").rect.h, 40.0 - half - e.descent));
    for id in ["m", "b", "atomic"] {
        assert!(close(p.by_id(id).rect.h, 40.0), "{id}: {:?}", p.by_id(id).rect);
    }
}

#[test]
fn a_buttons_label_trims_to_its_capitals() {
    let e = edges();
    let p = page(
        r#"<button id="b">OK</button>"#,
        &css("button { font: inherit; padding: 0; border: none; text-box: trim-both cap alphabetic }"),
        fixed(400.0, 300.0),
    );
    assert!(close(p.by_id("b").rect.h, e.cap_height), "{:?}", p.by_id("b").rect);
}

#[test]
fn an_ink_trim_goes_to_the_glyphs_drawn() {
    let e = edges();
    let p = page(
        r#"<p id="a">xo</p><p id="b">xy</p><p id="c">HO</p>"#,
        &css("p { text-box: ink }"),
        fixed(400.0, 300.0),
    );
    // Within the outlines' overshoot of the font's flat edges.
    let a = p.by_id("a").rect;
    assert!((a.h - e.x_height).abs() < 0.8, "{a:?} {}", e.x_height);
    assert!(p.by_id("b").rect.h > a.h + 2.0);
    let c = p.by_id("c").rect;
    assert!((c.h - e.cap_height).abs() < 0.8, "{c:?} {}", e.cap_height);
}

#[test]
fn vertical_lines_and_flex_items_are_left() {
    let p = page(
        r#"<div id="v"><p id="a">Hi</p></div><div class="row"><p id="b">Hi</p></div>"#,
        &css(
            "#v { writing-mode: vertical-rl; text-box: trim-both } .row { display: flex; text-box: trim-both }
             #b { text-box: none }",
        ),
        fixed(400.0, 300.0),
    );
    assert!(close(p.by_id("a").rect.w, 40.0), "{:?}", p.by_id("a").rect);
    assert!(close(p.by_id("b").rect.h, 40.0), "{:?}", p.by_id("b").rect);
}

#[test]
fn trimmed_lines_keep_their_indent_balance_hyphens_and_tabs() {
    let e = edges();
    let text = "aaaa bbbb cccc dddd extra\u{ad}ordinary";
    let html = "<p id=\"a\">aaaa bbbb cccc dddd extra&shy;ordinary</p>";
    let rules = "p { width: 200px; text-indent: 30px; text-wrap: balance; hyphens: manual }";
    let plain = page(html, &css(rules), fixed(400.0, 300.0));
    let trimmed = page(
        html,
        &css(&format!("{rules} p {{ text-box: trim-both cap alphabetic }}")),
        fixed(400.0, 300.0),
    );
    let t = |p: &Page| {
        p.result
            .texts
            .iter()
            .find(|t| t.content.text.as_str() == text)
            .unwrap()
            .clone()
    };
    let (a, b) = (t(&plain), t(&trimmed));
    let n = a.paragraph.lines.len();
    assert!(n >= 2, "{n}");
    // Trimmed, the box runs from the first line's capitals to the last line's baseline.
    let h = trimmed.by_id("a").rect.h;
    assert!(close(h, e.cap_height + (n - 1) as f32 * 40.0), "{h} for {n} lines");
    assert!(close(plain.by_id("a").rect.h, n as f32 * 40.0));
    // Its lines break, balance and indent as they do untrimmed.
    assert_eq!(b.paragraph.lines.len(), n);
    for (x, y) in a.paragraph.lines.iter().zip(&b.paragraph.lines) {
        assert_eq!(x.glyphs, y.glyphs);
        assert!(close(x.width, y.width));
    }
    assert!(close(b.paragraph.glyphs[0].x, 30.0), "{}", b.paragraph.glyphs[0].x);
    let widths: Vec<f32> = b.paragraph.lines.iter().map(|l| l.width).collect();
    assert!(widths.iter().all(|w| *w <= 200.0 + 0.05), "{widths:?}");
    // A line broken at the soft hyphen still ends in one.
    if let Some(l) = b.paragraph.lines.iter().find(|l| {
        b.paragraph.glyphs[l.glyphs.clone()]
            .last()
            .is_some_and(|g| text[g.cluster as usize..].starts_with('\u{ad}'))
    }) {
        assert!(b.paragraph.glyphs[l.glyphs.end - 1].advance > 1.0);
    }

    // A tab reaches its stop in a trimmed line too.
    let p = page(
        "<p id=\"t\">a\tb</p>",
        &css("p { white-space: pre; tab-size: 100px; text-box: trim-both cap alphabetic }"),
        fixed(400.0, 300.0),
    );
    let t = p
        .result
        .texts
        .iter()
        .find(|t| t.content.text.as_str() == "a b")
        .unwrap();
    let b = t.paragraph.glyphs.iter().find(|g| g.cluster == 2).unwrap();
    assert!(close(b.x, 100.0), "{}", b.x);
    assert!(close(p.by_id("t").rect.h, e.cap_height));
}

/// Lines are trimmed where a box around them asks, whatever the boxes before them asked.
#[test]
fn only_the_boxes_that_ask_trim_among_alike_ones() {
    let card = |id: &str, class: &str| {
        format!("<section class=\"{class}\"><div><p id=\"{id}1\">a</p></div><p id=\"{id}2\">b</p></section>")
    };
    let html = ["a", "b", "c", "d"].map(|id| card(id, if id == "b" || id == "d" { "t" } else { "" }));
    let rules = ".t { text-box: trim-both cap alphabetic }";
    let p = page(&html.concat(), &css(rules), fixed(400.0, 800.0));
    let h = |id: &str| p.by_id(id).rect.h;
    for (id, trims) in [("a", false), ("b", true), ("c", false), ("d", true)] {
        for n in ["1", "2"] {
            assert_eq!(
                h(&format!("{id}{n}")) < 39.0,
                trims,
                "{id}{n}: {}",
                h(&format!("{id}{n}"))
            );
        }
    }
}
