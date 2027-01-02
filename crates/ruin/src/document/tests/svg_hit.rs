//! Hit testing an svg's shapes: each is hit where its fill or stroke is drawn, through its clips, the topmost
//! first; the svg itself where none is.

use super::*;

fn doc(body: &str) -> Document {
    let mut doc = Document::from_html(
        "svg-hit.html",
        &format!(r#"<html><body style="margin: 0">{body}</body></html>"#),
    );
    doc.update(Viewport {
        width: 400.0,
        height: 300.0,
        auto_height: false,
    });
    doc
}

fn id(doc: &Document, name: &str) -> Option<NodeId> {
    doc.element_by_id(name)
}

#[test]
fn a_shape_is_hit_where_its_fill_or_stroke_is_drawn_and_the_svg_elsewhere() {
    let d = doc(r##"<svg id="s" width="300" height="200" viewBox="0 0 300 200">
        <path id="tri" d="M0 0 L200 0 L0 200 Z" fill="teal"/>
        <path id="ring" d="M250 20 A30 30 0 1 1 249.9 20" fill="none" stroke="red" stroke-width="10"/>
        <path id="holed" fill-rule="evenodd" d="M150 120 H290 V190 H150 Z M190 140 H250 V170 H190 Z" fill="gold"/>
        </svg>"##);
    let s = id(&d, "s");
    // Inside the triangle, and past its slanted side, in its bounds.
    assert_eq!(d.hit_test(20.0, 20.0), id(&d, "tri"));
    assert_eq!(d.hit_test(150.0, 120.0 - 10.0), s);
    // On the ring's stroke, and in its middle, where it has no fill.
    assert_eq!(d.hit_test(250.0, 22.0), id(&d, "ring"));
    assert_eq!(d.hit_test(250.0, 50.0), s);
    // The even-odd shape's hole shows through to the svg.
    assert_eq!(d.hit_test(160.0, 130.0), id(&d, "holed"));
    assert_eq!(d.hit_test(220.0, 155.0), s);
    // Past the svg, nothing of it.
    assert_ne!(d.hit_test(350.0, 250.0), s);
}

#[test]
fn the_topmost_shape_is_hit_and_one_that_takes_no_pointer_lets_the_one_under_it_be() {
    let d = doc(r##"<svg width="200" height="200">
        <rect id="under" width="200" height="200" fill="navy"/>
        <circle id="over" cx="100" cy="100" r="50" fill="white"/>
        <circle id="ghost" cx="40" cy="40" r="30" fill="white" style="pointer-events: none"/>
        <circle id="unseen" cx="160" cy="40" r="30" fill="white" style="visibility: hidden"/>
        </svg>"##);
    assert_eq!(d.hit_test(100.0, 100.0), id(&d, "over"));
    assert_eq!(d.hit_test(40.0, 40.0), id(&d, "under"));
    assert_eq!(d.hit_test(160.0, 40.0), id(&d, "under"));
}

#[test]
fn shapes_are_hit_through_their_transforms_clips_and_uses() {
    let d = doc(
        r##"<svg id="s" width="300" height="200" style="border: 7px solid; padding: 5px">
        <defs><clipPath id="c"><circle cx="50" cy="50" r="20"/></clipPath>
        <rect id="def" width="20" height="20"/></defs>
        <rect id="clipped" width="100" height="100" fill="green" clip-path="url(#c)"/>
        <g transform="translate(150 0) rotate(45)"><rect id="turned" width="40" height="10" fill="blue"/></g>
        <use id="used" href="#def" x="200" y="150" fill="red"/>
        <svg x="100" y="100" width="40" height="40"><circle id="nested" cx="0" cy="0" r="40" fill="black"/></svg>
        </svg>"##,
    );
    // The svg's content box starts at 12, 12.
    let at = |x: f32, y: f32| d.hit_test(x + 12.0, y + 12.0);
    let s = id(&d, "s");
    assert_eq!(at(50.0, 50.0), id(&d, "clipped"));
    assert_eq!(at(10.0, 10.0), s);
    // Turned 45 degrees about its corner: along the diagonal, not along x.
    assert_eq!(at(150.0 + 14.0, 14.0 + 2.0), id(&d, "turned"));
    assert_ne!(at(150.0 + 35.0, 3.0), id(&d, "turned"));
    // What a use draws is hit as the use.
    assert_eq!(at(210.0, 160.0), id(&d, "used"));
    // A nested svg clips its shapes to its viewport.
    assert_eq!(at(110.0, 110.0), id(&d, "nested"));
    assert_ne!(at(95.0, 95.0), id(&d, "nested"));
}

#[test]
fn a_masks_shapes_are_not_hit_and_a_changed_shape_is_hit_where_it_moved() {
    let mut d = doc(r##"<svg width="200" height="200">
        <mask id="m"><rect id="mask-rect" width="200" height="200" fill="white"/></mask>
        <circle id="dot" cx="50" cy="50" r="20" fill="black" mask="url(#m)"/>
        </svg>"##);
    let dot = id(&d, "dot");
    assert_eq!(d.hit_test(50.0, 50.0), dot);
    assert_ne!(d.hit_test(150.0, 150.0), id(&d, "mask-rect"));
    let n = dot.unwrap();
    d.set_attr(n, "cx", Some("150"));
    d.set_attr(n, "cy", Some("150"));
    d.update(Viewport {
        width: 400.0,
        height: 300.0,
        auto_height: false,
    });
    assert_eq!(d.hit_test(150.0, 150.0), dot);
    assert_ne!(d.hit_test(50.0, 50.0), dot);
}

/// A box holding two or more is drawn in coordinates of its own: its svgs' shapes, clip paths and masks are hit
/// there, an svg in a line of text as one of its own.
#[test]
fn shapes_clips_and_masks_are_hit_in_a_box_of_several() {
    let d = doc(
        r##"<div style="margin: 30px 0 0 50px; position: relative; width: 112px">
        <svg id="s" width="112" height="96" viewBox="0 0 112 96">
        <defs><linearGradient id="g"><stop offset="0" stop-color="teal"/><stop offset="1" stop-color="teal"/></linearGradient></defs>
        <circle id="dot" cx="70" cy="24" r="18" fill="url(#g)"/></svg>
        <svg id="t" style="display: block" width="100" height="40"><rect id="r" x="60" width="40" height="40" fill="red"/></svg>
        <div id="c" style="width: 100px; height: 40px; background: blue; clip-path: inset(0 0 0 60px)"></div>
        </div>"##,
    );
    let at = |name| d.element_rect(id(&d, name).unwrap()).unwrap();
    let (s, t, c) = (at("s"), at("t"), at("c"));
    assert_eq!((s.x, s.y), (50.0, 30.0));
    assert_eq!(
        d.hit_test(s.x + 70.0, s.y + 24.0),
        id(&d, "dot"),
        "the circle in the line"
    );
    assert_eq!(d.hit_test(s.x + 10.0, s.y + 80.0), id(&d, "s"));
    assert_eq!(
        d.hit_test(t.x + 80.0, t.y + 20.0),
        id(&d, "r"),
        "the shape of a block svg"
    );
    assert_eq!(d.hit_test(t.x + 20.0, t.y + 20.0), id(&d, "t"));
    assert_eq!(
        d.hit_test(c.x + 80.0, c.y + 20.0),
        id(&d, "c"),
        "where its clip path shows it"
    );
    assert_ne!(
        d.hit_test(c.x + 20.0, c.y + 20.0),
        id(&d, "c"),
        "where its clip path hides it"
    );
}

#[test]
fn pattern_tiles_are_hit_as_the_shape_that_uses_them() {
    let d = doc(r##"<svg id="s" width="100" height="100">
        <defs><pattern id="p" width="20" height="20" patternUnits="userSpaceOnUse">
        <rect id="tile" width="20" height="20" fill="green"/></pattern></defs>
        <circle id="shape" cx="50" cy="50" r="32" fill="url(#p)"/></svg>"##);
    assert_eq!(d.hit_test(50.0, 50.0), id(&d, "shape"));
    assert_eq!(d.hit_test(25.0, 50.0), id(&d, "shape"));
    assert_eq!(d.hit_test(21.0, 21.0), id(&d, "s"));
}
