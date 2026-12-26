//! 3D scenes (`transform-style: preserve-3d`) draw what the CPU reference draws: planes that cross, cut where
//! they meet; a plane reaching past the eye; faces turned away with `backface-visibility: hidden`; scenes held in
//! scenes and in flattened planes; and the styles that flatten a scene, which draw as `flat` would. Hovering a
//! face, which sorts and draws the scene again, draws what a fresh build does, and so do a cube and crossing planes
//! turning, each scene written over in place and the renderer patched.
//!
//! Without a GPU the tests say so and pass.

use ruin::document::{Cmd, Damage, Document, User, Viewport};

use crate::common::*;

const VIEW: Viewport = Viewport {
    width: 420.0,
    height: 260.0,
    auto_height: false,
};

fn page(body: &str, style: &str) -> String {
    format!(
        r#"<html><head><style>
body {{ margin: 0; background: #f4f0e8; font-family: inter; font-size: 13px; color: #223 }}
.stage {{ position: absolute; width: 200px; height: 200px; perspective: 500px }}
.scene {{ position: absolute; left: 40px; top: 40px; width: 120px; height: 120px; transform-style: preserve-3d }}
.plane {{ position: absolute; inset: 0; border: 3px solid #234; border-radius: 10px; padding: 6px }}
.a {{ background: linear-gradient(135deg, #c33c, #fd5c) }}
.b {{ background: linear-gradient(45deg, #36cc, #3a6c) }}
.c {{ background: #a3cc }}
{style}
</style></head><body>{body}</body></html>"#
    )
}

fn doc(html: &str) -> Document {
    let mut d = Document::from_html("preserve-3d.html", html);
    d.update(VIEW);
    assert!(d.diagnostics().is_empty(), "{:?}", d.diagnostics());
    d
}

fn cuts(d: &Document) -> usize {
    d.current()
        .unwrap()
        .display_list
        .cmds
        .iter()
        .filter(|c| {
            matches!(c, Cmd::PushClipPath(p)
            if p.parts.iter().all(|p| matches!(p.exact, Some(ruin::paint::ExactShape::Cut { .. }))))
        })
        .count()
}

/// Two and three planes that pass through each other, turned several ways: cut where they cross.
#[test]
fn crossing_planes_draw_what_the_cpu_draws() {
    let Some(mut gpu) = gpu() else { return };
    for (name, turn) in [
        ("two", "rotateX(-15deg) rotateY(25deg)"),
        ("tilted", "rotateX(40deg) rotateZ(20deg)"),
    ] {
        let html = page(
            r#"<div class="stage"><div class="scene">
<div class="plane a" style="transform: rotateY(50deg)">Front</div>
<div class="plane b" style="transform: rotateY(-50deg)">Back</div></div></div>
<div class="stage" style="left: 210px"><div class="scene">
<div class="plane a" style="transform: rotateY(60deg)"></div>
<div class="plane b" style="transform: rotateX(60deg)"></div>
<div class="plane c" style="transform: rotateZ(45deg) rotateY(-30deg)"></div></div></div>"#,
            &format!(".scene {{ transform: {turn} }}"),
        );
        let mut d = doc(&html);
        assert!(cuts(&d) >= 2, "{name}: crossing planes are cut");
        for scale in [1.0, 2.0] {
            compare(&format!("preserve-3d-cross-{name}"), &mut d, &mut gpu, VIEW, scale);
        }
    }
}

/// A plane that reaches past the eye, beside one in front of it: only what's in front of the eye is drawn and
/// sorted.
#[test]
fn a_plane_past_the_eye_draws_what_the_cpu_draws() {
    let Some(mut gpu) = gpu() else { return };
    let html = page(
        r#"<div class="stage" style="perspective: 160px"><div class="scene">
<div class="plane a" style="transform: rotateY(75deg) scale(4)"></div>
<div class="plane b" style="transform: translateZ(20px)">Near</div>
<div class="plane c" style="transform: translateZ(-40px) rotateX(30deg)"></div></div></div>"#,
        "",
    );
    let mut d = doc(&html);
    for scale in [1.0, 2.0] {
        compare("preserve-3d-near", &mut d, &mut gpu, VIEW, scale);
    }
}

/// A cube's six faces, classed a, b and c in turn and numbered.
fn faces() -> String {
    [
        "translateZ(60px)",
        "rotateY(180deg) translateZ(60px)",
        "rotateY(90deg) translateZ(60px)",
        "rotateY(-90deg) translateZ(60px)",
        "rotateX(90deg) translateZ(60px)",
        "rotateX(-90deg) translateZ(60px)",
    ]
    .iter()
    .enumerate()
    .map(|(k, t)| {
        let class = ["a", "b", "c"][k % 3];
        format!(r#"<div class="plane {class}" style="transform: {t}">{k}</div>"#)
    })
    .collect()
}

/// A cube whose faces turned away are hidden, and one whose faces all show, seen through each other.
#[test]
fn a_cube_draws_what_the_cpu_draws() {
    let Some(mut gpu) = gpu() else { return };
    let faces = faces();
    let html = page(
        &format!(
            r#"<div class="stage"><div class="scene">{faces}</div></div>
<div class="stage" style="left: 210px"><div class="scene hide">{faces}</div></div>"#
        ),
        ".scene { transform: rotateX(-25deg) rotateY(35deg) } .hide .plane { backface-visibility: hidden }",
    );
    let mut d = doc(&html);
    for scale in [1.0, 2.0] {
        compare("preserve-3d-cube", &mut d, &mut gpu, VIEW, scale);
    }
}

/// A scene carried on through a plane that preserves 3D too, and a scene held in a plane that flattens (its
/// opacity): the first one space, the second drawn flat on its plane.
#[test]
fn nested_scenes_draw_what_the_cpu_draws() {
    let Some(mut gpu) = gpu() else { return };
    let html = page(
        r#"<div class="stage"><div class="scene">
<div class="plane a" style="transform: rotateY(40deg)"></div>
<div class="plane c" style="transform: rotateY(-30deg); transform-style: preserve-3d">
  <div class="plane b" style="transform: rotateX(70deg)"></div></div></div></div>
<div class="stage" style="left: 210px"><div class="scene">
<div class="plane a" style="transform: rotateY(30deg)"></div>
<div class="plane c" style="transform: rotateY(-40deg); opacity: 0.8">
  <div class="scene" style="left: 10px; top: 10px; width: 80px; height: 80px; transform: rotateX(30deg)">
    <div class="plane a" style="transform: rotateY(60deg)"></div>
    <div class="plane b" style="transform: rotateY(-60deg)"></div></div></div></div></div>"#,
        ".scene { transform: rotateX(-20deg) }",
    );
    let mut d = doc(&html);
    for scale in [1.0, 2.0] {
        compare("preserve-3d-nested", &mut d, &mut gpu, VIEW, scale);
    }
}

/// Each style that flattens a scene draws it as `transform-style: flat` does.
#[test]
fn styles_that_flatten_draw_as_flat() {
    let Some(mut gpu) = gpu() else { return };
    let body = r#"<div class="stage"><div class="scene">
<div class="plane a" style="transform: rotateY(50deg)"></div>
<div class="plane b" style="transform: rotateY(-50deg)"></div></div></div>"#;
    for flattens in [
        "overflow: hidden",
        "overflow: clip",
        "opacity: 0.7",
        "filter: blur(1px)",
        "clip-path: inset(4px)",
        "isolation: isolate",
        "mask-image: linear-gradient(#000, #0008)",
    ] {
        let style = format!(".scene {{ transform: rotateX(-15deg) rotateY(25deg); {flattens} }}");
        let mut kept = doc(&page(body, &style));
        let mut flat = doc(&page(body, &format!("{style} .scene {{ transform-style: flat }}")));
        assert_eq!(cuts(&kept), 0, "{flattens}");
        let (a, b) = (kept.current().unwrap().clone(), flat.current().unwrap().clone());
        assert_eq!(a.display_list.cmds, b.display_list.cmds, "{flattens} draws as flat");
        assert_within_rounding(flattens, &kept.render(&a, 1.0), &flat.render(&b, 1.0));
        compare("preserve-3d-flattened", &mut kept, &mut gpu, VIEW, 1.0);
    }
}

/// Hovering a face changes its colors, which sorts and cuts the scene again: what's drawn is what a fresh build
/// draws, on both renderers.
#[test]
fn a_hovered_plane_draws_what_a_fresh_build_does() {
    let Some(mut gpu) = gpu() else { return };
    let html = page(
        r#"<div class="stage"><div class="scene">
<div class="plane a" id="front" style="transform: rotateY(50deg)">Front</div>
<div class="plane b" style="transform: rotateY(-50deg)">Back</div></div></div>"#,
        ".scene { transform: rotateX(-15deg) rotateY(25deg) } .plane:hover { background: #fff; color: #c33 }",
    );
    let mut d = doc(&html);
    let front = d.element_by_id("front").unwrap();
    let r = d.drawn_rect(front).unwrap();
    let mut hit = None;
    // A point where the front plane is drawn on top.
    'find: for y in (r.y as i32..r.bottom() as i32).step_by(4) {
        for x in (r.x as i32..r.right() as i32).step_by(4) {
            if d.hit_test(x as f32, y as f32) == Some(front) {
                hit = Some((x as f32, y as f32));
                break 'find;
            }
        }
    }
    hit.expect("the front plane is hit somewhere");
    d.set_hovered(User::FIRST, Some(front));
    d.update(VIEW);
    let hovered = d.current().unwrap().clone();
    // Built once, with the hover's colors in its style.
    let mut fresh = Document::from_html("preserve-3d.html", &html.replace(".plane:hover", "#front"));
    fresh.update(VIEW);
    assert_eq!(
        hovered.display_list,
        fresh.current().unwrap().display_list,
        "the hover draws what a fresh build does"
    );
    compare("preserve-3d-hover", &mut d, &mut gpu, VIEW, 1.0);
}

/// A cube turning by its animation, beside text outside it, and three planes passing through each other: each
/// step sorts and draws its scene again, written over what it drew (the cube's own box, through its middle, cuts
/// no face and takes no place), and the renderer patches its records, faces that change order and cuts that
/// change included. What it draws is what the CPU draws, and what a renderer given the list fresh draws.
#[test]
fn turning_scenes_patch_what_a_fresh_build_draws() {
    let Some(mut gpu) = gpu() else { return };
    let turn = ".scene { animation: turn 4s linear infinite }
         @keyframes turn { from { transform: rotateX(-25deg) rotateY(0deg) } to { transform: rotateX(-25deg) rotateY(360deg) } }";
    let crossing = r#"<div class="plane a" style="transform: rotateY(40deg)">1</div>
        <div class="plane b" style="transform: rotateY(-40deg)">2</div>
        <div class="plane c" style="transform: rotateX(60deg)">3</div>"#;
    for (name, planes) in [("cube", faces()), ("crossing", crossing.to_string())] {
        let html = page(
            &format!(
                r#"<div class="stage"><div class="scene">{planes}</div></div>
<p style="position: absolute; left: 240px; top: 30px">Outside the scene</p>"#
            ),
            turn,
        );
        let mut d = doc(&html);
        let scale = 1.5;
        let mut list = d.current().unwrap().display_list.scaled(scale);
        gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, d.engine_mut());
        let mut patched = 0;
        for k in 1..=10 {
            d.set_time(f64::from(k) * 0.23);
            let damage = d.update(VIEW);
            let frame = d.current().unwrap().clone();
            match &damage {
                Damage::Paint(ranges) => {
                    list.patch_scaled(&frame.display_list, ranges, scale);
                    patched += usize::from(
                        gpu.renderer
                            .patch(&gpu.device, &gpu.queue, &list, ranges, d.engine_mut()),
                    );
                }
                Damage::Splice(edit) => {
                    list.splice_scaled(&frame.display_list, edit, scale);
                    gpu.renderer
                        .splice(&gpu.device, &gpu.queue, &list, edit, d.engine_mut());
                }
                Damage::Full => {
                    list = frame.display_list.scaled(scale);
                    gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, d.engine_mut());
                }
                Damage::None => panic!("{name} step {k}: the scene turns"),
            }
            d.give_back_damage(damage);
            assert_eq!(
                list,
                frame.display_list.scaled(scale),
                "{name} step {k}: the list patched is the list"
            );
            let size = (list.size.0.ceil() as u32, list.size.1.ceil() as u32);
            let image = gpu.renderer.capture(&gpu.device, &gpu.queue, size);
            check(
                &format!("preserve-3d-turning-{name}-{k}"),
                &d.render(&frame, scale),
                &image,
                scale,
            );
            let mut fresh = gpu.renderer.sibling();
            let expected = fresh.render_image(&gpu.device, &gpu.queue, &list, d.engine_mut());
            assert_within_rounding(&format!("preserve-3d-turning-{name}-fresh-{k}"), &expected, &image);
        }
        assert_eq!(patched, 10, "{name}: {patched} of 10 steps patched the renderer");
    }
}
