//! `image-set()`: the picture a page shows on each density of screen, and the size it's drawn at.

use super::*;

const VP: Viewport = Viewport {
    width: 200.0,
    height: 100.0,
    auto_height: false,
};

fn picture(w: u32, h: u32, color: [u8; 3]) -> Arc<image::Image> {
    let [r, g, b] = color;
    let pixels = [r, g, b, 255].repeat((w * h) as usize);
    Arc::new(image::Image::from_rgba8(w, h, pixels).unwrap())
}

fn open(html: &str) -> Document {
    let doc = Document::from_html("sets.html", html);
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    doc
}

/// Updates `doc`, whose frame a fresh one matches.
fn update(doc: &mut Document) -> Frame {
    doc.update(VP);
    let live = doc.current().unwrap().clone();
    let fresh = doc.frame(VP);
    assert_eq!(live.display_list, fresh.display_list);
    live
}

#[test]
fn a_background_changes_with_the_screen_and_keeps_its_size() {
    let mut doc = open(
        r#"<html><head><style>body { margin: 0; background: white }
        #b { width: 100px; height: 50px; background: image-set("one.png" 1x, url(two.png) 2x,
             "three.webp" 3x type("image/webp"), "four.heic" 4x type("image/heic")) no-repeat }
        </style></head><body><div id="b"></div></body></html>"#,
    );
    assert_eq!(doc.wanted_images(), ["one.png", "two.png", "three.webp"]);
    doc.set_image("one.png", picture(20, 10, [255, 0, 0]));
    doc.set_image("two.png", picture(40, 20, [0, 255, 0]));
    doc.set_image("three.webp", picture(60, 30, [0, 0, 255]));
    let resolution = |d: f32| MediaResolution::dppx(d).unwrap();
    for (screen, color) in [
        (resolution(1.0), [255, 0, 0]),
        (resolution(2.0), [0, 255, 0]),
        (resolution(3.0), [0, 0, 255]),
        (resolution(1.5), [0, 255, 0]),
        (resolution(8.0), [0, 0, 255]),
        (resolution(0.5), [255, 0, 0]),
        (MediaResolution::INFINITE, [0, 0, 255]),
    ] {
        doc.set_media_resolution(screen);
        let frame = update(&mut doc);
        let shot = doc.render(&frame, 1.0);
        let at = |x: usize, y: usize| {
            let k = 4 * (y * shot.width as usize + x);
            [shot.pixels[k], shot.pixels[k + 1], shot.pixels[k + 2]]
        };
        assert_eq!(at(2, 2), color, "{screen:?}");
        assert_eq!(at(17, 7), color, "{screen:?}");
        assert_eq!(at(22, 5), [255; 3], "{screen:?}: as wide as at 1x");
        assert_eq!(at(10, 12), [255; 3], "{screen:?}: as high as at 1x");
    }
    // One that comes later is drawn as it comes.
    doc.set_media_resolution(resolution(2.0));
    update(&mut doc);
    doc.set_image("two.png", picture(40, 20, [255, 0, 255]));
    let frame = update(&mut doc);
    assert_eq!(doc.render(&frame, 1.0).pixels[..3], [255, 0, 255]);
}

#[test]
fn a_marker_is_as_big_as_its_picture_is_for_its_density() {
    let height = |image: &str| {
        let mut doc = open(&format!(
            "<html><head><style>body, ul {{ margin: 0 }}
             li {{ font-size: 10px; line-height: 10px; list-style: inside {image} }}</style></head>
             <body><ul><li id='a'></li></ul></body></html>"
        ));
        doc.set_image("small.png", picture(40, 30, [255, 0, 0]));
        doc.set_image("big.png", picture(80, 60, [255, 0, 0]));
        update(&mut doc);
        let a = doc.element_by_id("a").unwrap();
        doc.element_rect(a).unwrap().h
    };
    let big = height("url(big.png)");
    assert!(big > 60.0, "{big}");
    assert_eq!(height("image-set('small.png' 0.5x)"), big);
    // With no picture it can show, it's the text one.
    assert_eq!(height("image-set('small.png' type('image/heic')) disc"), height("disc"));
}

#[test]
fn a_border_image_is_cut_in_css_pixels() {
    let drawn = |source: &str| {
        let mut doc = open(&format!(
            "<html><head><style>body {{ margin: 0 }} #b {{ width: 90px; height: 50px; border: 8px solid red;
             border-image: {source} 8 fill round }}</style></head><body><div id='b'></div></body></html>"
        ));
        doc.set_image("small.png", picture(24, 24, [0, 255, 0]));
        doc.set_image("big.png", picture(48, 48, [0, 255, 0]));
        let frame = update(&mut doc);
        let pieces: Vec<_> = (frame.display_list.cmds.iter())
            .filter_map(|c| match c {
                Cmd::Image {
                    region, tile, shape, ..
                } => Some((*region, *tile, *shape)),
                _ => None,
            })
            .collect();
        assert_eq!(pieces.len(), 9, "{source}");
        pieces
    };
    let (small, big) = (drawn("url(small.png)"), drawn("image-set('big.png' 2x)"));
    for (s, b) in small.iter().zip(&big) {
        assert_eq!((s.1, s.2), (b.1, b.2));
        assert_eq!(s.0.map(|v| v * 2), b.0);
    }
}

#[test]
fn an_inline_style_and_a_variable_take_a_set() {
    let mut doc = open(
        r#"<html><head><style>body { margin: 0; background: white } div { width: 20px; height: 20px }
        #v { --at: 2x; background-image: image-set("a.png" 1x, "b.png" var(--at)) }</style></head>
        <body><div id="i" style="background: image-set('a.png' 1x, 'b.png' 2x)"></div><div id="v"></div></body></html>"#,
    );
    doc.set_image("a.png", picture(20, 20, [255, 0, 0]));
    doc.set_image("b.png", picture(40, 40, [0, 255, 0]));
    for (density, color) in [(1.0, [255, 0, 0]), (2.0, [0, 255, 0]), (1.0, [255, 0, 0])] {
        doc.set_media_resolution(MediaResolution::dppx(density).unwrap());
        let frame = update(&mut doc);
        let shot = doc.render(&frame, 1.0);
        for y in [10, 30] {
            let k = 4 * (y * shot.width as usize + 10);
            assert_eq!(shot.pixels[k..k + 3], color, "{density}, {y}");
        }
    }
}
