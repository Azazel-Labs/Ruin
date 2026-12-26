//! The atlas of glyph and path masks is a texture array that grows a layer at a time, copying the layers it has: what a
//! page drew before it grew is still there after, and what's in the new layers draws as the CPU reference draws it.
//!
//! Without a GPU the tests say so and pass.

use ruin::document::{Document, Viewport};
use std::fmt::Write;

use crate::common::*;

/// `shapes` pictures, each in a clip path of its own whose mask is about 700 pixels square, in a row that overlaps, under
/// text that's there from the start.
fn page(shapes: usize) -> String {
    let mut html = String::from(
        r#"<html><head><style>body { margin: 0; background: #f4f0e8; font: 15px sans-serif } svg { display: block }
        </style></head><body><p>Words drawn before the atlas grew stay where they are in it.</p>
        <svg width="1200" height="720" viewBox="0 0 1200 720"><defs>"#,
    );
    for k in 0..shapes {
        let points: Vec<String> = (0..24)
            .map(|i| {
                let a = i as f32 * std::f32::consts::TAU / 24.0;
                let r = if i % 2 == 0 { 350.0 } else { 300.0 - 3.0 * k as f32 };
                format!("{:.1} {:.1}", 355.0 + r * a.cos(), 355.0 + r * a.sin())
            })
            .collect();
        _ = write!(
            html,
            r#"<clipPath id="c{k}"><path d="M{}Z"/></clipPath>"#,
            points.join("L")
        );
    }
    html += "</defs>";
    for k in 0..shapes {
        let color = ["#c33", "#36c", "#3a6", "#b80", "#639"][k % 5];
        _ = write!(
            html,
            r#"<g transform="translate({} 0)"><g clip-path="url(#c{k})"><rect width="710" height="710" fill="{color}"/></g></g>"#,
            k * 24
        );
    }
    html + "</svg><p>And words after it all.</p></body></html>"
}

#[test]
fn a_page_that_grows_the_atlas_keeps_what_it_drew() {
    let Some(mut gpu) = gpu() else { return };
    let viewport = Viewport {
        width: 1200.0,
        height: 800.0,
        auto_height: false,
    };
    let mut layers = Vec::new();
    // One renderer for them all: a page of a few masks, then ones of more, each drawing the text the first put in.
    for shapes in [1, 6, 14, 20, 3] {
        let mut doc = Document::from_html("layers.html", &page(shapes));
        // The same fonts in the same order: what's in the atlas is still right.
        compare(&format!("atlas-layers-{shapes}"), &mut doc, &mut gpu, viewport, 1.0);
        let stats = gpu.renderer.atlas_stats();
        assert!(!gpu.renderer.left_out(), "{shapes} shapes: {stats:?}");
        assert_eq!(stats.clears, 0, "{shapes} shapes: {stats:?}");
        layers.push(stats.layers);
    }
    eprintln!("layers: {layers:?}");
    assert!(layers[0] < layers[1] && layers[1] < layers[3], "{layers:?}");
    // It let go of nothing it drew: the last page needs few of them.
    assert_eq!(layers[3], layers[4], "{layers:?}");
}
