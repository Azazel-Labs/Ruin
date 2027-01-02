//! The order overlapping boxes are drawn in, as boxes gain and lose a `z-index` of 0 and what's between them changes:
//! each update draws what a fresh frame does, and the box on top is the one a pointer finds.
use super::*;

const PAGE: &str = r#"<html><head><style>
    body { margin: 0 }
    .b { position: relative; width: 100px; height: 100px; margin-bottom: -100px }
    #a { background: #a00 } #late { background: #00a } #abs { position: absolute; left: 0; top: 0 }
    .zero { z-index: 0 } .one { z-index: 1 } .big { height: 120px; border: 1px solid #0a0 } .seen { background: #0aa }
    #late.flat { position: static }
</style></head><body>
    <div id="abs" class="b"></div>
    <div id="card"><div id="a" class="b"></div><div id="z" class="b"></div><div id="after" class="b"></div></div>
    <div id="late" class="b"></div>
</body></html>"#;

#[test]
fn boxes_with_a_z_index_of_0_are_drawn_in_tree_order_as_the_page_changes() {
    let mut doc = Document::from_html("order.html", PAGE);
    doc.update(viewport());
    let [abs, z, after, late] = ["abs", "z", "after", "late"].map(|id| doc.element_by_id(id).unwrap());
    let top = |doc: &Document| doc.hit_test(50.0, 50.0);
    // The absolute box is the page's, drawn before those of its body that come after it. So are the card's, as the boxes
    // are pulled over one another.
    assert_eq!(top(&doc), Some(late));
    step(&mut doc, |d| _ = d.set_class(late, "flat", true));
    assert_eq!(top(&doc), Some(after));
    // One of 0 changes nothing there.
    step(&mut doc, |d| _ = d.set_class(z, "zero", true));
    assert_eq!(top(&doc), Some(after));
    step(&mut doc, |d| _ = d.set_class(z, "zero", false));
    step(&mut doc, |d| _ = d.set_class(late, "flat", false));
    step(&mut doc, |d| _ = d.set_class(z, "zero", true));
    assert_eq!(top(&doc), Some(late));
    step(&mut doc, |d| _ = d.set_class(late, "zero", true));
    assert_eq!(top(&doc), Some(late));
    // Under it, those after the first with one, which went up with it.
    for (node, class) in [(after, "seen"), (z, "seen"), (z, "big"), (after, "big"), (abs, "seen")] {
        for on in [true, false, true] {
            step(&mut doc, |d| _ = d.set_class(node, class, on));
            assert_eq!(top(&doc), Some(late), "{class} {on}");
        }
    }
    step(&mut doc, |d| d.remove(late).unwrap());
    assert_eq!(top(&doc), Some(after));
    // A box with a higher one is over those that come after it, absolute or not.
    step(&mut doc, |d| _ = d.set_class(abs, "one", true));
    assert_eq!(top(&doc), Some(abs));
    step(&mut doc, |d| _ = d.set_class(z, "one", true));
    assert_eq!(top(&doc), Some(z));
    step(&mut doc, |d| _ = d.set_class(z, "zero", false));
    step(&mut doc, |d| _ = d.set_class(z, "one", false));
    assert_eq!(top(&doc), Some(abs));
}

/// A light behind a glass bar, both in a `body` that hides its overflow, as in `examples/music.html`: the light is
/// placed against the page, and the bar is drawn over it as either changes, moves, comes and goes.
#[test]
fn boxes_after_one_placed_against_the_page_are_drawn_over_it_as_the_page_changes() {
    let page = r#"<html><head><style>
        body { margin: 0; height: 200px } .held { position: relative }
        .hide { overflow: hidden } .scroll { overflow: auto }
        main, .b, #glow { width: 100px; height: 100px; margin-bottom: -100px } .b { position: relative }
        #glow { position: absolute; left: 0; top: 0; background: #a00; translate: 0 0 }
        #first { background: #0a0 } #bar { background: #00a8 } #last { background: #aa0 }
        .static { position: static !important } .fixed { position: fixed !important }
        .one { z-index: 1 } .big { height: 120px } .seen { background: #0aa !important }
        .gone { display: none } .moved { left: 10px !important; translate: 5px 0 !important }
    </style></head><body class="hide">
        <main></main><div id="first" class="b"></div><div id="glow"></div><div id="bar" class="b"><i>bar</i></div>
        <div id="last" class="b gone"></div>
    </body></html>"#;
    let mut doc = Document::from_html("glow.html", page);
    doc.update(viewport());
    let body = doc.body().unwrap();
    let [first, glow, bar, last] = ["first", "glow", "bar", "last"].map(|id| doc.element_by_id(id).unwrap());
    let top = |doc: &Document| doc.hit_test(50.0, 80.0);
    assert_eq!(top(&doc), Some(bar));
    // What's changed, and the box on top with that class.
    let changes = [
        (glow, "moved", bar),
        (glow, "seen", bar),
        (glow, "fixed", bar),
        (glow, "static", bar),
        (glow, "gone", bar),
        (glow, "one", glow),
        (bar, "seen", bar),
        (bar, "big", bar),
        (bar, "static", glow),
        (bar, "gone", glow),
        (first, "big", bar),
        (first, "one", first),
        (body, "held", bar),
        (body, "hide", bar),
        // One that scrolls keeps its boxes.
        (body, "scroll", glow),
    ];
    for (node, class, on_top) in changes {
        let had = class == "hide";
        for on in [!had, had, !had, had] {
            step(&mut doc, |d| _ = d.set_class(node, class, on));
            assert_eq!(top(&doc), Some(if on { on_top } else { bar }), "{class} {on}");
        }
    }
    step(&mut doc, |d| _ = d.set_class(last, "gone", false));
    assert_eq!(top(&doc), Some(last));
    step(&mut doc, |d| d.remove(last).unwrap());
    // Without the light the bar is `body`'s again, and goes back up with the next one.
    step(&mut doc, |d| d.remove(glow).unwrap());
    assert_eq!(top(&doc), Some(bar));
    for (before, over) in [(None, true), (Some(bar), false)] {
        step(&mut doc, |d| {
            _ = d.insert_html(body, before, r#"<div id="glow"></div>"#).unwrap()
        });
        let glow = doc.element_by_id("glow").unwrap();
        assert_eq!(top(&doc), Some(if over { glow } else { bar }));
        step(&mut doc, |d| d.remove(glow).unwrap());
    }
}

/// A block pulled up past all that's over it in its own box is under the text of the block before that box.
#[test]
fn a_block_pulled_out_of_its_box_does_not_cover_the_text_before_it() {
    let html = "<html><head><style>div > div { height: 20px; background: blue } div > div + div { margin-top: -40px }</style>\
        </head><body><p style='margin: 0'>Text</p><div><div></div><div></div></div></body></html>";
    let mut doc = Document::from_html("pulled.html", html);
    step(&mut doc, |_| {});
    let cmds = &doc.current().unwrap().display_list.cmds;
    let last = |f: fn(&Cmd) -> bool| cmds.iter().rposition(f).unwrap();
    assert!(last(|c| matches!(c, Cmd::Glyphs { .. })) > last(|c| matches!(c, Cmd::Fill { .. })));
}

/// An item of a grid or a flex row is drawn whole, with the floats in it: the next one, over it, covers them.
#[test]
fn an_item_covers_the_floats_in_the_one_before() {
    for around in ["display: grid", "display: flex"] {
        let html = format!(
            "<html><head><style>b {{ float: left; width: 20px; height: 20px; background: red }}
             .in {{ width: 40px; height: 20px }} #over {{ background: blue; grid-area: 1 / 1; margin-left: -40px }}
             </style></head><body><div style='{around}'><div class='in' style='grid-area: 1 / 1'><b></b></div>\
             <div class='in' id='over'></div></div></body></html>"
        );
        let mut doc = Document::from_html("items.html", &html);
        step(&mut doc, |_| {});
        let cmds = &doc.current().unwrap().display_list.cmds;
        let last = cmds.iter().rev().find_map(|c| match c {
            Cmd::Fill { shape, .. } => Some(shape.rect.w),
            _ => None,
        });
        assert_eq!(last, Some(40.0), "{around}");
    }
}

/// In vertical text the sides that blocks are pulled by are others than on the page: one that's pulled on its left there
/// comes, changes and goes.
#[test]
fn a_block_pulled_sideways_in_vertical_text_comes_and_goes() {
    for mode in ["vertical-rl", "vertical-lr", "sideways-lr", "horizontal-tb"] {
        for side in ["left", "right", "top", "bottom"] {
            let mut doc = Document::from_html(
                "pulled.html",
                &format!(
                    "<style>.red {{ color: #cc0000 }} .far {{ margin-{side}: -9px }} p {{ background: #ddeeff }}</style>
                     <div id='d' style='writing-mode: {mode}'><p>one</p><p id='p' style='margin-{side}: -4px'>text</p></div>"
                ),
            );
            step(&mut doc, |_| {});
            let [d, p] = ["d", "p"].map(|id| doc.element_by_id(id).unwrap());
            for class in ["red", "far"] {
                step(&mut doc, |d| _ = d.set_class(p, class, true));
                step(&mut doc, |d| _ = d.set_class(p, class, false));
            }
            step(&mut doc, |d| d.remove(p).unwrap());
            step(&mut doc, |doc| _ = doc.insert_html(d, None, "<p>two</p>").unwrap());
        }
    }
}
