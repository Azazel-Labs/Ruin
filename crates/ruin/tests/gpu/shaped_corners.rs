//! Corners cut by `corner-shape`, and backgrounds that go from one gradient or image to the next, change in place frame
//! after frame, and what a renderer that kept its records draws is what the CPU does.
use crate::common::*;
use ruin::document::{Damage, Document, Viewport};

const VIEW: Viewport = Viewport {
    width: 330.0,
    height: 300.0,
    auto_height: false,
};

/// Draws `html` at 1x and 1.5x, over 16 ticks each, on both.
fn assert_ticks_match(name: &str, html: &str) {
    let Some(mut gpu) = gpu() else { return };
    for scale in [1.0, 1.5] {
        let mut doc = Document::from_html(name, html);
        doc.update(VIEW);
        assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
        let mut list = doc.current().unwrap().display_list.scaled(scale);
        gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
        for tick in 1..=16 {
            let time = f64::from(tick) * 0.0917;
            doc.set_time(time);
            gpu.renderer.set_time(time);
            match doc.update(VIEW) {
                Damage::None => {}
                Damage::Paint(ranges) => {
                    list.patch_scaled(&doc.current().unwrap().display_list, &ranges, scale);
                    gpu.renderer
                        .patch(&gpu.device, &gpu.queue, &list, &ranges, doc.engine_mut());
                }
                _ => {
                    list = doc.current().unwrap().display_list.scaled(scale);
                    gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
                }
            }
            let size = ((VIEW.width * scale) as u32, (VIEW.height * scale) as u32);
            let image = gpu.renderer.capture(&gpu.device, &gpu.queue, size);
            let frame = doc.current().unwrap().clone();
            let cpu = doc.render(&frame, scale);
            check(&format!("{name}-{scale}-{tick}"), &cpu, &image, scale);
        }
    }
}

#[test]
fn shaped_corners_match_the_cpu_as_they_move() {
    assert_ticks_match(
        "shaped-corners",
        r#"<html><head><style>
        body { margin: 0; background: white; font-size: 14px; display: flex; flex-wrap: wrap }
        div { width: 80px; height: 50px; margin: 10px; border: 4px solid #223; border-radius: 18px; box-sizing: border-box;
              background: linear-gradient(90deg, #fa3, #38c); animation: 1s linear infinite alternate }
        #morph { animation-name: morph }
        #grow { animation-name: grow; corner-shape: bevel; border-width: 2px 8px 5px 12px; border-color: #a33 #3a3 #33a #aa3 }
        #glow { animation-name: glow; corner-shape: scoop }
        #inner { animation-name: inner; corner-shape: squircle; border-style: dashed }
        #ring { animation-name: morph; outline: 2px solid #c33; outline-offset: 3px }
        #clip { animation-name: morph; overflow: hidden; border: none }
        #clip p { margin: 0; height: 90px; background: #393; transform: rotate(20deg) }
        #turned { animation-name: morph; transform: rotate(15deg); opacity: 0.6; border-style: dotted }
        #still { corner-shape: superellipse(-0.5) superellipse(3); border-radius: 30px / 15px }
        #crossed { corner-shape: scoop; border-radius: 80% 10%; border-width: 3px }
        @keyframes morph { from { corner-shape: squircle } to { corner-shape: notch bevel } }
        @keyframes grow { from { border-radius: 3px } to { border-radius: 30px } }
        @keyframes glow { from { box-shadow: 0 0 0 #000 } to { box-shadow: 4px 4px 5px #400 } }
        @keyframes inner { from { box-shadow: inset 0 0 0 #000 } to { box-shadow: inset 2px 3px 4px #000 } }
        </style></head><body><div id="morph"></div><div id="grow"></div><div id="glow"></div><div id="inner"></div>
        <div id="ring"></div><div id="clip"><p>in</p></div><div id="turned">text</div><div id="still"></div>
        <div id="crossed"></div></body></html>"#,
    );
}

#[test]
fn moving_backgrounds_match_the_cpu() {
    assert_ticks_match(
        "moving-backgrounds",
        r#"<html><head><style>
        body { margin: 0; background: #eee; display: flex; flex-wrap: wrap }
        div { width: 80px; height: 50px; margin: 10px; border-radius: 12px; animation: 1s linear infinite alternate }
        #linear { animation-name: linear }
        #radial { animation-name: radial }
        #conic { animation-name: conic }
        #faded { animation-name: faded }
        #glass { animation-name: glass }
        #gone { animation-name: gone; background-size: 20px 20px; transform: rotate(10deg) }
        #layers { animation-name: layers; background-color: #fff; background-size: 40px 25px, auto }
        #lighter { background: #246; mix-blend-mode: plus-lighter; animation-name: linear }
        @keyframes linear { from { background-image: linear-gradient(red, blue) } to { background-image: linear-gradient(90deg, lime, blue 60%) } }
        @keyframes radial { from { background-image: radial-gradient(circle 9px at 0 0, #fc0, #036) }
                            to { background-image: radial-gradient(circle 60px at 80px 50px, #0cf, #630) } }
        @keyframes conic { from { background-image: repeating-conic-gradient(#000 0 10%, #fff 10% 20%) }
                           to { background-image: repeating-conic-gradient(from 90deg, #800 0 5%, #ff0 5% 20%) } }
        @keyframes faded { from { background-image: linear-gradient(red, blue) } to { background-image: conic-gradient(red, lime, red) } }
        @keyframes glass { from { background-image: linear-gradient(#f008, #00f2) } to { background-image: radial-gradient(#0f04, #000a) } }
        @keyframes gone { from { background-image: none } to { background-image: radial-gradient(#c36 40%, transparent 41%) } }
        @keyframes layers { from { background-image: linear-gradient(red, transparent), linear-gradient(90deg, #ccc, #fff) }
                            to { background-image: radial-gradient(blue, transparent), linear-gradient(0deg, #fff, #cfc) } }
        </style></head><body><div id="linear"></div><div id="radial"></div><div id="conic"></div><div id="faded"></div>
        <div id="glass"></div><div id="gone"></div><div id="layers"></div><div id="lighter"></div></body></html>"#,
    );
}

#[test]
fn moving_places_masks_and_border_images_match_the_cpu() {
    assert_ticks_match(
        "moving-places",
        r#"<html><head><style>
        body { margin: 0; background: #eee; display: flex; flex-wrap: wrap }
        div { width: 80px; height: 50px; margin: 10px; box-sizing: border-box; animation: 1s linear infinite alternate;
              background: linear-gradient(90deg, #fa3, #38c) }
        #slide { background-size: 17px 11px; border-radius: 12px; animation-name: slide }
        #grow { background-size: 20px 20px; animation-name: grow; transform: rotate(8deg) }
        #sweep { mask: linear-gradient(90deg, transparent, #000, transparent) 0 0 / 40px no-repeat; animation-name: sweep }
        #open { mask: radial-gradient(#000 60%, transparent 61%) 50% 50% no-repeat; animation-name: open }
        #wipe { animation-name: wipe }
        #soft { animation-name: soft }
        #ring { border: 8px solid; border-image: linear-gradient(red, blue) 1; animation-name: ring }
        #fade { border: 8px solid; border-image: linear-gradient(red, blue) 1 / 1 / 3px; animation-name: fade }
        #late { border: 8px solid #333; border-image: none 1; animation-name: late }
        @keyframes slide { from { background-position: 0 0 } to { background-position: 100% 30px } }
        @keyframes grow { from { background-size: 4px 9px } to { background-size: 60px 100% } }
        @keyframes sweep { from { mask-position: -40px 0 } to { mask-position: 80px 0 } }
        @keyframes open { from { mask-size: 0px 0px } to { mask-size: 100% 100% } }
        @keyframes wipe { from { mask-image: linear-gradient(90deg, #000, transparent 1px) }
                          to { mask-image: linear-gradient(90deg, #000 90%, transparent) } }
        @keyframes soft { from { mask-image: linear-gradient(#000a, transparent) }
                          to { mask-image: radial-gradient(#000, #0002) } }
        @keyframes ring { from { border-image-source: linear-gradient(0deg, red, blue) }
                          to { border-image-source: linear-gradient(200deg, lime, blue 60%) } }
        @keyframes fade { from { border-image-source: linear-gradient(#f008, #00f8) }
                          to { border-image-source: conic-gradient(#0f08, #000, #0f08) } }
        @keyframes late { from { border-image-source: none } to { border-image-source: radial-gradient(red, blue) } }
        </style></head><body><div id="slide"></div><div id="grow"></div><div id="sweep">text</div><div id="open"></div>
        <div id="wipe"></div><div id="soft">text</div><div id="ring"></div><div id="fade"></div><div id="late"></div>
        </body></html>"#,
    );
}

#[test]
fn shadows_and_clips_that_reach_far_match_the_cpu() {
    let Some(mut gpu) = gpu() else { return };
    let shapes = ["bevel", "scoop", "squircle"];
    let shadows = ["0 0 0 9999px #0008", "0 0 0 1e6px red", "-9000px 0 0 9000px red"];
    let mut pages: Vec<String> = shapes
        .iter()
        .flat_map(|shape| {
            shadows.map(|shadow| {
                format!(
                    "<div style='width:100px;height:60px;margin:40px;border-radius:30px;corner-shape:{shape};box-shadow:{shadow}'></div>"
                )
            })
        })
        .collect();
    pages.push(
        "<svg width=100 height=60><clipPath id=c><path d='M0 0Q90 0 90 50L0 50Z'/>\
         <path d='M100000 100000Q100090 100000 100090 100050L100000 100050Z'/></clipPath>\
         <rect width=100 height=60 fill=red clip-path='url(#c)'/></svg>"
            .to_string(),
    );
    for (k, page) in pages.iter().enumerate() {
        let mut doc = Document::from_html("far.html", &format!("<style>body{{background:white}}</style>{page}"));
        for scale in [1.0, 1.5] {
            compare(&format!("far-{k}"), &mut doc, &mut gpu, VIEW, scale);
        }
    }
}
