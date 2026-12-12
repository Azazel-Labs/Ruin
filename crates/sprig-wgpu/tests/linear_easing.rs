//! Clock-only piecewise-linear easing through the shared render core and paint shader.
use sprig_document::{Damage, Document, Viewport};
mod common;
use common::*;

#[test]
fn linear_curves_and_fill_discontinuities_match_cpu_without_rebuilding() {
    let mut gpu = gpu().expect("linear easing parity needs a GPU or software adapter");
    let vp = Viewport {
        width: 130.0,
        height: 100.0,
        auto_height: false,
    };
    for (i, curve) in [
        "linear(0, 1.5 30%, -.25 70%, 1)",
        "linear(0, .3 50%, .7 50%, 1)",
        "linear(0 0%, .5 0%, 1)",
        "linear(.2 20%, .8 80%)",
        "linear(.4)",
    ]
    .iter()
    .enumerate()
    {
        for direction in ["normal", "reverse"] {
            let html = format!(
                "<style>body{{margin:0;background:white}}div{{margin:22px;width:60px;height:40px;background:#c42;animation:change 1s {curve} 1s 1 {direction} both}}@keyframes change{{from{{background-color:#c42;opacity:.2;border-radius:0;box-shadow:1px 1px 1px 0 #239}}to{{background-color:#28c;opacity:1;border-radius:18px;box-shadow:4px 2px 3px 2px #b72}}}}</style><div></div>"
            );
            let mut doc = Document::from_html("linear.html", &html);
            doc.update(vp);
            assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
            let list = doc.current().unwrap().display_list.clone();
            gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
            for time in [0.0, 1.0, 1.25, 1.3, 1.5, 1.7, 1.75, 2.0, 2.5] {
                doc.set_time(time);
                assert_eq!(doc.update(vp), Damage::None);
                let frame = doc.current().unwrap().clone();
                gpu.renderer.set_time(time);
                assert!(
                    gpu.renderer.uploaded() <= 4,
                    "clock-only tracks must not upload points again"
                );
                let image = gpu.renderer.capture(&gpu.device, &gpu.queue, (130, 100));
                check(
                    &format!("linear-{i}-{direction}-{time}"),
                    &doc.render(&frame, 1.0),
                    &image,
                    1.0,
                );
            }
        }
    }
}

#[test]
fn long_curves_transition_patches_and_filter_bounds_match_fresh_frames() {
    let mut gpu = gpu().expect("linear easing parity needs a GPU or software adapter");
    let points = (0..67)
        .map(|i| format!("{} {}%", if i % 3 == 0 { 1.3 } else { -0.2 }, i as f32 * 100.0 / 66.0))
        .collect::<Vec<_>>()
        .join(",");
    let vp = Viewport {
        width: 120.0,
        height: 100.0,
        auto_height: false,
    };
    let html = format!(
        "<style>body{{margin:0;background:white}}div{{margin:30px;width:45px;height:35px;background:#37b;filter:blur(0px);border-radius:0;transition:filter 2s linear({points}),border-radius 2s linear(0,.8 40%,1)}}.changed{{filter:blur(4px);border-radius:15px}}</style><div id='a'></div>"
    );
    let mut doc = Document::from_html("linear-filter.html", &html);
    doc.update(vp);
    let list = doc.current().unwrap().display_list.clone();
    gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
    let a = doc.element_by_id("a").unwrap();
    doc.set_time(1.0);
    doc.set_attr(a, "class", Some("changed"));
    let damage = doc.update(vp);
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let list = &doc.current().unwrap().display_list.clone();
    match &damage {
        Damage::Paint(ranges) => {
            gpu.renderer
                .patch(&gpu.device, &gpu.queue, list, ranges, doc.engine_mut());
        }
        _ => gpu.renderer.prepare(&gpu.device, &gpu.queue, list, doc.engine_mut()),
    }
    for time in [1.0, 1.2, 1.5, 1.8, 2.0, 2.2, 2.7, 3.0, 3.2] {
        doc.set_time(time);
        let damage = doc.update(vp);
        if time < 3.0 {
            assert_eq!(damage, Damage::None);
        }
        // Keep the original GPU tracks after the document retires them: the shader must hold
        // the target value even when the curve's final output is not one.
        let frame = doc.current().unwrap().clone();
        gpu.renderer.set_time(time);
        let image = gpu.renderer.capture(&gpu.device, &gpu.queue, (120, 100));
        check(&format!("linear-filter-{time}"), &doc.render(&frame, 1.0), &image, 1.0);
    }
}
