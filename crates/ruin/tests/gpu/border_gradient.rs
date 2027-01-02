//! Procedural gradient border slices share coverage across CPU and GPU bindings.
use crate::common::*;
use ruin::document::{Document, ListChange, ScaledList, Viewport};

#[test]
fn gradient_border_slices_match_cpu_through_patches_resizing_and_scaling() {
    let Some(mut gpu) = gpu() else { return };
    let mut doc = Document::from_html(
        "gradient-borders.html",
        include_str!("../../../../examples/gradient-borders.html"),
    );
    let tiles = doc.element_by_id("tiles").unwrap();
    let vp = Viewport {
        width: 720.0,
        height: 360.0,
        auto_height: false,
    };
    for scale in [1.0, 1.5, 2.0] {
        let mut scaled = ScaledList::new();
        for (i, css) in [
            "--slice:22%;--bw:8px;--repeat:stretch",
            "--slice:12.5%;--bw:6px 11px 9px 4px;--repeat:repeat",
            "--slice:20.5;--bw:auto;--repeat:round space",
            "--slice:35%;--bw:8px;--repeat:space",
            "--slice:5%;--bw:14px;--repeat:space",
            "--slice:80%;--bw:8px;--repeat:stretch",
            "--slice:20%;--bw:5.5px 9.25px;--repeat:stretch;transform:translate(.25px,.5px)",
        ]
        .into_iter()
        .enumerate()
        {
            doc.set_attr(tiles, "style", Some(css));
            let damage = doc.update(vp);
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
                ((vp.width * scale) as u32, (vp.height * scale) as u32),
            );
            let cpu = doc.render(&frame, scale);
            check(&format!("gradient-borders-{i}"), &cpu, &rendered, scale);
            assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
        }
    }
}
