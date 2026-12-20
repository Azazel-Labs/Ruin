//! Long runs of plain fills, glyphs and gradients are drawn with the small plain shader, and draw what the whole
//! shader does: rounded, translucent and faded fills, text and gradients, between items that need the whole shader.

use ruin::document::{Document, Viewport};

use crate::common::*;

const HTML: &str = r#"<style>
body { margin: 0; background: #f4f0e8; font-size: 15px }
.big { position: absolute; left: 6px; top: 6px; width: 280px; height: 180px; background: #3a6ea5c0; border-radius: 14px }
.over { position: absolute; left: 30px; top: 40px; width: 220px; height: 120px; background: #fff8; opacity: 0.6 }
.grad { position: absolute; left: 120px; top: 100px; width: 150px; height: 80px;
        background: linear-gradient(90deg, #e64, #39e) }
.clip { position: absolute; left: 200px; top: 10px; width: 90px; height: 60px; overflow: hidden; border-radius: 12px }
.clip div { width: 200px; height: 200px; background: #2a2 }
p { position: absolute; left: 20px; top: 20px; margin: 0; color: #111 }
</style><div class="big"></div><div class="over"></div><p>Plain text over plain fills</p><div class="grad"></div>
<div class="clip"><div></div></div><div class="big" style="top: 120px; left: 40px; background: #a53a6e80"></div>"#;

#[test]
fn plain_runs_draw_what_the_whole_shader_does() {
    let Some(mut gpu) = gpu() else { return };
    let vp = Viewport {
        width: 300.0,
        height: 200.0,
        auto_height: false,
    };
    for scale in [1.0, 2.0] {
        let mut doc = Document::from_html("plain.html", HTML);
        doc.update(vp);
        assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
        compare("plain-runs", &mut doc, &mut gpu, vp, scale);
    }
}

/// Gradients sampled once a pixel draw plain too: linear ones of many stops (with a strip) and of two, radial ones
/// clear past their last stop, conic, tiled and repeating radial ones, rounded and translucent.
const GRADIENTS: &str = r#"<style>
body { margin: 0; background: #f4f0e8 }
div { position: absolute; width: 190px; height: 140px }
#a { left: 5px; top: 5px; background: linear-gradient(30deg, #e64, #fc2 20%, #2a6 45%, #39e 70%, #a3c) }
#b { left: 205px; top: 5px; background: linear-gradient(#123, #9ab); border-radius: 24px }
#c { left: 5px; top: 155px; background: radial-gradient(circle at 40% 40%, #e64, #fc28 60%, transparent 61%) }
#d { left: 205px; top: 155px; background: conic-gradient(from 20deg at 30% 60%, #e64, #39e, #2a6, #e64) }
#e { left: 100px; top: 80px; background: radial-gradient(#fff 30%, transparent 32%) 0 0 / 14px 14px; opacity: 0.8 }
#f { left: 60px; top: 120px; width: 280px; height: 60px;
     background: repeating-radial-gradient(circle, #3a6ea5, #fff8 6px, #3a6ea5 12px) }
</style><div id="a"></div><div id="b"></div><div id="c"></div><div id="d"></div><div id="e"></div><div id="f"></div>"#;

#[test]
fn plain_gradients_draw_what_the_whole_shader_does() {
    let Some(mut gpu) = gpu() else { return };
    let vp = Viewport {
        width: 400.0,
        height: 300.0,
        auto_height: false,
    };
    for scale in [1.0, 1.5, 2.0] {
        let mut doc = Document::from_html("plain-gradients.html", GRADIENTS);
        doc.update(vp);
        assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
        compare("plain-gradients", &mut doc, &mut gpu, vp, scale);
        // Every item of the page, the gradients with the canvas, plain: in one run, but for the radial one clear
        // past its last stop, which from 1.5x cuts off enough of its quad's corners to draw its octagon instead.
        let core = gpu.renderer.core();
        let n = core.instance_count();
        let mut runs = Vec::new();
        core.runs(0..n, &mut runs);
        use ruin::render::Shading::{Plain, Shaped};
        let plain = match scale > 1.0 {
            true => vec![(0..2, Plain), (2..3, Shaped), (3..n, Plain)],
            false => vec![(0..n, Plain)],
        };
        assert_eq!(runs, plain, "@{scale}x");
    }
}
