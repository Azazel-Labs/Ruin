//! The kinds of curve that become a [`Spline`].

use crate::paint::vector::Polyline;
use crate::paint::view3d::Vec3;
use crate::paint::view3d::math::{add, along, cross, distance, dot, length, scale, sub};
use crate::paint::view3d::show::{Spline, SplineFit, Tangents};

const PATH: [Vec3; 5] = [
    [0.0, 0.0, 0.0],
    [4.0, 1.0, 0.0],
    [4.3, 1.0, 0.4],
    [6.0, -2.0, 3.0],
    [9.0, 0.0, 1.0],
];

fn near(a: Vec3, b: Vec3, off: f32) {
    assert!(distance(a, b) <= off, "{a:?} isn't {b:?}");
}

/// How fast `spline` goes just by place `t`, a span being one long.
fn speed(spline: &Spline, t: f32) -> Vec3 {
    scale(sub(spline.at(t + 1e-3), spline.at(t - 1e-3)), 500.0)
}

#[test]
fn each_fit_goes_through_its_points_but_the_smoothest() {
    let plain = SplineFit::Tcb {
        tension: 0.0,
        continuity: 0.0,
        bias: 0.0,
    };
    for ends in [Polyline::Open, Polyline::Closed] {
        for fit in [SplineFit::Through, SplineFit::Centripetal, plain] {
            let spline = Spline::fit(&PATH, fit, ends);
            assert_eq!(spline.closed, ends == Polyline::Closed);
            for (i, p) in PATH.iter().enumerate() {
                near(spline.at(i as f32), *p, 1e-5);
            }
        }
        let [untouched, usual] = [plain, SplineFit::Through].map(|fit| Spline::fit(&PATH, fit, ends));
        for (a, b) in untouched.points().iter().zip(usual.points()) {
            near(*a, b, 1e-5);
        }
        for few in 0..3 {
            for fit in [SplineFit::Through, SplineFit::Centripetal, SplineFit::BSpline, plain] {
                let spline = Spline::fit(&PATH[..few], fit, ends);
                assert!(
                    spline.points().iter().flatten().all(|v| v.is_finite()),
                    "{fit:?} of {few}"
                );
            }
        }
    }
    for (ends, usual) in [
        (Polyline::Open, Spline::through(&PATH)),
        (Polyline::Closed, Spline::round(&PATH)),
    ] {
        let same = Spline::fit(&PATH, SplineFit::Through, ends);
        assert_eq!(same.closed, usual.closed);
        for (a, b) in same.points().iter().zip(usual.points()) {
            near(*a, b, 1e-5);
        }
    }
}

#[test]
fn a_b_spline_starts_and_ends_at_its_ends_and_bends_without_jumps() {
    let smooth = Spline::fit(&PATH, SplineFit::BSpline, Polyline::Open);
    near(smooth.at(0.0), PATH[0], 1e-5);
    near(smooth.at(4.0), PATH[4], 1e-5);
    // Its known weights: a sixth, two thirds and a sixth at a knot, and at the middle of a span 1, 23, 23 and 1 of 48.
    near(
        smooth.at(2.0),
        scale(add(add(PATH[1], PATH[3]), scale(PATH[2], 4.0)), 1.0 / 6.0),
        1e-5,
    );
    let mid = scale(
        add(add(PATH[0], PATH[3]), scale(add(PATH[1], PATH[2]), 23.0)),
        1.0 / 48.0,
    );
    near(smooth.at(1.5), mid, 1e-5);
    // How it bends is what a span's tangents say at each side of a knot.
    let closed = Spline::fit(&PATH, SplineFit::BSpline, Polyline::Closed);
    for i in 0..5 {
        let [a, k, b] = [i, i + 1, i + 2].map(|i| closed.knots[i % 5]);
        let from = add(sub(add(a.at, a.after), scale(add(k.at, k.before), 2.0)), k.at);
        let to = add(sub(k.at, scale(add(k.at, k.after), 2.0)), add(b.at, b.before));
        near(from, to, 1e-4);
    }
}

#[test]
fn a_centripetal_curve_does_not_overshoot_where_points_are_close() {
    // Out along x, a short step, and back: the plain one swings past the close pair.
    let hairpin = [[0.0, 0.0, 0.0], [10.0, 0.0, 0.0], [10.0, 0.5, 0.0], [0.0, 0.5, 0.0]];
    let past = |fit| {
        let points = Spline::fit(&hairpin, fit, Polyline::Open).points();
        points.iter().map(|p| p[0]).fold(0.0, f32::max) - 10.0
    };
    let (plain, spaced) = (past(SplineFit::Through), past(SplineFit::Centripetal));
    assert!(
        plain > 2.0 * spaced && spaced < 0.6,
        "{plain} and {spaced} past the end"
    );
    // It goes on the same way through each point.
    let spline = Spline::fit(&PATH, SplineFit::Centripetal, Polyline::Open);
    for k in &spline.knots {
        assert_eq!(k.tangents, Tangents::Aligned);
        assert!(length(cross(k.before, k.after)) < 1e-3 && dot(k.before, k.after) <= 0.0);
    }
    // Two points at one place.
    let twice = Spline::fit(
        &[PATH[0], PATH[1], PATH[1], PATH[3]],
        SplineFit::Centripetal,
        Polyline::Open,
    );
    assert!(twice.points().iter().flatten().all(|v| v.is_finite()));
}

#[test]
fn tension_continuity_and_bias_do_what_they_say() {
    let fit = |tension, continuity, bias| {
        let fit = SplineFit::Tcb {
            tension,
            continuity,
            bias,
        };
        Spline::fit(&PATH, fit, Polyline::Open)
    };
    // Straight lines.
    let tight = fit(1.0, 0.0, 0.0);
    assert!(tight.knots.iter().all(|k| k.before == [0.0; 3] && k.after == [0.0; 3]));
    assert!(length(fit(-1.0, 0.0, 0.0).knots[1].after) > 1.9 * length(fit(0.0, 0.0, 0.0).knots[1].after));
    // Straight in and straight out: a corner.
    let sharp = fit(0.0, -1.0, 0.0).knots[1];
    assert!(length(cross(sharp.before, sub(PATH[0], PATH[1]))) < 1e-5 && dot(sharp.before, PATH[1]) < 0.0);
    assert!(length(cross(sharp.after, sub(PATH[2], PATH[1]))) < 1e-5);
    assert_eq!(sharp.tangents, Tangents::Free);
    // On the way it came, or the way it's about to go.
    assert!(length(cross(fit(0.0, 0.0, 1.0).knots[2].after, sub(PATH[2], PATH[1]))) < 1e-5);
    assert!(length(cross(fit(0.0, 0.0, -1.0).knots[2].after, sub(PATH[3], PATH[2]))) < 1e-5);
}

#[test]
fn hermite_quadratic_and_thrown_curves_are_what_they_were() {
    let fast = Spline::hermite(
        &[
            [PATH[0], [3.0, 0.0, 0.0]],
            [PATH[1], [0.0, 6.0, 0.0]],
            [PATH[3], [1.0; 3]],
        ],
        Polyline::Open,
    );
    near(fast.at(1.0), PATH[1], 1e-5);
    near(speed(&fast, 1.0), [0.0, 6.0, 0.0], 0.05);

    let [a, b, c, d, e] = PATH;
    let two = Spline::quadratic(&PATH);
    assert_eq!(two.knots.len(), 3);
    for (t, [a, b, c]) in [(0.3, [a, b, c]), (1.7, [c, d, e])] {
        let (u, s) = (t % 1.0, 1.0 - t % 1.0);
        let q = add(add(scale(a, s * s), scale(b, 2.0 * s * u)), scale(c, u * u));
        near(two.at(t), q, 1e-5);
    }
    // One that pulls with nowhere to go to.
    assert_eq!(Spline::quadratic(&PATH[..4]), Spline::quadratic(&PATH[..3]));

    let (from, way, g) = ([1.0, 2.0, 0.0], [3.0, 8.0, 1.0], [0.0, -9.81, 0.0]);
    let ball = Spline::thrown(from, way, g, 2.0);
    for t in [0.0, 0.2, 0.5, 0.9, 1.0] {
        let s = t * 2.0;
        near(ball.at(t), along(along(from, way, s), g, s * s / 2.0), 1e-4);
    }
}

#[test]
fn a_helix_stays_on_its_cylinder_and_climbs_evenly() {
    let (from, to) = ([1.0, 0.0, 2.0], [1.0, 3.0, 2.0]);
    for turns in [2.25, -2.25, 0.1] {
        let spring = Spline::helix([from, to], [1.0, 0.0, 0.0], 0.5, turns);
        near(spring.at(0.0), [1.5, 0.0, 2.0], 1e-5);
        let spans = spring.spans() as f32;
        for i in 0..=200 {
            let part = i as f32 / 200.0;
            let [x, y, z] = spring.at(part * spans);
            assert!(
                ((x - 1.0).hypot(z - 2.0) - 0.5).abs() < 1e-5,
                "at {part} of {turns} turns"
            );
            assert!((y - 3.0 * part).abs() < 1e-4);
        }
        // Counterclockwise from above: x turns to -z.
        let early = spring.at(0.5);
        assert_eq!(early[2] < 2.0, turns > 0.0, "{early:?}");
    }
    assert_eq!(
        Spline::helix([from, from], [1.0, 0.0, 0.0], 0.5, 2.0),
        Spline::default()
    );
}
