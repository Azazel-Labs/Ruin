//! Curves through points, each with a tangent either side: a road, a rail, a camera's way.

use super::super::math::{add, along, cross, distance, dot, length, mix, scale, sub, unit};
use super::super::{Draw3d, Vec3};

/// How a knot's two tangents keep to each other when one is dragged.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Tangents {
    /// Opposite ways and as long: the curve goes on as it came.
    #[default]
    Mirrored,
    /// Opposite ways, each as long as it is.
    Aligned,
    /// Each its own way: a corner.
    Free,
}

/// A point a [`Spline`] goes through.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Knot {
    pub at: Vec3,
    /// Where the curve comes from, as seen from the point: the way its handle is, and how strongly it pulls.
    pub before: Vec3,
    /// Where it goes on to, as seen from the point.
    pub after: Vec3,
    pub tangents: Tangents,
}

impl Knot {
    /// A knot at `at` that the curve goes through the way `toward`, which its handle is as far off as that is long.
    pub fn new(at: Vec3, toward: Vec3) -> Knot {
        Knot {
            at,
            before: scale(toward, -1.0),
            after: toward,
            tangents: Tangents::Mirrored,
        }
    }

    /// A corner at `at`, that the curve comes to and leaves straight.
    pub fn corner(at: Vec3) -> Knot {
        Knot {
            at,
            tangents: Tangents::Free,
            ..Knot::default()
        }
    }

    /// The knot with the tangent after it set to `to`, and the one before as its [`Tangents`] have it.
    pub fn pull_after(self, to: Vec3) -> Knot {
        Knot {
            after: to,
            before: self.other(to, self.before),
            ..self
        }
    }

    /// The knot with the tangent before it set to `to`, and the one after as its [`Tangents`] have it.
    pub fn pull_before(self, to: Vec3) -> Knot {
        Knot {
            before: to,
            after: self.other(to, self.after),
            ..self
        }
    }

    /// What the tangent across from one set to `to` becomes, from `was`.
    fn other(&self, to: Vec3, was: Vec3) -> Vec3 {
        match (self.tangents, unit(to)) {
            (Tangents::Mirrored, _) => scale(to, -1.0),
            (Tangents::Aligned, Some(way)) => scale(way, -length(was)),
            _ => was,
        }
    }
}

/// A smooth curve through knots, in order: a road, a rail, a camera's way. Places on it are counted in knots: 1.5 is
/// halfway from the second to the third.
///
/// ```
/// # extern crate ruin_paint as ruin;
/// use ruin::paint::view3d::show::Spline;
///
/// let road = Spline::through(&[[0.0; 3], [4.0, 0.0, 2.0], [8.0, 0.0, 0.0]]);
/// assert_eq!(road.at(1.0), [4.0, 0.0, 2.0]);
/// // A signpost halfway, beside it.
/// let (at, way) = (road.at(1.5), road.way(1.5));
/// # assert!(way[0] > 0.8 && at[0] > 4.0);
/// ```
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Spline {
    pub knots: Vec<Knot>,
    /// Whether it goes on from the last knot to the first.
    pub closed: bool,
}

/// Straight pieces each span is drawn as.
const PIECES: usize = 32;

impl Spline {
    /// A curve through `knots`.
    pub fn new(knots: impl Into<Vec<Knot>>) -> Spline {
        Spline {
            knots: knots.into(),
            closed: false,
        }
    }

    /// A smooth curve through `points`, its tangents worked out from those either side of each.
    pub fn through(points: &[Vec3]) -> Spline {
        let n = points.len();
        Spline::between(points, |i| [i.saturating_sub(1), (i + 1).min(n - 1)])
    }

    /// A smooth closed curve through `points`, from the last on to the first.
    pub fn round(points: &[Vec3]) -> Spline {
        let n = points.len();
        Spline::between(points, |i| [(i + n - 1) % n, (i + 1) % n]).closed()
    }

    /// A curve through `points`, each with those that `sides` has either side of it.
    fn between(points: &[Vec3], sides: impl Fn(usize) -> [usize; 2]) -> Spline {
        let knot = |(i, &at): (usize, &Vec3)| {
            let [a, b] = sides(i).map(|i| points[i]);
            Knot::new(at, scale(sub(b, a), 1.0 / 6.0))
        };
        Spline::new(points.iter().enumerate().map(knot).collect::<Vec<_>>())
    }

    /// The curve closed: it goes on from its last knot to its first.
    pub fn closed(self) -> Spline {
        Spline { closed: true, ..self }
    }

    /// How many knots' worth of curve there is: its places are from 0 to this.
    pub fn spans(&self) -> usize {
        match self.knots.len() {
            0 | 1 => 0,
            n if self.closed => n,
            n => n - 1,
        }
    }

    /// Bezier points of the span that place `t` is in, and how far through it that is.
    fn span(&self, t: f32) -> Option<([Vec3; 4], f32)> {
        let spans = self.spans();
        if spans == 0 || !t.is_finite() {
            return None;
        }
        let t = if self.closed {
            t.rem_euclid(spans as f32)
        } else {
            t.clamp(0.0, spans as f32)
        };
        let i = (t as usize).min(spans - 1);
        let (a, b) = (&self.knots[i], &self.knots[(i + 1) % self.knots.len()]);
        Some(([a.at, add(a.at, a.after), add(b.at, b.before), b.at], t - i as f32))
    }

    /// The point at place `t`.
    pub fn at(&self, t: f32) -> Vec3 {
        match self.span(t) {
            Some(([a, b, c, d], t)) => {
                let s = 1.0 - t;
                let near = add(scale(a, s * s * s), scale(b, 3.0 * s * s * t));
                add(near, add(scale(c, 3.0 * s * t * t), scale(d, t * t * t)))
            }
            None => self.knots.first().map_or([0.0; 3], |k| k.at),
        }
    }

    /// The way it goes at place `t`, a unit long.
    pub fn way(&self, t: f32) -> Vec3 {
        let Some(([a, b, c, d], t)) = self.span(t) else {
            return [1.0, 0.0, 0.0];
        };
        let s = 1.0 - t;
        let turn = add(
            scale(sub(b, a), s * s),
            add(scale(sub(c, b), 2.0 * s * t), scale(sub(d, c), t * t)),
        );
        // Where a corner's tangent has no length, the way it's about to go.
        let ends = if t < 0.5 { sub(c, a) } else { sub(d, b) };
        unit(turn)
            .or_else(|| unit(ends))
            .or_else(|| unit(sub(d, a)))
            .unwrap_or([1.0, 0.0, 0.0])
    }

    /// The place on it nearest to `point`.
    pub fn nearest(&self, point: Vec3) -> f32 {
        self.least(|p| distance(p, point))
    }

    /// The place on it that the ray from `from` the way `way` passes nearest, and how far off it passes there: what a
    /// pointer is over, with [`View3d::ray`](super::super::View3d::ray).
    pub fn nearest_to_ray(&self, [from, way]: [Vec3; 2]) -> (f32, f32) {
        let w = unit(way).unwrap_or([0.0, 0.0, -1.0]);
        let off = |p: Vec3| {
            let to = sub(p, from);
            length(sub(to, scale(w, dot(to, w).max(0.0))))
        };
        let t = self.least(off);
        (t, off(self.at(t)))
    }

    /// The place where `off` of its point is least.
    fn least(&self, off: impl Fn(Vec3) -> f32) -> f32 {
        let steps = self.spans() * PIECES;
        let place = |i: usize| i as f32 / PIECES as f32;
        let Some(best) = (0..=steps).min_by(|&a, &b| off(self.at(place(a))).total_cmp(&off(self.at(place(b))))) else {
            return 0.0;
        };
        // Closer in, between the two either side.
        let (mut t, mut wide) = (place(best), 1.0 / PIECES as f32);
        let last = self.spans() as f32;
        for _ in 0..16 {
            wide /= 2.0;
            for to in [t - wide, t + wide] {
                let to = if self.closed { to } else { to.clamp(0.0, last) };
                if off(self.at(to)) < off(self.at(t)) {
                    t = to;
                }
            }
        }
        if self.closed && last > 0.0 {
            t.rem_euclid(last)
        } else {
            t
        }
    }

    /// Adds a knot at place `t` that leaves the curve as it is, and returns where it is in the list; `None` on a curve with
    /// no spans.
    pub fn insert(&mut self, t: f32) -> Option<usize> {
        let ([a, b, c, d], u) = self.span(t)?;
        let spans = self.spans();
        let t = if self.closed {
            t.rem_euclid(spans as f32)
        } else {
            t.clamp(0.0, spans as f32)
        };
        let i = (t as usize).min(spans - 1);
        let (ab, bc, cd) = (mix(a, b, u), mix(b, c, u), mix(c, d, u));
        let (left, right) = (mix(ab, bc, u), mix(bc, cd, u));
        let at = mix(left, right, u);
        let next = (i + 1) % self.knots.len();
        for (k, before, to) in [(i, false, sub(ab, a)), (next, true, sub(cd, d))] {
            let knot = &mut self.knots[k];
            *(if before { &mut knot.before } else { &mut knot.after }) = to;
            // One side is shorter now, so they can't stay as long as each other.
            if knot.tangents == Tangents::Mirrored {
                knot.tangents = Tangents::Aligned;
            }
        }
        self.knots.insert(
            i + 1,
            Knot {
                at,
                before: sub(left, at),
                after: sub(right, at),
                tangents: Tangents::Aligned,
            },
        );
        Some(i + 1)
    }

    /// How long it is, in scene units.
    pub fn length(&self) -> f32 {
        self.points().windows(2).map(|w| distance(w[0], w[1])).sum()
    }

    /// Points along it close enough together that lines between them look round.
    pub fn points(&self) -> Vec<Vec3> {
        let spans = self.spans();
        if spans == 0 {
            return Vec::new();
        }
        // The last by its knot: a closed curve's end is its start again.
        let end = if self.closed {
            self.knots[0].at
        } else {
            self.knots[spans].at
        };
        let mut points: Vec<Vec3> = (0..spans * PIECES).map(|i| self.at(i as f32 / PIECES as f32)).collect();
        points.push(end);
        points
    }

    /// Places on it `every` scene units, from its start to its end.
    pub fn steps(&self, every: f32) -> Vec<f32> {
        let mut out = Vec::new();
        if !(every > 0.0 && every.is_finite()) || self.spans() == 0 {
            return out;
        }
        let points = self.points();
        let whole: f32 = points.windows(2).map(|w| distance(w[0], w[1])).sum();
        let count = (whole / every).round().clamp(1.0, 10_000.0);
        let every = whole / count;
        let (mut gone, mut next) = (0.0, 0.0);
        for (i, w) in points.windows(2).enumerate() {
            let l = distance(w[0], w[1]);
            while next <= gone + l && l > 0.0 && (out.len() as f32) < count {
                out.push((i as f32 + (next - gone) / l) / PIECES as f32);
                next += every;
            }
            gone += l;
        }
        out.push(self.spans() as f32);
        out
    }
}

impl Draw3d<'_> {
    /// `spline`, in the stroke.
    pub fn spline(&mut self, spline: &Spline) -> &mut Self {
        let line = self.line();
        self.apart(|d| {
            d.stroke(line).polyline(&spline.points());
        })
    }

    /// Lines across `spline`, `width` scene units long and about `every` apart, level with the ground: how wide a road on it
    /// is, and how fast it bends.
    pub fn ribs(&mut self, spline: &Spline, width: f32, every: f32) -> &mut Self {
        let line = self.line();
        self.apart(|d| {
            d.stroke(line);
            for t in spline.steps(every) {
                let (at, way) = (spline.at(t), spline.way(t));
                let side = unit(cross(way, [0.0, 1.0, 0.0])).unwrap_or([1.0, 0.0, 0.0]);
                d.segment(along(at, side, -width / 2.0), along(at, side, width / 2.0));
            }
        })
    }
}
