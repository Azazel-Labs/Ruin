//! Discrete geometry changes travel through the normal document/render handoff.
use sprig_document::{Damage, Document, FrameDelta, Mirror, Viewport};
mod common;
use common::*;

#[test]
fn discrete_width_and_incompatible_pairs_match_cpu_after_delta_handoff() {
    let Some(mut gpu) = gpu() else { return };
    let html = r#"<style>body{margin:0;padding:20px;min-height:230px;background:white;font-size:24px}
    #p{-webkit-text-fill-color:transparent;-webkit-text-stroke:2px red;
        transition:-webkit-text-stroke-width 1s linear allow-discrete}
    #p.on{-webkit-text-stroke-width:6px} #large{font-size:56px}
    #cut{width:100px;overflow:hidden;white-space:nowrap;text-overflow:ellipsis}
    #box{width:55px;height:30px;background:blue;box-shadow:2px 2px 2px red;filter:blur(2px);
         transition:box-shadow 1s linear allow-discrete,filter 1s linear allow-discrete}
    #box.on{box-shadow:inset 3px 3px 1px green;filter:brightness(.5)}
    </style><body><div id='p'><span>Small</span><div id='large'>Ag</div><div id='cut'>Clipped words</div></div><div id='box'></div></body>"#;
    let vp = Viewport {
        width: 240.0,
        height: 230.0,
        auto_height: false,
    };
    let mut patches = 0;
    for scale in [1.0, 2.0] {
        let mut doc = Document::from_html("discrete", html);
        let mut mirror = Mirror::new();
        let mut delta = FrameDelta::new();
        let initial = doc.update(vp);
        doc.record_delta(&initial, scale, &mut delta);
        mirror.apply(&delta);
        gpu.renderer
            .prepare(&gpu.device, &gpu.queue, &mirror.list, &mut mirror.glyphs);
        doc.set_class(doc.element_by_id("p").unwrap(), "on", true);
        doc.set_class(doc.element_by_id("box").unwrap(), "on", true);
        for time in [0.0, 0.49, 0.5, 0.75, 1.1] {
            doc.set_time(time);
            let damage = doc.update(vp);
            doc.record_delta(&damage, scale, &mut delta);
            mirror.apply(&delta);
            match &damage {
                Damage::None => gpu.renderer.set_time(time),
                Damage::Paint(ranges) => {
                    if gpu
                        .renderer
                        .patch(&gpu.device, &gpu.queue, &mirror.list, ranges, &mut mirror.glyphs)
                    {
                        patches += 1;
                    } else {
                        gpu.renderer
                            .prepare(&gpu.device, &gpu.queue, &mirror.list, &mut mirror.glyphs);
                    }
                }
                _ => gpu
                    .renderer
                    .prepare(&gpu.device, &gpu.queue, &mirror.list, &mut mirror.glyphs),
            }
            let actual = gpu.renderer.capture(
                &gpu.device,
                &gpu.queue,
                ((vp.width * scale) as u32, (vp.height * scale) as u32),
            );
            let frame = doc.current().unwrap().clone();
            check(&format!("discrete-{time}"), &doc.render(&frame, scale), &actual, scale);
            let rebuilt = gpu
                .renderer
                .render_image(&gpu.device, &gpu.queue, &mirror.list, &mut mirror.glyphs);
            assert_eq!(actual, rebuilt, "incremental/rebuilt at {time}, scale {scale}");
        }
    }
    assert!(patches >= 2, "must exercise discrete geometry patches");
}
