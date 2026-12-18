//! 3D views (`Document::draw3d`): rings, arcs, discs, sectors, grids, arrows, dots, lit spheres and capsules, and text projected through their
//! cameras, a floor cut by the near plane, in a plain box and in one turned in perspective, draw what the CPU
//! draws at each scale, and again after their cameras move.
//!
//! Without a GPU the tests say so and pass.

use sprig_document::view3d::{Camera, Color, Draw3d, Px, Stroke, World};
use sprig_document::{Document, Viewport};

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
    // Blocks: a turned crate, a house with a gable roof crossing a capsule, and a translucent one, as paths.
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
            doc.set_camera(v, Camera::orbit([0.0; 3], yaw, pitch, 22.0).fov_deg(40.0));
            doc.draw3d(v, radar);
        }
        doc.set_camera(
            c,
            Camera::orbit([0.0, 0.0, 6.0], yaw - 30.0, 12.0, 6.0)
                .fov_deg(70.0)
                .near(0.5),
        );
        doc.draw3d(c, floor);
        doc.update(VIEW);
        for scale in [1.0, 2.0] {
            compare(&format!("views3d-{yaw}"), &mut doc, &mut gpu, VIEW, scale);
        }
    }
}
