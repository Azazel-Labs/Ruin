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
    step(&mut doc, |d| assert!(d.set_class(a, "wide", true).changed()));
    assert_eq!(rect(&doc).w, 120.0);
    step(&mut doc, |d| assert!(d.set_class(bar, "grow", true).changed()));
    assert_eq!(rect(&doc).y, 60.0);
    // The name moves to another box, and goes.
    step(&mut doc, |d| {
        assert!(d.set_class(a, "on", false).changed());
        assert!(d.set_class(b, "on", true).changed());
    });
    assert_eq!(rect(&doc).x, 138.0);
    step(&mut doc, |d| assert!(d.set_class(b, "on", false).changed()));
    assert_eq!(rect(&doc).y, 300.0);
    step(&mut doc, |d| assert!(d.set_class(b, "on", true).changed()));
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
        assert!(d.set_text(d.tree().children(p).next().unwrap(), "more text").changed());
    });
    // An anchor in a box of a fixed size, which is laid out again on its own as the anchor's text wraps.
    step(&mut doc, |d| {
        for n in d.tree().descendants(bar).collect::<Vec<_>>() {
            d.set_class(n, "on", false);
        }
        assert!(d.set_class(p, "on", true).changed());
    });
    let y = rect(&doc).y;
    step(&mut doc, |d| {
        let long = "a line of text long enough to wrap in the box several times over";
        assert!(d.set_text(d.tree().children(p).next().unwrap(), long).changed());
    });
    assert!(rect(&doc).y > y + 10.0, "{y} {:?}", rect(&doc));
}

#[test]
fn areas_and_scopes_follow_style_changes() {
    let page = r#"
        <style>
            body { margin: 0 }
            .li { height: 40px; padding-left: 50px }
            .b { anchor-name: --b; width: 60px; height: 20px }
            .scoped { anchor-scope: --b }
            .t { position: absolute; position-anchor: --b; position-area: bottom; width: 20px; height: 8px }
            .side { position-area: right span-bottom }
            .centered { position-area: none; top: anchor(top); justify-self: anchor-center }
        </style>
        <div class="li" id="l1"><div class="b"></div><div class="t" id="t"></div></div>
        <div class="li" id="l2"><div class="b"></div></div>
    "#;
    let mut doc = Document::from_html("areas.html", page);
    let [l2, t] = ["l2", "t"].map(|id| doc.element_by_id(id).unwrap());
    let rect = |doc: &Document| doc.current().unwrap().layout.box_of(t).unwrap().rect;
    step(&mut doc, |_| {});
    // Under the last button, centered on it.
    assert_eq!(rect(&doc), Rect::new(70.0, 60.0, 20.0, 8.0));
    step(&mut doc, |d| assert!(d.set_class(t, "side", true).changed()));
    assert_eq!(rect(&doc), Rect::new(110.0, 40.0, 20.0, 8.0));
    // The last button keeps its name to its own list item, so the tip goes against the first.
    step(&mut doc, |d| assert!(d.set_class(l2, "scoped", true).changed()));
    assert_eq!(rect(&doc), Rect::new(110.0, 0.0, 20.0, 8.0));
    step(&mut doc, |d| assert!(d.set_class(t, "centered", true).changed()));
    assert_eq!(rect(&doc), Rect::new(70.0, 0.0, 20.0, 8.0));
    step(&mut doc, |d| assert!(d.set_class(l2, "scoped", false).changed()));
    assert_eq!(rect(&doc), Rect::new(70.0, 40.0, 20.0, 8.0));
}

#[test]
fn tips_flip_as_their_anchors_near_an_edge() {
    let page = r#"
        <style>
            body { margin: 0 }
            .a { anchor-name: --a; width: 80px; height: 40px; margin-left: 100px }
            .low { margin-top: 560px }
            .right { margin-left: 700px }
            .t { position: fixed; position-anchor: --a; position-area: bottom span-right; width: 120px; height: 30px;
                 position-try-fallbacks: flip-block, flip-inline, flip-block flip-inline }
            .rule { position-try-fallbacks: --side }
        </style>
        <div class="a" id="a"></div><div class="t" id="t"></div>
    "#;
    let mut doc = Document::from_html("flips.html", page);
    let [a, t] = ["a", "t"].map(|id| doc.element_by_id(id).unwrap());
    let rect = |doc: &Document| doc.current().unwrap().layout.box_of(t).unwrap().rect;
    step(&mut doc, |_| {});
    assert_eq!(rect(&doc), Rect::new(100.0, 40.0, 120.0, 30.0));
    // No room under it: over it.
    step(&mut doc, |d| assert!(d.set_class(a, "low", true).changed()));
    assert_eq!(rect(&doc), Rect::new(100.0, 530.0, 120.0, 30.0));
    // No room to its right either: over it and to its left.
    step(&mut doc, |d| assert!(d.set_class(a, "right", true).changed()));
    assert_eq!(rect(&doc), Rect::new(660.0, 530.0, 120.0, 30.0));
    step(&mut doc, |d| assert!(d.set_class(a, "low", false).changed()));
    assert_eq!(rect(&doc), Rect::new(660.0, 40.0, 120.0, 30.0));
    // A rule the sheet adds later.
    step(&mut doc, |d| {
        assert!(d.set_class(t, "rule", true).changed());
        d.set_stylesheet("more", "@position-try --side { position-area: left center }");
    });
    assert_eq!(rect(&doc), Rect::new(580.0, 5.0, 120.0, 30.0));
}

#[test]
fn tips_follow_anchors_that_scroll_and_hide_when_they_go() {
    let page = r#"
        <style>
            body { margin: 0 }
            .page { height: 500px; padding-top: 100px }
            .list { overflow: auto; width: 100px; height: 100px }
            .b { anchor-name: --b; margin-top: 40px; width: 50px; height: 20px }
            .fill { height: 400px }
            .t { position: absolute; position-anchor: --b; top: anchor(top); left: anchor(right); width: 30px;
                 height: 20px; background: #333 }
            .always { position-visibility: always }
            .lost { position-anchor: --none; position-visibility: anchors-valid; top: 0; left: 300px }
            .wide { left: 400px; width: 300px; position-visibility: no-overflow }
            .wider { width: 500px }
        </style>
        <div class="page">
        <div class="list" id="list"><div class="b"></div><div class="fill"></div></div>
        <div class="t" id="t"></div><div class="t lost" id="lost"></div><div class="t wide" id="wide"></div>
        </div>
    "#;
    let mut doc = Document::from_html("scrolled.html", page);
    let [list, t, wide] = ["list", "t", "wide"].map(|id| doc.element_by_id(id).unwrap());
    step(&mut doc, |_| {});
    assert_eq!(doc.hit_test(60.0, 145.0), Some(t));
    // Without an anchor, it's hidden; fitting, shown.
    assert_ne!(doc.hit_test(310.0, 10.0), doc.element_by_id("lost"));
    assert_eq!(doc.hit_test(410.0, 145.0), Some(wide));
    // The list scrolls its anchor up by 30px, and the tip with it.
    step(&mut doc, |d| assert!(d.scroll_to(list, (0.0, 30.0)).changed()));
    assert_eq!(doc.hit_test(60.0, 115.0), Some(t));
    assert_ne!(doc.hit_test(60.0, 135.0), Some(t));
    assert_eq!(doc.element_rect(t), Some(Rect::new(50.0, 110.0, 30.0, 20.0)));
    assert_eq!(doc.drawn_rect(t), Some(Rect::new(50.0, 110.0, 30.0, 20.0)));
    // Scrolled out of the list, the anchor takes the tip with it, unless it's always shown.
    step(&mut doc, |d| assert!(d.scroll_to(list, (0.0, 70.0)).changed()));
    assert_ne!(doc.hit_test(60.0, 80.0), Some(t));
    step(&mut doc, |d| assert!(d.set_class(t, "always", true).changed()));
    assert_eq!(doc.hit_test(60.0, 80.0), Some(t));
    step(&mut doc, |d| assert!(d.set_class(t, "always", false).changed()));
    step(&mut doc, |d| assert!(d.scroll_to(list, (0.0, 10.0)).changed()));
    assert_eq!(doc.hit_test(60.0, 135.0), Some(t));
    // Too wide for the page wherever it goes, it's hidden.
    step(&mut doc, |d| assert!(d.set_class(wide, "wider", true).changed()));
    assert_ne!(doc.hit_test(410.0, 135.0), Some(wide));
    step(&mut doc, |d| assert!(d.set_class(wide, "wider", false).changed()));
    assert_eq!(doc.hit_test(410.0, 135.0), Some(wide));
}
