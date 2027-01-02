use super::*;

/// The area inside `points`.
fn area(c: &Contour) -> f32 {
    c.loops.iter().map(|l| 0.5 * vector::signed_area(l).abs()).sum()
}

fn shaped(radii: [f32; 4], shapes: [f32; 4]) -> Shaped {
    let shapes = shapes.map(CornerShape);
    let radii = corner::fit(radii, (100.0, 60.0));
    Shaped {
        outer: RRect::new(
            Rect::new(10.0, 20.0, 100.0, 60.0),
            constrain(radii, &shapes, (100.0, 60.0)),
        ),
        shapes,
    }
}

#[test]
fn corners_cut_the_area_of_their_curve() {
    let area_of = |k: f32| {
        let s = shaped([20.0; 4], [k; 4]);
        6000.0 - area(&s.contour(s.outer.rect))
    };
    // Four quarters of a circle, triangles, and squares, as each shape leaves of the corners' squares.
    let quarter = std::f32::consts::FRAC_PI_4;
    for (k, cut) in [
        (1.0, 1.0 - quarter),
        (0.0, 0.5),
        (-1.0, quarter),
        (f32::NEG_INFINITY, 1.0),
        (f32::INFINITY, 0.0),
        // x^4 + y^4 = 1's quarter, gamma(5/4)^2 / gamma(3/2).
        (2.0, 1.0 - 0.927_037),
        (-2.0, 0.927_037),
    ] {
        let got = area_of(k) / 1600.0;
        assert!((got - cut).abs() < 2e-3, "{k}: {got}, not {cut}");
    }
}

#[test]
fn round_corners_are_as_rounded_rectangles_have_them() {
    let s = shaped([20.0; 4], [1.0; 4]);
    for d in [-8.0, 0.0, 5.0, 25.0] {
        let rect = s.outer.rect.inset([d; 4]);
        let want = ExactShape::Rounded(RRect::new(rect, [(20.0f32 - d).max(0.0); 4])).path();
        let mut flat = vector::Polylines::default();
        vector::flatten(&want, &IDENTITY, &IDENTITY, &mut flat);
        let (got, want) = (area(&s.contour(rect)), 0.5 * vector::signed_area(flat.get(0).0).abs());
        assert!((got - want).abs() < 8.0, "{d}: {got}, not {want}");
    }
}

/// A border is as thick across a corner as along the sides.
#[test]
fn contours_keep_their_distance() {
    for k in [f32::NEG_INFINITY, -2.0, -1.0, -0.5, 0.0, 0.5, 1.0, 2.0] {
        let s = shaped([24.0; 4], [k; 4]);
        for d in [6.0, -6.0] {
            let outer = s.contour(s.outer.rect);
            let inner = s.contour(s.outer.rect.inset([d; 4]));
            let [outer, inner] = [outer, inner].map(|c| c.loops.concat());
            let near = |p: Point| {
                (0..outer.len())
                    .map(|i| {
                        let (a, b) = (outer[i], outer[(i + 1) % outer.len()]);
                        let e = [b[0] - a[0], b[1] - a[1]];
                        let l = (e[0] * e[0] + e[1] * e[1]).max(1e-9);
                        let t = (((p[0] - a[0]) * e[0] + (p[1] - a[1]) * e[1]) / l).clamp(0.0, 1.0);
                        (a[0] + e[0] * t - p[0]).hypot(a[1] + e[1] * t - p[1])
                    })
                    .fold(f32::INFINITY, f32::min)
            };
            for p in inner {
                // Past a sharp point outwards it's farther: the curve goes on along its tangents.
                let far = if d < 0.0 { 2.0 } else { 1.5 };
                let n = near(p);
                assert!(n > 0.75 * d.abs() && n < far * d.abs(), "{k} by {d}: {n} at {p:?}");
            }
        }
    }
}

#[test]
fn corners_turned_inwards_stay_clear_of_the_ones_across() {
    let ninf = f32::NEG_INFINITY;
    let s = shaped([80.0, 0.0, 80.0, 0.0], [ninf, 1.0, ninf, 1.0]);
    let [rx, ry] = corner::radii(s.outer.radii[0]);
    // Two notches meet in the middle at most.
    assert!((rx - 50.0).abs() < 0.1 || (ry - 30.0).abs() < 0.1, "{rx} {ry}");
    let alone = shaped([80.0, 0.0, 0.0, 0.0], [ninf, 1.0, ninf, 1.0]);
    assert_eq!(corner::radii(alone.outer.radii[0]), [60.0; 2]);
    // Rounded outwards, only the sides hold them.
    let round = shaped([80.0, 0.0, 80.0, 0.0], [2.0; 4]);
    assert_eq!(corner::radii(round.outer.radii[0]), [60.0; 2]);
}

#[test]
fn thick_borders_leave_a_hole_or_none() {
    for k in [f32::NEG_INFINITY, -1.0, -0.3, 0.0, 0.5, 2.0] {
        for r in [5.0, 30.0, 60.0] {
            let s = shaped([r; 4], [k; 4]);
            let mut last = area(&s.contour(s.outer.rect));
            for d in 1..30 {
                let rect = s.outer.rect.inset([d as f32; 4]);
                let now = s.contour(rect);
                let a = area(&now);
                assert!(a <= last + 0.5, "{k}, {r}: {a} after {last} at {d}");
                assert!(now.loops.iter().flatten().all(|p| {
                    p[0] >= rect.x - 1e-3
                        && p[0] <= rect.right() + 1e-3
                        && p[1] >= rect.y - 1e-3
                        && p[1] <= rect.bottom() + 1e-3
                }));
                last = a;
            }
        }
    }
}

#[test]
fn a_diamonds_hole_is_a_diamond() {
    let s = shaped([50.0, 50.0, 50.0, 50.0], [0.0; 4]);
    let s = Shaped {
        outer: RRect::new(s.outer.rect, [corner::corner([50.0, 30.0]); 4]),
        ..s
    };
    let hole = s.contour(s.outer.rect.inset([10.0; 4]));
    assert!(hole.loops.len() == 1 && hole.loops[0].len() <= 5, "{hole:?}");
}
