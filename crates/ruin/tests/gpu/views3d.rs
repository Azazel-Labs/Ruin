//! 3D views (`Document::draw3d`): rings, arcs, discs, sectors, grids, arrows, dots, lit spheres and capsules, and text projected through their
//! cameras, a floor cut by the near plane, in a plain box and in one turned in perspective, draw what the CPU
//! draws at each scale, and again after their cameras move.
//!
//! Without a GPU the tests say so and pass.

use std::sync::Arc;

use ruin::document::view3d::{Camera, Color, Draw3d, Mesh, Model3d, Px, Stroke, Voxel, Voxels, World};
use ruin::document::{Document, Viewport};

use crate::common::*;

const VIEW: Viewport = Viewport {
    width: 480.0,
    height: 360.0,
    auto_height: false,
};

const PAGE: &str = r#"<html><head><style>
body { margin: 0; background: #0e1116 }
.v { position: absolute; width: 200px; height: 150px; background: #161b22; border-radius: 12px }
#a { left: 20px; top: 20px }
#b { left: 250px; top: 30px; transform: perspective(500px) rotateY(25deg) rotateX(10deg) }
#c { left: 20px; top: 190px; width: 440px }
</style></head><body><div class="v" id="a"></div><div class="v" id="b"></div><div class="v" id="c"></div></body></html>"#;

fn teal() -> Color {
    Color::from_hex(0x3dd6c6)
}

fn orange() -> Color {
    Color::from_hex(0xf4a259)
}

/// A radar: range rings, a sweep, contacts on stalks with dots, and a gizmo's axes.
pub(crate) fn radar(d: &mut Draw3d<'_>) {
    d.stroke(Stroke::px(1.5).color(teal()).dash(Px(5.0), Px(5.0)));
    for km in 1..=3 {
        d.ring([0.0; 3], World(km as f32 * 3.0));
    }
    d.no_stroke()
        .fill(teal().with_alpha(0.28))
        .sector([0.0; 3], World(9.0), 20.0, 50.0);
    d.stroke(Stroke::px(2.0).color(orange()));
    for (x, h, z) in [(4.0, 3.0, -2.0), (-5.0, 2.0, 1.0), (2.0, 0.5, 5.0)] {
        d.segment([x, 0.0, z], [x, h, z]);
        d.fill(orange()).disc([x, h, z], Px(5.0)).facing_camera();
    }
    d.stroke(Stroke::world(0.25).color(Color::WHITE))
        .arrow([0.0; 3], [0.0, 6.0, 0.0], Px(12.0));
    d.stroke(Stroke::px(3.0).color(Color::from_hex(0x6ca8ff)))
        .arc([0.0, 2.0, 0.0], World(4.0), -30.0, 240.0)
        .normal([1.0, 0.0, 0.0]);
    // Lit solids: a ball with an outline, one lit from the side, and a capsule.
    d.stroke(Stroke::px(1.0).color(Color::WHITE))
        .fill(Color::from_hex(0x6ca8ff))
        .sphere([-3.0, 3.5, -4.0], World(1.6));
    d.no_stroke()
        .light([1.0, 0.2, 0.0])
        .fill(orange())
        .sphere([5.0, 1.2, 3.0], World(1.2));
    d.fill(teal()).capsule([-6.0, 0.6, 4.0], [-1.0, 1.8, 6.0], World(0.6));
    // Blocks: a turned crate, a house with a gable roof crossing a capsule, and a translucent one.
    d.light([0.4, 1.0, 0.3]).fill(Color::from_hex(0xd8c8a8));
    d.block([6.0, 1.0, -5.0], [2.0, 2.0, 2.0])
        .along([1.0, 0.0, 1.0], [0.0, 1.0, 0.0]);
    d.block([-6.0, 0.8, -1.0], [3.0, 1.6, 2.0]);
    d.fill(Color::from_hex(0xb4553c))
        .block([-6.0, 2.2, -1.0], [3.4, 1.2, 2.4])
        .taper(1.0);
    d.fill(Color::from_hex(0x6ca8ff).with_alpha(0.5))
        .block([2.0, 0.5, -7.0], [3.0, 1.0, 1.0]);
    // Text: range labels lying on the ground and a label facing the camera, outlined.
    d.no_stroke().fill(teal());
    for km in 1..=3 {
        d.text([0.0, 0.0, km as f32 * 3.0 - 0.3], &format!("{km} km"), World(0.8))
            .along([1.0, 0.0, 0.0], [0.0, 0.0, -1.0]);
    }
    d.stroke(Stroke::px(1.0).color(Color::BLACK))
        .fill(Color::WHITE)
        .text([4.0, 3.4, -2.0], "Tower 7", Px(14.0));
}

/// A floor that runs past the camera: a grid and a big disc cut by the near plane.
fn floor(d: &mut Draw3d<'_>) {
    d.no_stroke()
        .fill(Color::from_hex(0x232c20))
        .disc([0.0; 3], World(80.0));
    d.stroke(Stroke::px(1.0).color(Color::from_hex(0x3a4a33))).grid(
        [-40.0, 0.0, -40.0],
        [4.0, 0.0, 0.0],
        [0.0, 0.0, 4.0],
        [20, 20],
    );
    d.stroke(Stroke::px(4.0).color(teal()))
        .polyline(&[[0.0, 0.1, 8.0], [3.0, 0.1, 0.0], [10.0, 0.1, -12.0]]);
}

#[test]
fn views_draw_what_the_cpu_draws() {
    let Some(mut gpu) = gpu() else { return };
    let mut doc = Document::from_html("views3d.html", PAGE);
    doc.update(VIEW);
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let [a, b, c] = ["a", "b", "c"].map(|id| doc.element_by_id(id).unwrap());
    for (yaw, pitch) in [(30.0, 35.0), (120.0, 60.0)] {
        for v in [a, b] {
            doc.set_camera3d(v, Camera::orbit([0.0; 3], yaw, pitch, 22.0).fov_deg(40.0));
            doc.draw3d(v, radar);
        }
        doc.set_camera3d(
            c,
            Camera::orbit([0.0, 0.0, 6.0], yaw - 30.0, 12.0, 6.0)
                .fov_deg(70.0)
                .near(0.5),
        );
        doc.draw3d(c, floor);
        doc.update(VIEW);
        for scale in [1.0, 2.0] {
            compare3d(&format!("views3d-{yaw}"), &mut doc, &mut gpu, VIEW, scale);
        }
    }
}

/// An editor's front, top and corner views, orthographic: the same shapes, models among them, and the floor cut by the near
/// plane and past what the camera sees.
#[test]
fn orthographic_views_draw_what_the_cpu_draws() {
    let Some(mut gpu) = gpu() else { return };
    let mut doc = Document::from_html("views3d-orthographic.html", PAGE);
    doc.update(VIEW);
    let [a, b, c] = ["a", "b", "c"].map(|id| doc.element_by_id(id).unwrap());
    let village = Model3d::record(village);
    for (yaw, pitch) in [(0.0, 0.0), (0.0, 90.0), (30.0, 35.0)] {
        let look = Camera::orbit([0.0; 3], yaw, pitch, 40.0);
        doc.set_camera3d(a, look.orthographic(20.0));
        doc.draw3d(a, radar);
        doc.set_camera3d(b, look.orthographic(16.0));
        doc.draw3d(b, |d| {
            d.model(&village).stretch([1.0, 0.5, 1.0]);
            d.model(&village).at([5.0, 3.0, 2.0]).fade(0.4);
        });
        doc.set_camera3d(c, Camera::orbit([0.0; 3], yaw, 20.0, 12.0).orthographic(12.0).near(6.0));
        doc.draw3d(c, |d| {
            floor(d);
            // Ends far past the thousand heights that are drawn.
            d.stroke(Stroke::px(3.0).color(orange()));
            d.segment([-4.0, 1.0, 0.0], [-4.0, -9000.0, -24000.0]);
        });
        doc.update(VIEW);
        for scale in [1.0, 2.0] {
            compare3d(
                &format!("views3d-orthographic-{yaw}-{pitch}"),
                &mut doc,
                &mut gpu,
                VIEW,
                scale,
            );
        }
    }
}

/// Rolling ground, colored by its height and lit, `n` squares on a side, `side` across. The CPU lights a mesh at its
/// points and the GPU at its pixels, so a lit one is made of small squares.
fn hills(n: u32, side: f32, lit: bool) -> Mesh {
    let at = |i: u32, j: u32| {
        let (x, z) = (i as f32 / n as f32 - 0.5, j as f32 / n as f32 - 0.5);
        [x * side, (x * 9.0).sin() * (z * 7.0).cos() * side * 0.05, z * side]
    };
    let mut points = Vec::new();
    let mut triangles = Vec::new();
    for (j, i) in (0..=n).flat_map(|j| (0..=n).map(move |i| (j, i))) {
        points.push(at(i, j));
        if i < n && j < n {
            let k = j * (n + 1) + i;
            triangles.extend([[k, k + n + 1, k + 1], [k + 1, k + n + 1, k + n + 2]]);
        }
    }
    let up = |p: &[f32; 3]| [-p[1], side * 0.1, p[1] * 0.5];
    let green = |p: &[f32; 3]| Color::rgba(0.3 + p[1] / side * 4.0, 0.5, 0.35, 1.0);
    let (normals, colors) = (points.iter().map(up).collect(), points.iter().map(green).collect());
    let mesh = Mesh::new(points, triangles).colors(colors);
    if lit { mesh.normals(normals) } else { mesh }
}

/// A village on its ground: every kind of piece a model holds.
fn village(d: &mut Draw3d<'_>) {
    d.no_stroke().fill(Color::WHITE).mesh(&Arc::new(hills(48, 12.0, true)));
    let house = Model3d::record(|d| {
        d.no_stroke()
            .fill(Color::from_hex(0xd8c8a8))
            .block([0.0, 0.8, 0.0], [1.6, 1.6, 1.2]);
        d.fill(Color::from_hex(0xb4553c))
            .block([0.0, 2.0, 0.0], [1.8, 0.8, 1.4])
            .taper(1.0);
    });
    for (x, z) in [(-3.0, -2.0), (0.0, -3.0), (3.5, 1.0)] {
        d.model(&house).at([x, 0.2, z]);
        d.fill(Color::from_hex(0x3f7a4a)).sphere([x + 1.6, 1.0, z], World(0.6));
    }
    d.fill(teal()).capsule([-2.0, 0.7, 3.0], [1.0, 1.2, 4.0], World(0.5));
    d.fill(orange()).sphere([4.0, 2.0, -4.0], Px(6.0));
    d.no_fill()
        .stroke(Stroke::world(0.5).at_least(3.0).color(Color::from_hex(0xece4d0)))
        .polyline(&[[-6.0, 0.6, 0.5], [-1.0, 0.6, 0.0], [2.0, 0.6, 2.5], [6.0, 0.6, 3.0]]);
    d.stroke(Stroke::px(2.0).color(Color::WHITE).dash(Px(6.0), Px(4.0)))
        .ring([0.0, 1.0, 0.0], World(4.0));
    d.stroke(Stroke::px(1.0).color(Color::BLACK))
        .fill(Color::from_hex(0x6ca8ff).with_alpha(0.5))
        .block([-4.5, 1.0, 3.5], [1.5, 2.0, 1.5]);
    d.stroke(Stroke::px(2.0).color(orange()))
        .arrow([4.0, 0.5, 4.0], [4.0, 4.0, 4.0], Px(9.0));
    d.no_stroke().fill(Color::WHITE).disc([0.0, 5.0, 0.0], Px(4.0));
}

/// Models as they are, flattened, raised by half, grown, turned, faded and cut by the near plane, with the view's own shapes
/// before, among and after them; and meshes of the view's own, one of them translucent.
#[test]
fn models_and_meshes_draw_what_the_cpu_draws() {
    let Some(mut gpu) = gpu() else { return };
    let mut doc = Document::from_html("views3d-models.html", PAGE);
    doc.update(VIEW);
    let [a, b, c] = ["a", "b", "c"].map(|id| doc.element_by_id(id).unwrap());
    let village = Model3d::record(village);
    let leaning = Model3d::record(|d| {
        d.model(&village)
            .turn([0.0, 1.0, 0.0], 35.0)
            .turn([1.0, 0.0, 0.0], 25.0)
            .stretch([0.5; 3]);
    });
    let plain = Arc::new(hills(6, 40.0, false));
    let glass = Arc::new(hills(48, 14.0, true));
    for (yaw, pitch, rise) in [(30.0, 40.0, 0.02), (100.0, 89.9, 0.02), (150.0, 25.0, 0.5)] {
        for v in [a, b, c] {
            let near = if v == c { 14.0 } else { 0.1 };
            doc.set_camera3d(v, Camera::orbit([0.0; 3], yaw, pitch, 34.0).fov_deg(40.0).near(near));
            doc.draw3d(v, |d| {
                d.fill(Color::from_hex(0x3c4a52)).mesh(&plain);
                d.no_fill()
                    .stroke(Stroke::px(3.0).color(teal()))
                    .segment([-14.0, 2.0, 0.0], [14.0, 2.0, 0.0]);
                d.model(&village).at([-7.0, 3.0, 0.0]).stretch([1.0, rise, 1.0]);
                d.stroke(Stroke::px(3.0).color(orange()))
                    .segment([-14.0, 5.0, 2.0], [14.0, 5.0, 2.0]);
                d.model(&village).at([7.0, 3.0, 2.0]).fade(0.4);
                d.model(&village).at([4.0, 3.0, -11.0]).stretch([0.5, 0.8, 0.5]);
                d.model(&village).at([4.0, 3.0, -11.0]).fade(0.0);
                // Turned, over on its side, and turned within a model that's flattened.
                d.model(&village)
                    .at([-4.0, 3.0, 11.0])
                    .turn([0.2, 1.0, 0.1], 70.0)
                    .stretch([0.6, 0.9, 0.4]);
                d.model(&leaning).at([10.0, 4.0, 11.0]).stretch([1.0, rise, 0.7]);
                d.no_stroke()
                    .fill(Color::from_hex(0x6ca8ff).with_alpha(0.5))
                    .mesh(&glass);
            });
        }
        doc.update(VIEW);
        for scale in [1.0, 2.0] {
            compare3d(&format!("models3d-{yaw}"), &mut doc, &mut gpu, VIEW, scale);
        }
    }
}

/// Lines that solids hide are dashed where they're behind one and unbroken inside one, whatever the solid is: a block, a ball,
/// a cut cone, a model's, one that's faded, and ground that has no inside.
fn hiding(d: &mut Draw3d<'_>, model: &Model3d, ground: &Arc<Mesh>) {
    d.no_stroke().fill(Color::from_hex(0x3c4a52)).mesh(ground);
    d.fill(teal()).block([-6.0, 2.0, 0.0], [3.0, 3.0, 3.0]);
    d.fill(orange()).sphere([-1.5, 2.0, 0.0], World(1.7));
    d.cut_cone([2.5, 0.5, 0.0], [2.5, 3.5, 0.0], [1.6, 0.8]);
    d.model(model).at([6.5, 2.0, 0.0]).turn([0.0, 1.0, 0.0], 30.0);
    d.model(model).at([10.5, 2.0, 0.0]).fade(0.5);
    d.no_fill().stroke(Stroke::px(3.0).color(Color::WHITE));
    // Through them all, behind them all and under the ground.
    d.segment([-9.0, 2.0, 0.0], [13.0, 2.0, 0.0]);
    d.segment([-9.0, 1.2, -4.0], [13.0, 1.2, -4.0]);
    d.segment([-9.0, -1.5, 0.0], [13.0, -1.5, 0.0]);
    d.ring([-1.5, 2.0, 0.0], World(1.2));
    // Its own dashes stay as they are in both.
    d.stroke(Stroke::px(3.0).color(Color::WHITE).dash(Px(12.0), Px(4.0)));
    d.segment([-9.0, 2.8, 0.0], [13.0, 2.8, 0.0]);
    d.segment([-9.0, 2.6, -4.0], [13.0, 2.6, -4.0]);
}

#[test]
fn hidden_lines_are_dashed_behind_solids_and_not_inside() {
    let Some(mut gpu) = gpu() else { return };
    let mut doc = Document::from_html("views3d-hidden.html", PAGE);
    doc.update(VIEW);
    let [a, b, c] = ["a", "b", "c"].map(|id| doc.element_by_id(id).unwrap());
    let ground = Arc::new(hills(6, 30.0, true).matte());
    let model = Model3d::record(|d| {
        d.no_stroke().fill(orange()).block([0.0; 3], [2.0, 2.4, 2.0]);
        d.fill(teal()).sphere([0.0, 1.4, 0.0], World(0.9));
        d.no_fill()
            .stroke(Stroke::px(2.0).color(Color::BLACK))
            .segment([0.0, -1.0, 0.0], [0.0, 2.0, 0.0]);
    });
    for (yaw, pitch) in [(10.0, 15.0), (160.0, 40.0)] {
        for (v, flat) in [(a, false), (b, true), (c, false)] {
            let look = Camera::orbit([2.0, 1.5, 0.0], yaw, pitch, 26.0).fov_deg(34.0);
            doc.set_camera3d(v, if flat { look.orthographic(14.0) } else { look });
            doc.draw3d(v, |d| hiding(d, &model, &ground));
        }
        doc.update(VIEW);
        for scale in [1.0, 2.0] {
            compare3d(&format!("hidden3d-{yaw}"), &mut doc, &mut gpu, VIEW, scale);
        }
    }
}

/// A faded model's blocks show what's behind the model through them, not their own far sides: big ones, tapered, turned,
/// stretched, mirrored and put inside out, so a side that shows is most of the picture.
#[test]
fn faded_blocks_hide_their_far_sides() {
    let Some(mut gpu) = gpu() else { return };
    let mut doc = Document::from_html("views3d-faded.html", PAGE);
    doc.update(VIEW);
    let [a, b, c] = ["a", "b", "c"].map(|id| doc.element_by_id(id).unwrap());
    let house = Model3d::record(|d| {
        d.no_stroke().fill(Color::WHITE).block([0.0, 1.0, 0.0], [4.0, 2.0, 3.0]);
        d.fill(orange()).block([0.0, 3.0, 0.0], [4.4, 2.0, 3.4]).taper(0.6);
        d.fill(teal())
            .block([0.0, 4.6, 0.0], [2.0, 1.2, 2.0])
            .along([1.0, 0.0, 1.0], [0.0, -1.0, 0.0]);
    });
    // No highlight on the ground, which the CPU lights at its corners alone.
    let ground = Arc::new(hills(2, 12.0, true).matte());
    for (yaw, stretch) in [(20.0, [1.0; 3]), (110.0, [1.6, 0.7, 1.1]), (250.0, [-1.0, 1.0, 1.3])] {
        for v in [a, b, c] {
            doc.set_camera3d(v, Camera::orbit([0.0, 2.0, 0.0], yaw, 35.0, 11.0).fov_deg(42.0));
            doc.draw3d(v, |d| {
                d.no_stroke().fill(Color::from_hex(0x3c6a42)).mesh(&ground);
                d.model(&house).turn([0.0, 1.0, 0.0], 15.0).stretch(stretch).fade(0.5);
            });
        }
        let frame = doc.frame(VIEW);
        let cpu = doc.render(&frame, 1.0);
        let list = frame.display_list.scaled(1.0);
        let drawn = (gpu.renderer).render_image(&gpu.device, &gpu.queue, &list, doc.engine_mut());
        check_within(&format!("faded3d-{yaw}"), &cpu, &drawn, 1.0, 0.01, Some(0.5));
    }
}

/// A faded model is its near side alone: a ball before its own wall shows what's behind the model, not the wall, and so does
/// the wall before the ball.
#[test]
fn a_faded_models_shapes_hide_each_other() {
    let Some(mut gpu) = gpu() else { return };
    let mut doc = Document::from_html("views3d-near-side.html", PAGE);
    doc.update(VIEW);
    let [a, b, c] = ["a", "b", "c"].map(|id| doc.element_by_id(id).unwrap());
    for (yaw, name) in [(0.0, "ball"), (180.0, "wall")] {
        // Lit from the far side, so that a shape is one color where it's seen and only edges may differ.
        let away = if yaw == 0.0 { -0.9 } else { 0.9 };
        let shapes = Model3d::record(|d| {
            d.light([0.0, -0.42, away]).no_stroke();
            d.fill(Color::WHITE).block([0.0, 2.0, -2.0], [7.0, 4.0, 0.6]);
            d.fill(teal()).sphere([0.0, 2.6, 1.0], World(2.0));
        });
        for v in [a, b, c] {
            doc.set_camera3d(v, Camera::orbit([0.0, 2.0, 0.0], yaw, 25.0, 11.0).fov_deg(42.0));
            doc.draw3d(v, |d| {
                d.model(&shapes).fade(0.6);
            });
        }
        let frame = doc.frame(VIEW);
        let cpu = doc.render(&frame, 1.0);
        let list = frame.display_list.scaled(1.0);
        let drawn = (gpu.renderer).render_image(&gpu.device, &gpu.queue, &list, doc.engine_mut());
        check_within(&format!("near-side3d-{name}"), &cpu, &drawn, 1.0, 0.01, Some(0.5));
    }
}

/// Ground of voxels, more than a chunk across, with a cave under it and walls round it.
fn ground() -> Voxels {
    let mut v = Voxels::new([48, 20, 40], 0.25).at([-6.0, -3.0, -5.0]).walls(true);
    v.fill(|[x, y, z]| {
        let depth = (x * 0.9).sin() * 0.6 + (z * 0.8).cos() * 0.5 - y;
        let color = if depth < 0.5 { 0x6f9a4a } else { 0x8a6a48 };
        Voxel::new(depth, Color::from_hex(color))
    });
    v.dig([0.0, -0.8, 5.0], 1.8);
    v.build([2.5, 1.0, -1.0], 1.2, Color::from_hex(0x9a9488));
    v
}

/// Voxels, whole, faded, turned and cut by the near plane, and a matte mesh that lets light through.
#[test]
fn voxels_draw_what_the_cpu_draws() {
    let Some(mut gpu) = gpu() else { return };
    let mut doc = Document::from_html("views3d-voxels.html", PAGE);
    doc.update(VIEW);
    let [a, b, c] = ["a", "b", "c"].map(|id| doc.element_by_id(id).unwrap());
    let ground = ground();
    let cloth = Arc::new(hills(48, 10.0, true).matte());
    for (yaw, pitch) in [(20.0, 30.0), (140.0, 60.0)] {
        for v in [a, b, c] {
            let near = if v == c { 13.0 } else { 0.1 };
            doc.set_camera3d(v, Camera::orbit([0.0; 3], yaw, pitch, 20.0).fov_deg(42.0).near(near));
            doc.draw3d(v, |d| {
                d.light([0.5, 0.8, 0.6]);
                d.voxels(&ground);
                d.voxels(&ground)
                    .at([9.0, 1.0, -3.0])
                    .turn([0.0, 1.0, 0.0], 40.0)
                    .stretch([0.4; 3])
                    .fade(0.5);
                d.no_stroke()
                    .fill(Color::from_hex(0x6ca8ff).with_alpha(0.5))
                    .mesh(&cloth);
            });
        }
        doc.update(VIEW);
        for scale in [1.0, 2.0] {
            compare3d(&format!("voxels3d-{yaw}"), &mut doc, &mut gpu, VIEW, scale);
        }
    }
}

/// Ground dug and built on frame after frame, patched over the frame before, draws what a fresh build does.
#[test]
fn dug_voxels_patch_their_view() {
    let Some(mut gpu) = gpu() else { return };
    let mut doc = Document::from_html("views3d-dig.html", PAGE);
    doc.update(VIEW);
    let a = doc.element_by_id("a").unwrap();
    doc.set_camera3d(a, Camera::orbit([0.0; 3], 20.0, 40.0, 18.0).fov_deg(42.0));
    let mut ground = ground();
    let mut list: Option<ruin::paint::DisplayList> = None;
    let mut patched = 0;
    for i in 0..5 {
        // Where the pointer is over the ground, near the middle of the view.
        if let Some([eye, way]) = doc.ray3d(a, 100.0 + 12.0 * i as f32, 90.0) {
            let at = ground.hit(eye, way).expect("the ground is there").at;
            match i % 2 {
                0 => ground.build(at, 0.9, orange()),
                _ => ground.dig(at, 1.1),
            }
        }
        doc.draw3d(a, |d| {
            d.voxels(&ground);
        });
        let damage = doc.update(VIEW);
        let frame = doc.current().unwrap().clone();
        match (&mut list, damage) {
            (Some(list), ruin::document::Damage::Paint(ranges)) => {
                list.patch_scaled(&frame.display_list, &ranges, 1.0);
                patched += usize::from(
                    gpu.renderer
                        .patch(&gpu.device, &gpu.queue, list, &ranges, doc.engine_mut()),
                );
            }
            (list, _) => {
                let l = list.insert(frame.display_list.scaled(1.0));
                gpu.renderer.prepare(&gpu.device, &gpu.queue, l, doc.engine_mut());
            }
        }
        let list = list.as_ref().unwrap();
        let size = (list.size.0.ceil() as u32, list.size.1.ceil() as u32);
        let dug = gpu.renderer.capture(&gpu.device, &gpu.queue, size);
        let mut fresh = gpu.renderer.sibling();
        fresh.prepare(&gpu.device, &gpu.queue, list, doc.engine_mut());
        let built = fresh.capture(&gpu.device, &gpu.queue, size);
        assert_within_rounding(&format!("dig {i}"), &built, &dug);
    }
    assert!(patched >= 3, "{patched} edits patched");
}

/// A camera gliding over ground bigger than the view, as a map's does: each move is patched over the frame before
/// (the view's image drawn again into its texture), drawing what a fresh build and the CPU draw.
#[test]
fn a_gliding_camera_patches_its_view() {
    let Some(mut gpu) = gpu() else { return };
    let mut doc = Document::from_html("views3d-glide.html", PAGE);
    doc.update(VIEW);
    let c = doc.element_by_id("c").unwrap();
    let ground = |d: &mut Draw3d<'_>| {
        d.no_stroke().fill(Color::from_hex(0x242f37)).polygon(&[
            [-30.0, 0.0, -20.0],
            [25.0, 0.0, -24.0],
            [32.0, 0.0, 10.0],
            [4.0, 0.0, 6.0],
            [-6.0, 0.0, 26.0],
            [-34.0, 0.0, 18.0],
        ]);
        d.no_fill()
            .stroke(Stroke::world(1.6).color(Color::from_hex(0x3a4852).with_alpha(0.7)))
            .polygon(&[
                [-20.0, 0.0, -10.0],
                [20.0, 0.0, -12.0],
                [18.0, 0.0, 14.0],
                [-18.0, 0.0, 12.0],
            ]);
    };
    let scale = 2.0;
    let mut list: Option<ruin::paint::DisplayList> = None;
    let mut patched = 0;
    for (i, x) in [0.0, 0.37, 1.9, 4.25, 4.5].into_iter().enumerate() {
        doc.set_camera3d(c, Camera::orbit([x, 0.0, x * 0.4], -16.0, 56.0, 40.0).fov_deg(36.0));
        doc.draw3d(c, ground);
        let damage = doc.update(VIEW);
        let frame = doc.current().unwrap().clone();
        match (&mut list, damage) {
            (Some(list), ruin::document::Damage::Paint(ranges)) => {
                list.patch_scaled(&frame.display_list, &ranges, scale);
                patched += usize::from(
                    gpu.renderer
                        .patch(&gpu.device, &gpu.queue, list, &ranges, doc.engine_mut()),
                );
            }
            (list, _) => {
                let l = list.insert(frame.display_list.scaled(scale));
                gpu.renderer.prepare(&gpu.device, &gpu.queue, l, doc.engine_mut());
            }
        }
        let list = list.as_ref().unwrap();
        let size = (list.size.0.ceil() as u32, list.size.1.ceil() as u32);
        let glided = gpu.renderer.capture(&gpu.device, &gpu.queue, size);
        let mut fresh = gpu.renderer.sibling();
        fresh.prepare(&gpu.device, &gpu.queue, list, doc.engine_mut());
        let built = fresh.capture(&gpu.device, &gpu.queue, size);
        assert_within_rounding(&format!("glide {i}"), &built, &glided);
        let cpu = doc.render(&frame, scale);
        check_within(
            &format!("views3d-glide{i}"),
            &cpu,
            &glided,
            scale,
            MAX_OFF_3D,
            Some(MAX_MEAN_3D),
        );
    }
    assert!(patched >= 3, "{patched} moves patched");
}

/// Solids at the same depth show the first of them drawn, as a fresh view draws them, whatever the view drew
/// before: balls drawn in the same places as balls of another color, after a frame of only the second color.
#[test]
fn solids_at_the_same_depth_draw_as_a_fresh_view_does() {
    let Some(mut gpu) = gpu() else { return };
    let mut doc = Document::from_html("views3d-ties.html", PAGE);
    doc.update(VIEW);
    let a = doc.element_by_id("a").unwrap();
    doc.set_camera3d(a, Camera::orbit([0.0; 3], 30.0, 35.0, 22.0).fov_deg(40.0));
    let (red, blue) = (Color::from_hex(0xe0402c), Color::from_hex(0x2c64e0));
    let mut list: Option<ruin::paint::DisplayList> = None;
    for colors in [&[blue][..], &[red, blue]] {
        doc.draw3d(a, |d| {
            d.no_stroke();
            for &color in colors {
                d.fill(color);
                for i in 0..9 {
                    let at = [(i % 3) as f32 * 4.0 - 4.0, 0.0, (i / 3) as f32 * 4.0 - 4.0];
                    d.sphere(at, World(1.5));
                }
            }
        });
        let damage = doc.update(VIEW);
        let frame = doc.current().unwrap().clone();
        match (&mut list, damage) {
            (Some(list), ruin::document::Damage::Paint(ranges)) => {
                list.patch_scaled(&frame.display_list, &ranges, 1.0);
                gpu.renderer
                    .patch(&gpu.device, &gpu.queue, list, &ranges, doc.engine_mut());
            }
            (list, _) => {
                let l = list.insert(frame.display_list.scaled(1.0));
                gpu.renderer.prepare(&gpu.device, &gpu.queue, l, doc.engine_mut());
            }
        }
        let list = list.as_ref().unwrap();
        let size = (list.size.0.ceil() as u32, list.size.1.ceil() as u32);
        let drawn = gpu.renderer.capture(&gpu.device, &gpu.queue, size);
        let mut fresh = gpu.renderer.sibling();
        fresh.prepare(&gpu.device, &gpu.queue, list, doc.engine_mut());
        let built = fresh.capture(&gpu.device, &gpu.queue, size);
        let name = format!("{} colors", colors.len());
        assert_within_rounding(&name, &built, &drawn);
        // The middle ball, at the middle of the view: the first color drawn.
        let at = (95 * drawn.width as usize + 120) * 4;
        let rgb = &drawn.pixels[at..at + 3];
        assert_eq!(rgb[0] > rgb[2], colors[0] == red, "{name}: rgb {rgb:?}");
    }
}
