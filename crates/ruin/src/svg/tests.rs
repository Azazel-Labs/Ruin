use super::*;
use crate::{Document, Viewport};

mod harder;

const PAGE: Viewport = Viewport {
    width: 200.,
    height: 100.,
    auto_height: false,
};

fn export(html: &str) -> (String, crate::Image) {
    let mut doc = Document::from_html("input.html", html);
    let frame = doc.frame(PAGE);
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let before = doc.render(&frame, 1.);
    let svg = doc.render_svg(&frame).unwrap();
    assert_eq!(svg, doc.render_svg(&frame).unwrap());
    assert_eq!(before, doc.render(&frame, 1.));
    assert!(!svg.contains("foreignObject"));
    (svg, before)
}

fn again(svg: &str) -> crate::Image {
    let html = format!("<style>body{{margin:0}}svg{{display:block}}</style><body>{svg}</body>");
    let mut doc = Document::from_html("export.html", &html);
    let frame = doc.frame(PAGE);
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    doc.render(&frame, 1.)
}

#[test]
fn layout_canvas_transforms_clips_borders_and_fades() {
    let (svg, original) = export(
        r#"<style>body{margin:0;background:#204060}
        section{display:flex;transform:translate(10px,8px);width:120px;height:56px;
        border:4px solid #fff;border-radius:12px;overflow:hidden}
        div{background:red;width:50%;height:100px}b{background:lime;flex:1;opacity:0.5}
        </style><body><section><div></div><b></b></section></body>"#,
    );
    assert!(svg.contains("viewBox=\"0 0 200 100\""));
    assert!(svg.contains("clipPath") && svg.contains("matrix("));
    assert!(!svg.contains("<image"));
    let back = again(&svg);
    for (x, y) in [(11, 9), (12, 24), (25, 22), (93, 35), (100, 90), (194, 15)] {
        assert_eq!(back.pixel(x, y), original.pixel(x, y), "{x} {y}");
    }
}

#[test]
fn shaped_text_is_portable_and_reuses_glyphs() {
    let (svg, original) = export("<style>body{margin:0;color:#4379ad;font:32px sans-serif}</style><body>AAA</body>");
    assert!(svg.contains("<path") && !svg.contains("<text") && !svg.contains("AAA"));
    assert_eq!(svg.matches("<use ").count(), 3);
    assert_eq!(svg.matches("<path id=").count(), 1);
    let back = again(&svg);
    let sum = |i: &crate::Image| i.pixels.as_chunks::<4>().0.iter().map(|p| u32::from(p[3])).sum::<u32>();
    let area = sum(&original);
    assert!(area > 10000 && area.abs_diff(sum(&back)) < area / 20);
    for (a, b) in original
        .pixels
        .as_chunks::<4>()
        .0
        .iter()
        .zip(back.pixels.as_chunks::<4>().0)
    {
        if a[3] == 255 && b[3] == 255 {
            assert_eq!(a, b);
        }
    }
}

#[test]
fn gradients_curves_evenodd_and_dashes_survive_a_round_trip() {
    let (svg, original) = export(
        r#"<style>body{margin:0;background:linear-gradient(90deg,red,blue)}</style><body>
        <svg width="200" height="100"><path d="M5 5H50V50H5Z M10 10V45H45V10Z" fill="lime" fill-rule="evenodd"/>
        <path d="M60 60Q110 0 160 60" fill="none" stroke="white" stroke-width="4"
        stroke-linecap="round" stroke-dasharray="8 4"/></svg></body>"#,
    );
    for attr in ["linearGradient", "Q110 0", "evenodd", "stroke-dasharray=\"8 4\""] {
        assert!(svg.contains(attr), "{attr} missing from {svg}");
    }
    let back = again(&svg);
    for (x, y) in [(1, 1), (7, 7), (25, 25), (100, 80), (198, 98)] {
        for (a, b) in original.pixel(x, y).into_iter().zip(back.pixel(x, y)) {
            assert!(a.abs_diff(b) <= 2, "{x} {y}: {a} vs {b}");
        }
    }
}

#[test]
fn bitmap_export_embeds_only_the_tinted_sprite() {
    use paint::{ImageFilter, RRect, Tile};
    let source = crate::image::Image::from_rgba8(2, 1, vec![255, 0, 0, 255, 0, 255, 0, 128]).unwrap();
    let list = DisplayList {
        size: (80., 40.),
        cmds: vec![Cmd::Image {
            image: source.into(),
            region: [1, 0, 1, 1],
            tint: [255, 100, 255, 128],
            tile: Tile {
                origin: [0., 0.],
                size: [80., 40.],
                repeat: [false; 2],
                gap: [0.; 2],
            },
            shape: RRect::new(Rect::new(0., 0., 80., 40.), [0.; 4]),
            filter: ImageFilter::Smooth,
            joins: [false; 4],
        }],
        ..Default::default()
    };
    let svg = render(&list, Document::new().engine_mut()).unwrap();
    let address = svg.split_once("href=\"").unwrap().1.split('"').next().unwrap();
    let png = crate::document::data_address(address).unwrap().unwrap();
    let sprite = crate::image::Image::decode(&png).unwrap();
    assert_eq!(sprite.size(), (1, 1));
    assert_eq!(sprite.rgba(0), &[0, 25, 0, 64]);
}

#[test]
fn export_uses_the_frame_clock_and_the_live_list() {
    let mut doc = Document::from_html(
        "animated",
        r#"<style>body{margin:0}
        @keyframes fade{to{opacity:0}}
        div{width:60px;height:30px;background:red;animation:fade 2s linear infinite}
        </style><body><div></div></body>"#,
    );
    doc.update(PAGE);
    doc.set_time(1.);
    doc.update(PAGE);
    let (frame, fonts) = doc.current_with_engine().unwrap();
    let svg = render(&frame.display_list, fonts).unwrap();
    let image = again(&svg);
    assert_eq!(image.pixel(10, 10), [255, 0, 0, 128]);
    let fresh = doc.frame(PAGE);
    assert_eq!(svg, doc.render_svg(&fresh).unwrap());
}

#[test]
fn svg_gradients_keep_their_spread_and_hard_stops() {
    let (svg, original) = export(
        r##"<body style="margin:0"><svg width="200" height="100">
        <defs><linearGradient id="g" x2="50%" spreadMethod="reflect">
        <stop offset=".5" stop-color="red"/><stop offset=".5" stop-color="blue"/></linearGradient></defs>
        <path d="M0 0H200V100H0Z" fill="url(#g)"/></svg></body>"##,
    );
    let back = again(&svg);
    assert!(svg.contains("reflect"));
    assert_ne!(original.pixel(10, 20), original.pixel(90, 20));
    for x in [10, 60, 90, 110, 170] {
        assert_eq!(back.pixel(x, 20), original.pixel(x, 20));
    }
}

#[test]
fn a_canvas_that_nothing_draws_shows_what_is_under_it() {
    let html =
        "<div style='background:teal;width:50px;height:50px'><canvas style='width:50px;height:50px'></canvas></div>";
    let mut doc = Document::from_html("canvas", html);
    let frame = doc.frame(PAGE);
    let svg = doc.render_svg(&frame).unwrap();
    assert!(svg.contains("#008080") && !svg.contains("<image"), "{svg}");
}
