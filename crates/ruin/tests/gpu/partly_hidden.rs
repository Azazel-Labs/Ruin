//! Backgrounds partly hidden under opaque panels drawn after them are drawn only where they show, scissored: the
//! frame is what the CPU draws and what a fresh renderer draws, as the panels turn translucent, move and cover
//! everything.
//!
//! Without a GPU the tests say so and pass.

use ruin::document::{Damage, Document, Viewport};

use crate::common::*;

/// An editor's panels over the page, 4 pixels apart, a document in one with a tab bar over its top, and a panel
/// in a layer of its own, mostly covered.
const PANELS: &str = r##"<html><head><style>
    body { margin: 0; background: #456; font-family: inter; font-size: 12px }
    div { position: absolute }
    #top { left: 0; top: 0; right: 0; height: 36px; background: #223; color: white }
    #left { left: 0; top: 40px; width: 150px; bottom: 44px; background: #eee }
    #left.narrow { width: 120.5px }
    #main { left: 154px; top: 40px; right: 104px; bottom: 44px; background: linear-gradient(#fff, #def);
        overflow: hidden }
    #tabs { left: 0; top: 0; right: 0; height: 22px; background: #ddd }
    #page { left: 6px; top: 26px; right: 6px; bottom: 6px; background: #fafafa }
    #right { right: 0; top: 40px; width: 100px; bottom: 44px; background: #ccd }
    #right.see { background: #ccd8 }
    #bottom { left: 0; right: 0; bottom: 0; height: 40px; background: #ccc }
    #group { left: 10px; top: 60px; width: 130px; height: 200px; isolation: isolate; opacity: 0.9;
        background: #a33 }
    #fill { left: 0; right: 0; top: 30px; bottom: 0; background: #3a3 }
    #cover { left: 0; top: 0; right: 0; bottom: 0; background: #111; display: none }
    #cover.on { display: block }
</style></head><body>
    <div id="top">Menu</div><div id="left">Files</div>
    <div id="main"><div id="tabs">Tab</div><div id="page">Text</div></div>
    <div id="right">Tools</div><div id="bottom">Log</div>
    <div id="group"><div id="fill"></div></div><div id="cover"></div>
</body></html>"##;

const VIEWPORT: Viewport = Viewport {
    width: 480.0,
    height: 320.0,
    auto_height: false,
};

#[test]
fn partly_hidden_backgrounds_draw_what_the_cpu_draws() {
    // The cover hides the page's background whole.
    panels_change("partly-hidden", PANELS, true);
}

/// The same with frosted glass drawn after the first two panels and before the rest: the page's background is left out
/// under those two, and drawn under the others, which come after the glass that shows it, blurred, around them.
#[test]
fn backgrounds_partly_hidden_under_frosted_glass_draw_what_the_cpu_draws() {
    let glass = r##"<div style="left: 90px; top: 20px; width: 330px; height: 280px; backdrop-filter: blur(5px);
        background: #fff3"></div><div id="main">"##;
    let html = PANELS.replace(r#"<div id="main">"#, glass);
    assert_ne!(html, PANELS);
    panels_change("partly-hidden-glass", &html, false);
}

/// Draws the page `html` of panels as they change, each step patched, fresh and on the CPU: all the same. `covers` is
/// whether the cover over everything leaves nothing trimmed in the root pass.
fn panels_change(page: &str, html: &str, covers: bool) {
    let Some(mut gpu) = gpu() else { return };
    for scale in [1.0, 1.5, 1.25] {
        let mut doc = Document::from_html(&format!("{page}.html"), html);
        assert_eq!(doc.update(VIEWPORT), Damage::Full);
        let mut list = doc.current().unwrap().display_list.scaled(scale);
        gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
        let mut fresh = gpu.renderer.sibling();
        let [left, right, cover] = ["left", "right", "cover"].map(|id| doc.element_by_id(id).unwrap());
        type Step = (&'static str, Box<dyn Fn(&mut Document)>);
        let steps: [Step; 6] = [
            ("first", Box::new(|_| {})),
            ("see", Box::new(move |d| _ = d.set_class(right, "see", true))),
            ("narrow", Box::new(move |d| _ = d.set_class(left, "narrow", true))),
            ("cover", Box::new(move |d| _ = d.set_class(cover, "on", true))),
            ("uncover", Box::new(move |d| _ = d.set_class(cover, "on", false))),
            ("solid", Box::new(move |d| _ = d.set_class(right, "see", false))),
        ];
        for (name, change) in steps {
            change(&mut doc);
            if name != "first" {
                match doc.update(VIEWPORT) {
                    Damage::Paint(ranges) => {
                        list.patch_scaled(&doc.current().unwrap().display_list, &ranges, scale);
                        if !gpu
                            .renderer
                            .patch(&gpu.device, &gpu.queue, &list, &ranges, doc.engine_mut())
                        {
                            gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
                        }
                        doc.give_back(ranges);
                    }
                    _ => {
                        list = doc.current().unwrap().display_list.scaled(scale);
                        gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
                    }
                }
            }
            // The layer's panel, drawn apart, stays trimmed under the cover.
            let core = gpu.renderer.core();
            let layers: usize = (1..core.passes().len()).map(|p| core.trimmed(p).len()).sum();
            let trimmed = core.trimmed(0).len();
            assert_eq!(
                trimmed == 0,
                covers && name == "cover",
                "{name} @{scale}x: {trimmed} trimmed"
            );
            assert!(layers > 0, "{name} @{scale}x: trimmed in the layer");
            let size = (list.size.0.ceil() as u32, list.size.1.ceil() as u32);
            let image = gpu.renderer.capture(&gpu.device, &gpu.queue, size);
            let whole = fresh.render_image(&gpu.device, &gpu.queue, &list, doc.engine_mut());
            assert_within_rounding(&format!("{page}-{name}: patched and fresh"), &whole, &image);
            let frame = doc.current().unwrap().clone();
            let cpu = doc.render(&frame, scale);
            check(&format!("{page}-{name}"), &cpu, &image, scale);
        }
    }
}

/// Opaque gradients over boxes that peek out past them: one with many stops, gapless tiles, tiles down only and
/// turned ones, slightly and steeply, a box under each corner of the turned ones.
const GRADIENTS: &str = r##"<html><head><style>
    body { margin: 0; background: #456 }
    div { position: absolute; width: 100px; height: 80px }
    .box { width: 50px; height: 40px; background: #e44 }
    #ramp { left: 10px; top: 10px; background: linear-gradient(#124, #48c, #c84, #4c8, #84c, #124) }
    #tiles { left: 130px; top: 10px; background: repeating-linear-gradient(90deg, #124, #48c 10px);
        background-size: 20px 20px }
    #down { left: 250px; top: 10px; background: linear-gradient(#124, #48c); background-size: 100px 30px;
        background-repeat: repeat-y }
    #turned { left: 30px; top: 130px; width: 120px; height: 120px; background: radial-gradient(#fd4, #148);
        transform: rotate(20deg) }
    #steep { left: 220px; top: 130px; width: 120px; height: 120px; border-radius: 16px;
        background: conic-gradient(#fd4, #148, #fd4); transform: rotate(45deg) scale(0.9) }
</style></head><body>
    <div class="box" style="left: 0; top: 0"></div><div class="box" style="left: 80px; top: 60px"></div>
    <div id="ramp"></div>
    <div class="box" style="left: 150px; top: 20px"></div><div class="box" style="left: 200px; top: 70px"></div>
    <div id="tiles"></div>
    <div class="box" style="left: 270px; top: 30px"></div><div id="down"></div>
    <div class="box" style="left: 20px; top: 120px"></div><div class="box" style="left: 110px; top: 220px"></div>
    <div class="box" style="left: 60px; top: 165px"></div><div id="turned"></div>
    <div class="box" style="left: 210px; top: 120px"></div><div class="box" style="left: 300px; top: 220px"></div>
    <div class="box" style="left: 255px; top: 170px"></div><div id="steep"></div>
</body></html>"##;

#[test]
fn opaque_gradients_tiled_and_turned_hide_only_what_they_cover() {
    let Some(mut gpu) = gpu() else { return };
    let view = Viewport {
        width: 380.0,
        height: 280.0,
        auto_height: false,
    };
    for scale in [1.0, 1.75, 2.0] {
        let mut doc = Document::from_html("gradient-occluders.html", GRADIENTS);
        compare(&format!("gradient-occluders@{scale}"), &mut doc, &mut gpu, view, scale);
        // The boxes wholly under them are left out, and the page's background trimmed where that saves enough.
        let core = gpu.renderer.core();
        let hidden: usize = core.hidden(0).iter().map(|r| r.len()).sum();
        assert!(hidden >= 3, "@{scale}x: {:?}", core.hidden(0));
        assert_eq!(core.trimmed(0).is_empty(), scale == 1.0, "@{scale}x");
    }
}
