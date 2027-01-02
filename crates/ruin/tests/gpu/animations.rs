//! What the GPU draws along transitions, keyframe animations, animated masks and registered effects matches the
//! CPU reference at each point along them.
//!
//! Without a GPU (or a software rasterizer such as lavapipe or WARP) the tests say so and pass.

use std::path::Path;

use ruin::document::{Damage, Document, Viewport};

use crate::common::*;

#[test]
fn radius_tracks_keep_partial_images_and_border_images_in_their_own_shapes() {
    let Some(mut gpu) = gpu() else { return };
    let image =
        std::sync::Arc::new(ruin::document::image::Image::from_rgba8(4, 4, [220, 40, 10, 255].repeat(16)).unwrap());
    let html = r#"<html><head><style>
        body {margin:8px;background:white}
        .box {display:block;width:80px;height:60px;padding:3px;border:2px solid blue;
            animation:round 1s linear infinite alternate}
        img {object-fit:contain;object-position:0% 0%}
        #bg {background-image:url(tile.png);background-size:35px 45px;background-repeat:no-repeat}
        #nine {border-image:url(tile.png) 1 fill / 6px}
        @keyframes round {from {border-radius:0} to {border-radius:30px}}
        </style></head><body><img class='box' id='image' src='tile.png'>
        <div class='box' id='bg'></div><div class='box' id='nine'></div></body></html>"#;
    let vp = Viewport {
        width: 120.0,
        height: 240.0,
        auto_height: false,
    };
    for scale in [1.0, 1.5] {
        let mut doc = Document::from_html("radius-images.html", html);
        doc.set_image("tile.png", image.clone());
        doc.update(vp);
        assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
        let list = doc.current().unwrap().display_list.scaled(scale);
        gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
        for time in [0.0, 0.25, 0.5, 0.75, 1.0, 1.5, 2.0] {
            doc.set_time(time);
            assert_eq!(doc.update(vp), Damage::None);
            let frame = doc.current().unwrap().clone();
            gpu.renderer.set_time(time);
            assert!(gpu.renderer.uploaded() <= 4);
            let drawn = gpu.renderer.capture(
                &gpu.device,
                &gpu.queue,
                ((120.0 * scale) as u32, (240.0 * scale) as u32),
            );
            check(
                &format!("radius-images-{scale}-{time}"),
                &doc.render(&frame, scale),
                &drawn,
                scale,
            );
        }
    }
}

#[test]
fn inline_radius_tracks_keep_fragment_corners_and_advance_from_the_clock() {
    let Some(mut gpu) = gpu() else { return };
    let html = r#"<html><head><style>
        body { margin:12px; width:110px; background:white; font-size:16px }
        #p { background:#fa8; border:2px solid #438; padding:2px 4px;
            box-shadow:2px 1px 3px 1px #555; animation:round 1s linear both }
        #nested { background:#28d; border-radius:2px; border:1px solid #333 }
        @keyframes round { from { border-radius:0 } to { border-radius:min(35%, 18px) } }
    </style></head><body><span id="p">Several <span id="nested">nested words</span> wrap onto multiple lines</span></body></html>"#;
    let vp = Viewport {
        width: 160.0,
        height: 180.0,
        auto_height: false,
    };
    let mut doc = Document::from_html("inline-radius.html", html);
    doc.update(vp);
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let scale = 1.5;
    let list = doc.current().unwrap().display_list.scaled(scale);
    gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
    for (time, width) in [(0.25, None), (0.5, None), (0.75, Some(85)), (1.0, None)] {
        doc.set_time(time);
        if let Some(width) = width {
            doc.set_attr(doc.body().unwrap(), "style", Some(&format!("width:{width}px")));
        }
        let damage = doc.update(vp);
        let frame = doc.current().unwrap().clone();
        let list = frame.display_list.scaled(scale);
        match damage {
            Damage::None => {
                gpu.renderer.set_time(time);
                assert_eq!(gpu.renderer.uploaded(), 4);
            }
            Damage::Paint(ranges) => {
                gpu.renderer
                    .patch(&gpu.device, &gpu.queue, &list, &ranges, doc.engine_mut());
            }
            _ => gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut()),
        }
        let image = gpu.renderer.capture(&gpu.device, &gpu.queue, (240, 270));
        check(
            &format!("inline-radius-{time}"),
            &doc.render(&frame, scale),
            &image,
            scale,
        );
    }
}

#[test]
fn shadow_tracks_change_geometry_lists_and_inset_modes() {
    let Some(mut gpu) = gpu() else { return };
    let html = r#"<html><head><style>
        body { margin:0; background:white }
        .box { width:60px; height:30px; margin:24px; background:#ddd; border:3px solid #555;
            border-radius:24px; transition:box-shadow 1s linear, border-radius 1s linear }
        .on { border-radius:0; box-shadow:12px -8px 12px 4px #4448, inset -8px 4px 8px 2px #00fc }
        #key { animation:shadows 2s linear infinite alternate; opacity:0.8; isolation:isolate }
        @keyframes shadows {
            0% { box-shadow: 4px 2px 4px red, 8px 3px 6px green; border-radius:24px }
            50% { box-shadow: -8px 5px 8px blue, inset 3px 2px 6px purple; border-radius:0 }
            100% { box-shadow:none; border-radius:24px }
        }
        #edge { position:absolute; left:-90px; top:140px;
            animation:enter 2s cubic-bezier(0.2, 2, 0.8, 2) infinite alternate }
        @keyframes enter { from { box-shadow:0px 0px 1px black }
            to { box-shadow:70px 0px 8px 4px black } }
        #inline { animation:glow 2s linear infinite alternate }
        @keyframes glow { from { box-shadow:none } to { box-shadow:4px 2px 6px 2px red } }
    </style></head><body><div class="box" id="p"></div><div class="box" id="key"></div>
        <div class="box" id="edge"></div><span id="inline">Wrapping animated inline shadows</span></body></html>"#;
    let mut doc = Document::from_html("shadow-tracks.html", html);
    let vp = Viewport {
        width: 140.0,
        height: 200.0,
        auto_height: false,
    };
    doc.update(vp);
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let p = doc.element_by_id("p").unwrap();
    let scale = 1.5;
    let list = doc.current().unwrap().display_list.scaled(scale);
    gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
    let mut clocks = 0;
    for (time, turn) in [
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
        if let Some(on) = turn {
            doc.set_class(p, "on", on);
        }
        let damage = doc.update(vp);
        let frame = doc.current().unwrap().clone();
        let list = frame.display_list.scaled(scale);
        match damage {
            Damage::None => {
                gpu.renderer.set_time(time);
                assert_eq!(gpu.renderer.uploaded(), 4, "only the clock is uploaded at {time}");
                clocks += 1;
            }
            Damage::Paint(ranges) => {
                gpu.renderer
                    .patch(&gpu.device, &gpu.queue, &list, &ranges, doc.engine_mut());
            }
            _ => gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut()),
        }
        let image = gpu.renderer.capture(&gpu.device, &gpu.queue, (210, 300));
        check(&format!("shadow-{time}"), &doc.render(&frame, scale), &image, scale);
    }
    assert!(clocks >= 5, "shadow geometry advances from the clock alone");
}

#[test]
fn corner_radius_tracks_combine_with_colors_and_clips() {
    let Some(mut gpu) = gpu() else { return };
    let html = r#"<html><head><style>
        body { margin: 0; background: white }
        .box { width: 70px; height: 35px; margin: 5px; background: red; border: 4px solid blue;
            box-shadow: 2px 3px 4px 2px #555, inset -2px 1px 3px 2px #777;
            outline: 2px solid #333; outline-offset: 1px;
            border-radius: 60px; transition: border-radius 1s linear, background-color 1s linear, border-color 1s linear }
        .box.on { border-radius: 0 20px 0 10px; background: blue; border-color: red }
        #clip { overflow: hidden }
        #clip > div { width: 90px; height: 60px; background: green }
        #key { width: 75px; height: 30px; margin: 5px; background: purple;
            animation: round 2s steps(4, jump-both) infinite alternate }
        @keyframes round { from { border-radius: 0; background-color: purple }
            to { border-radius: 60%; background-color: orange } }
    </style></head><body><div id="p" class="box"></div><div id="clip" class="box"><div></div></div>
        <div id="key"></div></body></html>"#;
    let mut doc = Document::from_html("radius.html", html);
    let viewport = Viewport {
        width: 120.0,
        height: 160.0,
        auto_height: false,
    };
    doc.update(viewport);
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let p = doc.element_by_id("p").unwrap();
    let clip = doc.element_by_id("clip").unwrap();
    let mut clocks = 0;
    let scale = 1.5;
    let mut list = doc.current().unwrap().display_list.scaled(scale);
    gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
    for (time, turn) in [
        (0.0, Some(true)),
        (0.25, None),
        (0.5, None),
        (0.7, Some(false)),
        (0.9, None),
        (1.5, None),
    ] {
        doc.set_time(time);
        if let Some(on) = turn {
            doc.set_class(p, "on", on);
            doc.set_class(clip, "on", on);
        }
        match doc.update(viewport) {
            Damage::None => {
                gpu.renderer.set_time(time);
                clocks += 1;
            }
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
        let image = gpu.renderer.capture(&gpu.device, &gpu.queue, (180, 240));
        let frame = doc.current().unwrap().clone();
        check(&format!("radius-{time}"), &doc.render(&frame, scale), &image, scale);
    }
    assert!(clocks >= 3);
}

#[test]
fn generated_element_animation_matches_the_cpu_reference() {
    let Some(mut gpu) = gpu() else { return };
    let mut doc = Document::from_html(
        "generated-animation.html",
        r#"<html><head><style>
        body { margin: 0; background: white }
        #p::before { content: ""; display: block; width: 30px; height: 20px;
            background: red; transition: background-color 1s linear }
        #p.on::before { background: blue }
        #p::after { content: "X"; display: block; width: 30px; height: 20px;
            background: green; animation: slide 2s linear infinite alternate }
        @keyframes slide { from { transform: translateX(0px); opacity: 0.3 }
            to { transform: translateX(30px); opacity: 1 } }
        #p.gone::after { content: none }
    </style></head><body><div id="p"></div></body></html>"#,
    );
    let viewport = Viewport {
        width: 96.0,
        height: 64.0,
        auto_height: false,
    };
    doc.update(viewport);
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let p = doc.element_by_id("p").unwrap();
    let mut clocks = 0;
    let mut previous = None;
    for (time, action) in [(0.0, 0), (0.1, 1), (0.4, 0), (0.7, 0), (0.8, 2), (1.4, 3)] {
        doc.set_time(time);
        match action {
            1 => {
                doc.set_class(p, "on", true);
            }
            2 => {
                doc.set_class(p, "gone", true);
            }
            3 => {
                doc.set_class(p, "gone", false);
            }
            _ => {}
        }
        let damage = doc.update(viewport);
        let frame = doc.current().unwrap().clone();
        let list = frame.display_list.scaled(1.5);
        if previous.is_some() && damage == Damage::None {
            gpu.renderer.set_time(time);
            clocks += 1;
        } else if let Damage::Paint(ranges) = damage {
            gpu.renderer
                .patch(&gpu.device, &gpu.queue, &list, &ranges, doc.engine_mut());
        } else {
            gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
        }
        let image = gpu.renderer.capture(&gpu.device, &gpu.queue, (144, 96));
        check(&format!("generated-{time}"), &doc.render(&frame, 1.5), &image, 1.5);
        assert!(previous.as_ref() != Some(&image.pixels));
        previous = Some(image.pixels);
    }
    assert!(clocks >= 2, "generated animations advance from the clock alone");
}

/// Transitions the GPU draws from the time alone (a clock that moved uploads four bytes) match the CPU's at
/// each point along them: colors, a border's sides, text inheriting a color, and a fading layer, on curves and in
/// steps, before a delay is up, turned back halfway, and at their ends.
#[test]
fn transitions_match_the_cpu_reference() {
    let Some(mut gpu) = gpu() else { return };
    let html = r#"<html><head><style>body { margin: 0; background: white; font-size: 16px }
        #d { width: 60px; height: 30px; margin: 4px; background: #36c; border: 4px solid #123;
             color: #222; transition: background-color 1s, border-color 1s ease-in 0.25s, color 1s steps(4) }
        #d.on { background: #c63; border-color: #c00 #0c0 #00c #cc0; color: #e33 }
        #f { width: 40px; height: 20px; background: #393; opacity: 0.2; transition: opacity 0.5s linear }
        #f.on { opacity: 1 }</style></head>
        <body><div id="d"><span>Ab</span></div><div id="f"></div></body></html>"#;
    let mut doc = Document::from_html("transitions.html", html);
    let viewport = Viewport {
        width: 120.0,
        height: 90.0,
        auto_height: false,
    };
    assert_eq!(doc.update(viewport), Damage::Full);
    let scale = 1.5;
    let mut list = doc.current().unwrap().display_list.scaled(scale);
    gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
    let (d, f) = (doc.element_by_id("d").unwrap(), doc.element_by_id("f").unwrap());
    // At each time, maybe the classes turned on or off first.
    let steps: [(f64, Option<bool>); 9] = [
        (0.0, Some(true)),
        (0.2, None),
        (0.4, None),
        (0.5, Some(false)),
        (0.7, None),
        (0.9, None),
        (1.3, None),
        (1.8, None),
        (2.5, None),
    ];
    let (mut clock_only, mut last): (usize, Option<Vec<u8>>) = (0, None);
    for (time, turn) in steps {
        doc.set_time(time);
        if let Some(on) = turn {
            doc.set_class(d, "on", on);
            doc.set_class(f, "on", on);
        }
        let name = format!("transition-{time}");
        match doc.update(viewport) {
            Damage::None => {
                gpu.renderer.set_time(doc.current().unwrap().display_list.time);
                clock_only += 1;
            }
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
        let cpu = doc.render(&frame, scale);
        check(&name, &cpu, &gpu_image, scale);
        // Each point along them draws something else (the last three, after they're over, the same).
        if time < 1.5 {
            assert!(last.as_ref() != Some(&gpu_image.pixels), "{name}: moved");
        }
        last = Some(gpu_image.pixels);
    }
    assert!(clock_only >= 4, "{clock_only} frames drawn from the clock alone");
    assert!(!doc.is_animating(), "all over by the end");
}

/// Keyframe animations the GPU draws from the time alone match the CPU's along them: several stops on a curve,
/// steps going back and forth forever, a border's sides, a fade held before its delay and after its end, and one
/// paused partway.
#[test]
fn keyframe_animations_match_the_cpu_reference() {
    let Some(mut gpu) = gpu() else { return };
    let html = r#"<html><head><style>body { margin: 0; background: white; font-size: 16px }
        @keyframes shift { 0% { background-color: #36c } 30% { background-color: #c63 } 70% { background-color: #3c6 } }
        @keyframes blink { 50% { color: transparent } }
        @keyframes sides { to { border-color: #c00 #0c0 #00c #cc0 } }
        @keyframes fade { from { opacity: 0.1 } to { opacity: 0.9 } }
        #d { width: 60px; height: 30px; margin: 4px; background: #222; border: 4px solid #123; color: #222;
             animation: shift 1s ease-in-out infinite, blink 0.5s steps(2, jump-none) infinite alternate,
                        sides 0.8s linear 0.2s 2 alternate-reverse both }
        #f { width: 40px; height: 20px; background: #393; opacity: 0.5; animation: fade 0.6s linear 0.3s both }
        #p { width: 40px; height: 20px; background: #933; animation: shift 1s linear -0.5s paused }</style></head>
        <body><div id="d"><span>Ab</span></div><div id="f"></div><div id="p"></div></body></html>"#;
    let mut doc = Document::from_html("keyframes.html", html);
    let viewport = Viewport {
        width: 120.0,
        height: 110.0,
        auto_height: false,
    };
    assert_eq!(doc.update(viewport), Damage::Full);
    let scale = 1.5;
    let mut list = doc.current().unwrap().display_list.scaled(scale);
    gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
    let (mut clock_only, mut last): (usize, Option<Vec<u8>>) = (0, None);
    for time in [0.1, 0.25, 0.45, 0.7, 0.95, 1.2, 1.6, 2.05, 3.3] {
        doc.set_time(time);
        let name = format!("keyframes-{time}");
        match doc.update(viewport) {
            Damage::None => {
                gpu.renderer.set_time(doc.current().unwrap().display_list.time);
                clock_only += 1;
            }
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
        let cpu = doc.render(&frame, scale);
        check(&name, &cpu, &gpu_image, scale);
        assert!(last.as_ref() != Some(&gpu_image.pixels), "{name}: moved");
        last = Some(gpu_image.pixels);
    }
    assert!(clock_only >= 7, "{clock_only} frames drawn from the clock alone");
    assert!(doc.is_animating(), "the ones that repeat forever still run");
}

/// Transform transitions, worked out on the CPU at each time and uploaded as the transform records they change
/// (nothing else), match the CPU reference along them: a rounded box turning and growing about its origin, with a
/// fading, turned child inside, and one only moving, with text; started, turned back halfway, and over.
#[test]
fn transform_transitions_match_the_cpu_reference() {
    let Some(mut gpu) = gpu() else { return };
    let html = r#"<html><head><style>body { margin: 0; background: white; font-size: 16px }
        #t { width: 50px; height: 30px; margin: 12px; background: #36c; border-radius: 8px; overflow: hidden;
             transition: transform 1s }
        #t.on { transform: rotate(30deg) scale(1.4) }
        #t i { display: block; width: 30px; height: 20px; background: #c63; opacity: 0.6; transform: rotate(10deg) }
        #m { width: 40px; height: 20px; background: #393; color: #fff; transition: transform 0.5s linear }
        #m.on { transform: translate(30px, 5px) }</style></head>
        <body><div id="t"><i>A</i></div><div id="m">Ab</div></body></html>"#;
    let mut doc = Document::from_html("transforms.html", html);
    let viewport = Viewport {
        width: 120.0,
        height: 100.0,
        auto_height: false,
    };
    assert_eq!(doc.update(viewport), Damage::Full);
    let scale = 1.5;
    let mut list = doc.current().unwrap().display_list.scaled(scale);
    gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
    let (t, m) = (doc.element_by_id("t").unwrap(), doc.element_by_id("m").unwrap());
    let steps: [(f64, Option<bool>); 8] = [
        (0.0, Some(true)),
        (0.2, None),
        (0.4, None),
        (0.5, Some(false)),
        (0.6, None),
        (0.8, None),
        (1.2, None),
        (2.0, None),
    ];
    let (mut clock_only, mut last): (usize, Option<Vec<u8>>) = (0, None);
    for (time, turn) in steps {
        doc.set_time(time);
        if let Some(on) = turn {
            doc.set_class(t, "on", on);
            doc.set_class(m, "on", on);
        }
        let name = format!("transform-{time}");
        match doc.update(viewport) {
            Damage::None => {
                gpu.renderer.set_time(doc.current().unwrap().display_list.time);
                // The time, and the records of the transforms that moved: the boxes' and the child's.
                let bytes = gpu.renderer.uploaded();
                assert!((4..=4 + 3 * 64).contains(&bytes), "{name}: {bytes} bytes uploaded");
                clock_only += 1;
            }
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
        let cpu = doc.render(&frame, scale);
        check(&name, &cpu, &gpu_image, scale);
        if time > 0.0 && time < 1.0 {
            assert!(last.as_ref() != Some(&gpu_image.pixels), "{name}: moved");
        }
        last = Some(gpu_image.pixels);
    }
    assert!(clock_only >= 3, "{clock_only} frames drawn from the clock alone");
    assert!(!doc.is_animating(), "all over by the end");
}

/// Lottie layer masks (adding, subtracting at an animated opacity, inverted, differences), drawn whole at several
/// moments, then ticked with GPU patches that rewrite the mask clips in place.
#[test]
fn lottie_masks_match_the_cpu_reference() {
    let Some(mut gpu) = gpu() else { return };
    let page = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/clips.html");
    let mut doc = Document::open(&page).unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let viewport = Viewport {
        width: 1000.0,
        height: 750.0,
        auto_height: true,
    };
    for (i, t) in [0.4, 1.1, 2.5].into_iter().enumerate() {
        doc.set_time(t);
        compare(&format!("masks{i}"), &mut doc, &mut gpu, viewport, 1.0);
    }
    let scale = 1.5;
    doc.set_time(0.0);
    doc.update(viewport);
    let mut list = doc.current().unwrap().display_list.scaled(scale);
    gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
    for (i, t) in [0.2, 0.7, 1.3, 1.9, 2.6].into_iter().enumerate() {
        doc.set_time(t);
        let Damage::Paint(ranges) = doc.update(viewport) else {
            panic!("tick {i}: expected a paint-only update")
        };
        let frame = doc.current().unwrap();
        list.patch_scaled(&frame.display_list, &ranges, scale);
        assert!(
            gpu.renderer
                .patch(&gpu.device, &gpu.queue, &list, &ranges, doc.engine_mut()),
            "tick {i}: patched"
        );
        let size = (list.size.0.ceil() as u32, list.size.1.ceil() as u32);
        let gpu_image = gpu.renderer.capture(&gpu.device, &gpu.queue, size);
        let frame = doc.current().unwrap().clone();
        let cpu = doc.render(&frame, scale);
        check(&format!("masks-tick{i}"), &cpu, &gpu_image, scale);
    }
}

/// Lottie layer effects (an animated blur, a drop shadow growing, a fill, a tint, a tritone, a stroke along a mask
/// growing, and a tritone after a big blur and a tint, mixing more of the color back as it plays), drawn whole, then ticked by the clock alone: each tick is paint-only, and a filter whose steps changed is
/// prepared again, as a host does when a patch can't be made.
#[test]
fn lottie_effects_match_the_cpu_reference() {
    let Some(mut gpu) = gpu() else { return };
    let cases = [
        "effect-blur",
        "effect-drop-shadow",
        "effect-fill",
        "effect-tint",
        "effect-tritone",
        "effect-stroke",
        "tritone-mixed",
    ];
    let tags: String = cases
        .iter()
        .map(|c| format!(r#"<lottie src="{c}.json" width="100" height="100" loop></lottie>"#))
        .collect();
    let html = format!("<html><body style='margin:0;background:white'>{tags}</body></html>");
    let mut doc = Document::from_html("effects.html", &html);
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conform/lottie/cases");
    for c in cases {
        let json = if c == "tritone-mixed" {
            let json = std::fs::read_to_string(dir.join("effect-tritone.json")).unwrap();
            let blur = r#"{"ty":29,"ef":[{"ty":0,"v":{"a":0,"k":40}}]}"#;
            let tint = r#"{"ty":20,"ef":[{"ty":2,"v":{"a":0,"k":[0,0,0.3,1]}},{"ty":2,"v":{"a":0,"k":[1,1,0.8,1]}},{"ty":0,"v":{"a":0,"k":70}}]}"#;
            let blend = r#"{"a":1,"k":[{"t":0,"s":[0]},{"t":20,"s":[60]}]}}]}]"#;
            json.replacen(r#""ef":[{"ty":23"#, &format!(r#""ef":[{blur},{tint},{{"ty":23"#), 1)
                .replacen(r#"{"a":0,"k":0}}]}]"#, blend, 1)
        } else {
            std::fs::read_to_string(dir.join(format!("{c}.json"))).unwrap()
        };
        doc.set_animation(&format!("{c}.json"), &json).unwrap();
        let warnings = doc.animation_warnings(&format!("{c}.json"));
        // The stroke's brush is said to be drawn hard.
        assert_eq!(warnings.len(), usize::from(c == "effect-stroke"), "{c}: {warnings:?}");
    }
    // Blocks, one under another.
    let viewport = Viewport {
        width: 110.0,
        height: 710.0,
        auto_height: false,
    };
    for (i, t) in [0.0, 0.2].into_iter().enumerate() {
        doc.set_time(t);
        compare(&format!("effects{i}"), &mut doc, &mut gpu, viewport, 1.0);
    }
    let scale = 1.5;
    doc.set_time(0.0);
    doc.update(viewport);
    let mut list = doc.current().unwrap().display_list.scaled(scale);
    gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
    for (i, t) in [0.1, 0.25, 0.4].into_iter().enumerate() {
        doc.set_time(t);
        let Damage::Paint(ranges) = doc.update(viewport) else {
            panic!("tick {i}: expected a paint-only update")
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
        check(&format!("effects-tick{i}"), &cpu, &gpu_image, scale);
    }
}

/// Feathered Lottie masks (adding, in every mode, inverted; the feather growing from nothing) draw on the GPU as on
/// the CPU, whole and ticked by the clock, prepared again when a patch can't be made.
#[test]
fn lottie_feathered_masks_match_the_cpu_reference() {
    let Some(mut gpu) = gpu() else { return };
    let cases = ["masks", "mask-modes", "mask-inverted"];
    let tags: String = cases
        .iter()
        .map(|c| format!(r#"<lottie src="{c}.json" width="100" height="100" loop></lottie>"#))
        .collect();
    let html = format!(r#"<html><body style="margin: 0; background: white">{tags}</body></html>"#);
    let mut doc = Document::from_html("feather.html", &html);
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conform/lottie/cases");
    let feather = r#""f":{"a":1,"k":[{"t":0,"s":[0,0]},{"t":20,"s":[8,8]}]},"mode":"a""#;
    for c in cases {
        let json = std::fs::read_to_string(dir.join(format!("{c}.json"))).unwrap();
        let json = json.replace(r#""mode":"a""#, feather);
        doc.set_animation(&format!("{c}.json"), &json).unwrap();
    }
    let viewport = Viewport {
        width: 110.0,
        height: 310.0,
        auto_height: false,
    };
    for (i, t) in [0.0, 0.4].into_iter().enumerate() {
        doc.set_time(t);
        compare(&format!("feather{i}"), &mut doc, &mut gpu, viewport, 1.0);
    }
    let scale = 1.5;
    doc.set_time(0.0);
    doc.update(viewport);
    let mut list = doc.current().unwrap().display_list.scaled(scale);
    gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
    for (i, t) in [0.2, 0.5, 0.9].into_iter().enumerate() {
        doc.set_time(t);
        let Damage::Paint(ranges) = doc.update(viewport) else {
            panic!("tick {i}: expected a paint-only update")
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
        check(&format!("feather-tick{i}"), &cpu, &gpu_image, scale);
    }
}

/// Lottie text layers (glyphs the files carry, moving, wrapped, stroked, changing document; and text in the page's
/// font) draw on the GPU as on the CPU, whole and as the clock moves them.
#[test]
fn lottie_text_matches_the_cpu_reference() {
    let Some(mut gpu) = gpu() else { return };
    let cases = ["text-glyphs", "text-box", "text-stroke", "text-documents", "text-font"];
    let tags: String = cases
        .iter()
        .map(|c| format!(r#"<lottie src="{c}.json" width="100" height="100" loop></lottie>"#))
        .collect();
    let html = format!(r#"<html><body style="margin: 0; background: white">{tags}</body></html>"#);
    let mut doc = Document::from_html("text.html", &html);
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conform/lottie/cases");
    for c in cases {
        let json = std::fs::read_to_string(dir.join(format!("{c}.json"))).unwrap();
        doc.set_animation(&format!("{c}.json"), &json).unwrap();
        let warnings = doc.animation_warnings(&format!("{c}.json"));
        assert!(warnings.is_empty(), "{c}: {warnings:?}");
    }
    let viewport = Viewport {
        width: 110.0,
        height: 510.0,
        auto_height: false,
    };
    for (i, t) in [0.0, 0.5].into_iter().enumerate() {
        doc.set_time(t);
        compare(&format!("text{i}"), &mut doc, &mut gpu, viewport, 1.5);
    }
}

/// An animation's masks (a dashed stroke still draws from one), new every frame, fill the atlas's path
/// shelves until a patch can't place one: then they're let go of without the glyphs and the page's own
/// paths, and what's drawn still matches, frame after frame, both sides of it.
#[test]
fn animated_masks_that_fill_the_atlas_match_the_cpu_reference() {
    let Some(mut gpu) = gpu() else { return };
    let html = r##"<html><head><style>body { margin: 0; font-size: 14px; background: white }</style></head><body>
        <p>Words drawn before the animation, kept when its masks go.</p>
        <svg width="24" height="24"><path d="M2 2H22L12 22Z" fill="#c63"/></svg>
        <svg width="300" height="300"><path id="m" d="M0 0H300L150 300Z" fill="#36c"
            stroke="#025" stroke-width="6" stroke-dasharray="9 5"/>
            <defs><clipPath id="k"><path id="k1" d="M0 0H150V150Z"/><path id="k2" d="M300 300H150V150Z"/></clipPath>
            </defs><rect width="300" height="300" fill="#3a3" fill-opacity="0.5" clip-path="url(#k)"/></svg>
    </body></html>"##;
    let mut doc = Document::from_html("atlas-fill.html", html);
    let viewport = Viewport {
        width: 320.0,
        height: 400.0,
        auto_height: false,
    };
    assert_eq!(doc.update(viewport), Damage::Full);
    let mut list = doc.current().unwrap().display_list.clone();
    gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
    let (m, k1, k2) = (
        doc.element_by_id("m").unwrap(),
        doc.element_by_id("k1").unwrap(),
        doc.element_by_id("k2").unwrap(),
    );
    let mut rebuilt = 0;
    for step in 1..=60 {
        let x = 4 * step;
        _ = doc.set_attr(m, "d", Some(&format!("M0 0H300L{x} 300Z")));
        _ = doc.set_attr(k1, "d", Some(&format!("M0 0H{}V150Z", 150 + x / 2)));
        _ = doc.set_attr(k2, "d", Some(&format!("M300 300H{}V150Z", 150 - x / 2)));
        let Damage::Paint(ranges) = doc.update(viewport) else {
            panic!("step {step}: expected a paint-only update")
        };
        list.patch_scaled(&doc.current().unwrap().display_list, &ranges, 1.0);
        if !gpu
            .renderer
            .patch(&gpu.device, &gpu.queue, &list, &ranges, doc.engine_mut())
        {
            rebuilt += 1;
        }
        let size = (list.size.0.ceil() as u32, list.size.1.ceil() as u32);
        let gpu_image = gpu.renderer.capture(&gpu.device, &gpu.queue, size);
        let frame = doc.current().unwrap().clone();
        let cpu = doc.render(&frame, 1.0);
        check(&format!("atlas-fill-{step}"), &cpu, &gpu_image, 1.0);
    }
    assert!(rebuilt > 0, "the masks never filled the atlas");
}

/// The light an effect adds around its box has no alpha, and the layer it's in shows it all the same: one that's apart,
/// one that's blended and one that's masked.
#[test]
fn light_in_a_layer_matches_the_cpu_reference() {
    let Some(mut gpu) = gpu() else { return };
    let html = r#"<html><head><style>body { margin: 0; background: #102 }
        .zap { width: 60px; height: 30px; margin: 18px; effect: lightning; --lightning-color: #8cf; --lightning-reach: 8px }
        #apart { isolation: isolate; opacity: 0.6 }
        #blended { mix-blend-mode: screen }
        #masked { mask-image: linear-gradient(90deg, #000, transparent) }</style></head>
        <body><div id="apart"><div class="zap"></div></div><div id="blended"><div class="zap"></div></div>
        <div id="masked"><div class="zap"></div></div></body></html>"#;
    let mut doc = Document::from_html("light.html", html);
    doc.register_effect("lightning", ruin::fx::lightning::Lightning::default());
    doc.set_time(0.3);
    let viewport = Viewport {
        width: 100.0,
        height: 200.0,
        auto_height: false,
    };
    doc.update(viewport);
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let frame = doc.current().unwrap().clone();
    let cpu = doc.render(&frame, 1.0);
    for top in [0, 66, 132] {
        let light = |(x, y)| cpu.pixel(x, y)[2] > 0x22 + 20;
        let lit = (top..top + 66)
            .flat_map(|y| (0..100).map(move |x| (x, y)))
            .filter(|&at| light(at));
        assert!(lit.count() > 50, "no light shows from {top}");
    }
    gpu.renderer
        .prepare(&gpu.device, &gpu.queue, &frame.display_list, doc.engine_mut());
    let gpu_image = gpu.renderer.capture(&gpu.device, &gpu.queue, (100, 200));
    check("light-in-layers", &cpu, &gpu_image, 1.0);
}

/// A registered effect the GPU draws matches the CPU's, frame after frame from the clock alone, through a
/// parameter changed live, a box that moved, an opacity around it and rounded corners.
#[test]
fn effects_match_the_cpu_reference() {
    let Some(mut gpu) = gpu() else { return };
    let html = r#"<html><head><style>body { margin: 0; background: #102 }
        .zap { width: 60px; height: 30px; margin: 18px; background: #224; effect: lightning;
               --lightning-color: #8cf; --lightning-reach: 8px }
        .zap.hot { --lightning-color: #fc6; --lightning-strikes: 3 }
        #r { border-radius: 12px }
        #o { opacity: 0.5 }
        #m.moved { margin-left: 40px }
        #r { transition: --lightning-reach 0.4s ease-out, --lightning-color 0.4s linear }
        #r.wide { --lightning-reach: 16px; --lightning-color: #f6a }</style></head>
        <body><div class="zap" id="z"></div><div class="zap" id="r"></div>
        <div id="o"><div class="zap"></div></div><div class="zap" id="m"></div></body></html>"#;
    let mut doc = Document::from_html("effects.html", html);
    doc.register_effect("lightning", ruin::fx::lightning::Lightning::default());
    let viewport = Viewport {
        width: 160.0,
        height: 300.0,
        auto_height: false,
    };
    assert_eq!(doc.update(viewport), Damage::Full);
    assert!(doc.is_animating(), "an effect draws a new frame each time");
    let scale = 1.5;
    let mut list = doc.current().unwrap().display_list.scaled(scale);
    gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
    let (z, m) = (doc.element_by_id("z").unwrap(), doc.element_by_id("m").unwrap());
    let r = doc.element_by_id("r").unwrap();
    type Step = (f64, Option<Box<dyn Fn(&mut Document)>>);
    let steps: Vec<Step> = vec![
        (0.0, None),
        (0.1, None),
        (0.25, Some(Box::new(move |d| _ = d.set_class(z, "hot", true)))),
        (0.4, None),
        (0.5, Some(Box::new(move |d| _ = d.set_class(m, "moved", true)))),
        (0.7, None),
        (0.8, Some(Box::new(move |d| _ = d.set_class(r, "wide", true)))),
        (0.95, None),
        (1.1, None),
        (1.4, None),
    ];
    let (mut clock_only, mut last): (usize, Option<Vec<u8>>) = (0, None);
    for (time, change) in steps {
        doc.set_time(time);
        if let Some(change) = change {
            change(&mut doc);
        }
        match doc.update(viewport) {
            Damage::None => {
                gpu.renderer.set_time(doc.current().unwrap().display_list.time);
                clock_only += 1;
            }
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
        let cpu = doc.render(&frame, scale);
        check(&format!("effects-{time}"), &cpu, &gpu_image, scale);
        assert!(last.as_ref() != Some(&gpu_image.pixels), "{time}: a new frame");
        last = Some(gpu_image.pixels);
    }
    assert!(clock_only >= 3, "{clock_only} frames drawn from the clock alone");
}

/// Lottie merge paths filled (adding, subtracting, intersecting and excluding a moving circle from a square, one
/// with a gradient, all of them repeated) draw on the GPU as on the CPU, whole and ticked by the clock.
#[test]
fn lottie_merge_paths_match_the_cpu_reference() {
    let Some(mut gpu) = gpu() else { return };
    let group = |mode: u32, x: f32, y: f32, fill: &str| {
        format!(
            r#"{{"ty":"gr","it":[{{"ty":"rc","p":{{"a":0,"k":[20,20]}},"s":{{"a":0,"k":[32,32]}},"r":{{"a":0,"k":4}}}},
            {{"ty":"el","p":{{"a":1,"k":[{{"t":0,"s":[30,30]}},{{"t":20,"s":[12,34]}}]}},"s":{{"a":0,"k":[26,26]}}}},
            {{"ty":"mm","mm":{mode}}},{fill},{{"ty":"tr","p":{{"a":0,"k":[{x},{y}]}},"a":{{"a":0,"k":[0,0]}},
            "s":{{"a":0,"k":[100,100]}},"r":{{"a":0,"k":10}},"o":{{"a":0,"k":100}}}}]}}"#
        )
    };
    let solid = |c: &str| format!(r#"{{"ty":"fl","c":{{"a":0,"k":[{c},1]}},"o":{{"a":0,"k":90}}}}"#);
    let gradient = r#"{"ty":"gf","o":{"a":0,"k":100},"r":2,"t":1,"s":{"a":0,"k":[0,0]},"e":{"a":0,"k":[40,40]},
        "g":{"p":2,"k":{"a":0,"k":[0,0.1,0.3,0.9,1,0.9,0.6,0.1]}}}"#;
    let repeater = r#"{"ty":"rp","c":{"a":0,"k":2},"o":{"a":0,"k":0},"m":1,"tr":{"ty":"tr","p":{"a":0,"k":[8,0]},
        "a":{"a":0,"k":[0,0]},"s":{"a":0,"k":[100,100]},"r":{"a":0,"k":0},"so":{"a":0,"k":100},"eo":{"a":0,"k":50}}}"#;
    let shapes = [
        group(2, 2.0, 2.0, &solid("0.9,0.2,0.2")),
        group(3, 52.0, 2.0, &solid("0.2,0.6,0.9")),
        group(4, 2.0, 52.0, gradient),
        format!("{},{repeater}", group(5, 46.0, 52.0, &solid("0.3,0.7,0.3"))),
    ]
    .join(",");
    let json = format!(
        r#"{{"v":"5.7.0","fr":30,"ip":0,"op":30,"w":100,"h":100,"layers":[{{"ty":4,"ind":1,"ip":0,"op":30,"st":0,
        "ks":{{}},"shapes":[{shapes}]}}]}}"#
    );
    let html = r#"<html><body style="margin: 0; background: white"><lottie src="merge.json" width="100" height="100" loop></lottie></body></html>"#;
    let mut doc = Document::from_html("merge.html", html);
    doc.set_animation("merge.json", &json).unwrap();
    let warnings = doc.animation_warnings("merge.json");
    assert!(warnings.is_empty(), "{warnings:?}");
    let viewport = Viewport {
        width: 110.0,
        height: 110.0,
        auto_height: false,
    };
    for (i, t) in [0.0, 0.4].into_iter().enumerate() {
        doc.set_time(t);
        compare(&format!("merge{i}"), &mut doc, &mut gpu, viewport, 1.0);
    }
    let scale = 1.5;
    doc.set_time(0.0);
    doc.update(viewport);
    let mut list = doc.current().unwrap().display_list.scaled(scale);
    gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
    for (i, t) in [0.2, 0.5].into_iter().enumerate() {
        doc.set_time(t);
        let Damage::Paint(ranges) = doc.update(viewport) else {
            panic!("tick {i}: expected a paint-only update")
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
        check(&format!("merge-tick{i}"), &cpu, &gpu_image, scale);
    }
}

/// Lottie effects whose parameters animate (a fill's opacity, a tint's amount, a tritone's blend, a blur's
/// blurriness, a drop shadow's direction and distance) are patched in place tick after tick, their passes kept, and
/// draw as the CPU does; one that outgrows its passes is built again, with room to grow.
#[test]
fn lottie_effects_patch_their_parameters_in_place() {
    let Some(mut gpu) = gpu() else { return };
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conform/lottie/cases");
    let read = |c: &str| std::fs::read_to_string(dir.join(format!("{c}.json"))).unwrap();
    let keys = |from: f32, to: f32| format!(r#"{{"a":1,"k":[{{"t":0,"s":[{from}]}},{{"t":20,"s":[{to}]}}]}}"#);
    let blur = r#"{"ty":29,"ef":[{"ty":0,"v":{"a":0,"k":40}}]}"#;
    let tint = r#"{"ty":20,"ef":[{"ty":2,"v":{"a":0,"k":[0,0,0.3,1]}},{"ty":2,"v":{"a":0,"k":[1,1,0.8,1]}},{"ty":0,"v":{"a":0,"k":70}}]}"#;
    let cases = [
        (
            "fill",
            read("effect-fill").replacen(
                r#""nm":"Opacity","v":{"a":0,"k":0.8}"#,
                &format!(r#""v":{}"#, keys(0.2, 1.0)),
                1,
            ),
        ),
        (
            "tint",
            read("effect-tint").replacen(
                r#""nm":"Amount to Tint","v":{"a":0,"k":80}"#,
                &format!(r#""v":{}"#, keys(10.0, 90.0)),
                1,
            ),
        ),
        (
            "tritone",
            read("effect-tritone")
                .replacen(r#""ef":[{"ty":23"#, &format!(r#""ef":[{blur},{tint},{{"ty":23"#), 1)
                .replacen(r#"{"a":0,"k":0}}]}]"#, &format!("{}}}]}}]", keys(0.0, 60.0)), 1),
        ),
        ("blur", read("effect-blur")),
        (
            "shadow",
            read("effect-drop-shadow").replacen(
                r#""nm":"Direction","v":{"a":0,"k":135}"#,
                &format!(r#""v":{}"#, keys(135.0, 200.0)),
                1,
            ),
        ),
    ];
    let tags: String = cases
        .iter()
        .map(|(c, _)| format!(r#"<lottie src="{c}.json" width="100" height="100" loop></lottie>"#))
        .collect();
    let html = format!("<html><body style='margin:0;background:white'>{tags}</body></html>");
    let mut doc = Document::from_html("patched-effects.html", &html);
    for (c, json) in &cases {
        doc.set_animation(&format!("{c}.json"), json).unwrap();
        let warnings = doc.animation_warnings(&format!("{c}.json"));
        assert!(warnings.is_empty(), "{c}: {warnings:?}");
    }
    let viewport = Viewport {
        width: 110.0,
        height: 510.0,
        auto_height: false,
    };
    let scale = 1.25;
    doc.set_time(0.1);
    doc.update(viewport);
    let mut list = doc.current().unwrap().display_list.scaled(scale);
    gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
    let (mut patched, mut built) = (0, Vec::new());
    for tick in 0..12 {
        let t = 0.12 + 0.04 * tick as f64;
        doc.set_time(t);
        let Damage::Paint(ranges) = doc.update(viewport) else {
            panic!("tick {tick}: expected a paint-only update")
        };
        let frame = doc.current().unwrap();
        list.patch_scaled(&frame.display_list, &ranges, scale);
        if gpu
            .renderer
            .patch(&gpu.device, &gpu.queue, &list, &ranges, doc.engine_mut())
        {
            patched += 1;
        } else {
            built.push((tick, gpu.renderer.core().last_update().fallback));
            gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
        }
        let size = (list.size.0.ceil() as u32, list.size.1.ceil() as u32);
        let gpu_image = gpu.renderer.capture(&gpu.device, &gpu.queue, size);
        let frame = doc.current().unwrap().clone();
        let cpu = doc.render(&frame, scale);
        check(&format!("patched-effects-{tick}"), &cpu, &gpu_image, scale);
    }
    // The blur grows past its room now and then; everything else fits.
    assert!(patched >= 9, "patched {patched} of 12, built at {built:?}");
}

/// A clip path that animates changes in place frame after frame, each kind of shape, over text, a border, a
/// gradient and a turned box, and what a renderer that kept its records draws is what the CPU does.
#[test]
fn animated_clip_paths_match_the_cpu_reference() {
    let Some(mut gpu) = gpu() else { return };
    let html = r#"<html><head><style>body { margin: 0; background: white; font-size: 14px }
        div { width: 90px; height: 60px; margin: 5px; background: linear-gradient(90deg, #c33, #36c); color: white;
              border: 2px solid #222; box-sizing: border-box; animation: inset 1s linear infinite alternate }
        #circle { animation-name: circle }
        #ellipse { animation-name: ellipse; transform: rotate(12deg) }
        #polygon { animation-name: polygon }
        #path { animation-name: path }
        @keyframes inset { from { clip-path: inset(0 80% 0 0) } to { clip-path: inset(4px round 20px 0) } }
        @keyframes circle { from { clip-path: circle(4px at 0 0) } to { clip-path: circle(70% at 60% 50%) } }
        @keyframes ellipse { from { clip-path: ellipse(8px 60%) } to { clip-path: ellipse(60% 8px at 30% 50%) } }
        @keyframes polygon { from { clip-path: polygon(0 0, 100% 0, 50% 100%) } to { clip-path: polygon(50% 0, 100% 100%, 0 100%) } }
        @keyframes path { from { clip-path: path('M0 0 Q40 10 90 0 L45 60 Z') } to { clip-path: path('M0 20 Q40 60 90 20 L45 0 Z') } }
        </style></head><body><div id="inset">inset</div><div id="circle">circle</div><div id="ellipse">ellipse</div>
        <div id="polygon">polygon</div><div id="path">path</div></body></html>"#;
    let mut doc = Document::from_html("clip-animation.html", html);
    let viewport = Viewport {
        width: 100.0,
        height: 330.0,
        auto_height: false,
    };
    assert_eq!(doc.update(viewport), Damage::Full);
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let mut list = doc.current().unwrap().display_list.clone();
    gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
    for step in 1..=20 {
        doc.set_time(f64::from(step) * 0.0817);
        let Damage::Paint(ranges) = doc.update(viewport) else {
            panic!("step {step}: expected a paint-only update")
        };
        list.patch_scaled(&doc.current().unwrap().display_list, &ranges, 1.0);
        let patched = gpu
            .renderer
            .patch(&gpu.device, &gpu.queue, &list, &ranges, doc.engine_mut());
        assert!(patched, "step {step} was built again");
        let size = (list.size.0.ceil() as u32, list.size.1.ceil() as u32);
        let gpu_image = gpu.renderer.capture(&gpu.device, &gpu.queue, size);
        let frame = doc.current().unwrap().clone();
        let cpu = doc.render(&frame, 1.0);
        check(&format!("clip-animation-{step}"), &cpu, &gpu_image, 1.0);
    }
}

/// More keyframes than a byte counts, each with its own color, are all there on the GPU.
#[test]
fn three_hundred_keyframes_all_draw() {
    let Some(mut gpu) = gpu() else { return };
    let keyframes: String = (0..=300)
        .map(|k| {
            format!(
                "{}% {{ background-color: rgb({}, {}, 60) }} ",
                k as f32 / 3.0,
                k * 7 % 256,
                k * 5 / 6
            )
        })
        .collect();
    let html = format!(
        "<style>body {{ margin: 0; background: white }} div {{ width: 40px; height: 30px; \
         animation: many 1s linear infinite alternate }} @keyframes many {{ {keyframes} }}</style><div></div>"
    );
    let vp = Viewport {
        width: 60.0,
        height: 40.0,
        auto_height: false,
    };
    let mut doc = Document::from_html("many-keyframes.html", &html);
    doc.update(vp);
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let list = doc.current().unwrap().display_list.clone();
    gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
    for time in [0.0, 0.04, 0.3, 0.6, 0.855, 0.99, 1.05] {
        doc.set_time(time);
        assert_eq!(doc.update(vp), Damage::None);
        let frame = doc.current().unwrap().clone();
        gpu.renderer.set_time(time);
        let drawn = gpu.renderer.capture(&gpu.device, &gpu.queue, (60, 40));
        check(&format!("many-keyframes-{time}"), &doc.render(&frame, 1.0), &drawn, 1.0);
    }
}
