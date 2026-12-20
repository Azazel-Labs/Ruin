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
    let Some(mut gpu) = gpu() else { return };
    for scale in [1.0, 1.5, 1.25] {
        let mut doc = Document::from_html("partly-hidden.html", PANELS);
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
            // The cover hides the page's background whole; the layer's panel, drawn apart, stays trimmed.
            let core = gpu.renderer.core();
            let layers: usize = (1..core.passes().len()).map(|p| core.trimmed(p).len()).sum();
            let page = core.trimmed(0).len();
            assert_eq!(page == 0, name == "cover", "{name} @{scale}x: {page} trimmed");
            assert!(layers > 0, "{name} @{scale}x: trimmed in the layer");
            let size = (list.size.0.ceil() as u32, list.size.1.ceil() as u32);
            let image = gpu.renderer.capture(&gpu.device, &gpu.queue, size);
            let whole = fresh.render_image(&gpu.device, &gpu.queue, &list, doc.engine_mut());
            assert_within_rounding(&format!("partly-hidden-{name}: patched and fresh"), &whole, &image);
            let frame = doc.current().unwrap().clone();
            let cpu = doc.render(&frame, scale);
            check(&format!("partly-hidden-{name}"), &cpu, &image, scale);
        }
    }
}
