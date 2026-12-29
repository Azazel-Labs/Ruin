//! What a level editor draws with: a camera turned by hand, shapes as their edges, and how lines, labels and meshes show.

use super::super::math::{distance, dot, sub};
use super::super::orbit::Orbit;
use super::*;

const GREEN: Color = Color {
    r: 0.0,
    g: 1.0,
    b: 0.0,
    a: 1.0,
};

fn near(a: Vec3, b: Vec3) -> bool {
    distance(a, b) < 1e-3
}

#[test]
fn an_orbit_pans_and_zooms_what_is_under_the_pointer() {
    for flat in [false, true] {
        let mut look = Orbit::new([1.0, 2.0, 3.0], 35.0, 20.0, 12.0);
        look.flat = flat;
        let at = |look: &Orbit, p: Vec3| View3d::new(look.camera()).project(BOX, p).unwrap();
        // A point at the target's depth, 30 right of the view's middle and 20 below it.
        let under = |look: &Orbit| {
            let mut to = look.clone();
            _ = to.pan([-30.0, -20.0], BOX.h);
            to.target
        };
        let p = under(&look);
        let was = at(&look, p);
        let close = |a: Point, b: Point| (a[0] - b[0]).abs() < 0.01 && (a[1] - b[1]).abs() < 0.01;
        assert!(
            close(was, [BOX.x + BOX.w / 2.0 + 30.0, BOX.y + BOX.h / 2.0 + 20.0]),
            "{was:?}"
        );
        assert!(look.zoom(2.5, [30.0, 20.0], BOX.h).changed());
        assert!((look.distance - 4.8).abs() < 1e-4);
        assert!(close(at(&look, p), was), "{:?} isn't {was:?}", at(&look, p));
        assert!(look.pan([7.0, -5.0], BOX.h).changed());
        assert!(close(at(&look, p), [was[0] + 7.0, was[1] - 5.0]));
    }
}

#[test]
fn an_orbit_turns_within_its_limits_and_over_the_top_without_a_jump() {
    let mut look = Orbit::new([0.0; 3], 0.0, 25.0, 10.0)
        .pitches(3.0, 88.0)
        .distances(2.0, 20.0);
    // Dragged right, it goes left round the target; dragged down, over it.
    assert!(look.turn([10.0, 10.0]).changed());
    assert_eq!((look.yaw_deg, look.pitch_deg), (-3.0, 28.0));
    assert!(look.turn([0.0, 1000.0]).changed());
    assert_eq!(look.pitch_deg, 88.0);
    assert!(!look.turn([0.0, 10.0]).changed(), "it's as far as it goes");
    assert!(look.zoom(100.0, [0.0; 2], 100.0).changed() && look.distance == 2.0);
    assert!(!look.zoom(f32::NAN, [0.0; 2], 100.0).changed());
    assert!(!look.pan([f32::INFINITY, 0.0], 100.0).changed());
    // Its axes are as good as the same just before straight up and down and there.
    for pitch in [90.0, -90.0f32] {
        let axes = |pitch: f32| Frame3d::axes(&Orbit::new([0.0; 3], 40.0, pitch, 5.0).camera()).unwrap();
        for (a, b) in axes(pitch).iter().zip(axes(pitch * 0.988)) {
            assert!(distance(*a, b) < 0.05, "{a:?} {b:?}");
        }
    }
}

#[test]
fn wire_shapes_are_lines_of_the_right_size() {
    let look = Camera::look_at([0.0, 0.0, 100.0], [0.0; 3]).orthographic(20.0);
    let shape = |f: &dyn Fn(&mut Draw3d<'_>)| {
        record(look, |d| {
            d.fill(GREEN).stroke(Stroke::px(1.0).color(RED)).pick(5);
            f(d);
        })
    };
    let boxed = |v: &View3d, w: f32, h: f32| {
        // 10 pixels a unit, and half a line all round.
        let ink = shot(v).ink();
        let want = [
            BOX.x + BOX.w / 2.0 - w * 5.0,
            BOX.y + BOX.h / 2.0 - h * 5.0,
            BOX.x + BOX.w / 2.0 + w * 5.0,
            BOX.y + BOX.h / 2.0 + h * 5.0,
        ];
        assert!(
            ink.iter().zip(want).all(|(a, b)| (a - b).abs() <= 1.6),
            "{ink:?} isn't {want:?}"
        );
        assert!(v.shapes().iter().all(|s| s.fill.is_none() && s.stroke.is_some()));
        assert!(v.shapes().iter().all(|s| s.pick == Some(5)));
    };
    boxed(&shape(&|d| _ = d.wire_block([0.0; 3], [4.0, 6.0, 2.0])), 4.0, 6.0);
    let turned = Transform::default().rotate([0.0, 0.0, 1.0], 90.0);
    boxed(
        &shape(&|d| _ = d.wire_bounds([[-2.0, -3.0, -1.0], [2.0, 3.0, 1.0]], &turned)),
        6.0,
        4.0,
    );
    boxed(&shape(&|d| _ = d.wire_sphere([0.0; 3], 3.0)), 6.0, 6.0);
    boxed(
        &shape(&|d| _ = d.wire_capsule([0.0, -2.0, 0.0], [0.0, 2.0, 0.0], 1.5)),
        3.0,
        7.0,
    );
    boxed(
        &shape(&|d| _ = d.wire_capsule([-2.0, 0.0, 0.0], [2.0, 0.0, 0.0], 1.5)),
        7.0,
        3.0,
    );
    boxed(
        &shape(&|d| _ = d.wire_cylinder([0.0, -2.0, 0.0], [0.0, 2.0, 0.0], 1.5)),
        3.0,
        4.0,
    );
    boxed(
        &shape(&|d| _ = d.wire_cone([0.0, 2.0, 0.0], [0.0, -2.0, 0.0], 1.5)),
        3.0,
        4.0,
    );
    // One with no length is the ball both ends are, and a cone or cylinder with none is nothing.
    boxed(&shape(&|d| _ = d.wire_capsule([0.0; 3], [0.0; 3], 2.0)), 4.0, 4.0);
    assert!(shape(&|d| _ = d.wire_cone([0.0; 3], [0.0; 3], 2.0)).shapes().is_empty());
    // The fill is as it was.
    let after = shape(&|d| _ = d.wire_sphere([0.0; 3], 1.0).sphere([0.0; 3], World(1.0)));
    assert!(after.shapes().last().unwrap().fill.is_some());
}

#[test]
fn a_frustum_is_what_its_camera_sees() {
    let mut flat = Orbit::new([1.0, 0.0, 2.0], 30.0, 20.0, 5.0);
    flat.flat = true;
    for camera in [
        Camera::orbit([1.0, 0.0, 2.0], 30.0, 20.0, 5.0).fov_deg(50.0),
        flat.camera(),
    ] {
        let corners = wire::frustum(&camera, BOX.w / BOX.h, 1.0, 8.0).unwrap();
        let view = View3d::new(camera);
        for (i, c) in corners.iter().enumerate() {
            let at = view.project(BOX, *c).unwrap();
            let want = [
                if i & 1 == 0 { BOX.x } else { BOX.x + BOX.w },
                if i & 2 == 0 { BOX.y + BOX.h } else { BOX.y },
            ];
            assert!(
                (at[0] - want[0]).abs() < 0.05 && (at[1] - want[1]).abs() < 0.05,
                "{i}: {at:?} {want:?}"
            );
        }
        let depth = |i: usize| {
            let [_, _, forward] = Frame3d::axes(&camera).unwrap();
            dot(sub(corners[i], camera.eye), forward)
        };
        assert!((depth(0) - 1.0).abs() < 1e-3 && (depth(7) - 8.0).abs() < 1e-3);
    }
}

#[test]
fn a_transform_puts_points_and_says_its_degrees() {
    let t = Transform::translate([1.0, 2.0, 3.0])
        .rotate([0.0, 1.0, 0.0], 90.0)
        .scale3([2.0, 1.0, 1.0]);
    assert!(
        near(t.put([1.0, 0.0, 0.0]), [1.0, 2.0, 1.0]),
        "{:?}",
        t.put([1.0, 0.0, 0.0])
    );
    assert!(near(t.way([1.0, 0.0, 0.0]), [0.0, 0.0, -2.0]));
    for want in [[20.0, -70.0, 130.0], [-65.0, 10.0, 0.0], [0.0; 3]] {
        let [x, y, z] = want;
        let t = Transform::default()
            .rotate([0.0, 0.0, 1.0], z)
            .rotate([1.0, 0.0, 0.0], x)
            .rotate([0.0, 1.0, 0.0], y);
        assert!(distance(t.degrees(), want) < 0.01, "{:?} isn't {want:?}", t.degrees());
    }
    let up = Transform::default()
        .rotate([1.0, 0.0, 0.0], 90.0)
        .rotate([0.0, 1.0, 0.0], 30.0);
    assert!(distance(up.degrees(), [90.0, 30.0, 0.0]) < 0.1, "{:?}", up.degrees());
}

#[test]
fn a_mesh_draws_in_its_own_colors_with_no_fill() {
    let corners = [[-3.0, -3.0, 0.0], [3.0, -3.0, 0.0], [0.0, 3.0, 0.0]];
    let plain = Arc::new(Mesh::new(corners.to_vec(), vec![[0, 1, 2]]));
    let colored = Arc::new(Mesh::new(corners.to_vec(), vec![[0, 1, 2]]).colors(vec![GREEN; 3]));
    let middle = [BOX.x + BOX.w / 2.0, BOX.y + BOX.h / 2.0 + 5.0];
    let seen = |mesh: &Arc<Mesh>, fill: Option<Color>| {
        let v = record(front(), |d| {
            d.no_stroke();
            if let Some(c) = fill {
                d.fill(c);
            }
            d.mesh(mesh);
            // What comes after has no fill still.
            if fill.is_none() {
                d.sphere([0.0, 0.0, 3.0], World(1.0));
            }
        });
        let [r, g, b, a] = shot(&v).at(middle[0], middle[1]);
        (r > 0.1, g > 0.1, b > 0.1, a > 0.5)
    };
    assert_eq!(seen(&colored, None), (false, true, false, true));
    assert_eq!(seen(&colored, Some(Color::WHITE)), (false, true, false, true));
    assert_eq!(seen(&plain, None), (false, false, false, false));
    assert_eq!(seen(&plain, Some(RED)), (true, false, false, true));
}

#[test]
fn a_grid_is_not_seen_through_what_stands_on_it() {
    let shown = |f: &dyn Fn(&mut Draw3d<'_>)| {
        let v = record(front(), |d| {
            d.no_stroke().fill(RED).sphere([0.0; 3], World(2.0));
            d.no_fill().stroke(Stroke::px(4.0).color(GREEN));
            f(d);
        });
        shot(&v).at(BOX.x + BOX.w / 2.0, BOX.y + BOX.h / 2.0)[1]
    };
    let grid = |d: &mut Draw3d<'_>| {
        d.grid([-4.0, -4.0, -4.0], [4.0, 0.0, 0.0], [0.0, 4.0, 0.0], [2, 2]);
    };
    let none = shown(&|_| {});
    assert_eq!(shown(&grid), none, "hidden");
    assert!(
        shown(&|d| _ = d.segment([-4.0, 0.0, -4.0], [4.0, 0.0, -4.0])) > none + 0.05,
        "another line shows"
    );
    let through = |d: &mut Draw3d<'_>| {
        d.grid([-4.0, -4.0, -4.0], [4.0, 0.0, 0.0], [0.0, 4.0, 0.0], [2, 2])
            .hidden(0.5);
    };
    assert!(shown(&through) > none + 0.05, "asked to");
}
