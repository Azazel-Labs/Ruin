//! The curve math both renderers share for paths covered from their edges: the closest point on a line or a
//! quadratic curve, how many times a ray from a point crosses one, and cubic curves turned into quadratic ones.
//! paths.wgsl has each function, in this order of operations.

use crate::paint::vector::Point;

#[inline]
fn sub(a: Point, b: Point) -> Point {
    [a[0] - b[0], a[1] - b[1]]
}

#[inline]
fn dot(a: Point, b: Point) -> f32 {
    a[0] * b[0] + a[1] * b[1]
}

/// The point at `t` on the quadratic curve from `a` through control `c` to `b` (paths.wgsl `quad_point`).
#[inline]
pub fn quad_point(a: Point, c: Point, b: Point, t: f32) -> Point {
    let u = 1.0 - t;
    let (k0, k1, k2) = (u * u, 2.0 * u * t, t * t);
    [a[0] * k0 + c[0] * k1 + b[0] * k2, a[1] * k0 + c[1] * k1 + b[1] * k2]
}

/// The curve's derivative at `t` (paths.wgsl `quad_deriv`).
#[inline]
pub fn quad_deriv(a: Point, c: Point, b: Point, t: f32) -> Point {
    let (u, v) = (2.0 * (1.0 - t), 2.0 * t);
    [
        (c[0] - a[0]) * u + (b[0] - c[0]) * v,
        (c[1] - a[1]) * u + (b[1] - c[1]) * v,
    ]
}

/// The real cube root, as paths.wgsl takes it: `sign(x) * pow(|x|, 1/3)`.
#[inline]
fn cbrt_signed(x: f32) -> f32 {
    let s = if x < 0.0 {
        -1.0
    } else if x > 0.0 {
        1.0
    } else {
        0.0
    };
    s * x.abs().powf(1.0 / 3.0)
}

/// The parameter of the point on the quadratic curve `a`, `c`, `b` closest to `p` (paths.wgsl `quad_closest`).
///
/// The closest point solves a cubic, taken in closed form (Cardano, the larger cube root taken without
/// cancellation and the other from it), every root clamped to the curve and its ends always considered; two Newton
/// steps, each kept only when it comes closer, then polish it. A curve nearly straight, where the cubic is badly
/// conditioned in f32, starts from the point's projection on its chord instead.
pub fn quad_closest(p: Point, a: Point, c: Point, b: Point) -> f32 {
    QuadClosest::new(a, c, b).closest(p)
}

/// A quadratic curve, with what [`quad_closest`] works out of it that's the same for every point.
#[derive(Clone, Copy)]
pub(crate) struct QuadClosest {
    a: Point,
    c: Point,
    b: Point,
    e: Point,
    f: Point,
    ch: Point,
    /// The lengths of `ch` and `e`, squared, and whether it's nearly straight.
    ll: f32,
    ee: f32,
    straight: bool,
    /// The cubic's parts.
    kk: f32,
    kx: f32,
}

impl QuadClosest {
    pub(crate) fn new(a: Point, c: Point, b: Point) -> QuadClosest {
        let e = sub(c, a);
        let f = [a[0] - 2.0 * c[0] + b[0], a[1] - 2.0 * c[1] + b[1]];
        let ee = dot(e, e);
        let ff = dot(f, f);
        let ch = sub(b, a);
        let ll = dot(ch, ch);
        let kk = 1.0 / ff;
        QuadClosest {
            a,
            c,
            b,
            e,
            f,
            ch,
            ll,
            ee,
            straight: ff <= 1e-4 * ee.max(ll),
            kk,
            kx: kk * dot(e, f),
        }
    }

    /// [`quad_closest`] to `p`.
    pub(crate) fn closest(&self, p: Point) -> f32 {
        let &QuadClosest {
            a, c, b, e, f, kk, kx, ..
        } = self;
        let mut cand = [0.0f32, 1.0, 0.0, 0.0, 0.0];
        let n;
        if self.straight {
            if self.ll > 0.0 {
                cand[2] = (dot(sub(p, a), self.ch) / self.ll).clamp(0.0, 1.0);
            }
            n = 3;
        } else {
            let d = sub(a, p);
            let ky = kk * (2.0 * self.ee + dot(d, f)) / 3.0;
            let kz = kk * dot(d, e);
            let pp = ky - kx * kx;
            let qq = kx * (2.0 * kx * kx - 3.0 * ky) + kz;
            let h = qq * qq + 4.0 * pp * pp * pp;
            if h >= 0.0 {
                let hs = h.sqrt();
                let sq = if qq >= 0.0 { hs } else { -hs };
                let u = cbrt_signed(-0.5 * (qq + sq));
                let v = if u != 0.0 { -pp / u } else { 0.0 };
                cand[2] = u + v - kx;
                n = 3;
            } else {
                let z = (-pp).sqrt();
                let ang = (qq / (pp * z * 2.0)).clamp(-1.0, 1.0).acos() / 3.0;
                let m = ang.cos();
                let k = ang.sin() * 1.732_050_8;
                cand[2] = (m + m) * z - kx;
                cand[3] = (-k - m) * z - kx;
                cand[4] = (k - m) * z - kx;
                n = 5;
            }
        }
        let mut best = f32::MAX;
        let mut bt = 0.0f32;
        for &t in &cand[..n] {
            let t = t.clamp(0.0, 1.0);
            let q = sub(quad_point(a, c, b, t), p);
            let dd = dot(q, q);
            if dd < best {
                best = dd;
                bt = t;
            }
        }
        for _ in 0..2 {
            let q = sub(quad_point(a, c, b, bt), p);
            let dp = quad_deriv(a, c, b, bt);
            let g = dot(q, dp);
            let gp = dot(dp, dp) + 2.0 * dot(q, f);
            if gp > 0.0 {
                let tn = (bt - g / gp).clamp(0.0, 1.0);
                let qn = sub(quad_point(a, c, b, tn), p);
                let dn = dot(qn, qn);
                if dn <= best {
                    best = dn;
                    bt = tn;
                }
            }
        }
        bt
    }
}

/// The parameter of the point on the line from `a` to `b` closest to `p` (paths.wgsl `line_closest`).
#[inline]
pub fn line_closest(p: Point, a: Point, b: Point) -> f32 {
    let d = sub(b, a);
    let l = dot(d, d);
    if l > 0.0 {
        (dot(sub(p, a), d) / l).clamp(0.0, 1.0)
    } else {
        0.0
    }
}

/// Where along a quadratic curve monotone in y (its ys `a`, `c`, `b`) it reaches height `y` (paths.wgsl
/// `mono_root`): of the two roots, the one in [0, 1] or nearest it.
pub fn mono_root(a: f32, c: f32, b: f32, y: f32) -> f32 {
    let qa = a - 2.0 * c + b;
    let qb = 2.0 * (c - a);
    let qc = a - y;
    let mut t = 0.0;
    if qa.abs() <= 1e-7 * (qb.abs() + qc.abs()) {
        if qb != 0.0 {
            t = -qc / qb;
        }
    } else {
        let s = (qb * qb - 4.0 * qa * qc).max(0.0).sqrt();
        let q = -0.5 * (qb + if qb >= 0.0 { s } else { -s });
        if q != 0.0 {
            let (t1, t2) = (q / qa, qc / q);
            let e1 = (-t1).max(t1 - 1.0).max(0.0);
            let e2 = (-t2).max(t2 - 1.0).max(0.0);
            t = if e2 <= e1 { t2 } else { t1 };
        }
    }
    t.clamp(0.0, 1.0)
}

/// Where an edge monotone in y (a line from `a` to `b`, or a quadratic curve through `c` when it has one) crosses the
/// row through `p` (paths.wgsl `edge_crossing`): which way it goes, 1 down and -1 up for a row at a height in [its
/// top, its bottom), 0 for none; and whether it crosses strictly right of `p`. A ray from `p` toward +x crosses
/// it if so, one toward -x if not ([`winding`]); and `p` is on its left if so going down, if not going up.
pub fn edge_crossing(p: Point, a: Point, c: Option<Point>, b: Point) -> (i32, bool) {
    let dir = if a[1] <= p[1] && b[1] > p[1] {
        1
    } else if a[1] > p[1] && b[1] <= p[1] {
        -1
    } else {
        return (0, false);
    };
    let (lo, hi) = match c {
        Some(c) => (a[0].min(c[0]).min(b[0]), a[0].max(c[0]).max(b[0])),
        None => (a[0].min(b[0]), a[0].max(b[0])),
    };
    let right = if p[0] >= hi {
        false
    } else if p[0] < lo {
        true
    } else {
        let x = match c {
            Some(c) => {
                let t = mono_root(a[1], c[1], b[1], p[1]);
                let u = 1.0 - t;
                a[0] * (u * u) + c[0] * (2.0 * u * t) + b[0] * (t * t)
            }
            None => a[0] + (p[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0]),
        };
        x > p[0]
    };
    (dir, right)
}

/// Which way [`winding`] counts edges from its point.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Ray {
    /// Toward +x.
    Right,
    /// Toward -x.
    Left,
}

ruin_css::when!(Ray: Left else Right);

/// How an edge crossing as [`edge_crossing`] has it winds around its point, counted along `ray` (paths.wgsl
/// `winding`): the two rays count the same around a closed path.
pub fn winding((dir, right): (i32, bool), ray: Ray) -> i32 {
    match (ray, right) {
        (Ray::Right, true) => dir,
        (Ray::Left, false) => -dir,
        _ => 0,
    }
}

/// The parameter in (0, 1) where a quadratic curve's y turns, if it does.
pub fn quad_y_extremum(a: Point, c: Point, b: Point) -> Option<f32> {
    let den = a[1] - 2.0 * c[1] + b[1];
    if den == 0.0 {
        return None;
    }
    let t = (a[1] - c[1]) / den;
    (t > 0.0 && t < 1.0).then_some(t)
}

/// A quadratic curve split at `t`: the two halves' control points and the point they share.
pub fn split_quad(a: Point, c: Point, b: Point, t: f32) -> (Point, Point, Point) {
    let lerp = |p: Point, q: Point| [p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t];
    let (c0, c1) = (lerp(a, c), lerp(c, b));
    (c0, lerp(c0, c1), c1)
}

/// How far, at most, a cubic curve strays from the quadratic one whose control is `(3 (p1 + p2) - p0 - p3) / 4`:
/// `sqrt(3) / 36 |p3 - 3 p2 + 3 p1 - p0|`.
fn cubic_quad_error(c: &[Point; 4]) -> f32 {
    let d = [
        c[3][0] - 3.0 * c[2][0] + 3.0 * c[1][0] - c[0][0],
        c[3][1] - 3.0 * c[2][1] + 3.0 * c[1][1] - c[0][1],
    ];
    dot(d, d).sqrt() * (1.732_050_8 / 36.0)
}

/// The deepest a cubic curve is halved into quadratic ones: at most 2^8 pieces.
const MAX_CUBIC_DEPTH: u32 = 8;

/// Appends quadratic curves (control, end) that follow the cubic curve `c` within `tolerance`, halving it until
/// each piece does (or `MAX_CUBIC_DEPTH` halvings).
pub fn cubic_to_quads(c: [Point; 4], tolerance: f32, out: &mut Vec<(Point, Point)>) {
    let mut stack: Vec<([Point; 4], u32)> = vec![(c, 0)];
    while let Some((q, depth)) = stack.pop() {
        if cubic_quad_error(&q) <= tolerance || depth >= MAX_CUBIC_DEPTH {
            let ctrl = [
                (3.0 * (q[1][0] + q[2][0]) - q[0][0] - q[3][0]) * 0.25,
                (3.0 * (q[1][1] + q[2][1]) - q[0][1] - q[3][1]) * 0.25,
            ];
            out.push((ctrl, q[3]));
            continue;
        }
        let mid = |p: Point, q: Point| [(p[0] + q[0]) * 0.5, (p[1] + q[1]) * 0.5];
        let (ab, bc, cd) = (mid(q[0], q[1]), mid(q[1], q[2]), mid(q[2], q[3]));
        let (abc, bcd) = (mid(ab, bc), mid(bc, cd));
        let m = mid(abc, bcd);
        stack.push(([m, bcd, cd, q[3]], depth + 1));
        stack.push(([q[0], ab, abc, m], depth + 1));
    }
}

/// The smallest and largest singular values of the 2x2 matrix whose columns are `j`'s (`[j0, j1]` and `[j2, j3]`):
/// how few and how many local units a device pixel spans, the least and the most along any direction (paths.wgsl
/// `jacobian_extents`).
pub fn jacobian_extents(j: [f32; 4]) -> (f32, f32) {
    let p = j[0] * j[0] + j[1] * j[1];
    let q = j[2] * j[2] + j[3] * j[3];
    let r = j[0] * j[2] + j[1] * j[3];
    let mean = 0.5 * (p + q);
    let disc = (0.25 * (p - q) * (p - q) + r * r).sqrt();
    ((mean - disc).max(0.0).sqrt(), (mean + disc).sqrt())
}
