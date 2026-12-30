//! Fills and gradients whose boxes are squares rounded to circles draw the octagon around the circle, their quads no
//! bigger than its box: plain, moved, scaled unevenly, turned, flipped, with a radial gradient's own clear end
//! inside the circle, and the same as the CPU draws them.

use crate::common::*;
use ruin::document::{Document, Viewport};

/// Circles, then (with `{r}` 49%) boxes rounded short of circles, which draw their whole quads.
const ROUND: &str = r##"<html><head><style>
    body { margin: 0 }
    div { position: absolute; width: 180px; height: 180px; border-radius: {r} }
    #fill { left: 10.5px; top: 10.25px; background: #3a6ea5 }
    #linear { left: 215px; top: 12px; background: linear-gradient(30deg, #e64, #fc4 60%, #2a6); transform: translate(3.5px, 2px) }
    #radial { left: 420px; top: 15px; background: radial-gradient(#fff, #08f); transform: scale(1.2, 0.8) }
    #conic { left: 12px; top: 225px; background: conic-gradient(from 20deg, #e63946, #ffb703, #219ebc, #e63946);
        transform: rotate(30deg) }
    #grooves { left: 222.5px; top: 228px; background: repeating-radial-gradient(circle, #222 0 2px, #444 2px 3px);
        transform: rotate(-50deg) scale(0.9) }
    #flipped { left: 425px; top: 230px; background: rgba(200, 40, 120, 0.7); border-radius: 9999px;
        transform: scaleX(-1) rotate(20deg) }
    #glow { left: 600px; top: 120px; background: radial-gradient(circle, #f80, transparent 40%) }
</style></head><body>
    <div id="fill"></div><div id="linear"></div><div id="radial"></div><div id="conic"></div><div id="grooves"></div>
    <div id="flipped"></div><div id="glow"></div>
</body></html>"##;

#[test]
fn round_boxes_cut_to_their_circles_match_the_cpu() {
    let Some(mut gpu) = gpu() else {
        assert!(std::env::var_os("RUIN_REQUIRE_GPU").is_none(), "GPU required");
        return;
    };
    let viewport = Viewport {
        width: 800.0,
        height: 440.0,
        auto_height: false,
    };
    for scale in [1.0, 1.25, 2.0] {
        let mut fragments = [0; 2];
        for (i, r) in ["50%", "49%"].into_iter().enumerate() {
            let mut doc = Document::from_html("round-boxes.html", &ROUND.replace("{r}", r));
            compare(&format!("round-boxes-{r}@{scale}"), &mut doc, &mut gpu, viewport, scale);
            fragments[i] = gpu.renderer.core().frame_stats().fragments;
        }
        // An octagon round a circle is 17% smaller than the square round it, and the turned ones' quads are
        // bigger than that square.
        assert!(
            fragments[0] * 100 < fragments[1] * 85,
            "@{scale}x: {} fragments round, {} rounded short of round",
            fragments[0],
            fragments[1]
        );
    }
}
