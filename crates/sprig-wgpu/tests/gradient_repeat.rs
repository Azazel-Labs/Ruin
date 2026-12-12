//! Repeating hard stops must choose the same side on the CPU and shader, including fractional DPI.

use sprig_document::{Document, Viewport};
mod common;
use common::*;

#[test]
fn repeating_hard_stops_match_cpu_across_sizes_offsets_and_transforms() {
    let Some(mut gpu) = gpu() else {
        assert!(std::env::var_os("SPRIG_REQUIRE_GPU").is_none(), "GPU required");
        return;
    };
    for (case, gradient, extra) in [
        ("horizontal", "90deg,#e64 0px,#e64 9px,#39e 9px,#39e 18px", ""),
        ("vertical", "0deg,#e64 0px,#e64 9px,#39e 9px,#39e 18px", ""),
        ("negative", "90deg,#39e -9px,#39e 0px,#e64 0px,#e64 9px", ""),
        ("diagonal", "37deg,#e64 0px,#e64 9px,#39e 9px,#39e 18px", ""),
        ("fractional", "90deg,#e64 0px,#e64 4.5px,#39e 4.5px,#39e 9px", ""),
        (
            "transformed",
            "90deg,#e64 0px,#e64 9px,#39e 9px,#39e 18px",
            "transform:rotate(6deg)",
        ),
    ] {
        let html = format!(
            "<style>body{{margin:0;background:white}}div{{width:100%;height:150px;
             background:repeating-linear-gradient({gradient});{extra}}}</style><div></div>"
        );
        let mut doc = Document::from_html("repeat.html", &html);
        for width in [180.0, 317.0] {
            for scale in [1.0, 1.25, 1.5, 2.0] {
                let viewport = Viewport {
                    width,
                    height: 150.0,
                    auto_height: false,
                };
                compare(&format!("gradient-{case}-{width}"), &mut doc, &mut gpu, viewport, scale);
                assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
            }
        }
    }
}
