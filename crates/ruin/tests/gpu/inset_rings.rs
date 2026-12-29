//! Inset shadows draw a ring around their hole's middle, which they leave clear: less than a 512th of their color
//! is none. Light shadows over dark boxes (where a trace shows most), rounded holes, spreads, offsets, tiny and wide
//! blurs, moved and faded boxes, and an animated inset all draw what the CPU draws.

use ruin::document::{Damage, Document, Viewport};

use crate::common::*;

const HTML: &str = r#"<style>
body { margin: 0; background: #0b0d12 }
div { position: absolute; width: 150px; height: 110px; background: #10131a }
#a { left: 10px; top: 10px; box-shadow: inset 0 0 8px #fff }
#b { left: 180px; top: 10px; border-radius: 28px; box-shadow: inset 6px 8px 6px 4px #ffe8a0 }
#c { left: 350px; top: 10px; border-radius: 10px 40px; box-shadow: inset 0 0 0 9px #7cf, inset 0 0 6px #f0f8 }
#d { left: 10px; top: 140px; width: 300px; box-shadow: inset 0 -12px 10px -4px #fffc; transform: translate(3.5px, 2px) }
#e { left: 330px; top: 140px; width: 170px; height: 130px; border-radius: 50%;
     box-shadow: inset 0 0 40px 10px #fff; opacity: 0.7 }
#f { left: 10px; top: 270px; width: 60px; height: 40px; box-shadow: inset 0 0 25px #fff }
#g { left: 90px; top: 270px; width: 220px; height: 44px; animation: glow 2s linear infinite alternate }
@keyframes glow { from { box-shadow: inset 0 0 4px 2px #e64 } to { box-shadow: inset 4px 0 12px 6px #39e } }
</style><div id="a"></div><div id="b"></div><div id="c"></div><div id="d"></div><div id="e"></div><div id="f"></div>
<div id="g"></div>"#;

#[test]
fn inset_shadows_leave_their_middles_clear() {
    let Some(mut gpu) = gpu() else { return };
    let vp = Viewport {
        width: 520.0,
        height: 320.0,
        auto_height: false,
    };
    for scale in [1.0, 1.5, 2.0] {
        let mut doc = Document::from_html("insets.html", HTML);
        doc.update(vp);
        assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
        compare("inset-rings", &mut doc, &mut gpu, vp, scale);
        // Their rings leave the middles of the big holes out: the eight insets' quads cover 133180 page pixels, and
        // the wide blurs' holes have none.
        let stats = gpu.renderer.core().frame_stats();
        let shaded = stats.kinds[5].fragments as f32 / (scale * scale);
        assert!(shaded < 0.7 * 133180.0, "@{scale}x: {shaded} of 133180 shaded");
        // The animated one, along its animation, from the clock alone where it can be.
        let size = ((vp.width * scale).ceil() as u32, (vp.height * scale).ceil() as u32);
        for time in [0.25, 0.5, 1.0, 1.75] {
            doc.set_time(time);
            let damage = doc.update(vp);
            let frame = doc.current().unwrap().clone();
            let list = frame.display_list.scaled(scale);
            match damage {
                Damage::None => _ = gpu.renderer.set_time(time),
                Damage::Paint(ranges) => {
                    gpu.renderer
                        .patch(&gpu.device, &gpu.queue, &list, &ranges, doc.engine_mut());
                }
                _ => gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut()),
            }
            let image = gpu.renderer.capture(&gpu.device, &gpu.queue, size);
            check(
                &format!("inset-rings-{time}"),
                &doc.render(&frame, scale),
                &image,
                scale,
            );
        }
    }
}
