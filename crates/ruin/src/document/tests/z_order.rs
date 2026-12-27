//! The order overlapping boxes are drawn in, as boxes gain and lose a `z-index` of 0 and what's between them changes:
//! each update draws what a fresh frame does, and the box on top is the one a pointer finds.
use super::*;

const PAGE: &str = r#"<html><head><style>
    body { margin: 0 }
    .b { position: relative; width: 100px; height: 100px; margin-bottom: -100px }
    #a { background: #a00 } #late { background: #00a } #abs { position: absolute; left: 0; top: 0 }
    .zero { z-index: 0 } .one { z-index: 1 } .big { height: 120px; border: 1px solid #0a0 } .seen { background: #0aa }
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
    // The absolute box is the page's, drawn after the boxes of its body: none has a `z-index`.
    assert_eq!(top(&doc), Some(abs));
    // One of 0 puts the page's boxes in tree order.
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
