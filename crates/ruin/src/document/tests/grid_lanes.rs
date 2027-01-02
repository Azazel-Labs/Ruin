//! `display: grid-lanes` on a live page, as its cards come, go and grow.

use super::*;

const PAGE: &str = r#"<style>
    body { margin: 0; font: 20px/30px sans-serif }
    #m { display: grid-lanes; grid-template-columns: repeat(3, 1fr); gap: 10px; width: 320px;
      column-rule: 2px solid #00f; row-rule: 2px solid #f00 }
    #m > div { background: #ccc } .wide { grid-column: span 2 }
    .rows { grid-template: repeat(2, 60px) / none !important } .dense { grid-auto-flow: dense }
    .back { grid-lanes-direction: fill-reverse track-reverse; grid-lanes-pack: dense }
</style><body><div id="m"><div id="a">a</div><div id="b" style="height: 80px"></div><div id="c">c</div><div
  id="d">d</div><div id="e" style="height: 50px"></div></div><p id="after">on</p></body>"#;

fn rect(doc: &Document, name: &str) -> Rect {
    let node = doc.element_by_id(name).expect("an element of that id");
    doc.current().unwrap().layout.box_of(node).expect("a box").rect
}

/// Each change leaves the page, its lines too, as a fresh one of the same content is.
#[test]
fn cards_move_as_others_grow_come_and_go() {
    for class in ["", "rows", "dense", "back", "rows back"] {
        let mut doc = Document::from_html("lanes.html", PAGE);
        let of = |doc: &Document, id: &str| doc.element_by_id(id).unwrap();
        let (m, a, b, c, d) = (
            of(&doc, "m"),
            of(&doc, "a"),
            of(&doc, "b"),
            of(&doc, "c"),
            of(&doc, "d"),
        );
        step(&mut doc, |doc| _ = doc.set_attr(m, "class", Some(class)));
        assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
        step(&mut doc, |doc| {
            _ = doc.set_text(a, "some words that need more lines than one")
        });
        step(&mut doc, |doc| _ = doc.set_attr(b, "style", Some("height: 20px")));
        step(&mut doc, |doc| _ = doc.set_attr(c, "class", Some("wide")));
        step(&mut doc, |doc| _ = doc.set_attr(d, "style", Some("display: none")));
        step(&mut doc, |doc| {
            _ = doc.set_attr(d, "style", Some("order: -1; align-self: end; justify-self: end"))
        });
        step(&mut doc, |doc| {
            _ = doc.set_attr(m, "style", Some("fit-tolerance: infinite"))
        });
        step(&mut doc, |doc| {
            _ = doc.set_attr(m, "style", Some("fit-tolerance: 0px; width: 200px"))
        });
        step(&mut doc, |doc| {
            _ = doc.set_attr(m, "style", Some("grid-template-columns: repeat(auto-fill, auto)"))
        });
        step(&mut doc, |doc| {
            _ = doc.set_attr(m, "style", Some("grid-lanes-direction: column fill-reverse"))
        });
        step(&mut doc, |doc| _ = doc.set_attr(m, "style", Some("display: grid")));
        step(&mut doc, |doc| {
            _ = doc.set_attr(m, "style", Some("display: inline-grid-lanes"))
        });
        step(&mut doc, |doc| _ = doc.set_text(a, "a"));
    }
}

/// A card that grows takes the next to another column.
#[test]
fn the_next_card_goes_where_there_is_room() {
    let mut doc = Document::from_html("lanes.html", PAGE);
    let a = doc.element_by_id("a").unwrap();
    step(&mut doc, |_| {});
    assert_eq!((rect(&doc, "d").x, rect(&doc, "d").y), (0.0, 40.0));
    step(&mut doc, |d| _ = d.set_attr(a, "style", Some("height: 100px")));
    assert_eq!((rect(&doc, "d").x, rect(&doc, "d").y), (220.0, 40.0));
}
