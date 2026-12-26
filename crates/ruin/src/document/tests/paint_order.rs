//! `paint-order`: a shape's or text's stroke drawn under its fill, kept when it changes or its colors animate.

use super::*;

const VP: Viewport = Viewport {
    width: 120.0,
    height: 80.0,
    auto_height: false,
};

/// The color of the pixel at `x`, `y` of `doc`'s frame, brought up to date.
fn pixel(doc: &mut Document, x: u32, y: u32) -> [u8; 4] {
    doc.update(VP);
    let frame = doc.current().unwrap().clone();
    let image = doc.render(&frame, 1.0);
    let i = 4 * (y * image.width + x) as usize;
    image.pixels[i..i + 4].try_into().unwrap()
}

#[test]
fn a_shapes_stroke_goes_under_its_fill() {
    // The inner half of the 8px stroke, 2px inside the circle's edge.
    let page = |order: &str| {
        format!(
            r#"<html><head><style>body{{margin:0;background:white}} circle{{paint-order:{order}}}</style></head><body>
            <svg width="100" height="60" viewBox="0 0 100 60"><circle cx="30" cy="30" r="20" fill="blue"
            stroke="red" stroke-width="8"/></svg></body></html>"#
        )
    };
    let mut normal = Document::from_html("a.html", &page("normal"));
    normal.frame(VP);
    let mut under = Document::from_html("b.html", &page("stroke"));
    under.frame(VP);
    let [r, _, b, _] = pixel(&mut normal, 30, 12);
    assert!(r > 200 && b < 50, "the stroke is over the fill");
    let [r, _, b, _] = pixel(&mut under, 30, 12);
    assert!(r < 50 && b > 200, "the fill is over the stroke");
    // Outside the shape the stroke shows either way.
    assert!(pixel(&mut under, 30, 8)[0] > 200);
}

#[test]
fn the_attribute_and_named_layers_set_the_order() {
    let mut doc = Document::from_html(
        "a.html",
        r#"<html><head><style>body{margin:0;background:white} .back{paint-order:markers stroke}</style></head>
        <body><svg width="100" height="60" viewBox="0 0 100 60">
        <rect id="r" x="10" y="10" width="40" height="40" fill="blue" stroke="red" stroke-width="8"
        paint-order="stroke fill"/></svg></body></html>"#,
    );
    doc.frame(VP);
    assert!(pixel(&mut doc, 12, 30)[2] > 200, "the attribute draws the stroke first");
    let r = doc.element_by_id("r").unwrap();
    doc.set_attr(r, "paint-order", Some("fill"));
    doc.update(VP);
    let live = doc.current().unwrap().clone();
    assert_eq!(live.display_list, doc.frame(VP).display_list);
    assert!(
        pixel(&mut doc, 12, 30)[0] > 200,
        "`fill` alone puts the stroke after it"
    );
    doc.set_attr(r, "class", Some("back"));
    doc.update(VP);
    let live = doc.current().unwrap().clone();
    assert_eq!(live.display_list, doc.frame(VP).display_list);
    assert!(pixel(&mut doc, 12, 30)[2] > 200, "a rule over the attribute");
}

#[test]
fn invalid_orders_are_errors() {
    for value in ["fill fill", "stroke bogus", "normal stroke", "3px"] {
        let doc = Document::from_html(
            "a.html",
            &format!("<html><head><style>p{{paint-order:{value}}}</style></head><body><p>x</p></body></html>"),
        );
        assert!(
            doc.diagnostics().iter().any(|d| d.severity == Severity::Error),
            "`{value}` is invalid"
        );
    }
}

#[test]
fn outlined_text_strokes_under_its_glyphs_while_its_colors_animate() {
    let mut doc = Document::from_html(
        "a.html",
        r#"<html><head><style>body{margin:0}
        @keyframes tint{from{color:black}to{color:blue}}
        p{font-size:30px;-webkit-text-stroke:4px red;paint-order:stroke;animation:tint 1s linear both}
        </style></head><body><p>Hi <b>there</b></p></body></html>"#,
    );
    doc.frame(VP);
    for time in [0.0, 0.3, 0.6, 1.0] {
        doc.set_time(time);
        doc.update(VP);
        let live = doc.current().unwrap().clone();
        assert_eq!(live.display_list, doc.frame(VP).display_list, "fresh at {time}");
        let cmds = &live.display_list.cmds;
        let glyphs: Vec<f32> = cmds
            .iter()
            .filter_map(|c| match c {
                Cmd::Glyphs { stroke, .. } => Some(*stroke),
                _ => None,
            })
            .collect();
        assert!(!glyphs.is_empty());
        // Each run's stroke, then its fill.
        for pair in glyphs.chunks(2) {
            assert_eq!(pair, [4.0, 0.0], "at {time}");
        }
    }
}
