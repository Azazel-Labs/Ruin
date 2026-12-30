//! Boxes with an `aspect-ratio` on a live page, as their content outgrows them and fits again.

use super::*;

const PAGE: &str = r#"<style>
    body { margin: 0; font: 20px/30px sans-serif }
    .card { aspect-ratio: 2; width: 100px }
    #in { height: 20px; width: 10px }
    .flex { display: flex } .column { display: flex; flex-direction: column; align-items: start } .grid { display: grid }
</style><body><div id="around"><div id="x" class="card"><div id="in"></div><span id="text">a</span></div></div><p id="after">on</p></body>"#;

fn size(doc: &Document, name: &str) -> (f32, f32) {
    let node = doc.element_by_id(name).expect("an element of that id");
    let r = doc.current().unwrap().layout.box_of(node).expect("a box").rect;
    (r.w, r.h)
}

/// Each change leaves the page as a fresh one of the same content is, wherever the box is and whatever it is itself.
#[test]
fn a_box_grows_and_shrinks_with_its_content() {
    for around in ["", "flex", "column", "grid"] {
        for display in ["block", "flex", "grid", "inline-block"] {
            let mut doc = Document::from_html("ratio.html", PAGE);
            let of = |doc: &Document, id: &str| doc.element_by_id(id).unwrap();
            let (outer, x, inner) = (of(&doc, "around"), of(&doc, "x"), of(&doc, "in"));
            step(&mut doc, |d| {
                _ = d.set_attr(outer, "class", Some(around));
                _ = d.set_attr(x, "style", Some(&format!("display: {display}; align-items: start")));
            });
            assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
            let what = format!("{display} in {around}");
            let before = size(&doc, "x");
            assert_eq!(before.0, 100.0, "{what}");
            step(&mut doc, |d| _ = d.set_attr(inner, "style", Some("height: 120px")));
            assert!(size(&doc, "x").1 >= 120.0, "{what}");
            let style = format!("display: {display}; align-items: start; min-height: 0");
            step(&mut doc, |d| _ = d.set_attr(x, "style", Some(&style)));
            step(&mut doc, |d| _ = d.set_attr(x, "style", Some("overflow: hidden")));
            step(&mut doc, |d| {
                _ = d.set_attr(x, "style", Some(&format!("display: {display}; align-items: start")));
            });
            assert!(size(&doc, "x").1 >= 120.0, "{what}");
            step(&mut doc, |d| _ = d.set_attr(inner, "style", None));
            assert_eq!(size(&doc, "x"), before, "{what}");
            // By its height, and by words too long for it.
            step(&mut doc, |d| {
                _ = d.set_attr(x, "style", Some("width: auto; height: 30px"))
            });
            let text = of(&doc, "text");
            step(&mut doc, |d| _ = d.set_text(text, "averyverylongword and some more"));
            step(&mut doc, |d| _ = d.set_text(text, "a"));
        }
    }
}
