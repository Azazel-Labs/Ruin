//! Small properties that everyday style sheets have: `will-change`, `scrollbar-gutter`, `field-sizing`, the `grid`
//! shorthand, and `overflow` by the lines' direction.

use super::*;

const VP: Viewport = Viewport {
    width: 300.0,
    height: 200.0,
    auto_height: false,
};

fn open(html: &str) -> Document {
    let doc = Document::from_html("everyday.html", html);
    assert!(doc.diagnostics().is_empty(), "{html}: {:?}", doc.diagnostics());
    doc
}

/// Where `id` is, `[x, y, w, h]`, in the frame `doc` updates to, which a fresh one matches.
fn place(doc: &mut Document, id: &str) -> [f32; 4] {
    doc.update(VP);
    let frame = doc.current().unwrap().clone();
    let fresh = doc.frame(VP);
    assert_eq!(frame.display_list, fresh.display_list);
    let node = doc.element_by_id(id).unwrap();
    let r = frame.layout.box_of(node).unwrap().rect;
    assert_eq!(fresh.layout.box_of(node).unwrap().rect, r);
    [r.x, r.y, r.w, r.h]
}

/// Whether the green box behind `#w`'s own content is over its red background, which only a stacking context draws
/// first.
fn stacks(css: &str, holder: &str) -> bool {
    let mut doc = open(&format!(
        "<html><head><style>body {{ margin: 0; background: white }} #h {{ {holder} }}
         #w {{ width: 50px; height: 50px; background: #f00 }} #w.on {{ {css} }}
         #in {{ position: absolute; z-index: -1; left: 0; top: 0; width: 50px; height: 50px; background: #0f0 }}
         </style></head><body><div id='h'><div id='w'><div id='in'></div></div></div></body></html>"
    ));
    doc.update(VP);
    let w = doc.element_by_id("w").unwrap();
    doc.set_class(w, "on", true);
    doc.update(VP);
    let frame = doc.current().unwrap().clone();
    assert_eq!(frame.display_list, doc.frame(VP).display_list, "{css}");
    let image = doc.render(&frame, 1.0);
    image.pixels[4 * (20 * image.width as usize + 20) + 1] == 255
}

#[test]
fn will_change_makes_the_stacking_context_the_property_would() {
    for name in [
        "opacity",
        "transform",
        "translate",
        "filter",
        "backdrop-filter",
        "perspective",
        "clip-path",
        "mask-image",
        "mix-blend-mode",
        "isolation",
        "position",
        "scroll-position, Transform",
        "--mine, opacity",
    ] {
        assert!(stacks(&format!("will-change: {name}"), ""), "{name}");
    }
    for name in [
        "auto",
        "height",
        "scroll-position",
        "contents",
        "z-index",
        "nothing-known",
    ] {
        assert!(!stacks(&format!("will-change: {name}"), ""), "{name}");
    }
    // A `z-index` counts for a positioned box and for an item of a flex or grid container.
    let item = |d: &str| format!("display: {d} }} #h #in {{ position: relative");
    assert!(stacks("will-change: z-index; position: relative", ""));
    assert!(stacks("will-change: z-index", &item("flex")));
    assert!(stacks("will-change: z-index", &item("grid")));
}

#[test]
fn will_change_makes_the_containing_block_the_property_would() {
    let at = |css: &str, position: &str| {
        let mut doc = open(&format!(
            "<html><head><style>body {{ margin: 0 }} #w {{ margin: 30px; width: 50px; height: 50px }}
             #w.on {{ {css} }} #in {{ position: {position}; left: 5px; top: 0; width: 5px; height: 5px }}
             </style></head><body><div id='w'><div id='in'></div></div></body></html>"
        ));
        assert_eq!(place(&mut doc, "in")[0], 5.0);
        let w = doc.element_by_id("w").unwrap();
        doc.set_class(w, "on", true);
        place(&mut doc, "in")[0]
    };
    for css in [
        "will-change: transform",
        "will-change: filter",
        "will-change: perspective",
        "will-change: contain",
        // As the property itself does.
        "perspective: 100px",
        "transform-style: preserve-3d",
        "filter: blur(1px)",
    ] {
        assert_eq!(at(css, "absolute"), 35.0, "{css}");
        assert_eq!(at(css, "fixed"), 35.0, "{css}");
    }
    assert_eq!(at("will-change: position", "absolute"), 35.0);
    assert_eq!(at("will-change: position", "fixed"), 5.0);
    assert_eq!(at("will-change: opacity", "absolute"), 5.0);
}

#[test]
fn a_faded_box_that_comes_to_hold_fixed_ones_is_laid_out_again() {
    // It's a stacking context before and after, so that alone doesn't tell them apart.
    let mut doc = open(
        "<html><head><style>body { margin: 0 } #w { margin: 30px; opacity: 0.5 }
         #in { position: fixed; left: 5px; top: 0; width: 5px; height: 5px }</style></head>
         <body><div id='w'><div id='in'></div></div></body></html>",
    );
    assert_eq!(place(&mut doc, "in")[0], 5.0);
    let w = doc.element_by_id("w").unwrap();
    doc.set_attr(w, "style", Some("filter: blur(1px)"));
    assert_eq!(place(&mut doc, "in")[0], 35.0);
    doc.set_attr(w, "style", None);
    assert_eq!(place(&mut doc, "in")[0], 5.0);
}

#[test]
fn a_stable_gutter_keeps_room_for_a_bar_that_is_not_there() {
    for display in ["block", "flex", "grid"] {
        let inside = |css: &str| {
            let mut doc = open(&format!(
                "<html><head><style>body {{ margin: 0 }} #s {{ display: {display}; width: 100px; height: 50px }}
                 #s.on {{ {css} }} #in {{ flex: 1; height: 100% }}</style></head>
                 <body><div id='s'><div id='in'></div></div></body></html>"
            ));
            doc.set_scrollbar_width(15.0);
            place(&mut doc, "in");
            let s = doc.element_by_id("s").unwrap();
            doc.set_class(s, "on", true);
            let [x, y, w, h] = place(&mut doc, "in");
            assert_eq!((y, h), (0.0, 50.0), "{css}");
            (x, w)
        };
        assert_eq!(inside("overflow: auto"), (0.0, 100.0), "{display}");
        for overflow in ["auto", "hidden", "hidden scroll"] {
            let css = format!("overflow: {overflow}; scrollbar-gutter: ");
            assert_eq!(inside(&format!("{css}stable")), (0.0, 85.0), "{display}, {css}");
            assert_eq!(
                inside(&format!("{css}stable; direction: rtl")),
                (15.0, 85.0),
                "{display}"
            );
            for both in ["stable both-edges", "both-edges stable; direction: rtl"] {
                assert_eq!(inside(&format!("{css}{both}")), (15.0, 70.0), "{display}, {css}{both}");
            }
            let none = format!("{css}stable both-edges; scrollbar-width: none");
            assert_eq!(inside(&none), (0.0, 100.0), "{display}");
        }
        for overflow in ["visible", "clip"] {
            let css = format!("overflow: {overflow}; scrollbar-gutter: stable both-edges");
            assert_eq!(inside(&css), (0.0, 100.0), "{display}, {css}");
        }
    }
}

#[test]
fn a_gutter_is_beside_text_and_absolute_boxes_too() {
    let mut doc = open(
        "<html><head><style>body { margin: 0 }
         #s { position: relative; width: 100px; height: 50px; overflow: hidden; scrollbar-gutter: stable both-edges }
         #in { position: absolute; inset: 0 }
         #t { display: inline-block; overflow: hidden; scrollbar-gutter: stable both-edges }
         #plain { display: inline-block }</style></head>
         <body><div id='s'><div id='in'></div></div><div id='t'>Text</div><br><div id='plain'>Text</div></body></html>",
    );
    doc.set_scrollbar_width(15.0);
    assert_eq!(place(&mut doc, "in"), [15.0, 0.0, 70.0, 50.0]);
    let (wide, plain) = (place(&mut doc, "t")[2], place(&mut doc, "plain")[2]);
    assert!((wide - plain - 30.0).abs() < 0.01, "{wide} {plain}");
    // Bars over the content take no room.
    doc.set_scrollbar_width(0.0);
    assert_eq!(place(&mut doc, "in"), [0.0, 0.0, 100.0, 50.0]);
}

#[test]
fn a_field_can_be_as_big_as_its_text() {
    let mut doc = open(
        "<html><head><style>input, textarea { display: block; border: 0; padding: 0 }
         .fit { field-sizing: content } #wide { max-width: 60px }</style></head><body>
         <input id='i' class='fit' value='abc'><input id='long' class='fit' value='abcabc'>
         <input id='hint' class='fit' placeholder='abcabc'><input id='r' type='range' class='fit'>
         <input id='fixed' value='abc'><input id='given' class='fit' value='abc' style='width: 90px'>
         <textarea id='t' class='fit'>one</textarea><textarea id='t3' class='fit'>one\ntwo\nthree</textarea>
         <textarea id='two'>one\ntwo\nthree</textarea>
         <textarea id='wide' class='fit'>one two three four five six</textarea></body></html>",
    );
    let size = |doc: &mut Document, id: &str| {
        let [_, _, w, h] = place(doc, id);
        (w, h)
    };
    let short = size(&mut doc, "i").0;
    assert!(short > 10.0 && short < 60.0, "{short}");
    assert!((size(&mut doc, "long").0 - 2.0 * short).abs() < 1.0);
    assert_eq!(size(&mut doc, "hint").0, size(&mut doc, "long").0);
    assert_eq!(size(&mut doc, "r").0, 129.0);
    assert_eq!(size(&mut doc, "fixed").0, 150.0);
    assert_eq!(size(&mut doc, "given").0, 90.0);
    let row = size(&mut doc, "t").1;
    assert!((size(&mut doc, "t3").1 - 3.0 * row).abs() < 0.1);
    let (w, h) = size(&mut doc, "two");
    assert!(w == 180.0 && (h - 2.0 * row).abs() < 0.1, "{w} {h}");
    let (w, h) = size(&mut doc, "wide");
    assert!(w <= 60.0 && h > 2.0 * row, "{w} {h}");
    // It grows and shrinks as its text does, and as the property comes and goes.
    let i = doc.element_by_id("i").unwrap();
    doc.set_value(i, "abcabc");
    assert!((size(&mut doc, "i").0 - 2.0 * short).abs() < 1.0);
    doc.set_class(i, "fit", false);
    assert_eq!(size(&mut doc, "i").0, 150.0);
    doc.set_class(i, "fit", true);
    doc.set_value(i, "abc");
    assert!((size(&mut doc, "i").0 - short).abs() < 0.1);
    let t = doc.element_by_id("t").unwrap();
    doc.set_value(t, "one\ntwo");
    assert!((size(&mut doc, "t").1 - 2.0 * row).abs() < 0.1);
}

#[test]
fn the_grid_shorthand_lays_out_as_its_parts_do() {
    let cells = |css: &str| {
        let mut doc = open(&format!(
            "<html><head><style>body {{ margin: 0 }} #g {{ display: grid; width: 90px; grid-auto-flow: column;
             grid-auto-rows: 70px; {css} }}</style></head><body><div id='g'>
             <div id='a'></div><div id='b'></div><div id='c'></div></div></body></html>"
        ));
        ["a", "b", "c"].map(|id| place(&mut doc, id))
    };
    assert_eq!(
        cells("grid: auto-flow 20px / 1fr 2fr"),
        [[0.0, 0.0, 30.0, 20.0], [30.0, 0.0, 60.0, 20.0], [0.0, 20.0, 30.0, 20.0]]
    );
    assert_eq!(
        cells("grid: 10px 20px / auto-flow 40px"),
        [[0.0, 0.0, 40.0, 10.0], [0.0, 10.0, 40.0, 20.0], [40.0, 0.0, 40.0, 10.0]]
    );
    // It puts back what it doesn't say: here the flow, and how high the rows it adds are.
    assert_eq!(
        cells("grid: 10px / 30px 30px"),
        [[0.0, 0.0, 30.0, 10.0], [30.0, 0.0, 30.0, 10.0], [0.0, 10.0, 30.0, 0.0]]
    );
}

#[test]
fn an_empty_grid_has_the_room_of_its_tracks() {
    let mut doc = open(
        "<html><head><style>body { margin: 0 } #g { display: inline-grid; padding: 5px }
         #g.on { grid: 50px 20px / 30px 40px; gap: 10px } #b { display: grid; grid-template-rows: 25px }
         #i { width: 5px; height: 100px }</style></head><body><div id='g' class='on'></div><div id='b'></div></body></html>",
    );
    assert_eq!(place(&mut doc, "g")[2..], [90.0, 90.0]);
    assert_eq!(place(&mut doc, "b")[2..], [300.0, 25.0]);
    let g = doc.element_by_id("g").unwrap();
    doc.set_class(g, "on", false);
    assert_eq!(place(&mut doc, "g")[2..], [10.0, 10.0]);
    doc.set_class(g, "on", true);
    assert_eq!(place(&mut doc, "g")[2..], [90.0, 90.0]);
    let i = doc.insert_html(g, None, "<div id='i'></div>").unwrap()[0];
    assert_eq!(place(&mut doc, "g")[2..], [90.0, 90.0]);
    doc.set_attr(i, "style", Some("grid-row: 3"));
    assert_eq!(place(&mut doc, "g")[2..], [90.0, 200.0]);
    doc.remove(i).unwrap();
    assert_eq!(place(&mut doc, "g")[2..], [90.0, 90.0]);
}

#[test]
fn text_sits_on_the_bottom_edge_of_a_block_that_clips_in_an_inline_block() {
    let mut doc = open(
        "<html><head><style>body { margin: 0 } #o { display: inline-block; padding-bottom: 20px }
         #c { width: 30px; height: 30px; margin-bottom: 10px } #c.on { overflow: hidden }
         #x { display: inline-block; width: 5px; height: 5px }</style></head>
         <body><div id='o'><div id='c'>X</div></div><span id='x'></span></body></html>",
    );
    let c = doc.element_by_id("c").unwrap();
    let above = place(&mut doc, "x")[1];
    doc.set_class(c, "on", true);
    let [_, y, _, h] = place(&mut doc, "x");
    assert_eq!(y + h, 40.0);
    doc.set_class(c, "on", false);
    assert_eq!(place(&mut doc, "x")[1], above);
    assert!(above + h < 30.0, "{above}");
}

#[test]
fn a_text_area_is_as_tall_as_its_rows() {
    let mut doc = open(
        "<html><head><style>body { margin: 0 } textarea { line-height: 20px; padding: 2px 5px; border: 1px solid }
         #b { box-sizing: border-box } #h { height: 30px } #f { field-sizing: content }</style></head><body>
         <textarea id='a' rows='3'></textarea><textarea id='b' rows='3'></textarea><textarea id='h' rows='3'></textarea>
         <textarea id='f' rows='3'>One</textarea><textarea id='n' rows='0'></textarea></body></html>",
    );
    let tall = |doc: &mut Document, name: &str| place(doc, name)[3];
    assert_eq!(tall(&mut doc, "a"), 66.0);
    assert_eq!(tall(&mut doc, "b"), 66.0);
    assert_eq!(tall(&mut doc, "h"), 36.0);
    assert_eq!(tall(&mut doc, "f"), 26.0);
    let two = tall(&mut doc, "n");
    let a = doc.element_by_id("a").unwrap();
    doc.set_attr(a, "rows", Some("5"));
    assert_eq!(tall(&mut doc, "a"), 106.0);
    doc.set_attr(a, "rows", None);
    assert_eq!(tall(&mut doc, "a"), two);
}
