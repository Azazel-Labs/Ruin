use super::*;

#[test]
fn the_box_index_distinguishes_the_first_box_hidden_nodes_and_reused_slots() {
    let p = page("<div></div><p></p>", "p { display: none }", fixed(200.0, 80.0));
    let first = p.result.boxes[0].node;
    assert_eq!(p.result.box_index(first), Some(0));
    let other = page("<div></div>", "", fixed(200.0, 80.0)).result.boxes[0].node;
    assert_eq!(first.index(), other.index());
    assert_ne!(first, other);
    assert_eq!(p.result.box_index(other), None);
    let hidden = p
        .tree
        .descendants(p.tree.root())
        .find(|&n| p.tree.element(n).is_some_and(|e| p.atoms.name(e.tag) == "p"))
        .unwrap();
    assert_eq!(p.result.box_index(hidden), None);
    assert_eq!(size_of_val(&p.result.by_node[0]), 4);
}

#[test]
fn blocks_stack_inside_body_margin() {
    let p = page(
        r#"<div id="a"></div><div id="b"></div>"#,
        "div { height: 20px } #b { margin-top: 10px }",
        fixed(400.0, 300.0),
    );
    assert_eq!(p.by_id("a").rect, Rect::new(8.0, 8.0, 384.0, 20.0));
    assert_eq!(p.by_id("b").rect, Rect::new(8.0, 38.0, 384.0, 20.0));
    assert_eq!(p.result.size, (400.0, 300.0));
}

/// Positioning makes an inline box block-level: it's laid out where it says, beside text or alone.
#[test]
fn absolute_inline_boxes_are_laid_out() {
    let p = page(
        r#"<div id="t">text<span id="a"></span></div><div id="e"><span id="b"></span></div>"#,
        "body { margin: 0 } div { position: relative; width: 100px }
         span { position: absolute; left: 3px; top: 2px; width: 5px; height: 6px }",
        fixed(400.0, 300.0),
    );
    let t = p.by_id("t").rect;
    assert_eq!(p.by_id("a").rect, Rect::new(3.0, t.y + 2.0, 5.0, 6.0));
    let e = p.by_id("e").rect;
    assert_eq!(e.h, 0.0);
    assert_eq!(p.by_id("b").rect, Rect::new(3.0, e.y + 2.0, 5.0, 6.0));
}

#[test]
fn absolute_inline_boxes_follow_text_alignment_and_preceding_floats() {
    for direction in ["ltr", "rtl"] {
        for (float, start) in [("left", 40.0), ("right", 0.0)] {
            for (align, offset) in [("left", 0.0), ("center", 30.0), ("right", 60.0)] {
                let css = format!(
                    "body {{ margin: 0 }} #container {{ position: relative; width: 100px; padding: 5px;
                     text-align: {align}; direction: {direction} }}
                     #lead {{ height: 20px }} #float {{ float: {float}; width: 40px; height: 30px }}
                     #abs {{ display: inline; position: absolute; width: 10px; height: 12px; text-align: left }}"
                );
                let p = page(
                    "<div id='container'><div id='lead'></div><div id='float'></div><div id='abs'></div></div>",
                    &css,
                    fixed(300.0, 200.0),
                );
                let x = start + offset + 5.0 - if direction == "rtl" { 10.0 } else { 0.0 };
                assert_eq!(p.by_id("abs").rect, Rect::new(x, 25.0, 10.0, 12.0), "{css}");
            }
        }
    }
}

#[test]
fn absolute_inline_boxes_keep_their_line_before_later_floats() {
    let p = page(
        "<div id='container'><span id='before'></span><div id='float'></div><span id='after'></span><div id='block'></div></div>",
        "body { margin: 0 } #container { position: relative; width: 100px; text-align: center }
         #float { float: left; width: 40px; height: 50px }
         span, #block { position: absolute; width: 10px; height: 10px }",
        fixed(300.0, 200.0),
    );
    assert_eq!(p.by_id("before").rect.x, 50.0);
    assert_eq!(p.by_id("after").rect.x, 70.0);
    assert_eq!(p.by_id("block").rect.x, 0.0);
}

/// An absolute box is placed against its nearest positioned ancestor, not its parent, and read out under it,
/// so a static box between them that clips doesn't clip it.
#[test]
fn absolute_boxes_are_placed_against_the_nearest_positioned_ancestor() {
    let p = page(
        r#"<div id="cb"><div id="mid"><div id="abs"></div></div></div>"#,
        "body { margin: 0 } #cb { position: relative; margin: 20px; height: 100px }
         #mid { margin-left: 30px; height: 50px; overflow: hidden }
         #abs { position: absolute; left: 5px; top: 6px; width: 10px; height: 10px }",
        fixed(400.0, 300.0),
    );
    assert_eq!(p.by_id("abs").rect, Rect::new(25.0, 26.0, 10.0, 10.0));
    assert_eq!(p.ids(p.result.children(p.by_id("cb"))), ["mid", "abs"]);
    assert!(p.ids(p.result.children(p.by_id("mid"))).is_empty());
}

/// `static` is the initial position: its insets do nothing.
#[test]
fn static_boxes_ignore_insets() {
    let p = page(
        r#"<div id="s"></div><div id="r"></div>"#,
        "body { margin: 0 } div { height: 10px; left: 7px; top: 3px } #r { position: relative }",
        fixed(400.0, 300.0),
    );
    assert_eq!(p.by_id("s").rect, Rect::new(0.0, 0.0, 400.0, 10.0));
    assert_eq!(p.by_id("r").rect, Rect::new(7.0, 13.0, 400.0, 10.0));
}

/// A fixed box is placed against the viewport and read out at the top, out of every box it's in, unless a
/// transform holds it.
#[test]
fn fixed_boxes_are_placed_against_the_viewport() {
    let p = page(
        r#"<div id="list"><div id="pin"></div></div><div id="moved"><div id="held"></div></div>"#,
        "body { margin: 0 } #list { position: relative; margin: 40px; height: 50px; overflow: auto }
         #pin { position: fixed; right: 10px; bottom: 20px; width: 30px; height: 40px }
         #moved { margin-left: 50px; height: 20px; transform: rotate(0deg) }
         #held { position: fixed; left: 1px; top: 2px; width: 5px; height: 5px }",
        fixed(400.0, 300.0),
    );
    assert_eq!(p.by_id("pin").rect, Rect::new(360.0, 240.0, 30.0, 40.0));
    assert!(p.ids(p.result.children(p.by_id("list"))).is_empty());
    assert_eq!(p.ids(p.result.root()), ["pin"]);
    assert_eq!(p.by_id("held").rect, Rect::new(51.0, 132.0, 5.0, 5.0));
    assert_eq!(p.ids(p.result.children(p.by_id("moved"))), ["held"]);
}

/// Paint order in a stacking context: negative `z-index` under the in-flow boxes, positioned boxes over them,
/// and positive `z-index` over those, lifted out of a box that isn't a stacking context. A flex item's
/// `z-index` counts unpositioned.
#[test]
fn z_index_orders_and_lifts_boxes() {
    let p = page(
        r#"<div id="sc"><div id="a"><div id="up"></div></div><div id="b"></div><div id="down"></div>
        <div id="rel"></div><div id="kept"><div id="in"></div></div></div>
        <div id="row"><div id="f1"></div><div id="f2"></div></div>"#,
        "#sc { position: relative; z-index: 0 }
         #up { position: relative; z-index: 2 } #down { position: relative; z-index: -1 }
         #rel { position: relative } #kept { opacity: 0.5 } #in { position: relative; z-index: 5 }
         #row { display: flex } #f1 { z-index: 1 }",
        fixed(400.0, 300.0),
    );
    assert_eq!(
        p.ids(p.result.children(p.by_id("sc"))),
        ["down", "a", "b", "kept", "rel", "up"]
    );
    assert!(p.ids(p.result.children(p.by_id("a"))).is_empty());
    assert_eq!(p.ids(p.result.children(p.by_id("kept"))), ["in"]);
    assert_eq!(p.ids(p.result.children(p.by_id("row"))), ["f2"]);
}

/// Overlapping boxes are drawn in Chrome's order, for the trees measured in `docs/fixtures/paint-order-oracle.html`,
/// but where Ruin draws a box with the one it's in, as "Paint order" in docs/design.md says.
#[test]
fn overlapping_boxes_are_drawn_in_chromes_order() {
    let oracle = include_str!("../../../../../docs/fixtures/paint-order-oracle.txt");
    let own = [
        // A stacking context that isn't positioned is drawn in flow.
        ("x[r z=0] y[o]", "y x"),
        ("x[r] y[o]", "y x"),
        ("x[o] y", "x y"),
        ("x[t] y", "x y"),
        ("x[c] y", "x y"),
        ("x[o] y[f]", "x y"),
        ("p(x[o]) y", "p x y"),
        ("p(x[t]) y[f]", "p x y"),
        ("p[r](x[o] y) z[r]", "p x y z"),
        // A box that clips keeps the boxes in it.
        ("p[h](x[r]) y", "p x y"),
        ("p[h](x[r z=1]) y[r]", "p x y"),
        ("p[r h](x[r z=1]) y[r]", "p x y"),
        // One that's faded and clips doesn't draw a box placed outside it, nor one it clips.
        ("p[o h](x[a]) y", "p y x"),
        ("p[h](q[o](x[a])) y", "p q y x"),
        // A grid's item is drawn with the grid.
        ("g[grid](x[z=0] y) z", "g y z x"),
        ("g[grid](x y[z=-1]) z", "y g x z"),
    ];
    let mut wrong = Vec::new();
    let cases = oracle.lines().filter(|l| !l.starts_with('#'));
    for (tree, chrome) in cases.filter_map(|l| l.split_once(" | ")) {
        let p = page(
            &format!("<div id=\"stage\">{}</div>", boxes_of(tree)),
            "#stage { width: 100px; height: 100px }
             #stage div { width: 100px; height: 100px; margin-bottom: -100px }
             #stage .f { float: left; margin-right: -100px } #stage .a { position: absolute }
             #stage .r { position: relative } #stage .g > div { grid-area: 1 / 1; margin: 0 }",
            fixed(400.0, 300.0),
        );
        let mut order = Vec::new();
        drawn(
            &p,
            &p.result.items[p.result.top.start as usize..p.result.top.end as usize],
            &mut order,
        );
        let own = own.iter().find(|(t, _)| *t == tree).map(|&(_, o)| o);
        assert_ne!(own, Some(chrome.trim()), "{tree} is as Chrome has it");
        let (order, want) = (order.join(" "), own.unwrap_or(chrome.trim()));
        if order != want {
            wrong.push(format!("{tree}: {order}, not {want}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The markup of a case of the oracle, `name[style](children)`.
fn boxes_of(tree: &str) -> String {
    let mut html = String::new();
    let mut open = Vec::new();
    let mut rest = tree;
    while let Some(c) = rest.chars().next() {
        if !c.is_alphabetic() {
            if c == ')' {
                html += "</div>";
            }
            rest = &rest[1..];
            continue;
        }
        let end = rest.find(|c: char| !c.is_alphanumeric()).unwrap_or(rest.len());
        let name = &rest[..end];
        rest = &rest[end..];
        let (mut class, mut style) = (String::new(), String::new());
        if let Some((words, after)) = rest.strip_prefix('[').and_then(|r| r.split_once(']')) {
            for word in words.split(' ') {
                match word {
                    "o" => style += "opacity: 0.5;",
                    "t" => style += "transform: translate(0);",
                    "c" => style += "clip-path: inset(0);",
                    "h" => style += "overflow: hidden;",
                    "grid" => {
                        class += " g";
                        style += "display: grid;";
                    }
                    w => match w.strip_prefix("z=") {
                        Some(z) => style += &format!("z-index: {z};"),
                        None => class += &format!(" {w}"),
                    },
                }
            }
            rest = after;
        }
        html += &format!("<div id=\"{name}\" class=\"{class}\" style=\"{style}\">");
        match rest.strip_prefix('(') {
            Some(inside) => {
                open.push(name);
                rest = inside;
            }
            None => html += "</div>",
        }
    }
    html
}

/// The ids of the boxes in `items` and what they hold but the page's own, in the order they're drawn.
fn drawn<'a>(p: &'a Page, items: &[Item], out: &mut Vec<&'a str>) {
    for item in items {
        let Item::Box(i) = *item else { continue };
        out.extend(p.ids(&[*item]).into_iter().filter(|&id| id != "stage"));
        drawn(p, p.result.children(&p.result.boxes[i]), out);
    }
}

/// Positioned boxes with no `z-index` are drawn in tree order, out-of-flow or not: an absolutely positioned box
/// before a relative sibling is under it, one after it over it, and one in a child is where the child is among them.
#[test]
fn positioned_boxes_are_drawn_in_tree_order() {
    let p = page(
        r#"<div id="w"><div id="abs"></div><div id="rel"></div><div id="flow"><div id="deep"></div></div>
        <div id="late"></div><div id="rel2"></div></div>"#,
        "#w { position: relative } #abs, #deep, #late { position: absolute; width: 10px; height: 10px }
         #rel, #rel2 { position: relative; height: 10px }",
        fixed(400.0, 300.0),
    );
    assert_eq!(
        p.ids(p.result.children(p.by_id("w"))),
        ["flow", "abs", "rel", "deep", "late", "rel2"]
    );
}

/// A box placed against the page is under the positioned ones after it in `body`, as in browsers, and over those
/// before it: whether or not `body` hides its overflow, which is the viewport's and clips nothing.
#[test]
fn positioned_boxes_in_body_are_drawn_over_the_pages_before_them() {
    let html =
        r#"<div id="flow"></div><div id="before"></div><div id="glow"></div><div id="bar"></div><div id="up"></div>"#;
    let css = "#before, #bar { position: relative; height: 10px }
        #glow { position: absolute; left: 0; top: 0; width: 50px; height: 50px } #up { position: relative; z-index: 1 }";
    let order = |more: &str| {
        let p = page(html, &format!("{css} {more}"), fixed(400.0, 300.0));
        let mut order = Vec::new();
        let top = p.result.top.start as usize..p.result.top.end as usize;
        drawn(&p, &p.result.items[top], &mut order);
        order.join(" ")
    };
    for same in [
        "",
        "body { overflow: hidden }",
        "body { overflow: clip }",
        "body { display: flex; flex-direction: column; overflow: hidden; height: 100vh; margin: 0 }",
        "#glow { position: fixed }",
        "#glow { z-index: 0 }",
        "body { opacity: 0.9; position: relative } #glow { position: fixed }",
        "body { position: relative }",
    ] {
        assert_eq!(order(same), "flow before glow bar up", "{same}");
    }
    // One above the others is over them all.
    assert_eq!(order("#glow { z-index: 2 }"), "flow before bar up glow");
    // A `body` that scrolls keeps what it scrolls, under it, which isn't as browsers have it (docs/design.md).
    assert_eq!(order("body { overflow: auto }"), "flow before bar up glow");
}

#[test]
fn flex_row_with_gap_and_grow() {
    let p = page(
        r#"<div id="row"><div id="a"></div><div id="b"></div></div>"#,
        "body { margin: 0 } #row { display: flex; gap: 10px; height: 50px; padding: 5px }
         #a { width: 100px } #b { flex: 1 }",
        fixed(400.0, 300.0),
    );
    assert_eq!(p.by_id("a").rect, Rect::new(5.0, 5.0, 100.0, 50.0));
    assert_eq!(p.by_id("b").rect, Rect::new(115.0, 5.0, 280.0, 50.0));
    assert_eq!(p.by_id("row").content_box(), Rect::new(5.0, 5.0, 390.0, 50.0));
}

#[test]
fn grid_columns_share_free_space() {
    let p = page(
        r#"<div id="g"><div id="a"></div><div id="b"></div><div id="c"></div><div id="d"></div></div>"#,
        "body { margin: 0 } #g { display: grid; grid-template-columns: repeat(3, 1fr); column-gap: 6px }
         #g > div { height: 10px } #d { grid-column: span 2 }",
        fixed(306.0, 300.0),
    );
    assert_eq!(p.by_id("b").rect.x, 104.0);
    assert_eq!(p.by_id("c").rect.w, 98.0);
    assert_eq!(p.by_id("d").rect, Rect::new(0.0, 10.0, 202.0, 10.0));
}

/// `order` places flex items among their siblings, lower first, equals in document order: here c, a, b, then d
/// (order 0, 1, 1, 2), and reversed by `row-reverse`.
#[test]
fn order_places_flex_items_among_their_siblings() {
    let html = r#"<div id="row"><div id="a"></div><div id="b"></div><div id="c"></div><div id="d"></div></div>"#;
    let css = "body { margin: 0 } #row { display: flex } #row > div { width: 10px; height: 10px }
         #a, #b { order: 1 } #d { order: 2 } #c { order: -1 }";
    let p = page(html, css, fixed(400.0, 300.0));
    let x = |id| p.by_id(id).rect.x;
    assert_eq!([x("c"), x("a"), x("b"), x("d")], [0.0, 10.0, 20.0, 30.0]);
    let p = page(
        html,
        &format!("{css} #row {{ flex-direction: row-reverse }}"),
        fixed(400.0, 300.0),
    );
    let x = |id| p.by_id(id).rect.x;
    assert_eq!([x("c"), x("a"), x("b"), x("d")], [390.0, 380.0, 370.0, 360.0]);
    // Reversing the row doesn't reverse its paint order. Equal orders keep their source order.
    assert_eq!(p.ids(p.result.children(p.by_id("row"))), ["c", "a", "b", "d"]);
}

/// Grid auto-placement takes items in `order`-modified document order.
#[test]
fn order_places_grid_items_among_their_siblings() {
    let p = page(
        r#"<div id="g"><div id="a"></div><div id="b"></div><div id="c"></div></div>"#,
        "body { margin: 0 } #g { display: grid; grid-template-columns: 50px 50px } #g > div { height: 10px }
         #c { order: -1 } #a { order: 3 }",
        fixed(400.0, 300.0),
    );
    let at = |id| (p.by_id(id).rect.x, p.by_id(id).rect.y);
    assert_eq!([at("c"), at("b"), at("a")], [(0.0, 0.0), (50.0, 0.0), (0.0, 10.0)]);
    assert_eq!(p.ids(p.result.children(p.by_id("g"))), ["c", "b", "a"]);
}

#[test]
fn text_wraps_and_sizes_its_container() {
    let words = "word ".repeat(40);
    let p = page(
        &format!(r#"<div id="t">{words}</div>"#),
        "body { margin: 0 } #t { width: 120px; font-size: 16px; line-height: 20px }",
        fixed(400.0, 300.0),
    );
    let t = &p.result.texts[0];
    assert!(t.paragraph.lines.len() > 5, "{} lines", t.paragraph.lines.len());
    assert!(t.paragraph.lines.iter().all(|l| l.width <= 120.0 + 0.01));
    let h = p.by_id("t").rect.h;
    assert!((h - 20.0 * t.paragraph.lines.len() as f32).abs() < 0.5, "height {h}");
}

#[test]
fn a_box_of_only_text_is_its_text() {
    // Laid out as one `ruin::flow` leaf: the text sits in the content box, as wide as it, and as tall as its lines.
    let p = page(
        r#"<div id="a">some words</div><div id="b">text taller than its box</div><div id="c">after</div>"#,
        "body { margin: 0; font-size: 16px; line-height: 20px }
         #a { padding: 4px 6px; border: 2px solid; width: 200px }
         #b { height: 5px }",
        Viewport {
            width: 400.0,
            height: 10.0,
            auto_height: true,
        },
    );
    let a = p.by_id("a");
    assert_eq!(a.rect, Rect::new(0.0, 0.0, 216.0, 32.0));
    assert_eq!(p.result.children(a), [Item::Text(0)]);
    assert_eq!(p.result.texts[0].rect, Rect::new(8.0, 6.0, 200.0, 20.0));
    // Text overflowing a fixed height still reaches past it, and the next box starts after the box.
    assert_eq!(p.result.texts[1].rect.h, 20.0);
    assert_eq!(p.by_id("c").rect.y, 37.0);
    assert_eq!(p.result.size, (400.0, 57.0));
}

#[test]
fn whitespace_collapses_across_inline_elements() {
    let p = page(
        "<p id=\"p\">\n   Hello   <b> big </b>\n  world <br>  next  </p>",
        "",
        fixed(400.0, 300.0),
    );
    let t = &p.result.texts[0];
    assert_eq!(t.content.text, "Hello big world\nnext");
    assert_eq!(t.content.spans.len(), 1);
    assert_eq!(&t.content.text[t.content.spans[0].range.clone()], "big ");
    assert_eq!(t.content.runs.len(), 3, "{:?}", t.content.runs);
    assert_eq!(t.paragraph.lines.len(), 2);
}

#[test]
fn whitespace_between_blocks_makes_no_leaves() {
    let p = page("<div>\n  <div>a</div>\n  <div>b</div>\n</div>", "", fixed(400.0, 300.0));
    assert_eq!(p.result.texts.len(), 2);
}

#[test]
fn pre_keeps_spaces_and_newlines() {
    let p = page(
        "<div id=\"x\">a  b\nc</div>",
        "#x { white-space: pre }",
        fixed(400.0, 300.0),
    );
    assert_eq!(p.result.texts[0].content.text, "a  b\nc");
    assert_eq!(p.result.texts[0].paragraph.lines.len(), 2);
}

#[test]
fn buttons_fit_their_label() {
    let p = page(r#"<button id="b">OK</button>"#, "", fixed(400.0, 300.0));
    let b = p.by_id("b");
    assert!(b.rect.w > 20.0 && b.rect.w < 60.0, "{:?}", b.rect);
    let label = p.result.texts.iter().find(|t| t.content.text == "OK").unwrap();
    // Centered in the content box.
    let c = b.content_box();
    assert!((label.rect.x - c.x - (c.w - label.rect.w) / 2.0).abs() < 0.5);
}

#[test]
fn automatic_height_fits_content() {
    let p = page(
        r#"<div id="a"></div>"#,
        "div { height: 1000px }",
        Viewport {
            width: 300.0,
            height: 200.0,
            auto_height: true,
        },
    );
    assert_eq!(p.result.size, (300.0, 1016.0));
}

#[test]
fn floats_place_clear_and_paint_after_flow() {
    let p = page(
        r#"<div id="w"><div id="l"></div><div id="r"></div><div id="fr"></div><div id="c"></div><span id="s"></span></div>"#,
        "#w { width: 300px } #l { float: left; width: 50px; height: 40px }
         #r { float: right; width: 60px; height: 20px } #fr { display: flow-root; height: 10px }
         #c { clear: both; height: 10px } #s { float: left; width: 20px; height: 20px }",
        fixed(400.0, 300.0),
    );
    assert_eq!(p.by_id("l").rect, Rect::new(8.0, 8.0, 50.0, 40.0));
    assert_eq!(p.by_id("r").rect, Rect::new(248.0, 8.0, 60.0, 20.0));
    // A formatting context of its own fits beside the floats.
    assert_eq!(p.by_id("fr").rect, Rect::new(58.0, 8.0, 190.0, 10.0));
    assert_eq!(p.by_id("c").rect, Rect::new(8.0, 48.0, 300.0, 10.0));
    // A floated span is block-level: it takes its width and height.
    assert_eq!(p.by_id("s").rect, Rect::new(8.0, 58.0, 20.0, 20.0));
    // The floats don't make the block they're in, which isn't a formatting context, any taller.
    assert_eq!(p.by_id("w").rect.h, 50.0);
    // The floats paint after the in-flow blocks, of the box they're in and of those after it.
    let widths = |items: &[Item]| -> Vec<f32> {
        let width = |item: &Item| match *item {
            Item::Box(b) => p.result.boxes[b].rect.w,
            Item::Text(_) => 0.0,
        };
        items.iter().map(width).collect()
    };
    let w = p.by_id("w");
    assert_eq!(widths(p.result.children(w)), [190.0, 300.0]);
    let body = p.result.boxes.iter().find(|b| p.result.children(b).len() == 4).unwrap();
    assert_eq!(widths(p.result.children(body)), [300.0, 50.0, 60.0, 20.0]);
}

#[test]
fn absolute_boxes_paint_after_flow() {
    let p = page(
        r#"<div id="w"><div id="abs"></div><div id="flow"></div></div>"#,
        "#w { position: relative; height: 100px } #abs { position: absolute; left: 10px; top: 20px;
         width: 5px; height: 5px } #flow { height: 10px }",
        fixed(400.0, 300.0),
    );
    let w = p.by_id("w");
    assert_eq!(p.by_id("abs").rect, Rect::new(18.0, 28.0, 5.0, 5.0));
    let last = *p.result.children(w).last().unwrap();
    assert_eq!(
        last,
        Item::Box(p.result.boxes.iter().position(|b| b.rect.w == 5.0).unwrap())
    );
}

#[test]
fn relative_units_resolve() {
    let p = page(
        r#"<div id="a"></div>"#,
        "html { font-size: 20px } body { margin: 0 } #a { width: 50vw; height: 2rem; padding-left: 1em }",
        fixed(400.0, 300.0),
    );
    assert_eq!(p.by_id("a").rect.h, 40.0);
    assert_eq!(p.by_id("a").rect.w, 220.0);
}

/// A block in an inline element gets its box, on a line of its own between the text before and after it, as a
/// browser splits the inline box around it. Read as text it had none: an input in a label wasn't there.
#[test]
fn blocks_in_inline_elements_are_laid_out_between_their_lines() {
    let p = page(
        r#"<label id="l">Name <input id="n"></label>"#,
        "body { margin: 0 } input { display: block }",
        fixed(400.0, 300.0),
    );
    let (l, n) = (p.by_id("l").rect, p.by_id("n").rect);
    assert_eq!((n.x, n.w), (0.0, 158.0));
    assert!(n.y > 0.0, "below the line of text: {n:?}");
    assert_eq!(l.y + l.h, n.y + n.h);

    let p = page(
        r#"<span id="s">before <b><div id="d"></div></b> after</span>"#,
        "body { margin: 0 } #d { height: 10px }",
        fixed(400.0, 300.0),
    );
    let (s, d) = (p.by_id("s").rect, p.by_id("d").rect);
    assert_eq!((d.x, d.w, d.h), (0.0, 400.0, 10.0));
    let after = p.result.texts.last().unwrap().rect;
    assert!(
        d.y > 0.0 && after.y == d.y + d.h,
        "between two lines: {d:?}, then {after:?}"
    );
    assert_eq!(s, d, "the element's box is its blocks'");

    // An absolutely positioned box in an inline element gets one too.
    let p = page(
        r#"<span>text <i id="a"></i></span>"#,
        "body { margin: 0 } #a { position: absolute; width: 7px; height: 7px }",
        fixed(400.0, 300.0),
    );
    assert_eq!(p.by_id("a").rect.w, 7.0);
}

/// A form control's width stands in for `auto`, as in Chrome: a column flex container's `stretch` items and a grid's
/// fill their line or area, while block flow, other alignment, auto margins and a set width keep the control's own.
#[test]
fn form_controls_stretch_as_auto_widths_do() {
    let p = page(
        r#"<div class="col"><button id="b">Go</button><input id="i"><textarea id="t"></textarea><select id="s"></select>
            <input id="r" type="range"><input id="c" type="checkbox"><input id="m" style="margin-left: auto">
            <input id="a" style="align-self: center"><input id="w" style="width: 80px"></div>
        <div class="col" style="align-items: center"><button id="bc">Go</button></div>
        <div class="grid"><input id="gi"><button id="gb">Go</button><input id="gs" style="justify-self: start"></div>
        <div style="width: 300px"><input id="bi"><button id="bb">Go</button></div>
        <div style="display: flex; width: 300px"><input id="ri"></div>
        <div style="display: inline-block"><div class="col" style="width: auto" id="fit"><input id="fi"></div></div>"#,
        "body { margin: 0 } .col { display: flex; flex-direction: column; width: 300px } \
         .grid { display: grid; width: 300px }",
        fixed(600.0, 800.0),
    );
    let w = |id: &str| p.by_id(id).rect.w;
    // Every width at once, so that a failure shows them all.
    let ids = [
        "b", "i", "t", "s", "gi", "gb", "r", "c", "m", "a", "gs", "bi", "ri", "fi", "fit", "w",
    ];
    let got: Vec<(&str, f32)> = ids.iter().map(|&id| (id, w(id))).collect();
    let mut want: Vec<(&str, f32)> = ids.iter().map(|&id| (id, 158.0)).collect();
    // The stretched fill their line or area; a slider inside its 2px margins; a checkbox keeps its 13px, a set
    // width its own.
    for (id, width) in [
        ("b", 300.0),
        ("i", 300.0),
        ("t", 300.0),
        ("s", 300.0),
        ("gi", 300.0),
        ("gb", 300.0),
    ]
    .into_iter()
    .chain([("r", 296.0), ("c", 13.0), ("w", 88.0)])
    {
        want.iter_mut().find(|(i, _)| *i == id).unwrap().1 = width;
    }
    assert_eq!(got, want);
    // Unstretched buttons fit their text.
    assert!(
        w("bc") < 100.0 && w("bb") < 100.0 && w("bc") == w("bb"),
        "{} {}",
        w("bc"),
        w("bb")
    );
}

/// A box given both its sides doesn't use its `aspect-ratio` for the limits on them either: one as wide as its container
/// lets it be, up to 380px, is as tall as it says.
#[test]
fn a_box_with_both_sides_given_keeps_them_whatever_its_ratio() {
    let boxes = ["block", "flex", "grid"].map(|d| format!(r#"<div id="{d}" class="x" style="display: {d}">a</div>"#));
    for around in [
        "display: block",
        "display: flex",
        "display: flex; flex-direction: column",
        "display: grid; justify-items: start",
        "position: absolute",
        "float: left",
    ] {
        for b in &boxes {
            let html = format!(r#"<div style="width: 600px; {around}">{b}</div>"#);
            let css = ".x { aspect-ratio: 2; width: 100%; max-width: 380px; height: 300px }";
            let p = page(&html, css, fixed(800.0, 600.0));
            let id = &b[9..b.find("\" class").unwrap()];
            let r = p.by_id(id).rect;
            assert_eq!((r.w, r.h), (380.0, 300.0), "{id} in {around}");
        }
    }
}

#[test]
fn fit_content_uses_the_given_space_between_the_intrinsic_widths() {
    for (limit, width) in [
        ("100px", 100.0),
        ("50%", 100.0),
        ("calc(60% - 20px)", 100.0),
        ("30px", 60.0),
        ("180px", 120.0),
    ] {
        let p = page(
            r#"<div id="a"><i></i><i></i></div>"#,
            &format!(
                "body {{ margin: 0 }} #a {{ width: fit-content({limit}) }}
                 i {{ display: inline-block; width: 60px; height: 10px }}"
            ),
            fixed(200.0, 100.0),
        );
        assert_eq!(p.by_id("a").rect.w, width, "{limit}");
    }
}

#[test]
fn fit_content_limits_the_margin_box_for_width_and_flex_basis() {
    for (display, size) in [
        ("block", "width: fit-content(125px)"),
        ("block", "width: fit-content(calc(50% + 25px))"),
        ("flex", "flex: 0 0 fit-content(125px)"),
        ("grid", "width: fit-content(125px)"),
    ] {
        let p = page(
            r#"<section><div id="a"><i></i><i></i></div></section>"#,
            &format!(
                "body {{ margin: 0 }} section {{ display: {display} }} #a {{ {size}; margin-right: 25px }}
                 i {{ display: inline-block; width: 60px; height: 10px }}"
            ),
            fixed(200.0, 100.0),
        );
        assert_eq!(p.by_id("a").rect.w, 100.0, "{display}: {size}");
    }
}

/// A control in a grid gets narrower than its text when it has a minimum of its own or clips, as any other item does.
#[test]
fn a_control_in_a_grid_is_as_narrow_as_its_minimum_lets_it() {
    let w = |html: &str| {
        let css = "body { margin: 0 } .g { display: grid; grid-template-columns: 1fr; width: 50px }
            button { padding: 0; border: 0; margin: 0; width: auto }";
        page(&format!("<div class='g'>{html}</div>"), css, fixed(400.0, 300.0))
            .by_id("b")
            .rect
            .w
    };
    let text = "a button with a good deal of text".replace(' ', "_");
    let button = |style: &str| w(&format!("<button id='b' style='{style}'>{text}</button>"));
    assert_eq!(button("min-width: 0"), 50.0);
    assert_eq!(button("min-width: 70px"), 70.0);
    assert_eq!(button("overflow: hidden"), 50.0);
    assert!(button("") > 100.0);
    assert_eq!(
        w("<input id='b' style='min-width: 0; padding: 0; border: 0; margin: 0'>"),
        50.0
    );
}

/// A row that wraps is as wide as all its items side by side, when it's sized to its content, and no wider than its limit.
#[test]
fn a_wrapping_row_sized_to_its_content_has_one_line() {
    let w = |outer: &str, row: &str| {
        let css = "body { margin: 0 } .o > div { display: flex; flex-wrap: wrap } .o > div > div { width: 80px; height: 10px }";
        let items = "<div></div><div></div><div></div>";
        let html = format!("<div class='o' style='{outer}'><div id='a' style='{row}'>{items}</div></div>");
        page(&html, css, fixed(600.0, 400.0)).by_id("a").rect.w
    };
    assert_eq!(w("", "width: max-content; max-width: 150px"), 150.0);
    assert_eq!(w("", "width: max-content; gap: 5px; max-width: 200px"), 200.0);
    assert_eq!(w("width: max-content", "max-width: 150px"), 150.0);
    assert_eq!(w("float: left", "max-width: 150px"), 150.0);
    assert_eq!(w("", "width: max-content; gap: 5px"), 250.0);
    // One sized to fit takes the room there is, its padding in it.
    for (outer, row, wide) in [
        ("width: 150px", "width: fit-content; padding: 0 10px", 150.0),
        (
            "position: relative; width: 150px",
            "position: absolute; padding: 0 10px",
            150.0,
        ),
        (
            "position: relative; width: 200px",
            "position: absolute; padding: 0 10px; max-width: 100%",
            200.0,
        ),
        (
            "position: relative; width: 400px",
            "position: absolute; padding: 0 10px; max-width: 200px; box-sizing: border-box",
            200.0,
        ),
        (
            "position: relative; width: 400px",
            "position: absolute; padding: 0 10px; max-width: 200px",
            220.0,
        ),
    ] {
        assert_eq!(w(outer, row), wide, "{outer} / {row}");
    }
}

/// What's taller than its block starts at the block's top, however it's aligned, so it can be scrolled to, unless that's
/// `unsafe`.
#[test]
fn content_taller_than_its_block_starts_at_its_top() {
    let y = |align: &str, tall: f32| {
        let html =
            format!("<div id='a' style='align-content: {align}'><div id='b' style='height: {tall}px'></div></div>");
        page(&html, "body { margin: 0 } #a { height: 100px }", fixed(400.0, 300.0))
            .by_id("b")
            .rect
            .y
    };
    for align in ["center", "end", "safe center", "safe end"] {
        assert_eq!(y(align, 150.0), 0.0, "{align}");
    }
    assert_eq!(y("unsafe center", 150.0), -25.0);
    assert_eq!(y("unsafe end", 150.0), -50.0);
    assert_eq!((y("center", 50.0), y("end", 50.0)), (25.0, 50.0));
}
