//! What the visualizers draw and answer.

use super::super::math::{add, cross, distance, dot, length, scale, sub, unit};
use super::super::tests::{BOX, GREEN, RED, front, record, shot, with_text};
use super::super::{Camera, Geometry, Mesh, Orbit, Transform, View3d};
use super::*;
use ruin_css::Change;

mod curves;
mod many;

fn near(a: Vec3, b: Vec3) -> bool {
    distance(a, b) < 1e-3
}

/// Whether anything's drawn within `px` pixels of where `point` is on the screen.
fn drawn_at(view: &View3d, point: Vec3, px: i32) -> bool {
    let at = view.project(BOX, point).unwrap();
    let s = shot(view);
    (-px..=px).any(|x| (-px..=px).any(|y| s.alpha(at[0] + x as f32, at[1] + y as f32) > 0.2))
}

#[test]
fn a_visualizer_leaves_how_shapes_are_drawn_as_it_was() {
    record(front(), |d| {
        let stroke = Stroke::px(3.0).color(RED);
        d.fill(GREEN).stroke(stroke).pick(7);
        d.light_cone(&LightCone::new([0.0; 3], [0.0, -1.0, 0.0], 1.0, 40.0).inner(20.0));
        d.dial(&Dial::new([0.0; 3], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0], 1.0, 50.0));
        d.skeleton(&[[0.0; 3], [1.0; 3]], &[None, Some(0)]);
        d.label([0.0; 3], "a", 12.0);
        d.view_cube(Some(CubeSide::TOP));
        assert_eq!(
            (d.fill, d.stroke, d.pick, d.on_top),
            (Some(GREEN), Some(stroke), Some(7), false)
        );
        assert!(d.shapes.iter().all(|s| s.pick == Some(7)), "all of it is picked as one");
    });
}

#[test]
fn a_light_holds_what_is_in_its_cone() {
    let lamp = LightCone::new([0.0, 3.0, 0.0], [0.0, -2.0, 0.0], 4.0, 90.0);
    assert!(lamp.holds([0.0; 3]) && lamp.holds([2.0, 0.9, 0.0]));
    assert!(!lamp.holds([2.2, 1.0, 0.0]), "past its edge");
    assert!(!lamp.holds([0.0, -1.1, 0.0]), "past its range");
    assert!(!lamp.holds([0.0, 4.0, 0.0]), "behind it");
}

#[test]
fn a_frustum_is_as_wide_as_the_picture_it_sees() {
    let camera = Camera::look_at([0.0; 3], [0.0, 0.0, -1.0]).fov_deg(90.0);
    let seen = Frustum::new(camera, 2.0, 10.0);
    let [a, b, c, d] = seen.picture(3.0).unwrap();
    assert!(near(a, [-6.0, 3.0, -3.0]) && near(b, [6.0, 3.0, -3.0]));
    assert!(near(c, [6.0, -3.0, -3.0]) && near(d, [-6.0, -3.0, -3.0]));
    let flat = Frustum::new(camera.orthographic(2.0), 2.0, 10.0);
    assert!(near(flat.picture(3.0).unwrap()[0], [-2.0, 1.0, -3.0]));
}

#[test]
fn a_spline_goes_through_its_knots() {
    let points = [[0.0; 3], [2.0, 1.0, 0.0], [4.0, 0.0, 1.0], [6.0, 2.0, 0.0]];
    let road = Spline::through(&points);
    for (i, p) in points.iter().enumerate() {
        assert!(near(road.at(i as f32), *p));
    }
    assert_eq!((road.spans(), road.at(-1.0), road.at(9.0)), (3, points[0], points[3]));
    let ring = Spline::round(&points);
    assert_eq!((ring.spans(), ring.at(4.0), ring.at(5.0)), (4, points[0], points[1]));
    // It comes to its first knot the way it leaves it.
    assert!(dot(ring.way(3.9999), ring.way(0.0)) > 0.999);
    assert_eq!(Spline::default().at(0.3), [0.0; 3]);
    assert!(Spline::default().points().is_empty() && Spline::default().steps(1.0).is_empty());
}

#[test]
fn a_knot_added_to_a_spline_leaves_its_shape() {
    for closed in [false, true] {
        let mut road = Spline::through(&[[0.0; 3], [2.0, 1.0, 0.0], [4.0, 0.0, 1.0]]);
        road.closed = closed;
        let was = road.points();
        let t = if closed { 2.4 } else { 1.4 };
        let at = road.at(t);
        let i = road.insert(t).unwrap();
        assert_eq!(i, t as usize + 1);
        assert!(near(road.knots[i].at, at));
        for p in &was {
            assert!(distance(road.at(road.nearest(*p)), *p) < 2e-3, "{p:?}");
        }
    }
}

#[test]
fn a_splines_nearest_place_and_even_steps() {
    let straight = Spline::through(&[[0.0; 3], [10.0, 0.0, 0.0]]);
    let t = straight.nearest([4.0, 3.0, 0.0]);
    assert!(near(straight.at(t), [4.0, 0.0, 0.0]));
    let (t, off) = straight.nearest_to_ray([[7.0, 5.0, 1.0], [0.0, -1.0, 0.0]]);
    assert!(near(straight.at(t), [7.0, 0.0, 0.0]) && (off - 1.0).abs() < 1e-3);
    assert!((straight.length() - 10.0).abs() < 1e-3);
    let steps: Vec<f32> = straight.steps(2.5).iter().map(|t| straight.at(*t)[0]).collect();
    assert_eq!(steps.len(), 5);
    for (i, x) in steps.iter().enumerate() {
        assert!((x - i as f32 * 2.5).abs() < 1e-2, "{steps:?}");
    }
}

#[test]
fn a_knots_other_tangent_follows_the_one_pulled() {
    let knot = Knot::new([0.0; 3], [1.0, 0.0, 0.0]);
    assert_eq!(knot.pull_after([0.0, 2.0, 0.0]).before, [0.0, -2.0, 0.0]);
    let long = Knot {
        tangents: Tangents::Aligned,
        ..knot
    };
    assert_eq!(long.pull_before([0.0, 2.0, 0.0]).after, [0.0, -1.0, 0.0]);
    let free = Knot {
        tangents: Tangents::Free,
        ..knot
    };
    assert_eq!(free.pull_after([0.0, 2.0, 0.0]).before, [-1.0, 0.0, 0.0]);
}

#[test]
fn a_joint_allows_what_is_in_its_cone() {
    let hip = JointLimits::new([0.0; 3], [0.0, -1.0, 0.0], 1.0, 0.0).swing([1.0, 0.0, 0.0], 100.0, 30.0);
    let toward = |side: Vec3, deg: f32| light::off([0.0, -1.0, 0.0], side, deg);
    let (x, z) = ([1.0, 0.0, 0.0], [0.0, 0.0, 1.0]);
    assert!(hip.allows([0.0, -3.0, 0.0]) && !hip.allows([0.0, 1.0, 0.0]));
    assert!(
        hip.allows(toward(x, 99.0)) && !hip.allows(toward(x, 101.0)),
        "past a right angle"
    );
    assert!(hip.allows(toward(z, -29.0)) && !hip.allows(toward(z, 31.0)));
    // Its edge is where it stops.
    for i in 0..16 {
        let edge = hip.edge(i as f32 / 16.0);
        let inside = unit(add(scale(edge, 0.98), [0.0, -0.02, 0.0])).unwrap();
        assert!(hip.allows(inside), "{i}");
        assert!((length(edge) - 1.0).abs() < 1e-4);
    }
    let elbow = JointLimits::new([0.0; 3], [0.0, -1.0, 0.0], 1.0, 0.0).swing(x, 90.0, 0.0);
    assert!(
        elbow.allows(toward(x, 45.0)) && !elbow.allows(toward(z, 5.0)),
        "a hinge"
    );
}

#[test]
fn a_swing_carries_what_is_square_to_the_bone() {
    let (from, to) = ([0.0, -1.0, 0.0], unit([1.0, -1.0, 0.5]).unwrap());
    let side = turn::carried(from, to, [1.0, 0.0, 0.0]);
    assert!(dot(side, to).abs() < 1e-5 && (length(side) - 1.0).abs() < 1e-5);
    assert!(near(turn::carried(from, to, from), to));
    assert!(near(turn::carried(from, from, side), side));
}

#[test]
fn a_dial_fills_the_part_that_is_turned() {
    let v = record(front(), |d| {
        d.no_stroke().fill(GREEN);
        d.dial(&Dial::new([0.0; 3], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0], 1.0, 90.0));
    });
    let s = shot(&v);
    let at = |x: f32, y: f32| {
        let p = v.project(BOX, [x, y, 0.0]).unwrap();
        s.alpha(p[0], p[1])
    };
    assert!(at(0.4, 0.6) > 0.9, "counterclockwise from its zero");
    assert!(
        [(-0.4, 0.6), (-0.4, -0.6), (0.4, -0.6)]
            .iter()
            .all(|p| at(p.0, p.1) < 0.1)
    );
}

#[test]
fn a_rig_draws_a_bone_to_each_joint_from_its_parent() {
    let joints = [[-8.0, 0.0, 0.0], [0.0, 0.0, 0.0], [0.0, 8.0, 0.0]];
    let v = record(front(), |d| {
        d.no_stroke().fill(GREEN).pick(3);
        // A parent that isn't there is none.
        d.skeleton(&joints, &[None, Some(0), Some(1)])
            .skeleton(&joints, &[None, Some(9)]);
    });
    assert!(drawn_at(&v, [-6.6, 0.0, 0.0], 2) && drawn_at(&v, [0.0, 2.0, 0.0], 2));
    assert!(!drawn_at(&v, [-4.0, 4.0, 0.0], 2));
    assert_eq!(v.pick(BOX, v.project(BOX, [-6.6, 0.0, 0.0]).unwrap(), 0.0), Some(3));
}

#[test]
fn a_bones_faces_look_out() {
    let v = record(front(), |d| {
        d.no_stroke().fill(GREEN).bone([0.0, -1.0, 0.0], [0.0, 1.0, 0.0]);
    });
    let Geometry::Mesh { mesh, .. } = &v.shapes()[0].geometry else {
        panic!("a bone is a mesh");
    };
    let middle = [0.0, -0.64, 0.0];
    for t in mesh.triangles() {
        let [a, b, c] = t.map(|i| mesh.points()[i as usize]);
        let n = cross(sub(b, a), sub(c, a));
        assert!(dot(n, sub(a, middle)) > 0.0);
    }
}

#[test]
fn a_lattice_has_points_to_its_ends() {
    let points: Vec<Vec3> = lattice([[0.0; 3], [2.0, 4.0, 6.0]], [3, 1, 2]).collect();
    assert_eq!(points.len(), 6);
    assert_eq!(
        (points[0], points[1], points[5]),
        ([0.0, 2.0, 0.0], [1.0, 2.0, 0.0], [2.0, 2.0, 6.0])
    );
    assert_eq!(lattice([[0.0; 3], [1.0; 3]], [3, 0, 2]).count(), 0);
}

#[test]
fn a_fields_arrows_grow_and_brighten_with_what_they_show() {
    let scale = ColorScale::lines([0.0, 2.0]);
    let v = record(front(), |d| {
        let up = |y: f32| [0.0, y, 0.0];
        d.field(
            [
                ([0.0; 3], up(0.5)),
                ([1.0, 0.0, 0.0], up(2.0)),
                ([2.0, 0.0, 0.0], up(0.0)),
            ],
            &scale,
            0.9,
        );
    });
    let long = |i: usize| match &v.shapes()[i].geometry {
        Geometry::Arrow { ends: [a, b], .. } => distance(*a, *b),
        g => panic!("{g:?}"),
    };
    assert_eq!(v.shapes().len(), 2, "nothing for no wind");
    assert!((long(0) - 0.45).abs() < 1e-4 && (long(1) - 0.9).abs() < 1e-4);
    assert_eq!(v.shapes()[1].stroke.unwrap().color, Color::WHITE);
}

#[test]
fn a_ray_stops_at_what_it_hit() {
    let dashed = |v: &View3d| {
        v.shapes()
            .iter()
            .filter(|s| s.stroke.is_some_and(|s| s.dash.is_some()))
            .count()
    };
    let draw = |hit| {
        record(front(), |d| {
            d.stroke(Stroke::px(2.0).color(GREEN))
                .cast([-1.0, 0.0, 0.0], [1.0, 0.0, 0.0], hit);
        })
    };
    let missed = draw(None);
    let hit = draw(Some(([0.0; 3], [-1.0, 0.0, 0.0])));
    assert_eq!((dashed(&missed), dashed(&hit)), (1, 1));
    assert!(hit.shapes().len() > missed.shapes().len());
}

#[test]
fn a_measured_angle_is_right() {
    // Written with the text it sets, so ask what it's worked out from.
    let v = with_text(front(), |d| {
        d.stroke(Stroke::px(1.0).color(GREEN));
        d.measure_angle([1.0, 0.0, 0.0], [0.0; 3], [0.0, 1.0, 0.0], 0.5);
        d.measure([-1.0, -1.0, 0.0], [1.0, -1.0, 0.0], [0.0, -0.2, 0.0], "2 m");
        // Nowhere to measure to.
        d.measure_angle([0.0; 3], [0.0; 3], [0.0, 1.0, 0.0], 0.5);
    });
    let k = std::f32::consts::FRAC_1_SQRT_2 * 0.5;
    assert!(drawn_at(&v, [k, k, 0.0], 1) && drawn_at(&v, [-0.7, -1.2, 0.0], 1));
    for (u, w, deg) in [
        ([1.0, 0.0, 0.0], [0.0, 0.0, 1.0], 90.0),
        ([1.0, 0.0, 0.0], [-1.0, 0.0, 0.0], 180.0),
        ([1.0, 0.0, 0.0], unit([1.0, 0.001, 0.0]).unwrap(), 0.0573),
    ] {
        assert!((measure::angle(u, w) - deg).abs() < 1e-2, "{deg}");
    }
}

#[test]
fn a_trail_forgets_what_is_older_than_it_keeps() {
    let mut trail = Trail::new(1.0);
    assert_eq!((trail.span(), trail.at(0.0)), (None, None));
    for i in 0..=40 {
        trail.add(i as f32 * 0.1, Transform::translate([i as f32, 0.0, 0.0]));
    }
    let [from, to] = trail.span().unwrap();
    assert!((2.8..=3.0).contains(&from) && to == 4.0, "{from}");
    let x = |t: f32, trail: &Trail| trail.at(t).unwrap().translate[0];
    assert!((x(3.55, &trail) - 35.5).abs() < 1e-3);
    assert_eq!(x(99.0, &trail), 40.0);
    assert_eq!(trail.times(0.5), [3.0, 3.5, 4.0]);
    // Wound back, what came after is gone.
    trail.add(3.45, Transform::translate([0.0; 3]));
    assert_eq!((trail.span().unwrap()[1], x(9.0, &trail)), (3.45, 0.0));
    trail.clear();
    assert_eq!(trail.span(), None);
}

#[test]
fn a_ghost_between_two_places_turns_the_short_way() {
    let mut trail = Trail::new(9.0);
    let turned = |deg: f32| Transform::default().rotate([0.0, 1.0, 0.0], deg);
    trail.add(0.0, turned(170.0));
    trail.add(1.0, turned(190.0));
    let way = trail.at(0.5).unwrap().put([1.0, 0.0, 0.0]);
    assert!(near(way, [-1.0, 0.0, 0.0]), "{way:?}");
}

#[test]
fn a_trail_that_goes_as_fast_all_along_is_few_lines() {
    let mut trail = Trail::new(9.0);
    for i in 0..200 {
        trail.add(i as f32 * 0.01, Transform::translate([i as f32 * 0.01 - 1.0, 0.0, 0.0]));
    }
    let v = record(front(), |d| {
        d.trail(&trail, 3.0, &ColorScale::lines([0.0, 2.0]));
    });
    assert!(v.shapes().len() <= 12, "{}", v.shapes().len());
    assert!(drawn_at(&v, [0.9, 0.0, 0.0], 1) && drawn_at(&v, [0.0; 3], 1));
}

/// A bowl over the square from -1 to 1, and how high it is at each point.
fn bowl() -> (Mesh, Vec<f32>) {
    let mesh = Mesh::sheet([20, 20], |u, v| {
        let (x, z) = (u * 2.0 - 1.0, v * 2.0 - 1.0);
        [x, x * x + z * z, z]
    });
    let high = mesh.points().iter().map(|p| p[1]).collect();
    (mesh, high)
}

#[test]
fn a_sheets_faces_and_normals_look_the_same_way() {
    let flat = Mesh::sheet([2, 3], |u, v| [u, 0.0, v]);
    assert_eq!((flat.points().len(), flat.triangles().len()), (12, 12));
    for t in flat.triangles() {
        let [a, b, c] = t.map(|i| flat.points()[i as usize]);
        let n = cross(sub(b, a), sub(c, a));
        assert!(n[1] > 0.0, "up");
    }
}

#[test]
fn contours_go_round_where_a_surface_is_as_high() {
    let (mesh, high) = bowl();
    let lines = mesh.contours(&high, &[0.25]);
    assert_eq!(lines.len(), 1, "one ring, whole");
    let ring = &lines[0];
    assert_eq!(ring.first(), ring.last());
    assert!(
        ring.iter()
            .all(|p| (p[0].hypot(p[2]) - 0.5).abs() < 0.01 && (p[1] - 0.25).abs() < 1e-5)
    );
    // Past the edge it's in four corners, each with two ends.
    let corners = mesh.contours(&high, &[1.4]);
    assert_eq!(corners.len(), 4);
    assert!(corners.iter().all(|l| l.first() != l.last()));
    assert!(mesh.contours(&high, &[5.0]).is_empty());
    assert!(
        mesh.contours(&high[..3], &[0.25]).is_empty(),
        "nothing where there's no value"
    );
}

#[test]
fn a_ray_finds_what_a_surface_has_where_it_hits() {
    let (mesh, high) = bowl();
    let hit = mesh.hit([[0.5, 4.0, 0.2], [0.0, -2.0, 0.0]]).unwrap();
    assert!((hit.at[1] - 0.29).abs() < 0.01 && (hit.far - (4.0 - hit.at[1]) / 2.0).abs() < 1e-4);
    assert!((hit.value(&high).unwrap() - hit.at[1]).abs() < 1e-5);
    assert_eq!(hit.value(&[]), None);
    assert_eq!(mesh.hit([[0.5, 4.0, 0.2], [0.0, 1.0, 0.0]]), None, "behind it");
    assert_eq!(mesh.hit([[3.0, 4.0, 0.2], [0.0, -1.0, 0.0]]), None);
}

#[test]
fn a_slice_shows_what_is_where_it_cuts() {
    let v = record(front(), |d| {
        let cut = Slice::new([[-8.0; 3], [8.0; 3]], 2).at(0.5);
        d.no_stroke().slice(&cut, &ColorScale::new([-8.0, 8.0]), |p| {
            assert_eq!(p[2], 0.5);
            p[0]
        });
    });
    let s = shot(&v);
    let gray = |x: f32| {
        let p = v.project(BOX, [x, 2.0, 0.5]).unwrap();
        s.at(p[0], p[1])[0]
    };
    assert!(gray(-7.5) < 0.2 && gray(0.0) > 0.6 && gray(7.5) > 0.9);
    // Out of its box it stays on the box's side.
    let far = Slice::new([[-1.0; 3], [1.0; 3]], 0).at(7.0);
    assert_eq!(far.sheet()[0], [1.0, -1.0, -1.0]);
}

#[test]
fn the_grounds_lines_change_with_distance_without_a_jump() {
    let seen = |d: f32| Ground::seen_from([0.0; 3], d);
    assert_eq!(seen(8.0).step, 1.0);
    assert_eq!(seen(100.0).step, 10.0);
    // Just before its step goes up the finest lines are gone, and after it they're as strong as the coarser were.
    let (a, b) = (seen(79.99), seen(80.01));
    assert_eq!((a.step, b.step), (1.0, 10.0));
    assert!(a.minor < 0.01 && b.minor > 0.49);
}

#[test]
fn the_ground_stays_where_it_is_as_the_camera_moves() {
    let down = Camera::orbit([0.0; 3], 0.0, 90.0, 20.0).orthographic(20.0);
    let draw = |x: f32| {
        record(down, |d| {
            d.stroke(Stroke::px(2.0).color(GREEN));
            d.ground(&Ground::new([x, 0.0, 0.0], 1.0));
        })
    };
    let (a, b) = (draw(0.0), draw(0.4));
    for v in [&a, &b] {
        assert!(drawn_at(v, [3.0, 0.0, 2.5], 1) && !drawn_at(v, [3.5, 0.0, 2.5], 2));
    }
}

#[test]
fn a_view_cubes_sides_are_found_where_they_show() {
    let look = Orbit::new([5.0, 1.0, 0.0], 0.0, 0.0, 12.0);
    let cube = ViewCube::new(&look.camera());
    let middle = [BOX.x + BOX.w / 2.0, BOX.y + BOX.h / 2.0];
    assert_eq!(cube.side(BOX, middle), Some(CubeSide::FRONT));
    assert_eq!(cube.side(BOX, [BOX.x + 1.0, BOX.y + 1.0]), None);
    // Each side it says is where, looked at from there, it's in the middle.
    for x in -1..=1 {
        for y in -1..=1 {
            for z in -1..=1 {
                let Some(side) = CubeSide::new([x, y, z].map(|v| v as f32)) else {
                    continue;
                };
                let mut to = look.clone();
                assert_eq!(to.look_from(side, f32::INFINITY).changed(), side != CubeSide::FRONT);
                let there = ViewCube::new(&to.camera());
                assert_eq!(there.side(BOX, middle), Some(side), "{side:?}");
                assert!(dot(sub(to.camera().eye, to.target), side.way()) > 0.0);
            }
        }
    }
}

#[test]
fn a_camera_glides_the_short_way_to_a_side() {
    let mut look = Orbit::new([0.0; 3], 170.0, 20.0, 5.0);
    let mut frames = 0;
    let mut last = look.yaw_deg;
    while look.look_from(CubeSide::LEFT, 1.0 / 60.0) == Change::Changed {
        assert!(look.yaw_deg >= last, "it goes on past 180 to 270, not back round");
        last = look.yaw_deg;
        frames += 1;
    }
    assert!((15..60).contains(&frames), "{frames}");
    assert!((look.yaw_deg.rem_euclid(360.0) - 270.0).abs() < 1e-3 && look.pitch_deg == 0.0);
    // One held above the ground goes as low as it may.
    let mut held = Orbit::new([0.0; 3], 0.0, 20.0, 5.0).pitches(5.0, 80.0);
    _ = held.look_from(CubeSide::RIGHT, f32::INFINITY);
    assert_eq!((held.yaw_deg, held.pitch_deg), (90.0, 5.0));
}

#[test]
fn a_view_cube_names_its_sides() {
    let cube = ViewCube::new(&front());
    let plain = with_text(cube.camera(), |d| {
        d.view_cube(None);
    });
    let mute = record(cube.camera(), |d| {
        d.view_cube(None);
    });
    assert_eq!(plain.shapes().len(), mute.shapes().len() + 6);
}

#[test]
fn a_plot_faces_the_camera_and_leaves_gaps() {
    let camera = Camera::orbit([0.0; 3], 40.0, 20.0, 5.0);
    let values = [0.0, 1.0, f32::NAN, 2.0, 3.0, 1.0];
    let v = record(camera, |d| {
        d.stroke(Stroke::px(2.0).color(GREEN));
        d.plot([0.0; 3], &Plot::new(&values, [2.0, 1.0]), &camera);
    });
    let s = shot(&v);
    // As wide and as high on the screen as it is, in its middle.
    let up = v.project(BOX, [0.0; 3]).unwrap();
    assert!(s.alpha(up[0], up[1] - 20.0) > 0.5 && s.alpha(up[0], up[1] + 6.0) < 0.1);
    let lines = v
        .shapes()
        .iter()
        .filter(|s| matches!(s.geometry, Geometry::Polyline { closed: false, .. }));
    assert_eq!(lines.count(), 2);
    let flat = Plot::new(&[4.0; 3], [1.0, 1.0]);
    assert_eq!(flat.between, [3.0, 5.0]);
}

#[test]
fn nothing_is_drawn_of_what_is_not_a_number() {
    let nan = [f32::NAN, 0.0, 0.0];
    let v = record(front(), |d| {
        d.fill(RED).stroke(Stroke::px(1.0));
        d.light_cone(&LightCone::new(nan, [0.0, 1.0, 0.0], 1.0, 30.0));
        d.dial(&Dial::new([0.0; 3], nan, nan, 1.0, 30.0));
        d.joint(&JointLimits::new(nan, [0.0, 1.0, 0.0], 1.0, 30.0), None);
        d.bone(nan, [0.0; 3]).skeleton(&[nan, nan], &[None, Some(0)]);
        d.ground(&Ground::new(nan, 1.0));
        d.field([(nan, nan)], &ColorScale::lines([0.0, 1.0]), 1.0);
        d.slice(&Slice::new([nan, [1.0; 3]], 1), &ColorScale::new([0.0, 1.0]), |_| 0.0);
        d.spline(&Spline::through(&[nan, nan]));
        d.sweep(nan, nan, 1.0, 0.5);
        d.plot([0.0; 3], &Plot::new(&[], [1.0, f32::NAN]), &front());
    });
    assert!(shot(&v).blank());
}
