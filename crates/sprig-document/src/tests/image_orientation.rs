//! `image-orientation`: images shown upright by the orientation their file records (`from-image`), or as their
//! file stores them (`none`), in an `img`, a background, a border image and a list marker alike.

use super::*;

/// A 13 by 11 PNG whose EXIF orientation (6) turns it a quarter, upright 11 by 13.
fn turned() -> Vec<u8> {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../sprig-image/tests/fixtures/");
    std::fs::read(format!("{dir}orient6.png")).unwrap()
}

const PAGE: &str = r#"<html><head><style>
    body { margin: 0 }
    img { display: block }
    .stored { image-orientation: none }
    .bg { width: 40px; height: 40px; background: url(photo.png) no-repeat }
    .frame { width: 30px; height: 30px; border: 4px solid; border-image: url(photo.png) 3 }
    li { list-style-image: url(photo.png) }
</style></head><body>
    <img id="up" src="photo.png">
    <img id="as" class="stored" src="photo.png">
    <div id="bg" class="bg"></div>
    <div id="bg-as" class="bg stored"></div>
    <div id="frame" class="frame stored"></div>
    <ul class="stored"><li id="li">Item</li></ul>
</body></html>"#;

/// The images the frame draws, by their size and orientation, in order.
fn images(doc: &Document) -> Vec<((u32, u32), u8, [u32; 4])> {
    let frame = doc.current().unwrap();
    frame
        .display_list
        .cmds
        .iter()
        .filter_map(|c| match c {
            Cmd::Image { image, region, .. } => Some((image.size(), image.orientation(), *region)),
            _ => None,
        })
        .collect()
}

#[test]
fn none_shows_images_as_their_file_stores_them() {
    let mut doc = Document::from_html("orient.html", PAGE);
    doc.update(viewport());
    step(&mut doc, |d| d.load_image("photo.png", &turned()).unwrap());
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let rect = |d: &Document, id| {
        d.current()
            .unwrap()
            .layout
            .box_of(d.element_by_id(id).unwrap())
            .unwrap()
            .rect
    };
    // An img is as big as its image is shown: upright, or as stored.
    assert_eq!((rect(&doc, "up").w, rect(&doc, "up").h), (11.0, 13.0));
    assert_eq!((rect(&doc, "as").w, rect(&doc, "as").h), (13.0, 11.0));
    let drawn = images(&doc);
    let upright = ((11, 13), 6, [0, 0, 11, 13]);
    let stored = ((13, 11), 1, [0, 0, 13, 11]);
    assert_eq!(drawn[0], upright);
    assert_eq!(drawn[1], stored);
    assert_eq!(drawn[2], upright, "a background, from-image");
    assert_eq!(drawn[3], stored, "a background, none");
    // The border image's pieces are cut from the stored image; the marker inherits `none` from its list.
    assert!(
        drawn[4..].iter().all(|(size, o, _)| *size == (13, 11) && *o == 1),
        "{drawn:?}"
    );
    assert!(drawn.len() > 5, "the border's pieces and the marker draw: {drawn:?}");
}

#[test]
fn turning_orientation_on_and_off_matches_a_fresh_frame() {
    let mut doc = Document::from_html("orient.html", PAGE);
    doc.update(viewport());
    step(&mut doc, |d| d.load_image("photo.png", &turned()).unwrap());
    let up = doc.element_by_id("up").unwrap();
    let li = doc.element_by_id("li").unwrap();
    let size = |d: &Document| {
        let r = d.current().unwrap().layout.box_of(up).unwrap().rect;
        (r.w, r.h)
    };
    step(&mut doc, |d| _ = d.set_class(up, "stored", true));
    assert_eq!(size(&doc), (13.0, 11.0));
    step(&mut doc, |d| _ = d.set_class(up, "stored", false));
    assert_eq!(size(&doc), (11.0, 13.0));
    step(&mut doc, |d| {
        _ = d.set_attr(li, "style", Some("image-orientation: from-image"))
    });
    step(&mut doc, |d| d.remove_image("photo.png"));
    step(&mut doc, |d| d.load_image("photo.png", &turned()).unwrap());
    assert_eq!(size(&doc), (11.0, 13.0));
}

#[test]
fn the_pixels_shown_are_the_files_turned_or_not() {
    let page = r#"<html><head><style>body { margin: 0; background: white } img { display: block }</style></head>
        <body><img src="photo.png"><img src="photo.png" style="image-orientation: none"></body></html>"#;
    let mut doc = Document::from_html("pixels.html", page);
    doc.load_image("photo.png", &turned()).unwrap();
    doc.update(viewport());
    let frame = doc.current().unwrap().clone();
    let shown = doc.render(&frame, 1.0);
    let image = Arc::new(sprig_image::Image::decode(&turned()).unwrap());
    let encoded = image.as_encoded();
    let px = |img: &sprig_image::Image, x: u32, y: u32| {
        let at = ((y * img.width() + x) * 4) as usize;
        // Premultiplied, over the white page.
        let p = &img.rgba(0)[at..at + 4];
        [0, 1, 2].map(|c| p[c].saturating_add(255 - p[3]))
    };
    let on_page = |x: u32, y: u32| {
        let at = 4 * (y * shown.width + x) as usize;
        [shown.pixels[at], shown.pixels[at + 1], shown.pixels[at + 2]]
    };
    let close = |a: [u8; 3], b: [u8; 3]| a.iter().zip(b).all(|(&a, b)| a.abs_diff(b) <= 2);
    for (x, y) in [(1, 1), (9, 1), (1, 11), (5, 7)] {
        let (got, want) = (on_page(x, y), px(&image, x, y));
        assert!(close(got, want), "upright at {x}, {y}: {got:?}, not {want:?}");
    }
    for (x, y) in [(1, 1), (11, 1), (1, 9), (7, 5)] {
        let (got, want) = (on_page(x, 13 + y), px(&encoded, x, y));
        assert!(close(got, want), "as stored at {x}, {y}: {got:?}, not {want:?}");
    }
}

#[test]
fn image_orientation_takes_from_image_and_none_and_says_angles_are_out() {
    let page = r#"<html><head><style>
        .a { image-orientation: from-image } .b { image-orientation: none } .c { image-orientation: inherit }
        .d { image-orientation: 90deg flip } .e { image-orientation: sideways }
    </style></head><body><p class="a b c d e">x</p></body></html>"#;
    let mut doc = Document::from_html("parse.html", page);
    doc.update(viewport());
    let d = doc.diagnostics();
    assert_eq!(d.len(), 2, "{d:?}");
    assert!(
        d.iter()
            .any(|d| d.help.as_deref().is_some_and(|h| h.contains("deprecated"))),
        "{d:?}"
    );
}
