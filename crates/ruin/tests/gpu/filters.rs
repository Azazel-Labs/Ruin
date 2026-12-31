//! `filter` on the GPU draws what the CPU reference draws: blurs, drop shadows and color matrices, under clips,
//! transforms and opacity, nested, at several scales, and patched frame by frame; and `backdrop-filter` likewise.
//!
//! Without a GPU the tests say so and pass.

use ruin::document::{Damage, Document, User, Viewport};

use crate::common::*;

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

/// What a filter, a mask or a layer asks for past the page is left out, and what's on the page is as the CPU draws it.
#[test]
fn filters_far_larger_than_the_page_match_the_cpu() {
    let Some(mut gpu) = gpu() else { return };
    let wide = "position:absolute; left:-9000px; top:20px; width:30000px; height:20px; \
                background:linear-gradient(90deg, #36c 0 50%, #c63 50%)";
    for (name, css) in [
        ("far-shadow", "filter:drop-shadow(1e9px 1e9px 1e9px red)"),
        ("wide-shadow", "filter:drop-shadow(8px 8px 2px #0008)"),
        ("wide-blur", "filter:blur(3px)"),
        ("wide-backdrop", "backdrop-filter:blur(3px); background:#0f04"),
        ("wide-mask", "mask:linear-gradient(90deg, #000 0 9040px, #0000 9040px)"),
        (
            "wide-turned-mask",
            "mask:linear-gradient(#000, #0004); rotate:3deg; transform-origin:9040px 10px",
        ),
        ("wide-blend", "mix-blend-mode:multiply; opacity:0.6"),
        (
            "animated-far",
            "animation:far 1s linear infinite; } @keyframes far { from { filter:drop-shadow(0 0 0 red) } to { filter:drop-shadow(1e9px 0 9px red) }",
        ),
    ] {
        let html = format!(
            "<style>body {{ margin:0; background:#eee }} #b {{ width:50px; height:60px; background:#fc3 }} \
             #a {{ {wide}; {css} }}</style><div id=b></div><div id=a></div>"
        );
        let vp = Viewport {
            width: 80.0,
            height: 60.0,
            auto_height: false,
        };
        let mut doc = Document::from_html("far.html", &html);
        doc.set_time(0.5);
        for scale in [1.0, 2.0] {
            compare(&format!("far-filter-{name}"), &mut doc, &mut gpu, vp, scale);
        }
    }
}

/// An icon far from the page, colored by its shadow on it.
#[test]
fn a_shadow_from_far_away_matches_the_cpu() {
    let Some(mut gpu) = gpu() else { return };
    let html = "<style>body { margin:0; background:#eee } i { position:absolute; left:-9000px; top:20px; width:20px; \
                height:20px; background:#36c; filter:drop-shadow(9020px 0 1px red) drop-shadow(2px 2px 0 #00f) }</style><i></i>";
    let vp = Viewport {
        width: 80.0,
        height: 60.0,
        auto_height: false,
    };
    let mut doc = Document::from_html("far.html", html);
    for scale in [1.0, 2.0] {
        compare("shadow-from-far", &mut doc, &mut gpu, vp, scale);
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
        ("hover", Box::new(move |d| _ = d.set_hovered(User::FIRST, Some(a)))),
        ("gray", Box::new(move |d| _ = d.set_class(f, "gray", true))),
        ("leave", Box::new(move |d| _ = d.set_hovered(User::FIRST, None))),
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
        ("hover", Box::new(move |d| _ = d.set_hovered(User::FIRST, Some(a)))),
        ("inv", Box::new(move |d| _ = d.set_class(g, "inv", true))),
        ("leave", Box::new(move |d| _ = d.set_hovered(User::FIRST, None))),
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
