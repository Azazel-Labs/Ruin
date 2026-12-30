use super::*;

const BOXES: &str = r#"<html><head><style>
    body { margin: 0 }
    #win { position: absolute; left: 10px; top: 10px; width: 300px; height: 200px }
    #pop { position: fixed; left: 0; top: 0; width: 100px; height: 50px }
    #zoom { position: absolute; left: 400px; top: 0; width: 200px; height: 100px; overflow: auto;
            transform: scale(2); transform-origin: 0 0 }
    #track { margin-top: 150px; width: 100px; height: 20px }
    .tall { height: 400px }
    #list { position: absolute; left: 0; top: 300px; width: 100px; height: 100px; overflow: auto }
    #list > .tall { position: static }
    #corner { position: fixed; left: 700px; top: 500px; width: 20px; height: 20px }
</style></head><body>
    <div id="win"><div id="pop"></div></div>
    <div id="zoom"><div class="tall"><div id="track"></div></div></div>
    <div id="list"><div class="tall"></div><div id="corner"></div></div>
</body></html>"#;

/// Where page points are in elements' own boxes, and where the elements are drawn, is where hit testing finds
/// them: a fixed box in a translated window isn't moved by the window, a scaled and scrolled box is found
/// through both, and a fixed box in a scroll container isn't scrolled by it.
#[test]
fn points_in_boxes_go_where_hit_testing_goes() {
    let mut doc = Document::from_html("boxes.html", BOXES);
    doc.update(viewport());
    let id = |doc: &Document, s: &str| doc.element_by_id(s).unwrap();
    let (win, pop, zoom, track) = (id(&doc, "win"), id(&doc, "pop"), id(&doc, "zoom"), id(&doc, "track"));
    let (list, corner) = (id(&doc, "list"), id(&doc, "corner"));
    step(&mut doc, |d| {
        d.set_translate(win, Some((100.0, 50.0)));
        d.set_translate(pop, Some((20.0, 30.0)));
        assert!(d.scroll_by(zoom, (0.0, 100.0)));
        assert!(d.scroll_by(list, (0.0, 60.0)));
    });

    // The window's translate doesn't hold its fixed box: it's drawn by its own translate alone.
    assert_eq!(doc.drawn_rect(pop), Some(Rect::new(20.0, 30.0, 100.0, 50.0)));
    assert_eq!(doc.hit_test(21.0, 31.0), Some(pop));
    assert_eq!(doc.hit_test(119.0, 79.0), Some(pop));
    assert_eq!(doc.point_in(pop, 45.0, 40.0), Some((25.0, 10.0)));
    assert_eq!(doc.fraction_in(pop, 70.0, 55.0), Some((0.5, 0.5)));
    assert_eq!(doc.fraction_in(pop, 0.0, 1000.0), Some((0.0, 1.0)), "held to the box");

    // Laid out 150 down, scrolled up 100 and drawn twice the size: 200 by 40 at 100 down.
    assert_eq!(doc.drawn_rect(track), Some(Rect::new(400.0, 100.0, 200.0, 40.0)));
    assert_eq!(doc.element_rect(track).map(|r| (r.w, r.h)), Some((100.0, 20.0)));
    assert_eq!(doc.hit_test(450.0, 110.0), Some(track));
    assert_eq!(
        doc.point_in(track, 450.0, 110.0),
        Some((25.0, 5.0)),
        "in its own pixels"
    );
    assert_eq!(doc.fraction_in(track, 450.0, 110.0), Some((0.25, 0.25)));

    // The list's scroll doesn't move a fixed box in it.
    assert_eq!(doc.element_rect(corner), Some(Rect::new(700.0, 500.0, 20.0, 20.0)));
    assert_eq!(doc.drawn_rect(corner), Some(Rect::new(700.0, 500.0, 20.0, 20.0)));
    assert_eq!(doc.hit_test(705.0, 505.0), Some(corner));
    assert_eq!(doc.fraction_in(corner, 715.0, 505.0), Some((0.75, 0.25)));
}

/// `painted_at` finds what's drawn at a point, `pointer-events: none` or not, where `hit_test` passes through it;
/// neither finds what isn't visible.
#[test]
fn painted_at_counts_boxes_the_pointer_passes_through() {
    let mut d = Document::from_html(
        "painted.html",
        r#"<style>body{margin:0}#under{width:100px;height:100px}
#over{position:absolute;left:0;top:0;width:50px;height:50px;pointer-events:none}
#ghost{position:absolute;left:50px;top:0;width:50px;height:50px;visibility:hidden}</style>
<div id=under></div><div id=over></div><div id=ghost></div>"#,
    );
    step(&mut d, |_| {});
    let id = |n: &str| d.element_by_id(n);
    assert_eq!(d.hit_test(10.0, 10.0), id("under"));
    assert_eq!(d.painted_at(10.0, 10.0), id("over"));
    assert_eq!(d.hit_test(60.0, 10.0), id("under"));
    assert_eq!(d.painted_at(60.0, 10.0), id("under"), "hidden isn't painted");
}

/// A shape in an svg has no box: it's drawn where its fill and its stroke are, through its own transform, the svg's
/// and the scroll of what holds it, and a group of shapes is around them all.
#[test]
fn an_svg_shape_is_drawn_where_its_paint_is() {
    let mut doc = Document::from_html(
        "map.html",
        r#"<style>body { margin: 0 } #list { width: 300px; height: 200px; overflow: auto } svg { display: block; margin: 20px 0 0 10px }
        .tall { height: 400px }</style>
        <div id="list"><svg width="200" height="100" viewBox="0 0 100 50"><defs><path id="off" d="M0 0h5v5z"/></defs><g id="group">
            <rect id="box" x="10" y="5" width="20" height="10"/>
            <path id="line" d="M0 0H10" transform="translate(50 20)" fill="none" stroke="red" stroke-width="2"/>
        </g></svg><div class="tall"></div></div>"#,
    );
    doc.update(viewport());
    let rect = |doc: &Document, s: &str| {
        let r = doc.drawn_rect(doc.element_by_id(s).unwrap())?;
        Some([r.x, r.y, r.w, r.h])
    };
    // The svg draws at twice its units, 10 in and 20 down.
    assert_eq!(rect(&doc, "box"), Some([30.0, 30.0, 40.0, 20.0]));
    assert_eq!(rect(&doc, "line"), Some([108.0, 58.0, 24.0, 4.0]));
    assert_eq!(rect(&doc, "group"), Some([30.0, 30.0, 102.0, 32.0]));
    assert_eq!(rect(&doc, "off"), None, "in <defs>, it isn't drawn");
    let list = doc.element_by_id("list").unwrap();
    assert!(doc.scroll_by(list, (0.0, 15.0)));
    doc.update(viewport());
    assert_eq!(rect(&doc, "box"), Some([30.0, 15.0, 40.0, 20.0]));
}
