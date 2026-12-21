//! 3D transforms seen in perspective, drawn directly on the GPU, draw what the CPU reference draws: every kind of
//! drawing a card holds (fills, gradients, borders, rounded corners, shadows, images, text), turned about x and y
//! at several angles up to edge-on and past it, from other perspective origins, nested in other transforms and
//! projections, inside and around clips, at several device pixel ratios. A change to a projection patches to what a
//! fresh build draws.
//!
//! Without a GPU the tests say so and pass.

use std::sync::Arc;

use ruin::document::image::Image;
use ruin::document::{Damage, Document, Viewport};

use crate::common::*;

/// One card of every kind, turned by `turn`.
fn card(turn: &str) -> String {
    format!(
        r#"<div class="stage"><div class="card" style="transform: {turn}">
<div class="grad"></div><div class="ring"></div><div class="shadow"></div><img src="tile.png" class="pic">
<p>Seen at an angle</p><div class="clip"><div class="inner"></div></div></div></div>"#
    )
}

fn page(turns: &[&str], extra: &str) -> String {
    let cards: String = turns.iter().map(|t| card(t)).collect();
    format!(
        r#"<html><head><style>
body {{ margin: 0; padding: 6px; background: #f4f0e8; font-family: inter; font-size: 13px; color: #223 }}
.stage {{ display: inline-block; width: 150px; height: 150px; margin: 4px; perspective: 300px }}
.card {{ position: relative; width: 130px; height: 130px; margin: 10px; background: #fff; border-radius: 12px;
  border: 3px solid #36c }}
.grad {{ position: absolute; left: 8px; top: 8px; width: 50px; height: 40px;
  background: repeating-linear-gradient(45deg, #c33 0 4px, #fd5 4px 8px) }}
.ring {{ position: absolute; left: 70px; top: 8px; width: 40px; height: 40px; border-radius: 50%;
  background: radial-gradient(#3a6, #136); border: 2px dashed #a3c }}
.shadow {{ position: absolute; left: 10px; top: 58px; width: 30px; height: 20px; background: #fc8;
  box-shadow: 3px 4px 6px rgba(0,0,0,.5), inset 0 0 4px #a40 }}
.pic {{ position: absolute; left: 50px; top: 56px; width: 32px; height: 32px; border-radius: 6px }}
p {{ position: absolute; left: 6px; top: 92px; margin: 0; font-size: 15px }}
.clip {{ position: absolute; left: 90px; top: 56px; width: 30px; height: 30px; overflow: hidden;
  border-radius: 8px; background: #ddf }}
.inner {{ width: 50px; height: 50px; margin: -8px; background: conic-gradient(#f00, #0f0, #00f, #f00) }}
{extra}
</style></head><body>"#
    ) + cards.as_str()
        + "</body></html>"
}

/// An 8 by 8 checker with a colored ring, so sampling shows how it's mapped.
fn tile() -> Arc<Image> {
    let mut px = Vec::new();
    for y in 0..8u32 {
        for x in 0..8u32 {
            let ring = x == 0 || y == 0 || x == 7 || y == 7;
            px.extend_from_slice(&if ring {
                [200, 40, 40, 255]
            } else if (x + y) % 2 == 0 {
                [250, 250, 250, 255]
            } else {
                [30, 60, 160, 255]
            });
        }
    }
    Arc::new(Image::from_rgba8(8, 8, px).unwrap())
}

fn doc(html: &str) -> Document {
    let mut doc = Document::from_html("projective.html", html);
    doc.set_image("tile.png", tile());
    doc
}

fn viewport(width: f32) -> Viewport {
    Viewport {
        width,
        height: 100.0,
        auto_height: true,
    }
}

#[test]
fn cards_turned_about_y_match_the_cpu_reference() {
    let Some(mut gpu) = gpu() else { return };
    let turns = ["rotateY(20deg)", "rotateY(-45deg)", "rotateY(70deg)", "rotateY(88deg)"];
    let mut d = doc(&page(&turns, ""));
    for scale in [1.0, 2.0, 3.0] {
        compare("projective-y", &mut d, &mut gpu, viewport(640.0), scale);
    }
}

#[test]
fn cards_turned_about_x_match_the_cpu_reference() {
    let Some(mut gpu) = gpu() else { return };
    let turns = [
        "rotateX(30deg)",
        "rotateX(-60deg)",
        "rotateX(89.5deg)",
        "rotateX(64deg) translateZ(40px)",
    ];
    let mut d = doc(&page(&turns, ""));
    for scale in [1.0, 1.5, 2.0] {
        compare("projective-x", &mut d, &mut gpu, viewport(640.0), scale);
    }
}

#[test]
fn cards_turned_past_edge_on_show_their_backs_as_the_cpu_does() {
    let Some(mut gpu) = gpu() else { return };
    let turns = [
        "rotateY(120deg)",
        "rotateX(150deg)",
        "rotateY(180deg)",
        "rotateY(91deg)",
    ];
    let mut d = doc(&page(&turns, ".card:nth-child(1) { backface-visibility: visible }"));
    for scale in [1.0, 2.0] {
        compare("projective-back", &mut d, &mut gpu, viewport(640.0), scale);
    }
}

#[test]
fn perspective_origins_and_near_cards_match_the_cpu_reference() {
    let Some(mut gpu) = gpu() else { return };
    let turns = [
        "rotateY(35deg)",
        "translateZ(200px) rotateX(20deg)",
        "perspective(120px) rotateY(50deg)",
        "matrix3d(1,0,0,0.002, 0,1,0,0.001, 0,0,1,0, 0,0,0,1)",
    ];
    let extra = ".stage:nth-child(1) { perspective-origin: 0 0 } .stage:nth-child(2) { perspective-origin: 100% 80% }";
    let mut d = doc(&page(&turns, extra));
    for scale in [1.0, 2.0] {
        compare("projective-origin", &mut d, &mut gpu, viewport(640.0), scale);
    }
}

#[test]
fn nested_transforms_and_clips_match_the_cpu_reference() {
    let Some(mut gpu) = gpu() else { return };
    // A turned card inside a scaled and rotated stage, cut by a rounded clip around it; a 2D rotation and a
    // second projection inside it.
    let html = page(
        &["rotateY(40deg)", "rotateX(-35deg)"],
        r#".stage { transform: rotate(-6deg) scale(1.1); overflow: hidden; border-radius: 30px; background: #cde }
.clip { transform: rotate(20deg) }
.ring { transform: perspective(80px) rotateY(50deg) }
.grad { transform: skewX(15deg) }"#,
    );
    let mut d = doc(&html);
    for scale in [1.0, 2.0, 3.0] {
        compare("projective-nested", &mut d, &mut gpu, viewport(400.0), scale);
    }
}

#[test]
fn a_projection_holding_a_filter_still_draws_as_a_layer() {
    let Some(mut gpu) = gpu() else { return };
    let html = page(
        &["rotateY(40deg)", "rotateX(30deg)"],
        ".card:nth-child(1) .grad { filter: blur(2px) } .card .ring { mix-blend-mode: normal }",
    );
    let mut d = doc(&html);
    for scale in [1.0, 2.0] {
        compare("projective-layered", &mut d, &mut gpu, viewport(400.0), scale);
    }
}

/// Paths, masks, isolated groups and faded groups inside a projection draw through it as the CPU draws them.
#[test]
fn paths_masks_and_groups_in_a_projection_match_the_cpu_reference() {
    let Some(mut gpu) = gpu() else { return };
    let html = page(
        &["rotateY(35deg)", "rotateX(-50deg)", "rotateY(75deg)"],
        r#".grad { mask-image: linear-gradient(180deg, black, transparent) }
.ring { isolation: isolate; opacity: 0.7 }
.shadow { opacity: 0.5 }
svg { position: absolute; left: 40px; top: 20px }"#,
    )
    .replace(
        "</div></div></div>",
        r##"</div><svg width="40" height="40"><path d="M2 2H38L20 38Z" fill="#c63" stroke="#123" stroke-width="2"/></svg></div></div></div>"##,
    );
    let mut d = doc(&html);
    for scale in [1.0, 2.0] {
        compare("projective-groups", &mut d, &mut gpu, viewport(520.0), scale);
    }
}

#[test]
fn a_perspective_floor_of_grid_lines_matches_the_cpu_reference() {
    let Some(mut gpu) = gpu() else { return };
    let html = r#"<html><head><style>
body { margin: 0; background: #012 }
.view { width: 480px; height: 220px; perspective: 420px; overflow: hidden; position: relative }
.floor { position: absolute; left: -40%; top: 40%; width: 180%; height: 140%;
  transform: rotateX(64deg); transform-origin: 50% 0;
  background: repeating-linear-gradient(90deg, #3cf 0 1px, transparent 1px 40px),
    repeating-linear-gradient(0deg, #3cf 0 1px, transparent 1px 40px), #024 }
</style></head><body><div class="view"><div class="floor"></div></div></body></html>"#;
    let mut d = doc(html);
    for scale in [1.0, 2.0] {
        compare("projective-floor", &mut d, &mut gpu, viewport(480.0), scale);
    }
}

/// A card's turn that changes, patched into a renderer prepared before, draws what a fresh build of the new list
/// draws, and both draw what the CPU draws.
#[test]
fn a_turn_that_changes_patches_to_a_fresh_build() {
    let Some(mut gpu) = gpu() else { return };
    let html = page(
        &["rotateY(20deg)"],
        ".card.a { transform: rotateY(55deg) !important } .card.b { transform: rotateX(-80deg) !important }
.card.c { transform: rotateY(130deg) !important }",
    )
    .replace(r#"class="card""#, r#"id="card" class="card""#);
    let mut d = doc(&html);
    let vp = viewport(200.0);
    d.update(vp);
    let node = d.element_by_id("card").unwrap();
    for scale in [1.0, 2.0] {
        let mut list = d.current().unwrap().display_list.scaled(scale);
        gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, d.engine_mut());
        let mut patched = 0;
        for (k, class) in ["a", "b", "c", "a"].into_iter().enumerate() {
            for other in ["a", "b", "c"] {
                d.set_class(node, other, other == class);
            }
            let damage = d.update(vp);
            match &damage {
                Damage::Paint(ranges) => {
                    list.patch_scaled(&d.current().unwrap().display_list, ranges, scale);
                    patched += usize::from(
                        gpu.renderer
                            .patch(&gpu.device, &gpu.queue, &list, ranges, d.engine_mut()),
                    );
                }
                _ => {
                    list = d.current().unwrap().display_list.scaled(scale);
                    gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, d.engine_mut());
                }
            }
            let frame = d.current().unwrap().clone();
            let size = (frame.display_list.size.0 * scale) as u32;
            let size = (size, (frame.display_list.size.1 * scale) as u32);
            let image = gpu.renderer.capture(&gpu.device, &gpu.queue, size);
            let name = format!("projective-patch-{k}");
            let cpu = d.render(&frame, scale);
            check(&name, &cpu, &image, scale);
            let fresh = frame.display_list.scaled(scale);
            let reference = gpu
                .renderer
                .sibling()
                .render_image(&gpu.device, &gpu.queue, &fresh, d.engine_mut());
            assert_within_rounding(&format!("fresh GPU {name}"), &reference, &image);
            d.give_back_damage(damage);
        }
        assert!(patched > 0, "a turn that changes patches in place");
    }
}
