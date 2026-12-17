//! Boxes placed against anchors follow them as the page changes, as a fresh frame places them.

use super::*;

const PAGE: &str = r#"
    <style>
        body { margin: 0; font-size: 14px }
        .bar { display: flex; gap: 8px; padding: 10px; height: 40px }
        .bar > div { width: 60px; height: 20px; background: #ccd }
        .wide { width: 120px !important }
        .on { anchor-name: --menu }
        .tip { position: fixed; position-anchor: --menu; top: anchor(bottom, 300px); left: anchor(left);
               width: anchor-size(width); height: 12px; background: #333 }
        .grow { margin-top: 30px }
        .box { position: absolute; top: 100px; left: 0; width: 200px; height: 100px }
    </style>
    <div class="bar" id="bar"><div id="a" class="on"></div><div id="b"></div></div>
    <div class="box" id="box"><p id="p">text</p></div>
    <div class="tip" id="tip"></div>
"#;

#[test]
fn tips_follow_their_anchors_through_changes() {
    let mut doc = Document::from_html("anchors.html", PAGE);
    let [bar, a, b, p] = ["bar", "a", "b", "p"].map(|id| doc.element_by_id(id).unwrap());
    let tip = doc.element_by_id("tip").unwrap();
    let rect = |doc: &Document| doc.current().unwrap().layout.box_of(tip).unwrap().rect;
    step(&mut doc, |_| {});
    assert_eq!(rect(&doc), Rect::new(10.0, 30.0, 60.0, 12.0));
    // The anchor grows and moves.
    step(&mut doc, |d| assert!(d.set_class(a, "wide", true)));
    assert_eq!(rect(&doc).w, 120.0);
    step(&mut doc, |d| assert!(d.set_class(bar, "grow", true)));
    assert_eq!(rect(&doc).y, 60.0);
    // The name moves to another box, and goes.
    step(&mut doc, |d| {
        assert!(d.set_class(a, "on", false));
        assert!(d.set_class(b, "on", true));
    });
    assert_eq!(rect(&doc).x, 138.0);
    step(&mut doc, |d| assert!(d.set_class(b, "on", false)));
    assert_eq!(rect(&doc).y, 300.0);
    step(&mut doc, |d| assert!(d.set_class(b, "on", true)));
    // Boxes come and go before it; text changes in a box of a fixed size beside it.
    step(&mut doc, |d| {
        d.insert_html(bar, Some(b), "<div id='new'></div>").unwrap();
    });
    step(&mut doc, |d| {
        let new = d.element_by_id("new").unwrap();
        d.remove(new).unwrap();
    });
    step(&mut doc, |d| {
        d.insert_html(bar, None, "<div class='on'></div>").unwrap();
    });
    step(&mut doc, |d| {
        assert!(d.set_text(d.tree().children(p).next().unwrap(), "more text"));
    });
    // An anchor in a box of a fixed size, which is laid out again on its own as the anchor's text wraps.
    step(&mut doc, |d| {
        for n in d.tree().descendants(bar).collect::<Vec<_>>() {
            d.set_class(n, "on", false);
        }
        assert!(d.set_class(p, "on", true));
    });
    let y = rect(&doc).y;
    step(&mut doc, |d| {
        let long = "a line of text long enough to wrap in the box several times over";
        assert!(d.set_text(d.tree().children(p).next().unwrap(), long));
    });
    assert!(rect(&doc).y > y + 10.0, "{y} {:?}", rect(&doc));
}
