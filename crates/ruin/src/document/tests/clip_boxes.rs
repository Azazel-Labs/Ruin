//! The boxes a `clip-path` is, or its shape is in, on boxes and on svg elements, and the shapes they hold.

use super::*;

fn open(css: &str, body: &str) -> Document {
    let doc = Document::from_html(
        "boxes.html",
        &format!("<html><head><style>body {{ margin: 0 }} {css}</style></head><body>{body}</body></html>"),
    );
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    doc
}

const VIEW: Viewport = Viewport {
    width: 400.0,
    height: 200.0,
    auto_height: false,
};

/// The rectangle that's drawn on a white page, of pixels at least half covered.
fn drawn(doc: &mut Document) -> [u32; 4] {
    doc.update(VIEW);
    let frame = doc.current().unwrap().clone();
    let image = doc.render_on_white(&frame, 1.0);
    let mut b = [u32::MAX, u32::MAX, 0, 0];
    for y in 0..200 {
        for x in 0..400 {
            if image.pixel(x, y)[0] < 128 {
                b = [b[0].min(x), b[1].min(y), b[2].max(x + 1), b[3].max(y + 1)];
            }
        }
    }
    b
}

/// A box whose border box is 100 by 80 from (50, 40), with an outline far around it.
const BOX: &str =
    "#a { position: absolute; left: 30px; top: 30px; margin: 10px 5px 15px 20px; width: 60px; height: 40px;
    border: solid #000; border-width: 4px 10px 6px 20px; padding: 10px 5px 20px; background: #000;
    outline: 90px solid #000; }";

#[test]
fn a_box_is_clipped_to_the_one_it_names() {
    for (name, want) in [
        ("margin-box", [30, 30, 155, 135]),
        ("border-box", [50, 40, 150, 120]),
        ("half-border-box", [60, 42, 145, 117]),
        ("padding-box", [70, 44, 140, 114]),
        ("content-box", [75, 54, 135, 94]),
        ("fill-box", [75, 54, 135, 94]),
        ("stroke-box", [50, 40, 150, 120]),
        ("view-box", [50, 40, 150, 120]),
    ] {
        for clip in [
            name.to_owned(),
            format!("inset(0) {name}"),
            format!("{name} polygon(0 0, 100% 0, 100% 100%, 0 100%)"),
            format!("{name} shape(from 0 0, hline to 100%, vline to 100%, hline to 0)"),
        ] {
            let css = format!("{BOX} #a {{ clip-path: {clip} }}");
            assert_eq!(drawn(&mut open(&css, "<div id=\"a\"></div>")), want, "{clip}");
        }
    }
}

#[test]
fn a_box_alone_has_its_rounded_corners() {
    let at = |clip: &str, x: u32, y: u32| {
        let css = format!("{BOX} #a {{ border-radius: 24px; clip-path: {clip} }}");
        let mut doc = open(&css, "<div id=\"a\"></div>");
        doc.update(VIEW);
        let frame = doc.current().unwrap().clone();
        doc.render_on_white(&frame, 1.0).pixel(x, y)[0] < 128
    };
    // Within 24px corners, 30px of them cut on the diagonal; a shape in the box has none.
    assert!(!at("border-box", 52, 42) && at("border-box", 60, 50));
    // Cut along a bevel or a notch, where the corners are shaped.
    assert!(!at("border-box; corner-shape: bevel", 60, 50) && at("border-box; corner-shape: bevel", 70, 60));
    assert!(!at("border-box; corner-shape: notch", 70, 60) && at("border-box; corner-shape: notch", 76, 66));
    assert!(at("inset(0) border-box", 52, 42));
    // Less inside the border, by each of its sides: 4px across and 20px down are left at the top left.
    assert!(!at("padding-box", 70, 44) && at("padding-box", 75, 60));
    // Nothing is left of them inside the padding.
    assert!(at("content-box", 75, 54));
    // More outside a margin.
    assert!(!at("margin-box", 35, 33) && at("margin-box", 45, 42));
}

#[test]
fn a_margin_box_follows_a_percentage_of_what_its_in() {
    let css = "#in { width: 200px; height: 200px; padding: 20px 0 0 20px }
        #a { margin: 5%; width: 50px; height: 50px; background: #000; outline: 90px solid #000; clip-path: margin-box }";
    let mut doc = open(css, "<div id=\"in\"><div id=\"a\"></div></div>");
    assert_eq!(drawn(&mut doc), [20, 20, 90, 90]);
}

const SVG: &str = "svg { position: absolute; left: 0; top: 0 }";

fn svg(shapes: &str) -> Document {
    open(SVG, &format!("<svg width=\"200\" height=\"200\">{shapes}</svg>"))
}

#[test]
fn an_svg_shape_is_clipped_to_its_bounds_its_stroke_or_its_viewport() {
    let rect = |clip: &str| {
        svg(&format!(
            "<rect x=\"60\" y=\"50\" width=\"80\" height=\"60\" stroke=\"#000\" stroke-width=\"20\" style=\"clip-path: {clip}\"/>"
        ))
    };
    let (fill, stroke) = ([60, 50, 140, 110], [50, 40, 150, 120]);
    for (name, want) in [
        ("fill-box", fill),
        ("content-box", fill),
        ("padding-box", fill),
        ("stroke-box", stroke),
        ("border-box", stroke),
        ("margin-box", stroke),
        ("half-border-box", stroke),
        ("view-box", stroke),
    ] {
        assert_eq!(drawn(&mut rect(name)), want, "{name}");
        assert_eq!(drawn(&mut rect(&format!("inset(0) {name}"))), want, "{name}");
    }
    // Its stroke's, when it says none.
    assert_eq!(drawn(&mut rect("inset(0)")), stroke);
    assert_eq!(drawn(&mut rect("inset(0 50% 0 0)")), [50, 40, 100, 120]);
    assert_eq!(drawn(&mut rect("inset(0 50% 0 0) fill-box")), [60, 50, 100, 110]);
    assert_eq!(drawn(&mut rect("inset(0 50% 0 0) view-box")), [50, 40, 100, 120]);
}

#[test]
fn a_groups_stroke_box_holds_what_it_strokes_where_that_is() {
    let group = |inside: &str| {
        drawn(&mut svg(&format!(
            "<g style=\"clip-path: inset(0 0 0 50%)\">{inside}</g>"
        )))
    };
    // From 20 to 120 across, moved by an attribute, by CSS about its own bounds, or by a use.
    let line = "x1=\"20\" y1=\"50\" x2=\"120\" y2=\"50\" stroke=\"#000\" stroke-width=\"20\"";
    assert_eq!(group(&format!("<line {line}/>")), [70, 40, 120, 60]);
    assert_eq!(
        group(&format!("<line {line} stroke-linecap=\"square\"/>")),
        [70, 40, 130, 60]
    );
    assert_eq!(
        group(&format!("<line {line} transform=\"translate(40 10)\"/>")),
        [110, 50, 160, 70]
    );
    let turned = "style=\"transform: rotate(90deg); transform-box: fill-box; transform-origin: center\"";
    assert_eq!(group(&format!("<line {line} {turned}/>")), [70, 0, 80, 100]);
    assert_eq!(
        group(&format!(
            "<defs><line id=\"l\" {line}/></defs><use href=\"#l\" x=\"10\"/>"
        )),
        [80, 40, 130, 60]
    );
}

#[test]
fn what_clips_in_a_clip_path_element_goes_through_its_css_transform() {
    let clipped = |css: &str, inside: &str| {
        let page = format!(
            "<svg width=\"200\" height=\"200\"><defs><clipPath id=\"c\">{inside}</clipPath></defs>
             <rect width=\"200\" height=\"200\" clip-path=\"url(#c)\"/></svg>"
        );
        drawn(&mut open(&format!("{SVG} {css}"), &page))
    };
    let rect = "<rect id=\"r\" x=\"20\" y=\"40\" width=\"60\" height=\"20\"/>";
    assert_eq!(clipped("", rect), [20, 40, 80, 60]);
    assert_eq!(
        clipped("#r { transform: translate(10px, 5px) }", rect),
        [30, 45, 90, 65]
    );
    assert_eq!(
        clipped(
            "#r { transform: rotate(90deg); transform-box: fill-box; transform-origin: center }",
            rect
        ),
        [40, 20, 60, 80]
    );
    assert_eq!(
        clipped("#c { transform: translate(10px, 5px) }", rect),
        [30, 45, 90, 65]
    );
    let used = "<use href=\"#s\" x=\"10\" id=\"r\"/>";
    let page = |css: &str| {
        let page = format!(
            "<svg width=\"200\" height=\"200\"><defs><rect id=\"s\" x=\"20\" y=\"40\" width=\"60\" height=\"20\"/>
             <clipPath id=\"c\">{used}</clipPath></defs><rect width=\"200\" height=\"200\" clip-path=\"url(#c)\"/></svg>"
        );
        drawn(&mut open(&format!("{SVG} {css}"), &page))
    };
    assert_eq!(page(""), [30, 40, 90, 60]);
    assert_eq!(
        page("#r { transform: translateX(5px) } #s { transform: translateY(5px) }"),
        [35, 45, 95, 65]
    );
}

#[test]
fn a_radius_reaches_the_nearest_corner_or_the_farthest() {
    // A box of 40 by 30, whose corners are 50 apart; the circle is about its top left corner, or 10 inside its right.
    let circle = |clip: &str| {
        let css = format!(
            "#a {{ position: absolute; left: 100px; top: 80px; width: 40px; height: 30px; background: #000;
             outline: 90px solid #000; clip-path: {clip} }}"
        );
        drawn(&mut open(&css, "<div id=\"a\"></div>"))
    };
    assert_eq!(circle("circle(farthest-corner at 0 0)"), [50, 30, 150, 130]);
    assert_eq!(circle("circle(closest-corner at 50% 50%)"), [95, 70, 145, 120]);
    assert_eq!(
        circle("ellipse(farthest-corner closest-side at 0 50%)"),
        circle("ellipse(42.72px 15px at 0 50%)")
    );
}

#[test]
fn a_polygon_with_round_corners_draws_as_the_box_with_them() {
    let pixels = |clip: &str| {
        let css = format!("#a {{ width: 120px; height: 80px; background: #000; clip-path: {clip} }}");
        let mut doc = open(&css, "<div id=\"a\"></div>");
        doc.update(VIEW);
        let frame = doc.current().unwrap().clone();
        let image = doc.render_on_white(&frame, 1.0);
        (0..80 * 120)
            .map(|k| image.pixel(k % 120, k / 120)[0])
            .collect::<Vec<_>>()
    };
    let points = "0 0, 100% 0, 100% 100%, 0 100%";
    for (polygon, inset) in [
        ("round 30px", "30px"),
        ("round 9999px", "40px"),
        ("evenodd round 1em", "16px"),
    ] {
        let (a, b) = (
            pixels(&format!("polygon({polygon}, {points})")),
            pixels(&format!("inset(0 round {inset})")),
        );
        for (k, (a, b)) in a.iter().zip(&b).enumerate() {
            assert!(
                a.abs_diff(*b) <= 24,
                "{polygon} at ({}, {}): {a}, not {b}",
                k % 120,
                k / 120
            );
        }
    }
}

/// A clip in a box draws, as what the box is made of changes, as a fresh page does.
#[test]
fn each_step_draws_as_a_fresh_frame() {
    let mut doc = open(
        "@keyframes in { from { clip-path: circle(10% at 0 0) content-box } to { clip-path: circle(90% at 0 0) content-box } }
         @keyframes corners { from { clip-path: polygon(0 0, 100% 0, 100% 100%) } to { clip-path: polygon(round 20px, 0 50%, 100% 0, 100% 100%) } }
         @keyframes swap { from { clip-path: circle(40%) } to { clip-path: padding-box } }
         @keyframes turn { to { transform: rotate(80deg) } }
         .b { width: 80px; height: 30px; margin: 4px; padding: 6px; border: 3px solid #063; background: #3366cc }
         #in { animation: in 1s linear both } #corners { animation: corners 1s linear both }
         #swap { animation: swap 1s linear both }
         #m { clip-path: margin-box; outline: 30px solid red } #p { clip-path: padding-box; border-radius: 12px }
         #t { animation: turn 1s linear both; transform-box: fill-box; transform-origin: center }",
        "<div id=\"in\" class=\"b\">one</div><div id=\"corners\" class=\"b\">two</div><div id=\"swap\" class=\"b\">three</div>
         <div id=\"m\" class=\"b\">four</div><div id=\"p\" class=\"b\">five</div>
         <svg width=\"100\" height=\"60\"><defs><clipPath id=\"c\"><rect id=\"t\" x=\"10\" y=\"20\" width=\"60\" height=\"20\"/></clipPath></defs>
         <rect id=\"s\" x=\"10\" y=\"10\" width=\"40\" height=\"30\" stroke=\"red\" stroke-width=\"6\" style=\"clip-path: circle(50%)\"/>
         <rect width=\"90\" height=\"50\" fill=\"green\" clip-path=\"url(#c)\"/></svg>",
    );
    doc.update(viewport());
    for k in 1..=12 {
        step(&mut doc, |d| d.set_time(f64::from(k) * 0.09));
    }
    for (id, styles) in [
        (
            "m",
            &[
                "margin: 4px 4px 20px",
                "margin: 4px 30px 20px 4px",
                "margin: 10%",
                "clip-path: content-box",
            ][..],
        ),
        (
            "p",
            &[
                "padding: 2px 10px",
                "border-width: 9px",
                "border-radius: 2px",
                "clip-path: none",
                "clip-path: border-box",
            ],
        ),
        (
            "s",
            &[
                "clip-path: circle(50%); stroke-width: 12",
                "clip-path: circle(50%) fill-box",
                "clip-path: view-box",
            ],
        ),
        ("t", &["animation: none; transform: rotate(20deg)", "animation: none"]),
    ] {
        let node = doc.element_by_id(id).unwrap();
        for style in styles {
            step(&mut doc, |d| _ = d.set_attr(node, "style", Some(style)));
        }
    }
}
