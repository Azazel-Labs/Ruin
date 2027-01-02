//! A background under a border that hides it doesn't show along the border's edges, and shows where a border lets it.

use super::*;

const PAGE: &str = "<style>body{margin:0;background:white}#b{position:absolute;left:10px;top:10px;box-sizing:border-box;\
    width:100px;height:60px;border-radius:16px;background:#f00;border:3px solid black}</style><body><div id='b'></div></body>";

const VP: Viewport = Viewport {
    width: 120.0,
    height: 80.0,
    auto_height: false,
};

fn page(css: &str) -> Document {
    let mut doc = Document::from_html("bleed.html", PAGE);
    doc.set_image(
        "red",
        Arc::new(image::Image::from_rgba8(8, 8, [255, 0, 0, 255].repeat(64)).unwrap()),
    );
    let b = doc.element_by_id("b").unwrap();
    doc.set_attr(b, "style", Some(css));
    doc.update(VP);
    assert!(doc.diagnostics().is_empty(), "{css}: {:?}", doc.diagnostics());
    doc
}

/// How much redder than it should be a pixel of `doc`'s page comes to at most, at `scale`: than the average of those
/// it's made of, drawn many times as large, where no edge is in the wrong place by enough to matter.
fn too_red(doc: &mut Document, scale: f32) -> f32 {
    let times = (8.0 / scale) as u32;
    let frame = doc.current().unwrap().clone();
    let (image, large) = (doc.render(&frame, scale), doc.render(&frame, scale * times as f32));
    let red = |p: [u8; 4]| f32::from(p[0]) - f32::from(p[1]);
    let (w, h) = ((VP.width * scale) as u32, (VP.height * scale) as u32);
    let mut most = 0.0f32;
    for (x, y) in (0..h).flat_map(|y| (0..w).map(move |x| (x, y))) {
        let mut sum = 0.0;
        for (i, j) in (0..times).flat_map(|j| (0..times).map(move |i| (i, j))) {
            sum += red(large.pixel(x * times + i, y * times + j));
        }
        most = most.max(red(image.pixel(x, y)) - sum / (times * times) as f32);
    }
    most
}

/// A quarter of the background shows in a pixel half of which the border's edge covers, 64 of 255, when both are cut
/// there. Where a side with no border meets one with, the two edges do come together, over a pixel or two.
#[test]
fn a_background_does_not_bleed_past_a_border_that_hides_it() {
    for (css, most) in [
        ("", 4.0),
        ("border-width: 1px", 18.0),
        ("border-width: 1.5px", 8.0),
        ("border-width: 2px", 4.0),
        ("border-width: 12px", 4.0),
        ("border-width: 2px 6px 3px 10px", 8.0),
        ("border-width: 1px 6px 3px 1px", 18.0),
        ("border-left-width: 0", 45.0),
        ("border-width: 0 0 4px", 45.0),
        ("border-style: double; border-width: 9px", 8.0),
        ("border-style: outset", 4.0),
        ("background: url(red)", 4.0),
        ("background: url(red); border-width: 1px", 18.0),
        ("background: linear-gradient(#f00, #f00); border-width: 1px", 18.0),
        ("left: 10.4px; top: 10.7px", 8.0),
        ("left: 10.4px; top: 10.7px; border-radius: 0; border-width: 1px", 18.0),
        ("transform: rotate(7deg)", 8.0),
        ("box-shadow: inset 0 0 0 6px black", 8.0),
        (
            "box-shadow: inset 0 0 0 4px black; border-width: 2px 6px 3px 10px",
            18.0,
        ),
    ] {
        let mut doc = page(css);
        for scale in [1.0, 1.6] {
            let red = too_red(&mut doc, scale);
            assert!(red <= most, "{css} at {scale}: {red} too red");
        }
    }
}

/// Between dashes and dots, through a color that isn't opaque and in a double border's gap, it's there.
#[test]
fn a_background_shows_through_a_border_that_lets_it() {
    let border_box = Rect::new(10.0, 10.0, 100.0, 60.0);
    for css in [
        "border: 6px dashed black",
        "border: 6px dotted black",
        "border-top-style: dashed",
        "border: 6px solid rgb(0 0 0 / 0.5)",
        "border-left-color: transparent",
        "border: 6px solid black; border-image: linear-gradient(transparent, black) 1",
    ] {
        let doc = page(css);
        let fill = doc.current().unwrap().display_list.cmds.iter().find_map(|c| match c {
            Cmd::Fill {
                shape,
                paint: crate::paint::Paint::Solid(c),
                ..
            } if c.r == 1.0 && c.g == 0.0 => Some(shape.rect),
            _ => None,
        });
        assert_eq!(fill, Some(border_box), "{css}");
    }
    let shadowed = "border: 9px double black; box-shadow: inset 0 0 0 4px #00f";
    for (css, inside) in [
        ("border: 9px double black", [255, 0, 0, 255]),
        (shadowed, [0, 0, 255, 255]),
        (
            "border: 9px double black; background: linear-gradient(#f00, #f00)",
            [255, 0, 0, 255],
        ),
    ] {
        let mut doc = page(css);
        let frame = doc.current().unwrap().clone();
        let image = doc.render(&frame, 1.0);
        let down = [11, 14, 17, 20].map(|y| image.pixel(60, y));
        let black = [0, 0, 0, 255];
        assert_eq!(down, [black, [255, 0, 0, 255], black, inside], "{css}");
    }
}

/// Corners on their way from one radius to another round the background under a border of uneven sides as they would
/// if they stayed.
#[test]
fn moving_corners_round_the_background_under_the_border() {
    let css = "border-width: 2px 12px 3px 8px";
    let mut moving = Document::from_html(
        "moving.html",
        &PAGE.replace(
            "</style>",
            "@keyframes r{from{border-radius:0}to{border-radius:30px}}#b{animation:r 2s linear both}</style>",
        ),
    );
    let b = moving.element_by_id("b").unwrap();
    moving.set_attr(b, "style", Some(css));
    moving.update(VP);
    moving.set_time(1.0);
    moving.update(VP);
    let frame = moving.current().unwrap().clone();
    let mut still = page(&format!("{css}; border-radius: 15px"));
    let want = still.current().unwrap().clone();
    let (got, want) = (moving.render(&frame, 1.0), still.render(&want, 1.0));
    let off = got.pixels.iter().zip(&want.pixels).map(|(a, b)| a.abs_diff(*b)).max();
    assert!(off <= Some(2), "{off:?}");
}
