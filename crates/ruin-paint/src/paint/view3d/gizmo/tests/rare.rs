//! The handles of a light, a camera, a curve, a dial, a joint and a slice.

use super::super::super::math::{along, cross, dot, sides};
use super::super::super::show::{Dial, Frustum, JointLimits, Knot, LightCone, Slice, Spline, Tangents};
use super::super::math::beside;
use super::*;

const UP: Vec3 = [0.0, 1.0, 0.0];

/// `way` turned `deg` degrees toward `side`.
fn off(way: Vec3, side: Vec3, deg: f32) -> Vec3 {
    let (s, c) = deg.to_radians().sin_cos();
    add(scale(way, c), scale(side, s))
}

#[track_caller]
pub(super) fn about(a: f32, b: f32) {
    assert!((a - b).abs() < 0.02 * b.abs().max(1.0), "{a} isn't {b}");
}

/// Handles that change `value` through `draw`.
pub(super) fn held<T: Clone, F: FnMut(&mut GizmoFrame<'_, '_, '_>, &mut T) -> Edit<T>>(
    mut value: T,
    mut draw: F,
) -> Own<impl FnMut(&mut GizmoFrame<'_, '_, '_>) -> (Edit<T>, T)> {
    Own::new(move |g| {
        let edit = draw(g, &mut value);
        (edit, value.clone())
    })
}

#[test]
fn a_lights_cone_is_dragged_longer_and_wider() {
    let style = HandleStyle::default();
    let was = LightCone::new([0.0, 2.0, 0.0], [0.0, -1.0, 0.0], 3.0, 60.0).inner(30.0);
    let rim = |side: Vec3, deg: f32| along(was.at, off(was.way, side, deg / 2.0), was.range);
    let u = beside(was.way);

    let mut own = held(was, |g, l| g.light_cone(1, l, &style));
    let (edit, now) = own.drag([0.0, -1.0, 0.0], [0.0, -2.0, 0.0]);
    about(now.range, 4.0);
    assert_eq!((edit.phase, edit.before, now.angle_deg), (Phase::Dragging, was, 60.0));
    let at = own.rig.at([0.0, -2.0, 0.0]);
    let (edit, now) = own.to(at, false);
    assert_eq!(edit.finished(now), Some(was));

    // Each side of its edge widens both.
    for side in [u, scale(u, -1.0), cross(was.way, u)] {
        let mut own = held(was, |g, l| g.light_cone(1, l, &style));
        let (edit, now) = own.drag(rim(side, 60.0), rim(side, 90.0));
        about(now.angle_deg, 90.0);
        assert_eq!((edit.before, now.range, now.inner_deg), (was, 3.0, 30.0));
    }
    // The brightest part stops at the edge, and the edge at it.
    let between = scale(add(u, cross(was.way, u)), std::f32::consts::FRAC_1_SQRT_2);
    let mut own = held(was, |g, l| g.light_cone(1, l, &style));
    about(own.drag(rim(between, 30.0), rim(between, 50.0)).1.inner_deg, 50.0);
    let far = own.rig.at(rim(between, 100.0));
    assert_eq!(own.to(far, true).1.inner_deg, 60.0);
    let mut own = held(was, |g, l| g.light_cone(1, l, &style));
    assert_eq!(own.drag(rim(u, 60.0), rim(u, 8.0)).1.angle_deg, 30.0);
    // Called off, it's what it was.
    assert!(own.rig.gizmos.cancel());
    let (edit, now) = own.frame();
    assert_eq!((edit.phase, now), (Phase::Cancelled, was));
}

#[test]
fn a_cameras_planes_slide_and_stop_at_each_other() {
    let style = HandleStyle::default();
    let camera = Camera::look_at([-2.0, 0.0, 0.0], [1.0, 0.0, 0.0])
        .fov_deg(40.0)
        .near(1.0);
    let was = Frustum::new(camera, 1.5, 4.0).focus(2.5);
    let at = |deep: f32| [-2.0 + deep, 0.0, 0.0];
    let drag = |was: Frustum, a: Vec3, b: Vec3| {
        let mut own = held(was, |g, f| g.frustum(1, f, &style));
        let (edit, now) = own.drag(a, b);
        assert!(edit.phase == Phase::Dragging && edit.before == was);
        now
    };
    about(drag(was, at(4.0), at(5.0)).far, 5.0);
    about(drag(was, at(1.0), at(1.6)).camera.near, 1.6);
    about(drag(was, at(2.5), at(3.1)).focus.unwrap(), 3.1);
    assert_eq!(drag(was, at(4.0), at(1.5)).far, 2.5);
    assert_eq!(drag(was, at(1.0), at(3.5)).camera.near, 2.5);
    assert_eq!(drag(was, at(2.5), at(0.3)).focus, Some(1.0));

    // Its top, and the side of its picture.
    let high = 4.0 * 20f32.to_radians().tan();
    let now = drag(was, [2.0, high, 0.0], [2.0, high * 1.5, 0.0]);
    about(now.camera.fov_deg, 2.0 * (high * 1.5 / 4.0).atan().to_degrees());
    assert_eq!((now.aspect, now.far), (1.5, 4.0));
    let now = drag(was, [2.0, 0.0, high * 1.5], [2.0, 0.0, high * 2.0]);
    about(now.aspect, 2.0);
    // One that sees as much at any distance has a height instead.
    let even = Frustum::new(camera.orthographic(2.0), 1.5, 4.0);
    about(drag(even, [2.0, 1.0, 0.0], [2.0, 1.5, 0.0]).camera.height.unwrap(), 3.0);
}

#[test]
fn a_curves_points_and_tangents_are_dragged() {
    let style = HandleStyle::default();
    let road = Spline::new([
        Knot::new([-3.0, 0.0, 0.0], [1.0, 0.0, 0.0]),
        Knot::new([0.0, 0.0, 1.0], [1.0, 0.0, 0.0]),
        Knot::corner([3.0, 0.0, 0.0]),
    ]);
    let mut own = held(road.clone(), |g, s| g.spline(1, s, Some(UP), &style));
    let (edit, now) = own.drag([0.0, 0.0, 1.0], [0.5, 0.0, -1.0]);
    near(now.knots[1].at, [0.5, 0.0, -1.0]);
    assert_eq!((now.knots[0], now.knots[2]), (road.knots[0], road.knots[2]));
    assert!(edit.changed && edit.before == road);

    // The one across from it goes the other way, as its tangents are.
    for (tangents, across) in [
        (Tangents::Mirrored, [-1.0, 0.0, -1.0]),
        (Tangents::Aligned, [-(0.5f32.sqrt()), 0.0, -(0.5f32.sqrt())]),
        (Tangents::Free, [-1.0, 0.0, 0.0]),
    ] {
        let mut road = road.clone();
        road.knots[1].tangents = tangents;
        let mut own = held(road.clone(), |g, s| g.spline(1, s, Some(UP), &style));
        let (edit, now) = own.drag([1.0, 0.0, 1.0], [1.0, 0.0, 2.0]);
        near(now.knots[1].after, [1.0, 0.0, 1.0]);
        near(now.knots[1].before, across);
        near(now.knots[1].at, [0.0, 0.0, 1.0]);
        assert_eq!(edit.before, road);
    }
    // What's past an open one's ends has no handle; a closed one's has.
    for (closed, phase) in [(false, Phase::Idle), (true, Phase::Hovered)] {
        let road = Spline { closed, ..road.clone() };
        let mut own = held(road, |g, s| g.spline(1, s, None, &style));
        let at = own.rig.at([-4.0, 0.0, 0.0]);
        assert_eq!(own.to(at, false).0.phase, phase);
    }
}

#[test]
fn a_long_curves_last_point_has_a_handle_of_its_own() {
    let style = HandleStyle::default();
    let points: Vec<Vec3> = (0..200).map(|i| [i as f32 * 0.03 - 3.0, 0.0, 0.0]).collect();
    let mut own = held(Spline::through(&points), |g, s| g.spline(1, s, Some(UP), &style));
    let (_, now) = own.drag(points[199], [3.2, 0.0, 1.0]);
    near(now.knots[199].at, [3.2, 0.0, 1.0]);
    near(now.knots[199 - 256 / 3 - 1].at, points[199 - 256 / 3 - 1]);
}

#[test]
fn a_dial_is_turned_from_either_end() {
    let style = HandleStyle::default();
    let was = Dial::new([0.0; 3], UP, [1.0, 0.0, 0.0], 2.0, 40.0).start(20.0);
    let [_, zero, quarter] = was.axes().unwrap();
    let mut own = held(was, |g, d| g.dial(1, d, &style));
    let far = |deg: f32| scale(off(zero, quarter, deg), 2.3);
    let (edit, now) = own.drag(far(60.0), far(130.0));
    about(now.turn_deg, 110.0);
    assert_eq!((now.start_deg, edit.before), (20.0, was));
    // On past a whole turn.
    let mut now = now;
    for i in 1..=8 {
        let at = own.rig.at(far(130.0 + 45.0 * i as f32));
        now = own.to(at, true).1;
    }
    about(now.turn_deg, 470.0);

    let near_in = |deg: f32| scale(off(zero, quarter, deg), 2.0);
    let mut own = held(was, |g, d| g.dial(1, d, &style));
    let now = own.drag(near_in(20.0), near_in(-10.0)).1;
    about(now.start_deg, -10.0);
    about(now.start_deg + now.turn_deg, 60.0);
    // It goes by steps of its own, in degrees.
    let steps = HandleStyle {
        step: Step::By(1000.0),
        turn_step: Step::By(15.0),
        when: StepsWhen::NotHeld,
        ..style
    };
    let mut own = held(was, |g, d| g.dial(1, d, &steps));
    assert_eq!(own.drag(far(60.0), far(92.0)).1.turn_deg, 70.0);
}

#[test]
fn a_joints_limits_are_dragged() {
    let style = HandleStyle::default();
    let was = JointLimits::new([0.0, 1.5, 0.0], [0.0, -1.0, 0.0], 3.0, 40.0)
        .swing([1.0, 0.0, 0.0], 40.0, 25.0)
        .twist(-30.0, 50.0);
    let [way, u, v] = was.axes().unwrap();
    for (k, side) in [(0, u), (0, scale(u, -1.0)), (1, v), (1, scale(v, -1.0))] {
        let rim = |deg: f32| along(was.at, off(way, side, deg), was.length);
        let mut own = held(was, |g, j| g.joint(1, j, None, &style));
        let (edit, now) = own.drag(rim(was.swing_deg[k]), rim(70.0));
        about(now.swing_deg[k], 70.0);
        assert_eq!((now.swing_deg[1 - k], edit.before), (was.swing_deg[1 - k], was));
    }
    // Its twist, where the bone is.
    let bone = off(way, u, 20.0);
    let ([now, zero], mid, r) = was.twisted(Some(bone), [way, u]);
    let quarter = cross(now, zero);
    let end = |deg: f32| along(mid, off(zero, quarter, deg), r);
    let mut own = held(was, |g, j| g.joint(1, j, Some((bone, 0.0)), &style));
    let j = own.drag(end(50.0), end(80.0)).1;
    about(j.twist_deg[1], 80.0);
    assert_eq!(j.twist_deg[0], -30.0);
    // It stops short of the other end.
    let mut own = held(was, |g, j| g.joint(1, j, Some((bone, 0.0)), &style));
    let j = own.drag(end(-30.0), end(70.0)).1;
    assert_eq!(j.twist_deg, [49.0, 50.0]);
    assert!(dot(zero, bone).abs() < 1e-5 && sides(now).len() == 2);
}

#[test]
fn a_slice_is_dragged_by_its_edge_to_the_sides_of_its_box() {
    let style = HandleStyle::default();
    let was = Slice::new([[-2.0, 0.0, -1.0], [2.0, 2.0, 1.0]], 0);
    // Not where its knob is.
    for grip in [[0.0, 1.0, -1.0], [0.0, 1.5, -1.0], [0.0, 2.0, 0.3], [0.0, 0.0, 0.5]] {
        let mut own = held(was, |g, s| g.slice(1, s, &style));
        let to = |x: f32| [x, grip[1], grip[2]];
        let (edit, now) = own.drag(grip, to(1.2));
        about(now.at, 1.2);
        assert_eq!(edit.before, was);
        let at = own.rig.at(to(3.5));
        assert_eq!(own.to(at, true).1.at, 2.0);
    }
}

#[test]
fn what_cannot_be_drawn_has_no_handles() {
    let style = HandleStyle::default();
    let nan = f32::NAN;
    let mut own = Own::new(|g| {
        let mut light = LightCone::new([0.0; 3], [0.0; 3], 3.0, 60.0);
        let mut seen = Frustum::new(Camera::look_at([0.0; 3], [0.0; 3]), 1.5, 4.0);
        let mut dial = Dial::new([0.0; 3], UP, UP, nan, 40.0);
        let mut joint = JointLimits::new([nan; 3], UP, 1.0, 40.0);
        let mut slice = Slice::new([[0.0; 3], [nan; 3]], 7);
        [
            g.light_cone(1, &mut light, &style).phase,
            g.frustum(2, &mut seen, &style).phase,
            g.spline(3, &mut Spline::default(), None, &style).phase,
            g.dial(4, &mut dial, &style).phase,
            g.joint(5, &mut joint, None, &style).phase,
            g.slice(6, &mut slice, &style).phase,
        ]
    });
    let at = own.rig.at([0.0; 3]);
    assert_eq!(own.to(at, false), [Phase::Idle; 6]);
    assert!(own.rig.view.shapes().is_empty());
}
