use super::*;

const PAGE: &str = r#"<style>
    .card { width: 100px; height: 10px; background: #111 }
    .card:has(.x) { background: #f00 }
    .card:has(> img) h2 { width: 40px }
    .card:has(:hover) { width: 120px }
    .card:has(+ .mark) { height: 14px }
    .card:has(input:checked) + .after { background: #00f }
    section:has([data-on]) { height: 20px }
    .list:has(> :nth-child(4)) { background: #ff0 }
    .card:has(:is(.dark .y)) { width: 90px }
    h2 { width: 10px; height: 2px; background: #333 }
    .after, .mark, section { width: 10px; height: 3px; background: #999 }
    span, b, img, input { display: block; width: 4px; height: 4px }
</style>
<div class="list" id="l">
  <div class="card" id="a"><span id="sa"></span><h2 id="ha"></h2></div>
  <div class="after" id="f"></div>
  <section id="sec"><p id="deep"><b id="b"></b></p></section>
</div>"#;

/// `:has()` restyles its anchor, and what its selector styles from there, when what it finds changes: a class,
/// an attribute, a state or a checked box below it, an element added, moved or removed, or a sibling after it.
/// Each update matches a fresh frame.
#[test]
fn has_restyles_its_anchor_when_what_it_finds_changes() {
    let mut doc = Document::from_html("has.html", PAGE);
    let id = |doc: &Document, s: &str| doc.element_by_id(s).unwrap();
    let (l, a, sa, ha, f, sec, b) = (
        id(&doc, "l"),
        id(&doc, "a"),
        id(&doc, "sa"),
        id(&doc, "ha"),
        id(&doc, "f"),
        id(&doc, "sec"),
        id(&doc, "b"),
    );
    step(&mut doc, |_| {});
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let w = |doc: &Document, n| doc.element_rect(n).unwrap().w;
    let h = |doc: &Document, n| doc.element_rect(n).unwrap().h;

    // A class below the anchor.
    step(&mut doc, |d| _ = d.set_class(sa, "x", true));
    step(&mut doc, |d| _ = d.set_class(sa, "x", false));

    // A child added and removed, restyling the anchor's descendants.
    assert_eq!(w(&doc, ha), 10.0);
    let mut img = None;
    step(&mut doc, |d| {
        img = Some(d.create_element(a, Some(sa), "img", &[]).unwrap())
    });
    assert_eq!(w(&doc, ha), 40.0);
    step(&mut doc, |d| d.remove(img.unwrap()).unwrap());
    assert_eq!(w(&doc, ha), 10.0);

    // A state below the anchor.
    step(&mut doc, |d| d.set_hovered(User::FIRST, Some(sa)));
    assert_eq!(w(&doc, a), 120.0);
    step(&mut doc, |d| d.set_hovered(User::FIRST, None));
    assert_eq!(w(&doc, a), 100.0);

    // A sibling after the anchor.
    let mut mark = None;
    step(&mut doc, |d| {
        mark = Some(d.create_element(l, Some(f), "div", &[("class", "mark")]).unwrap())
    });
    assert_eq!(h(&doc, a), 14.0);
    step(&mut doc, |d| _ = d.set_class(mark.unwrap(), "mark", false));
    assert_eq!(h(&doc, a), 10.0);
    step(&mut doc, |d| _ = d.set_class(mark.unwrap(), "mark", true));
    assert_eq!(h(&doc, a), 14.0);
    step(&mut doc, |d| d.remove(mark.unwrap()).unwrap());
    assert_eq!(h(&doc, a), 10.0);

    // A checked box restyling the anchor's sibling.
    let mut input = None;
    step(&mut doc, |d| {
        input = Some(d.create_element(a, None, "input", &[("type", "checkbox")]).unwrap())
    });
    step(&mut doc, |d| _ = d.set_checked(input.unwrap(), true));
    step(&mut doc, |d| _ = d.set_checked(input.unwrap(), false));

    // An attribute deep below the anchor.
    assert_eq!(h(&doc, sec), 3.0);
    step(&mut doc, |d| _ = d.set_attr(b, "data-on", Some("")));
    assert_eq!(h(&doc, sec), 20.0);
    step(&mut doc, |d| _ = d.set_attr(b, "data-on", None));
    assert_eq!(h(&doc, sec), 3.0);

    // A class above the anchor, read by an argument's `:is()`.
    step(&mut doc, |d| _ = d.set_class(sa, "y", true));
    assert_eq!(w(&doc, a), 100.0);
    step(&mut doc, |d| _ = d.set_class(l, "dark", true));
    assert_eq!(w(&doc, a), 90.0);
    step(&mut doc, |d| _ = d.set_class(l, "dark", false));
    assert_eq!(w(&doc, a), 100.0);

    // A move from one anchor to another, and a position among children.
    step(&mut doc, |d| _ = d.set_class(sa, "x", true));
    step(&mut doc, |d| d.move_node(sa, sec, None).unwrap());
    step(&mut doc, |d| d.move_node(sa, a, Some(ha)).unwrap());
    step(&mut doc, |d| _ = d.create_element(l, None, "p", &[]).unwrap());
    step(&mut doc, |d| d.remove(sec).unwrap());
}
