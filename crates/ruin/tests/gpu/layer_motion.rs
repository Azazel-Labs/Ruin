//! What moves in a layer as only the clock goes on, and a blended layer that fades.
use crate::common::*;
use ruin::document::{Damage, Document, Viewport};

/// What moves in a layer isn't cut to where it was as the layer was built, and a blended layer fades.
#[test]
fn a_layer_shows_what_moves_in_it_and_fades_blended() {
    let Some(mut gpu) = gpu() else { return };
    let html = "<html><head><style>body{margin:0;background:#cde}div{position:absolute}\
        .in{left:20px;top:20px;width:40px;height:30px;background:#28c;box-shadow:0 2px 6px #000;\
        animation:go 1s linear both}.over{left:10px;top:40px;width:20px;height:80px;background:#c42}\
        .mix{left:150px;top:10px;width:90px;height:90px;background:#a84;mix-blend-mode:multiply;\
        animation:out 1s linear both}@keyframes go{to{transform:translate(180px,90px) scale(1.5)}}\
        @keyframes out{to{opacity:0}}</style></head><body><div style='opacity:.6;isolation:isolate'>\
        <div class='in'></div><div class='over'></div></div><div class='mix'></div>\
        <div style='filter:blur(2px)'><div class='in' style='top:90px;animation-direction:reverse'></div></div></body>\
        </html>";
    let viewport = Viewport {
        width: 320.0,
        height: 200.0,
        auto_height: false,
    };
    let mut doc = Document::from_html("layers.html", html);
    doc.update(viewport);
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let list = doc.current().unwrap().display_list.clone();
    gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
    for (k, time) in [0.0, 0.3, 0.7, 1.0].into_iter().enumerate() {
        doc.set_time(time);
        assert_eq!(doc.update(viewport), Damage::None);
        let frame = doc.current().unwrap().clone();
        gpu.renderer.set_time(time);
        let image = gpu.renderer.capture(&gpu.device, &gpu.queue, (320, 200));
        check(&format!("layer-motion-{k}"), &doc.render(&frame, 1.0), &image, 1.0);
    }
}
