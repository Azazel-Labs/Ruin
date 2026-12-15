//! Work the renderer skips draws what the CPU reference draws: clips that can't cut what's in them, patched as
//! what's in them moves out of them.
//!
//! Without a GPU the tests say so and pass.

use sprig_document::{Damage, Document, Viewport};

use crate::common::*;

/// Clips nested three deep on whole pixels, with boxes inside that overflow them, and a panel with a clip of its
/// own that moves.
const NESTED: &str = r##"<html><head><style>
    body { margin: 0; background: white }
    #app { position: absolute; inset: 0; overflow: hidden }
    #game { position: absolute; left: 10px; top: 10px; width: 300px; height: 200px; overflow: hidden }
    #scene { position: absolute; inset: 0; overflow: hidden; background: #234 }
    #wide { position: absolute; left: -40px; top: 20px; width: 400px; height: 30px;
        background: linear-gradient(90deg, #c33, #fc3) }
    #panel { position: absolute; left: 50px; top: 70px; width: 120px; height: 90px; overflow: hidden;
        background: #eee; font-size: 14px }
    #inner { position: absolute; left: -20px; top: 10px; width: 200px; height: 40px; background: #36c;
        border-radius: 6px }
</style></head><body><div id="app"><div id="game"><div id="scene">
    <div id="wide"></div><div id="panel"><div id="inner"></div>Cut off at the edge</div>
</div></div></div></body></html>"##;

/// The panel and what's in it moved by whole pixels and fractions, out past its clip and the clips around it,
/// and back: each move a patch, drawn as the CPU draws it, at whole and fractional scales.
#[test]
fn clips_skipped_then_moved_out_of_draw_what_the_cpu_draws() {
    let Some(mut gpu) = gpu() else { return };
    let viewport = Viewport {
        width: 320.0,
        height: 220.0,
        auto_height: false,
    };
    for scale in [1.0, 2.0, 1.25] {
        let mut doc = Document::from_html("plain-clips.html", NESTED);
        let panel = doc.element_by_id("panel").unwrap();
        let inner = doc.element_by_id("inner").unwrap();
        doc.set_translate(panel, Some((0.0, 0.0)));
        doc.set_translate(inner, Some((0.0, 0.0)));
        assert_eq!(doc.update(viewport), Damage::Full);
        let mut list = doc.current().unwrap().display_list.scaled(scale);
        gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
        let moves = [
            ((0.0, 0.0), (0.0, 0.0)),
            ((5.0, 3.0), (60.0, 0.0)),
            ((5.5, 3.25), (60.0, 0.0)),
            ((-80.0, 20.0), (-90.0, 30.0)),
            ((220.0, 150.0), (0.5, 0.0)),
            ((0.0, 0.0), (0.0, 0.0)),
        ];
        for (k, (p, i)) in moves.into_iter().enumerate() {
            if k > 0 {
                doc.set_translate(panel, Some(p));
                doc.set_translate(inner, Some(i));
                let Damage::Paint(ranges) = doc.update(viewport) else {
                    panic!("move {k}: expected a paint-only update")
                };
                list.patch_scaled(&doc.current().unwrap().display_list, &ranges, scale);
                assert!(
                    gpu.renderer
                        .patch(&gpu.device, &gpu.queue, &list, &ranges, doc.engine_mut()),
                    "move {k}: patched"
                );
                doc.give_back(ranges);
            }
            let size = (list.size.0.ceil() as u32, list.size.1.ceil() as u32);
            let image = gpu.renderer.capture(&gpu.device, &gpu.queue, size);
            let frame = doc.current().unwrap().clone();
            let cpu = doc.render(&frame, scale);
            check(&format!("plain-clips-{k}"), &cpu, &image, scale);
        }
    }
}
