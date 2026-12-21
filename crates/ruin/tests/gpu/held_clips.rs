//! Clips that hold a draw whole aren't tested for its fragments (paint.wgsl `clips_hold`): a grid of tiles in
//! rounded clips with a different radius at each corner, in clips off whole pixels, and in moved ones, draws what
//! the CPU does, so a tile at a corner or an edge is still cut there and one inside isn't. A big mask in an svg's
//! rounded clipPath rect and a box's round corners is cut around them (`Build::clip_cuts`), its pieces between
//! the corners testing no clip, and draws and patches as the CPU and a fresh frame do. Clips scaled along the axes
//! hold draws whole as well.

use ruin::document::{Damage, Document, Viewport};

use crate::common::*;

const HTML: &str = r#"<style>
body { margin: 0; background: #f4f0e8 }
.box { position: absolute; overflow: hidden; display: flex; flex-wrap: wrap; align-content: flex-start }
.box div { width: 9px; height: 9px; margin: 0 1px 1px 0; background: #3a6ea5 }
.box div:nth-child(3n) { background: #e64 }
.box div:nth-child(7n) { background: #2a6c }
#round { left: 6px; top: 6px; width: 180px; height: 130px; border-radius: 34px 8px 46px 20px }
#frac { left: 196.5px; top: 6.25px; width: 170.5px; height: 120.75px }
#moved { left: 10px; top: 150px; width: 160px; height: 120px; border-radius: 18px; transform: translate(0.5px, 0.25px) }
#nest { left: 196px; top: 140px; width: 180px; height: 140px; border-radius: 26px }
#nest .box { position: relative; left: 12.5px; top: 10.5px; width: 150.5px; height: 110.5px; border-radius: 4px }
</style>"#;

/// Tiles enough to fill a box and run past it.
fn tiles(n: usize) -> String {
    "<div></div>".repeat(n)
}

#[test]
fn held_clips_draw_what_the_cpu_does() {
    let Some(mut gpu) = gpu() else { return };
    let vp = Viewport {
        width: 400.0,
        height: 300.0,
        auto_height: false,
    };
    let html = format!(
        r#"{HTML}<div class="box" id="round">{t}</div><div class="box" id="frac">{t}</div>
        <div class="box" id="moved">{t}</div><div class="box" id="nest"><div class="box">{t}</div></div>"#,
        t = tiles(300)
    );
    for scale in [1.0, 1.5, 2.0] {
        let mut doc = Document::from_html("held-clips.html", &html);
        doc.update(vp);
        assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
        compare("held-clips", &mut doc, &mut gpu, vp, scale);
    }
}

/// Clips scaled along the axes hold what's inside their sides and clear of their corners too: rounded boxes of
/// tiles scaled unevenly, flipped, and shrunk by fractions, and an svg's viewport scaled with its parent, draw what
/// the CPU does.
const SCALED: &str = r##"<style>
body { margin: 0; background: #f4f0e8 }
.box { position: absolute; overflow: hidden; display: flex; flex-wrap: wrap; align-content: flex-start;
    transform-origin: 0 0 }
.box div { width: 9px; height: 9px; margin: 0 1px 1px 0; background: #3a6ea5 }
.box div:nth-child(3n) { background: #e64 }
.box div:nth-child(7n) { background: #2a6c }
#wide { left: 6px; top: 6px; width: 120px; height: 90px; border-radius: 22px 6px 30px 12px; transform: scale(1.5, 1.2) }
#flip { left: 380px; top: 8.5px; width: 140px; height: 100px; border-radius: 16px; transform: scale(-1.3, 0.85) }
#small { left: 12.25px; top: 130.5px; width: 170px; height: 120px; border-radius: 40px; transform: scale(0.73) }
#zoom { position: absolute; left: 150px; top: 125px; transform: scale(1.37, 1.37); transform-origin: 0 0 }
</style>"##;

fn scaled_page() -> String {
    let t = tiles(300);
    format!(
        r##"{SCALED}<div class="box" id="wide">{t}</div><div class="box" id="flip">{t}</div>
        <div class="box" id="small">{t}</div><div id="zoom"><svg width="160" height="110" viewBox="0 0 80 55">
        <rect x="-5" y="-5" width="60" height="40" fill="#396"/><circle cx="60" cy="40" r="22" fill="#c63"
        fill-opacity="0.7"/><rect x="3.3" y="20.6" width="40" height="20" rx="6" fill="#36c"/></svg></div>"##
    )
}

#[test]
fn scaled_clips_draw_what_the_cpu_does() {
    let Some(mut gpu) = gpu() else { return };
    let vp = Viewport {
        width: 400.0,
        height: 300.0,
        auto_height: false,
    };
    let mut doc = Document::from_html("held-scaled-clips.html", &scaled_page());
    doc.update(vp);
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    for scale in [1.0, 1.5, 2.0] {
        compare("held-scaled-clips", &mut doc, &mut gpu, vp, scale);
        // Every fill is in a scaled clip, and tested at each fragment if none held. The tiles inside their boxes'
        // sides and clear of the corners aren't (a transformed quad is a pixel bigger round, which still reaches
        // past the sides from the tiles along them).
        let stats = gpu.renderer.core().frame_stats();
        let fills = stats.kinds[FILL];
        assert!(
            stats.clip_tests * 5 < fills.fragments * 4,
            "@{scale}x: {} clip tests over {} fragments",
            stats.clip_tests,
            fills.fragments
        );
    }
}

/// [`ruin::render::KIND_NAMES`]'s index of a fill.
const FILL: usize = 0;

/// [`ruin::render::KIND_NAMES`]'s index of a mask's glyph.
const GLYPH: usize = 6;

const STYLE: &str = r#"<style>
body { margin: 0; background: #f4f0e8 }
svg { position: absolute; display: block }
#banner { left: 6px; top: 6.5px; width: 380px; height: 140px; border-radius: 18px }
#shapes { left: 10.5px; top: 156px }
</style>"#;

/// A banner as an svg in a box with round corners: its rects, filled with gradients from masks, in a clipPath's
/// rect with round corners of its own, scaled by the viewBox. Both clip exactly, and the masks are cut around the
/// clips' corners so the pieces between them test no clip at all.
const BANNER: &str = r##"<svg id="banner" viewBox="0 0 760 280">
  <defs><linearGradient id="bg" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#0a130f"/>
    <stop offset="1" stop-color="#2b6a45"/></linearGradient>
    <radialGradient id="glow" cx="0.74" cy="0.78" r="0.55"><stop offset="0" stop-color="#f3ead3" stop-opacity="0.5"/>
    <stop offset="1" stop-color="#f3ead3" stop-opacity="0"/></radialGradient>
    <clipPath id="frame"><rect width="760" height="280" rx="30"/></clipPath></defs>
  <g clip-path="url(#frame)"><rect width="760" height="280" fill="url(#bg)"/>
    <rect id="shine" width="760" height="280" fill="url(#glow)"/></g>
</svg>"##;

/// A circle's and an ellipse's clipPaths, covered exactly, and a rect's with corners of two radii, from a mask.
const SHAPES: &str = r##"<svg id="shapes" width="380" height="130">
  <defs><linearGradient id="lg" x1="0" x2="1"><stop offset="0" stop-color="#c33"/>
    <stop offset="1" stop-color="#36c" stop-opacity="0.7"/></linearGradient>
    <clipPath id="disc"><circle cx="64" cy="64" r="60.5"/></clipPath>
    <clipPath id="oval"><ellipse cx="200" cy="65" rx="70" ry="50.25"/></clipPath>
    <clipPath id="uneven"><rect x="285" y="10" width="90" height="110" rx="20" ry="8"/></clipPath></defs>
  <rect width="130" height="130" fill="url(#lg)" clip-path="url(#disc)"/>
  <rect x="120" width="160" height="130" fill="url(#lg)" clip-path="url(#oval)"/>
  <rect x="280" width="100" height="130" fill="url(#lg)" clip-path="url(#uneven)"/>
</svg>"##;

#[test]
fn masks_in_rounded_clips_are_cut_around_their_corners() {
    let Some(mut gpu) = gpu() else { return };
    let vp = Viewport {
        width: 400.0,
        height: 300.0,
        auto_height: false,
    };
    for (name, body) in [("held-masks", BANNER), ("held-mask-shapes", SHAPES)] {
        let mut doc = Document::from_html(&format!("{name}.html"), &format!("{STYLE}{body}"));
        doc.update(vp);
        assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
        for scale in [1.0, 1.5, 2.0] {
            compare(name, &mut doc, &mut gpu, vp, scale);
            let stats = gpu.renderer.core().frame_stats();
            if body == BANNER {
                // The two masks whole would test both clips at each of their fragments; cut, only the corners do.
                let glyphs = stats.kinds[GLYPH];
                assert!(glyphs.instances > 2, "@{scale}x: the masks weren't cut: {glyphs:?}");
                assert!(
                    stats.clip_tests < glyphs.fragments / 8,
                    "@{scale}x: {} clip tests over {} fragments",
                    stats.clip_tests,
                    glyphs.fragments
                );
            }
        }
    }
}

#[test]
fn a_mask_cut_around_its_clips_is_patched_as_a_fresh_frame_draws_it() {
    let Some(mut gpu) = gpu() else { return };
    let vp = Viewport {
        width: 400.0,
        height: 300.0,
        auto_height: false,
    };
    let mut doc = Document::from_html("held-masks-patch.html", &format!("{STYLE}{BANNER}"));
    assert_eq!(doc.update(vp), Damage::Full);
    let mut list = doc.current().unwrap().display_list.clone();
    gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
    let glow = doc.element_by_id("shine").unwrap();
    // Its own corners rounded, then back.
    for (name, rx) in [("rounded", "44.5"), ("square", "0")] {
        _ = doc.set_attr(glow, "rx", Some(rx));
        let damage = doc.update(vp);
        let Damage::Paint(ranges) = damage else {
            panic!("{name}: expected a paint-only update, got {damage:?}")
        };
        let frame = doc.current().unwrap().clone();
        list.patch_scaled(&frame.display_list, &ranges, 1.0);
        assert!(
            gpu.renderer
                .patch(&gpu.device, &gpu.queue, &list, &ranges, doc.engine_mut()),
            "{name}: patched in its pieces' room"
        );
        let size = (vp.width as u32, vp.height as u32);
        let patched = gpu.renderer.capture(&gpu.device, &gpu.queue, size);
        let cpu = doc.render(&frame, 1.0);
        check(&format!("held-masks-{name}"), &cpu, &patched, 1.0);
        let mut fresh = gpu.renderer.sibling();
        fresh.prepare(&gpu.device, &gpu.queue, &frame.display_list, doc.engine_mut());
        let drawn = fresh.capture(&gpu.device, &gpu.queue, size);
        assert_within_rounding(&format!("held-masks-{name}"), &drawn, &patched);
    }
}
