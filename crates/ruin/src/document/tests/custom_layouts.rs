//! Custom layouts (`display: -ruin-layout(<name>)`): the radial layout places items where its inputs say, changes to
//! those inputs draw as a fresh frame does, and a layout that isn't defined is a warning.

use super::*;
use crate::layout::custom::{CustomLayout, Extent, Items, Radial, Room};

const PAGE: &str = r#"<html><head><style>
    body { margin: 0 }
    #w { display: -ruin-layout(radial); --radial-radius: 100px; width: 300px; height: 300px }
    #w > p { margin: 0; width: 20px; height: 20px; background: #08f }
    .far #w { --radial-radius: 120px }
    .turned #w { --radial-start: 45 }
    .spread #w { --radial-spread: 30 }
    .nudge #b { --radial-turn: 10 }
    .pad #w { padding: 10px }
    .gone #c { display: none }
    .plain #w { display: flow-root }
</style></head><body>
    <div id="w"><p id="a"></p><p id="b"></p><p id="c"></p><p id="d"></p></div>
</body></html>"#;

fn radial(page: &str) -> Document {
    let mut doc = Document::from_html("radial.html", page);
    doc.define_layout("radial", Radial);
    doc
}

/// Where element `id`'s box is, relative to `#w`'s (which has no padding or border), and its size.
fn place(doc: &Document, id: &str) -> (f32, f32, f32, f32) {
    let layout = &doc.current().unwrap().layout;
    let w = layout.box_of(doc.element_by_id("w").unwrap()).unwrap().rect;
    let r = layout.box_of(doc.element_by_id(id).unwrap()).unwrap().rect;
    (r.x - w.x, r.y - w.y, r.w, r.h)
}

fn near(a: (f32, f32), b: (f32, f32)) -> bool {
    (a.0 - b.0).abs() < 0.01 && (a.1 - b.1).abs() < 0.01
}

#[test]
fn radial_sets_items_around_a_circle_from_the_top_clockwise() {
    let mut doc = radial(PAGE);
    doc.update(viewport());
    let d = &doc.current().unwrap().diagnostics;
    assert!(d.is_empty(), "{d:?}");
    // Centered in the 300px box, 100px out: up, right, down, left, each item centered on its spot.
    for (id, spot) in [
        ("a", (150.0, 50.0)),
        ("b", (250.0, 150.0)),
        ("c", (150.0, 250.0)),
        ("d", (50.0, 150.0)),
    ] {
        let (x, y, w, h) = place(&doc, id);
        assert_eq!((w, h), (20.0, 20.0), "{id}");
        assert!(
            near((x + 10.0, y + 10.0), spot),
            "{id} at {:?}, not {spot:?}",
            (x + 10.0, y + 10.0)
        );
    }
    // An item's own turn moves only it on, by degrees.
    let body = doc.tree().node(doc.element_by_id("w").unwrap()).parent().unwrap();
    assert!(doc.set_class(body, "nudge", true).changed());
    doc.update(viewport());
    let (x, y, ..) = place(&doc, "b");
    let a = 100f32.to_radians();
    assert!(near(
        (x + 10.0, y + 10.0),
        (150.0 + 100.0 * a.sin(), 150.0 - 100.0 * a.cos())
    ));
    let (x, y, ..) = place(&doc, "a");
    assert!(near((x, y), (140.0, 40.0)), "{:?}", (x, y));
}

#[test]
fn radial_with_no_size_of_its_own_is_as_big_as_its_circle() {
    let page = PAGE.replace("width: 300px; height: 300px", "width: fit-content");
    let mut doc = radial(&page);
    doc.update(viewport());
    let w = doc
        .current()
        .unwrap()
        .layout
        .box_of(doc.element_by_id("w").unwrap())
        .unwrap()
        .rect;
    // 100px out, and half an item past that, both ways.
    assert_eq!((w.w, w.h), (220.0, 220.0));
    let (x, y, ..) = place(&doc, "a");
    assert!(near((x, y), (100.0, 0.0)), "{:?}", (x, y));
}

#[test]
fn custom_layout_changes_draw_as_a_fresh_frame_does() {
    let mut doc = radial(PAGE);
    doc.update(viewport());
    let body = doc.tree().node(doc.element_by_id("w").unwrap()).parent().unwrap();
    for name in ["far", "turned", "spread", "nudge", "pad", "gone", "plain"] {
        step(&mut doc, |d| assert!(d.set_class(body, name, true).changed()));
        step(&mut doc, |d| assert!(d.set_class(body, name, false).changed()));
    }
    // An item added, and one taken away.
    let w = doc.element_by_id("w").unwrap();
    let a = doc.element_by_id("a").unwrap();
    step(&mut doc, |d| _ = d.set_attr(a, "style", Some("width: 40px")));
    step(&mut doc, |d| _ = d.set_attr(a, "style", None));
    step(&mut doc, |d| _ = d.set_attr(w, "style", Some("--radial-radius: 2em")));
    // Defined again, and taken away: the page is laid out anew each time.
    step(&mut doc, |d| assert!(d.remove_layout("radial")));
    step(&mut doc, |d| d.define_layout("radial", Radial));
}

#[test]
fn a_layout_that_isnt_defined_is_a_warning_and_lays_out_as_flow_root() {
    let mut doc = Document::from_html("radial.html", PAGE);
    doc.update(viewport());
    let d = doc.current().unwrap().diagnostics.clone();
    assert_eq!(d.len(), 1, "{d:?}");
    assert_eq!(d[0].code, "undefined-layout");
    assert!(d[0].message.contains("layout(radial)"), "{}", d[0].message);
    // As a flow root: one item under another.
    assert_eq!(place(&doc, "b").1, 20.0);
    // Defined, it goes away.
    doc.define_layout("radial", Radial);
    doc.update(viewport());
    let d = &doc.current().unwrap().diagnostics;
    assert!(d.is_empty(), "{d:?}");
}

/// A layout of the test's own: items in a row, each `--row-gap` after the last, each `--row-drop` lower.
struct Row;

impl CustomLayout for Row {
    fn params(&self) -> Vec<crate::fx::effect::Param> {
        vec![crate::fx::effect::Param::length("gap", 0.0)]
    }
    fn item_params(&self) -> Vec<crate::fx::effect::Param> {
        vec![crate::fx::effect::Param::length("drop", 0.0)]
    }
    fn layout(&self, items: &mut Items<'_>, room: Room) -> Extent {
        let gap = items.inputs().number("gap");
        let (mut x, mut height) = (0.0f32, 0.0f32);
        for i in 0..items.len() {
            let drop = items.item(i).number("drop");
            let size = items.measure(i, None);
            items.place(i, x, drop, None);
            x += size.width + gap;
            height = height.max(drop + size.height);
        }
        Extent {
            width: room.width.unwrap_or((x - gap).max(0.0)),
            height,
        }
    }
}

#[test]
fn an_apps_layout_reads_its_inputs_and_its_items_text_is_laid_out() {
    let page = r#"<html><head><style>
        body { margin: 0; font-size: 16px; line-height: 20px }
        #r { display: -ruin-layout(row); --row-gap: 8px; width: fit-content }
        #r > span { display: block; width: 30px; height: 10px }
        #s { --row-drop: 5px }
    </style></head><body><div id="r"><span id="f"></span><span id="s"></span>text</div></body></html>"#;
    let mut doc = Document::from_html("row.html", page);
    doc.define_layout("row", Row);
    doc.update(viewport());
    let d = &doc.current().unwrap().diagnostics;
    assert!(d.is_empty(), "{d:?}");
    let layout = &doc.current().unwrap().layout;
    let r = layout.box_of(doc.element_by_id("r").unwrap()).unwrap().rect;
    let s = layout.box_of(doc.element_by_id("s").unwrap()).unwrap().rect;
    assert_eq!((s.x - r.x, s.y - r.y), (38.0, 5.0));
    // The text is an item too, after the two, as wide as its words.
    assert!(r.w > 76.0 && r.h == 20.0, "{r:?}");
    let body = doc.tree().node(doc.element_by_id("r").unwrap()).parent().unwrap();
    step(&mut doc, |d| assert!(d.set_class(body, "x", true).changed()));
    let s = doc.element_by_id("s").unwrap();
    step(&mut doc, |d| _ = d.set_attr(s, "style", Some("--row-drop: 15px")));
}

#[test]
fn a_positioned_child_isnt_an_item_and_is_placed_as_in_a_block() {
    let page = PAGE.replace(
        r#"<p id="d"></p>"#,
        r#"<p id="d"></p><span id="l" style="position: absolute; inset: 0; margin: auto; width: 40px; height: 20px"></span>"#,
    )
    .replace("width: 300px; height: 300px", "width: 300px; height: 300px; position: relative");
    let mut doc = radial(&page);
    doc.update(viewport());
    let d = &doc.current().unwrap().diagnostics;
    assert!(d.is_empty(), "{d:?}");
    // Still four items around the circle, and the label in the middle.
    let (x, y, ..) = place(&doc, "b");
    assert!(near((x, y), (240.0, 140.0)), "{:?}", (x, y));
    let (x, y, w, h) = place(&doc, "l");
    assert_eq!((x, y, w, h), (130.0, 140.0, 40.0, 20.0));
    let body = doc.tree().node(doc.element_by_id("w").unwrap()).parent().unwrap();
    step(&mut doc, |d| assert!(d.set_class(body, "far", true).changed()));
}

/// What `-ruin-layout()` was called before it followed the CSS Layout API with a prefix.
#[test]
fn the_old_name_still_works() {
    let laid = |css: &str| {
        let html = format!(
            "<div id=r style='display:{css};--radial-radius:60px;width:160px;height:160px'><p>A</p><p>B</p></div>"
        );
        let mut doc = Document::from_html("old", &html);
        doc.define_layout("radial", Radial);
        doc.update(viewport());
        let r = doc.element_by_id("r").unwrap();
        doc.tree().children(r).map(|c| doc.element_rect(c)).collect::<Vec<_>>()
    };
    let new = laid("-ruin-layout(radial)");
    assert_eq!(new, laid("layout(radial)"));
    assert_ne!(new, laid("block"));
}
