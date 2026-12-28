//! `filter` on the GPU draws what the CPU reference draws: blurs, drop shadows and color matrices, under clips,
//! transforms and opacity, nested, at several scales, and patched frame by frame; and `backdrop-filter` likewise.
//!
//! Without a GPU the tests say so and pass.

use ruin::document::{Damage, Document, User, Viewport};

use crate::common::*;

pub(crate) const FILTERS: &str = r##"<html><head><style>
body { margin: 0; padding: 12px; background: white; font-family: inter; font-size: 14px }
.row { display: flex; gap: 16px; margin-bottom: 16px; flex-wrap: wrap }
.tile { width: 70px; height: 50px; border-radius: 10px; padding: 6px;
        background: linear-gradient(135deg, #e33, #39e); color: white; border: 2px solid #222 }
.blur { filter: blur(3px) }
.wide { filter: blur(9px) }
.shadow { filter: drop-shadow(4px 6px 3px rgba(0, 0, 0, 0.6)) }
.hard { filter: drop-shadow(-5px 3px 0 #0c0) drop-shadow(3px 3px 2px #00f) }
.gray { filter: grayscale(1) }
.many { filter: sepia(0.6) hue-rotate(90deg) saturate(2) contrast(1.4) brightness(0.9) }
.inv { filter: invert(1) opacity(0.7) }
.mixed { filter: grayscale(0.5) blur(2px) drop-shadow(3px 3px 2px #000) invert(0.2) }
.clip { width: 90px; height: 70px; overflow: hidden; border-radius: 16px; background: #eee }
.turn { transform: rotate(12deg) }
.fade { opacity: 0.5 }
.outer { filter: blur(1.5px); padding: 6px; background: #fd8 }
</style></head><body>
<div class="row">
  <div class="tile blur">Blur</div><div class="tile wide">Wide</div><div class="tile shadow">Shadow</div>
  <div class="tile hard">Two</div>
</div>
<div class="row">
  <div class="tile gray">Gray</div><div class="tile many">Many</div><div class="tile inv">Invert</div>
  <div class="tile mixed">Mixed</div>
</div>
<div class="row">
  <div class="clip"><div class="tile blur">Clipped</div></div>
  <div class="tile turn shadow">Turned</div>
  <div class="fade"><div class="tile blur">Faded</div></div>
  <div class="outer"><div class="tile shadow">Nested</div></div>
</div>
</body></html>"##;

const VIEWPORT: Viewport = Viewport {
    width: 460.0,
    height: 300.0,
    auto_height: true,
};

#[test]
fn nested_filters_can_bring_offscreen_content_into_the_viewport() {
    let Some(mut gpu) = gpu() else { return };
    let html = r#"<style>
        body { margin:0; background:white }
        #outer { position:absolute; left:-40px; top:10px; width:10px; height:20px;
            filter:drop-shadow(20px 0px 0px black) }
        #inner { width:10px; height:20px; background:black;
            filter:drop-shadow(25px 0px 0px black); animation:shadow 1s linear infinite alternate }
        @keyframes shadow { from {filter:drop-shadow(25px 0px 0px black)} to {filter:drop-shadow(35px 0px 1px black)} }
        #small { position:absolute; left:-4px; top:45px; width:4px; height:30px; background:black;
            transform:scale(0.3); transform-origin:0 0; filter:blur(4px) }
    </style><div id="outer"><div id="inner"></div></div><div id="small"></div>"#;
    let vp = Viewport {
        width: 60.0,
        height: 60.0,
        auto_height: false,
    };
    let mut doc = Document::from_html("offscreen-filter.html", html);
    for time in [0.0, 0.5, 1.0] {
        doc.set_time(time);
        for scale in [1.0, 1.5] {
            compare(&format!("offscreen-filter-{time}"), &mut doc, &mut gpu, vp, scale);
        }
    }
}

#[test]
fn animated_filters_retain_passes_and_match_the_cpu() {
    let Some(mut gpu) = gpu() else { return };
    let html = r##"<html><head><style>
        body { margin:0; background:white }
        .box { width:44px; height:24px; margin:15px; background:#e64; border-radius:6px }
        #p { transition:filter 1s linear }
        #p.on { filter:blur(2px) hue-rotate(180deg) brightness(0.6) drop-shadow(6px -4px 3px #0088) }
        #key { animation:filters 2s linear infinite alternate }
        @keyframes filters {
            from { filter:drop-shadow(-5px 2px 2px #0008) blur(1px) }
            50% { filter:drop-shadow(5px -2px 0px #f008) blur(3px) drop-shadow(2px 1px 1px #00f8) }
            to { filter:hue-rotate(120deg) brightness(0.5) }
        }
        #outer { width:75px; height:60px; overflow:hidden; border-radius:8px; opacity:0.7; filter:blur(1px) }
        #inner { animation:blur 1s linear infinite alternate; transform:rotate(8deg); background:#39e }
        @keyframes blur { from { filter:none } to { filter:blur(4px) saturate(0.3) } }
        #pair { position:absolute; left:88px; top:20px; width:22px; height:30px; background:#4a5;
            animation:pair 1s linear infinite alternate }
        @keyframes pair { from { filter:blur(0px) blur(4px) } to { filter:blur(4px) blur(0px) } }
        #edge { position:absolute; left:-55px; top:155px; width:20px; height:15px; background:#222;
            animation:edge 1s cubic-bezier(0.2, 2, 0.8, 2) infinite alternate }
        @keyframes edge { from {filter:drop-shadow(0px 0px 0px #222)} to {filter:drop-shadow(40px 0px 3px #222)} }
    </style></head><body><div id="p" class="box"></div><div id="key" class="box"></div>
        <div id="outer"><div id="inner" class="box"></div></div><div id="pair"></div><div id="edge"></div></body></html>"##;
    let vp = Viewport {
        width: 140.0,
        height: 180.0,
        auto_height: false,
    };
    let mut doc = Document::from_html("filter-animation.html", html);
    doc.update(vp);
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let p = doc.element_by_id("p").unwrap();
    let scale = 1.5;
    let list = doc.current().unwrap().display_list.scaled(scale);
    gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
    let mut clock_frames = 0;
    for (time, change) in [
        (0.0, Some(true)),
        (0.25, None),
        (0.5, None),
        (0.75, None),
        (0.8, Some(false)),
        (0.9, None),
        (1.25, None),
        (1.75, None),
        (2.25, None),
    ] {
        doc.set_time(time);
        if let Some(on) = change {
            doc.set_class(p, "on", on);
        }
        let damage = doc.update(vp);
        let frame = doc.current().unwrap().clone();
        let list = frame.display_list.scaled(scale);
        match damage {
            Damage::None => {
                gpu.renderer.set_time(time);
                clock_frames += 1;
            }
            Damage::Paint(ranges) => {
                gpu.renderer
                    .patch(&gpu.device, &gpu.queue, &list, &ranges, doc.engine_mut());
            }
            _ => gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut()),
        }
        let image = gpu.renderer.capture(&gpu.device, &gpu.queue, (210, 270));
        check(
            &format!("filter-animation-{time}"),
            &doc.render(&frame, scale),
            &image,
            scale,
        );
    }
    assert!(clock_frames >= 5);
}

#[test]
fn filters_match_the_cpu_reference() {
    let Some(mut gpu) = gpu() else { return };
    let mut doc = Document::from_html("filters.html", FILTERS);
    let errors: Vec<_> = doc
        .diagnostics()
        .into_iter()
        .filter(|d| d.severity == ruin::document::Severity::Error)
        .collect();
    assert!(errors.is_empty(), "{}", doc.render_diagnostics(&errors));
    for scale in [1.0, 1.5, 2.0] {
        compare("filters", &mut doc, &mut gpu, VIEWPORT, scale);
    }
}

/// What's inside a filter recolored, and the filter's own functions changed, patch to what a fresh frame draws.
#[test]
fn patched_filters_match_the_cpu_reference() {
    let Some(mut gpu) = gpu() else { return };
    let html = r##"<html><head><style>
        body { margin: 0; padding: 10px; background: white }
        #f { width: 120px; padding: 8px; filter: drop-shadow(3px 4px 3px #0008) blur(1px) }
        #f.gray { filter: drop-shadow(3px 4px 3px #0008) grayscale(1) }
        i { display: block; height: 20px; margin: 4px; background: #36c; border-radius: 6px }
        i:hover { background: #c63 }
    </style></head><body><div id="f"><i id="a"></i><i></i></div></body></html>"##;
    let mut doc = Document::from_html("patch-filters.html", html);
    let viewport = Viewport {
        width: 200.0,
        height: 120.0,
        auto_height: false,
    };
    let scale = 1.5;
    assert_eq!(doc.update(viewport), Damage::Full);
    let mut list = doc.current().unwrap().display_list.scaled(scale);
    gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
    let (f, a) = (doc.element_by_id("f").unwrap(), doc.element_by_id("a").unwrap());
    type Step = (&'static str, Box<dyn Fn(&mut Document)>);
    let steps: [Step; 4] = [
        ("hover", Box::new(move |d| d.set_hovered(User::FIRST, Some(a)))),
        ("gray", Box::new(move |d| _ = d.set_class(f, "gray", true))),
        ("leave", Box::new(move |d| d.set_hovered(User::FIRST, None))),
        ("blur", Box::new(move |d| _ = d.set_class(f, "gray", false))),
    ];
    for (name, change) in steps {
        change(&mut doc);
        let Damage::Paint(ranges) = doc.update(viewport) else {
            panic!("{name}: expected a paint-only update")
        };
        let frame = doc.current().unwrap();
        list.patch_scaled(&frame.display_list, &ranges, scale);
        if !gpu
            .renderer
            .patch(&gpu.device, &gpu.queue, &list, &ranges, doc.engine_mut())
        {
            gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
        }
        let size = (list.size.0.ceil() as u32, list.size.1.ceil() as u32);
        let gpu_image = gpu.renderer.capture(&gpu.device, &gpu.queue, size);
        let frame = doc.current().unwrap().clone();
        let cpu = doc.render(&frame, scale);
        check(&format!("patch-filters-{name}"), &cpu, &gpu_image, scale);
    }
}

pub(crate) const BACKDROPS: &str = r##"<html><head><style>
body { margin: 0; padding: 12px; font-family: inter; font-size: 14px;
       background: repeating-linear-gradient(45deg, #e33 0 10px, #fff 10px 20px, #39e 20px 30px) }
.row { display: flex; gap: 16px; margin-bottom: 16px; flex-wrap: wrap }
.card { position: relative; width: 90px; height: 60px; padding: 4px; background: #fd8 }
.card i { display: block; width: 40px; height: 20px; background: #222; border-radius: 4px }
.glass { position: absolute; left: 20px; top: 15px; width: 60px; height: 40px; border-radius: 10px;
         background: rgba(255, 255, 255, 0.25); border: 1px solid rgba(255, 255, 255, 0.6) }
.blur { backdrop-filter: blur(4px) }
.wide { backdrop-filter: blur(10px) saturate(1.8) }
.inv { backdrop-filter: invert(1) }
.shadow { backdrop-filter: drop-shadow(3px 3px 2px #000) grayscale(1) }
.turn { transform: rotate(10deg) }
.fade { opacity: 0.6 }
.clip { overflow: hidden; border-radius: 14px }
</style></head><body>
<div class="row">
  <div class="card"><i></i>Text<div class="glass blur"></div></div>
  <div class="card"><i></i>Wide<div class="glass wide"></div></div>
  <div class="card"><i></i>Invert<div class="glass inv"></div></div>
  <div class="card"><i></i>Shadow<div class="glass shadow"></div></div>
</div>
<div class="row">
  <div class="card turn"><i></i>Turned<div class="glass blur"></div></div>
  <div class="card"><i></i>Faded<div class="glass blur fade"></div></div>
  <div class="card clip"><i></i>Clipped<div class="glass wide"></div></div>
</div>
</body></html>"##;

#[test]
fn backdrop_filters_match_the_cpu_reference() {
    let Some(mut gpu) = gpu() else { return };
    let mut doc = Document::from_html("backdrops.html", BACKDROPS);
    let errors: Vec<_> = doc
        .diagnostics()
        .into_iter()
        .filter(|d| d.severity == ruin::document::Severity::Error)
        .collect();
    assert!(errors.is_empty(), "{}", doc.render_diagnostics(&errors));
    for scale in [1.0, 1.5, 2.0] {
        compare("backdrops", &mut doc, &mut gpu, VIEWPORT, scale);
    }
}

/// What's under a backdrop recolored, and its filter changed, patch to what a fresh frame draws.
#[test]
fn patched_backdrops_match_the_cpu_reference() {
    let Some(mut gpu) = gpu() else { return };
    let html = r##"<html><head><style>
        body { margin: 0; padding: 10px; background: white }
        i { display: block; height: 20px; margin: 4px; width: 120px; background: #36c; border-radius: 6px }
        i:hover { background: #c63 }
        #g { position: absolute; left: 30px; top: 20px; width: 80px; height: 40px; border-radius: 12px;
             backdrop-filter: blur(3px) }
        #g.inv { backdrop-filter: invert(1) blur(1px) }
    </style></head><body><i id="a"></i><i></i><i></i><div id="g"></div></body></html>"##;
    let mut doc = Document::from_html("patch-backdrops.html", html);
    let viewport = Viewport {
        width: 200.0,
        height: 120.0,
        auto_height: false,
    };
    let scale = 1.5;
    assert_eq!(doc.update(viewport), Damage::Full);
    let mut list = doc.current().unwrap().display_list.scaled(scale);
    gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
    let (g, a) = (doc.element_by_id("g").unwrap(), doc.element_by_id("a").unwrap());
    type Step = (&'static str, Box<dyn Fn(&mut Document)>);
    let steps: [Step; 4] = [
        ("hover", Box::new(move |d| d.set_hovered(User::FIRST, Some(a)))),
        ("inv", Box::new(move |d| _ = d.set_class(g, "inv", true))),
        ("leave", Box::new(move |d| d.set_hovered(User::FIRST, None))),
        ("blur", Box::new(move |d| _ = d.set_class(g, "inv", false))),
    ];
    for (name, change) in steps {
        change(&mut doc);
        let Damage::Paint(ranges) = doc.update(viewport) else {
            panic!("{name}: expected a paint-only update")
        };
        let frame = doc.current().unwrap();
        list.patch_scaled(&frame.display_list, &ranges, scale);
        if !gpu
            .renderer
            .patch(&gpu.device, &gpu.queue, &list, &ranges, doc.engine_mut())
        {
            gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
        }
        let size = (list.size.0.ceil() as u32, list.size.1.ceil() as u32);
        let gpu_image = gpu.renderer.capture(&gpu.device, &gpu.queue, size);
        let frame = doc.current().unwrap().clone();
        let cpu = doc.render(&frame, scale);
        check(&format!("patch-backdrops-{name}"), &cpu, &gpu_image, scale);
    }
}
