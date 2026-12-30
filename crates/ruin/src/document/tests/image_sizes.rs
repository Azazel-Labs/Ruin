//! How big an image is when CSS limits it: it keeps its shape, wherever it's laid out, and an SVG file that gives only
//! part of its size takes the rest from where it's shown.

use super::*;

const PAGE: &str = r#"<html><head><style>
    body { margin: 0; width: 600px }
    .block img { display: block } .flex { display: flex; align-items: flex-start }
    .grid { display: grid; place-items: start } .placed { position: relative; height: 100px }
    .placed img { position: absolute; left: 0; top: 0 }
    .narrow { max-width: 100px } .low { max-height: 40px } .wide { min-width: 400px } .high { min-height: 200px }
    .small { max-width: 100px; max-height: 20px } .stretched { max-width: 100px; min-height: 90px }
    .padded { max-width: 100px; padding: 10px; box-sizing: border-box } .half { max-width: 50% }
    .set { width: 80px; max-height: 30px }
</style></head><body>
    <div class="block" id="block"><img src="a.svg"></div>
    <div class="line" id="line"><img src="a.svg"></div>
    <div class="flex" id="flex"><img src="a.svg"></div>
    <div class="grid" id="grid"><img src="a.svg"></div>
    <div class="placed" id="placed"><img src="a.svg"></div>
</body></html>"#;

fn svg(attrs: &str) -> String {
    format!(r##"<svg xmlns="http://www.w3.org/2000/svg" {attrs}><rect width="9" height="9" fill="#00f"/></svg>"##)
}

fn size(doc: &Document, node: NodeId) -> (f32, f32) {
    let r = doc.current().unwrap().layout.box_of(node).unwrap().rect;
    (r.w, r.h)
}

#[test]
fn an_image_keeps_its_shape_under_a_limit_wherever_it_is() {
    let mut doc = Document::from_html("image_sizes.html", PAGE);
    step(&mut doc, |_| {});
    let file = svg(r#"width="200" height="100""#);
    step(&mut doc, |d| d.load_image("a.svg", file.as_bytes()).unwrap());
    let sizes = [
        ("narrow", (100.0, 50.0)),
        ("low", (80.0, 40.0)),
        ("wide", (400.0, 200.0)),
        ("high", (400.0, 200.0)),
        ("small", (40.0, 20.0)),
        // The two limits can't both be met with its shape.
        ("stretched", (100.0, 90.0)),
        // The limit is of the padded box: 80 by 40 of image.
        ("padded", (100.0, 60.0)),
        ("half", (200.0, 100.0)),
        // A side that's given is as given, whatever limits the other.
        ("set", (80.0, 30.0)),
    ];
    for place in ["block", "line", "flex", "grid", "placed"] {
        let parent = doc.element_by_id(place).unwrap();
        let img = (doc.tree().children(parent))
            .find(|&n| doc.tree().element(n).is_some())
            .unwrap();
        assert_eq!(size(&doc, img), (200.0, 100.0), "{place}");
        for (class, want) in sizes {
            // How big a flex item would be is held to the limit of its other side too
            // (<https://github.com/w3c/csswg-drafts/issues/10997>).
            let want = if (class, place) == ("set", "flex") {
                (60.0, 30.0)
            } else {
                want
            };
            step(&mut doc, |d| _ = d.set_class(img, class, true));
            assert_eq!(size(&doc, img), want, "{class} in {place}");
            step(&mut doc, |d| _ = d.set_class(img, class, false));
        }
    }
}

#[test]
fn an_svg_that_gives_part_of_its_size_takes_the_rest_from_its_place() {
    // A shape alone fills the width there is; one side alone leaves the other as it is without a size.
    for (attrs, want) in [
        (r#"viewBox="0 0 40 10""#, (600.0, 150.0)),
        (r#"width="80" viewBox="0 0 40 10""#, (80.0, 20.0)),
        (r#"height="20" viewBox="0 0 40 10""#, (80.0, 20.0)),
        (r#"width="80""#, (80.0, 150.0)),
        (r#"height="20""#, (300.0, 20.0)),
        ("", (300.0, 150.0)),
    ] {
        let html = PAGE.replace("<body>", r#"<body><div class="block"><img id="it" src="b.svg"></div>"#);
        let mut doc = Document::from_html("image_sizes.html", &html);
        step(&mut doc, |_| {});
        step(&mut doc, |d| d.load_image("b.svg", svg(attrs).as_bytes()).unwrap());
        let img = doc.element_by_id("it").unwrap();
        assert_eq!(size(&doc, img), want, "{attrs}");
    }
}

#[test]
fn a_background_svg_that_gives_part_of_its_size_takes_the_rest_from_its_box() {
    let tile = |(attrs, drawn): (&str, (f32, f32)), size: &str| {
        let html = format!(
            r#"<body style="margin: 0"><div style="width: 100px; height: 300px;
            background: url(b.svg) no-repeat; background-size: {size}"></div>"#
        );
        let mut doc = Document::from_html("image_sizes.html", &html);
        doc.load_image("b.svg", svg(attrs).as_bytes()).unwrap();
        step(&mut doc, |_| {});
        let cmds = &doc.current().unwrap().display_list.cmds;
        let scale = cmds.iter().find_map(|c| match c {
            Cmd::PushTransform([x, _, _, y, ..]) => Some((x, y)),
            _ => None,
        });
        let (x, y) = scale.unwrap_or_else(|| panic!("{attrs} {size}: {cmds:?}"));
        ((x * drawn.0).round(), (y * drawn.1).round())
    };
    // Each with the size it's drawn at before it's scaled to its tile.
    let images = [
        (r#"width="8""#, (8.0, 150.0)),
        (r#"height="20""#, (300.0, 20.0)),
        (
            r#"width="8" viewBox="0 0 40 10" preserveAspectRatio="none""#,
            (8.0, 2.0),
        ),
    ];
    for (size, wants) in [
        ("auto", [(8.0, 300.0), (100.0, 20.0), (8.0, 2.0)]),
        // With no shape to keep, all of the box is both the most that fits and the least that covers.
        ("contain", [(100.0, 300.0), (100.0, 300.0), (100.0, 25.0)]),
        ("cover", [(100.0, 300.0), (100.0, 300.0), (1200.0, 300.0)]),
        ("12px auto", [(12.0, 300.0), (12.0, 20.0), (12.0, 3.0)]),
        ("auto 32px", [(8.0, 32.0), (100.0, 32.0), (128.0, 32.0)]),
        ("12px 32px", [(12.0, 32.0), (12.0, 32.0), (12.0, 32.0)]),
    ] {
        for (attrs, want) in images.into_iter().zip(wants) {
            assert_eq!(tile(attrs, size), want, "{attrs:?} {size}");
        }
    }
}
