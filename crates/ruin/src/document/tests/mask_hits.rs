//! Masks and clip paths hide from the pointer what they hide from the eye: a box or shape isn't hit where it's
//! masked out or clipped away.

use super::*;

const VP: Viewport = Viewport {
    width: 200.0,
    height: 120.0,
    auto_height: false,
};

fn open(body: &str) -> Document {
    let mut doc = Document::from_html(
        "a.html",
        &format!("<html><head><style>body{{margin:0}}</style></head><body id=\"body\">{body}</body></html>"),
    );
    assert_eq!(doc.diagnostics(), &[]);
    doc.update(VP);
    doc
}

#[test]
fn an_svg_shape_isnt_hit_where_its_mask_hides_it() {
    let doc = open(
        r#"<svg id="s" width="200" height="120"><defs><mask id="m" maskUnits="userSpaceOnUse" x="0" y="0" width="200" height="120">
        <rect width="200" height="120" fill="black"/><circle cx="50" cy="50" r="20" fill="white"/>
        <rect x="120" y="0" width="80" height="120" fill="white" opacity="0.5"/></mask></defs>
        <rect id="r" width="200" height="100" fill="blue" mask="url(#m)"/></svg>"#,
    );
    let (r, s) = (doc.element_by_id("r"), doc.element_by_id("s"));
    assert_eq!(doc.hit_test(50.0, 50.0), r, "in the white circle");
    assert_eq!(doc.hit_test(90.0, 50.0), s, "where the mask is black");
    assert_eq!(doc.hit_test(150.0, 50.0), r, "half shown is shown");
}

#[test]
fn alpha_and_gradient_masks_hide_from_the_pointer_too() {
    let doc = open(
        r#"<svg id="s" width="200" height="120"><defs>
        <linearGradient id="g"><stop offset="0.5" stop-color="white"/><stop offset="0.5" stop-color="white" stop-opacity="0"/></linearGradient>
        <mask id="m" style="mask-type: alpha" maskContentUnits="objectBoundingBox"><rect width="1" height="1" fill="url(#g)"/></mask></defs>
        <rect id="r" width="200" height="100" fill="blue" mask="url(#m)"/></svg>"#,
    );
    let (r, s) = (doc.element_by_id("r"), doc.element_by_id("s"));
    assert_eq!(doc.hit_test(60.0, 50.0), r);
    assert_eq!(doc.hit_test(140.0, 50.0), s);
}

#[test]
fn a_masked_box_and_what_it_holds_arent_hit_where_its_masked_out() {
    let doc = open(
        r#"<div id="d" style="width:200px;height:100px;background:blue;mask-image:linear-gradient(black 50%, transparent 50%)">
        <p id="p" style="margin:0;height:100px">text</p></div>"#,
    );
    let (d, p, body) = (
        doc.element_by_id("d"),
        doc.element_by_id("p"),
        doc.element_by_id("body"),
    );
    assert_eq!(doc.hit_test(100.0, 20.0), p);
    assert_eq!(doc.hit_test(100.0, 80.0), body);
    assert_ne!(doc.hit_test(100.0, 80.0), d);
}

#[test]
fn a_clip_path_on_a_box_hides_it_and_what_it_holds_from_the_pointer() {
    let doc = open(
        r#"<div id="d" style="width:100px;height:100px;background:blue;clip-path:circle(50%)"><b id="b" style="display:block;height:100px"></b></div>"#,
    );
    let (b, body) = (doc.element_by_id("b"), doc.element_by_id("body"));
    assert_eq!(doc.hit_test(50.0, 50.0), b);
    assert_eq!(doc.hit_test(5.0, 5.0), body, "the corner is clipped away");
}

#[test]
fn a_box_masked_by_an_svg_mask_is_hit_where_it_shows() {
    let doc = open(
        r#"<svg width="0" height="0"><mask id="m" maskContentUnits="objectBoundingBox"><circle cx="0.5" cy="0.5" r="0.25" fill="white"/></mask></svg>
        <div id="d" style="width:100px;height:100px;background:blue;mask:url(#m)"></div>"#,
    );
    let (d, body) = (doc.element_by_id("d"), doc.element_by_id("body"));
    assert_eq!(doc.hit_test(50.0, 50.0), d);
    assert_eq!(doc.hit_test(10.0, 50.0), body);
}
