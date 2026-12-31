//! Boxes in a line of text that change how they're placed on a live page (positioned, floated or back in the line,
//! pictures and inline blocks among them, in a block or a table cell): each live frame draws what a fresh one does.

use super::*;

const PAGE: &str = r##"<html><head><style>
    body { margin: 8px; width: 300px; font-size: 16px; background: white }
    .abs { position: absolute }
    .rel { position: relative; top: 4px; left: 6px }
    .fl { float: left }
    .fr { float: right }
    .blk { display: block }
    .ib { display: inline-block; width: 20px; height: 12px; background: #0a0 }
    i { background: #c00 }
    span { background: #ccf }
    td { border: 1px solid #888 }
</style></head><body>
    <p>before <span id="x">one <i class="abs" id="xi">two</i> three</span> after</p>
    <p>a <svg id="s" width="16" height="12"><rect width="16" height="12" fill="#00c"/></svg> b
       <canvas id="c" width="14" height="10" style="background:#c80"></canvas> c <b class="ib" id="ib"></b> d</p>
    <table><tr><td id="td">cell <span id="y">in <i id="yi">it</i></span> <b class="ib" id="tib"></b></td></tr></table>
</body></html>"##;

fn page() -> Document {
    let mut doc = Document::from_html("live-lines.html", PAGE);
    doc.update(viewport());
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    doc
}

/// Sets `class` on element `id` alone among the classes this test moves boxes with, then checks the live frame.
fn to(doc: &mut Document, id: &str, class: Option<&str>) {
    let el = doc.element_by_id(id).unwrap();
    step(doc, |doc| {
        for c in ["abs", "rel", "fl", "fr", "blk"] {
            doc.set_class(el, c, class == Some(c));
        }
    });
}

/// An inline element holding an absolutely positioned one, moved out of its line and back by every way there is,
/// and from one to another without going back.
#[test]
fn an_inline_element_that_changes_position_or_float_draws_as_a_fresh_frame() {
    let mut doc = page();
    for (from, then) in [
        (Some("abs"), None),
        (Some("rel"), None),
        (Some("fl"), None),
        (Some("fr"), None),
        (Some("blk"), None),
        (Some("abs"), Some("rel")),
        (Some("rel"), Some("abs")),
        (Some("fl"), Some("abs")),
        (Some("abs"), Some("fl")),
        (Some("rel"), Some("fl")),
        (Some("fl"), Some("rel")),
        (Some("fl"), Some("fr")),
    ] {
        to(&mut doc, "x", from);
        to(&mut doc, "x", then);
        to(&mut doc, "x", None);
    }
    // The one it holds, too, and both at once.
    for class in ["rel", "fl", "blk"] {
        to(&mut doc, "xi", Some(class));
        to(&mut doc, "x", Some("abs"));
        to(&mut doc, "x", Some("fl"));
        to(&mut doc, "x", None);
        to(&mut doc, "xi", Some("abs"));
    }
}

/// Pictures and an inline block in a line, each moved out of it and back the same ways.
#[test]
fn pictures_and_inline_blocks_that_change_position_or_float_draw_as_a_fresh_frame() {
    let mut doc = page();
    for id in ["s", "c", "ib"] {
        for (from, then) in [
            (Some("abs"), Some("rel")),
            (Some("rel"), Some("abs")),
            (Some("fl"), Some("abs")),
            (Some("abs"), None),
            (Some("rel"), None),
            (Some("fl"), None),
            (Some("blk"), None),
            (Some("fl"), Some("rel")),
        ] {
            to(&mut doc, id, from);
            to(&mut doc, id, then);
            to(&mut doc, id, None);
        }
    }
}

/// The same in a table cell's line.
#[test]
fn boxes_in_a_cells_line_that_change_position_or_float_draw_as_a_fresh_frame() {
    let mut doc = page();
    for id in ["y", "yi", "tib"] {
        for class in ["abs", "rel", "fl", "blk"] {
            to(&mut doc, id, Some(class));
            to(&mut doc, id, None);
        }
        to(&mut doc, id, Some("abs"));
        to(&mut doc, id, Some("rel"));
        to(&mut doc, id, Some("fl"));
        to(&mut doc, id, None);
    }
}

/// Checks a page made of `css` and `body`, then its live frame after each of `changes`: new text for an element, or a
/// class to give it and take away again.
fn stays(css: &str, body: &str, changes: &[(&str, &str)]) {
    let html = format!("<style>.wide {{ letter-spacing: 2px }} {css}</style>{body}");
    let mut doc = Document::from_html("line.html", &html);
    doc.update(viewport());
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    for (id, to) in changes {
        // For a failure to say where.
        println!("{body}: {id} to {to}");
        let el = doc.element_by_id(id).unwrap();
        if let Some(class) = to.strip_prefix('.') {
            step(&mut doc, |doc| {
                doc.set_class(el, class, true);
            });
            step(&mut doc, |doc| {
                doc.set_class(el, class, false);
            });
        } else {
            step(&mut doc, |doc| {
                doc.set_text(el, to);
            });
        }
    }
}

/// An absolutely positioned box with no insets stays where it is in its line as text beside it, before it and in it
/// changes: in a text box and in an anonymous line, in a flex box, a grid and a block, and in one that holds it.
#[test]
fn a_positioned_box_in_a_line_stays_in_place_as_text_changes() {
    for outer in [
        "display:flex",
        "display:grid;grid-template-columns:auto auto",
        "position:relative;display:flex",
        "",
    ] {
        for b in [
            r#"<b class="abs" id="b">q</b>"#,
            r#"<span class="abs" id="b">q</span>"#,
            r#"<div class="abs" id="b">q</div>"#,
            r#"<b class="abs" id="b" style="width:9px;height:9px;background:red"></b>"#,
            r#"<svg class="abs" id="b" width="9" height="9"><rect width="9" height="9" fill="red"/></svg>"#,
        ] {
            for item in [
                format!(r#"<div><u id="w">word</u>{b} after</div>"#),
                format!(r#"<div style="padding:3px"><u id="w">word</u>{b}<p>below</p></div>"#),
                format!(r#"<div style="position:relative;left:5px"><u id="w">word</u>{b}</div>"#),
                format!(r#"<div>a <i style="position:relative"><u id="w">word</u>{b}</i> c</div>"#),
                format!(r#"<div>a <i style="display:inline-block"><u id="w">word</u>{b}</i> c</div>"#),
            ] {
                stays(
                    ".abs { position: absolute }",
                    &format!(r#"<div style="{outer}"><div id="x">one</div>{item}</div>"#),
                    &[
                        ("x", "two"),
                        ("x", ".wide"),
                        ("w", "words"),
                        ("w", ".wide"),
                        ("b", ".wide"),
                    ],
                );
            }
        }
    }
}

/// A box in a line whose height is a share of its block's keeps the text beside it in place as something else in the
/// flex box or grid changes size, though measuring the block again first makes the box as tall as its content.
#[test]
fn text_beside_a_box_with_a_percent_height_stays_in_place_as_a_sibling_changes() {
    for outer in ["display:flex", "display:grid;grid-template-columns:auto auto"] {
        for height in ["100%", "60%"] {
            for inline in [
                format!(
                    r##"<svg width="20" viewBox="0 0 2 1" style="width:20px;height:{height}"><rect width="2" height="1" fill="#00c"/></svg>"##
                ),
                format!(r#"<canvas width="20" height="9" style="width:20px;height:{height};background:red"></canvas>"#),
                format!(
                    r#"<b style="display:inline-block;width:20px;height:{height};background:red"><i style="display:block;height:50%;background:blue"></i></b>"#
                ),
                format!(r#"<b style="display:inline-block;height:{height};background:red">in<br>it</b>"#),
            ] {
                for item in [
                    format!("<div>one {inline}</div>"),
                    format!("<div>one {inline}<p>two</p></div>"),
                    format!(r#"<div><div style="height:100%">one {inline}</div></div>"#),
                    format!(r#"<div style="display:flex"><div>one {inline}</div></div>"#),
                ] {
                    stays(
                        "",
                        &format!(r#"<div style="{outer}">{item}<div id="b">two<br>lines</div></div>"#),
                        &[("b", ".wide"), ("b", "one line"), ("b", ".wide")],
                    );
                }
            }
        }
    }
}

/// A box in a line of text that's a block, a flex box or a grid while it isn't positioned or floated: put in the line's
/// place, or out of it, it splits the text around it into lines of their own, or joins them.
#[test]
fn a_block_in_a_line_that_changes_position_or_float_draws_as_a_fresh_frame() {
    const WAYS: [&str; 6] = ["", "abs", "fix", "rel", "fl", "none"];
    for body in [
        r#"<p>word <b id="x" class="blk C">q</b> on</p>"#,
        r#"<p>word <b id="x" class="flex C">q</b> on</p>"#,
        r#"<p>word <b id="x" class="grid C">q</b> on</p>"#,
        r#"<p>word <span id="x" class="blk C">some words</span> on</p>"#,
        r#"<div>word <div id="x" class="C">q</div> on</div>"#,
        r#"<div>word <div id="x" class="C">q</div></div>"#,
        r#"<div><div id="x" class="C">q</div> word</div>"#,
        r#"<div><p>a</p><div id="x" class="C">q</div><p>b</p></div>"#,
        r#"<div style="display:flex"><div>one</div><div>word <div id="x" class="C">q</div> on</div></div>"#,
        r#"<div>word <canvas id="x" class="blk C" width="20" height="20"></canvas> on</div>"#,
    ] {
        for from in WAYS {
            for then in WAYS.into_iter().filter(|&then| then != from) {
                let html = format!(
                    "<style>.abs {{ position: absolute }} .fix {{ position: fixed }} .rel {{ position: relative }} \
                     .fl {{ float: left }} .blk {{ display: block }} .flex {{ display: flex }} \
                     .grid {{ display: grid }} #x {{ background: gold }} b.none, div.none, .none.none {{ display: none }}\
                     </style>{}<p>below</p>",
                    body.replace('C', from)
                );
                let mut doc = Document::from_html("block.html", &html);
                doc.update(viewport());
                // For a failure to say where.
                println!("{body}: {from:?} to {then:?}");
                let el = doc.element_by_id("x").unwrap();
                step(&mut doc, |doc| {
                    doc.set_class(el, from, false);
                    doc.set_class(el, then, true);
                });
            }
        }
    }
}

/// Boxes in lines of text in each other, in flex and grid items: twice as many take about twice the time, not the
/// square of it, as measuring one leaves those in it as they were measured.
#[test]
fn boxes_in_lines_in_each_other_take_time_by_how_many_they_are() {
    let time = |outer: &str, inner: &str, depth: usize| {
        let open = format!("<div style='{outer}'><div>one <b style='{inner}'>").repeat(depth);
        let html = format!("{open}x{}", "</b></div></div>".repeat(depth));
        let mut doc = Document::from_html("nested.html", &html);
        let start = std::time::Instant::now();
        doc.update(viewport());
        start.elapsed()
    };
    for (outer, inner) in [
        ("display:flex", "display:inline-block;height:100%"),
        ("display:grid", "display:inline-block;height:100%"),
        ("display:flex", "display:inline-flex;height:100%"),
        ("display:grid", "display:inline-grid;height:50%"),
        (
            "display:flex;height:90%",
            "display:inline-block;max-height:100%;width:50%",
        ),
    ] {
        let few = time(outer, inner, 7);
        // The quickest of three: another program may hold one up. By the square it's over a hundred times as long.
        let many = (0..3).map(|_| time(outer, inner, 14)).min().unwrap();
        let most = few * 30 + std::time::Duration::from_millis(500);
        assert!(
            many < most,
            "{outer}, {inner}: 7 levels take {few:?} and 14 take {many:?}"
        );
    }
}

/// The lines beside a float move as what's in the float gets longer or shorter, in a block of its own beside it too,
/// which stays where it is and as big.
#[test]
fn lines_beside_a_float_move_as_its_text_changes() {
    for float in [
        r#"<div class="fl" id="x">last</div>"#,
        r#"<div class="fl"><p>para</p><div id="x">last</div></div>"#,
        r#"<div class="fl" style="display:flex"><p>para</p><div id="x">last</div></div>"#,
        r#"<div class="fl" style="display:grid"><p>para <em style="position:relative;top:4px">em</em></p><div id="x">last</div></div>"#,
        r#"<div class="fr" id="x">last</div>"#,
    ] {
        for beside in [
            "before",
            "<div>before</div>",
            r#"<div style="border:1px solid;margin:3px">before</div>"#,
            r#"<div>before <b style="display:inline-block;width:9px;height:9px;background:red"></b> on</div>"#,
            r#"<div style="text-align:right">before<div>a block</div> after</div>"#,
            r#"<div style="text-align:center">before<br>and after<br>and further down</div>"#,
        ] {
            stays(
                ".fl { float: left } .fr { float: right }",
                &format!("{float}{beside}"),
                &[
                    ("x", "12345"),
                    ("x", "two words"),
                    ("x", ".wide"),
                    ("x", "a longer text than those"),
                    ("x", "I"),
                ],
            );
        }
    }
}

/// A box in a line that's as tall as its style says sits on its last line of text, so new text that wraps moves it,
/// though the box is as big as it was.
#[test]
fn a_box_with_a_height_moves_in_its_line_as_its_text_wraps() {
    for size in ["height:60px", "min-height:60px", "height:60px;display:inline-flex"] {
        let html = format!(
            "<p>before <b id=b style='display:inline-block;width:60px;background:#fc8;{size}'>in</b> after</p><p>below</p>"
        );
        let mut doc = Document::from_html("height.html", &html);
        doc.update(viewport());
        let b = doc.element_by_id("b").unwrap();
        for text in ["two words", "in", "three words now", "two words"] {
            doc.set_text(b, text);
            doc.update(viewport());
            let live = doc.current().unwrap().clone();
            assert_eq!(live.display_list, doc.frame(viewport()).display_list, "{size}, {text}");
        }
    }
}

/// Text beside such a box, some boxes further out: every box stays where it was, and the text sits on another baseline.
#[test]
fn text_moves_beside_a_box_whose_last_line_does() {
    let html = "<div style='display:flex;height:60px'><div>one <b style='display:inline-block;height:100%;width:60px'>
        <span style='display:flex'><span>two <i style='display:inline-block;height:100%'>three <u id=u>in</u></i> on</span>
        </span></b> end</div></div>";
    let mut doc = Document::from_html("beside.html", html);
    doc.update(viewport());
    let u = doc.element_by_id("u").unwrap();
    for text in ["two words", "in", "two words"] {
        doc.set_text(u, text);
        doc.update(viewport());
        let live = doc.current().unwrap().clone();
        assert_eq!(live.display_list, doc.frame(viewport()).display_list, "{text}");
    }
}

/// Lines of nothing but a button, which draw nothing themselves until their block's text is underlined, shadowed,
/// marked or cut: each live frame draws what a fresh one does, over many alike.
#[test]
fn lines_of_only_a_button_draw_as_a_fresh_frame() {
    let card = |i: usize| format!(r#"<div class="card" id="c{i}"><p>{i}</p><button id="b{i}">Open</button></div>"#);
    let html = format!(
        r#"<html><head><style>
        body {{ margin: 8px; width: 300px; font-size: 16px; background: white; color: #222 }}
        p {{ margin: 0 }}
        .card {{ padding: 4px; width: 200px }}
        button {{ font-size: 12px }}
        .under {{ text-decoration: underline overline line-through #c00 }}
        .shadow {{ text-shadow: 2px 2px 3px #00c }}
        .marked {{ text-emphasis: dot #080 }}
        .cut {{ width: 20px; overflow: hidden; white-space: nowrap; text-overflow: ellipsis }}
        .right {{ text-align: right }}
        .clear {{ color: transparent }}
        .gone {{ visibility: hidden }}
        .big {{ font-size: 30px }}
        .far {{ text-indent: 40px }}
        .up {{ writing-mode: vertical-rl }}
        .faint {{ opacity: 0.5 }}
        </style></head><body>{}</body></html>"#,
        (0..6).map(card).collect::<String>()
    );
    let mut doc = Document::from_html("button-lines.html", &html);
    doc.update(viewport());
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let classes = [
        "under", "shadow", "marked", "cut", "right", "clear", "gone", "big", "far", "up", "faint",
    ];
    let set = |doc: &mut Document, id: &str, class: &str, on: bool| {
        let el = doc.element_by_id(id).unwrap();
        step(doc, |doc| {
            doc.set_class(el, class, on);
        });
    };
    for class in classes {
        for id in ["c1", "b2", "c2"] {
            set(&mut doc, id, class, true);
        }
        // Moved, and with another change on top.
        set(&mut doc, "c0", "big", true);
        set(&mut doc, "c1", "under", true);
        set(&mut doc, "c0", "big", false);
        for id in ["c1", "b2", "c2"] {
            set(&mut doc, id, class, false);
        }
        set(&mut doc, "c1", "under", false);
    }
}

/// An inline element that starts and stops being the containing block of what's positioned in its floats and inline
/// blocks, and whose padding, font and place in its line change under it.
#[test]
fn what_is_positioned_in_a_float_in_an_inline_element_draws_as_a_fresh_frame() {
    let html = r#"<html><head><style>
        body { margin: 8px; width: 300px; font-size: 16px; background: white; position: relative }
        .rel { position: relative }
        .pad { padding: 5px 8px 3px 11px }
        .tall { padding-top: 14px }
        .big { font-size: 24px }
        .up { vertical-align: 6px }
        .top { vertical-align: top }
        .ib { display: inline-block; width: 20px; height: 12px; background: #0a0 }
        .fl { float: left; width: 14px; height: 14px; background: #08a }
        i { position: absolute; right: 0; bottom: 0; width: 6px; height: 6px; background: #c00 }
        .far { left: 0; top: 0; right: auto; bottom: auto }
    </style></head><body>
        <p>before <span id="x">one <b class="fl"><i></i></b> two <b class="ib"><i id="i" class="far"></i></b> three</span> after,
        and on to a second line of it</p>
    </body></html>"#;
    let mut doc = Document::from_html("held.html", html);
    doc.update(viewport());
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let (x, i) = (doc.element_by_id("x").unwrap(), doc.element_by_id("i").unwrap());
    for on in [true, false] {
        for class in ["rel", "pad", "tall", "big", "up", "top"] {
            step(&mut doc, |doc| {
                doc.set_class(x, class, on);
            });
            step(&mut doc, |doc| {
                doc.set_class(i, "far", !on);
            });
        }
    }
    // Its padding alone, back and forth, while it holds them.
    step(&mut doc, |doc| {
        doc.set_class(x, "rel", true);
    });
    for class in ["pad", "tall", "up", "big"] {
        for on in [true, false] {
            step(&mut doc, |doc| {
                doc.set_class(x, class, on);
            });
        }
    }
}

/// A `br` that starts and stops clearing floats, in a block and in an inline element, and comes and goes.
#[test]
fn a_break_that_clears_floats_draws_as_a_fresh_frame() {
    let html = r#"<html><head><style>
        body { margin: 8px; width: 300px; font-size: 16px; background: white }
        i { float: left; width: 14px; height: 54px; background: #08a }
        .under { clear: left } .off { display: none } .big { font-size: 24px }
        u { background: #fd8 }
    </style></head><body>
        <div id="d"><i id="i"></i>one <br id="a">two <u id="u">three <i></i> four<br id="b">five</u> six</div>
        <p>after</p>
    </body></html>"#;
    let mut doc = Document::from_html("clears.html", html);
    doc.update(viewport());
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let [a, b, i, u, d] = ["a", "b", "i", "u", "d"].map(|id| doc.element_by_id(id).unwrap());
    let two = doc.tree().children(u).next().unwrap();
    for (node, name) in [
        (a, "under"),
        (b, "under"),
        (u, "big"),
        (i, "off"),
        (a, "off"),
        (b, "off"),
    ] {
        for on in [true, false, true] {
            step(&mut doc, |doc| _ = doc.set_class(node, name, on));
            step(&mut doc, |doc| {
                _ = doc.set_text(two, if on { "a longer three " } else { "3" })
            });
        }
    }
    for name in ["off", "under"] {
        for node in [a, b, i] {
            step(&mut doc, |doc| _ = doc.set_class(node, name, false));
        }
    }
    for value in ["left", "right", "all", "none"] {
        step(&mut doc, |doc| _ = doc.set_attr(a, "clear", Some(value)));
        step(&mut doc, |doc| _ = doc.set_attr(b, "clear", Some(value)));
    }
    step(&mut doc, |doc| _ = doc.set_attr(a, "clear", Some("all")));
    step(&mut doc, |doc| _ = doc.remove(a));
    step(&mut doc, |doc| _ = doc.remove(u));
    // `body`'s own colors, the background's with no `#`.
    let body = doc.tree().node(d).parent().unwrap();
    for (name, value) in [
        ("bgcolor", "ffff00"),
        ("text", "green"),
        ("bgcolor", "#fff"),
        ("text", "nothing"),
    ] {
        step(&mut doc, |doc| _ = doc.set_attr(body, name, Some(value)));
    }
    step(&mut doc, |doc| _ = doc.set_class(d, "big", true));
}

/// A list item's marker goes beside the floats its item's first line is beside, and outside its borders, as the floats,
/// the item's text and its borders change.
#[test]
fn a_marker_beside_a_float_draws_as_a_fresh_frame() {
    let html = r#"<html><head><style>
        body { margin: 8px; width: 300px; font-size: 16px; line-height: 20px; background: white }
        .f { float: left; width: 30px; height: 24px; background: #08a }
        .right { float: right } .off { display: none } .wide { width: 50px } .tall { height: 70px }
        .edge { border: 5px solid #c80; padding-left: 9px } .rtl { direction: rtl }
        li { margin-left: 20px }
    </style></head><body>
        <ul id="u" style="margin: 0; padding: 0"><div class="f" id="f"></div><li id="a"></li><li id="b">two</li>
            <li id="c"><div class="f" id="g"></div><p>three</p></li><li id="d"></li></ul>
    </body></html>"#;
    let mut doc = Document::from_html("markers.html", html);
    doc.update(viewport());
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let [u, f, g, a, b, c, d] = ["u", "f", "g", "a", "b", "c", "d"].map(|id| doc.element_by_id(id).unwrap());
    // Where the first letters of the markers are: past the float around the items, not past one of the item's own.
    let marks = |doc: &Document| -> Vec<f32> {
        let texts = &doc.current().unwrap().layout.texts;
        let marks = texts.iter().filter(|t| t.content.text.starts_with('•'));
        marks.map(|t| t.rect.right()).collect()
    };
    assert_eq!(marks(&doc), [38.0, 38.0, 28.0, 28.0]);
    // An item that floats itself, or that floats don't go into, has its own at its edge.
    step(&mut doc, |doc| _ = doc.set_class(a, "f", true));
    assert_eq!(marks(&doc)[0], 58.0);
    step(&mut doc, |doc| _ = doc.set_class(a, "f", false));
    for (node, name) in [
        (f, "wide"),
        (f, "tall"),
        (a, "edge"),
        (b, "edge"),
        (f, "right"),
        (u, "rtl"),
        (g, "off"),
        (f, "off"),
        (c, "edge"),
        (g, "tall"),
    ] {
        for on in [true, false, true] {
            step(&mut doc, |doc| _ = doc.set_class(node, name, on));
        }
    }
    for (node, name) in [
        (f, "off"),
        (u, "rtl"),
        (f, "right"),
        (g, "off"),
        (f, "wide"),
        (f, "tall"),
    ] {
        step(&mut doc, |doc| _ = doc.set_class(node, name, false));
    }
    step(&mut doc, |doc| _ = doc.set_class(d, "off", true));
}
