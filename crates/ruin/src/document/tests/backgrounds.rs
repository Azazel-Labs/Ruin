use super::*;

/// The color at (x, y) of `doc`'s current frame, drawn at scale 1.
fn at(doc: &mut Document, x: u32, y: u32) -> [u8; 4] {
    {
        let frame = doc.current().unwrap().clone();
        doc.render(&frame, 1.0)
    }
    .pixel(x, y)
}

fn near(a: [u8; 4], b: [u8; 4]) -> bool {
    a.iter().zip(b).all(|(&a, b)| a.abs_diff(b) <= 2)
}

#[test]
fn clip_and_origin_boxes_place_and_cut_the_layers() {
    // A 10px transparent border and 10px padding around a 20px content box, at the page's corner.
    let mut doc = Document::from_html(
        "clip.html",
        "<body style='margin:0;background:white'><div id='b'></div></body>",
    );
    let b = doc.element_by_id("b").unwrap();
    let base = "width:20px;height:20px;padding:10px;border:10px solid transparent";
    // Border box, padding box and content box points.
    let (border, padding, content) = ((5, 25), (15, 25), (25, 25));
    for (css, want) in [
        ("background:#00aa00", [true, true, true]),
        ("background:#00aa00;background-clip:padding-box", [false, true, true]),
        ("background:#00aa00;background-clip:content-box", [false, false, true]),
        ("background:#00aa00 content-box", [false, false, true]),
        ("background:#00aa00 padding-box", [false, true, true]),
        (
            "background:linear-gradient(#00aa00,#00aa00);background-clip:content-box",
            [false, false, true],
        ),
        (
            "background:linear-gradient(#00aa00,#00aa00) padding-box content-box",
            [false, false, true],
        ),
    ] {
        let style = format!("{base};{css}");
        step(&mut doc, |d| _ = d.set_attr(b, "style", Some(&style)));
        assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
        for ((x, y), green) in [border, padding, content].into_iter().zip(want) {
            let want = if green { [0, 170, 0, 255] } else { [255; 4] };
            assert_eq!(at(&mut doc, x, y), want, "{css} at {x},{y}");
        }
    }
    // A 4px square of red placed at the origin box's corner, the rest of the box white.
    for (origin, corner) in [("border-box", 0), ("padding-box", 10), ("content-box", 20)] {
        let style = format!(
            "{base};background:linear-gradient(red,red) no-repeat white;background-size:4px 4px;\
             background-origin:{origin}"
        );
        step(&mut doc, |d| _ = d.set_attr(b, "style", Some(&style)));
        assert_eq!(at(&mut doc, corner + 1, corner + 1), [255, 0, 0, 255], "{origin}");
        assert_eq!(at(&mut doc, corner + 6, corner + 6), [255; 4], "{origin}");
    }
    // Right and bottom offsets, from the positioning area's far edges.
    let style = format!(
        "{base};background:linear-gradient(red,red) no-repeat white;background-size:4px 4px;\
         background-position-x:right 2px;background-position-y:bottom 3px"
    );
    step(&mut doc, |d| _ = d.set_attr(b, "style", Some(&style)));
    // The padding box's far corner is at 50, so the square spans 44..48 across and 43..47 down.
    assert_eq!(at(&mut doc, 45, 44), [255, 0, 0, 255]);
    assert_eq!(at(&mut doc, 49, 48), [255; 4]);
}

#[test]
fn blended_layers_mix_with_the_ones_under_them_and_not_the_page() {
    let mut doc = Document::from_html(
        "blend.html",
        "<body style='margin:0;background:blue'><div id='b' style='width:40px;height:40px'></div></body>",
    );
    let b = doc.element_by_id("b").unwrap();
    for (css, want) in [
        // Orange multiplied with cyan.
        (
            "background:linear-gradient(rgb(255,128,0),rgb(255,128,0)),rgb(0,255,255);background-blend-mode:multiply",
            [0, 128, 0, 255],
        ),
        // The top layer screens the one under it, which is drawn as it is.
        (
            "background:linear-gradient(rgb(0,0,255),rgb(0,0,255)),linear-gradient(red,red);\
             background-blend-mode:screen,normal",
            [255, 0, 255, 255],
        ),
        // With nothing under it in the element, a layer is drawn as it is: the page's blue isn't mixed in.
        (
            "background:linear-gradient(yellow,yellow);background-blend-mode:multiply",
            [255, 255, 0, 255],
        ),
        (
            "background:linear-gradient(red,red),white;background-blend-mode:difference",
            [0, 255, 255, 255],
        ),
    ] {
        let style = format!("width:40px;height:40px;{css}");
        step(&mut doc, |d| _ = d.set_attr(b, "style", Some(&style)));
        assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
        let got = at(&mut doc, 20, 20);
        assert!(near(got, want), "{css}: {got:?}");
        // Outside the element, the page.
        assert_eq!(at(&mut doc, 60, 20), [0, 0, 255, 255], "{css}");
    }
}

#[test]
fn backgrounds_clipped_to_text_show_only_through_the_glyphs() {
    let html = "<body style='margin:0;background:white;font-size:40px'>\
        <div id='b' style='width:300px;height:60px;color:transparent;background:#00aa00;background-clip:text'>\
        <span id='s'>WWW</span></div>\
        <p style='margin:0'><span id='i' style='color:transparent;background:#00aa00 text'>WWW</span> rest</p></body>";
    let mut doc = Document::from_html("text.html", html);
    step(&mut doc, |_| {});
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let green = |doc: &mut Document, y0: u32, y1: u32, x1: u32| {
        let image = {
            let frame = doc.current().unwrap().clone();
            doc.render(&frame, 1.0)
        };
        (y0..y1)
            .flat_map(|y| (0..x1).map(move |x| (x, y)))
            .filter(|&(x, y)| image.pixel(x, y)[1] > 120 && image.pixel(x, y)[0] < 100)
            .count()
    };
    // The glyphs show green, and much of the box around them stays white.
    let block = green(&mut doc, 0, 60, 300);
    assert!(block > 200 && block < 300 * 60 / 2, "{block} green pixels");
    assert_eq!(at(&mut doc, 290, 5), [255; 4]);
    let inline = green(&mut doc, 60, 100, 300);
    assert!(inline > 200 && inline < 300 * 40 / 2, "{inline} green pixels");
    // A change to the text draws the background through the new glyphs.
    let s = doc.element_by_id("s").unwrap();
    step(&mut doc, |d| _ = d.set_text(s, "W"));
    let fewer = green(&mut doc, 0, 60, 300);
    assert!(fewer > 50 && fewer < block / 2, "{fewer} green pixels, from {block}");
    // Layers of their own: one through the glyphs, one in the whole box.
    let b = doc.element_by_id("b").unwrap();
    step(&mut doc, |d| {
        _ = d.set_attr(
            b,
            "style",
            Some("width:300px;height:60px;color:transparent;background:linear-gradient(red,red),#00aa00;background-clip:border-box,text"),
        );
    });
    assert_eq!(at(&mut doc, 290, 5), [255, 0, 0, 255]);
    step(&mut doc, |d| {
        _ = d.set_attr(
            b,
            "style",
            Some("width:300px;height:60px;color:transparent;background:linear-gradient(red,red),#00aa00;background-clip:text,border-box"),
        );
    });
    assert_eq!(at(&mut doc, 290, 5), [0, 170, 0, 255]);
}

#[test]
fn fixed_and_local_backgrounds_scroll_as_fresh_frames_do() {
    let html = "<html><head><style>
        body { margin: 0; background: white }
        #list { height: 100px; width: 100px; overflow-y: scroll; scrollbar-width: none;
            background: linear-gradient(red, red) no-repeat; background-size: 100% 20px;
            background-attachment: local }
        #fixed { height: 400px; background: linear-gradient(#00aa00, #00aa00) no-repeat fixed;
            background-size: 30px 30px }
    </style></head><body><div id='list'><div id='fixed'></div></div></body></html>";
    let mut doc = Document::from_html("attach.html", html);
    step(&mut doc, |_| {});
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let list = doc.element_by_id("list").unwrap();
    // The fixed square sits at the viewport's corner; the local red band at the top of the content.
    assert_eq!(at(&mut doc, 10, 10), [0, 170, 0, 255]);
    assert_eq!(at(&mut doc, 50, 10), [255, 0, 0, 255]);
    assert_eq!(at(&mut doc, 50, 40), [255; 4]);
    for y in [10.0, 15.0, 120.0, 0.0, 300.0] {
        // Patched where it moved, not built again.
        let damage = step(&mut doc, |d| _ = d.scroll_to(list, (0.0, y)));
        assert!(matches!(damage, Damage::Paint(_) | Damage::None), "{y}: {damage:?}");
        let y = doc.scroll_offset(list).1;
        // The square stays put as the content scrolls under it, and the band moves with the content.
        assert_eq!(at(&mut doc, 10, 10), [0, 170, 0, 255], "{y}");
        let band = if y < 10.0 { [255, 0, 0, 255] } else { [255; 4] };
        assert_eq!(at(&mut doc, 50, 10), band, "{y}");
    }
    // As a scroll background, it moves with the content.
    let fixed = doc.element_by_id("fixed").unwrap();
    step(&mut doc, |d| {
        _ = d.set_attr(fixed, "style", Some("background-attachment:scroll"))
    });
    assert_eq!(at(&mut doc, 10, 10), [255; 4]);
    step(&mut doc, |d| _ = d.scroll_to(list, (0.0, 0.0)));
    assert_eq!(at(&mut doc, 10, 10), [0, 170, 0, 255]);
}

#[test]
fn layer_keywords_change_in_place_as_fresh_frames_do() {
    let mut doc = Document::from_html("live.html", LIVE);
    let a = doc.element_by_id("a").unwrap();
    for css in [
        "background-clip:content-box",
        "background:linear-gradient(red,blue) padding-box",
        "background:linear-gradient(red,blue),green;background-blend-mode:multiply",
        "background:linear-gradient(red,blue);background-blend-mode:screen;background-clip:text;color:transparent",
        "background-origin:border-box;background-image:linear-gradient(red,blue);background-size:5px 5px",
        "background-position-x:right 3px;background-image:linear-gradient(red,blue);background-size:5px 5px",
        "",
    ] {
        step(&mut doc, |d| _ = d.set_attr(a, "style", Some(css)));
        assert!(doc.diagnostics().is_empty(), "{css}: {:?}", doc.diagnostics());
    }
    // Text in a box clipped to it, changed and restyled.
    step(&mut doc, |d| {
        _ = d.set_attr(a, "style", Some("background-clip:text;color:transparent"))
    });
    let b = doc.element_by_id("b").unwrap();
    step(&mut doc, |d| _ = d.set_text(b, "everyone"));
    step(&mut doc, |d| _ = d.set_attr(b, "style", Some("font-size:30px")));
    step(&mut doc, |d| _ = d.set_attr(b, "style", Some("visibility:hidden")));
}
