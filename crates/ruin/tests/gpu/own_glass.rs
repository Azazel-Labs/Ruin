//! `backdrop-filter` on an element that draws in layers of its own, for its mask, its filter, its blend mode or several of
//! them: the GPU draws what the CPU reference draws, whole, patched and moving.

use crate::common::*;
use ruin::document::{Damage, Document, User, Viewport};

const VIEW: Viewport = Viewport {
    width: 610.0,
    height: 300.0,
    auto_height: false,
};

/// Glass over stripes, on elements that each have their own layers.
const PAGE: &str = r##"<!DOCTYPE html><html><head><style>
    body { margin: 0; height: 300px;
        background: repeating-linear-gradient(90deg, #000 0 10px, #fe0 10px 20px, #08f 20px 30px) }
    .g { position: absolute; width: 90px; height: 60px; backdrop-filter: blur(4px); color: #fff; font-size: 14px }
    b { display: block; width: 40px; height: 20px; background: rgb(255 0 80 / 0.6) }
    b:hover { background: rgb(0 255 80 / 0.6) }
    .fade { mask: linear-gradient(#000, transparent) }
    .r { border-radius: 14px }
</style></head><body>
<div class="g r fade" style="left: 10px; top: 10px">mask<b id="b"></b></div>
<div class="g r" style="left: 110px; top: 10px; filter: invert(1)">filter<b></b></div>
<div class="g" style="left: 210px; top: 10px; filter: blur(3px)">blur<b></b></div>
<div class="g" style="left: 310px; top: 10px; mix-blend-mode: difference">blend<b></b></div>
<div class="g" style="left: 410px; top: 10px; isolation: isolate; opacity: 0.5">group<b></b></div>
<div class="g fade" style="left: 510px; top: 10px; filter: drop-shadow(4px 4px 2px #000)">both<b></b></div>
<div class="g fade" style="left: 10px; top: 110px; filter: invert(1)">two<b></b></div>
<div class="g fade" style="left: 110px; top: 110px; mix-blend-mode: difference">two<b></b></div>
<div class="g fade" style="left: 210px; top: 110px; mix-blend-mode: multiply; filter: hue-rotate(90deg) blur(1px)">three<b></b></div>
<div class="g fade" style="left: 310px; top: 110px"><b style="backdrop-filter: invert(1); margin: 20px"></b></div>
<div class="g fade" style="left: 410px; top: 110px"><b style="mix-blend-mode: difference; margin: 20px"></b></div>
<div class="g fade" style="left: 510px; top: 110px"><b class="fade" style="backdrop-filter: invert(1); margin: 20px"></b></div>
<div class="g fade" style="left: 10px; top: 210px; opacity: 0.5">faded<b></b></div>
<div class="g fade" style="left: 110px; top: 210px; transform: rotate(8deg)">turned<b></b></div>
<div class="g fade" style="left: 210px; top: 210px; clip-path: circle(35px)">clipped<b></b></div>
<div class="g fade" style="left: 310px; top: 210px"></div>
<div style="position: absolute; left: 410px; top: 210px; opacity: 0.8; filter: blur(0.5px)">
    <div class="g fade">inside<b></b></div></div>
<div class="g fade" style="left: 560px; top: 250px; mix-blend-mode: difference">cut<b></b></div>
</body></html>"##;

#[test]
fn glass_in_its_own_layers_matches_the_cpu() {
    let Some(mut gpu) = gpu() else { return };
    let mut doc = Document::from_html("own-glass.html", PAGE);
    doc.update(VIEW);
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    for scale in [1.0, 1.5, 2.0] {
        compare("own-glass", &mut doc, &mut gpu, VIEW, scale);
    }
}

/// Every element's own transition or animation, with the glass's: the frames between are what the CPU draws, and what's
/// on it recolored meanwhile is too.
#[test]
fn glass_in_its_own_layers_moves_as_on_the_cpu() {
    let Some(mut gpu) = gpu() else { return };
    let moving = r##"<style>
        @keyframes fade { from { opacity: 1 } to { opacity: 0.2 } }
        @keyframes glass { from { backdrop-filter: blur(0px) } to { backdrop-filter: blur(5px) invert(1) } }
        @keyframes own { from { filter: none } to { filter: blur(3px) hue-rotate(90deg) } }
        @keyframes go { from { transform: none } to { transform: translate(13.5px, 6px) scale(1.2) } }
        @keyframes wide { from { mask-position: 0 0 } to { mask-position: 40px 10px } }
        .g { animation: 1s linear infinite alternate }
        .g:nth-of-type(5n + 1) { animation-name: glass }
        .g:nth-of-type(5n + 2) { animation-name: own }
        .g:nth-of-type(5n + 3) { animation-name: go }
        .g:nth-of-type(5n + 4) { animation-name: fade }
        .g:nth-of-type(5n) { animation-name: glass, own, wide }
    </style></head>"##;
    let html = PAGE.replace("</head>", moving);
    let scale = 1.5;
    let mut doc = Document::from_html("own-glass-moving.html", &html);
    doc.update(VIEW);
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let b = doc.element_by_id("b").unwrap();
    let list = doc.current().unwrap().display_list.scaled(scale);
    gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
    for (time, over) in [
        (0.0, None),
        (0.3, None),
        (0.5, Some(true)),
        (0.8, None),
        (1.1, Some(false)),
        (1.6, None),
    ] {
        doc.set_time(time);
        if let Some(over) = over {
            _ = doc.set_hovered(User::FIRST, over.then_some(b));
        }
        let damage = doc.update(VIEW);
        let frame = doc.current().unwrap().clone();
        let list = frame.display_list.scaled(scale);
        match damage {
            Damage::None => _ = gpu.renderer.set_time(time),
            Damage::Paint(ranges) => {
                if !gpu
                    .renderer
                    .patch(&gpu.device, &gpu.queue, &list, &ranges, doc.engine_mut())
                {
                    gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
                }
            }
            _ => gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut()),
        }
        let size = (list.size.0.ceil() as u32, list.size.1.ceil() as u32);
        let image = gpu.renderer.capture(&gpu.device, &gpu.queue, size);
        check(
            &format!("own-glass-moving-{time}"),
            &doc.render(&frame, scale),
            &image,
            scale,
        );
    }
}
