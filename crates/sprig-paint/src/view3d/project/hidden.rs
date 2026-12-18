//! Hidden lines: the parts of a stroke behind a solid sphere, capsule or block, found along each line and arc so they
//! can be drawn faded (or left out) apart from the parts in sight.

use super::{Projection, add, cross, dot, len, scale, sub};
use crate::view3d::{Geometry, Shape3d, Vec3};

/// A solid that hides what's behind it, in the camera's coordinates.
#[derive(Clone, Copy, Debug)]
pub(in crate::view3d) enum Solid {
    Ball {
        c: Vec3,
        r: f32,
    },
    Rod {
        a: Vec3,
        b: Vec3,
        r: f32,
    },
    Block {
        c: Vec3,
        block: crate::view3d::solids::Block,
    },
}

/// How much nearer than a point a solid's surface must be to hide it, as a share of the point's distance: a ring
/// drawn on a ball's near side stays in sight.
const SURFACE: f32 = 1e-3;

/// How many times a change from seen to hidden is halved to find where it is.
const BISECT: u32 = 16;

/// Samples along a line, besides those nearest each solid.
const LINE_SAMPLES: usize = 32;

/// Samples along a whole turn of an arc.
const TURN_SAMPLES: f32 = 96.0;

impl Projection {
    /// Takes the filled spheres, capsules and blocks of `shapes` as the solids that hide lines behind them.
    pub(in crate::view3d) fn find_solids(&mut self, shapes: &[Shape3d]) {
        self.solids.clear();
        for s in shapes.iter().filter(|s| s.fill.is_some_and(|c| c.a > 0.0)) {
            match &s.geometry {
                Geometry::Sphere { center, radius, .. } => {
                    let c = self.view(*center);
                    if let Some(r) = self.units(*radius, c[2]) {
                        self.solids.push(Solid::Ball { c, r });
                    }
                }
                Geometry::Capsule { ends, radius, .. } => {
                    let (a, b) = (self.view(ends[0]), self.view(ends[1]));
                    if let Some(r) = self.units(*radius, (a[2] + b[2]) / 2.0) {
                        self.solids.push(Solid::Rod { a, b, r });
                    }
                }
                Geometry::Block {
                    center, axes, taper, ..
                } => {
                    if let Some((c, block)) = self.block(*center, *axes, *taper) {
                        self.solids.push(Solid::Block { c, block });
                    }
                }
                _ => {}
            }
        }
    }

    /// Whether a solid is between the eye and `q` (camera coordinates).
    pub(super) fn hidden(&self, q: Vec3) -> bool {
        let d = len(q);
        if !(d > 0.0 && d.is_finite()) {
            return false;
        }
        let dir = scale(q, 1.0 / d);
        let before = d * (1.0 - SURFACE);
        self.solids.iter().any(|s| {
            match *s {
                Solid::Ball { c, r } => ball_hit(dir, c, r),
                Solid::Rod { a, b, r } => rod_hit(dir, a, b, r),
                Solid::Block { c, ref block } => crate::view3d::solids::block_hit(dir, c, block).map(|(t, _)| t),
            }
            .is_some_and(|t| t > 0.0 && t < before)
        })
    }

    /// The stretches of `[t0, t1]` where `at(t)` is hidden (`want` true) or in sight (false), after what `out`
    /// holds. `extra` are parameters worth testing besides `n` even steps (where a solid is likeliest to hide).
    pub(super) fn sorted_by_sight(
        &self,
        at: impl Fn(f32) -> Vec3,
        [t0, t1]: [f32; 2],
        n: usize,
        extra: &[f32],
        want: bool,
        out: &mut Vec<[f32; 2]>,
    ) {
        let mut ts: Vec<f32> = (0..=n).map(|i| t0 + (t1 - t0) * i as f32 / n as f32).collect();
        ts.extend(extra.iter().copied().filter(|t| *t > t0 && *t < t1));
        ts.sort_by(f32::total_cmp);
        let mut from = t0;
        let mut was = self.hidden(at(t0));
        for w in ts.windows(2) {
            let now = self.hidden(at(w[1]));
            if now == was {
                continue;
            }
            // Where it changes, between w[0] (as `was`) and w[1].
            let (mut lo, mut hi) = (w[0], w[1]);
            for _ in 0..BISECT {
                let m = (lo + hi) / 2.0;
                if self.hidden(at(m)) == was {
                    lo = m;
                } else {
                    hi = m;
                }
            }
            let cut = (lo + hi) / 2.0;
            if was == want && cut > from {
                out.push([from, cut]);
            }
            from = cut;
            was = now;
        }
        if was == want && t1 > from {
            out.push([from, t1]);
        }
    }

    /// The stretches of the line from `q0` to `q1` (as shares of it) hidden (`want` true) or in sight.
    pub(super) fn line_by_sight(&self, q0: Vec3, q1: Vec3, want: bool, out: &mut Vec<[f32; 2]>) {
        let d = sub(q1, q0);
        // Where the line comes nearest the ray to each solid's middle (and a rod's ends).
        let mut extra = Vec::with_capacity(self.solids.len() * 3);
        for s in &self.solids {
            match *s {
                Solid::Ball { c, .. } | Solid::Block { c, .. } => extra.extend(nearest(q0, d, c)),
                Solid::Rod { a, b, .. } => extra.extend(
                    [a, b, scale(add(a, b), 0.5)]
                        .into_iter()
                        .filter_map(|p| nearest(q0, d, p)),
                ),
            }
        }
        self.sorted_by_sight(|t| add(q0, scale(d, t)), [0.0, 1.0], LINE_SAMPLES, &extra, want, out);
    }

    /// How many samples a stretch of an arc `sweep` radians long takes.
    pub(super) fn arc_samples(sweep: f32) -> usize {
        ((sweep.abs() / std::f32::consts::TAU * TURN_SAMPLES).ceil() as usize).clamp(4, TURN_SAMPLES as usize)
    }
}

/// Where the line `q0 + t d` comes nearest the ray from the eye through `p`, as `t`.
fn nearest(q0: Vec3, d: Vec3, p: Vec3) -> Option<f32> {
    // Closest points of two lines: q0 + t d and s p.
    let n = cross(d, p);
    let nn = dot(n, n);
    if nn <= 1e-12 * dot(d, d) * dot(p, p) {
        return None;
    }
    let t = dot(cross(scale(q0, -1.0), p), n) / nn;
    t.is_finite().then_some(t)
}

/// How far along unit ray `dir` from the eye it first meets the ball round `c`, radius `r`; `None` when it
/// misses, or the eye is inside.
fn ball_hit(dir: Vec3, c: Vec3, r: f32) -> Option<f32> {
    let b = dot(dir, c);
    let k = dot(c, c) - r * r;
    if k <= 0.0 {
        return None;
    }
    let h = b * b - k;
    (h >= 0.0).then(|| b - h.sqrt())
}

/// How far along unit ray `dir` from the eye it first meets the capsule from `a` to `b`, radius `r`.
fn rod_hit(dir: Vec3, a: Vec3, b: Vec3, r: f32) -> Option<f32> {
    let ba = sub(b, a);
    let oa = scale(a, -1.0);
    let baba = dot(ba, ba);
    let bard = dot(ba, dir);
    let baoa = dot(ba, oa);
    let rdoa = dot(dir, oa);
    let oaoa = dot(oa, oa);
    let k2 = baba - bard * bard;
    let k1 = baba * rdoa - baoa * bard;
    let k0 = baba * oaoa - baoa * baoa - r * r * baba;
    let h = k1 * k1 - k2 * k0;
    if h < 0.0 {
        return None;
    }
    if k2 > 1e-12 * baba {
        let t = (-k1 - h.sqrt()) / k2;
        let y = baoa + t * bard;
        if y > 0.0 && y < baba {
            return Some(t);
        }
    }
    // The ray meets the body's cylinder past an end (or runs along it): it meets an end's ball first, if any.
    match [a, b].map(|e| ball_hit(dir, e, r)) {
        [Some(x), Some(y)] => Some(x.min(y)),
        [x, y] => x.or(y),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ray_meets_a_ball_and_a_rod_where_their_surfaces_are() {
        let t = ball_hit([0.0, 0.0, 1.0], [0.0, 0.0, 10.0], 2.0).unwrap();
        assert!((t - 8.0).abs() < 1e-4);
        assert!(ball_hit([0.0, 1.0, 0.0], [0.0, 0.0, 10.0], 2.0).is_none());
        // Across the body, and at an end's cap.
        let t = rod_hit([0.0, 0.0, 1.0], [-3.0, 0.0, 10.0], [3.0, 0.0, 10.0], 1.0).unwrap();
        assert!((t - 9.0).abs() < 1e-4, "{t}");
        let dir = [3.5f32, 0.0, 10.0];
        let l = len(dir);
        let t = rod_hit(dir.map(|v| v / l), [-3.0, 0.0, 10.0], [3.0, 0.0, 10.0], 1.0).unwrap();
        let p = scale(dir, t / l);
        assert!((len(sub(p, [3.0, 0.0, 10.0])) - 1.0).abs() < 1e-3, "{p:?}");
        assert!(rod_hit([0.0, 1.0, 0.0], [-3.0, 0.0, 10.0], [3.0, 0.0, 10.0], 1.0).is_none());
    }
}
