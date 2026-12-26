//! Gradients drawn from their ramps (strips baked from their stops) match the CPU reference, which walks the stops:
//! many stops, hard and near-hard stops, transparent ends, repeating, tiled and conic gradients, and stops that
//! animate, patched each frame.

use crate::common::*;
use ruin::document::{Damage, Document, Viewport};

const PAGE: &str = r##"<html><head><style>
    body { margin: 0; background: #fff }
    div { width: 100%; height: 40px }
    #two { background: linear-gradient(90deg, #e63946, #219ebc) }
    #many { background: linear-gradient(90deg, #000, #f00 7%, #ff0 13%, #0f0 21%, #0ff 30%, #00f 38%, #f0f 45%,
        #fff 52%, #888 60%, #f80 66%, #08f 73%, #8f0 80%, #f08 86%, #0f8 93%, #000) }
    #hard { background: linear-gradient(90deg, #e63946 0 30%, #219ebc 30% 60%, #ffb703 60%) }
    #sky { background: linear-gradient(180deg, #060818 0%, #121433 26%, #2c1d4f 44%, #6b2f5c 54%, #c4574e 60%,
        #3a1a33 60.2%, #12101f 72%, #07060d 100%) }
    #clear { background: linear-gradient(90deg, transparent 20%, rgba(33, 158, 188, 0.6) 50%, transparent 80%) }
    #radial { background: radial-gradient(circle at 30% 50%, #fff 0 8%, #ffd6f0 16%, #ff5fb4 38%, #7b2cff 70%,
        rgba(40, 10, 80, 0) 72%) }
    #ellipse { background: radial-gradient(ellipse at 70% 40%, rgba(255, 246, 232, 0.9), rgba(255, 217, 176, 0.5) 45%,
        rgba(176, 96, 122, 0.2)) }
    #conic { background: conic-gradient(from 30deg at 30% 60%, #e63946, #ffb703 120deg, #219ebc 0.6turn, #e63946) }
    #rradial { background: repeating-radial-gradient(circle at 20% 50%, #264653 0 6px, #e9c46a 6px 9px, #264653 14px) }
    #rconic { background: repeating-conic-gradient(from 10deg, #e63946 0 15deg, #f1faee 15deg 30deg) }
    #rlinear { background: repeating-linear-gradient(30deg, #264653 4px, #e9c46a 9px, #264653 14px) }
    #stars { background: radial-gradient(circle, rgba(255, 255, 255, 0.9) 0 1px, transparent 1.6px) 0 0 / 23px 17px,
        radial-gradient(circle, rgba(200, 220, 255, 0.7) 0 1px, transparent 1.5px) 7px 5px / 31px 19px, #123 }
    #dots { background: radial-gradient(circle closest-side, #fb8500 80%, #0000) 0 0 / 14px 11px }
    #grid { background: linear-gradient(#0000 7px, #8ecae6 7px) 3px 2px / 9px 9px,
        linear-gradient(90deg, #0000 7px, #219ebc 7px) 0 0 / 9px 9px }
    #turned { background: linear-gradient(90deg, #e63946, #ffb703 40%, #219ebc); transform: rotate(4deg) }
</style></head><body>
    <div id="two"></div><div id="many"></div><div id="hard"></div><div id="sky"></div><div id="clear"></div>
    <div id="radial"></div><div id="ellipse"></div><div id="conic"></div><div id="rradial"></div>
    <div id="rconic"></div><div id="rlinear"></div><div id="stars"></div><div id="dots"></div><div id="grid"></div>
    <div id="turned"></div>
</body></html>"##;

/// Every kind of fill gradient, from its ramp on the GPU and its stops on the CPU, at fractional scales too.
#[test]
fn gradient_ramps_match_the_cpu_stop_loop() {
    let Some(mut gpu) = gpu() else {
        assert!(std::env::var_os("RUIN_REQUIRE_GPU").is_none(), "GPU required");
        return;
    };
    let mut doc = Document::from_html("ramps.html", PAGE);
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    for width in [240.0, 397.0] {
        for scale in [1.0, 1.5, 2.0] {
            let viewport = Viewport {
                width,
                height: 600.0,
                auto_height: false,
            };
            compare(&format!("ramps-{width}"), &mut doc, &mut gpu, viewport, scale);
        }
    }
}

/// Stops animated through registered custom properties restyle each frame; each patch writes the gradient's ramp
/// over its old one, uploading only that, and draws what the CPU does.
#[test]
fn animated_stops_patch_their_ramps_in_place() {
    let Some(mut gpu) = gpu() else {
        assert!(std::env::var_os("RUIN_REQUIRE_GPU").is_none(), "GPU required");
        return;
    };
    let html = r##"<html><head><style>
        @property --c { syntax: '<color>'; inherits: false; initial-value: #e63946 }
        @property --at { syntax: '<percentage>'; inherits: false; initial-value: 20% }
        @keyframes shift { to { --c: #219ebc; --at: 70% } }
        body { margin: 0; background: #fff }
        div { width: 160px; height: 40px; margin: 2px }
        #a { background: linear-gradient(90deg, #ffb703, #8ecae6 10%, var(--c) var(--at), #fb8500 85%, #023047);
            animation: shift 1s linear }
        #b { background: radial-gradient(circle, var(--c) 0 var(--at), transparent 80%); animation: shift 1s linear }
        #s { background: linear-gradient(90deg, #8ecae6, #fb8500, #023047, #ffb703, #219ebc, #e63946) }
    </style></head><body><div id="a"></div><div id="b"></div><div id="s"></div></body></html>"##;
    let mut doc = Document::from_html("animated.html", html);
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let viewport = Viewport {
        width: 200.0,
        height: 140.0,
        auto_height: false,
    };
    assert_eq!(doc.update(viewport), Damage::Full);
    let mut list = doc.current().unwrap().display_list.clone();
    gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
    let full = gpu.renderer.uploaded();
    for time in [0.1, 0.35, 0.6, 0.85] {
        doc.set_time(time);
        let Damage::Paint(ranges) = doc.update(viewport) else {
            panic!("{time}: expected a paint-only update")
        };
        list.patch_scaled(&doc.current().unwrap().display_list, &ranges, 1.0);
        assert!(
            gpu.renderer
                .patch(&gpu.device, &gpu.queue, &list, &ranges, doc.engine_mut()),
            "{time}: patched"
        );
        // The two gradients' stops and ramps, not every buffer (`ruin::render`'s recolor tests check the writes).
        let uploaded = gpu.renderer.uploaded();
        assert!(uploaded < full, "{time}: {uploaded} of {full} bytes uploaded");
        let size = (list.size.0.ceil() as u32, list.size.1.ceil() as u32);
        let gpu_image = gpu.renderer.capture(&gpu.device, &gpu.queue, size);
        let frame = doc.current().unwrap().clone();
        let cpu = doc.render(&frame, 1.0);
        check(&format!("animated-{time}"), &cpu, &gpu_image, 1.0);
    }
}

/// Small tiled dots, mostly transparent, whose clear pixels draw nothing before coverage, tiles and clips are worked
/// out: under rounded corners, a rotation, a clip and opacity they still match the CPU, which colors every pixel.
#[test]
fn tiled_dots_skip_their_clear_pixels_exactly() {
    let Some(mut gpu) = gpu() else {
        assert!(std::env::var_os("RUIN_REQUIRE_GPU").is_none(), "GPU required");
        return;
    };
    let html = r##"<html><head><style>
        body { margin: 0; background: #0b1020 }
        div { width: 180px; height: 90px; margin: 6px }
        .stars { background: radial-gradient(circle, rgba(255, 255, 255, 0.9) 0 1px, transparent 1.6px) 0 0 / 13px 9px,
            radial-gradient(circle, rgba(200, 220, 255, 0.7) 0 1px, transparent 1.5px) 5px 3px / 17px 11px,
            radial-gradient(circle, rgba(255, 220, 240, 0.6) 0 0.8px, transparent 1.3px) 9px 6px / 7px 5px }
        #round { border-radius: 24px 8px }
        #turned { transform: rotate(7deg) scale(1.1) }
        #cut { overflow: hidden; border-radius: 30px } #cut > div { margin: -10px; width: 220px; height: 110px }
        #faded { opacity: 0.6 }
        #rings { background: repeating-radial-gradient(circle at 30% 40%, transparent 0 4px, #ffb703 4px 5px,
            transparent 5px 9px) }
        #vignette { background: radial-gradient(ellipse at center, transparent 55%, rgba(0, 0, 0, 0.7)) }
    </style></head><body>
        <div class="stars" id="round"></div><div class="stars" id="turned"></div>
        <div id="cut"><div class="stars"></div></div><div class="stars" id="faded"></div>
        <div id="rings"></div><div id="vignette"></div>
    </body></html>"##;
    let mut doc = Document::from_html("dots.html", html);
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    for scale in [1.0, 1.25, 2.0] {
        let viewport = Viewport {
            width: 220.0,
            height: 640.0,
            auto_height: false,
        };
        compare("tiled-dots", &mut doc, &mut gpu, viewport, scale);
    }
}

/// Glows and fades that turn transparent before their box's edges draw only the box around what they color (the
/// vertex stage's `gradient_reach`): ellipses and circles near corners, linear fades at either end and both, turned,
/// seen in perspective, tiled without repeating and inside rounded clips, all as the CPU colors every pixel.
#[test]
fn fading_gradients_draw_only_where_they_color() {
    let Some(mut gpu) = gpu() else {
        assert!(std::env::var_os("RUIN_REQUIRE_GPU").is_none(), "GPU required");
        return;
    };
    let html = r##"<html><head><style>
        body { margin: 0; background: #0b1020 }
        div { width: 230px; height: 120px; margin: 4px }
        #glow { background: radial-gradient(ellipse at 78% 40%, rgba(120, 60, 200, 0.8), transparent 60%),
            radial-gradient(ellipse at 10% 100%, rgba(40, 90, 160, 0.7), transparent 55%), #112 }
        #corner { background: radial-gradient(circle at 0 0, #ffb703, rgba(255, 183, 3, 0.4) 30px, transparent 41.3px) }
        #turned { background: radial-gradient(closest-side, #e63946, transparent 70%); transform: rotate(23deg) scale(0.7) }
        #round { border-radius: 40px 10px; overflow: hidden }
        #round > div { margin: -8px; width: 260px; height: 140px;
            background: radial-gradient(ellipse 90px 40px at 20% 30%, #8ecae6, transparent) }
        #down { background: linear-gradient(#219ebc, rgba(33, 158, 188, 0.3) 20%, transparent 40.5%) }
        #band { background: linear-gradient(117deg, transparent 31%, #fb8500 45%, transparent 58.3%) }
        #late { background: linear-gradient(-30deg, transparent 63%, #e63946) }
        #seen { background: radial-gradient(circle at 60% 50%, #ffb703, transparent 33%), linear-gradient(200deg,
            transparent 50%, #8ecae6); transform: perspective(300px) rotateY(35deg) rotateX(-12deg) }
        #tile { background: radial-gradient(circle, #e63946, transparent 70%) 37.5px 11px / 90px 70px no-repeat,
            linear-gradient(transparent 20%, #219ebc 30%, transparent 61%) 120px 0 / 70px 100% no-repeat }
        #past { background: radial-gradient(circle at 50% 50%, #fff, #8ecae6 80%, transparent 130%) }
        #none { background: radial-gradient(transparent, transparent), linear-gradient(transparent, transparent) }
    </style></head><body>
        <div id="glow"></div><div id="corner"></div><div id="turned"></div><div id="round"><div></div></div>
        <div id="down"></div><div id="band"></div><div id="late"></div><div id="seen"></div><div id="tile"></div>
        <div id="past"></div><div id="none"></div>
    </body></html>"##;
    let mut doc = Document::from_html("fades.html", html);
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    for scale in [1.0, 1.25, 2.0] {
        let viewport = Viewport {
            width: 240.0,
            height: 1400.0,
            auto_height: false,
        };
        compare("fades", &mut doc, &mut gpu, viewport, scale);
    }
}

/// Soft glows fading out by their last stops, drawn as the octagons around their ellipses, and vignettes clear in
/// the middle, drawn around it: plain, moved, scaled, turned a quarter, in a rounded clip, partly under an opaque
/// panel, near and past the page's edges.
const GLOWS: &str = r##"<html><head><style>
    body { margin: 0; height: 100vh; background:
        radial-gradient(ellipse at 78% 40%, rgba(120, 60, 200, 0.8), transparent 60%),
        radial-gradient(ellipse at 10% 100%, rgba(40, 120, 200, 0.7), transparent 55%), #102 }
    div { position: absolute }
    #moved { left: 20px; top: 30px; width: 260px; height: 180px; transform: translate(13px, 7px);
        background: radial-gradient(circle at 40% 60%, #fd4, rgba(255, 120, 40, 0.5) 30%, transparent 65%) }
    #scaled { left: 300px; top: 200px; width: 200px; height: 150px; transform: scale(1.4, 0.8);
        background: radial-gradient(ellipse 70% 60% at 50% 50%, rgba(80, 255, 200, 0.7), transparent) }
    #quarter { left: 40px; top: 260px; width: 220px; height: 120px; transform: rotate(90deg);
        background: radial-gradient(ellipse at 30% 50%, #f4a, transparent 70%) }
    #rounded { left: 330px; top: 20px; width: 220px; height: 160px; border-radius: 40px; overflow: hidden }
    #rounded i { position: absolute; inset: -30px; background: radial-gradient(#4af, transparent 70%) }
    #vignette { left: 0; top: 0; width: 100%; height: 100%;
        background: radial-gradient(ellipse at 45% 50%, transparent 55%, rgba(0, 0, 20, 0.75)) }
    #panel { left: 380px; top: 90px; width: 150px; height: 140px; background: #335 }
</style></head><body>
    <div id="moved"></div><div id="scaled"></div><div id="quarter"></div><div id="rounded"><i></i></div>
    <div id="vignette"></div><div id="panel"></div>
</body></html>"##;

#[test]
fn glows_cut_to_their_ellipses_match_the_cpu() {
    let Some(mut gpu) = gpu() else {
        assert!(std::env::var_os("RUIN_REQUIRE_GPU").is_none(), "GPU required");
        return;
    };
    for (width, height) in [(600.0, 420.0), (517.0, 391.0)] {
        for scale in [1.0, 1.25, 2.0] {
            let mut doc = Document::from_html("glows.html", GLOWS);
            let viewport = Viewport {
                width,
                height,
                auto_height: false,
            };
            compare(&format!("glows-{width}@{scale}"), &mut doc, &mut gpu, viewport, scale);
            // The page's glows draw plain, cut to their octagons.
            let core = gpu.renderer.core();
            let shaped = (0..core.instance_count()).filter(|&k| core.shaped(k as usize)).count();
            assert!(shaped >= 3, "{width}@{scale}x: {shaped} shaped");
        }
    }
}
