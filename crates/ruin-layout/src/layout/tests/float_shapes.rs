//! How lines follow a float's outline, and how much work many shapes take, counted rather than timed.

use std::sync::atomic::{AtomicUsize, Ordering};

use super::*;
use crate::flow::REACHES;
use crate::layout::{ImageRows, OpaqueRows};
use crate::style::values::{BgImage, Color, LengthCtx};

/// Every image is a clear one, and how many pixels were looked at to say so.
#[derive(Debug, Default)]
struct Clear(AtomicUsize);

impl OpaqueRows for Clear {
    fn rows(&self, _: &BgImage, [w, h]: [f32; 2], _: Color, _: &LengthCtx, _: f32, most: f32) -> Option<ImageRows> {
        let (across, down) = (w.min(most) as usize, h.min(most) as usize);
        self.0.fetch_add(across * down, Ordering::Relaxed);
        Some(ImageRows {
            tall: h / down as f32,
            ends: vec![None; down],
        })
    }

    fn version(&self) -> usize {
        0
    }
}

/// Lays the page out: how many shapes were worked out, how many pixels of images were looked at, and how often a shape
/// was asked how far it reaches.
fn work(html: &str, css: &str) -> [usize; 3] {
    let vp = fixed(800.0, 600.0);
    let (tree, atoms, styles) = styled(html, css, vp);
    let mut engine = TextEngine::new();
    let images = Arc::new(Clear::default());
    let mut layouter = Layouter::default();
    layouter.set_opaque_rows(images.clone());
    let before = REACHES.get();
    layouter.layout(&tree, &atoms, &styles, &mut engine, vp, None);
    [
        layouter.built.as_ref().unwrap().boxes.float_shapes.worked_out,
        images.0.load(Ordering::Relaxed),
        REACHES.get() - before,
    ]
}

const CLEAR: &str = "i { float: left; width: 1000px; height: 1000px; \
                     shape-outside: linear-gradient(transparent, transparent) }";

#[test]
fn floats_alike_share_one_shape() {
    for n in [1, 40, 1600] {
        let [shapes, pixels, _] = work(&"<i></i>".repeat(n), CLEAR);
        assert_eq!(shapes, 1, "{n} floats");
        assert!(pixels <= 1000 * 1000, "{n} floats: {pixels}");
    }
    // Alike in size too, each styled on its own.
    let apart = |n: usize| -> String { (0..n).map(|k| format!("<i style='order: {k}'></i>")).collect() };
    assert_eq!(work(&apart(100), CLEAR)[0], 1);
}

#[test]
fn many_images_of_other_sizes_are_looked_at_less_closely() {
    let page = |n: usize| -> String {
        let float = |k| format!("<i style='width: {}px'></i>", 1000 + k);
        (0..n).map(float).collect()
    };
    let [shapes, few, _] = work(&page(16), CLEAR);
    assert_eq!(shapes, 16);
    assert!(few > 15_000_000);
    for n in [17, 64, 65, 300, 1600] {
        let [shapes, pixels, _] = work(&page(n), CLEAR);
        assert_eq!(shapes, n);
        assert!(pixels <= 1 << 24, "{n} floats: {pixels}");
    }
}

#[test]
fn a_paragraph_s_floats_add_to_its_stretches() {
    let points: String = (0..1000)
        .map(|k| format!(", {}% {}%", k % 2 * 100, k as f32 / 10.0))
        .collect();
    let css = format!("i {{ float: left; width: 9px; height: 900px; shape-outside: polygon(0 0{points}) }}");
    let reaches = |n: usize| {
        let [shapes, _, reaches] = work(&"<i></i>".repeat(n), &css);
        assert_eq!(shapes, 1);
        reaches
    };
    let (some, many) = (reaches(100), reaches(1000));
    // Each float's stretches are worked out as it's placed, and again only as there come to be so many shapes that
    // each has to be followed less closely.
    assert!(some < 20_000 && many < 60_000, "{some} {many}");
}

#[test]
fn paragraphs_ask_only_the_floats_they_are_beside() {
    let points: String = (0..1000)
        .map(|k| format!(", {}% {}%", k % 2 * 100, k as f32 / 10.0))
        .collect();
    let reaches = |floats: &str, shape: &str, paragraphs: usize| {
        let css = format!("i {{ float: left; width: 9px; height: 99000px; shape-outside: {shape} }}");
        let [_, _, reaches] = work(&format!("{floats}{}", "<p>x</p>".repeat(paragraphs)), &css);
        reaches / paragraphs
    };
    let polygon = format!("polygon(0 0{points})");
    for shape in [&polygon, "circle()", "linear-gradient(#000, #000)"] {
        // Of 88 side by side in each of 12 rows, one is asked how far it reaches, up to three times.
        let many = reaches(&"<i></i>".repeat(1000), shape, 300);
        assert!(many <= 3 * 12, "{many}");
        // Each reaches further down than the one after it.
        let stairs: String = (0..80)
            .map(|k| format!("<i style='height: {}px'></i>", 99_000 - 900 * k))
            .collect();
        let many = reaches(&stairs, shape, 300);
        assert!(many <= 1024 + 80, "{many}");
        // Each is further down than the one before it, on the left and the right by turns. Those a paragraph isn't
        // beside have their widest known.
        let turns: String = (0..1100)
            .map(|k| format!("<i style='clear: both; float: {}'></i>", ["left", "right"][k % 2]))
            .collect();
        let many = reaches(&turns, shape, 300);
        assert!(many <= 2, "{many}");
        // One is followed line by line.
        let one = reaches("<i></i>", shape, 300);
        assert!(one <= 1024, "{one}");
    }
}

#[test]
fn a_taller_box_wrapped_off_the_line_does_not_push_it_away_from_a_round_float() {
    // The line breaker first tries both boxes. With the float beside a 36px line they no longer
    // fit together. At 24px the circle's edge reaches 60 + sqrt(60^2 - 36^2) = 108px.
    for (side, align, x) in [
        ("left", "left", 108.0),
        ("right", "right", 32.0),
        ("left", "center", 124.0),
        ("left", "justify", 108.0),
    ] {
        let css = format!(
            "main {{ width: 200px; line-height: 0; text-align: {align} }}
             i {{ float: {side}; width: 120px; height: 120px; shape-outside: border-box; border-radius: 50% }}
             b {{ display: inline-block; width: 60px; height: 24px }}
             #tall {{ height: 36px }}"
        );
        let p = page(
            "<main id='mainbox'><i></i><b id='short'></b><b id='tall'></b></main>",
            &css,
            fixed(240.0, 200.0),
        );
        let origin = p.by_id("mainbox").rect;
        let first = p.by_id("short").rect;
        assert!((first.x - origin.x - x).abs() < 0.01, "{side} {align}: {first:?}");
        assert_eq!(first.y, origin.y);
        assert_eq!(p.by_id("tall").rect.y, origin.y + 24.0);
    }
}

#[test]
fn a_taller_box_that_would_fit_again_keeps_the_narrower_line() {
    // 40 + 120 fits beside the first float alone, but a 60px line reaches the
    // second float and has just 120px available. Returning to 220px would undo the break.
    let p = page(
        "<main id='m'><i></i><i id='wide'></i><b id='a'></b><b id='b'></b></main>",
        "main { width:300px; line-height:20px }
         i { float:left; width:80px; height:20px }
         #wide { clear:left; width:180px; height:60px }
         b { display:inline-block; vertical-align:top; width:40px; height:20px }
         #b { width:120px; height:60px }",
        fixed(400.0, 200.0),
    );
    let origin = p.by_id("m").rect;
    assert_eq!(p.by_id("a").rect.x - origin.x, 180.0);
    assert_eq!(p.by_id("b").rect.y - origin.y, 20.0);
}
