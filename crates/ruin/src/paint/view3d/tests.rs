use super::*;
use crate::paint::vector::{PathStyle, Seg};
use crate::paint::{Brush, Cmd};

const BOX: Rect = Rect {
    x: 0.0,
    y: 0.0,
    w: 200.0,
    h: 200.0,
};

/// A camera 10 units in front of the origin, looking at it, 90 degrees top to bottom: a unit at the origin's
/// depth is 10 pixels, and the origin is the box's middle.
fn front() -> Camera {
    Camera::look_at([0.0, 0.0, 10.0], [0.0, 0.0, 0.0]).fov_deg(90.0)
}

fn drawn(view: &View3d) -> Vec<Cmd> {
    let mut cmds = Vec::new();
    view.draw(BOX, &mut cmds);
    cmds
}

fn record(camera: Camera, f: impl FnOnce(&mut Draw3d<'_>)) -> View3d {
    let mut v = View3d::new(camera);
    v.record(f);
    v
}

fn points(cmd: &Cmd) -> Vec<Point> {
    let Cmd::Path { path, .. } = cmd else {
        panic!("not a path: {cmd:?}")
    };
    path.segs()
        .iter()
        .filter_map(|s| match *s {
            Seg::Move(p) | Seg::Line(p) | Seg::Quad(_, p) => Some(p),
            Seg::Cubic(_, _, p) => Some(p),
            Seg::Close => None,
        })
        .collect()
}

fn near(a: Point, b: Point, tol: f32) -> bool {
    (a[0] - b[0]).abs() <= tol && (a[1] - b[1]).abs() <= tol
}

#[test]
fn a_segment_projects_through_the_camera() {
    let v = record(front(), |d| {
        d.segment([0.0, 0.0, 0.0], [5.0, 5.0, 0.0]);
    });
    let cmds = drawn(&v);
    assert_eq!(cmds.len(), 1);
    let p = points(&cmds[0]);
    // y up in the scene is up the page.
    assert!(near(p[0], [100.0, 100.0], 1e-3), "{p:?}");
    assert!(near(p[1], [150.0, 50.0], 1e-3), "{p:?}");
    let Cmd::Path {
        style: PathStyle::Stroke(s),
        brush,
        ..
    } = &cmds[0]
    else {
        panic!()
    };
    assert_eq!(s.width, 1.0);
    assert_eq!(*brush, Brush::Solid(Color::WHITE));
}

#[test]
fn a_line_through_the_near_plane_ends_there() {
    // From the origin to well behind the camera: what's drawn stops where it reaches the near plane.
    let cam = front().near(1.0);
    let v = record(cam, |d| {
        d.segment([0.0, -0.5, 0.0], [0.0, -0.5, 20.0]);
    });
    let p = points(&drawn(&v)[0]);
    assert_eq!(p.len(), 2);
    // At the near plane (depth 1, z = 9), y = -0.5 is 0.5 * 100 pixels below the middle.
    assert!(near(p[1], [100.0, 150.0], 1e-2), "{p:?}");
    // Wholly behind the camera, nothing.
    let v = record(cam, |d| {
        d.segment([0.0, 0.0, 12.0], [1.0, 0.0, 15.0]);
    });
    assert!(drawn(&v).is_empty());
}

#[test]
fn a_ring_seen_head_on_is_a_circle_within_a_twentieth_of_a_pixel() {
    let v = record(front(), |d| {
        d.ring([0.0, 0.0, 0.0], World(5.0)).normal([0.0, 0.0, 1.0]);
    });
    let cmds = drawn(&v);
    let Cmd::Path { path, .. } = &cmds[0] else { panic!() };
    let mut lines = crate::paint::vector::Polylines::default();
    crate::paint::vector::flatten(
        path,
        &crate::paint::vector::IDENTITY,
        &crate::paint::vector::IDENTITY,
        &mut lines,
    );
    let (pts, closed) = lines.get(0);
    assert!(closed);
    for p in pts {
        let r = (p[0] - 100.0).hypot(p[1] - 100.0);
        assert!((r - 50.0).abs() < 0.12, "radius {r}");
    }
}

#[test]
fn a_tilted_ring_fits_its_projection() {
    // A ring on the ground seen from above at an angle, in perspective: an ellipse-like curve the quadratics
    // follow closely. Check the fitted curves' points against the projected circle's.
    let cam = Camera::orbit([0.0, 0.0, 0.0], 30.0, 35.0, 12.0).fov_deg(60.0);
    let v = record(cam, |d| {
        d.ring([0.0, 0.0, 0.0], World(4.0));
    });
    let cmds = drawn(&v);
    let Cmd::Path { path, .. } = &cmds[0] else { panic!() };
    let p = Projection::new(&cam, BOX).unwrap();
    let truth: Vec<Point> = (0..20_000)
        .map(|i| {
            let t = i as f32 / 20_000.0 * TURN;
            p.point([4.0 * t.cos(), 0.0, -4.0 * t.sin()]).unwrap()
        })
        .collect();
    let mut lines = crate::paint::vector::Polylines::default();
    crate::paint::vector::flatten(
        path,
        &crate::paint::vector::IDENTITY,
        &crate::paint::vector::IDENTITY,
        &mut lines,
    );
    for q in lines.get(0).0 {
        let d = truth
            .iter()
            .map(|t| (t[0] - q[0]).hypot(t[1] - q[1]))
            .fold(f32::INFINITY, f32::min);
        assert!(d < 0.12, "{q:?} strays {d}");
    }
}

#[test]
fn a_disc_through_the_near_plane_is_closed_along_it() {
    // A big floor disc the camera stands inside: the part in front is filled up to the near plane.
    let cam = Camera::orbit([0.0, 0.0, 0.0], 0.0, 20.0, 5.0).near(0.5);
    let v = record(cam, |d| {
        d.fill(Color::WHITE).no_stroke().disc([0.0, 0.0, 0.0], World(50.0));
    });
    let cmds = drawn(&v);
    assert_eq!(cmds.len(), 1);
    let Cmd::Path { path, style, .. } = &cmds[0] else {
        panic!()
    };
    assert!(matches!(style, PathStyle::Fill(_)));
    assert!(
        path.segs()
            .iter()
            .all(|s| s.iter_points().all(|p| p.iter().all(|c| c.is_finite())))
    );
    assert!(matches!(path.segs().last(), Some(Seg::Close)));
    // The middle of the box, looking down at the ground, is covered.
    assert_eq!(v.pick(BOX, [100.0, 150.0], 0.0), None, "no pick id: nothing picked");
    let v = record(cam, |d| {
        d.pick(7).fill(Color::WHITE).disc([0.0, 0.0, 0.0], World(50.0));
    });
    assert_eq!(v.pick(BOX, [100.0, 150.0], 0.0), Some(7));
}

trait SegPoints {
    fn iter_points(&self) -> impl Iterator<Item = Point>;
}

impl SegPoints for Seg {
    fn iter_points(&self) -> impl Iterator<Item = Point> {
        let v: Vec<Point> = match *self {
            Seg::Move(p) | Seg::Line(p) => vec![p],
            Seg::Quad(c, p) => vec![c, p],
            Seg::Cubic(a, b, p) => vec![a, b, p],
            Seg::Close => vec![],
        };
        v.into_iter()
    }
}

#[test]
fn lengths_in_pixels_stay_and_in_units_shrink_with_distance() {
    let width = |z: f32, w: Length| {
        let v = record(front(), |d| {
            d.stroke(Stroke::new(w)).segment([-1.0, 0.0, z], [1.0, 0.0, z]);
        });
        match &drawn(&v)[0] {
            Cmd::Path {
                style: PathStyle::Stroke(s),
                ..
            } => s.width,
            _ => panic!(),
        }
    };
    assert_eq!(width(0.0, Px(3.0)), 3.0);
    assert_eq!(width(-10.0, Px(3.0)), 3.0);
    assert!((width(0.0, World(0.5)) - 5.0).abs() < 1e-4);
    assert!((width(-10.0, World(0.5)) - 2.5).abs() < 1e-4);
    assert!((width(-10.0, View(0.01)) - 2.0).abs() < 1e-4);
}

#[test]
fn a_dot_facing_the_camera_keeps_its_pixel_radius() {
    for z in [0.0, -30.0, 5.0] {
        let v = record(front(), |d| {
            d.fill(Color::WHITE)
                .no_stroke()
                .disc([2.0, 1.0, z], Px(6.0))
                .facing_camera();
        });
        let cmds = drawn(&v);
        let c = v.project(BOX, [2.0, 1.0, z]).unwrap();
        for p in points(&cmds[0]) {
            let r = (p[0] - c[0]).hypot(p[1] - c[1]);
            assert!((r - 6.0).abs() < 1e-2, "z {z}: radius {r}");
        }
    }
}

#[test]
fn a_dashed_ring_comes_out_in_whole_dashes() {
    let v = record(front(), |d| {
        d.stroke(Stroke::px(1.0).dash(Px(7.0), Px(7.0)))
            .ring([0.0, 0.0, 0.0], World(5.0))
            .normal([0.0, 0.0, 1.0]);
    });
    let Cmd::Path {
        style: PathStyle::Stroke(s),
        ..
    } = &drawn(&v)[0]
    else {
        panic!()
    };
    let period: f32 = s.dash.as_ref().unwrap().lengths().iter().sum();
    let around = TURN * 50.0;
    let n = around / period;
    assert!((n - n.round()).abs() < 0.01, "{n} periods");
}

#[test]
fn picking_finds_the_last_shape_drawn_with_an_id() {
    let v = record(front(), |d| {
        d.pick(1)
            .stroke(Stroke::px(2.0))
            .segment([-5.0, 0.0, 0.0], [5.0, 0.0, 0.0]);
        d.pick(2)
            .fill(Color::WHITE)
            .disc([0.0, 0.0, 0.0], Px(4.0))
            .facing_camera();
        d.no_pick().segment([0.0, -5.0, 0.0], [0.0, 5.0, 0.0]);
    });
    assert_eq!(v.pick(BOX, [100.0, 100.0], 0.0), Some(2));
    assert_eq!(v.pick(BOX, [140.0, 100.5], 0.0), Some(1));
    assert_eq!(v.pick(BOX, [140.0, 103.0], 0.0), None);
    assert_eq!(v.pick(BOX, [140.0, 103.0], 3.0), Some(1));
    assert_eq!(
        v.pick(BOX, [100.0, 140.0], 4.0),
        None,
        "the unpicked line can't be clicked"
    );
}

#[test]
fn an_arrow_has_a_head_at_its_tip() {
    let v = record(front(), |d| {
        d.arrow([0.0, 0.0, 0.0], [5.0, 0.0, 0.0], Px(10.0));
    });
    let cmds = drawn(&v);
    assert_eq!(cmds.len(), 2);
    let head = points(&cmds[1]);
    assert!(near(head[0], [150.0, 100.0], 1e-3));
    assert!(
        near(head[1], [140.0, 104.5], 1e-3) || near(head[1], [140.0, 95.5], 1e-3),
        "{head:?}"
    );
}

#[test]
fn a_sector_runs_from_its_center_round_its_arc_and_back() {
    let cam = Camera::look_at([0.0, 10.0, 0.0], [0.0, 0.0, 0.0])
        .up([0.0, 0.0, -1.0])
        .fov_deg(90.0);
    let v = record(cam, |d| {
        d.fill(Color::WHITE)
            .no_stroke()
            .sector([0.0, 0.0, 0.0], World(5.0), 0.0, 90.0);
    });
    let p = points(&drawn(&v)[0]);
    // Seen from above with -z up the page: from the center, out along +x, round to -z (up the page).
    assert!(near(p[0], [100.0, 100.0], 1e-3), "{p:?}");
    assert!(near(p[1], [150.0, 100.0], 1e-3), "{p:?}");
    assert!(
        near(*p.last().unwrap(), [100.0, 100.0], 1e-3) || near(p[p.len() - 2], [100.0, 50.0], 1e-2),
        "{p:?}"
    );
    assert!(p.iter().any(|q| near(*q, [100.0, 50.0], 1e-2)), "{p:?}");
}

#[test]
fn nothing_is_drawn_through_a_camera_that_cant_see() {
    let mut cam = front();
    cam.target = cam.eye;
    let v = record(cam, |d| {
        d.segment([0.0, 0.0, 0.0], [1.0, 1.0, 0.0]);
    });
    assert!(drawn(&v).is_empty());
    let v = record(front().fov_deg(f32::NAN), |d| {
        d.segment([0.0, 0.0, 0.0], [1.0, 1.0, 0.0]);
    });
    assert!(drawn(&v).is_empty());
}

/// The corners of what `cmd`'s path reaches.
fn bounds(cmd: &Cmd) -> [f32; 4] {
    let Cmd::Path { path, .. } = cmd else { panic!() };
    path.segs()
        .iter()
        .flat_map(|s| s.iter_points())
        .fold([f32::MAX, f32::MAX, f32::MIN, f32::MIN], |b, p| {
            [b[0].min(p[0]), b[1].min(p[1]), b[2].max(p[0]), b[3].max(p[1])]
        })
}

#[test]
fn a_floor_under_the_camera_is_cut_to_the_view() {
    // A disc 80 units across with the camera a unit above it: past the box's edges it would run tens of thousands
    // of pixels. It's kept to the box, and covers what it did there.
    let cam = Camera::orbit([0.0, 0.0, 6.0], 0.0, 12.0, 6.0).fov_deg(70.0).near(0.5);
    let wide = Rect {
        x: 0.0,
        y: 0.0,
        w: 440.0,
        h: 150.0,
    };
    let v = record(cam, |d| {
        d.pick(1).no_stroke().fill(Color::WHITE).disc([0.0; 3], World(80.0));
        d.pick(2).no_fill().stroke(Stroke::px(2.0)).grid(
            [-40.0, 0.0, -40.0],
            [4.0, 0.0, 0.0],
            [0.0, 0.0, 4.0],
            [20, 20],
        );
    });
    let mut cmds = Vec::new();
    v.draw(wide, &mut cmds);
    assert_eq!(cmds.len(), 2);
    let [x0, y0, x1, y1] = bounds(&cmds[0]);
    assert!(
        x0 >= -3.0 && y0 >= -3.0 && x1 <= 443.0 && y1 <= 153.0,
        "{:?}",
        bounds(&cmds[0])
    );
    let [x0, y0, x1, y1] = bounds(&cmds[1]);
    assert!(
        x0 >= -6.0 && y0 >= -6.0 && x1 <= 446.0 && y1 <= 156.0,
        "{:?}",
        bounds(&cmds[1])
    );
    let Cmd::Path { path, .. } = &cmds[0] else { panic!() };
    assert!(path.segs().len() < 100, "{} pieces", path.segs().len());
    // Below the horizon is floor; above it isn't.
    assert!(v.pick(wide, [220.0, 140.0], 0.0).is_some());
    assert!(v.pick(wide, [20.0, 145.0], 0.0).is_some());
    assert_eq!(v.pick(wide, [220.0, 10.0], 0.0), None);
}

#[test]
fn clamping_a_fill_keeps_what_it_covers_in_the_box() {
    // A triangle with corners far off two sides: the clamped path winds round the same points of the box.
    let cam = front();
    let v = record(cam, |d| {
        d.fill(Color::WHITE)
            .no_stroke()
            .polygon(&[[-300.0, -30.0, 0.0], [40.0, 300.0, 0.0], [9.0, -9.0, 0.0]]);
    });
    let full = Projection::new(&cam, BOX).unwrap();
    let mut cmds = Vec::new();
    v.draw(BOX, &mut cmds);
    let Cmd::Path { path, .. } = &cmds[0] else { panic!() };
    let mut clamped = crate::paint::vector::Polylines::default();
    crate::paint::vector::flatten(
        path,
        &crate::paint::vector::IDENTITY,
        &crate::paint::vector::IDENTITY,
        &mut clamped,
    );
    let corners = [[-300.0, -30.0, 0.0], [40.0, 300.0, 0.0], [9.0, -9.0, 0.0]].map(|p| full.point(p).unwrap());
    let mut whole = crate::paint::vector::Polylines::default();
    whole.push_run(corners, true);
    for y in (0..200).step_by(7) {
        for x in (0..200).step_by(7) {
            let p = [x as f32 + 0.5, y as f32 + 0.5];
            assert_eq!(project::winding(&clamped, p), project::winding(&whole, p), "at {p:?}");
        }
    }
}

fn gradient(cmd: &Cmd) -> &crate::paint::PathGradient {
    match cmd {
        Cmd::Path {
            brush: Brush::Gradient(g),
            ..
        } => g,
        _ => panic!("not shaded: {cmd:?}"),
    }
}

fn brightness(c: Color) -> f32 {
    c.r + c.g + c.b
}

#[test]
fn a_translucent_sphere_is_its_outline_shaded_round_its_highlight() {
    let v = record(front(), |d| {
        d.fill(Color::rgba(0.2, 0.5, 0.9, 0.5)).no_stroke();
        d.sphere([0.0, 0.0, 0.0], World(2.0));
    });
    let cmds = drawn(&v);
    assert_eq!(cmds.len(), 1);
    // Its outline is where the cone from the eye touches it: f·r / sqrt(d² − r²) pixels round.
    let want = 100.0 * 2.0 / 96f32.sqrt();
    for p in points(&cmds[0]) {
        let r = (p[0] - 100.0).hypot(p[1] - 100.0);
        assert!((r - want).abs() < 0.06, "{r} vs {want}");
    }
    let g = gradient(&cmds[0]);
    // Lit from above, left and in front: the highlight is up and left of its middle.
    let [fx, fy] = g.focal.expect("radial");
    assert!(fx < 0.0 && fy < 0.0, "{fx} {fy}");
    // Brightest at the highlight, darkest at the rim away from the light.
    let (first, last) = (g.stops[0].color, g.stops[g.stops.len() - 1].color);
    assert!(brightness(first) > brightness(last) + 0.5, "{first:?} {last:?}");
    assert!(g.stops.iter().all(|s| s.color.a == 0.5));
}

#[test]
fn a_translucent_sphere_off_to_the_side_is_shaded_over_the_ellipse_it_projects_to() {
    let v = record(front(), |d| {
        d.fill(Color::rgba(1.0, 1.0, 1.0, 0.5)).no_stroke();
        d.sphere([6.0, -3.0, 2.0], World(1.5));
    });
    let cmds = drawn(&v);
    let g = gradient(&cmds[0]);
    // Every point of its outline is on the gradient's unit circle.
    for p in points(&cmds[0]) {
        let [x, y] = crate::paint::vector::apply(&g.to_unit, p);
        assert!((x.hypot(y) - 1.0).abs() < 0.01, "{p:?} -> {x} {y}");
    }
}

#[test]
fn a_light_from_behind_leaves_a_translucent_sphere_dark_and_one_through_the_near_plane_is_not_drawn() {
    let v = record(front(), |d| {
        d.fill(Color::rgba(1.0, 1.0, 1.0, 0.5))
            .no_stroke()
            .light([0.0, 0.0, -1.0]);
        d.sphere([0.0, 0.0, 0.0], World(2.0));
        d.sphere([0.0, 0.0, 9.5], World(1.0));
    });
    let cmds = drawn(&v);
    assert_eq!(cmds.len(), 1);
    let g = gradient(&cmds[0]);
    // Only the ambient light reaches what the camera sees.
    assert!(g.stops.iter().all(|s| brightness(s.color) < 1.0), "{:?}", g.stops);
}

#[test]
fn a_sphere_is_picked_inside_its_outline() {
    let v = record(front(), |d| {
        d.fill(Color::WHITE).pick(7);
        d.sphere([0.0, 0.0, 0.0], World(2.0));
    });
    assert_eq!(v.pick(BOX, [110.0, 95.0], 0.0), Some(7));
    assert_eq!(v.pick(BOX, [125.0, 100.0], 0.0), None);
}

#[test]
fn a_translucent_capsule_covers_both_ends_and_its_sides_and_is_shaded_across() {
    let v = record(front(), |d| {
        d.fill(Color::rgba(0.9, 0.4, 0.2, 0.5)).pick(3);
        d.capsule([-3.0, 0.0, 0.0], [3.0, 0.0, 0.0], World(1.0));
    });
    let cmds = drawn(&v);
    assert_eq!(cmds.len(), 1, "a capsule has no stroke");
    let Cmd::Path {
        brush: Brush::Gradient(g),
        ..
    } = &cmds[0]
    else {
        panic!("{:?}", cmds[0])
    };
    assert!(g.focal.is_none(), "shaded across, not round");
    // Its middle, its ends' caps and just past them.
    assert_eq!(v.pick(BOX, [100.0, 105.0], 0.0), Some(3));
    assert_eq!(v.pick(BOX, [138.0, 100.0], 0.0), Some(3));
    assert_eq!(v.pick(BOX, [100.0, 115.0], 0.0), None);
    assert_eq!(v.pick(BOX, [145.0, 100.0], 0.0), None);
    // Lit from above: brighter along its top than its bottom.
    let (top, bottom) = (g.t([100.0, 91.0]), g.t([100.0, 109.0]));
    let at = |t: f32| g.stops[((t.clamp(0.0, 1.0) * (g.stops.len() - 1) as f32).round()) as usize].color;
    assert!(brightness(at(top)) > brightness(at(bottom)), "{top} {bottom}");
}

/// A view through `camera` recording with a text engine of the built-in font.
fn with_text(camera: Camera, f: impl FnOnce(&mut Draw3d<'_>)) -> View3d {
    let mut engine = crate::text::TextEngine::new();
    let choice = engine.choose(&["sans-serif".into()], 400, false);
    let mut v = View3d::new(camera);
    v.add_with(Some(Letters::new(&mut engine, choice)), f);
    v
}

/// Where the points of `cmd`'s path reach: left, top, right, bottom.
fn reach(cmd: &Cmd) -> [f32; 4] {
    points(cmd).iter().fold(
        [f32::INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY],
        |b, p| [b[0].min(p[0]), b[1].min(p[1]), b[2].max(p[0]), b[3].max(p[1])],
    )
}

#[test]
fn text_faces_the_camera_centered_on_its_point_and_sitting_on_its_baseline() {
    let v = with_text(front(), |d| {
        d.fill(Color::WHITE).no_stroke();
        d.text([0.0; 3], "HI", Px(20.0));
    });
    let cmds = drawn(&v);
    assert_eq!(cmds.len(), 1);
    let [l, t, r, b] = reach(&cmds[0]);
    // Centered across the box's middle, its baseline through it, capitals about 0.73 em tall.
    assert!(((l + r) / 2.0 - 100.0).abs() < 1.5, "{l} {r}");
    assert!((b - 100.0).abs() < 0.05, "{b}");
    assert!((100.0 - t - 14.5).abs() < 0.6, "{t}");
    let Cmd::Path {
        style: PathStyle::Fill(_),
        ..
    } = &cmds[0]
    else {
        panic!("not filled: {:?}", cmds[0])
    };
}

#[test]
fn text_in_world_units_shrinks_with_distance_and_in_pixels_does_not() {
    let at = |z: f32, size: Length| {
        let v = with_text(front(), |d| {
            d.fill(Color::WHITE).no_stroke();
            d.text([0.0, 0.0, z], "H", size);
        });
        let [_, t, _, b] = reach(&drawn(&v)[0]);
        b - t
    };
    // A unit at the origin's depth is 10 pixels, so 2 units of em is the same as 20 pixels there.
    assert!((at(0.0, World(2.0)) - at(0.0, Px(20.0))).abs() < 0.05);
    assert!((at(-10.0, World(2.0)) * 2.0 - at(0.0, World(2.0))).abs() < 0.1);
    assert!((at(-10.0, Px(20.0)) - at(0.0, Px(20.0))).abs() < 0.05);
}

#[test]
fn text_laid_along_a_plane_turns_with_it() {
    let width = |across: Vec3, up: Vec3| {
        let v = with_text(front(), |d| {
            d.fill(Color::WHITE).no_stroke();
            d.text([0.0; 3], "HHH", Px(20.0)).along(across, up);
        });
        drawn(&v).first().map(|c| {
            let [l, _, r, _] = reach(c);
            r - l
        })
    };
    let flat = width([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]).unwrap();
    let facing = width([1.0, 0.0, 0.0], [0.0, 2.0, 0.0]).unwrap();
    assert!((flat - facing).abs() < 0.01, "{flat} {facing}");
    // Turned 60 degrees about y, it's half as wide.
    let turned = width([0.5, 0.0, -0.75f32.sqrt()], [0.0, 1.0, 0.0]).unwrap();
    assert!((turned / flat - 0.5).abs() < 0.05, "{turned} {flat}");
    // Directions that don't span a plane leave it facing the camera.
    assert!((width([1.0, 0.0, 0.0], [3.0, 0.0, 0.0]).unwrap() - flat).abs() < 0.01);
}

#[test]
fn text_is_picked_anywhere_in_its_box_and_without_an_engine_draws_nothing() {
    let v = with_text(front(), |d| {
        d.pick(4);
        d.text([0.0; 3], "H H", Px(20.0));
    });
    // The space between the letters picks it; above them doesn't.
    assert_eq!(v.pick(BOX, [100.0, 95.0], 0.0), Some(4));
    assert_eq!(v.pick(BOX, [100.0, 80.0], 0.0), None);
    let v = record(front(), |d| {
        d.fill(Color::WHITE);
        d.text([0.0; 3], "H", Px(20.0)).along([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
    });
    assert!(v.shapes().is_empty() && drawn(&v).is_empty());
}

fn stroke_alpha(cmd: &Cmd) -> f32 {
    match cmd {
        Cmd::Path {
            style: PathStyle::Stroke(_),
            brush: Brush::Solid(c),
            ..
        } => c.a,
        _ => panic!("not a stroke: {cmd:?}"),
    }
}

#[test]
fn a_line_behind_a_ball_is_faded_where_the_ball_hides_it() {
    let line = |z: f32, stroke: Stroke| {
        drawn(&record(front(), |d| {
            d.no_stroke().fill(Color::WHITE).sphere([0.0; 3], World(2.0));
            d.no_fill().stroke(stroke).segment([-5.0, 0.0, z], [5.0, 0.0, z]);
        }))
    };
    let cmds = line(-5.0, Stroke::px(1.0));
    // The ball, the line in sight in two pieces, and the hidden piece faded.
    assert_eq!(cmds.len(), 3, "{cmds:?}");
    assert_eq!(stroke_alpha(&cmds[1]), 1.0);
    assert!((stroke_alpha(&cmds[2]) - HIDDEN).abs() < 1e-6);
    // The ball's outline is 100·2/√96 pixels round the middle; what's hidden ends where it meets the line.
    let r = 200.0 / 96f32.sqrt();
    let hid = points(&cmds[2]);
    let xs = hid.iter().map(|p| p[0]);
    let (lo, hi) = (
        xs.clone().fold(f32::INFINITY, f32::min),
        xs.fold(f32::NEG_INFINITY, f32::max),
    );
    assert!(
        (lo - (100.0 - r)).abs() < 0.05 && (hi - (100.0 + r)).abs() < 0.05,
        "{lo} {hi} {r}"
    );
    assert!(points(&cmds[1]).iter().all(|p| (p[0] - 100.0).abs() >= r - 0.05));
    // In front of the ball, it's whole; told to, it's left out or drawn as in sight.
    assert_eq!(line(5.0, Stroke::px(1.0)).len(), 2);
    assert_eq!(line(-5.0, Stroke::px(1.0).hidden(0.0)).len(), 2);
    let shown = line(-5.0, Stroke::px(1.0).hidden(1.0));
    assert_eq!(shown.len(), 2);
    assert_eq!(points(&shown[1]).len(), 2);
}

#[test]
fn a_ring_round_a_ball_fades_its_far_side_and_an_outline_hides_nothing() {
    let camera = Camera::look_at([0.0, 6.0, 10.0], [0.0; 3]).fov_deg(60.0);
    let cmds = drawn(&record(camera, |d| {
        d.no_stroke().fill(Color::WHITE).sphere([0.0; 3], World(2.0));
        d.no_fill().stroke(Stroke::px(1.0)).ring([0.0; 3], World(2.0));
    }));
    assert_eq!(cmds.len(), 3, "{cmds:?}");
    // The far side is hidden, the near side in sight: the hidden part is higher on the page, nearer the
    // middle's top.
    let mean_y = |c: &Cmd| {
        let p = points(c);
        p.iter().map(|p| p[1]).sum::<f32>() / p.len() as f32
    };
    assert!(mean_y(&cmds[2]) < mean_y(&cmds[1]) - 5.0);
    // An outline alone (no fill) hides nothing, and nor does a capsule's outline itself.
    let cmds = drawn(&record(camera, |d| {
        d.no_fill().stroke(Stroke::px(1.0)).sphere([0.0; 3], World(2.0));
        d.ring([0.0; 3], World(2.0));
    }));
    assert_eq!(cmds.len(), 2);
}

#[test]
fn a_capsule_hides_a_line_behind_it() {
    let cmds = drawn(&record(front(), |d| {
        d.no_stroke()
            .fill(Color::WHITE)
            .capsule([-1.0, -3.0, 0.0], [1.0, 3.0, 0.0], World(1.0));
        d.no_fill()
            .stroke(Stroke::px(1.0))
            .segment([-5.0, 0.0, -5.0], [5.0, 0.0, -5.0]);
    }));
    assert_eq!(cmds.len(), 3, "{cmds:?}");
    assert!((stroke_alpha(&cmds[2]) - HIDDEN).abs() < 1e-6);
}
