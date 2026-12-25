//! `image-rendering`: how an image drawn at another size than its own is scaled.

use super::*;

/// Two pixels, red then blue.
fn pair() -> Arc<image::Image> {
    let px = [255, 0, 0, 255, 0, 0, 255, 255].to_vec();
    Arc::new(image::Image::from_rgba8(2, 1, px).unwrap())
}

#[test]
fn crisp_edges_never_blends_and_pixelated_blends_only_where_its_squares_meet() {
    // Two pixels drawn 25 wide: 12.5 each, not a whole number.
    let html = r#"<html><head><style>
        body { margin: 0 }
        img { display: block; width: 25px; height: 10px }
        #c { image-rendering: crisp-edges }
        #p { image-rendering: pixelated }
        #q { image-rendering: optimizeSpeed }
    </style></head><body>
        <img id="s" src="pair.png"><img id="c" src="pair.png"><img id="p" src="pair.png"><img id="q" src="pair.png">
    </body></html>"#;
    let mut doc = Document::from_html("pair.html", html);
    doc.update(viewport());
    step(&mut doc, |d| d.set_image("pair.png", pair()));
    let image = doc.render_on_white(&doc.current().unwrap().clone(), 1.0);
    let row = |y: u32| (0..25).map(|x| image.pixel(x, y)).collect::<Vec<_>>();
    let (red, blue) = ([255, 0, 0, 255], [0, 0, 255, 255]);
    let pure = |p: &[u8; 4]| *p == red || *p == blue;
    // `auto` blends across the middle.
    let smooth = row(5);
    assert!(smooth.iter().filter(|p| !pure(p)).count() > 4, "{smooth:?}");
    // `crisp-edges` (and the old `optimizeSpeed`) takes the pixel each one's center is in.
    for y in [15, 35] {
        let crisp = row(y);
        assert_eq!(crisp[..12], [red; 12], "{y}");
        assert_eq!(crisp[12..], [blue; 13], "{y}");
    }
    // `pixelated` scales by 13, the nearest whole number, then to 25: one pixel blends, halfway.
    let pixelated = row(25);
    assert_eq!(pixelated[..12], [red; 12]);
    assert_eq!(pixelated[13..], [blue; 12]);
    let mid = pixelated[12];
    assert!(
        (120..=136).contains(&mid[0]) && (120..=136).contains(&mid[2]),
        "{mid:?}"
    );
}

/// 40 by 20 pixels: red on the left half, blue on the right.
fn wide() -> Arc<image::Image> {
    let mut px = Vec::new();
    for _ in 0..20 {
        for x in 0..40 {
            px.extend_from_slice(if x < 20 { &[255, 0, 0, 255] } else { &[0, 0, 255, 255] });
        }
    }
    Arc::new(image::Image::from_rgba8(40, 20, px).unwrap())
}

#[test]
fn object_fit_scales_down_as_contain_or_cover_and_object_position_counts_from_any_edge() {
    let html = r#"<html><head><style>
        body { margin: 0 }
        img { display: block; width: 20px; height: 40px }
        #c { object-fit: scale-down contain }
        #v { object-fit: cover scale-down }
        #p { width: 60px; height: 30px; object-fit: none; object-position: right 5px bottom 0 }
    </style></head><body>
        <img id="c" src="wide.png"><img id="v" src="wide.png"><img id="p" src="wide.png">
    </body></html>"#;
    let mut doc = Document::from_html("fit.html", html);
    doc.update(viewport());
    step(&mut doc, |d| d.set_image("wide.png", wide()));
    let image = doc.render_on_white(&doc.current().unwrap().clone(), 1.0);
    let (white, red, blue) = ([255; 4], [255, 0, 0, 255], [0, 0, 255, 255]);
    // Contained: 20 by 10, centered down the box (y 15 to 25).
    assert_eq!(image.pixel(5, 10), white);
    assert_eq!(image.pixel(5, 20), red);
    assert_eq!(image.pixel(15, 20), blue);
    // Covered at most at its own size: 40 by 20 (y 50 to 70), centered, so only its middle shows.
    assert_eq!(image.pixel(5, 45), white);
    assert_eq!(image.pixel(5, 60), red);
    assert_eq!(image.pixel(15, 60), blue);
    // At its own size, 5px in from the right and on the bottom (x 15 to 55, y 90 to 110).
    assert_eq!(image.pixel(14, 100), white);
    assert_eq!(image.pixel(16, 100), red);
    assert_eq!(image.pixel(54, 100), blue);
    assert_eq!(image.pixel(56, 100), white);
    assert_eq!(image.pixel(30, 85), white);
}
