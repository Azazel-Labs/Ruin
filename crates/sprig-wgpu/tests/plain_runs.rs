//! Long runs of plain fills and glyphs are drawn with the small plain shader, and draw what the whole shader does:
//! rounded, translucent and faded fills, text, between items that need the whole shader.

use sprig_document::{Document, Viewport};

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
