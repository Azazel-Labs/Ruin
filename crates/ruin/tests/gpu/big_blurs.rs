//! Big blurs run shrunk (`ruin::render` `filter.rs` `shrunk_blur`) and still draw what the CPU's full-size blur
//! does: `filter: blur`, `drop-shadow` and `backdrop-filter`, over text, stripes and edges, at every factor, partly
//! off the page's top-left corner and at odd positions, and patched frame by frame as a fresh frame draws them.
//! The glass sits over the page's edges, where what it reads past them is transparent on both.
//!
//! Without a GPU the tests say so and pass.

use ruin::document::{Damage, Document, User, Viewport};

use crate::common::*;

const HTML: &str = r##"<html><head><style>
body { margin: 0; background: white; font-family: inter; font-size: 13px }
.stripes { position: absolute; left: 0; top: 0; width: 520px; height: 360px;
           background: repeating-linear-gradient(45deg, #e33 0 3px, #fff 3px 7px, #39e 7px 11px) }
p { position: absolute; margin: 0; color: #111; width: 380px }
.f { position: absolute; width: 70px; height: 50px; padding: 4px; border: 1px solid #000; color: white;
     background: linear-gradient(135deg, #e33, #39e) }
.b3 { left: 5px; top: 5px; filter: blur(3px) }
.b7 { left: 95px; top: 7px; filter: blur(7px) }
.b13 { left: 191px; top: 9px; filter: blur(13px) }
.b26 { left: -20px; top: -15px; filter: blur(26px) }
.ds { left: 301px; top: 11px; filter: drop-shadow(5px 7px 11px #000c) }
.g { position: absolute; border-radius: 12px; background: rgba(255, 255, 255, 0.2); border: 1px solid white }
.g14 { left: -9px; top: 131px; width: 150px; height: 90px; backdrop-filter: blur(14px) saturate(1.3) }
.g30 { left: 353px; top: 271px; width: 181px; height: 101px; backdrop-filter: blur(30px) }
.group { position: absolute; left: 300px; top: -8px; isolation: isolate; opacity: 0.8 }
.g9 { position: relative; width: 120px; height: 60px; backdrop-filter: blur(9px) invert(1) }
</style></head><body>
<div class="stripes"></div>
<p style="left: 10px; top: 96px">Text under the glass: the quick brown fox jumps over the lazy dog, again and
again, so that the blur has fine strokes and hairlines to spread out.</p>
<p style="left: 14px; top: 170px; font-size: 10px">Small print | | | ||| :: ;; .. -- == ## the shrinking reads</p>
<div class="f b3">Three</div><div class="f b7">Seven</div><div class="f b13">Thirteen</div>
<div class="f b26">Off the corner</div><div class="f ds">Shadow</div>
<div class="g g14"></div><div class="g g30"></div><div class="group"><div class="g g9"></div></div>
</body></html>"##;

const VIEWPORT: Viewport = Viewport {
    width: 520.0,
    height: 360.0,
    auto_height: false,
};

#[test]
fn big_blurs_run_shrunk_and_match_the_cpu() {
    let Some(mut gpu) = gpu() else { return };
    let mut doc = Document::from_html("big-blurs.html", HTML);
    let errors: Vec<_> = doc
        .diagnostics()
        .into_iter()
        .filter(|d| d.severity == ruin::document::Severity::Error)
        .collect();
    assert!(errors.is_empty(), "{}", doc.render_diagnostics(&errors));
    // At 2x the widest is a blur of 60 pixels, shrunk by 8.
    for scale in [1.0, 1.5, 2.0] {
        compare("big-blurs", &mut doc, &mut gpu, VIEWPORT, scale);
        // Run full size, the blurs read 2 ceil(3 sigma) + 1 taps a fragment: 85 at the least for the glass.
        let stats = gpu.renderer.core().frame_stats();
        let blur = stats.kinds[12];
        let taps = stats.blur_taps as f64 / blur.fragments.max(1) as f64;
        assert!(
            blur.fragments > 0 && taps < 24.0,
            "{scale}x: {taps:.1} blur taps a fragment"
        );
    }
}

/// What's under and inside big blurs recolored, and a blur changed from small to big and back, patch to what a
/// fresh frame draws.
#[test]
fn patched_big_blurs_are_what_a_fresh_frame_draws() {
    let Some(mut gpu) = gpu() else { return };
    let html = r##"<html><head><style>
        body { margin: 0; padding: 10px; background: white; font-family: inter; font-size: 12px }
        i { display: block; height: 18px; margin: 4px; width: 150px; background: #36c; border-radius: 6px }
        i:hover { background: #c63 }
        #f { position: absolute; left: 175px; top: 15px; width: 60px; padding: 6px; filter: blur(9px) }
        #f.small { filter: blur(2px) }
        #g { position: absolute; left: 61px; top: 45px; width: 110px; height: 60px; border-radius: 12px;
             backdrop-filter: blur(12px) }
        #g.small { backdrop-filter: blur(1px) invert(1) }
    </style></head><body><i id="a"></i><i></i><i>Text</i><i></i>
    <div id="f"><i id="b">In</i><i></i></div><div id="g"></div></body></html>"##;
    let viewport = Viewport {
        width: 300.0,
        height: 170.0,
        auto_height: false,
    };
    let mut doc = Document::from_html("patch-big-blurs.html", html);
    let scale = 1.5;
    assert_eq!(doc.update(viewport), Damage::Full);
    let mut list = doc.current().unwrap().display_list.scaled(scale);
    gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
    let mut fresh = gpu.renderer.sibling();
    let [a, b, f, g] = ["a", "b", "f", "g"].map(|id| doc.element_by_id(id).unwrap());
    type Step = (&'static str, Box<dyn Fn(&mut Document)>);
    let steps: [Step; 6] = [
        ("under", Box::new(move |d| _ = d.set_hovered(User::FIRST, Some(a)))),
        ("inside", Box::new(move |d| _ = d.set_hovered(User::FIRST, Some(b)))),
        ("small", Box::new(move |d| _ = d.set_class(f, "small", true))),
        ("glass-small", Box::new(move |d| _ = d.set_class(g, "small", true))),
        ("big", Box::new(move |d| _ = d.set_class(f, "small", false))),
        ("glass-big", Box::new(move |d| _ = d.set_class(g, "small", false))),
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
        let patched = gpu.renderer.capture(&gpu.device, &gpu.queue, size);
        let whole = fresh.render_image(&gpu.device, &gpu.queue, &list, doc.engine_mut());
        assert_within_rounding(&format!("patch-big-blurs-{name}: patched and fresh"), &whole, &patched);
        let frame = doc.current().unwrap().clone();
        let cpu = doc.render(&frame, scale);
        check(&format!("patch-big-blurs-{name}"), &cpu, &patched, scale);
    }
}

/// An animated blur crossing every level of shrinking (`ruin::render` `filter_animation.rs` `retained_blur`): its
/// chains take turns as its sigma moves, ticked by the clock alone, and each frame draws what the CPU's full-size
/// blur does and what a fresh frame draws.
#[test]
fn animated_big_blurs_switch_levels_without_a_pop() {
    let Some(mut gpu) = gpu() else { return };
    let html = r##"<html><head><style>
        body { margin: 0; background: white; font-family: inter; font-size: 13px }
        .stripes { position: absolute; left: 0; top: 0; width: 420px; height: 300px;
                   background: repeating-linear-gradient(45deg, #e33 0 3px, #fff 3px 7px, #39e 7px 11px) }
        #f { position: absolute; left: 150px; top: 20px; width: 90px; height: 60px; padding: 4px; color: white;
             background: linear-gradient(135deg, #e33, #39e); animation: blur 1s linear infinite alternate }
        #g { position: absolute; left: 140px; top: 150px; width: 140px; height: 80px; border-radius: 12px;
             background: rgba(255, 255, 255, 0.2); animation: glass 1s linear infinite alternate }
        @keyframes blur { from { filter: blur(1px) } to { filter: blur(24px) } }
        @keyframes glass { from { backdrop-filter: blur(0px) } to { backdrop-filter: blur(20px) } }
    </style></head><body><div class="stripes"></div><div id="f">Blurred text</div><div id="g"></div>
    </body></html>"##;
    let viewport = Viewport {
        width: 420.0,
        height: 300.0,
        auto_height: false,
    };
    let scale = 1.5;
    let mut doc = Document::from_html("animated-big-blurs.html", html);
    doc.update(viewport);
    let list = doc.current().unwrap().display_list.scaled(scale);
    gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
    let size = ((420.0 * scale) as u32, (300.0 * scale) as u32);
    let mut clocks = 0;
    // Sigmas at 1.5x from 1.5 to 36 and back: under 4, then shrunk by 2, 4 and 8, each side of each threshold.
    for time in [0.0, 0.07, 0.1, 0.35, 0.42, 0.6, 0.9, 1.0, 1.2, 1.65, 1.95] {
        doc.set_time(time);
        match doc.update(viewport) {
            Damage::None => {
                gpu.renderer.set_time(time);
                clocks += 1;
            }
            other => panic!("{time}: the clock alone should move the blurs, not {other:?}"),
        }
        let frame = doc.current().unwrap().clone();
        let image = gpu.renderer.capture(&gpu.device, &gpu.queue, size);
        check(
            &format!("animated-big-blurs-{time}"),
            &doc.render(&frame, scale),
            &image,
            scale,
        );
        let mut fresh = gpu.renderer.sibling();
        let list = frame.display_list.scaled(scale);
        let expected = fresh.render_image(&gpu.device, &gpu.queue, &list, doc.engine_mut());
        assert_within_rounding(&format!("animated-big-blurs-fresh-{time}"), &expected, &image);
    }
    assert_eq!(clocks, 11);
}
