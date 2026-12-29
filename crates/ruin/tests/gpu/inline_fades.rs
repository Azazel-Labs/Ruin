//! Inline elements' opacity (their text, fragments, decorations, nested inlines and the boxes they hold faded,
//! still, transitioning, along keyframes and patched) draws on the GPU as on the CPU.

use ruin::document::{Damage, Document, Viewport};

use crate::common::*;

const VIEWPORT: Viewport = Viewport {
    width: 220.0,
    height: 150.0,
    auto_height: false,
};

/// A faded span across a line break (its fragments' backgrounds and borders, underline, shadow, outline, a nested
/// span and an inline-block it holds) and one whose opacity transitions or runs keyframes: still, from the clock
/// alone, and patched as classes turn on and off.
#[test]
fn inline_opacity_matches_the_cpu_reference() {
    let Some(mut gpu) = gpu() else { return };
    let html = r#"<html><head><style>
        body { margin: 4px; width: 200px; font-size: 16px; background: white; color: black }
        .f { background: #c00; border: 2px solid #00c; text-decoration: underline; text-shadow: 2px 2px 0 #0a0;
             outline: 2px solid #f80; transition: opacity 1s linear }
        .ib { display: inline-block; width: 24px; height: 12px; background: #0a0 }
        .on { opacity: 0.3 }
        .half { opacity: 0.5 }
        .keys { animation: out 1s linear forwards }
        @keyframes out { from { opacity: 1 } to { opacity: 0.2 } }
    </style></head><body>
        <p id="p">Lead <span class="f" id="s">words run over a line <b>bold</b>
        <span id="n">nested</span> <span class="ib half"></span></span> tail</p>
        <p>Box <span id="k" class="keys">around <span class="ib" style="background: #088"></span> it</span></p>
    </body></html>"#;
    let mut doc = Document::from_html("inline-fades.html", html);
    assert_eq!(doc.update(VIEWPORT), Damage::Full);
    let scale = 1.5;
    let mut list = doc.current().unwrap().display_list.scaled(scale);
    gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
    let (s, n) = (doc.element_by_id("s").unwrap(), doc.element_by_id("n").unwrap());
    // At each time, maybe a class turns on or off first.
    let steps: [(f64, Option<(bool, bool)>); 8] = [
        (0.0, Some((true, false))),
        (0.3, None),
        (0.6, None),
        (0.7, Some((false, true))),
        (1.0, None),
        (1.4, None),
        (2.0, Some((true, true))),
        (3.5, None),
    ];
    for (time, turn) in steps {
        doc.set_time(time);
        if let Some((on, nested)) = turn {
            doc.set_class(s, "on", on);
            doc.set_class(n, "half", nested);
        }
        match doc.update(VIEWPORT) {
            Damage::None => _ = gpu.renderer.set_time(doc.current().unwrap().display_list.time),
            Damage::Paint(ranges) => {
                let frame = doc.current().unwrap();
                list.patch_scaled(&frame.display_list, &ranges, scale);
                gpu.renderer
                    .patch(&gpu.device, &gpu.queue, &list, &ranges, doc.engine_mut());
            }
            Damage::Full | Damage::Splice(_) => {
                list = doc.current().unwrap().display_list.scaled(scale);
                gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
            }
        }
        let size = (list.size.0.ceil() as u32, list.size.1.ceil() as u32);
        let gpu_image = gpu.renderer.capture(&gpu.device, &gpu.queue, size);
        let frame = doc.current().unwrap().clone();
        check(
            &format!("inline-fade-{time}"),
            &doc.render(&frame, scale),
            &gpu_image,
            scale,
        );
    }
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
}
