//! Masks of picture files and of several layers, on boxes and on an svg's elements: what `mask-composite` leaves of
//! them, where they're hit, and live changes to them the same as a fresh frame.

use super::*;
use crate::image::Image;

const VP: Viewport = Viewport {
    width: 200.0,
    height: 120.0,
    auto_height: false,
};

/// Half and full columns, half and full rows, a gap, and one that's by its luminance.
const LAYERS: [&str; 5] = [
    "linear-gradient(90deg, black 40px, transparent 0)",
    "linear-gradient(rgb(0 0 0 / 0.5) 40px, transparent 0)",
    "linear-gradient(90deg, transparent 20px, rgb(0 0 0 / 0.8) 0 60px, transparent 0)",
    "linear-gradient(white 20px, #808080 0 60px, black 0) luminance",
    "linear-gradient(black, black) 0 0 / 40px 40px repeat-x",
];

/// How much layer `k` shows at `(x, y)`.
fn layer(k: usize, x: u32, y: u32) -> f32 {
    let of = |on: bool, a: f32| if on { a } else { 0.0 };
    match k {
        0 => of(x < 40, 1.0),
        1 => of(y < 40, 0.5),
        2 => of((20..60).contains(&x), 0.8),
        3 if y < 20 => 1.0,
        3 => of(y < 60, 128.0 / 255.0),
        _ => of(y < 40, 1.0),
    }
}

const JOINS: [&str; 4] = ["add", "subtract", "intersect", "exclude"];

/// What joining `over` to `under` leaves.
fn join(how: usize, over: f32, under: f32) -> f32 {
    match how {
        0 => over + under * (1.0 - over),
        1 => over * (1.0 - under),
        2 => over * under,
        _ => over * (1.0 - under) + under * (1.0 - over),
    }
}

fn picture(w: u32, h: u32, color: impl Fn(u32, u32) -> [u8; 4]) -> Arc<Image> {
    let pixels = (0..w * h).flat_map(|i| color(i % w, i / w)).collect();
    Arc::new(Image::from_rgba8(w, h, pixels).unwrap())
}

/// Opaque on its left half.
fn half() -> Arc<Image> {
    picture(20, 20, |x, _| [200, 30, 60, if x < 10 { 255 } else { 0 }])
}

/// A black box and a black svg `rect`, each 80 by 80 and side by side, and an svg mask.
fn page(css: &str) -> Document {
    let mut doc = Document::from_html(
        "masks.html",
        &format!(
            "<style>body {{ margin: 0; display: flex; background: white }} svg {{ display: block }}
            #d {{ width: 80px; height: 80px; background: black }} {css}</style>
            <body id='body'><div id='d'></div><svg id='s' width='100' height='100'>
              <mask id='dot' maskContentUnits='objectBoundingBox'><rect width='1' height='0.5' fill='white'/></mask>
              <rect id='r' width='80' height='80'/></svg></body>"
        ),
    );
    assert_eq!(doc.diagnostics(), &[], "{css}");
    doc.set_image("half.png", half());
    doc.update(VP);
    doc
}

/// How much of the box shows at each of `at`, and of the svg's rect: the same, to a rounding.
fn shown(doc: &mut Document, at: &[(u32, u32)]) -> Vec<f32> {
    let frame = doc.current().unwrap().clone();
    let image = doc.render(&frame, 1.0);
    let of = |x, y| 1.0 - f32::from(image.pixel(x, y)[1]) / 255.0;
    let (a, b): (Vec<f32>, Vec<f32>) = at.iter().map(|&(x, y)| (of(x, y), of(x + 80, y))).unzip();
    assert!(near(&a, &b), "a box and a shape: {a:?} {b:?}");
    a
}

fn near(a: &[f32], b: &[f32]) -> bool {
    a.iter().zip(b).all(|(a, b)| (a - b).abs() < 0.015)
}

/// One point in each part the layers cut the box in.
fn points() -> Vec<(u32, u32)> {
    let mid = [10, 30, 50, 70];
    mid.iter().flat_map(|&y| mid.map(|x| (x, y))).collect()
}

#[test]
fn layers_join_as_mask_composite_says() {
    let points = points();
    for case in 0..120usize {
        // Two to five layers, in an order and with joins that the number picks.
        let count = 2 + case % 4;
        let which: Vec<(usize, usize)> = (0..count)
            .map(|k| ((case / 4 + k * (1 + case % 3)) % 5, (case * 7 + k * 5 + case / 9) % 4))
            .collect();
        let css: Vec<String> = (which.iter())
            .map(|&(l, how)| format!("{} {}", LAYERS[l], JOINS[how]))
            .collect();
        let css = format!("#d, #r {{ mask: {} }}", css.join(", "));
        let expected: Vec<f32> = (points.iter())
            .map(|&(x, y)| {
                let (&(last, _), over) = which.split_last().unwrap();
                (over.iter().rev()).fold(layer(last, x, y), |under, &(l, how)| join(how, layer(l, x, y), under))
            })
            .collect();
        let mut doc = page(&css);
        let got = shown(&mut doc, &points);
        assert!(near(&got, &expected), "{css}: {got:?}, not {expected:?}");
        // It's hit where some of it shows.
        for (&(x, y), v) in points.iter().zip(&expected) {
            let (d, r) = (doc.element_by_id("d"), doc.element_by_id("r"));
            let hit = |x| doc.hit_test(x as f32 + 0.5, y as f32 + 0.5);
            assert_eq!(
                (hit(x) == d, hit(x + 80) == r),
                (*v > 0.0, *v > 0.0),
                "{css} at {x}, {y}"
            );
        }
    }
}

#[test]
fn a_picture_masks_by_its_alpha_or_luminance() {
    let at = [(10, 10), (30, 10), (50, 10), (30, 70)];
    for (css, expected) in [
        ("url(half.png)", [0.0, 0.0, 0.0, 0.0]),
        ("url(half.png) 0 0 / 40px", [1.0, 0.0, 1.0, 0.0]),
        ("url(half.png) 0 0 / contain no-repeat", [1.0, 1.0, 0.0, 1.0]),
        ("url(half.png) 20px 0 / 40px 40px no-repeat", [0.0, 1.0, 0.0, 0.0]),
        ("image-set('half.png' 1x) 0 0 / 40px", [1.0, 0.0, 1.0, 0.0]),
        // 0.2125 of 200, 0.7154 of 30 and 0.0721 of 60.
        ("url(half.png) 0 0 / 40px luminance", [0.268, 0.0, 0.268, 0.0]),
        (
            "url(half.png) 0 0 / 40px intersect, linear-gradient(black 40px, transparent 0)",
            [1.0, 0.0, 1.0, 0.0],
        ),
        ("url(half.png) 0 0 / 40px, url(#dot)", [1.0, 1.0, 1.0, 0.0]),
        ("url(#dot) exclude, url(half.png) 0 0 / 40px", [0.0, 1.0, 0.0, 0.0]),
        ("none, url(half.png) 0 0 / 40px", [1.0, 0.0, 1.0, 0.0]),
        ("none intersect, url(half.png) 0 0 / 40px", [0.0; 4]),
        // One that isn't there has nothing in it.
        ("url(#gone), url(half.png) 0 0 / 40px", [1.0, 0.0, 1.0, 0.0]),
    ] {
        let mut doc = page(&format!("#d, #r {{ mask: {css} }}"));
        let got = shown(&mut doc, &at);
        if css == "url(half.png)" {
            // Its own size: every 20 pixels, of which these are just past the middle.
            assert_eq!(shown(&mut doc, &[(5, 5), (15, 5), (25, 5)]), [1.0, 0.0, 1.0]);
        }
        assert!(near(&got, &expected), "{css}: {got:?}, not {expected:?}");
    }
}

#[test]
fn a_mask_that_isnt_there_hides_a_box_but_not_a_shape() {
    for css in ["url(gone.png)", "url(#gone)"] {
        let mut doc = page(&format!("#d, #r {{ mask-image: {css} }}"));
        let frame = doc.current().unwrap().clone();
        let image = doc.render(&frame, 1.0);
        assert_eq!((image.pixel(40, 40)[1], image.pixel(120, 40)[1]), (255, 0), "{css}");
    }
}

#[test]
fn no_tint_reaches_a_mask() {
    let mut doc = page("#d, #r { image-tint: rgb(255 255 255 / 0.2); mask: url(half.png) 0 0 / 40px }");
    assert_eq!(shown(&mut doc, &[(10, 10)]), [1.0]);
}

#[test]
fn a_border_of_a_gradient_is_two_masks() {
    // The usual way to draw one: what's in the border box but not in the content box.
    let mut doc = page(
        "#d { box-sizing: border-box; padding: 4px; mask: linear-gradient(black, black) content-box exclude,
        linear-gradient(black, black) } #r { stroke: black; stroke-width: 0;
        mask: linear-gradient(black, black) 4px 4px / 72px 72px no-repeat exclude, linear-gradient(black, black) }",
    );
    assert_eq!(
        shown(&mut doc, &[(1, 40), (3, 3), (5, 5), (40, 40), (77, 40), (40, 78)]),
        [1.0, 1.0, 0.0, 0.0, 1.0, 1.0]
    );
    let (d, body) = (doc.element_by_id("d"), doc.element_by_id("body"));
    assert_eq!((doc.hit_test(2.0, 40.0), doc.hit_test(40.0, 40.0)), (d, body));
}

#[test]
fn an_svg_file_masks_all_around_with_no_clip() {
    // Each copy of an svg file is drawn by itself, and there's room for ever so many of these.
    let file = "data:image/svg+xml,%3Csvg xmlns=%22http://www.w3.org/2000/svg%22 width=%2210%22 height=%2210%22%3E%3Crect width=%225%22 height=%2210%22/%3E%3C/svg%3E";
    let mut doc = Document::from_html(
        "masks.html",
        &format!(
            "<body style='margin: 0; background: white'><div style=\"width: 40px; height: 40px; mask: url('{file}') no-clip\">
            <p style='margin: 0; width: 160px; height: 80px; background: black'></p></div></body>"
        ),
    );
    doc.load_images_with(|src| Err(format!("asked for {src}")));
    assert_eq!(doc.diagnostics(), &[]);
    doc.update(VP);
    let frame = doc.current().unwrap().clone();
    let image = doc.render(&frame, 1.0);
    let shows = [(2, 2), (7, 2), (142, 70), (147, 70)].map(|(x, y)| image.pixel(x, y)[1] == 0);
    assert_eq!(shows, [true, false, true, false]);
}

#[test]
fn many_layers_draw() {
    let layers = vec!["linear-gradient(black, black) exclude"; 41].join(", ");
    let mut doc = page(&format!("#d, #r {{ mask: {layers} }}"));
    // An odd number of them leaves it whole.
    assert_eq!(shown(&mut doc, &[(40, 40)]), [1.0]);
}

const MASKS: [&str; 14] = [
    "none",
    "url(half.png)",
    "url(gone.png)",
    "url(#dot)",
    "url(#gone)",
    "linear-gradient(black, transparent)",
    "linear-gradient(90deg, black, transparent) luminance",
    "url(half.png) 0 0 / 40px, url(#dot)",
    "url(#dot) subtract, url(half.png) 0 0 / 30px no-clip",
    "url(half.png) exclude, linear-gradient(black, transparent) 0 0 / 20px 20px round",
    "url(gone.png) intersect, url(half.png)",
    "none, none",
    "none, url(half.png)",
    "url(#dot) exclude, url(#gone) intersect, url(half.png) luminance, linear-gradient(black, transparent)",
];

#[test]
fn live_changes_to_masks_draw_as_a_fresh_frame() {
    let mut doc = page("#d.wide { width: 60px; padding: 3px } #r.wide { stroke: red; stroke-width: 6px }");
    let ids = ["d", "r"].map(|id| doc.element_by_id(id).unwrap());
    let dot = doc.element_by_id("dot").unwrap();
    let mut random = 0x2545_F491_4F6C_DD1Du64;
    let mut below = |n: usize| {
        random ^= random << 13;
        random ^= random >> 7;
        random ^= random << 17;
        (random >> 11) as usize % n
    };
    for _ in 0..300 {
        let (what, which, k) = (below(8), below(2), below(MASKS.len()));
        step(&mut doc, |d| match what {
            0 => d.remove_image("half.png"),
            1 => _ = d.set_image("half.png", half()),
            2 => _ = d.set_image("gone.png", picture(8, 8, |x, y| [0, 0, 0, ((x + y) * 16) as u8])),
            3 => d.remove_image("gone.png"),
            4 => _ = d.set_class(ids[which], "wide", k % 2 == 0),
            5 => _ = d.set_attr(dot, "maskContentUnits", (k % 2 == 0).then_some("objectBoundingBox")),
            _ => _ = d.set_attr(ids[which], "style", Some(&format!("mask: {}", MASKS[k]))),
        });
    }
}

#[test]
fn masks_of_pictures_and_layers_fade_into_each_other() {
    let doc = |rest: &str, from: &str, to: &str| {
        let mut doc = page(&format!(
            "@keyframes k {{ from {{ {from} }} to {{ {to} }} }}
            #d, #r {{ animation: k 1s linear both; mask-size: 40px 40px; {rest} }}"
        ));
        step(&mut doc, |d| _ = d.set_time(0.25));
        doc
    };
    let at = [(10, 10), (30, 10)];
    let full = "linear-gradient(black, black)";
    // A quarter of the way to all of it.
    let mut faded = doc("", "mask-image: url(half.png)", &format!("mask-image: {full}"));
    let got = shown(&mut faded, &at);
    assert!(near(&got, &[1.0, 0.25]), "{got:?}");
    for t in [0.5, 0.75, 1.0, 0.1] {
        step(&mut faded, |d| _ = d.set_time(t));
    }
    // Each of several layers fades into the one at its place.
    let both = "mask-composite: intersect";
    let two = |a: &str, b: &str| format!("mask-image: {a}, {b}");
    let mut faded = doc(both, &two("url(half.png)", full), &two(full, "url(half.png)"));
    let got = shown(&mut faded, &at);
    assert!(near(&got, &[1.0, 0.1875]), "{got:?}");
    step(&mut faded, |d| d.remove_image("half.png"));
    step(&mut faded, |d| _ = d.set_image("half.png", half()));
    // Where one is an svg's mask or none, they switch halfway.
    let mut faded = doc(both, &two("url(half.png)", full), &two("url(#dot)", full));
    let got = shown(&mut faded, &at);
    assert!(near(&got, &[1.0, 0.0]), "{got:?}");
    step(&mut faded, |d| _ = d.set_time(0.75));
    let got = shown(&mut faded, &at);
    assert!(near(&got, &[1.0, 1.0]), "{got:?}");
    // Their places and sizes move, layer by layer.
    let mut moved = doc(
        &format!("mask-image: {full}, {full}; mask-repeat: no-repeat"),
        "mask-position: 0 0, 60px 0; mask-size: 20px 80px",
        "mask-position: 40px 0, 60px 0; mask-size: 20px 80px, 20px 40px",
    );
    let got = shown(&mut moved, &[(5, 40), (15, 40), (25, 40), (35, 40), (70, 60), (70, 75)]);
    assert!(near(&got, &[0.0, 1.0, 1.0, 0.0, 1.0, 0.0]), "{got:?}");
    for t in [0.5, 0.9, 0.1] {
        step(&mut moved, |d| _ = d.set_time(t));
    }
}
