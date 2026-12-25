//! A big path drawn from a mask is drawn only over the tiles of its mask it reaches (`Build::mask_pieces`):
//! scattered marks over an empty sea, a solid disc, a gradient ellipse and a ring draw what the CPU draws at any
//! scale, as pieces, and so do they through transforms that move and shrink them by fractions of a pixel, which
//! filter the masks across the pieces' seams; a path that changes is patched in its pieces as a fresh frame draws
//! it, painted a color or a gradient, and one panned by a fraction of a pixel is too.
//!
//! Without a GPU the tests say so and pass.

use ruin::document::{Damage, Document, Viewport};

use crate::common::*;

/// [`ruin::render::KIND_NAMES`]'s index of a mask's glyph.
const GLYPH: usize = 6;

const VIEW: Viewport = Viewport {
    width: 480.0,
    height: 360.0,
    auto_height: false,
};

/// Small marks scattered thinly over a 440 by 320 area, from `shift` pixels right.
fn marks(shift: f32) -> String {
    let mut d = String::new();
    for i in 0..9 {
        for j in 0..7 {
            if (i * 7 + j) % 3 == 0 {
                let (x, y) = (20.0 + shift + i as f32 * 52.5, 20.0 + j as f32 * 47.3);
                d.push_str(&format!("M{x} {y}h5.5v3.25h-5.5Z"));
            }
        }
    }
    d
}

fn page(transform: &str) -> String {
    format!(
        r##"<html><head><style>body {{ margin: 0; background: white }} svg {{ display: block }}
  div {{ transform: {transform}; transform-origin: 0 0 }} div.panned {{ transform: translate(-7.6px, 4.35px) }}
</style></head>
<body><div id="world"><svg width="480" height="360">
  <defs><linearGradient id="lg" x1="0" x2="1"><stop offset="0" stop-color="#c33"/>
    <stop offset="1" stop-color="#36c" stop-opacity="0.5"/></linearGradient></defs>
  <path id="marks" d="{}" fill="#36c" fill-opacity="0.6"/>
  <circle cx="150" cy="150" r="96.3" fill="#c63"/>
  <ellipse id="oval" cx="330" cy="220" rx="130" ry="90" fill="url(#lg)"/>
  <circle cx="330" cy="110" r="88" fill="none" stroke="#396" stroke-width="7.5" stroke-opacity="0.7"/>
</svg></div></body></html>"##,
        marks(0.0)
    )
}

#[test]
fn big_masks_draw_in_pieces_what_the_cpu_draws() {
    let Some(mut gpu) = gpu() else { return };
    let mut unmoved = Vec::new();
    for (name, transform, size) in [
        ("mask-pieces", "none", 1.0),
        ("mask-pieces-moved", "translate(10.37px, 5.6px)", 1.0),
        ("mask-pieces-shrunk", "translate(3.3px, 1.7px) scale(0.83)", 0.83),
    ] {
        let mut doc = Document::from_html(&format!("{name}.html"), &page(transform));
        doc.update(VIEW);
        assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
        for (i, scale) in [1.0, 1.5, 2.0].into_iter().enumerate() {
            compare(name, &mut doc, &mut gpu, VIEW, scale);
            let stats = gpu.renderer.core().frame_stats();
            // The paths in pieces: moved, the gradient's too, as many as unmoved.
            assert!(
                stats.kinds[GLYPH].instances > 8,
                "{name} @{scale}x: the masks weren't drawn in pieces: {:?}",
                stats.kinds
            );
            match transform {
                "none" => unmoved.push(stats.kinds[GLYPH].instances),
                t if t.starts_with("translate(10") => assert_eq!(
                    stats.kinds[GLYPH].instances, unmoved[i],
                    "{name} @{scale}x: moved, the masks were drawn in other pieces"
                ),
                _ => {}
            }
            // The four masks whole would shade some 262,000 fragments at 1x.
            let whole = (262_000.0 * (scale * size) * (scale * size)) as u64;
            assert!(
                stats.kinds[GLYPH].fragments < whole / 2,
                "{name} @{scale}x: the masks' pieces shade {} fragments",
                stats.kinds[GLYPH].fragments
            );
        }
    }
}

#[test]
fn a_path_in_pieces_is_patched_as_a_fresh_frame_draws_it() {
    let Some(mut gpu) = gpu() else { return };
    let mut doc = Document::from_html("mask-pieces-patch.html", &page("translate(2.2px, 0.5px)"));
    assert_eq!(doc.update(VIEW), Damage::Full);
    let mut list = doc.current().unwrap().display_list.clone();
    gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
    let marks_path = doc.element_by_id("marks").unwrap();
    let oval = doc.element_by_id("oval").unwrap();
    let world = doc.element_by_id("world").unwrap();
    type Step = (&'static str, Box<dyn Fn(&mut Document)>);
    let steps: [Step; 7] = [
        (
            "moved",
            Box::new(move |d| _ = d.set_attr(marks_path, "d", Some(&marks(13.0)))),
        ),
        (
            "back",
            Box::new(move |d| _ = d.set_attr(marks_path, "d", Some(&marks(0.0)))),
        ),
        (
            "far",
            Box::new(move |d| _ = d.set_attr(marks_path, "d", Some(&marks(31.5)))),
        ),
        // A gradient's mask, smaller and back.
        ("narrowed", Box::new(move |d| _ = d.set_attr(oval, "rx", Some("117.4")))),
        ("widened", Box::new(move |d| _ = d.set_attr(oval, "rx", Some("130")))),
        // Panned by a fraction of a pixel: only the transform's record changes, and the pieces filter as before.
        ("panned", Box::new(move |d| _ = d.set_class(world, "panned", true))),
        ("unpanned", Box::new(move |d| _ = d.set_class(world, "panned", false))),
    ];
    for (name, change) in steps {
        change(&mut doc);
        let Damage::Paint(ranges) = doc.update(VIEW) else {
            panic!("{name}: expected a paint-only update")
        };
        let frame = doc.current().unwrap().clone();
        list.patch_scaled(&frame.display_list, &ranges, 1.0);
        assert!(
            gpu.renderer
                .patch(&gpu.device, &gpu.queue, &list, &ranges, doc.engine_mut()),
            "{name}: patched in its pieces' room"
        );
        let size = (VIEW.width as u32, VIEW.height as u32);
        let patched = gpu.renderer.capture(&gpu.device, &gpu.queue, size);
        let cpu = doc.render(&frame, 1.0);
        check(&format!("mask-pieces-{name}"), &cpu, &patched, 1.0);
        let mut fresh = gpu.renderer.sibling();
        fresh.prepare(&gpu.device, &gpu.queue, &frame.display_list, doc.engine_mut());
        let drawn = fresh.capture(&gpu.device, &gpu.queue, size);
        assert_within_rounding(&format!("mask-pieces-{name}"), &drawn, &patched);
    }
}

/// Masks are trimmed to their ink (atlas.rs `trimmed`): glyphs, blurred shadows, thin strokes and small shapes
/// draw what the CPU draws as they are, moved by fractions of a pixel, and through transforms that shrink,
/// magnify, turn and slant them, filtering their edges past the texels they keep.
#[test]
fn masks_trimmed_to_their_ink_draw_what_the_cpu_draws() {
    let Some(mut gpu) = gpu() else { return };
    let view = Viewport {
        width: 360.0,
        height: 260.0,
        auto_height: false,
    };
    for (name, transform) in [
        ("trimmed", "none"),
        ("trimmed-moved", "translate(3.37px, 1.6px)"),
        ("trimmed-shrunk", "translate(1.3px, 0.4px) scale(0.83)"),
        ("trimmed-magnified", "translate(2.3px, 1.1px) scale(2.7)"),
        ("trimmed-turned", "translate(40px, -10px) rotate(17deg) scale(1.6)"),
        ("trimmed-turned-small", "translate(20px, 2px) rotate(9deg) scale(0.9)"),
        ("trimmed-slanted", "translate(30px, 6px) skewX(-21deg) scale(1.9, 1.3)"),
    ] {
        let html = format!(
            r##"<html><head><style>body {{ margin: 0; background: #f6f2ea; font: 13px sans-serif; color: #222 }}
  div {{ transform: {transform}; transform-origin: 0 0 }} p {{ margin: 2px 4px }}
  .soft {{ text-shadow: 1px 2px 3px #0369 }}</style></head>
<body><div><p>Trim the clear texels, keep the ink: AVWgjy</p><p class="soft">Soft shadows reach farther</p>
<svg width="160" height="90"><path d="M4 80C40 4 90 96 156 12" fill="none" stroke="#c33" stroke-width="0.8"/>
  <circle cx="30" cy="30" r="5.3" fill="#36c" fill-opacity="0.8"/>
  <path d="M90 60l7 -9l7 9z" fill="#396"/></svg></div></body></html>"##
        );
        let mut doc = Document::from_html(&format!("{name}.html"), &html);
        doc.update(view);
        assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
        for scale in [1.0, 1.5] {
            compare(name, &mut doc, &mut gpu, view, scale);
        }
    }
}
