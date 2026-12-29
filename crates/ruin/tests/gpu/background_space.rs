//! Spaced images/gradients share gap coverage across CPU and all GPU bindings.
use crate::common::*;
use ruin::document::{Document, ListChange, ScaledList, Viewport};

#[test]
fn spaced_tiles_match_cpu_through_patches_resizing_and_scaling() {
    let Some(mut gpu) = gpu() else { return };
    let mut doc = Document::from_html(
        "background-space.html",
        include_str!("../../../../examples/background-space.html"),
    );
    doc.load_image(
        "hero-button.png",
        include_bytes!("../../../../examples/hero-button.png"),
    )
    .unwrap();
    let tiles = doc.element_by_id("tiles").unwrap();
    let vp = Viewport {
        width: 680.0,
        height: 340.0,
        auto_height: false,
    };
    for scale in [1.0, 1.5, 2.0] {
        let mut scaled = ScaledList::new();
        for (i, css) in [
            "--repeat:space;--tw:31px;--th:23px",
            "--repeat:space;--tw:29px;--th:21px",
            "--repeat:repeat",
            "--repeat:space no-repeat;--tw:90px;--th:65px",
            "--repeat:space;--tw:40px;--th:31px",
            "--repeat:round space;--tw:36px;--th:27px",
            "--repeat:space;--tw:2.3px;--th:1.7px",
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
            check(&format!("background-space-{i}"), &cpu, &rendered, scale);
            assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
        }
    }
}
