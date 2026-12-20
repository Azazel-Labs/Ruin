//! Hidden lines: the parts of a stroke behind a solid sphere, capsule or block, found along each line and arc so they
//! can be drawn faded (or left out) apart from the parts in sight.

use super::{Projection, add, cross, dot, len, scale, sub};
use crate::paint::view3d::{Geometry, Shape3d, Vec3};

/// A solid that hides what's behind it, in the camera's coordinates.
#[derive(Clone, Copy, Debug)]
pub(in crate::paint::view3d) enum Solid {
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
        block: crate::paint::view3d::solids::Block,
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
    pub(in crate::paint::view3d) fn find_solids(&mut self, shapes: &[Shape3d]) {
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
        sorted_by_sight(&self.solids, at, [t0, t1], n, extra, want, out);
    }

    /// The stretches of the line from `q0` to `q1` (as shares of it) hidden (`want` true) or in sight. Only the
    /// solids that can come between the eye and some point of it are tested: those whose bounding balls reach
    /// into the wedge from the eye through the line, nearer than its far end.
    pub(super) fn line_by_sight(&self, q0: Vec3, q1: Vec3, want: bool, out: &mut Vec<[f32; 2]>) {
        let near: Vec<Solid> = self.solids.iter().copied().filter(|s| may_hide(s, q0, q1)).collect();
        if near.is_empty() {
            if !want {
                out.push([0.0, 1.0]);
            }
            return;
        }
        let d = sub(q1, q0);
        // Where the line comes nearest the ray to each solid's middle (and a rod's ends).
        let mut extra = Vec::with_capacity(near.len() * 3);
        for s in &near {
            match *s {
                Solid::Ball { c, .. } | Solid::Block { c, .. } => extra.extend(nearest(q0, d, c)),
                Solid::Rod { a, b, .. } => extra.extend(
                    [a, b, scale(add(a, b), 0.5)]
                        .into_iter()
                        .filter_map(|p| nearest(q0, d, p)),
                ),
            }
        }
        sorted_by_sight(
            &near,
            |t| add(q0, scale(d, t)),
            [0.0, 1.0],
            LINE_SAMPLES,
            &extra,
            want,
            out,
        );
    }

    /// How many samples a stretch of an arc `sweep` radians long takes.
    pub(super) fn arc_samples(sweep: f32) -> usize {
        ((sweep.abs() / std::f32::consts::TAU * TURN_SAMPLES).ceil() as usize).clamp(4, TURN_SAMPLES as usize)
    }
}

/// The stretches of `[t0, t1]` where `at(t)` is hidden by one of `solids` (`want` true) or in sight (false), after
/// what `out` holds: see [`Projection::sorted_by_sight`].
fn sorted_by_sight(
    solids: &[Solid],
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
    let mut was = hidden_by(solids, at(t0));
    for w in ts.windows(2) {
        let now = hidden_by(solids, at(w[1]));
        if now == was {
            continue;
        }
        // Where it changes, between w[0] (as `was`) and w[1].
        let (mut lo, mut hi) = (w[0], w[1]);
        for _ in 0..BISECT {
            let m = (lo + hi) / 2.0;
            if hidden_by(solids, at(m)) == was {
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

/// Whether one of `solids` is between the eye and `q` (camera coordinates).
fn hidden_by(solids: &[Solid], q: Vec3) -> bool {
    let d = len(q);
    if !(d > 0.0 && d.is_finite()) {
        return false;
    }
    let dir = scale(q, 1.0 / d);
    let before = d * (1.0 - SURFACE);
    solids.iter().any(|s| {
        match *s {
            Solid::Ball { c, r } => ball_hit(dir, c, r),
            Solid::Rod { a, b, r } => rod_hit(dir, a, b, r),
            Solid::Block { c, ref block } => crate::paint::view3d::solids::block_hit(dir, c, block).map(|(t, _)| t),
        }
        .is_some_and(|t| t > 0.0 && t < before)
    })
}

/// A ball round solid `s`: its middle and a radius it's all within.
fn bound(s: &Solid) -> (Vec3, f32) {
    match *s {
        Solid::Ball { c, r } => (c, r),
        Solid::Rod { a, b, r } => (scale(add(a, b), 0.5), len(sub(b, a)) / 2.0 + r),
        Solid::Block { c, ref block } => (c, block.corners(c).iter().map(|q| len(sub(*q, c))).fold(0.0, f32::max)),
    }
}

/// Whether solid `s` can come between the eye and a point of the line from `q0` to `q1`: its bounding ball
/// reaches into the wedge of rays from the eye through the line, nearer than the line's far end. True where
/// the wedge has no width (the line runs toward the eye), so nothing is left out.
fn may_hide(s: &Solid, q0: Vec3, q1: Vec3) -> bool {
    let (c, r) = bound(s);
    if !(r.is_finite() && c.iter().all(|v| v.is_finite())) {
        return true;
    }
    if len(c) - r >= len(q0).max(len(q1)) {
        return false;
    }
    let n = cross(q0, q1);
    let nl = len(n);
    if nl.is_nan() || nl <= 1e-9 * len(q0) * len(q1) {
        return true;
    }
    let n = scale(n, 1.0 / nl);
    if dot(c, n).abs() > r {
        return false;
    }
    // Each side plane through the eye and an end, facing the other end.
    let side = |e: Vec3, other: Vec3| {
        let m = cross(e, n);
        let ml = len(m);
        if ml.is_nan() || ml <= 0.0 {
            return true;
        }
        let m = scale(m, if dot(m, other) < 0.0 { -1.0 / ml } else { 1.0 / ml });
        dot(c, m) >= -r
    };
    side(q0, q1) && side(q1, q0)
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

    #[test]
    fn a_line_is_tested_against_every_solid_that_hides_a_point_of_it_and_not_those_off_to_its_side() {
        // A seeded spread of solids and lines in front of the eye: any solid that hides a point of a line passes
        // the cull for that line.
        let mut seed = 7u32;
        let mut r = || {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (seed >> 8) as f32 / (1u32 << 24) as f32
        };
        let at = |r: &mut dyn FnMut() -> f32| [r() * 40.0 - 20.0, r() * 40.0 - 20.0, 5.0 + r() * 60.0];
        let mut solids = Vec::new();
        for k in 0..60 {
            let c = at(&mut r);
            solids.push(match k % 3 {
                0 => Solid::Ball { c, r: 0.5 + r() * 3.0 },
                1 => Solid::Rod {
                    a: c,
                    b: add(c, [r() * 6.0 - 3.0, r() * 6.0 - 3.0, r() * 6.0 - 3.0]),
                    r: 0.3 + r() * 1.5,
                },
                _ => Solid::Block {
                    c,
                    block: crate::paint::view3d::solids::Block {
                        axes: [
                            [1.0 + r() * 2.0, 0.0, 0.0],
                            [0.0, 1.0 + r() * 3.0, 0.0],
                            [0.0, 0.0, 1.0 + r() * 2.0],
                        ],
                        taper: r() * 0.5,
                    },
                },
            });
        }
        let (mut tested, mut culled) = (0, 0);
        for _ in 0..200 {
            let (q0, q1) = (at(&mut r), at(&mut r));
            for s in &solids {
                let kept = may_hide(s, q0, q1);
                culled += usize::from(!kept);
                for i in 0..=64 {
                    let q = add(q0, scale(sub(q1, q0), i as f32 / 64.0));
                    if hidden_by(std::slice::from_ref(s), q) {
                        tested += 1;
                        assert!(kept, "{s:?} hides {q:?} on {q0:?}..{q1:?} but was culled");
                    }
                }
            }
        }
        assert!(
            tested > 100 && culled > 200 * 60 / 2,
            "{tested} hidden points, {culled} culled"
        );
    }
}
