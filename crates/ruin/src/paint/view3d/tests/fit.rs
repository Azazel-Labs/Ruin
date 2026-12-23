//! Cameras that keep something in view: what they keep, drawn, fills the view's box and stays inside its margin.

use super::super::scene::{Scene, Shape, Transform};
use super::*;

const WIDE: Rect = Rect {
    x: 0.0,
    y: 0.0,
    w: 300.0,
    h: 160.0,
};
const TALL: Rect = Rect {
    x: 0.0,
    y: 0.0,
    w: 120.0,
    h: 260.0,
};

fn size(r: Rect) -> [f32; 2] {
    [r.w, r.h]
}

/// `shapes` through `camera` once it fits them in `content`, and the box round what's drawn.
fn fitted(camera: Camera, content: Rect, fit: &Fit, f: impl FnOnce(&mut Draw3d<'_>)) -> (View3d, [f32; 4]) {
    let mut v = record(camera, f);
    v.camera = v.camera.fitted(size(content), fit, v.shapes());
    let ink = shot_in(&v, content).ink();
    (v, ink)
}

/// Whether `ink` is inside `content` by `margin`, touching it on two facing sides and in the middle between the
/// others, within `slack` pixels.
fn fills(ink: [f32; 4], content: Rect, margin: f32, slack: f32) {
    let [l, t] = [ink[0] - margin, ink[1] - margin];
    let [r, b] = [content.w - margin - ink[2], content.h - margin - ink[3]];
    let near = |v: f32| v.abs() <= slack;
    assert!([l, t, r, b].iter().all(|v| *v >= -slack), "cut off: {ink:?}");
    assert!((near(l) && near(r)) || (near(t) && near(b)), "room left: {ink:?}");
    assert!(near(l - r) && near(t - b), "off the middle: {ink:?}");
}

fn distance(c: &Camera) -> f32 {
    len(piece::sub(c.target, c.eye))
}

/// From all round, above and below, never edge on to the ground: a disc seen so covers no pixels.
fn turns() -> impl Iterator<Item = (f32, f32)> {
    [-60.0, -30.0, 12.0, 25.0, 80.0]
        .into_iter()
        .flat_map(|pitch| (0..5).map(move |i| (i as f32 * 71.0, pitch)))
}

#[test]
fn the_whole_scene_fills_the_view_from_any_side_in_any_shape_of_box() {
    for content in [WIDE, TALL, BOX] {
        for (yaw, pitch) in turns() {
            let camera = Camera::orbit([300.0, 5.0, -80.0], yaw, pitch, 3.0).fov_deg(50.0);
            let fit = Fit::scene().margin(Px(12.0));
            let (_, ink) = fitted(camera, content, &fit, |d| {
                d.no_stroke().fill(Color::WHITE);
                d.block([4.0, 1.0, 2.0], [6.0, 2.0, 3.0]);
                d.sphere([-3.0, 3.0, 0.0], World(1.5));
                d.capsule([0.0, 0.0, 0.0], [0.0, 5.0, -4.0], World(0.5));
                d.disc([0.0; 3], World(5.0));
            });
            fills(ink, content, 12.0, 1.6);
        }
    }
}

#[test]
fn lines_and_dots_are_fitted_by_their_size_on_screen() {
    let fit = Fit::scene().margin(Px(0.0));
    let (_, ink) = fitted(front(), WIDE, &fit, |d| {
        d.no_stroke().fill(Color::WHITE);
        d.disc([-8.0, 0.0, 0.0], Px(20.0)).facing_camera();
        d.disc([8.0, 0.0, 0.0], Px(20.0)).facing_camera();
    });
    fills(ink, WIDE, 0.0, 1.1);
    // A thick line counts to its edge, and a ring facing the camera to its sides.
    let (_, ink) = fitted(front(), WIDE, &fit, |d| {
        d.stroke(Stroke::px(10.0));
        d.ring([0.0; 3], World(40.0)).facing_camera();
    });
    fills(ink, WIDE, 0.0, 1.1);
}

#[test]
fn a_margin_is_in_pixels_a_share_of_the_view_or_the_scene() {
    let ball = |fit: Fit| {
        fitted(front(), BOX, &fit, |d| {
            d.no_stroke().fill(Color::WHITE).sphere([0.0; 3], World(2.0));
        })
    };
    fills(ball(Fit::scene().margin(Px(30.0))).1, BOX, 30.0, 1.1);
    fills(ball(Fit::scene().margin(View(0.1))).1, BOX, 20.0, 1.1);
    fills(ball(Fit::scene()).1, BOX, 10.0, 1.1);
    // A ball of 2 with 2 units round it is fitted as a ball of 4.
    let (a, _) = ball(Fit::scene().margin(World(2.0)));
    let (b, _) = ball(Fit::sphere([0.0; 3], 4.0).margin(Px(0.0)));
    assert!((distance(&a.camera) - distance(&b.camera)).abs() < 1e-3);
}

#[test]
fn a_steady_camera_stays_as_far_off_all_the_way_round() {
    let mut far: Option<f32> = None;
    for (yaw, pitch) in turns() {
        let camera = Camera::orbit([0.0; 3], yaw, pitch, 1.0);
        let (v, ink) = fitted(camera, TALL, &Fit::scene().steady().margin(Px(4.0)), |d| {
            d.no_stroke().fill(Color::WHITE).block([1.0, 2.0, 3.0], [9.0, 1.0, 2.0]);
        });
        let d = distance(&v.camera);
        assert!((d - *far.get_or_insert(d)).abs() < 1e-3 * d);
        let c = v.camera.target;
        assert!(
            [1.0, 2.0, 3.0].iter().zip(c).all(|(a, b)| (a - b).abs() < 1e-3),
            "{c:?}"
        );
        assert!(ink[0] >= 3.0 && ink[1] >= 3.0 && ink[2] <= TALL.w - 3.0 && ink[3] <= TALL.h - 3.0);
    }
}

#[test]
fn balls_boxes_points_and_shapes_are_kept_without_being_drawn() {
    let camera = Camera::orbit([0.0; 3], 35.0, 30.0, 1.0);
    let at = |fit: Fit| camera.fitted(size(WIDE), &fit, &[]);
    let same = |a: Camera, b: Camera| {
        let off = len(piece::sub(a.eye, b.eye));
        assert!(off < 1e-3 * distance(&a), "{a:?} {b:?}");
    };
    let corners: Vec<Vec3> = piece::CUBE.iter().map(|c| [c[0] * 3.0, c[1], c[2] * 2.0]).collect();
    same(at(Fit::block([0.0; 3], [6.0, 2.0, 4.0])), at(Fit::points(&corners)));
    same(
        at(Fit::sphere([1.0; 3], 2.0)),
        at(Fit::shape(Shape::sphere([1.0; 3], World(2.0)))),
    );
    let ends = [[-4.0, 0.0, 0.0], [4.0, 1.0, 0.0]];
    let balls = ends.map(|e| Shape::sphere(e, World(0.5)));
    same(
        at(Fit::shape(Shape::capsule(ends[0], ends[1], World(0.5)))),
        at(Fit::shapes(balls)),
    );
}

#[test]
fn a_scene_node_is_kept_alone_where_its_groups_put_it() {
    let mut scene = Scene::new();
    scene.add(Shape::sphere([0.0; 3], World(50.0)));
    let group = scene.add(Shape::group());
    scene.set_transform(group, Transform::translate([100.0, 0.0, 0.0]).scale(2.0));
    let ball = scene.add_to(group, Shape::sphere([0.0, 3.0, 0.0], World(1.0))).unwrap();
    for node in [group, ball] {
        let mut part = View3d::new(front());
        part.add(|d| scene.record_node(node, d, &|_| None));
        assert_eq!(part.shapes().len(), 1);
        let fit = Fit::node(node).margin(Px(0.0));
        assert_eq!(fit.kept_node(), Some(node));
        // The stroke round it, a pixel wide, is left out here.
        part.shapes_mut()[0].stroke = None;
        let c = front().fitted(size(BOX), &fit, part.shapes());
        assert!(len(piece::sub(c.target, [100.0, 6.0, 0.0])) < 1e-3, "{c:?}");
        // Touching the edges, 45 degrees up from the axis.
        assert!((distance(&c) - 2.0 * std::f32::consts::SQRT_2).abs() < 1e-3);
    }
}

#[test]
fn a_zoom_comes_nearer_and_the_near_plane_never_cuts_what_is_kept() {
    let ball = Fit::sphere([0.0; 3], 2.0);
    let fits = front().fitted(size(BOX), &ball, &[]);
    let near = front().fitted(size(BOX), &ball.clone().zoom(2.0), &[]);
    assert!((distance(&fits) / distance(&near) - 2.0).abs() < 1e-4);
    assert_eq!(ball.clone().zoom(f32::NAN), ball);
    // A near plane halfway to the target would cut the ball in front.
    let c = front().near(9.0).fitted(size(BOX), &ball, &[]);
    assert!(c.near < distance(&c) - 2.0 && c.near > 0.0, "{c:?}");
}

#[test]
fn what_cannot_be_fitted_leaves_the_camera_and_a_point_keeps_its_distance() {
    let c = front();
    assert_eq!(c.fitted(size(BOX), &Fit::scene(), &[]), c, "nothing drawn");
    assert_eq!(c.fitted([0.0, 100.0], &Fit::sphere([0.0; 3], 1.0), &[]), c, "no size");
    assert_eq!(
        c.fitted(size(BOX), &Fit::sphere([f32::NAN; 3], 1.0), &[]),
        c,
        "not a place"
    );
    let p = c.fitted(size(BOX), &Fit::points(&[[3.0, 4.0, 5.0]]), &[]);
    assert!(len(piece::sub(p.target, [3.0, 4.0, 5.0])) < 1e-3, "{p:?}");
    assert!((distance(&p) - 10.0).abs() < 1e-3);
}
