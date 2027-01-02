//! Paths covered exactly from their edges (paths.wgsl, the CPU renderer's `edges`): fills by either rule with
//! curves, several contours and gradients, strokes with every join and cap that cross themselves translucently,
//! hairlines, dashes, all of them zoomed, skewed and seen in perspective, draw what the CPU draws. Drawn as they are or
//! shrunk, they come from masks, whose texels cover a pixel at most; a path too busy for its tiles is drawn from a
//! mask too, and a big stroke that leaves its mask nearly all empty isn't. A Lottie animation's paths, zoomed, are rewritten in place each tick and draw what a fresh build draws.
//!
//! Without a GPU the tests say so and pass.

use std::path::Path;

use ruin::document::{Damage, Document, Image, Viewport};

use crate::common::*;

/// [`ruin::render::KIND_NAMES`]'s indices of a plain fill, a mask's glyph and a path covered from its edges.
const FILL: usize = 0;
const GLYPH: usize = 6;
const PATH: usize = 14;

const VIEW: Viewport = Viewport {
    width: 480.0,
    height: 360.0,
    auto_height: false,
};

/// Every kind of path, in a group drawn as it is (plain), turned, zoomed, and in perspective.
fn page(transform: &str) -> String {
    format!(
        r##"<html><head><style>
body {{ margin: 0; background: #f4f0e8 }}
.g {{ position: absolute; left: 10px; top: 10px; transform: {transform}; transform-origin: 120px 90px }}
svg {{ display: block }}
</style></head><body><div class="g">
<svg width="460" height="340" viewBox="0 0 230 170">
  <defs>
    <linearGradient id="lg" x1="0" x2="1" y1="0" y2="1"><stop offset="0" stop-color="#c33"/>
      <stop offset="1" stop-color="#36c"/></linearGradient>
    <radialGradient id="rg" fx="0.3" fy="0.3" spreadMethod="reflect" r="0.3"><stop offset="0" stop-color="#fc0"/>
      <stop offset="1" stop-color="#063"/></radialGradient>
  </defs>
  <path d="M25 2 30.5 19.5H49L34 30.5 39.5 47.5 25 37 10.5 47.5 16 30.5 1 19.5H19.5Z" fill="#a33"/>
  <path d="M75 2 80.5 19.5H99L84 30.5 89.5 47.5 75 37 60.5 47.5 66 30.5 51 19.5H69.5Z" fill="#3a3"
    fill-rule="evenodd"/>
  <path d="M51 2 99 47 51 47 99 2Z" fill="#33a" fill-opacity="0.5"/>
  <circle cx="125" cy="25" r="22" fill="url(#lg)"/>
  <path d="M150 5Q175 60 200 5T228 30L228 45Q190 20 150 45Z" fill="url(#rg)"/>
  <path d="M5 55H45V95H5ZM15 65V85H35V65Z" fill="#963" fill-rule="evenodd"/>
  <path d="M55 55H95V95H55ZM65 65V85H85V65Z" fill="#369"/>
  <path d="M110 60C110 40 160 40 160 60S110 80 110 100" fill="none" stroke="#c63" stroke-width="6"
    stroke-linecap="round"/>
  <path d="M170 95 185 60 200 95 215 60" fill="none" stroke="#36c" stroke-width="5" stroke-linejoin="miter"/>
  <path d="M5 110 20 140 35 110 50 140" fill="none" stroke="#3a6" stroke-width="5" stroke-linejoin="round"
    stroke-linecap="square"/>
  <path d="M60 110 75 140 90 110 105 140" fill="none" stroke="#a36" stroke-width="5" stroke-linejoin="bevel"
    stroke-linecap="butt"/>
  <path d="M115 110 165 160 165 110 115 160Z" fill="none" stroke="#039" stroke-width="7" stroke-opacity="0.5"
    stroke-linejoin="miter" stroke-miterlimit="2"/>
  <path d="M175 120C240 120 160 170 175 120" fill="none" stroke="#930" stroke-width="4" stroke-opacity="0.6"/>
  <path d="M10 160H60M10 163.5H60M10 166.2L60 150" fill="none" stroke="#000" stroke-width="0.3"/>
  <path d="M70 150Q120 120 160 150" fill="none" stroke="#639" stroke-width="3" stroke-dasharray="9 4 2 4"
    stroke-dashoffset="3"/>
  <circle cx="200" cy="150" r="14" fill="none" stroke="#c30" stroke-width="3" stroke-dasharray="0 6"
    stroke-linecap="round"/>
</svg></div></body></html>"##
    )
}

/// Draws `html` at each scale on the GPU and the CPU, which must agree, and gives its frame's counts of path
/// instances covered from their edges and of mask glyphs.
fn draw(name: &str, html: &str, gpu: &mut Gpu, scales: &[f32]) -> (u64, u64) {
    let mut doc = Document::from_html(&format!("{name}.html"), html);
    doc.update(VIEW);
    assert!(doc.diagnostics().is_empty(), "{name}: {:?}", doc.diagnostics());
    for &scale in scales {
        compare(name, &mut doc, gpu, VIEW, scale);
    }
    let stats = gpu.renderer.core().frame_stats();
    (stats.kinds[PATH].instances, stats.kinds[GLYPH].instances)
}

#[test]
fn edge_paths_draw_what_the_cpu_draws() {
    let Some(mut gpu) = gpu() else { return };
    for (name, transform, scales) in [
        ("edge-paths", "none", &[1.0, 1.5, 3.0][..]),
        ("edge-paths-turned", "rotate(23deg) skewX(-8deg)", &[1.0, 2.0][..]),
        ("edge-paths-zoomed", "scale(7)", &[1.0][..]),
        ("edge-paths-small", "scale(0.3)", &[1.0, 2.0][..]),
        (
            "edge-paths-perspective",
            "perspective(500px) rotateY(38deg) rotateX(12deg)",
            &[1.0, 2.0][..],
        ),
    ] {
        let (paths, glyphs) = draw(name, &page(transform), &mut gpu, scales);
        match transform {
            // From a mask, a big one in pieces (`Build::mask_pieces`).
            "none" | "scale(0.3)" => assert!(
                paths == 0 && glyphs >= 16,
                "{name}: every path from a mask: {paths}, {glyphs}"
            ),
            // A big one is drawn in pieces, each an instance.
            _ => assert!(
                paths >= 16 && glyphs == 0,
                "{name}: every path covered from its edges: {paths}, {glyphs}"
            ),
        }
    }
}

/// Trees scattered along two diagonals as one fill, as a map's woods are, zoomed: each tree's edges are left out of
/// the tiles wholly to its side, so the gaps between them are outside and left out of its pieces, and it shades
/// little more than the same trees as paths of their own. Turned, and by the even-odd rule with a field around a
/// lake and an island, it draws what the CPU draws.
#[test]
fn a_fills_scattered_shapes_shade_only_around_themselves() {
    let Some(mut gpu) = gpu() else { return };
    let mut trees = Vec::new();
    for i in 0..6u8 {
        let (k, y) = (20.0 + 36.0 * f32::from(i), 12.0 + 28.0 * f32::from(i));
        for cx in [k, 240.0 - k] {
            trees.push(format!("M{} {y}a11 11 0 1 0 22 0a11 11 0 1 0 -22 0Z", cx - 11.0));
        }
    }
    let svg = |transform: &str, paths: &str| {
        format!(
            r##"<html><body style="margin: 0; background: #234"><svg width="240" height="180" style="transform: {transform}; transform-origin: 0 0">{paths}</svg></body></html>"##
        )
    };
    let one = format!(r##"<path d="{}" fill="#264"/>"##, trees.concat());
    let apart: String = trees
        .iter()
        .map(|d| format!(r##"<path d="{d}" fill="#264"/>"##))
        .collect();
    let mut shaded = Vec::new();
    for (name, paths) in [("edge-paths-woods", &one), ("edge-paths-trees", &apart)] {
        let (n, glyphs) = draw(name, &svg("scale(1.5)", paths), &mut gpu, &[1.0, 2.0]);
        assert!(
            n >= 12 && glyphs == 0,
            "{name}: from their edges, in pieces: {n}, {glyphs}"
        );
        shaded.push(gpu.renderer.core().frame_stats().kinds[PATH].fragments);
    }
    // Rows of tiles from each tree to the next along would shade some three times what the trees apart do.
    assert!(
        shaded[0] * 4 <= shaded[1] * 5,
        "the woods shade about what its trees apart do: {shaded:?}"
    );
    draw(
        "edge-paths-woods-turned",
        &svg("scale(1.6) rotate(17deg) skewX(-6deg)", &one),
        &mut gpu,
        &[1.0, 2.0],
    );
    let field = format!(
        r##"<path d="{}M20 120H220V178H20ZM40 130V170H200V130ZM90 140H150V160H90Z" fill="#264" fill-rule="evenodd"/>"##,
        trees.concat()
    );
    draw(
        "edge-paths-woods-evenodd",
        &svg("scale(1.5)", &field),
        &mut gpu,
        &[1.0, 2.0],
    );
}

/// A path whose edges crowd a tile past its budget, even at the finest tiles, is drawn from a mask, as the CPU
/// draws it, though it's zoomed; the paths beside it are still covered from their edges.
#[test]
fn a_path_too_busy_for_its_tiles_draws_from_a_mask() {
    let Some(mut gpu) = gpu() else { return };
    let mut d = String::new();
    for i in 0..400 {
        let x = 10.0 + i as f32 * 0.05;
        d.push_str(&format!("M{x} 10L{} 60L{x} 60Z", x + 0.02));
    }
    let html = format!(
        r##"<html><body style="margin: 0; background: white"><svg width="200" height="100" style="transform: scale(1.25)">
        <path d="{d}" fill="#36c"/><circle cx="120" cy="50" r="30" fill="#c63"/></svg></body></html>"##
    );
    let (paths, glyphs) = draw("edge-paths-busy", &html, &mut gpu, &[1.0, 2.0]);
    assert!(
        paths >= 1 && glyphs == 1,
        "the circle from its edges (in pieces), the busy path from a mask: {paths}, {glyphs}"
    );
}

/// A path of lines with no fill given, as a map's grid is, fills black along them, which covers nothing: zoomed,
/// so covered from its edges, it shades no more than the same lines with no fill, and draws what the CPU draws.
#[test]
fn a_fill_along_lines_shades_nothing() {
    let Some(mut gpu) = gpu() else { return };
    let mut shaded = Vec::new();
    for fill in ["", r#" fill="none""#] {
        let html = format!(
            r##"<html><body style="margin: 0; background: #234"><svg width="200" height="150" style="transform: scale(2); transform-origin: 0 0">
            <path d="M10 -100V250M60 -100V250M110 -100V250M-100 20H300M-100 70H300M-100 120H300M0 0L200 150"{fill}
            stroke="#fff" stroke-opacity="0.2"/><circle cx="80" cy="60" r="30" fill="#c63"/></svg></body></html>"##
        );
        let (paths, _) = draw("edge-paths-lines", &html, &mut gpu, &[1.0]);
        assert!(
            paths >= 2,
            "{fill}: the lines' stroke and the circle from their edges: {paths}"
        );
        shaded.push(gpu.renderer.core().frame_stats().kinds[PATH].fragments);
    }
    assert_eq!(shaded[0], shaded[1], "the fill along the lines shades nothing");
}

/// Thin lines across a big path's tiles, a map's grid, are drawn in pieces each a sliver around its line, not the
/// rows and columns of tiles they cross, and draw what the CPU draws: zoomed, so covered from their edges.
#[test]
fn thin_strokes_shade_slivers_of_their_tiles() {
    let Some(mut gpu) = gpu() else { return };
    let html = r##"<html><body style="margin: 0; background: #234"><svg width="240" height="180" style="transform: scale(1.5); transform-origin: 0 0">
        <path d="M10 -900V1000M70 -900V1000M130 -900V1000M190 -900V1000M-900 30H1000M-900 90H1000M-900 150H1000"
        fill="none" stroke="#fff" stroke-opacity="0.2"/><path d="M-900 -900L1000 1000" fill="none" stroke="#fc0"
        stroke-width="3" stroke-dasharray="40 10" stroke-linecap="square"/></svg></body></html>"##;
    let (paths, _) = draw("edge-paths-thin", html, &mut gpu, &[1.0, 2.0]);
    assert!(paths >= 8, "the lines from their edges, in pieces: {paths}");
    // At 2x, with tiles some 60 pixels across: seven lines over the view, 3 pixels wide and shaded a few pixels
    // either side, about 40,000 fragments, and the dashed line's pieces along the diagonal. A row or column of
    // tiles for each line would be some 260,000.
    let shaded = gpu.renderer.core().frame_stats().kinds[PATH].fragments;
    assert!(shaded < 120_000, "the lines shade slivers of their tiles: {shaded}");
}

/// A grid's translucent lines, level and upright, zoomed: between their crossings each line is alone in its tiles,
/// and drawn there as a plain fill of its body, joined to the pieces at the crossings, as the CPU draws it. The
/// crossings, and the square caps at the lines' ends, stay pieces of the path.
#[test]
fn lines_alone_in_their_tiles_draw_as_fills() {
    let Some(mut gpu) = gpu() else { return };
    let html = r##"<html><body style="margin: 0; background: #234"><svg width="240" height="180" style="transform: scale(1.37); transform-origin: 0 0">
        <path d="M10 -900V1000M70.3 -900V1000M130 5V170M190 -900V1000M-900 30H1000M-900 90.6H1000M5 150H230"
        fill="none" stroke="#fff" stroke-opacity="0.3" stroke-width="1.6" stroke-linecap="square"/></svg></body></html>"##;
    draw("edge-paths-lines", html, &mut gpu, &[1.0, 1.25, 2.0]);
    let stats = gpu.renderer.core().frame_stats();
    let (fills, shaded) = (stats.kinds[FILL].instances, stats.kinds[PATH].fragments);
    assert!(fills >= 12, "the lines between their crossings as fills: {fills}");
    // At 2x, some 22,000 fragments from the path: the crossings and caps, the rest of the lines as fills. Every
    // line's slivers from the path, crossings and all, are some 43,000.
    assert!(shaded < 30_000, "only the crossings and caps from the path: {shaded}");
}

/// A grid's lines drawn as fills where they're alone in their tiles, its view zoomed and moved by its style each
/// tick as a map's is, with patches: each tick draws what a fresh build and the CPU draw.
#[test]
fn lines_alone_patch_to_a_fresh_build() {
    let Some(mut gpu) = gpu() else { return };
    let html = r##"<html><body style="margin: 0; background: #234"><div id="w" style="transform: scale(1.4); transform-origin: 0 0">
        <svg width="240" height="180"><path d="M10 -900V1000M70.3 -900V1000M130 5V170M-900 30H1000M-900 90.6H1000M5 150H230"
        fill="none" stroke="#fff" stroke-opacity="0.3" stroke-width="1.6"/></svg></div></body></html>"##;
    let mut doc = Document::from_html("edge-paths-lines-ticks.html", html);
    let w = doc.element_by_id("w").unwrap();
    let viewport = Viewport {
        width: 480.0,
        height: 360.0,
        auto_height: false,
    };
    let scale = 1.25;
    doc.update(viewport);
    let mut list = doc.current().unwrap().display_list.scaled(scale);
    gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
    let mut patched = 0;
    for (i, view) in [
        "scale(1.43) translate(-0.3px, 0.2px)",
        "scale(1.9) translate(-7.7px, -3.1px)",
        "scale(1.1)",
        "scale(2.6) translate(-21.4px, -9.9px)",
    ]
    .into_iter()
    .enumerate()
    {
        doc.set_attr(w, "style", Some(&format!("transform: {view}; transform-origin: 0 0")));
        let ranges = match doc.update(viewport) {
            Damage::Paint(ranges) => ranges,
            other => panic!("tick {i}: expected a paint-only update, not {other:?}"),
        };
        let frame = doc.current().unwrap();
        list.patch_scaled(&frame.display_list, &ranges, scale);
        patched += usize::from(
            gpu.renderer
                .patch(&gpu.device, &gpu.queue, &list, &ranges, doc.engine_mut()),
        );
        assert!(
            gpu.renderer.core().frame_stats().kinds[FILL].instances >= 8,
            "tick {i}: the lines as fills"
        );
        let size = (list.size.0.ceil() as u32, list.size.1.ceil() as u32);
        let ticked = gpu.renderer.capture(&gpu.device, &gpu.queue, size);
        let mut fresh = gpu.renderer.sibling();
        fresh.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
        let built = fresh.capture(&gpu.device, &gpu.queue, size);
        assert_within_rounding(&format!("lines tick {i}"), &built, &ticked);
        let frame = doc.current().unwrap().clone();
        let cpu = doc.render(&frame, scale);
        check(&format!("edge-paths-lines-tick{i}"), &cpu, &ticked, scale);
    }
    assert!(patched >= 3, "{patched} ticks patched");
}

/// A chart as wide as a phone at three device pixels to one: its line and grid would have masks of hundreds of
/// thousands of texels, nearly all empty. They're covered from their edges, so a line that changes each frame, as a
/// slider moves it, is patched in place with no masks made, and each frame draws what a fresh build and the CPU draw.
/// The blob's fill comes from a mask still, and so does the scribble, which fills more of its box.
#[test]
fn a_charts_line_changes_with_no_masks() {
    let Some(mut gpu) = gpu() else { return };
    let curve = |k: f32| {
        let mut d = String::new();
        for i in 0..=300 {
            let x = i as f32;
            let y = 70.0 + 55.0 * (x * 0.03 * k).sin() * (1.0 - x / 500.0);
            d.push_str(&format!("{}{x} {y:.2}", if i == 0 { 'M' } else { 'L' }));
        }
        d
    };
    let scribble: String = (0..40)
        .map(|i| {
            format!(
                "{}{} {}",
                if i == 0 { 'M' } else { 'L' },
                20 + i * 5,
                170 + 50 * (i % 2)
            )
        })
        .collect();
    let html = format!(
        r##"<html><body style="margin: 0; background: #fff"><svg width="320" height="240">
        <path d="M0 20.5H300M0 60.5H300M0 100.5H300M50.5 0V140M150.5 0V140M250.5 0V140" fill="none" stroke="#ccc"/>
        <path id="line" d="{}" fill="none" stroke="#26c" stroke-width="2" stroke-linejoin="round"
          stroke-linecap="round"/>
        <path d="M240 160Q320 160 300 220T230 230Z" fill="#c63"/>
        <path d="{scribble}" fill="none" stroke="#693" stroke-width="4"/></svg></body></html>"##,
        curve(1.0)
    );
    let mut doc = Document::from_html("edge-paths-chart.html", &html);
    let line = doc.element_by_id("line").unwrap();
    let scale = 3.0;
    doc.update(VIEW);
    let mut list = doc.current().unwrap().display_list.scaled(scale);
    gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
    let masks = gpu.renderer.core().atlas_stats().masks;
    assert_eq!(
        masks, 2,
        "the blob and the scribble come from masks, the line and the grid don't"
    );
    let mut patched = 0;
    for (i, k) in [1.05, 1.1, 1.3, 0.9, 2.0, 2.1].into_iter().enumerate() {
        doc.set_attr(line, "d", Some(&curve(k)));
        let ranges = match doc.update(VIEW) {
            Damage::Paint(ranges) => ranges,
            other => panic!("tick {i}: expected a paint-only update, not {other:?}"),
        };
        let frame = doc.current().unwrap();
        list.patch_scaled(&frame.display_list, &ranges, scale);
        patched += usize::from(
            gpu.renderer
                .patch(&gpu.device, &gpu.queue, &list, &ranges, doc.engine_mut()),
        );
        assert_eq!(gpu.renderer.core().atlas_stats().masks, masks, "tick {i}: no new masks");
        let ticked = assert_as_fresh(&format!("chart tick {i}"), &mut gpu, &mut doc, &list);
        let frame = doc.current().unwrap().clone();
        let cpu = doc.render(&frame, scale);
        check(&format!("edge-paths-chart-tick{i}"), &cpu, &ticked, scale);
    }
    assert!(patched >= 5, "{patched} ticks patched");
}

/// Dashes along big curves, thin enough to be covered from their edges: their flat ends are flat, on the GPU as on the
/// CPU, where the short lines a dash is made of would round them. Each kind of end and join, and a dash shorter than
/// its line is wide.
#[test]
fn dashes_along_curves_draw_what_the_cpu_draws() {
    let Some(mut gpu) = gpu() else { return };
    let line = |d: &str, more: &str| format!(r##"<path d="{d}" fill="none" stroke="#06c" {more}/>"##);
    let ring = "M440 170A200 140 0 0 1 40 170A200 140 0 0 1 440 170Z";
    let html = format!(
        r##"<html><body style="margin: 0; background: #fff"><svg width="480" height="340">{}{}{}</svg></body></html>"##,
        line(ring, r#"stroke-width="10" stroke-dasharray="26 16""#),
        line(
            "M60 20C200 330 280 -60 420 310",
            r#"stroke-width="12" stroke-dasharray="5 23" stroke-linejoin="round""#
        ),
        line(
            "M70 300C180 20 330 20 400 300",
            r#"stroke-width="9" stroke-dasharray="21 25" stroke-linecap="square" stroke-linejoin="bevel""#
        ),
    );
    let (paths, masks) = draw("edge-paths-dashes", &html, &mut gpu, &[1.0, 1.5, 2.0]);
    assert!(paths >= 3 && masks == 0, "all from their edges: {paths}, {masks}");
}

/// A Lottie animation's shapes, zoomed and ticked with patches, rewrite their programs where they were: no mask
/// goes in the atlas, and each tick draws what the CPU, and a fresh build, draw.
#[test]
fn lottie_paths_patch_to_a_fresh_build() {
    ticks(
        "lottie-paths",
        "transform: rotate(9deg) scale(1.2)",
        "transform: scale(1.3)",
    );
}

fn ticks(name: &str, first: &str, second: &str) {
    let Some(mut gpu) = gpu() else { return };
    let html = format!(
        r#"<html><body style="margin: 0; background: white">
        <lottie src="loader.json" width="200" height="200" loop style="{first}"></lottie>
        <lottie src="loader.json" width="120" height="120" loop style="{second}"></lottie>
        </body></html>"#
    );
    let mut doc = Document::from_html(&format!("{name}.html"), &html);
    let json = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/loader.json");
    doc.set_animation("loader.json", &std::fs::read_to_string(json).unwrap())
        .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let viewport = Viewport {
        width: 640.0,
        height: 480.0,
        auto_height: true,
    };
    let scale = 1.5;
    doc.set_time(0.0);
    doc.update(viewport);
    let mut list = doc.current().unwrap().display_list.scaled(scale);
    gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
    let masks = gpu.renderer.core().atlas_stats().masks;
    let mut patched = 0;
    for (i, t) in [0.1, 0.35, 0.8, 1.27, 1.9].into_iter().enumerate() {
        doc.set_time(t);
        let ranges = match doc.update(viewport) {
            Damage::Paint(ranges) => ranges,
            Damage::None => continue,
            other => panic!("{name} tick {i}: expected a paint-only update, not {other:?}"),
        };
        let frame = doc.current().unwrap();
        list.patch_scaled(&frame.display_list, &ranges, scale);
        // One that can't be patched (the first tick's programs outgrow the room the stops had) is built again.
        patched += usize::from(
            gpu.renderer
                .patch(&gpu.device, &gpu.queue, &list, &ranges, doc.engine_mut()),
        );
        let stats = gpu.renderer.core().frame_stats();
        assert!(
            stats.kinds[PATH].instances > 0,
            "{name} tick {i}: paths covered from their edges"
        );
        let atlas = gpu.renderer.core().atlas_stats();
        assert!(
            atlas.masks <= masks,
            "{name} tick {i}: no new masks ({} were {masks})",
            atlas.masks
        );
        let size = (list.size.0.ceil() as u32, list.size.1.ceil() as u32);
        let ticked = gpu.renderer.capture(&gpu.device, &gpu.queue, size);
        let mut fresh = gpu.renderer.sibling();
        fresh.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
        let built = fresh.capture(&gpu.device, &gpu.queue, size);
        assert_within_rounding(&format!("{name} tick {i}"), &built, &ticked);
        let frame = doc.current().unwrap().clone();
        let cpu = doc.render(&frame, scale);
        check(&format!("{name}-tick{i}"), &cpu, &ticked, scale);
    }
    assert!(patched >= 3, "{name}: {patched} ticks patched");
}

/// Clip paths that aren't basic shapes, covered from their edges: `path()` with curves, a star of more points
/// than a polygon is covered from, an svg clipPath of several paths, zoomed, turned, skewed and in perspective,
/// faded. (Drawn as they are, or turned or shrunk alone, they'd come from masks.)
const CLIPS: &str = r##"<html><head><style>
body { margin: 0; background: #f4f0e8 }
.b { position: absolute; width: 100px; height: 80px; background: linear-gradient(135deg, #c33, #36c) }
#a { left: 5px; top: 5px; transform: scale(1.1); clip-path: path('M10 10C60 -10 110 40 60 70Q30 90 10 60Z') }
#b { left: 125px; top: 5px; transform: rotate(-21deg) skewX(10deg);
    clip-path: path(evenodd, 'M0 0H100V80H0ZM20 20Q50 0 80 20T80 60H20Z') }
#c { left: 245px; top: 5px; transform: perspective(300px) rotateY(35deg);
    clip-path: path('M50 2L58 30 88 22 66 42 94 60 62 58 50 78 38 58 6 60 34 42 12 22 42 30Z') }
#d { left: 5px; top: 105px; opacity: 0.7; transform: rotate(3deg) scale(1.05); clip-path: polygon(50% 0, 60% 10%, 75% 5%, 78% 20%, 95% 22%, 90% 38%,
    100% 50%, 90% 62%, 95% 78%, 78% 80%, 75% 95%, 60% 90%, 50% 100%, 40% 90%, 25% 95%, 22% 80%, 5% 78%, 10% 62%,
    0 50%, 10% 38%, 5% 22%, 22% 20%, 25% 5%, 40% 10%) }
#s { position: absolute; left: 125px; top: 105px; transform: rotate(4deg) scale(1.05) }
</style></head><body>
<div class="b" id="a"></div><div class="b" id="b"></div><div class="b" id="c"></div><div class="b" id="d"></div>
<div id="s"><svg width="240" height="120" viewBox="0 0 120 60">
  <defs><clipPath id="k"><path d="M5 5C40 -5 40 55 5 55Z"/><path d="M60 30A25 25 0 1 0 110 30A25 25 0 1 0 60 30Z"/>
  </clipPath></defs>
  <rect width="120" height="60" fill="#396" clip-path="url(#k)"/>
  <g transform="rotate(8 60 30)"><rect x="50" width="70" height="60" fill="#c63" fill-opacity="0.6"
    clip-path="url(#k)"/></g>
</svg></div></body></html>"##;

#[test]
fn path_clips_draw_what_the_cpu_draws() {
    let Some(mut gpu) = gpu() else { return };
    let mut doc = Document::from_html("edge-clips.html", CLIPS);
    doc.update(VIEW);
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    for (i, scale) in [1.0, 1.5, 3.0].into_iter().enumerate() {
        compare("edge-clips", &mut doc, &mut gpu, VIEW, scale);
        // The box in perspective draws flat into a layer first, where its clip isn't stretched: a mask a scale.
        let atlas = gpu.renderer.core().atlas_stats();
        assert_eq!(atlas.masks, i + 1, "@{scale}x: one clip mask a scale: {atlas:?}");
    }
}

/// A star, a curve and a level line, in an svg of class `class`, its corner at (`x`, `y`).
fn drawing(class: &str, x: u32, y: u32) -> String {
    format!(
        r##"<svg class="{class}" style="position: absolute; left: {x}px; top: {y}px" width="100" height="100">
<path d="M50 5 61 40H98L68 61 79 96 50 74 21 96 32 61 2 40H39Z" fill="#a33"/>
<path d="M10 80C20 20 80 20 90 80Z" fill="#36c" fill-opacity="0.6"/>
<path d="M8 90H92M8 12V60" fill="none" stroke="#063" stroke-width="3"/></svg>"##
    )
}

/// The instances covered from their edges and those from masks that the last frame drew.
fn paths_and_masks(gpu: &Gpu) -> (u64, u64) {
    let stats = gpu.renderer.core().frame_stats();
    (stats.kinds[PATH].instances, stats.kinds[GLYPH].instances)
}

/// Draws `list` with a fresh renderer, and fails unless `gpu`'s kept one draws the same.
fn assert_as_fresh(name: &str, gpu: &mut Gpu, doc: &mut Document, list: &ruin::document::DisplayList) -> Image {
    let size = (list.size.0.ceil() as u32, list.size.1.ceil() as u32);
    let ticked = gpu.renderer.capture(&gpu.device, &gpu.queue, size);
    let mut fresh = gpu.renderer.sibling();
    fresh.prepare(&gpu.device, &gpu.queue, list, doc.engine_mut());
    let built = fresh.capture(&gpu.device, &gpu.queue, size);
    assert_within_rounding(name, &built, &ticked);
    ticked
}

/// Paths an animation scales past their own size are covered from their edges all along, whatever size they were
/// when they were built: each tick rewrites their transforms alone, and draws what a fresh build draws, and past
/// their own size what the CPU draws. (A mask made where they started would be stretched.) Those it never
/// magnifies come from masks.
#[test]
fn animated_paths_stay_sharp_past_their_own_size() {
    let Some(mut gpu) = gpu() else { return };
    let page = |frames: &str| {
        format!(
            r##"<html><head><style>body {{ margin: 0; background: #f4f0e8 }}
.a {{ animation: a 1s linear infinite alternate }} .b {{ animation: b 1s linear infinite alternate }}
{frames}</style></head><body>{}{}</body></html>"##,
            drawing("a", 40, 40),
            drawing("b", 220, 40),
        )
    };
    for (name, frames, grows) in [
        (
            "grow",
            "@keyframes a { from { transform: scale(0.9, 0.95) } to { transform: scale(1.3, 1.25) } }
             @keyframes b { from { transform: rotate(0deg) scale(1) } to { transform: rotate(25deg) scale(1.2) } }",
            true,
        ),
        (
            "pop",
            "@keyframes a { from { transform: scale(0) } to { transform: scale(1.4) } }
             @keyframes b { 0%, 100% { transform: scale(1) } 50% { transform: scale(1.5) } }",
            true,
        ),
        (
            "shrink",
            "@keyframes a { from { transform: scale(0.8) } to { transform: scale(1) } }
             @keyframes b { from { transform: rotate(0deg) } to { transform: rotate(90deg) } }",
            false,
        ),
    ] {
        let name = format!("animated-paths-{name}");
        let mut doc = Document::from_html(&format!("{name}.html"), &page(frames));
        doc.set_time(0.0);
        doc.update(VIEW);
        assert!(doc.diagnostics().is_empty(), "{name}: {:?}", doc.diagnostics());
        let scale = 1.5;
        let list = doc.current().unwrap().display_list.scaled(scale);
        gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
        for time in [0.2, 0.6, 0.85, 1.1, 1.7, 2.75] {
            let tick = format!("{name}-{time}");
            doc.set_time(time);
            assert_eq!(doc.update(VIEW), Damage::None, "{tick}: from the clock alone");
            let list = doc.current().unwrap().display_list.scaled(scale);
            gpu.renderer.set_time(list.time);
            let (paths, masks) = paths_and_masks(&gpu);
            match grows {
                true => assert!(paths >= 6 && masks == 0, "{tick}: from their edges: {paths}, {masks}"),
                false => assert!(paths == 0 && masks >= 6, "{tick}: from masks: {paths}, {masks}"),
            }
            let ticked = assert_as_fresh(&tick, &mut gpu, &mut doc, &list);
            // Both past their own size: the CPU covers them from their edges too.
            if grows && time == 0.85 {
                let frame = doc.current().unwrap().clone();
                // "pop"'s second is back at 1.15 by then.
                let cpu = doc.render(&frame, scale);
                check(&tick, &cpu, &ticked, scale);
            }
        }
    }
}

/// A path in a box that a transition grows, sent further and back while it runs: each change draws what a fresh
/// build draws, from its edges while it's to pass its own size, and from its mask again once it's back.
#[test]
fn paths_in_a_transition_sent_further_stay_sharp() {
    let Some(mut gpu) = gpu() else { return };
    let html = format!(
        r##"<html><head><style>body {{ margin: 0; background: #f4f0e8 }}
#w {{ position: absolute; left: 60px; top: 60px; width: 100px; height: 100px; transition: transform 1s linear }}
#w.on {{ transform: scale(1.1) }} #w.more {{ transform: scale(2) }}</style></head>
<body><div id="w">{}</div></body></html>"##,
        drawing("s", 0, 0)
    );
    let mut doc = Document::from_html("transition-paths.html", &html);
    let w = doc.element_by_id("w").unwrap();
    let scale = 1.25;
    doc.set_time(0.0);
    doc.update(VIEW);
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let mut list = doc.current().unwrap().display_list.scaled(scale);
    gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
    assert_eq!(paths_and_masks(&gpu).0, 0, "at rest, from masks");
    // The time, the class set then, and whether it's to pass its own size.
    for (time, class, grows) in [
        (0.1, Some("on"), true),
        (0.5, None, true),
        (0.6, Some("more"), true),
        (1.3, None, true),
        (1.4, Some("on"), true),
        (1.9, None, true),
        (2.6, Some(""), true),
        (2.9, None, true),
        (5.0, None, false),
    ] {
        let name = format!("transition-paths-{time}");
        doc.set_time(time);
        if let Some(class) = class {
            doc.set_attr(w, "class", Some(class));
        }
        match doc.update(VIEW) {
            Damage::None => {
                list = doc.current().unwrap().display_list.scaled(scale);
                gpu.renderer.set_time(list.time);
            }
            Damage::Paint(ranges) => {
                list.patch_scaled(&doc.current().unwrap().display_list, &ranges, scale);
                gpu.renderer
                    .patch(&gpu.device, &gpu.queue, &list, &ranges, doc.engine_mut());
            }
            Damage::Full | Damage::Splice(_) => {
                list = doc.current().unwrap().display_list.scaled(scale);
                gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
            }
        }
        let (paths, masks) = paths_and_masks(&gpu);
        assert_eq!((paths > 0, masks == 0), (grows, grows), "{name}: {paths}, {masks}");
        assert_as_fresh(&name, &mut gpu, &mut doc, &list);
    }
}
