//! The other kinds of curve, each made into a [`Spline`], so that its handles, ribs, places and lengths are the same for all of them.

use super::super::Vec3;
use super::super::math::{add, along, cross, distance, scale, sides, sub, unit};
use super::spline::{Knot, Spline, Tangents};
use crate::paint::vector::Polyline;

/// How a curve is fitted to points: see [`Spline::fit`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum SplineFit {
    /// Through each point, as [`Spline::through`] goes: the usual Catmull-Rom curve.
    #[default]
    Through,
    /// Through each point, and bending by how far apart they are: it doesn't overshoot or loop where some are close together. The
    /// centripetal Catmull-Rom curve.
    Centripetal,
    /// Past the points rather than through them, but for an open curve's ends, and the smoothest: even how it bends has no
    /// jumps, so a camera on it doesn't jerk. The uniform cubic B-spline.
    BSpline,
    /// Through each point, as Kochanek and Bartels' curves in animation tools: each from -1 to 1, and all at 0 are [`SplineFit::Through`].
    Tcb {
        /// How tight it bends: 1 is straight lines, -1 is slack.
        tension: f32,
        /// How sharp its corners are: 0 has none, and 1 and -1 the sharpest.
        continuity: f32,
        /// Above 0 it swings past a point before it turns, and below 0 it has turned by then.
        bias: f32,
    },
}

impl Spline {
    /// The curve that `fit` makes of `points`, one knot for each.
    ///
    /// ```
    /// # extern crate ruin_paint as ruin;
    /// use ruin::paint::vector::Polyline;
    /// use ruin::paint::view3d::show::{Spline, SplineFit};
    /// let path = [[0.0, 0.0, 0.0], [4.0, 0.0, 0.0], [4.2, 0.0, 0.1], [8.0, 0.0, 3.0]];
    /// let dolly = Spline::fit(&path, SplineFit::Centripetal, Polyline::Open);
    /// assert_eq!(dolly.at(1.0), path[1]);
    /// ```
    pub fn fit(points: &[Vec3], fit: SplineFit, ends: Polyline) -> Spline {
        let n = points.len();
        // Those either side of point `i`. An open curve's ends have none on one side.
        let beside = |i: usize| match ends {
            Polyline::Closed => [Some(points[(i + n - 1) % n]), Some(points[(i + 1) % n])],
            Polyline::Open => [i.checked_sub(1).map(|i| points[i]), points.get(i + 1).copied()],
        };
        let knots = (0..n).map(|i| {
            let (at, [before, after]) = (points[i], beside(i));
            // For a curve that goes straight on past its ends.
            let on = |other: Option<Vec3>| other.map_or(at, |p| sub(scale(at, 2.0), p));
            let past = [before.unwrap_or_else(|| on(after)), after.unwrap_or_else(|| on(before))];
            match fit {
                SplineFit::Through => bent(at, [before.unwrap_or(at), after.unwrap_or(at)], [0.0; 3]),
                SplineFit::Tcb {
                    tension,
                    continuity,
                    bias,
                } => bent(
                    at,
                    [before.unwrap_or(at), after.unwrap_or(at)],
                    [tension, continuity, bias],
                ),
                SplineFit::Centripetal => spaced(at, past),
                SplineFit::BSpline => {
                    let [a, b] = past;
                    let mid = scale(add(add(a, b), scale(at, 4.0)), 1.0 / 6.0);
                    Knot::new(mid, scale(sub(b, a), 1.0 / 6.0))
                }
            }
        });
        let spline = Spline::new(knots.collect::<Vec<_>>());
        match ends {
            Polyline::Open => spline,
            Polyline::Closed => spline.closed(),
        }
    }

    /// The curve through points that each say how fast it goes past them, in scene units a span: a Hermite curve, as game engines
    /// and animation tools keep them.
    pub fn hermite(points: &[[Vec3; 2]], ends: Polyline) -> Spline {
        let knots = points.iter().map(|&[at, speed]| Knot::new(at, scale(speed, 1.0 / 3.0)));
        Spline {
            knots: knots.collect(),
            closed: ends == Polyline::Closed,
        }
    }

    /// Quadratic Bezier curves end to end, as fonts and SVG's `Q` have them: a point on the curve, the one that pulls it, the next
    /// on the curve and so on, which is where it ends. One more that pulls, at the end, is left out.
    pub fn quadratic(points: &[Vec3]) -> Spline {
        let pull = |at: Vec3, i: Option<usize>| {
            let to = i.filter(|i| i + 1 < points.len()).map(|i| points[i]);
            to.map_or([0.0; 3], |to| scale(sub(to, at), 2.0 / 3.0))
        };
        let knots = (points.iter().enumerate().step_by(2)).map(|(i, &at)| Knot {
            at,
            before: pull(at, i.checked_sub(1)),
            after: pull(at, Some(i + 1)),
            tangents: Tangents::Free,
        });
        Spline::new(knots.collect::<Vec<_>>())
    }

    /// The way of something thrown from `from` at `speed`, for `seconds`, with `gravity` pulling it, `[0.0, -9.81, 0.0]` say, and
    /// no air: a grenade's, a jump's. Place `t` of it is where it is after `t * seconds`.
    pub fn thrown(from: Vec3, speed: Vec3, gravity: Vec3, seconds: f32) -> Spline {
        let last = along(speed, gravity, seconds);
        let to = along(from, scale(add(speed, last), 0.5), seconds);
        let knot = |at, speed| Knot::new(at, scale(speed, seconds / 3.0));
        Spline::new(vec![knot(from, speed), knot(to, last)])
    }

    /// A curve `radius` from the line between `from` and `to` that winds round it `turns` times on its way, counterclockwise
    /// looking down it from `to`, or the other way for less than 0: a spring, a spiral stair. It starts on the side that
    /// `across` is. It's within a fifty-thousandth of the radius of a true helix.
    pub fn helix([from, to]: [Vec3; 2], across: Vec3, radius: f32, turns: f32) -> Spline {
        let whole = sub(to, from);
        let Some(axis) = unit(whole).filter(|_| turns.is_finite() && radius.is_finite()) else {
            return Spline::default();
        };
        let [right, up] = (unit(cross(axis, across))).map_or_else(|| sides(axis), |up| [cross(up, axis), up]);
        // An eighth of a turn each.
        let spans = (turns.abs() * 8.0 - 1e-3).ceil().clamp(1.0, 8000.0);
        let turn = turns * std::f32::consts::TAU / spans;
        let (pull, rise) = (radius * 4.0 / 3.0 * (turn / 4.0).tan(), scale(whole, 1.0 / spans));
        let knots = (0..=spans as usize).map(|i| {
            let (s, c) = (turn * i as f32).sin_cos();
            let at = add(
                along(from, rise, i as f32),
                add(scale(right, c * radius), scale(up, s * radius)),
            );
            let round = add(scale(right, -s * pull), scale(up, c * pull));
            Knot::new(at, along(round, rise, 1.0 / 3.0))
        });
        Spline::new(knots.collect::<Vec<_>>())
    }
}

/// The knot at `at` of a curve that comes from `a` and goes on to `b`, with Kochanek and Bartels' tension, continuity and bias.
fn bent(at: Vec3, [a, b]: [Vec3; 2], [t, c, bias]: [f32; 3]) -> Knot {
    let (from, to) = (sub(at, a), sub(b, at));
    let speed = |c: f32| {
        let part = |c: f32, bias: f32| (1.0 - t) * (1.0 + c) * (1.0 + bias) / 6.0;
        add(scale(from, part(c, bias)), scale(to, part(-c, -bias)))
    };
    Knot {
        at,
        before: scale(speed(-c), -1.0),
        after: speed(c),
        tangents: if c == 0.0 { Tangents::Mirrored } else { Tangents::Free },
    }
}

/// The knot at `at` of a curve that takes as long from one point to the next as the root of how far apart they are.
fn spaced(at: Vec3, [a, b]: [Vec3; 2]) -> Knot {
    let (before, after) = (distance(a, at).sqrt(), distance(at, b).sqrt());
    // Points at one place: the curve stops there, and goes on.
    if before == 0.0 || after == 0.0 {
        return Knot::corner(at);
    }
    let speed = sub(
        add(scale(sub(at, a), 1.0 / before), scale(sub(b, at), 1.0 / after)),
        scale(sub(b, a), 1.0 / (before + after)),
    );
    Knot {
        at,
        before: scale(speed, -before / 3.0),
        after: scale(speed, after / 3.0),
        tangents: Tangents::Aligned,
    }
}
