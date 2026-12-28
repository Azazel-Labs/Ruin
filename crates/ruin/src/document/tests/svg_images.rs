//! SVG files as images: `img` elements and backgrounds that name one draw its shapes, sized by its natural size,
//! and a live page that loads one, resizes it or hovers over it draws what a fresh build does.

use super::*;

const DOT: &str = r##"<?xml version="1.0"?>
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10"><circle cx="5" cy="5" r="5" fill="#00f"/></svg>"##;

const BADGE: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="40" height="20">
    <rect width="40" height="20" fill="#f00"/><text x="2" y="15" font-size="12" fill="#fff">Hi</text></svg>"##;

const PAGE: &str = r##"<html><head><style>
    body { margin: 0 }
    img { display: block }
    #sized { width: 40px; height: 40px }
    #wide { width: 80px; height: 40px }
    #tiles { width: 100px; height: 20px; background: url(dot.svg) 0 0 / 20px 20px repeat }
    #tiles:hover { background-color: #eee }
    .grow { width: 60px !important }
</style></head><body>
    <img id="sized" src="dot.svg"><img id="wide" src="dot.svg"><img id="badge" src="badge.svg">
    <div id="tiles"></div>
</body></html>"##;

fn rect(doc: &Document, id: &str) -> Rect {
    let n = doc.element_by_id(id).unwrap();
    doc.current().unwrap().layout.box_of(n).unwrap().rect
}

#[test]
fn svg_files_draw_as_shapes_at_any_size() {
    let mut doc = Document::from_html("svg.html", PAGE);
    step(&mut doc, |_| {});
    assert_eq!(doc.wanted_images(), ["dot.svg", "badge.svg"]);
    step(&mut doc, |d| d.load_image("dot.svg", DOT.as_bytes()).unwrap());
    step(&mut doc, |d| d.load_image("badge.svg", BADGE.as_bytes()).unwrap());
    assert!(doc.wanted_images().is_empty());
    assert!(
        doc.diagnostics().is_empty(),
        "{}",
        doc.render_diagnostics(&doc.diagnostics())
    );
    // Sized by its width and height, or its view box fitted in 300 by 150.
    assert_eq!(rect(&doc, "badge").w, 40.0);
    assert_eq!(rect(&doc, "badge").h, 20.0);
    // Shapes, not pixels: no image is drawn, and the text is outlines.
    let frame = doc.current().unwrap().clone();
    let cmds = &frame.display_list.cmds;
    assert!(!cmds.iter().any(|c| matches!(c, Cmd::Image { .. } | Cmd::Glyphs { .. })));
    assert!(cmds.iter().filter(|c| matches!(c, Cmd::Path { .. })).count() >= 2 + 2 + 5);

    let image = doc.render_on_white(&frame, 1.0);
    // A circle filling its 40 px square: blue in the middle, white in the corner.
    assert_eq!(image.pixel(20, 20), [0, 0, 255, 255]);
    assert_eq!(image.pixel(1, 1), [255, 255, 255, 255]);
    // In an 80 by 40 box it keeps its shape, centered: white at the sides, blue in the middle.
    let wide = rect(&doc, "wide");
    assert_eq!(image.pixel(wide.x as u32 + 40, wide.y as u32 + 20), [0, 0, 255, 255]);
    assert_eq!(image.pixel(wide.x as u32 + 5, wide.y as u32 + 20), [255, 255, 255, 255]);
    // The badge is red, with white text in it.
    let badge = rect(&doc, "badge");
    assert_eq!(image.pixel(badge.x as u32 + 35, badge.y as u32 + 3), [255, 0, 0, 255]);
    let text = (badge.x as u32 + 2..badge.x as u32 + 16).any(|x| image.pixel(x, badge.y as u32 + 10)[1] > 200);
    assert!(text, "the text is drawn");
    // Five dots across the tiled background.
    let tiles = rect(&doc, "tiles");
    for k in 0..5 {
        assert_eq!(
            image.pixel(tiles.x as u32 + 10 + 20 * k, tiles.y as u32 + 10),
            [0, 0, 255, 255]
        );
    }
}

#[test]
fn a_live_page_with_svg_images_draws_as_a_fresh_one() {
    let mut doc = Document::from_html("svg.html", PAGE);
    step(&mut doc, |_| {});
    step(&mut doc, |d| d.load_image("dot.svg", DOT.as_bytes()).unwrap());
    let tiles = doc.element_by_id("tiles").unwrap();
    step(&mut doc, |d| d.set_hovered(User::FIRST, Some(tiles)));
    step(&mut doc, |d| d.set_hovered(User::FIRST, None));
    let sized = doc.element_by_id("sized").unwrap();
    step(&mut doc, |d| _ = d.set_attr(sized, "class", Some("grow")));
    assert_eq!(rect(&doc, "sized").w, 60.0);
    // Another file under the same name, then pixels in its place, then nothing.
    step(&mut doc, |d| d.load_image("dot.svg", BADGE.as_bytes()).unwrap());
    assert_eq!(rect(&doc, "wide").h, 40.0);
    let red = image::Image::from_rgba8(1, 1, vec![255, 0, 0, 255]).unwrap();
    step(&mut doc, |d| d.set_image("dot.svg", Arc::new(red)));
    let frame = doc.current().unwrap();
    assert!(frame.display_list.cmds.iter().any(|c| matches!(c, Cmd::Image { .. })));
    step(&mut doc, |d| d.remove_image("dot.svg"));
    assert_eq!(rect(&doc, "badge").h, 0.0);
}

#[test]
fn what_an_svg_image_has_that_ruin_doesnt_draw_is_a_warning_where_its_named() {
    let mut doc = Document::from_html("svg.html", r#"<html><body><img src="odd.svg"></body></html>"#);
    let odd = r##"<svg xmlns="http://www.w3.org/2000/svg" width="10" height="10"><blink/><rect width="10" height="10"/></svg>"##;
    doc.load_images_with(|_| Ok(odd.as_bytes().to_vec()));
    let warnings: Vec<_> = doc
        .diagnostics()
        .into_iter()
        .filter(|d| d.code == "svg-image")
        .collect();
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    assert!(warnings[0].message.contains("blink"), "{}", warnings[0].message);
    // Loading it again doesn't say it twice.
    doc.load_image("odd.svg", odd.as_bytes()).unwrap();
    assert_eq!(doc.diagnostics().iter().filter(|d| d.code == "svg-image").count(), 1);
    // Markup that isn't an SVG file isn't an image.
    assert!(doc.load_image("none.svg", b"<html><p>no</p></html>").is_err());
}

#[test]
fn a_border_image_that_names_an_svg_file_says_it_isnt_drawn() {
    let page = r#"<html><head><style>div { border: 4px solid; border-image: url(frame.svg) 2 }</style></head>
        <body><div>x</div></body></html>"#;
    let mut doc = Document::from_html("svg.html", page);
    step(&mut doc, |d| d.load_image("frame.svg", DOT.as_bytes()).unwrap());
    let warnings: Vec<_> = doc
        .diagnostics()
        .into_iter()
        .filter(|d| d.code == "svg-image")
        .collect();
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    assert!(warnings[0].message.contains("border image"), "{}", warnings[0].message);
    let frame = doc.current().unwrap();
    assert!(
        !frame
            .display_list
            .cmds
            .iter()
            .any(|c| matches!(c, Cmd::Image { .. } | Cmd::PushTransform(_)))
    );
}

#[test]
fn an_svg_file_without_a_size_fits_a_background_and_a_list_marker() {
    let page = r#"<html><head><style>
        body { margin: 0 } #bg { width: 100px; height: 40px; background: url(dot.svg) no-repeat }
        ul { margin: 0; font-size: 20px; list-style-image: url(dot.svg) }
    </style></head><body><div id="bg"></div><ul><li>x</li></ul></body></html>"#;
    let mut doc = Document::from_html("svg.html", page);
    step(&mut doc, |d| d.load_image("dot.svg", DOT.as_bytes()).unwrap());
    let frame = doc.current().unwrap().clone();
    // Its view box's shape, as big as fits in the background's area: a 40 px circle at the left.
    let image = doc.render_on_white(&frame, 1.0);
    assert_eq!(image.pixel(20, 20), [0, 0, 255, 255]);
    assert_eq!(image.pixel(60, 20), [255, 255, 255, 255]);
    // In a 1em square as a marker: drawn 20 px wide, its 150 px natural size scaled to that.
    let scales: Vec<f32> = (frame.display_list.cmds.iter())
        .filter_map(|c| {
            if let Cmd::PushTransform(t) = c {
                Some(t[0])
            } else {
                None
            }
        })
        .collect();
    assert!(scales.iter().any(|&s| (s - 40.0 / 150.0).abs() < 1e-4), "{scales:?}");
    assert!(scales.iter().any(|&s| (s - 20.0 / 150.0).abs() < 1e-4), "{scales:?}");
}

#[test]
fn a_shape_longer_than_a_mask_is_drawn_whole() {
    // 3000 by 270 pixels: few enough for a mask, which may be no more than 2048 long.
    for (view, d, end) in [
        ((3000, 300), "M0 30Q750 0 1500 30T3000 30V300H0Z", (2990, 200)),
        ((300, 3000), "M30 0Q0 750 30 1500T30 3000H300V0Z", (200, 2990)),
    ] {
        let (w, h) = view;
        let html =
            format!("<style>body{{margin:0}}</style><svg width={w} height={h}><path d='{d}' fill='#00f'/></svg>");
        let mut doc = Document::from_html("long.html", &html);
        let frame = doc.frame(Viewport {
            width: w as f32,
            height: h as f32,
            auto_height: false,
        });
        assert_eq!(doc.render(&frame, 1.0).pixel(end.0, end.1), [0, 0, 255, 255], "{w}x{h}");
    }
}

/// So are what a long shape clips, and a wide stroke that makes a shape a little shorter longer than a mask.
#[test]
fn a_clip_and_a_stroke_longer_than_a_mask_are_drawn_whole() {
    for (what, (w, h), svg, at) in [
        (
            "clip",
            (3000, 300),
            "<clipPath id='c'><path d='M0 30Q750 0 1500 30T3000 30V300H0Z'/></clipPath>
             <rect width='3000' height='300' fill='#00f' clip-path='url(#c)'/>",
            (2990, 200),
        ),
        (
            "stroke",
            (2300, 400),
            "<path d='M150 200Q650 190 1100 200T2040 200' fill='none' stroke='#00f' stroke-width='300'
              stroke-linecap='square'/>",
            (2150, 200),
        ),
    ] {
        let html = format!("<style>body{{margin:0}}</style><svg width={w} height={h}>{svg}</svg>");
        let mut doc = Document::from_html("long.html", &html);
        let frame = doc.frame(Viewport {
            width: w as f32,
            height: h as f32,
            auto_height: false,
        });
        assert_eq!(doc.render(&frame, 1.0).pixel(at.0, at.1), [0, 0, 255, 255], "{what}");
    }
}
