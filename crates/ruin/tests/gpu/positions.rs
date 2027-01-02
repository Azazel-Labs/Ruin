//! Standard edge positions use the existing CPU/GPU paint paths, including incremental updates.
use crate::common::*;
use ruin::document::{Document, ListChange, ScaledList, Viewport};

#[test]
fn edge_positions_match_cpu_after_paint_and_clip_changes() {
    let Some(mut gpu) = gpu() else { return };
    let html = r#"<style>body {margin:0;background:white;font-size:10px}
    #stage {display:flex;flex-wrap:wrap;width:240px;--pos:left top}
    .tile {width:80px;height:60px}
    .bg {background:linear-gradient(90deg,red 50%,blue 50%) var(--pos) / 20px 10px no-repeat}
    .pic {object-fit:contain;object-position:var(--pos)}
    .rad {background:radial-gradient(circle at var(--pos),red 10px,blue 10px)}
    .conic {background:conic-gradient(at var(--pos),red 25%,blue 0)}
    .clip {background:red;clip-path:circle(20px at var(--pos))}
    .ellipse {background:blue;clip-path:ellipse(20px 10px at var(--pos))}
    </style><div id='stage'><div class='tile bg'></div><img class='tile pic' src='dot'>
    <div class='tile rad'></div><div class='tile conic'></div><div class='tile clip'></div><div class='tile ellipse'></div></div>"#;
    let mut doc = Document::from_html("positions.html", html);
    doc.load_image("dot", include_bytes!("../../../../examples/hero-button.png"))
        .unwrap();
    let stage = doc.element_by_id("stage").unwrap();
    let viewport = Viewport {
        width: 240.0,
        height: 120.0,
        auto_height: false,
    };
    for scale in [1.0, 2.0] {
        let mut scaled = ScaledList::new();
        for (i, position) in [
            "right 10px bottom 5px",
            "bottom -5px left 12px",
            "right 20% top 15%",
            "right 2em bottom 1rem",
            "right min(10%, 30px) bottom clamp(1px, 5%, 20px)",
            "center left",
        ]
        .iter()
        .enumerate()
        {
            doc.set_attr(stage, "style", Some(&format!("--pos:{position}")));
            let damage = doc.update(viewport);
            let frame = doc.current().unwrap().clone();
            match scaled.update(&frame.display_list, &damage, scale) {
                ListChange::Time(t) => _ = gpu.renderer.set_time(t),
                ListChange::Patch(list, ranges) => {
                    gpu.renderer
                        .patch(&gpu.device, &gpu.queue, list, ranges, doc.engine_mut());
                }
                ListChange::Splice(list, edit) => {
                    gpu.renderer
                        .splice(&gpu.device, &gpu.queue, list, edit, doc.engine_mut());
                }
                ListChange::Full(list) => gpu.renderer.prepare(&gpu.device, &gpu.queue, list, doc.engine_mut()),
            }
            let rendered = gpu.renderer.capture(
                &gpu.device,
                &gpu.queue,
                ((240.0 * scale) as u32, (120.0 * scale) as u32),
            );
            let cpu = doc.render(&frame, scale);
            check(&format!("position-{i}"), &cpu, &rendered, scale);
            assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
        }
    }
}
