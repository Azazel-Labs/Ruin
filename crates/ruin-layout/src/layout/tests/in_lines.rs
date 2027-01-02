//! Boxes in lines of text where Chrome puts them: pages set in Ahem (every glyph a 1em square), each box's border box
//! as Chrome measured it, in whole pixels.

use super::*;

const CSS: &str = "body { margin: 0; width: 800px; font: 20px/1 Ahem }
    .p { display: inline-block; width: 10px; height: 10px; background: teal }
    button, input, textarea, select { font: 20px/1 Ahem }";

/// The page laid out in Ahem, in an 800x600 viewport as Chrome measured it in.
fn laid(html: &str, css: &str) -> Page {
    let ahem = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conform/fonts/Ahem.ttf");
    let mut engine = TextEngine::new();
    let font = std::fs::read(&ahem).expect("conform/fonts/Ahem.ttf");
    engine
        .add_face("Ahem", font, crate::text::FaceInfo::default())
        .expect("a font");
    page_in(html, &format!("{CSS} {css}"), fixed(800.0, 600.0), engine)
}

/// Fails, listing every box of `expected` (its id, and x, y, width and height) that `p` doesn't have there.
fn check(p: &Page, expected: &[(&str, [f32; 4])]) {
    let wrong: Vec<String> = expected
        .iter()
        .filter_map(|&(id, want)| {
            let r = p.by_id(id).rect;
            let got = [r.x, r.y, r.w, r.h].map(f32::round);
            (got != want).then(|| format!("{id}: {got:?}, not {want:?}"))
        })
        .collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn an_absolutely_positioned_box_in_a_line_keeps_it_one_line() {
    let p = laid(
        r#"<div id="a">X <span>XX<i class="p" id="a1" style="position:absolute;display:block"></i></span> X<i class="p" id="a2"></i></div>
<div id="b">X <span style="position:relative">XX<i class="p" id="b1" style="position:absolute;left:0;top:20px"></i></span> X<i class="p" id="b2"></i></div>
<div id="c">X <span style="position:relative;display:inline-block" id="c3">XX<i class="p" id="c1" style="position:absolute;left:0;top:20px"></i></span> X<i class="p" id="c2"></i></div>
<div id="d">X<i class="p" style="position:absolute" id="d1"></i>X<i class="p" id="d2"></i></div>"#,
        "",
    );
    check(
        &p,
        &[
            // One that was a block goes under the line, at its start.
            ("a", [0.0, 0.0, 800.0, 20.0]),
            ("a1", [0.0, 20.0, 10.0, 10.0]),
            ("a2", [120.0, 6.0, 10.0, 10.0]),
            // One a positioned inline element holds is placed in that element's box.
            ("b", [0.0, 20.0, 800.0, 20.0]),
            ("b1", [40.0, 40.0, 10.0, 10.0]),
            ("b2", [120.0, 26.0, 10.0, 10.0]),
            ("c", [0.0, 40.0, 800.0, 20.0]),
            ("c3", [40.0, 40.0, 40.0, 20.0]),
            ("c1", [40.0, 60.0, 10.0, 10.0]),
            ("c2", [120.0, 46.0, 10.0, 10.0]),
            // One that was inline goes just after the text before it.
            ("d", [0.0, 60.0, 800.0, 20.0]),
            ("d1", [20.0, 60.0, 10.0, 10.0]),
            ("d2", [40.0, 66.0, 10.0, 10.0]),
        ],
    );
}

#[test]
fn relative_position_moves_boxes_in_a_line() {
    let p = laid(
        r#"<div id="a">X<i class="p" id="a1" style="position:relative;top:4px;left:3px"></i><i class="p" id="a2"></i></div>
<div id="b"><div id="b1" style="position:relative;top:4px;left:3px">X</div></div>
<div id="c" style="display:flex"><div id="c1" style="position:relative;top:4px;left:3px">X</div></div>
<div id="d">X<button id="d1" style="position:relative;top:4px;left:3px;border:0;padding:0">X</button></div>
<div id="e">X<input type="checkbox" id="e1" style="position:relative;top:4px;left:3px"></div>
<div id="f">X<div id="f1" style="display:inline-flex;position:relative;bottom:4px"><i class="p" id="f2"></i></div></div>
<div id="g">X<i class="p" id="g1" style="position:relative;top:50%"></i></div>"#,
        "",
    );
    check(
        &p,
        &[
            // Moved from where the line put it, leaving the next where it was.
            ("a1", [23.0, 10.0, 10.0, 10.0]),
            ("a2", [30.0, 6.0, 10.0, 10.0]),
            ("b1", [3.0, 24.0, 800.0, 20.0]),
            ("c1", [3.0, 44.0, 20.0, 20.0]),
            ("d1", [23.0, 64.0, 20.0, 20.0]),
            ("e1", [27.0, 87.0, 13.0, 13.0]),
            // What's in it moves with it.
            ("f1", [20.0, 102.0, 10.0, 10.0]),
            ("f2", [20.0, 102.0, 10.0, 10.0]),
            // A share of a height the line doesn't have moves it none.
            ("g1", [20.0, 126.0, 10.0, 10.0]),
        ],
    );
}

#[test]
fn a_line_too_long_for_its_box_starts_at_its_start() {
    let p = laid(
        r#"<div id="a" class="w" style="text-align:center"><i class="q" id="a1"></i></div>
<div id="b" class="w" style="text-align:right"><i class="q" id="b1"></i></div>
<div id="c" class="w" style="text-align:center">XXX<i class="p" id="c1"></i></div>
<div id="d" class="w" style="text-align:center;white-space:nowrap">XXXX<i class="p" id="d1"></i></div>
<div id="e" class="w" style="text-align:right;white-space:nowrap">XXXX<i class="p" id="e1"></i></div>
<div id="f" class="w" style="text-align:left;direction:rtl"><i class="q" id="f1"></i></div>
<div id="g" class="w" style="text-align:center;direction:rtl"><i class="q" id="g1"></i></div>
<div id="h" class="w" style="text-align:center"><div id="h1" style="width:50px">X</div></div>"#,
        ".w { width: 40px } .q { display: inline-block; width: 50px; height: 20px }",
    );
    check(
        &p,
        &[
            ("a", [0.0, 0.0, 40.0, 24.0]),
            ("a1", [0.0, 0.0, 50.0, 20.0]),
            ("b", [0.0, 24.0, 40.0, 24.0]),
            ("b1", [0.0, 24.0, 50.0, 20.0]),
            // A line that fits is aligned as it says.
            ("c", [0.0, 48.0, 40.0, 40.0]),
            ("c1", [15.0, 74.0, 10.0, 10.0]),
            ("d", [0.0, 88.0, 40.0, 20.0]),
            ("d1", [80.0, 94.0, 10.0, 10.0]),
            ("e", [0.0, 108.0, 40.0, 20.0]),
            ("e1", [80.0, 114.0, 10.0, 10.0]),
            // Right to left, its start is the right.
            ("f", [0.0, 128.0, 40.0, 24.0]),
            ("f1", [-10.0, 128.0, 50.0, 20.0]),
            ("g", [0.0, 152.0, 40.0, 24.0]),
            ("g1", [-10.0, 152.0, 50.0, 20.0]),
            ("h", [0.0, 176.0, 40.0, 20.0]),
            ("h1", [0.0, 176.0, 50.0, 20.0]),
        ],
    );
}

/// What's drawn in `items`, in order: each box's id (or `box`), and `text` for a run of text.
fn order<'a>(p: &'a Page, items: &[Item], out: &mut Vec<&'a str>) {
    for item in items {
        match *item {
            Item::Text(_) => out.push("text"),
            Item::Box(i) => {
                out.push(p.ids(&[*item]).first().copied().unwrap_or("box"));
                order(p, p.result.children(&p.result.boxes[i]), out);
            }
        }
    }
}

/// A positioned inline box in a line is drawn among the positioned boxes of the block it's in, in tree order: over
/// an absolutely positioned box before it, and under one after it.
#[test]
fn positioned_boxes_in_a_line_are_drawn_in_tree_order() {
    let p = laid(
        r#"<div id="a" class="w"><i id="a1"></i><b id="a2" class="r ib">B</b></div>
<div id="b" class="w"><i id="b1"></i><b id="b2" class="r ib" style="transform: scale(1.1)">C</b></div>
<div id="c" class="w"><i id="c1"></i>X <b id="c2" class="r ib">B</b><p id="c3">x</p></div>
<div id="d" class="w">X <b id="d1" class="r ib">B</b><i id="d2"></i></div>
<div id="e" class="w"><i id="e1"></i>X <b id="e2" class="ib">B</b></div>
<div id="f" class="w">X <i id="f1"></i><b id="f2" class="r ib">B</b> Y <b id="f3" class="r ib">B</b><i id="f4"></i></div>
<div id="g" class="w" style="z-index: 0">X <i id="g1" class="z"></i><b id="g2" class="r ib z">B</b> Y</div>"#,
        ".z { z-index: 1 } .w { position: absolute; width: 240px; height: 40px } i { position: absolute; inset: 0 }
         .r { position: relative } .ib { display: inline-block } p { margin: 0 }",
    );
    let drawn = |id| {
        let mut out = Vec::new();
        order(&p, p.result.children(p.by_id(id)), &mut out);
        out
    };
    assert_eq!(drawn("a"), ["text", "a1", "a2", "text"]);
    assert_eq!(drawn("b"), ["text", "b1", "b2", "text"]);
    assert_eq!(drawn("c"), ["text", "c3", "text", "c1", "c2", "text"]);
    assert_eq!(drawn("d"), ["text", "d1", "text", "d2"]);
    // After other text too, and with a `z-index`, in a stacking context.
    assert_eq!(drawn("f"), ["text", "f1", "f2", "text", "f3", "text", "f4"]);
    assert_eq!(drawn("g"), ["text", "g1", "g2", "text"]);
    // One that isn't positioned is drawn in flow, under them.
    assert_eq!(drawn("e"), ["text", "e2", "text", "e1"]);
}

/// An image sits in its line of text, its bottom on the baseline, unless it's made a block.
#[test]
fn an_image_is_part_of_its_line() {
    let p = laid(
        r#"<p id="a" style="margin:0">XX <img id="a1" src="px.png" alt=""> XX<i class="p" id="a2"></i></p>
<p id="b" style="margin:0"><img id="b1" src="px.png" alt=""><img id="b2" src="px.png" alt=""></p>
<p id="c" style="margin:0;text-align:center"><img id="c1" src="px.png" alt=""></p>
<div id="d"><img id="d1" src="px.png" alt=""></div>
<div id="e"><img id="e1" src="px.png" alt="" style="display:block"></div>
<div id="f">X<img id="f1" src="px.png" alt="" style="vertical-align:middle">X</div>
<div id="g"><a><img id="g1" src="px.png" alt=""></a> <a><img id="g2" src="px.png" alt=""></a></div>
<div id="h" style="width:210px"><svg id="h1" viewBox="0 0 210 150"></svg></div>"#,
        "img { width: 30px; height: 30px } .p { display: inline-block; width: 10px; height: 10px }",
    );
    check(
        &p,
        &[
            ("a", [0.0, 0.0, 800.0, 34.0]),
            ("a1", [60.0, 0.0, 30.0, 30.0]),
            ("a2", [150.0, 20.0, 10.0, 10.0]),
            ("b", [0.0, 34.0, 800.0, 34.0]),
            ("b1", [0.0, 34.0, 30.0, 30.0]),
            ("b2", [30.0, 34.0, 30.0, 30.0]),
            ("c", [0.0, 68.0, 800.0, 34.0]),
            ("c1", [385.0, 68.0, 30.0, 30.0]),
            ("d", [0.0, 102.0, 800.0, 34.0]),
            ("d1", [0.0, 102.0, 30.0, 30.0]),
            ("e", [0.0, 136.0, 800.0, 30.0]),
            ("e1", [0.0, 136.0, 30.0, 30.0]),
            ("f", [0.0, 166.0, 800.0, 30.0]),
            ("f1", [20.0, 166.0, 30.0, 30.0]),
            ("g", [0.0, 196.0, 800.0, 34.0]),
            ("g1", [0.0, 196.0, 30.0, 30.0]),
            ("g2", [50.0, 196.0, 30.0, 30.0]),
            // An svg with only a viewBox is as wide as its line, and as tall as that makes it.
            ("h", [0.0, 230.0, 210.0, 154.0]),
            ("h1", [0.0, 230.0, 210.0, 150.0]),
        ],
    );
}

/// A canvas is as big as its `width` and `height` attributes, 300 by 150 without them, and keeps their proportions
/// when CSS sizes one side.
#[test]
fn a_canvas_is_as_big_as_its_attributes() {
    let p = laid(
        r#"<div id="a"><canvas id="a1" style="display:block" width="30" height="20"></canvas></div>
<div id="b"><canvas id="b1" style="display:block"></canvas></div>
<div id="c"><canvas id="c1" style="display:block;width:60px" width="30" height="20"></canvas></div>
<div id="d" style="display:flex"><canvas id="d1" width="30" height="20"></canvas></div>
<div id="e" style="width:300px"><canvas id="e1" style="display:block;width:100%;height:64px"></canvas></div>"#,
        "",
    );
    check(
        &p,
        &[
            ("a", [0.0, 0.0, 800.0, 20.0]),
            ("a1", [0.0, 0.0, 30.0, 20.0]),
            ("b", [0.0, 20.0, 800.0, 150.0]),
            ("b1", [0.0, 20.0, 300.0, 150.0]),
            ("c", [0.0, 170.0, 800.0, 40.0]),
            ("c1", [0.0, 170.0, 60.0, 40.0]),
            ("d", [0.0, 210.0, 800.0, 20.0]),
            ("d1", [0.0, 210.0, 30.0, 20.0]),
            // CSS sizes both sides.
            ("e", [0.0, 230.0, 300.0, 64.0]),
            ("e1", [0.0, 230.0, 300.0, 64.0]),
        ],
    );
}

/// A box of a set height that's as wide as its content is as wide as a canvas in it that takes a percentage of that
/// height, whether its `overflow` is hidden or not.
#[test]
fn a_box_with_a_height_is_as_wide_as_a_canvas_sized_by_it() {
    let canvas =
        |id: &str, more: &str| format!("<canvas id='{id}' style='height:80%;{more}' width='20' height='10'></canvas>");
    let p = laid(
        &format!(
            "<div><b id='a' style='float:left;height:40px'>{}</b></div>
<div style='clear:left'><b id='b' style='float:left;height:40px;overflow:hidden'>{}</b></div>
<div style='clear:left'><b id='c' style='float:left;height:40px;overflow:hidden'>{}</b></div>",
            canvas("a1", ""),
            canvas("b1", ""),
            canvas("c1", "display:block"),
        ),
        "",
    );
    check(
        &p,
        &[
            ("a", [0.0, 0.0, 64.0, 40.0]),
            ("a1", [0.0, 0.0, 64.0, 32.0]),
            ("b", [0.0, 40.0, 64.0, 40.0]),
            ("b1", [0.0, 40.0, 64.0, 32.0]),
            ("c", [0.0, 80.0, 64.0, 40.0]),
            ("c1", [0.0, 80.0, 64.0, 32.0]),
        ],
    );
}

/// An absolutely positioned box in a line leaves the width its block shrinks to, as CSS sizes it, that of its text: even
/// where that's wider than the room it has.
#[test]
fn an_absolutely_positioned_box_in_a_line_leaves_its_block_as_wide_as_its_text() {
    let p = laid(
        r#"<div style="position:relative">
<div style="position:absolute"><div id="a" style="position:absolute;white-space:nowrap">XX XX<i class="p" style="position:absolute;top:0"></i></div></div>
<div style="position:absolute;top:40px;width:50px"><div id="b" style="position:absolute">XX XXX<i class="p" style="position:absolute;top:0"></i></div></div>
</div>"#,
        "",
    );
    check(&p, &[("a", [0.0, 0.0, 100.0, 20.0]), ("b", [0.0, 40.0, 60.0, 40.0])]);
}

/// Shrunk to fit, a box whose text wraps takes its room, or its widest word when that is wider; a line breaks between two
/// inline boxes, so each is a word of its own.
#[test]
fn a_box_shrinks_to_its_room_or_its_widest_word() {
    let p = laid(
        r#"<div style="position:relative;width:50px">
<div id="a" style="position:absolute">XX XXX</div>
<div id="b" style="position:absolute;top:60px;line-height:0"><i class="p" style="width:40px"></i><i class="p" style="width:30px"></i></div>
<div id="c" style="position:absolute;top:100px;line-height:0">
  <i class="p" style="width:40px"></i><i class="p" style="width:30px"></i>
</div>
</div>"#,
        "",
    );
    check(
        &p,
        &[
            ("a", [0.0, 0.0, 60.0, 40.0]),
            ("b", [0.0, 60.0, 50.0, 20.0]),
            ("c", [0.0, 100.0, 50.0, 20.0]),
        ],
    );
}

/// A box as wide as it's set to breaks its lines there, however wide its widest word is: a word that may break breaks, and
/// one that may not reaches out of it with the rest on lines of their own.
#[test]
fn a_box_narrower_than_its_widest_word_breaks_lines_at_its_width() {
    let p = laid(
        r#"<div id="a" style="width:50px;overflow-wrap:break-word">XXXXXXXXXXXX</div>
<div id="b" style="width:10px">XX XXXX X</div>
<div style="width:50px"><div id="c" style="overflow-wrap:break-word;border:5px solid">XXXXXXXX</div></div>
<div id="d" style="width:50px;padding:5px;overflow-wrap:break-word;overflow:hidden">XXXXXXXXXXXX</div>"#,
        "",
    );
    check(
        &p,
        &[
            ("a", [0.0, 0.0, 50.0, 120.0]),
            ("b", [0.0, 120.0, 10.0, 60.0]),
            ("c", [0.0, 180.0, 50.0, 90.0]),
            ("d", [0.0, 270.0, 60.0, 130.0]),
        ],
    );
}

/// Text beside a textarea sits on its bottom edge whatever its display and overflow, and beside a table on its first
/// row's text, which its overflow doesn't change.
#[test]
fn a_textarea_sits_on_its_bottom_edge_and_a_table_on_its_first_row() {
    for display in ["inline-block", "inline-flex", "inline-grid"] {
        for overflow in ["visible", "hidden", "auto"] {
            let p = laid(
                &format!(
                    "<div>o<textarea style='display:{display};overflow:{overflow};font:20px/1 Ahem;border:0;padding:0 0 12px;\
                     box-sizing:content-box;width:100px;height:50px;margin:0'>a</textarea><u id='a' \
                     style='display:inline-block'>p</u></div>"
                ),
                "",
            );
            check(&p, &[("a", [120.0, 46.0, 20.0, 20.0])]);
        }
    }
    let mut seen = None;
    for overflow in ["visible", "hidden", "auto"] {
        let p = laid(
            &format!(
                "<div>o<b style='display:inline-table;padding-bottom:12px;overflow:{overflow}'>a<br>b</b><u id='a' \
                 style='display:inline-block'>p</u></div><div>o<b style='display:inline-block;padding-bottom:12px'>q<i \
                 style='display:table;height:40px;overflow:{overflow}'>a<br>b</i></b><u id='b' \
                 style='display:inline-block'>p</u></div>"
            ),
            "",
        );
        check(&p, &[("a", [40.0, 0.0, 20.0, 20.0])]);
        let b = p.by_id("b").rect;
        assert_eq!(*seen.get_or_insert(b), b, "{overflow}");
    }
}

#[test]
fn a_picture_as_tall_as_a_share_of_no_known_height_is_its_own_size() {
    let html = r#"<div class="none"><div class="auto"><div class="share"><canvas id="a" width="40" height="20"></canvas></div></div></div>
        <div class="tall"><canvas id="b" width="40" height="20"></canvas></div>
        <div class="auto"><canvas id="c" class="wide" width="40" height="20"></canvas></div>
        <div class="auto"><i id="d"></i></div>"#;
    let css = "canvas, .share { height: 100% } .none { height: 0 } .tall { height: 100px } .wide { width: 60px }
        i { display: block; width: 50px; height: 50%; aspect-ratio: 2 }";
    let p = page(html, css, fixed(400.0, 300.0));
    let size = |id| {
        let r = p.by_id(id).rect;
        (r.w, r.h)
    };
    assert_eq!(size("a"), (40.0, 20.0));
    assert_eq!(size("b"), (200.0, 100.0), "a share of a height that's known");
    assert_eq!(size("c"), (60.0, 30.0));
    assert_eq!(size("d"), (50.0, 25.0), "in its aspect ratio");
}

/// Where the glyphs of the text `s` that aren't spaces are drawn from its left.
fn letters(p: &Page, s: &str) -> Vec<f32> {
    let t = (p.result.texts.iter())
        .find(|t| t.content.text.as_str() == s)
        .expect("the text");
    let lines = t.paragraph.lines.iter();
    lines
        .flat_map(|l| t.paragraph.glyphs[l.glyphs.clone()].iter().map(|g| t.shift(l) + g.x))
        .zip(t.paragraph.glyphs.iter())
        .filter(|(_, g)| !s[g.cluster as usize..].starts_with(char::is_whitespace))
        .map(|(x, _)| x.round())
        .collect()
}

#[test]
fn justified_text_from_the_right_shares_nothing_with_the_space_a_line_ends_in() {
    let css = "div { width: 180px; direction: rtl; text-align: justify }";
    let p = laid("<div>XXX XXX XXX</div>", css);
    let line = [0.0, 20.0, 40.0, 120.0, 140.0, 160.0];
    assert_eq!(letters(&p, "XXX XXX XXX"), [&line[..], &[120.0, 140.0, 160.0]].concat());
}

#[test]
fn a_tab_stop_is_as_wide_as_its_blocks_spaces() {
    let css = "div { white-space: pre; tab-size: 4; letter-spacing: 1px; word-spacing: 2px }
        span { font-size: 40px; letter-spacing: 9px; word-spacing: 8px } i { display: inline-block; width: 5px }";
    let p = laid(
        "<div>\t<i id='a'></i></div><div><span>\t</span><i id='b'></i></div>",
        css,
    );
    let x = |id| p.by_id(id).rect.x;
    assert_eq!((x("a"), x("b")), (92.0, 92.0));
}

#[test]
fn a_space_of_a_set_width_that_a_font_lacks_is_that_wide() {
    // Ahem has an en space and an em space, but no quads.
    let p = laid("<div>X\u{2000}X\u{2001}X</div>", "");
    assert_eq!(letters(&p, "X\u{2000}X\u{2001}X"), [0.0, 30.0, 70.0]);
}
