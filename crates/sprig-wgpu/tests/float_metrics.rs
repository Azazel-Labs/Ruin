//! Mixed line metrics and inline objects share float exclusions on CPU and GPU.
use sprig_document::{Document, ListChange, ScaledList, Viewport};
mod common;
use common::*;

#[test]
fn float_metric_changes_match_cpu_and_fresh_gpu_frames() {
    let Some(mut gpu) = gpu() else { return };
    let mut doc = Document::from_html(
        "floats.html",
        include_str!("../../sprig-document/src/tests/data/float-metrics-browser.html"),
    );
    doc.add_font(
        "Ahem",
        include_bytes!("../../../conform/fonts/Ahem.ttf").to_vec(),
        Default::default(),
    );
    let vp = Viewport {
        width: 360.0,
        height: 420.0,
        auto_height: false,
    };
    for scale in [1.0, 1.5, 2.0] {
        let mut scaled = ScaledList::new();
        for (i, css) in [
            "",
            ".first,.second{display:none}",
            "",
            ".tall{font-size:30px;line-height:70px}",
            ".first{height:70px}.second{height:10px}",
            ".first,.second{float:right;clear:right}",
            "section{width:180px}",
            ".tall{vertical-align:bottom}",
            "",
        ]
        .into_iter()
        .enumerate()
        {
            doc.set_stylesheet(
                "mutation.css",
                &format!("body{{background:white}}section{{display:none}}#base,#box{{display:flow-root}}{css}"),
            );
            let damage = doc.update(vp);
            let frame = doc.current().unwrap().clone();
            match scaled.update(&frame.display_list, &damage, scale) {
                ListChange::Time(t) => gpu.renderer.set_time(t),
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
            check(&format!("float-metrics-{i}"), &cpu, &rendered, scale);
            let fresh = doc.frame(vp);
            let rebuilt = gpu.renderer.render_image(
                &gpu.device,
                &gpu.queue,
                &fresh.display_list.scaled(scale),
                doc.engine_mut(),
            );
            check(&format!("float-metrics-{i}-fresh"), &rendered, &rebuilt, scale);
            assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
        }
    }
}
