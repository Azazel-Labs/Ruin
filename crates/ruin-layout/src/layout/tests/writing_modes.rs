use super::*;

/// A rounding allowance for fitting text must not move a box away from an exact edge.
#[test]
fn inline_boxes_and_static_positions_use_the_exact_inline_size() {
    for mode in ["horizontal-tb", "vertical-lr", "vertical-rl"] {
        for (align, start) in [("right", 280.25), ("center", 140.125)] {
            let p = page(
                r#"<div id="line"><span id="box"></span><span id="abs"></span></div>"#,
                &format!(
                    "body {{ margin:0 }} #line {{ position:relative; writing-mode:{mode};
                     text-align:{align}; inline-size:320.25px; block-size:100px }}
                     #box {{ display:inline-block; width:40px; height:40px }}
                     #abs {{ position:absolute; width:20px; height:20px }}"
                ),
                fixed(500.0, 500.0),
            );
            let line = p.by_id("line");
            let pos = |id| {
                let r = p.by_id(id).rect;
                if mode == "horizontal-tb" {
                    r.x - line.rect.x
                } else {
                    r.y - line.rect.y
                }
            };
            assert_eq!(pos("abs"), start + 40.0, "{mode} {align}");
            assert_eq!(pos("box"), start, "{mode} {align}");
        }
    }
}

/// A vertical line uses the middle of the image's margin box. The alphabetic descender must not
/// push the following column away from an image that is wider than the line's strut.
#[test]
fn vertical_images_use_the_central_baseline() {
    for mode in ["vertical-rl", "vertical-lr"] {
        for orientation in ["mixed", "upright"] {
            let p = page(
                r#"<div id="line"><img id="pic"></div><div id="next"></div>"#,
                &format!(
                    "html {{ writing-mode:{mode};text-orientation:{orientation} }} body {{ margin:0 }}
                     #line {{ font:16px/1 sans-serif }} #next {{ width:10px }}
                     img {{ display:inline;width:80px;height:32px;margin-left:3px;margin-right:7px }}"
                ),
                fixed(400.0, 300.0),
            );
            let line = p.by_id("line").rect;
            let pic = p.by_id("pic").rect;
            assert_eq!(line.w, 90.0, "{mode} {orientation}");
            assert_eq!(pic.x, line.x + 3.0, "{mode} {orientation}");
            assert_eq!(p.by_id("next").rect.x, if mode == "vertical-rl" { 300.0 } else { 90.0 });
        }
    }
}

#[test]
fn sideways_images_keep_the_alphabetic_baseline() {
    for mode in ["vertical-rl;text-orientation:sideways", "sideways-lr"] {
        let p = page(
            r#"<div id="line"><img></div>"#,
            &format!(
                "html {{ writing-mode:{mode} }} #line {{ font:16px/1 sans-serif }}
                 img {{ display:inline;width:80px;height:32px }}"
            ),
            fixed(400.0, 300.0),
        );
        // The line still leaves room for the font's descent beside the image.
        assert!(p.by_id("line").rect.w > 80.0, "{mode}");
    }
}

/// A vertical-rl page stacks its blocks from the right, each as tall as the page, its margins turned with it.
#[test]
fn vertical_rl_blocks_stack_from_the_right() {
    let p = page(
        r#"<div id="a"></div><div id="b"></div>"#,
        "html { writing-mode: vertical-rl } body { margin: 0 } div { width: 20px } #b { margin-right: 10px }",
        fixed(400.0, 300.0),
    );
    assert_eq!(p.by_id("a").rect, Rect::new(380.0, 0.0, 20.0, 300.0));
    assert_eq!(p.by_id("b").rect, Rect::new(350.0, 0.0, 20.0, 300.0));
}

/// Vertical-lr stacks them from the left; flow-relative margins follow the writing mode.
#[test]
fn vertical_lr_blocks_stack_from_the_left() {
    let p = page(
        r#"<div id="a"></div><div id="b"></div>"#,
        "html { writing-mode: vertical-lr } body { margin: 0 } div { width: 20px }
         #b { margin-block-start: 10px; margin-inline-start: 7px; height: 50px }",
        fixed(400.0, 300.0),
    );
    assert_eq!(p.by_id("a").rect, Rect::new(0.0, 0.0, 20.0, 300.0));
    assert_eq!(p.by_id("b").rect, Rect::new(30.0, 7.0, 20.0, 50.0));
}

/// A vertical box in a horizontal page is an orthogonal flow: as wide as what's in it, and as tall as its
/// content (fit-content in the room the page's height leaves).
#[test]
fn orthogonal_boxes_fit_their_content() {
    let p = page(
        r#"<div id="v"><div id="c1"></div><div id="c2"></div></div><div id="after"></div>"#,
        "body { margin: 0 } #v { writing-mode: vertical-rl } #v div { width: 20px }
         #c1 { height: 50px } #c2 { height: 500px } #after { height: 10px }",
        fixed(400.0, 300.0),
    );
    // A child longer than the room still fits: fit-content is never under the min-content size.
    assert_eq!(p.by_id("v").rect, Rect::new(0.0, 0.0, 40.0, 500.0));
    assert_eq!(p.by_id("c1").rect, Rect::new(20.0, 0.0, 20.0, 50.0));
    assert_eq!(p.by_id("c2").rect, Rect::new(0.0, 0.0, 20.0, 500.0));
    assert_eq!(p.by_id("after").rect, Rect::new(0.0, 500.0, 400.0, 10.0));
}

/// CSS Writing Modes: a 10% margin in a 500px-wide holder uses 50px at both ends of a vertical line.
/// A horizontal line in a vertical holder takes its percentages from the holder's height instead.
#[test]
fn orthogonal_lines_fit_between_their_margins() {
    let html = r#"<div id="outer"><div id="inner">abc abc abc abc abc abc abc abc abc abc abc</div></div>"#;
    for vertical in ["vertical-lr", "vertical-rl"] {
        for (outer, inner, vertical_child) in [
            (
                "width:500px;height:200px;writing-mode:horizontal-tb".to_owned(),
                vertical,
                true,
            ),
            (
                format!("width:200px;height:500px;writing-mode:{vertical}"),
                "horizontal-tb",
                false,
            ),
        ] {
            let css = format!(
                "body {{ margin:0 }} #outer {{ {outer} }} #inner {{ writing-mode:{inner}; margin:10%; font-size:20px }}"
            );
            let p = page(html, &css, fixed(800.0, 600.0));
            let r = p.by_id("inner").rect;
            assert_eq!(if vertical_child { r.h } else { r.w }, 100.0, "{css}");
        }
    }
}

#[test]
fn orthogonal_lines_use_fixed_content_sizes_of_the_nearest_scroller() {
    let html = "<div id='outer'><div id='middle'><div id='line'>abc abc abc abc abc abc abc abc abc abc abc abc abc abc abc abc</div></div></div>";
    for (outer, middle, expected) in [
        ("", "max-height: 80px", 80.0),
        ("", "max-height: 60px; min-height: 90px", 90.0),
        ("overflow: hidden; height: 70px; padding: 5px", "", 70.0),
        (
            "overflow: hidden; max-height: 100px; box-sizing: border-box; padding: 8px; border: 2px solid",
            "",
            80.0,
        ),
        ("overflow: hidden; height: 60px; min-height: 90px", "", 90.0),
        ("overflow: hidden; height: 70px", "overflow: hidden", 300.0),
        ("overflow: hidden; max-height: 380px", "", 300.0),
        ("height: 70px", "", 300.0),
        ("overflow: hidden; height: 80px", "contain: layout size", 80.0),
        ("", "min-height: 380px; max-height: 100px", 300.0),
        ("", "height: 380px", 380.0),
    ] {
        let css = format!(
            "body {{ margin: 0 }} #outer {{ {outer} }} #middle {{ {middle} }}
             #line {{ writing-mode: vertical-rl; font-size: 20px }}"
        );
        let p = page(html, &css, fixed(400.0, 300.0));
        assert_eq!(p.by_id("line").rect.h, expected, "{css}");
    }
}

#[test]
fn horizontal_lines_use_the_physical_width_of_a_vertical_scroller() {
    let p = page(
        "<div id='outer'><div><div id='line'>abc abc abc abc abc abc abc abc abc abc abc abc</div></div></div>",
        "body { margin: 0 } #outer { writing-mode: vertical-lr; overflow: hidden; max-width: 100px }
         #line { writing-mode: horizontal-tb; font-size: 20px; margin-inline: 5px }",
        fixed(400.0, 300.0),
    );
    assert_eq!(p.by_id("line").rect.w, 90.0);
}

#[test]
fn an_orthogonal_max_content_row_can_exceed_the_grid_height() {
    let p = page(
        "<div id='grid'><div id='item'><span></span><span id='second'></span></div></div>",
        "body { margin: 0 } #grid { display: grid; width: 80px; height: 100px; grid-template-rows: max-content }
         #item { writing-mode: vertical-lr; line-height: 0 } span { display: inline-block; width: 20px; height: 80px }",
        fixed(500.0, 400.0),
    );
    assert_eq!(p.by_id("item").rect.h, 160.0);
    assert_eq!(p.by_id("second").rect.y, 80.0);
}

#[test]
fn an_orthogonal_grid_item_wraps_to_the_grid_height_when_sizing_columns() {
    let p = page(
        "<div id='flex'><div id='grid'><div id='item'><span></span><span id='second'></span></div></div><div>text</div></div>",
        "body { margin: 0 } #flex { display: flex; width: 100px; overflow: hidden }
         #grid { display: grid; height: 100px } #item { writing-mode: vertical-lr; line-height: 0 }
         span { display: inline-block; width: 50px; height: 100px }",
        fixed(500.0, 400.0),
    );
    assert_eq!(p.by_id("grid").rect.w, 100.0);
    assert_eq!(p.by_id("second").rect.x, 50.0);
}

/// An orthogonal box with a height lays its lines that long; one in vertical-lr stacks its blocks rightwards.
#[test]
fn orthogonal_boxes_take_their_own_height() {
    let p = page(
        r#"<div id="v"><div id="c1"></div><div id="c2"></div></div>"#,
        "body { margin: 0 } #v { writing-mode: vertical-lr; height: 120px; padding-top: 5px }
         #v div { width: 20px }",
        fixed(400.0, 300.0),
    );
    assert_eq!(p.by_id("v").rect, Rect::new(0.0, 0.0, 40.0, 125.0));
    assert_eq!(p.by_id("c1").rect, Rect::new(0.0, 5.0, 20.0, 120.0));
    assert_eq!(p.by_id("c2").rect, Rect::new(20.0, 5.0, 20.0, 120.0));
}

/// Flex rows run down a vertical page, and their items stretch across.
#[test]
fn flex_rows_run_down_vertical_pages() {
    let p = page(
        r#"<div id="f"><div id="i1"></div><div id="i2"></div></div>"#,
        "html { writing-mode: vertical-rl } body { margin: 0 } #f { display: flex; width: 50px }
         #f div { height: 40px }",
        fixed(400.0, 300.0),
    );
    assert_eq!(p.by_id("f").rect, Rect::new(350.0, 0.0, 50.0, 300.0));
    assert_eq!(p.by_id("i1").rect, Rect::new(350.0, 0.0, 50.0, 40.0));
    assert_eq!(p.by_id("i2").rect, Rect::new(350.0, 40.0, 50.0, 40.0));
}

/// A horizontal box in a vertical page is laid out across, as tall as its content.
#[test]
fn horizontal_boxes_in_vertical_pages() {
    let p = page(
        r#"<div id="h"><div id="c"></div></div>"#,
        "html { writing-mode: vertical-rl } body { margin: 0 } #h { writing-mode: horizontal-tb }
         #c { height: 30px; width: 100px }",
        fixed(400.0, 300.0),
    );
    // As wide as its content, at the block start (the right).
    assert_eq!(p.by_id("h").rect, Rect::new(300.0, 0.0, 100.0, 30.0));
    assert_eq!(p.by_id("c").rect, Rect::new(300.0, 0.0, 100.0, 30.0));
}

/// Vertical text is laid out down its box, its lines a column each, turned onto the page; Han and kana stand
/// upright, and combined digits take one cell.
#[test]
fn vertical_text_runs_down_its_box() {
    let p = page(
        r#"<p id="t">あいう<span>12</span>abc</p>"#,
        "body { margin: 0 } p { margin: 0; writing-mode: vertical-rl; height: 200px }
         span { text-combine-upright: all }",
        fixed(400.0, 300.0),
    );
    let b = p.by_id("t").rect;
    assert_eq!(b.h, 200.0);
    let t = &p.result.texts[0];
    assert_eq!(t.frame, Frame::Rl);
    assert_eq!(t.rect.h, 200.0);
    assert_eq!(t.rect.w, t.paragraph.height);
    assert_eq!(b.w, t.paragraph.height);
    // Three kana and two combined digits stand; the Latin letters turn.
    assert_eq!(t.upright.len(), 5);
    assert!(t.upright[3].scale <= 1.0 && t.upright[3].y == t.upright[4].y);
    // The first line's start is at the rect's top right.
    let (x, y) = t.to_page(0.0, 0.0);
    assert_eq!((x, y), (t.rect.w, 0.0));
    assert_eq!(t.from_page(x, y), (0.0, 0.0));
}

/// A combined cell is one em long whichever way its text reads: what says so isn't drawn, and has no share of it.
#[test]
fn combined_text_with_its_own_direction_takes_one_cell() {
    let ends = |how: &str| {
        let html = format!(r#"<p id="t">ab<span style="{how}">12</span>cd</p>"#);
        let css = "body { margin: 0 } p { margin: 0; writing-mode: vertical-rl; height: 200px }
             span { text-combine-upright: all }";
        let p = page(&html, css, fixed(400.0, 300.0));
        let g = &p.result.texts[0].paragraph.glyphs;
        g[g.len() - 1].x
    };
    let plain = ends("");
    for how in [
        "unicode-bidi: isolate",
        "unicode-bidi: bidi-override; direction: ltr",
        "unicode-bidi: embed",
    ] {
        assert!((ends(how) - plain).abs() < 0.01, "{how}: {} for {plain}", ends(how));
    }
}

/// Vertical-lr text's first line is at the left.
#[test]
fn vertical_lr_text_starts_at_the_left() {
    let p = page(
        r#"<p id="t">one two three four five six seven</p>"#,
        "body { margin: 0 } p { margin: 0; writing-mode: vertical-lr; height: 60px }",
        fixed(400.0, 300.0),
    );
    let t = &p.result.texts[0];
    assert_eq!(t.frame, Frame::Lr);
    assert!(t.paragraph.lines.len() > 2);
    let first = &t.paragraph.lines[0];
    let last = t.paragraph.lines.last().unwrap();
    let (x0, _) = t.to_page(0.0, t.paragraph.glyphs[first.glyphs.start].y);
    let (x1, _) = t.to_page(0.0, t.paragraph.glyphs[last.glyphs.start].y);
    assert!(x0 < x1, "{x0} {x1}");
}
