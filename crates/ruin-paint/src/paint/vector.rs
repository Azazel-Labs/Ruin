//! Vector paths: SVG path data and shapes, flattened to lines and stroked, for [`crate::paint::cpu::path_mask`] to fill.
//!
//! A path is kept in its own coordinates and drawn through an affine [`Transform`]. Curves are flattened in device
//! space to a tenth of a pixel, and strokes are outlined before the transform, so a stretched stroke is stretched
//! as SVG stretches it.

mod parse;

use std::f32::consts::PI;
use std::sync::Arc;

pub use parse::{parse_numbers, parse_path_data, parse_transform};
pub use ruin_layout::fx::Polyline;

pub type Point = [f32; 2];

/// An affine transform `[a, b, c, d, e, f]`, in SVG's order: x' = a x + c y + e, y' = b x + d y + f.
pub type Transform = [f32; 6];

pub const IDENTITY: Transform = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];

/// `p` through `t`.
pub fn apply(t: &Transform, p: Point) -> Point {
    [t[0] * p[0] + t[2] * p[1] + t[4], t[1] * p[0] + t[3] * p[1] + t[5]]
}

/// `inner`, then `outer`.
pub fn concat(outer: &Transform, inner: &Transform) -> Transform {
    let [a1, b1, c1, d1, e1, f1] = *outer;
    let [a2, b2, c2, d2, e2, f2] = *inner;
    [
        a1 * a2 + c1 * b2,
        b1 * a2 + d1 * b2,
        a1 * c2 + c1 * d2,
        b1 * c2 + d1 * d2,
        a1 * e2 + c1 * f2 + e1,
        b1 * e2 + d1 * f2 + f1,
    ]
}

/// The transform that undoes `t`, if it has one.
pub fn invert(t: &Transform) -> Option<Transform> {
    let [a, b, c, d, e, f] = *t;
    let det = a * d - b * c;
    if det.abs() < 1e-12 || !det.is_finite() {
        return None;
    }
    let (a2, b2, c2, d2) = (d / det, -b / det, -c / det, a / det);
    Some([a2, b2, c2, d2, -(a2 * e + c2 * f), -(b2 * e + d2 * f)])
}

/// Whether `t` only moves things.
#[inline]
pub fn is_translation(t: &Transform) -> bool {
    t[0] == 1.0 && t[1] == 0.0 && t[2] == 0.0 && t[3] == 1.0
}

/// Whether `t` takes whole pixels to whole pixels: it moves them by a whole number of them, and at most turns them by
/// quarters or mirrors them. Give or take rounding, as `rotate(180deg)`'s sine isn't quite 0: up to a 256th of a pixel,
/// which covers no pixel a 255th more or less.
pub fn keeps_pixels(t: &Transform) -> bool {
    let near = |v: f32, to: f32| (v - to).abs() < 1e-5;
    let [a, b, c, d, e, f] = t.map(f32::abs);
    let (along, across) = (near(a, 1.0) && near(d, 1.0), near(b, 1.0) && near(c, 1.0));
    ((along && near(b, 0.0) && near(c, 0.0)) || (across && near(a, 0.0) && near(d, 0.0))) && whole(e) && whole(f)
}

/// Whether `v`, not under 0, is a whole number, give or take a 256th. Asked of every transform an animation moves:
/// `f32::round` is a call where a processor may have no instruction for it.
fn whole(v: f32) -> bool {
    // From 2^23 on, every number is whole.
    const ALL_WHOLE: f32 = 8_388_608.0;
    if v < ALL_WHOLE {
        (v - ((v + 0.5) as i32) as f32).abs() <= 1.0 / 256.0
    } else {
        v.is_finite()
    }
}

/// The bounds of the rectangle `x0, y0, x1, y1` through `t`.
pub fn bounds(t: &Transform, r: [f32; 4]) -> [f32; 4] {
    let ps = [[r[0], r[1]], [r[2], r[1]], [r[0], r[3]], [r[2], r[3]]].map(|p| apply(t, p));
    let mut b = [f32::INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY];
    for p in ps {
        b = [b[0].min(p[0]), b[1].min(p[1]), b[2].max(p[0]), b[3].max(p[1])];
    }
    b
}

/// How much `t` scales lengths at most (its largest singular value).
pub fn max_scale(t: &Transform) -> f32 {
    let [a, b, c, d, ..] = *t;
    let s = a * a + b * b + c * c + d * d;
    let det = a * d - b * c;
    let disc = (s * s - 4.0 * det * det).max(0.0).sqrt();
    ((s + disc) / 2.0).sqrt()
}

/// A projective map of the plane (a 3D transform seen through a perspective): see
/// [`crate::style::transform3d::Projective`].
pub type Projective = crate::style::transform3d::Projective;

/// How near the eye a point may come before it's taken as behind it: what a projective map would put at
/// w <= this isn't drawn, for a map whose w is 1 at its origin (see [`near_w`]).
pub const NEAR_W: f32 = 1e-4;

/// [`NEAR_W`] for map `m`, whose w may be at any scale: an inverted map's entries are divided by the largest, which
/// for one far down a page is how far down it is, and its w's then are as many times smaller. Both renderers use it
/// (paint.wgsl `near_w`).
#[inline]
pub fn near_w(m: &Projective) -> f32 {
    NEAR_W * m[6].abs().max(m[7].abs()).max(m[8].abs())
}

/// Where a page pixel reads what a projection `h` holds ([`crate::paint::Cmd::PushProjection`]), drawn through transform
/// `fwd` (whose inverse is `inv`): page to the projection's outside coordinates, back through `h`, and to the
/// page again. `None` for one that shows nothing (flattened). Both renderers composite through it.
pub fn projection_from_page(fwd: &Transform, inv: &Transform, h: &Projective) -> Option<Projective> {
    let back = invert_projective(h)?;
    let m = concat_projective(&projective_of(fwd), &concat_projective(&back, &projective_of(inv)));
    m.iter().all(|v| v.is_finite()).then_some(m)
}

/// `p` through projective map `m`: `None` when it lands at or behind the eye.
pub fn project(m: &Projective, p: Point) -> Option<Point> {
    let [a, b, c, d, e, f, g, h, i] = *m;
    let w = g * p[0] + h * p[1] + i;
    (w > near_w(m)).then(|| [(a * p[0] + c * p[1] + e) / w, (b * p[0] + d * p[1] + f) / w])
}

/// `inner`, then `outer`.
pub fn concat_projective(outer: &Projective, inner: &Projective) -> Projective {
    // Rows (a c e), (b d f), (g h i).
    let row = |m: &Projective, r: usize| match r {
        0 => [m[0], m[2], m[4]],
        1 => [m[1], m[3], m[5]],
        _ => [m[6], m[7], m[8]],
    };
    let col = |m: &Projective, c: usize| match c {
        0 => [m[0], m[1], m[6]],
        1 => [m[2], m[3], m[7]],
        _ => [m[4], m[5], m[8]],
    };
    let dot = |r: [f32; 3], c: [f32; 3]| r[0] * c[0] + r[1] * c[1] + r[2] * c[2];
    let e = |r: usize, c: usize| dot(row(outer, r), col(inner, c));
    [
        e(0, 0),
        e(1, 0),
        e(0, 1),
        e(1, 1),
        e(0, 2),
        e(1, 2),
        e(2, 0),
        e(2, 1),
        e(2, 2),
    ]
}

/// The 2D matrix `t` as a projective map.
pub fn projective_of(t: &Transform) -> Projective {
    let [a, b, c, d, e, f] = *t;
    [a, b, c, d, e, f, 0.0, 0.0, 1.0]
}

/// The map that undoes `m`, if it has one, scaled so its largest entry is 1 (a projective map is the same at
/// any positive scale: a point in front of the eye, w > 0, comes back with w > 0 too).
pub fn invert_projective(m: &Projective) -> Option<Projective> {
    let [a, b, c, d, e, f, g, h, i] = *m;
    // The adjugate of rows (a c e), (b d f), (g h i).
    let r0 = [d * i - f * h, e * h - c * i, c * f - e * d];
    let r1 = [f * g - b * i, a * i - e * g, e * b - a * f];
    let r2 = [b * h - d * g, c * g - a * h, a * d - c * b];
    let det = a * r0[0] + c * r1[0] + e * r2[0];
    if det.abs() < 1e-20 || !det.is_finite() {
        return None;
    }
    let inv = [r0[0], r1[0], r0[1], r1[1], r0[2], r1[2], r2[0], r2[1], r2[2]];
    let big = inv.iter().fold(0.0f32, |m, v| m.max(v.abs()));
    let k = big * det.signum();
    (big > 0.0 && big.is_finite()).then(|| inv.map(|v| v / k))
}

/// Where device point `p` lands in the coordinates a projective map draws from, its inverse being `inv`, and how
/// those coordinates change across the device there: the inverse's Jacobian, `[dx/dpx, dy/dpx, dx/dpy, dy/dpy]` (a
/// transform's order, as an affine inverse's first four). `None` for a point behind the eye. Both renderers draw
/// through it, in this order of operations (paint.wgsl `frame`).
#[inline]
pub fn projective_frame(inv: &Projective, p: Point) -> Option<(Point, [f32; 4])> {
    let [a, b, c, d, e, f, g, h, i] = *inv;
    let w = g * p[0] + h * p[1] + i;
    if w.is_nan() || w <= 0.0 {
        return None;
    }
    let l = [(a * p[0] + c * p[1] + e) / w, (b * p[0] + d * p[1] + f) / w];
    let j = [
        (a - l[0] * g) / w,
        (b - l[1] * g) / w,
        (c - l[0] * h) / w,
        (d - l[1] * h) / w,
    ];
    Some((l, j))
}

/// The most a projective map's reach past what it draws grows by, in local units ([`projective_reach`]).
pub const MAX_PROJECTIVE_REACH: f32 = 4096.0;

/// How far past the rectangle `x0, y0, x1, y1` what's drawn through a projective map may cover pixels, in the
/// rectangle's own units: the size of a device pixel there (the inverse's Jacobian's Frobenius norm, which is at
/// least its longest axis) at whichever corner in front of the eye has the largest, at most
/// [`MAX_PROJECTIVE_REACH`]. `fwd` is `inv` inverted by [`invert_projective`], as paint.wgsl's vertex stage inverts
/// it, so both renderers grow a draw by the same. Edges antialias within that of where they are.
pub fn projective_reach(fwd: &Projective, inv: &Projective, r: [f32; 4]) -> f32 {
    let [a, b, c, d, e, f, g, h, i] = *fwd;
    let near = near_w(fwd);
    let mut reach = 0.0f32;
    for [x, y] in [[r[0], r[1]], [r[2], r[1]], [r[2], r[3]], [r[0], r[3]]] {
        let w = g * x + h * y + i;
        if w > near {
            let p = [(a * x + c * y + e) / w, (b * x + d * y + f) / w];
            if let Some((_, j)) = projective_frame(inv, p) {
                reach = reach.max((j[0] * j[0] + j[1] * j[1] + j[2] * j[2] + j[3] * j[3]).sqrt());
            }
        }
    }
    reach.min(MAX_PROJECTIVE_REACH)
}

/// The bounds of the rectangle `x0, y0, x1, y1` through `m`, of the part of it in front of the eye (its edges
/// cut where they cross [`near_w`]): `None` when none of it is.
pub fn projective_bounds(m: &Projective, r: [f32; 4]) -> Option<[f32; 4]> {
    let [a, b, c, d, e, f, g, h, i] = *m;
    let corners = [[r[0], r[1]], [r[2], r[1]], [r[2], r[3]], [r[0], r[3]]];
    let near = near_w(m);
    let w = |p: Point| g * p[0] + h * p[1] + i;
    let to = |p: Point, w: f32| [(a * p[0] + c * p[1] + e) / w, (b * p[0] + d * p[1] + f) / w];
    let mut out = [f32::INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY];
    let mut add = |q: Point| out = [out[0].min(q[0]), out[1].min(q[1]), out[2].max(q[0]), out[3].max(q[1])];
    for k in 0..4 {
        let (p, q) = (corners[k], corners[(k + 1) % 4]);
        let (wp, wq) = (w(p), w(q));
        if wp > near {
            add(to(p, wp));
        }
        // An edge crossing the near limit adds where it crosses.
        if (wp > near) != (wq > near) {
            let t = (near - wp) / (wq - wp);
            let x = [p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t];
            add(to(x, near));
        }
    }
    (out[0] <= out[2] && out[1] <= out[3]).then_some(out)
}

/// Which of the two arcs between the same points on an ellipse: SVG's large-arc flag.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ArcSize {
    /// Half the ellipse or less.
    Small,
    /// Half the ellipse or more.
    Large,
}

ruin_css::when!(ArcSize: Large else Small);

/// Which way an arc turns, as it's seen on the page, where y goes down: SVG's sweep flag.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ArcTurn {
    Counterclockwise,
    Clockwise,
}

ruin_css::when!(ArcTurn: Clockwise else Counterclockwise);

/// One step of a path. `Move` starts a subpath, `Close` ends one with a line back to its start.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Seg {
    Move(Point),
    Line(Point),
    Quad(Point, Point),
    Cubic(Point, Point, Point),
    Close,
}

/// A path in its own coordinates, with a hash of its segments that renderers key cached masks by.
#[derive(Clone, Debug, Default)]
pub struct Path {
    segs: Vec<Seg>,
    key: u64,
    /// Whether it's made again for every frame (see [`Path::live`]).
    live: bool,
}

/// Paths with different keys differ, found without reading their segments.
impl PartialEq for Path {
    fn eq(&self, other: &Path) -> bool {
        // The same path (one `Arc` in two lists) is equal without reading its points.
        std::ptr::eq(self, other) || (self.key == other.key && self.live == other.live && self.segs == other.segs)
    }
}

impl Path {
    /// A path of these segments, as they are: what a [`PathBuilder`] finished, read back (a frame capture's).
    pub fn from_segs(segs: Vec<Seg>) -> Path {
        Path {
            key: key(&segs),
            segs,
            live: false,
        }
    }

    /// The path marked as made again for every frame, as a 3D view's shapes are, projected anew as it turns:
    /// renderers cover it from its edges, where they can, rather than rasterize a mask for one frame alone. A
    /// fresh frame draws it the same way, so an update matches one.
    pub fn live(mut self) -> Path {
        self.live = true;
        self
    }

    /// Whether it's [`Path::live`].
    pub fn is_live(&self) -> bool {
        self.live
    }

    pub fn segs(&self) -> &[Seg] {
        &self.segs
    }

    /// The path with every point moved through `t`.
    pub fn transformed(&self, t: &Transform) -> Path {
        let p = |q: &Point| apply(t, *q);
        let segs: Vec<Seg> = self
            .segs
            .iter()
            .map(|s| match s {
                Seg::Move(a) => Seg::Move(p(a)),
                Seg::Line(a) => Seg::Line(p(a)),
                Seg::Quad(c, a) => Seg::Quad(p(c), p(a)),
                Seg::Cubic(c1, c2, a) => Seg::Cubic(p(c1), p(c2), p(a)),
                Seg::Close => Seg::Close,
            })
            .collect();
        Path {
            key: key(&segs),
            segs,
            live: self.live,
        }
    }

    /// A hash of the segments: equal paths have equal keys.
    pub fn key(&self) -> u64 {
        self.key
    }

    pub fn is_empty(&self) -> bool {
        self.segs.iter().all(|s| matches!(s, Seg::Move(_) | Seg::Close))
    }
}

/// FNV-1a, 64-bit: a stable hash with no dependency.
pub(crate) struct Fnv(pub u64);

impl Fnv {
    pub fn new() -> Fnv {
        Fnv(0xcbf2_9ce4_8422_2325)
    }

    pub fn u32(&mut self, v: u32) {
        for b in v.to_le_bytes() {
            self.0 ^= u64::from(b);
            self.0 = self.0.wrapping_mul(0x0100_0000_01b3);
        }
    }

    pub fn f32(&mut self, v: f32) {
        self.u32(v.to_bits());
    }

    pub fn bytes(&mut self, v: &[u8]) {
        for &b in v {
            self.0 ^= u64::from(b);
            self.0 = self.0.wrapping_mul(0x0100_0000_01b3);
        }
    }
}

/// Builds a [`Path`].
#[derive(Default)]
pub struct PathBuilder {
    segs: Vec<Seg>,
    start: Point,
    cur: Point,
    /// Whether a subpath is open (the last step wasn't `Close`, and there's been a `Move`).
    open: bool,
}

impl PathBuilder {
    pub fn new() -> PathBuilder {
        PathBuilder::default()
    }

    /// The current point.
    pub fn current(&self) -> Point {
        self.cur
    }

    pub fn move_to(&mut self, p: Point) {
        self.segs.push(Seg::Move(p));
        (self.start, self.cur, self.open) = (p, p, true);
    }

    /// Starts a subpath at the current point when drawing follows a `Close` (or nothing).
    fn ensure_open(&mut self) {
        if !self.open {
            let p = self.cur;
            self.move_to(p);
        }
    }

    pub fn line_to(&mut self, p: Point) {
        self.ensure_open();
        self.segs.push(Seg::Line(p));
        self.cur = p;
    }

    pub fn quad_to(&mut self, c: Point, p: Point) {
        self.ensure_open();
        self.segs.push(Seg::Quad(c, p));
        self.cur = p;
    }

    pub fn cubic_to(&mut self, c1: Point, c2: Point, p: Point) {
        self.ensure_open();
        self.segs.push(Seg::Cubic(c1, c2, p));
        self.cur = p;
    }

    pub fn close(&mut self) {
        if self.open {
            self.segs.push(Seg::Close);
            self.cur = self.start;
            self.open = false;
        }
    }

    /// An elliptical arc to `p`, as SVG's `A` command draws it: radii `rx`, `ry`, the ellipse turned by `rotation`
    /// degrees, taking the large or small way round, and turning one way or the other.
    pub fn arc_to(&mut self, rx: f32, ry: f32, rotation: f32, size: ArcSize, turn: ArcTurn, p: Point) {
        let (large, sweep) = (size == ArcSize::Large, turn == ArcTurn::Clockwise);
        let p0 = self.cur;
        if p0 == p {
            return;
        }
        let (mut rx, mut ry) = (rx.abs(), ry.abs());
        if rx == 0.0 || ry == 0.0 {
            self.line_to(p);
            return;
        }
        // SVG's conversion from endpoints to a center (its implementation notes, F.6.5).
        let (s, c) = rotation.to_radians().sin_cos();
        let (dx, dy) = ((p0[0] - p[0]) / 2.0, (p0[1] - p[1]) / 2.0);
        let (x1, y1) = (c * dx + s * dy, -s * dx + c * dy);
        let lambda = (x1 * x1) / (rx * rx) + (y1 * y1) / (ry * ry);
        if lambda > 1.0 {
            let k = lambda.sqrt();
            rx *= k;
            ry *= k;
        }
        let (rx2, ry2) = (rx * rx, ry * ry);
        let num = rx2 * ry2 - rx2 * y1 * y1 - ry2 * x1 * x1;
        let den = rx2 * y1 * y1 + ry2 * x1 * x1;
        let mut k = if den > 0.0 { (num / den).max(0.0).sqrt() } else { 0.0 };
        if large == sweep {
            k = -k;
        }
        let (cx1, cy1) = (k * rx * y1 / ry, -k * ry * x1 / rx);
        let (cx, cy) = (
            c * cx1 - s * cy1 + (p0[0] + p[0]) / 2.0,
            s * cx1 + c * cy1 + (p0[1] + p[1]) / 2.0,
        );
        let angle = |u: Point, v: Point| (u[0] * v[1] - u[1] * v[0]).atan2(u[0] * v[0] + u[1] * v[1]);
        let u = [(x1 - cx1) / rx, (y1 - cy1) / ry];
        let v = [(-x1 - cx1) / rx, (-y1 - cy1) / ry];
        let theta = angle([1.0, 0.0], u);
        let mut delta = angle(u, v);
        if !sweep && delta > 0.0 {
            delta -= 2.0 * PI;
        } else if sweep && delta < 0.0 {
            delta += 2.0 * PI;
        }
        // Quarter turns at most, each a cubic.
        let n = (delta.abs() / (PI / 2.0) - 1e-4).ceil().max(1.0) as usize;
        let step = delta / n as f32;
        let k = 4.0 / 3.0 * (step / 4.0).tan();
        let map = |q: Point| [cx + c * rx * q[0] - s * ry * q[1], cy + s * rx * q[0] + c * ry * q[1]];
        for i in 0..n {
            let (s1, c1) = (theta + i as f32 * step).sin_cos();
            let (s2, c2) = (theta + (i + 1) as f32 * step).sin_cos();
            let end = if i + 1 == n { p } else { map([c2, s2]) };
            self.cubic_to(map([c1 - k * s1, s1 + k * c1]), map([c2 + k * s2, s2 - k * c2]), end);
        }
    }

    /// A rectangle, with corners rounded by `rx` and `ry` as SVG's `rect` rounds them.
    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, rx: f32, ry: f32) {
        if w <= 0.0 || h <= 0.0 {
            return;
        }
        let (rx, ry) = (rx.clamp(0.0, w / 2.0), ry.clamp(0.0, h / 2.0));
        if rx == 0.0 || ry == 0.0 {
            self.move_to([x, y]);
            self.line_to([x + w, y]);
            self.line_to([x + w, y + h]);
            self.line_to([x, y + h]);
            self.close();
            return;
        }
        self.move_to([x + rx, y]);
        self.line_to([x + w - rx, y]);
        self.arc_to(rx, ry, 0.0, ArcSize::Small, ArcTurn::Clockwise, [x + w, y + ry]);
        self.line_to([x + w, y + h - ry]);
        self.arc_to(rx, ry, 0.0, ArcSize::Small, ArcTurn::Clockwise, [x + w - rx, y + h]);
        self.line_to([x + rx, y + h]);
        self.arc_to(rx, ry, 0.0, ArcSize::Small, ArcTurn::Clockwise, [x, y + h - ry]);
        self.line_to([x, y + ry]);
        self.arc_to(rx, ry, 0.0, ArcSize::Small, ArcTurn::Clockwise, [x + rx, y]);
        self.close();
    }

    /// An ellipse, drawn clockwise from its rightmost point as SVG's `ellipse` and `circle` are.
    pub fn ellipse(&mut self, cx: f32, cy: f32, rx: f32, ry: f32) {
        if rx <= 0.0 || ry <= 0.0 {
            return;
        }
        // The usual four cubics, each a quarter turn.
        let k = 0.552_284_8;
        let (kx, ky) = (k * rx, k * ry);
        self.move_to([cx + rx, cy]);
        self.cubic_to([cx + rx, cy + ky], [cx + kx, cy + ry], [cx, cy + ry]);
        self.cubic_to([cx - kx, cy + ry], [cx - rx, cy + ky], [cx - rx, cy]);
        self.cubic_to([cx - rx, cy - ky], [cx - kx, cy - ry], [cx, cy - ry]);
        self.cubic_to([cx + kx, cy - ry], [cx + rx, cy - ky], [cx + rx, cy]);
        self.close();
    }

    /// A polyline through `points`, or the polygon they're the corners of for [`Polyline::Closed`].
    pub fn polyline(&mut self, points: &[Point], line: Polyline) {
        let Some((&first, rest)) = points.split_first() else {
            return;
        };
        self.move_to(first);
        for &p in rest {
            self.line_to(p);
        }
        if line == Polyline::Closed {
            self.close();
        }
    }

    /// Makes room for `n` more segments.
    pub fn reserve(&mut self, n: usize) {
        self.segs.reserve(n);
    }

    /// A builder that fills `path` again, reusing its memory: [`PathBuilder::finish_into`] puts it back.
    pub fn reuse(path: &mut Path) -> PathBuilder {
        let mut segs = std::mem::take(&mut path.segs);
        segs.clear();
        PathBuilder {
            segs,
            ..PathBuilder::default()
        }
    }

    /// Finishes into `path`, replacing what it held.
    pub fn finish_into(self, path: &mut Path) {
        path.key = key(&self.segs);
        path.segs = self.segs;
    }

    pub fn finish(self) -> Path {
        Path {
            key: key(&self.segs),
            segs: self.segs,
            live: false,
        }
    }
}

/// The content hash of a path's segments, a word at a time (a path is hashed whenever one is built, as
/// animations do every frame).
fn key(segs: &[Seg]) -> u64 {
    let mut h = Words::new();
    let point = |h: &mut Words, p: &Point| {
        h.u32(p[0].to_bits());
        h.u32(p[1].to_bits());
    };
    for s in segs {
        match s {
            Seg::Move(p) => {
                h.u32(0);
                point(&mut h, p);
            }
            Seg::Line(p) => {
                h.u32(1);
                point(&mut h, p);
            }
            Seg::Quad(c, p) => {
                h.u32(2);
                point(&mut h, c);
                point(&mut h, p);
            }
            Seg::Cubic(a, b, p) => {
                h.u32(3);
                point(&mut h, a);
                point(&mut h, b);
                point(&mut h, p);
            }
            Seg::Close => h.u32(4),
        }
    }
    h.finish()
}

/// A 64-bit hash of 32-bit words: each multiplied in and its high bits folded down, and the whole mixed at the
/// end (MurmurHash3's finalizer).
struct Words(u64);

impl Words {
    fn new() -> Words {
        Words(0xcbf2_9ce4_8422_2325)
    }

    fn u32(&mut self, v: u32) {
        let h = (self.0 ^ u64::from(v)).wrapping_mul(0x9e37_79b9_7f4a_7c15);
        self.0 = h ^ (h >> 32);
    }

    fn finish(self) -> u64 {
        let mut h = self.0;
        h ^= h >> 33;
        h = h.wrapping_mul(0xff51_afd7_ed55_8ccd);
        h ^= h >> 33;
        h = h.wrapping_mul(0xc4ce_b9fe_1a85_ec53);
        h ^ (h >> 33)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FillRule {
    NonZero,
    EvenOdd,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineCap {
    Butt,
    Round,
    Square,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineJoin {
    Miter,
    Round,
    Bevel,
}

/// How a path is stroked, in its own units.
#[derive(Clone, Debug, PartialEq)]
pub struct Stroke {
    pub width: f32,
    pub cap: LineCap,
    pub join: LineJoin,
    pub miter_limit: f32,
    /// `None` for a solid stroke. Shared, as most strokes have none and a command keeps its size down.
    pub dash: Option<Arc<Dash>>,
}

impl Default for Stroke {
    fn default() -> Stroke {
        Stroke {
            width: 1.0,
            cap: LineCap::Butt,
            join: LineJoin::Miter,
            miter_limit: 4.0,
            dash: None,
        }
    }
}

/// Longest dash pattern kept: SVG's odd-length patterns are doubled, so this is four values written.
pub const MAX_DASHES: usize = 8;

/// A dash pattern: dash and gap lengths in turn, in the path's units, repeated along each subpath from `offset`
/// into the pattern.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dash {
    array: [f32; MAX_DASHES],
    len: u8,
    pub offset: f32,
}

impl Dash {
    /// A pattern as SVG reads `stroke-dasharray`: an odd count repeats once more, and `None` (a solid stroke) for
    /// no lengths, a negative one, or all zeros. Past [`MAX_DASHES`] lengths, the rest are dropped (an even count
    /// kept).
    pub fn new(lengths: &[f32], offset: f32) -> Option<Dash> {
        if lengths.is_empty() || lengths.iter().any(|v| !v.is_finite() || *v < 0.0) {
            return None;
        }
        if lengths.iter().sum::<f32>() <= 0.0 || !offset.is_finite() {
            return None;
        }
        let mut array = [0.0; MAX_DASHES];
        let mut len = 0;
        let doubled = if lengths.len() % 2 == 1 { 2 } else { 1 };
        for &v in lengths.iter().cycle().take(lengths.len() * doubled).take(MAX_DASHES) {
            array[len] = v;
            len += 1;
        }
        len -= len % 2;
        Some(Dash {
            array,
            len: len as u8,
            offset,
        })
    }

    pub fn lengths(&self) -> &[f32] {
        &self.array[..self.len as usize]
    }
}

/// How many times a pattern of dashes goes along a path at most. A finer one is drawn solid.
pub const MOST_PERIODS: f32 = 100_000.0;

/// How many times the pattern of `d` goes along `polylines`.
pub fn periods(polylines: &Polylines, d: &Dash) -> f32 {
    let total: f32 = polylines
        .iter()
        .map(|(l, closed)| {
            let open: f32 = l.windows(2).map(|w| dist(w[0], w[1])).sum();
            let back = match (closed, l.first(), l.last()) {
                (true, Some(&a), Some(&b)) => dist(a, b),
                _ => 0.0,
            };
            open + back
        })
        .sum();
    total / d.lengths().iter().sum::<f32>()
}

/// Cuts `polylines` into their dashes: open polylines, a single point for a dash of zero length (which round and
/// square caps draw as a dot). The pattern starts again on each subpath; a closed one whose first and last dash
/// meet at its start joins them.
pub fn dash(polylines: &Polylines, d: &Dash, out: &mut Polylines) {
    let lengths = d.lengths();
    let period: f32 = lengths.iter().sum();
    // A pattern so fine it would make more dashes than pixels: drawn solid.
    if periods(polylines, d) > MOST_PERIODS {
        for (l, closed) in polylines.iter() {
            out.push_run(l.iter().copied(), Polyline::when(closed));
        }
        return;
    }
    for (line, closed) in polylines.iter() {
        if line.is_empty() {
            continue;
        }
        let first_out = out.len();
        // Where the start falls in the pattern.
        let mut k = 0;
        let mut left = d.offset.rem_euclid(period);
        // Past whole dashes and gaps; one of zero length right at the start still counts (a dot).
        while left > lengths[k] || (left == lengths[k] && left > 0.0) {
            left -= lengths[k];
            k = (k + 1) % lengths.len();
        }
        let mut remain = lengths[k] - left;
        let starts_on = k % 2 == 0;
        if starts_on {
            out.push(line[0]);
        }
        let n = line.len();
        let segs = if closed { n } else { n - 1 };
        for i in 0..segs {
            let (a, b) = (line[i], line[(i + 1) % n]);
            let l = dist(a, b);
            let mut t = 0.0;
            // Each end of a dash or a gap inside this segment. The pattern's total is positive, so this ends.
            while l - t >= remain {
                t += remain;
                let p = if l > 0.0 { lerp(a, b, t / l) } else { a };
                out.push(p);
                if k % 2 == 0 {
                    out.end(Polyline::Open);
                }
                k = (k + 1) % lengths.len();
                remain = lengths[k];
            }
            remain -= l - t;
            if k % 2 == 0 {
                out.push(b);
            }
        }
        if k % 2 == 0 && !out.open().is_empty() {
            if closed && starts_on && out.len() == first_out {
                // Never off: the whole subpath, still closed.
                out.discard_open();
                out.push_run(line.iter().copied(), Polyline::Closed);
            } else if closed && starts_on {
                // The last dash runs into the first, through the start.
                out.join_open_before(first_out);
            } else {
                out.end(Polyline::Open);
            }
        } else {
            // Points of a gap's end that no dash took up.
            out.discard_open();
        }
    }
}

fn dist(a: Point, b: Point) -> f32 {
    (b[0] - a[0]).hypot(b[1] - a[1])
}

fn lerp(a: Point, b: Point, t: f32) -> Point {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
}

/// Whether a path is filled or stroked.
#[derive(Clone, Debug, PartialEq)]
pub enum PathStyle {
    Fill(FillRule),
    Stroke(Stroke),
}

impl PathStyle {
    /// A hash of the style, for keying cached masks.
    pub fn key(&self) -> u64 {
        let mut h = Fnv::new();
        match self {
            PathStyle::Fill(rule) => {
                h.u32(0);
                h.u32(*rule as u32);
            }
            PathStyle::Stroke(s) => {
                h.u32(1);
                h.f32(s.width);
                h.u32(s.cap as u32);
                h.u32(s.join as u32);
                h.f32(s.miter_limit);
                if let Some(d) = &s.dash {
                    for &v in d.lengths() {
                        h.f32(v);
                    }
                    h.f32(d.offset);
                }
            }
        }
        h.0
    }
}

/// What a path's mask is cached by: the path, the linear part of its transform, its quarter-pixel offset and
/// its style. Equal keys draw equal masks.
pub type MaskKey = (u64, [u32; 4], [u8; 2], u64);

pub fn mask_key(path: &Path, t: &Transform, sub: [u8; 2], style: &PathStyle) -> MaskKey {
    (
        path.key(),
        [t[0].to_bits(), t[1].to_bits(), t[2].to_bits(), t[3].to_bits()],
        sub,
        style.key(),
    )
}

/// The key of a clip path's mask ([`crate::paint::ClipPath`]): its parts, drawn through `t` shifted by `sub`.
pub fn clip_key(parts: &[crate::paint::ClipPart], t: &Transform, sub: [u8; 2]) -> MaskKey {
    let mut h = Fnv::new();
    for p in parts {
        h.bytes(&p.path.key().to_le_bytes());
        let rule = match p.rule {
            FillRule::NonZero => 0,
            FillRule::EvenOdd => 1,
        };
        h.u32(rule | (p.op as u32) << 1 | u32::from(p.inverted) << 3);
        h.u32(p.alpha.to_bits());
    }
    // Apart from every path style's key.
    const CLIP: u64 = 0x636c_6970_5f6d_6b31;
    (
        h.0,
        [t[0].to_bits(), t[1].to_bits(), t[2].to_bits(), t[3].to_bits()],
        sub,
        CLIP,
    )
}

/// The largest distance, in device pixels, a flattened curve strays from the curve.
const TOLERANCE: f32 = 0.1;

/// Polylines in one buffer: each is a run of points and whether it's closed. Cleared and filled again, it keeps
/// its memory.
#[derive(Clone, Debug, Default)]
pub struct Polylines {
    points: Vec<Point>,
    /// Where each run ends in `points`, and whether it's closed.
    runs: Vec<(usize, bool)>,
    /// Where the open run starts.
    start: usize,
}

impl Polylines {
    pub fn clear(&mut self) {
        self.points.clear();
        self.runs.clear();
        self.start = 0;
    }

    /// How many runs there are.
    pub fn len(&self) -> usize {
        self.runs.len()
    }

    pub fn is_empty(&self) -> bool {
        self.runs.is_empty()
    }

    /// Run `i`.
    pub fn get(&self, i: usize) -> (&[Point], bool) {
        let from = if i == 0 { 0 } else { self.runs[i - 1].0 };
        let (to, closed) = self.runs[i];
        (&self.points[from..to], closed)
    }

    /// Run `i`'s points, to change in place.
    pub fn get_mut(&mut self, i: usize) -> &mut [Point] {
        let from = if i == 0 { 0 } else { self.runs[i - 1].0 };
        &mut self.points[from..self.runs[i].0]
    }

    pub fn iter(&self) -> impl Iterator<Item = (&[Point], bool)> {
        (0..self.runs.len()).map(|i| self.get(i))
    }

    /// Appends `other`'s runs (when neither has one open).
    pub fn append(&mut self, other: &Polylines) {
        let base = self.points.len();
        self.points.extend_from_slice(&other.points);
        self.runs
            .extend(other.runs.iter().map(|&(end, closed)| (base + end, closed)));
        self.start = self.points.len();
    }

    /// Every run's points, one after another.
    pub fn points(&self) -> &[Point] {
        &self.points[..self.start]
    }

    /// Adds a point to the open run.
    pub fn push(&mut self, p: Point) {
        self.points.push(p);
    }

    /// Adds a whole run.
    pub fn push_run(&mut self, points: impl IntoIterator<Item = Point>, line: Polyline) {
        self.points.extend(points);
        self.flush(line == Polyline::Closed);
    }

    /// Ends the open run: kept when it has two points, or one that isn't closed.
    pub fn end(&mut self, line: Polyline) {
        self.flush(line == Polyline::Closed);
    }

    /// The open run's points.
    fn open(&self) -> &[Point] {
        &self.points[self.start..]
    }

    /// Drops the open run.
    fn discard_open(&mut self) {
        self.points.truncate(self.start);
    }

    /// Ends the open run by putting it, less its last point, in front of run `first`.
    fn join_open_before(&mut self, first: usize) {
        self.points.pop();
        let n = self.points.len() - self.start;
        let from = if first == 0 { 0 } else { self.runs[first - 1].0 };
        self.points[from..].rotate_right(n);
        for r in &mut self.runs[first..] {
            r.0 += n;
        }
        self.start = self.points.len();
    }

    fn flush(&mut self, closed: bool) {
        let n = self.points.len() - self.start;
        if n > 1 || (n == 1 && !closed) {
            self.runs.push((self.points.len(), closed));
        } else {
            self.points.truncate(self.start);
        }
        self.start = self.points.len();
    }
}

/// Flattens `path` into polylines: points through `out_t`, with as many as the curves need to stay within
/// `TOLERANCE` once drawn through `device`. Each polyline comes with whether its subpath was closed; they go after
/// what `out` holds.
pub fn flatten(path: &Path, device: &Transform, out_t: &Transform, out: &mut Polylines) {
    let cur = out;
    let mut at = [0.0, 0.0];
    let mut start = [0.0, 0.0];
    let dev = |p: Point| apply(device, p);
    for seg in path.segs() {
        match *seg {
            Seg::Move(p) => {
                cur.flush(false);
                cur.push(apply(out_t, p));
                (at, start) = (p, p);
            }
            Seg::Line(p) => {
                cur.push(apply(out_t, p));
                at = p;
            }
            Seg::Quad(c, p) => {
                let (a, b, e) = (dev(at), dev(c), dev(p));
                let d = (a[0] - 2.0 * b[0] + e[0]).hypot(a[1] - 2.0 * b[1] + e[1]);
                let n = ((d / (4.0 * TOLERANCE)).sqrt().ceil() as usize).clamp(1, 256);
                for i in 1..=n {
                    let t = i as f32 / n as f32;
                    let u = 1.0 - t;
                    let q = [
                        u * u * at[0] + 2.0 * u * t * c[0] + t * t * p[0],
                        u * u * at[1] + 2.0 * u * t * c[1] + t * t * p[1],
                    ];
                    cur.push(apply(out_t, q));
                }
                at = p;
            }
            Seg::Cubic(c1, c2, p) => {
                let (a, b, c, e) = (dev(at), dev(c1), dev(c2), dev(p));
                let d1 = (a[0] - 2.0 * b[0] + c[0]).hypot(a[1] - 2.0 * b[1] + c[1]);
                let d2 = (b[0] - 2.0 * c[0] + e[0]).hypot(b[1] - 2.0 * c[1] + e[1]);
                let n = ((0.75 * d1.max(d2) / TOLERANCE).sqrt().ceil() as usize).clamp(1, 256);
                for i in 1..=n {
                    let t = i as f32 / n as f32;
                    let u = 1.0 - t;
                    let (k0, k1, k2, k3) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
                    let q = [
                        k0 * at[0] + k1 * c1[0] + k2 * c2[0] + k3 * p[0],
                        k0 * at[1] + k1 * c1[1] + k2 * c2[1] + k3 * p[1],
                    ];
                    cur.push(apply(out_t, q));
                }
                at = p;
            }
            Seg::Close => {
                cur.flush(true);
                at = start;
            }
        }
    }
    cur.flush(false);
}

/// How many sides a round join or end has whose radius is `r` pixels: enough that it strays less than the tolerance.
pub fn round_sides(r: f32) -> usize {
    let r = r.max(TOLERANCE * 2.0);
    ((PI / (1.0 - TOLERANCE / r).clamp(-1.0, 1.0).acos()).ceil() as usize).clamp(8, 256)
}

/// Outlines strokes of `polylines` (in the path's units) as closed polygons that, filled with the nonzero rule once
/// each is turned the same way, cover the stroke. `scale` is how much the drawing scales lengths, to choose how
/// finely to draw round joins and caps.
pub fn stroke(polylines: &Polylines, s: &Stroke, scale: f32, out: &mut Polylines) {
    let hw = s.width / 2.0;
    if hw <= 0.0 {
        return;
    }
    let sides = round_sides(hw * scale);
    let circle = |c: Point, out: &mut Polylines| {
        out.push_run(
            (0..sides).map(|i| {
                let (sn, cs) = (2.0 * PI * i as f32 / sides as f32).sin_cos();
                [c[0] + hw * cs, c[1] + hw * sn]
            }),
            Polyline::Closed,
        );
    };
    let add = |p: Point, d: Point, k: f32| [p[0] + d[0] * k, p[1] + d[1] * k];
    let mut pts: Vec<Point> = Vec::new();
    for (line, closed) in polylines.iter() {
        pts.clear();
        for &p in line {
            if pts.last() != Some(&p) {
                pts.push(p);
            }
        }
        let mut closed = closed;
        if closed && pts.len() > 2 && pts.first() == pts.last() {
            pts.pop();
        }
        if pts.len() < 2 {
            // A zero-length subpath: a dot, where its caps draw one.
            if let Some(&p) = pts.first() {
                match s.cap {
                    LineCap::Round => circle(p, out),
                    LineCap::Square => out.push_run(
                        [
                            [p[0] - hw, p[1] - hw],
                            [p[0] + hw, p[1] - hw],
                            [p[0] + hw, p[1] + hw],
                            [p[0] - hw, p[1] + hw],
                        ],
                        Polyline::Closed,
                    ),
                    LineCap::Butt => {}
                }
            }
            continue;
        }
        if pts.len() == 2 {
            closed = false;
        }
        let n = pts.len();
        let segs = if closed { n } else { n - 1 };
        let dir = |i: usize| {
            let (a, b) = (pts[i % n], pts[(i + 1) % n]);
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let l = dx.hypot(dy);
            [dx / l, dy / l]
        };
        for i in 0..segs {
            let d = dir(i);
            let nrm = [-d[1] * hw, d[0] * hw];
            let (mut a, mut b) = (pts[i], pts[(i + 1) % n]);
            if !closed && s.cap == LineCap::Square {
                if i == 0 {
                    a = add(a, d, -hw);
                }
                if i + 1 == segs {
                    b = add(b, d, hw);
                }
            }
            out.push_run(
                [add(a, nrm, 1.0), add(b, nrm, 1.0), add(b, nrm, -1.0), add(a, nrm, -1.0)],
                Polyline::Closed,
            );
        }
        // Joins at every vertex between two segments.
        let joins = if closed { 0..n } else { 1..n - 1 };
        for v in joins {
            let (d0, d1) = (dir((v + n - 1) % n), dir(v));
            let p = pts[v];
            let cross = d0[0] * d1[1] - d0[1] * d1[0];
            let dot = d0[0] * d1[0] + d0[1] * d1[1];
            if cross.abs() < 1e-6 && dot > 0.0 {
                continue;
            }
            let (n0, n1) = ([-d0[1], d0[0]], [-d1[1], d1[0]]);
            // The outer side of the turn: the one its offsets open away from.
            let side = if n0[0] * d1[0] + n0[1] * d1[1] > 0.0 { -1.0 } else { 1.0 };
            let (q0, q1) = (add(p, n0, side * hw), add(p, n1, side * hw));
            match s.join {
                // The wedge on the outer side, from one offset to the other: a whole circle would also stand out
                // past the ends of a short open line (a dash along a curve).
                LineJoin::Round => {
                    let (a0, a1) = ((q0[1] - p[1]).atan2(q0[0] - p[0]), (q1[1] - p[1]).atan2(q1[0] - p[0]));
                    let mut sweep = (a1 - a0).rem_euclid(2.0 * PI);
                    // The way round through the corner's outside, where the two directions part (a line that
                    // turns back on itself has no other way to tell).
                    let out_at = (d0[1] - d1[1]).atan2(d0[0] - d1[0]);
                    if (a0 + sweep / 2.0 - out_at).cos() < 0.0 {
                        sweep -= 2.0 * PI;
                    }
                    let steps = ((sweep.abs() / (2.0 * PI) * sides as f32).ceil() as usize).max(1);
                    out.push(p);
                    for k in 0..=steps {
                        let (sn, cs) = (a0 + sweep * k as f32 / steps as f32).sin_cos();
                        out.push([p[0] + hw * cs, p[1] + hw * sn]);
                    }
                    out.end(Polyline::Closed);
                }
                LineJoin::Bevel => out.push_run([p, q0, q1], Polyline::Closed),
                LineJoin::Miter => {
                    // The miter's length over the stroke width is 1 / sin(half the angle between segments).
                    let ratio = 1.0 / ((1.0 + dot) / 2.0).max(0.0).sqrt();
                    let bis = [n0[0] + n1[0], n0[1] + n1[1]];
                    let bl = bis[0].hypot(bis[1]);
                    if ratio <= s.miter_limit && bl > 1e-6 {
                        let tip = add(p, [bis[0] / bl, bis[1] / bl], side * hw * ratio);
                        out.push_run([p, q0, tip, q1], Polyline::Closed);
                    } else {
                        out.push_run([p, q0, q1], Polyline::Closed);
                    }
                }
            }
        }
        if !closed && s.cap == LineCap::Round {
            circle(pts[0], out);
            circle(pts[n - 1], out);
        }
    }
}

/// Twice a polygon's signed area.
pub fn signed_area(poly: &[Point]) -> f32 {
    let n = poly.len();
    (0..n)
        .map(|i| {
            let (a, b) = (poly[i], poly[(i + 1) % n]);
            a[0] * b[1] - b[0] * a[1]
        })
        .sum()
}

#[cfg(test)]
mod tests;
