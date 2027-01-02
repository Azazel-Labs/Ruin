//! The sizes of pictures as they, their attributes and what limits them change.

use super::*;

const PAGE: &str = r#"<style>
    body { margin: 0; font: 20px/30px sans-serif }
    #box { width: 300px; height: 200px }
    .most { max-width: 50%; max-height: 50% }
    .reset { height: auto }
    .square { aspect-ratio: auto 1 / 1; width: 60px }
    .flex { display: flex }
    .grid { display: grid }
</style><body>
    <div id="box"><span id="in"><img id="a" src="wide.png"></span></div><p>text <img id="b" src="wide.png" width="80" height="80"> on</p>
    <svg id="s" viewBox="0 0 2 1"></svg>
</body>"#;

fn page() -> Document {
    let mut doc = Document::from_html("sizes.html", PAGE);
    doc.set_image("wide.png", picture(200, 100));
    step(&mut doc, |_| {});
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    doc
}

fn picture(w: u32, h: u32) -> Arc<image::Image> {
    Arc::new(image::Image::from_rgba8(w, h, [255, 0, 0, 255].repeat((w * h) as usize)).unwrap())
}

fn size(doc: &Document, name: &str) -> (f32, f32) {
    let node = doc.element_by_id(name).expect("an element of that id");
    let r = doc.current().unwrap().layout.box_of(node).expect("a box").rect;
    (r.w, r.h)
}

#[test]
fn css_wins_over_a_pictures_attributes() {
    let mut doc = page();
    let b = doc.element_by_id("b").unwrap();
    assert_eq!(size(&doc, "b"), (80.0, 80.0));
    // As sheets for pages of any width have it: `width` from the page, `height: auto`.
    step(&mut doc, |d| _ = d.set_attr(b, "class", Some("reset")));
    assert_eq!(size(&doc, "b"), (80.0, 40.0));
    step(&mut doc, |d| _ = d.set_attr(b, "width", Some("50")));
    assert_eq!(size(&doc, "b"), (50.0, 25.0));
    step(&mut doc, |d| _ = d.set_attr(b, "width", None));
    assert_eq!(size(&doc, "b"), (200.0, 100.0));
    step(&mut doc, |d| _ = d.set_attr(b, "class", None));
    assert_eq!(size(&doc, "b"), (160.0, 80.0));
}

#[test]
fn limits_shrink_a_picture_whole_as_they_change() {
    let mut doc = page();
    let (a, around) = (doc.element_by_id("a").unwrap(), doc.element_by_id("box").unwrap());
    assert_eq!(size(&doc, "a"), (200.0, 100.0));
    step(&mut doc, |d| _ = d.set_attr(a, "class", Some("most")));
    assert_eq!(size(&doc, "a"), (150.0, 75.0));
    for (style, sized) in [
        ("height: 80px", (80.0, 40.0)),
        ("width: 100px", (50.0, 25.0)),
        ("", (150.0, 75.0)),
    ] {
        step(&mut doc, |d| _ = d.set_attr(around, "style", Some(style)));
        assert_eq!(size(&doc, "a"), sized, "{style}");
    }
    for layout in ["flex", "grid", ""] {
        step(&mut doc, |d| _ = d.set_attr(around, "class", Some(layout)));
    }
    // A block in an inline element has the height around both to take a share of.
    step(&mut doc, |d| _ = d.set_attr(a, "style", Some("display: block")));
    assert_eq!(size(&doc, "a"), (150.0, 75.0));
    step(&mut doc, |d| _ = d.set_attr(around, "style", Some("height: 60px")));
    assert_eq!(size(&doc, "a"), (60.0, 30.0));
    // Another picture brings its own proportions, and one that's gone leaves those it's given.
    step(&mut doc, |d| _ = d.set_attr(a, "class", Some("square")));
    assert_eq!(size(&doc, "a"), (60.0, 30.0));
    step(&mut doc, |d| _ = d.set_image("wide.png", picture(30, 90)));
    assert_eq!(size(&doc, "a"), (60.0, 180.0));
    step(&mut doc, |d| d.remove_image("wide.png"));
    assert_eq!(size(&doc, "a"), (60.0, 60.0));
}

#[test]
fn an_svg_fills_the_room_as_it_changes() {
    let mut doc = page();
    let s = doc.element_by_id("s").unwrap();
    let whole = size(&doc, "s");
    assert_eq!(whole.0, whole.1 * 2.0);
    step(&mut doc, |d| _ = d.set_attr(s, "style", Some("max-height: 40px")));
    assert_eq!(size(&doc, "s"), (80.0, 40.0));
    step(&mut doc, |d| _ = d.set_attr(s, "viewBox", Some("0 0 3 1")));
    assert_eq!(size(&doc, "s"), (120.0, 40.0));
    step(&mut doc, |d| _ = d.set_attr(s, "viewBox", None));
    assert_eq!(size(&doc, "s"), (300.0, 40.0));
}

/// An SVG file with a width and no `viewBox` has no proportions: a side CSS gives leaves the other as it is.
#[test]
fn a_picture_with_no_proportions() {
    let mut doc = Document::from_html(
        "odd.html",
        r#"<body><img id="a" style="width: 50px" src="data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='100'%3E%3C/svg%3E"></body>"#,
    );
    doc.load_images_with(|src| Err(format!("asked for {src}")));
    step(&mut doc, |_| {});
    assert_eq!(size(&doc, "a"), (50.0, 150.0));
}
