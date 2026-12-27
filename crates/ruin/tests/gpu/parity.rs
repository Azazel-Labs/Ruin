//! The GPU renderer draws what the CPU reference draws: every example page, and a page exercising every kind of
//! display-list item, rendered both ways and compared pixel by pixel.
//!
//! Without a GPU (or a software rasterizer such as lavapipe or WARP) the tests say so and pass.

use std::path::Path;

use ruin::document::{Document, Viewport};
use ruin::test::PAGES;

use crate::common::*;

#[test]
fn examples_match_the_cpu_reference() {
    let Some(mut gpu) = gpu() else { return };
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
    let mut pages: Vec<_> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "html"))
        .collect();
    pages.sort();
    assert!(!pages.is_empty());
    // Every page is drawn, whichever differ.
    let mut differ = Vec::new();
    for page in pages {
        let name = page.file_stem().unwrap().to_string_lossy().into_owned();
        let max_off = if name == "blend" { MAX_OFF_BLEND } else { MAX_OFF };
        let mut doc = Document::open(&page).unwrap();
        // The radial sample's layout, as the playground defines it.
        doc.define_layout("radial", ruin::layout::custom::Radial);
        let viewport = Viewport {
            width: 1000.0,
            height: 750.0,
            auto_height: true,
        };
        // Each document numbers its fonts afresh, so one's font may be another's number.
        gpu.renderer.forget_glyphs();
        for scale in [1.0, 2.0] {
            let same = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                compare_within(&name, &mut doc, &mut gpu, viewport, scale, max_off);
            }));
            if same.is_err() {
                differ.push(format!("{name} @{scale}x"));
            }
        }
    }
    assert!(differ.is_empty(), "differ from the CPU reference: {differ:?}");
}

#[test]
fn every_item_kind_matches_the_cpu_reference() {
    let Some(mut gpu) = gpu() else { return };
    for page in PAGES {
        for scale in [1.0, 1.5, 2.0] {
            let mut doc = page.open();
            gpu.renderer.forget_glyphs();
            compare(page.name, &mut doc, &mut gpu, page.viewport(), scale);
            for step in page.steps {
                let name = format!("{}-{}", page.name, step.change(&mut doc));
                compare(&name, &mut doc, &mut gpu, page.viewport(), scale);
            }
        }
    }
}

pub(crate) const VECTORS: &str = r##"<html><head><style>
body { margin: 0; padding: 10px; background: #f4f1ea; font-size: 14px }
svg { margin: 4px; background: white }
.big { width: 260px }
.tint { color: #3a6 }
</style></head><body>
<svg class="big" viewBox="0 0 130 60">
  <rect x="5" y="5" width="50" height="30" rx="6" fill="#48c" stroke="#123" stroke-width="2"/>
  <circle cx="80" cy="20" r="14" fill="rgba(200, 40, 40, 0.6)"/>
  <ellipse cx="110" cy="20" rx="14" ry="8" fill="none" stroke="#a52" stroke-width="3"/>
  <path d="M5 45 Q20 35 35 45 T65 45" fill="none" stroke="#264" stroke-width="2.5" stroke-linecap="round"/>
  <path d="M70 40 l10 15 l10 -15 l10 15" fill="none" stroke="#000" stroke-width="3" stroke-linejoin="miter"/>
  <path d="M105 40 l8 15 l8 -15" fill="none" stroke="#06c" stroke-width="3" stroke-linejoin="round"
        stroke-linecap="square"/>
  <polyline points="5 55 15 50 25 57" fill="none" stroke="#909" stroke-width="2" stroke-linejoin="bevel"/>
</svg>
<svg width="120" height="120" viewBox="-60 -60 120 120" class="tint">
  <path fill-rule="evenodd" fill="currentColor"
        d="M-50 0 A50 50 0 1 0 50 0 A50 50 0 1 0 -50 0 Z M-25 0 A25 25 0 1 1 25 0 A25 25 0 1 1 -25 0 Z"/>
  <g transform="rotate(30) skewX(10)" opacity="0.7">
    <rect x="-40" y="-6" width="80" height="12" fill="#f80"/>
  </g>
  <polygon points="0,-58 8,-44 -8,-44" fill="#222"/>
</svg>
<svg width="80" height="40" viewBox="0 0 10 10" preserveAspectRatio="xMinYMid slice">
  <circle cx="5" cy="5" r="5" fill="#c3c"/>
</svg>
<svg width="60" height="60" style="overflow: visible"><circle cx="50" cy="50" r="20" fill="#0aa"/></svg>
<svg width="160" height="60" viewBox="0 0 80 30">
  <circle cx="15" cy="15" r="11" fill="none" stroke="#c40" stroke-width="3" stroke-dasharray="5 3"/>
  <path d="M32 5 H75 V25 H32 Z" fill="none" stroke="#048" stroke-width="2" stroke-dasharray="6,2,1,2"
        stroke-dashoffset="3" stroke-linejoin="round"/>
  <line x1="36" y1="15" x2="72" y2="15" stroke="#262" stroke-width="3" stroke-linecap="round"
        style="stroke-dasharray: 0 6"/>
</svg>
<svg width="200" height="80" viewBox="0 0 100 40" style="transform: rotate(6deg)">
  <defs>
    <linearGradient id="sun">
      <stop offset="0" stop-color="#f30"/>
      <stop offset="60%" stop-color="#fc0" stop-opacity="0.8"/>
      <stop offset="1" stop-color="#3a6"/>
    </linearGradient>
    <linearGradient id="stripes" href="#sun" x2="0.25" spreadMethod="reflect" gradientTransform="rotate(30)"/>
    <radialGradient id="glow" gradientUnits="userSpaceOnUse" cx="75" cy="20" r="18" fx="68" fy="14">
      <stop offset="0" stop-color="white"/>
      <stop offset="1" stop-color="#36c"/>
    </radialGradient>
    <radialGradient id="rings" href="#glow" spreadMethod="repeat" r="6" fx="73" fy="19"/>
  </defs>
  <rect x="2" y="2" width="40" height="16" rx="3" fill="url(#sun)"/>
  <rect x="2" y="22" width="40" height="16" fill="url(#stripes)" stroke="url(#sun)" stroke-width="1.5"/>
  <circle cx="75" cy="20" r="18" fill="url(#glow)"/>
  <circle cx="75" cy="20" r="8" fill="url(#rings)" fill-opacity="0.7"/>
  <rect x="48" y="30" width="6" height="6" fill="url(#missing) #909"/>
</svg>
</body></html>"##;

#[test]
fn vector_drawings_match_the_cpu_reference() {
    let Some(mut gpu) = gpu() else { return };
    let mut doc = Document::from_html("vectors.html", VECTORS);
    let viewport = Viewport {
        width: 600.0,
        height: 400.0,
        auto_height: true,
    };
    compare("vectors", &mut doc, &mut gpu, viewport, 1.0);
    compare("vectors", &mut doc, &mut gpu, viewport, 1.5);
    compare("vectors", &mut doc, &mut gpu, viewport, 2.0);
}

pub(crate) const TRANSFORMS: &str = r##"<html><head><style>
body { margin: 0; padding: 16px; background: #f4f1ea; font-family: inter; font-size: 14px }
.card { width: 150px; margin: 14px; padding: 10px; background: #fff; border: 2px solid #345;
        border-radius: 8px; box-shadow: 0 3px 8px rgba(0, 0, 0, 0.3) }
.turn { transform: rotate(12deg) }
.big { transform: scale(1.4, 0.8); transform-origin: left top }
.lean { transform: skewX(-15deg) translate(6.5px, 0.25px); background: linear-gradient(90deg, #fd8, #8df) }
.moved { transform: translate(30px, 3.5px) }
.dash { border: 3px dashed #a33 }
.inset { box-shadow: inset 0 0 6px rgba(0, 0, 80, 0.6) }
.clip { overflow: hidden; height: 30px; border-radius: 10px }
.ring { width: 60px; height: 60px; border-radius: 50%; background: radial-gradient(#fa0, #a20) }
.fade { opacity: 0.6 }
svg { width: 40px; color: #283 }
</style></head><body>
<div class="card turn">Turned <b>card</b> with text
  <div class="card moved" style="width: 60px; transform: rotate(-30deg) translateX(4px)">nested</div>
</div>
<div class="card big dash">Scaled from the corner</div>
<div class="card lean inset">Leaning gradient</div>
<div class="card moved">Moved by fractions</div>
<div class="card turn clip"><div style="height: 80px; background: #39c">clipped inside</div></div>
<div class="ring" style="transform: rotate(45deg) scale(0.75)"></div>
<div class="card fade" style="transform: rotate(-6deg)">A layer, turned
  <svg viewBox="0 0 24 24"><path d="M4 4L20 12L4 20Z" fill="currentColor"/></svg></div>
<div class="card" style="transform: matrix(1, 0.2, -0.1, 1, 10, 0)">matrix()</div>
<div class="card" style="transform: scale(0)">gone</div>
<div class="card inset" style="transform: scale(-1.25, 0.9)">Flipped and scaled</div>
<div class="card" style="transform: rotate(90deg) scale(0.7); height: 60px">A quarter turn</div>
</body></html>"##;

#[test]
fn transforms_match_the_cpu_reference() {
    let Some(mut gpu) = gpu() else { return };
    let mut doc = Document::from_html("transforms.html", TRANSFORMS);
    let errors: Vec<_> = doc
        .diagnostics()
        .into_iter()
        .filter(|d| d.severity == ruin::document::Severity::Error)
        .collect();
    assert!(errors.is_empty(), "{}", doc.render_diagnostics(&errors));
    let viewport = Viewport {
        width: 400.0,
        height: 300.0,
        auto_height: true,
    };
    compare("transforms", &mut doc, &mut gpu, viewport, 1.0);
    compare("transforms", &mut doc, &mut gpu, viewport, 1.5);
    compare("transforms", &mut doc, &mut gpu, viewport, 2.0);
}

/// A Lottie animation (trims, parenting, gradient fills and strokes, dashes, stars) at several moments.
#[test]
fn lottie_frames_match_the_cpu_reference() {
    let Some(mut gpu) = gpu() else { return };
    let page = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/loader.html");
    let mut doc = Document::open(&page).unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let viewport = Viewport {
        width: 900.0,
        height: 400.0,
        auto_height: true,
    };
    for (i, t) in [0.0, 0.37, 0.9, 1.6].into_iter().enumerate() {
        doc.set_time(t);
        compare(&format!("lottie{i}"), &mut doc, &mut gpu, viewport, 1.0);
        compare(&format!("lottie{i}"), &mut doc, &mut gpu, viewport, 1.5);
    }
}

/// Svg text: anchored and baseline-shifted runs, tspans that move, in a symbol, italic, as glyph runs and (in a
/// gradient, outlined, turned, clipped) as outlines, at two scales.
#[test]
fn svg_text_matches_the_cpu_reference() {
    let Some(mut gpu) = gpu() else { return };
    let page = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/text.html");
    let mut doc = Document::open(&page).unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let viewport = Viewport {
        width: 1100.0,
        height: 500.0,
        auto_height: true,
    };
    compare("text", &mut doc, &mut gpu, viewport, 1.0);
    compare("text", &mut doc, &mut gpu, viewport, 2.0);
}

#[test]
fn short_line_boxes_keep_ink_on_the_gpu() {
    let Some(mut gpu) = gpu() else { return };
    let mut doc = Document::from_html(
        "short-lines",
        "<body style='padding:40px;background:white'><div id='text' style='font:32px/8px sans-serif'>Hg<br>Hg</div></body>",
    );
    let viewport = Viewport {
        width: 240.0,
        height: 160.0,
        auto_height: false,
    };
    let node = doc.element_by_id("text").unwrap();
    for color in ["black", "red", "blue"] {
        doc.set_attr(node, "style", Some(&format!("font:32px/8px sans-serif;color:{color}")));
        compare("short-lines", &mut doc, &mut gpu, viewport, 1.0);
        compare("short-lines-scaled", &mut doc, &mut gpu, viewport, 2.0);
    }
}

/// Isolated layers in layers, and masks beside them: the layers at each depth share a texture, each in its own
/// rectangle, and every one composites from where it is in it. Not isolated, the same page fades what it draws
/// with no layers but the masks', and a mask inside a fade isn't faded twice.
#[test]
fn layers_sharing_textures_match_the_cpu_reference() {
    let Some(mut gpu) = gpu() else { return };
    let page = r##"<html><head><style>
        body { margin: 0; background: white; font-size: 13px }
        .row { display: flex; gap: 6px; padding: 6px }
        .fade { opacity: 0.7; padding: 6px; background: #36c; border-radius: 8px }
        .fade .fade { opacity: 0.6; background: #c63 }
        .fade .fade .fade { opacity: 0.5; background: #3a3 }
        .masked { width: 70px; height: 50px; background: linear-gradient(90deg, #f0c, #0cf);
                  mask-image: linear-gradient(180deg, black, transparent) }
    </style></head><body>
        <div class="row">
            <div class="fade">A<div class="fade">B<div class="fade">C</div></div></div>
            <div class="fade">D<div class="fade">E</div></div>
            <div class="masked"></div><div class="masked"></div>
            <div class="fade"><div class="masked"></div></div>
        </div>
        <div class="row"><div class="fade">F</div><div class="fade">G<div class="fade">H</div></div></div>
    </body></html>"##;
    let viewport = Viewport {
        width: 400.0,
        height: 160.0,
        auto_height: false,
    };
    let mut doc = Document::from_html("faded.html", page);
    compare("faded", &mut doc, &mut gpu, viewport, 1.0);
    compare("faded", &mut doc, &mut gpu, viewport, 1.5);
    assert_eq!(
        gpu.renderer.core().targets().len(),
        1,
        "only the masks' layers, which share a texture"
    );
    let html = page.replace("border-radius: 8px }", "border-radius: 8px; isolation: isolate }");
    let mut doc = Document::from_html("shared.html", &html);
    compare("shared", &mut doc, &mut gpu, viewport, 1.0);
    compare("shared", &mut doc, &mut gpu, viewport, 1.5);
    let core = gpu.renderer.core();
    assert!(
        core.targets().len() >= 3,
        "a texture for each depth: {:?}",
        core.targets()
    );
    assert!(
        core.passes().len() > core.targets().len() + 4,
        "layers share textures: {} passes, {} targets",
        core.passes().len(),
        core.targets().len()
    );
}

const IMAGES: &str = r#"<html><head><style>
body { margin: 0; padding: 6px; background: #f4f1ea }
img { margin: 3px }
.big { width: 120px }
.pix { width: 96px; image-rendering: pixelated }
.pix-odd { width: 77px; height: 53px; image-rendering: pixelated }
.crisp { width: 77px; height: 53px; image-rendering: crisp-edges }
.small { width: 10px }
.cover { width: 80px; height: 80px; object-fit: cover; border-radius: 20px }
.contain { width: 80px; height: 80px; object-fit: contain; object-position: left top; background: #ccd }
.none { width: 30px; height: 30px; object-fit: none; object-position: 30% 70% }
.fade { opacity: 0.5 }
.tilt { width: 60px; transform: rotate(25deg) scale(1.3) }
.ring { width: 70px; height: 50px; border: 4px solid #345; padding: 3px; border-radius: 12px }
</style></head><body>
<img src="p.png"><img class="big" src="p.png"><img class="pix" src="p.png"><img class="small" src="p.png">
<img class="cover" src="p.png"><img class="contain" src="p.png"><img class="none" src="p.png">
<img class="fade" src="p.png"><img class="tilt" src="p.png"><img class="ring" src="p.png">
<img src="large.png" style="width: 75px">
<img class="pix-odd" src="p.png"><img class="crisp" src="p.png"><img class="crisp small" src="p.png">
</body></html>"#;

/// A `w` by `h` image that changes at every texel, with an edge that fades out.
fn pattern(w: u32, h: u32) -> std::sync::Arc<ruin::document::image::Image> {
    let mut px = Vec::new();
    for y in 0..h {
        for x in 0..w {
            let a = if x + 2 >= w { 96 } else { 255 };
            px.extend_from_slice(&[(x * 255 / w) as u8, (y * 255 / h) as u8, ((x ^ y) * 37 % 256) as u8, a]);
        }
    }
    std::sync::Arc::new(ruin::document::image::Image::from_rgba8(w, h, px).unwrap())
}

#[test]
fn images_match_the_cpu_reference() {
    let Some(mut gpu) = gpu() else { return };
    let mut doc = Document::from_html("images.html", IMAGES);
    doc.set_image("p.png", pattern(24, 16));
    // Drawn small, it's drawn from a smaller level.
    doc.set_image("large.png", pattern(300, 200));
    let viewport = Viewport {
        width: 400.0,
        height: 300.0,
        auto_height: true,
    };
    for scale in [1.0, 1.5, 2.0] {
        compare("images", &mut doc, &mut gpu, viewport, scale);
    }
}
