//! Radial gradients sized by a circle's radius or an ellipse's two radii (lengths or percentages), repeating or
//! not, draw on the GPU as on the CPU.

use ruin::document::{Document, Viewport};

use crate::common::*;

/// Explicit ellipse radii in percentages and lengths, a circle's radius with hard stops, and a repeating one.
#[test]
fn sized_radial_gradients_match_the_cpu_reference() {
    let Some(mut gpu) = gpu() else { return };
    let html = r#"<html><head><style>body { margin: 0; background: white }
        div { display: inline-block; width: 100px; height: 70px; margin: 2px }
        #a { background: radial-gradient(ellipse 70% 45% at 50% 30%, #e64, #39e) }
        #b { background: radial-gradient(60px 25px at 20px 30px, #fd2, #183 80%, white) }
        #c { background: radial-gradient(circle 30px, #c22 0 50%, #22c 50%) }
        #d { background: repeating-radial-gradient(circle 12px at 30% 60%, #e64 0 6px, #39e 6px 12px) }
        </style></head><body><div id="a"></div><div id="b"></div><div id="c"></div><div id="d"></div></body></html>"#;
    let mut doc = Document::from_html("radial-sizes.html", html);
    for scale in [1.0, 1.5] {
        compare(
            &format!("radial-sizes-{scale}"),
            &mut doc,
            &mut gpu,
            Viewport {
                width: 220.0,
                height: 150.0,
                auto_height: false,
            },
            scale,
        );
        assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    }
}
