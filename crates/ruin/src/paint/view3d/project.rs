//! A 3D view's shapes through its camera onto the page: each cut at the near plane, then drawn as a path in
//! the page's pixels.

use std::f32::consts::{FRAC_PI_4, TAU};
use std::sync::Arc;

use super::{Camera, Geometry, Length, Round, Shape3d, Stroke, Vec3};
use crate::paint::vector::{self, Dash, FillRule, Path, PathBuilder, PathStyle, Point, Polylines};
use crate::paint::{Brush, Cmd, Rect};

mod block;
mod hidden;
mod solid;

#[inline]
pub(super) fn sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

#[inline]
fn add(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

#[inline]
fn scale(a: Vec3, s: f32) -> Vec3 {
    [a[0] * s, a[1] * s, a[2] * s]
}

#[inline]
fn dot(a: Vec3, b: Vec3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

#[inline]
fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

#[inline]
pub(super) fn len(a: Vec3) -> f32 {
    dot(a, a).sqrt()
}

fn unit(a: Vec3) -> Option<Vec3> {
    let l = len(a);
    (l > 0.0 && l.is_finite()).then(|| scale(a, 1.0 / l))
}

/// The most a fitted curve's middle may stray from the projected circle's, in pixels.
const FIT: f32 = 0.05;

/// How many times a piece of a circle is halved at most to fit its projection.
const MAX_SPLITS: u32 = 10;

/// The most lines a grid draws across, or down.
const MAX_GRID_LINES: u16 = 1024;

/// A camera's view of a content box: scene points to the camera's coordinates (x right, y up, z the depth in
/// front of it), and those to the page.
pub(super) struct Projection {
    eye: Vec3,
    right: Vec3,
    up: Vec3,
    forward: Vec3,
    /// Pixels a scene unit at depth 1 covers.
    focal: f32,
    center: Point,
    near: f32,
    height: f32,
    /// The content box: left, top, right, bottom.
    window: [f32; 4],
    /// What hides lines behind it ([`Projection::find_solids`]).
    solids: Vec<hidden::Solid>,
}

/// A circle (or arc) in the camera's coordinates: `c + u cos t + v sin t`.
#[derive(Clone, Copy)]
struct Conic {
    c: Vec3,
    u: Vec3,
    v: Vec3,
}

impl Conic {
    fn at(&self, t: f32) -> Vec3 {
        let (s, c) = t.sin_cos();
        add(self.c, add(scale(self.u, c), scale(self.v, s)))
    }

    fn deriv(&self, t: f32) -> Vec3 {
        let (s, c) = t.sin_cos();
        add(scale(self.u, -s), scale(self.v, c))
    }
}

/// Where a path goes as pieces are cut: strokes break where a piece is cut away; fills carry on along the near
/// plane, so a region keeps its edge there (as clipping a polygon does).
///
/// Only what can show in `window` (the content box, and for a stroke as far round it as the stroke reaches) is
/// kept, so a shape that runs far off the box, as a floor under the camera does, makes a path no bigger than the
/// box. A fill is clamped into the window: each point outside moved to the window's nearest edge, which leaves
/// what covers each point inside as it was (the region between a piece and where it's moved to is outside). A
/// stroke is cut where it leaves the window, and starts again (with its dashes) where it comes back.
struct Pen {
    b: PathBuilder,
    fill: bool,
    /// Left, top, right, bottom.
    window: [f32; 4],
    /// Whether there's a point the pen is at: false before a run starts, and after a stroke is lifted.
    on: bool,
    /// Whether the path has a subpath going.
    open: bool,
    /// Whether a stroke was broken: a closed one isn't closed then.
    broke: bool,
    /// Where the pen is, and where the run started, on the page.
    at: Point,
    start: Point,
    /// The path's last point.
    put: Point,
    /// Which parts of lines it draws: all of them (`None`), or only those hidden behind a solid (true) or in
    /// sight (false).
    keep: Option<bool>,
}

/// How many times a curve's piece that runs both in and out of a pen's window is halved at most.
const MAX_CUTS: u32 = 12;

impl Pen {
    fn new(fill: bool, window: [f32; 4]) -> Pen {
        Pen {
            b: PathBuilder::new(),
            fill,
            window,
            on: false,
            open: false,
            broke: false,
            at: [f32::NAN; 2],
            start: [f32::NAN; 2],
            put: [f32::NAN; 2],
            keep: None,
        }
    }

    fn clamp(&self, p: Point) -> Point {
        let w = self.window;
        [p[0].clamp(w[0], w[2]), p[1].clamp(w[1], w[3])]
    }

    /// Whether `points` all lie on the far side of one of the window's edges (so does any curve within them).
    fn beyond(&self, points: &[Point]) -> bool {
        let w = self.window;
        points.iter().all(|p| p[0] <= w[0])
            || points.iter().all(|p| p[0] >= w[2])
            || points.iter().all(|p| p[1] <= w[1])
            || points.iter().all(|p| p[1] >= w[3])
    }

    fn within(&self, points: &[Point]) -> bool {
        let w = self.window;
        points
            .iter()
            .all(|p| p[0] >= w[0] && p[0] <= w[2] && p[1] >= w[1] && p[1] <= w[3])
    }

    /// Puts `p` in the path, by a line from its last point.
    fn put(&mut self, p: Point) {
        if !self.open {
            self.b.move_to(p);
            self.open = true;
        } else if p != self.put {
            self.b.line_to(p);
        }
        self.put = p;
    }

    /// Ends a stroke's subpath where it leaves the window.
    fn cut(&mut self) {
        if self.open {
            self.open = false;
            self.broke = true;
        }
    }

    /// A line to `p`, or the run's start there.
    fn to(&mut self, p: Point) {
        if !self.on {
            (self.on, self.at, self.start) = (true, p, p);
            if self.fill {
                self.put(self.clamp(p));
            } else if self.within(&[p]) {
                self.put(p);
            }
            return;
        }
        if p != self.at {
            self.segment(self.at, p);
            self.at = p;
        }
    }

    /// The line from `a` (the pen's point) to `b`: clamped into the window for a fill, cut to it for a stroke.
    fn segment(&mut self, a: Point, b: Point) {
        let w = self.window;
        let d = [b[0] - a[0], b[1] - a[1]];
        let at = |t: f32| [a[0] + d[0] * t, a[1] + d[1] * t];
        if self.fill {
            // Where it crosses the window's edges' lines, so that each piece between is moved onto one edge.
            let mut ts = [2.0f32; 4];
            for (i, (axis, edge)) in [(0, w[0]), (0, w[2]), (1, w[1]), (1, w[3])].into_iter().enumerate() {
                if d[axis] != 0.0 {
                    let t = (edge - a[axis]) / d[axis];
                    if t > 0.0 && t < 1.0 {
                        ts[i] = t;
                    }
                }
            }
            ts.sort_by(f32::total_cmp);
            self.put(self.clamp(a));
            for &t in ts.iter().take_while(|t| **t < 1.0) {
                self.put(self.clamp(at(t)));
            }
            self.put(self.clamp(b));
            return;
        }
        // Liang-Barsky: the stretch of the line inside the window.
        let (mut t0, mut t1) = (0.0f32, 1.0f32);
        for (p, q) in [
            (-d[0], a[0] - w[0]),
            (d[0], w[2] - a[0]),
            (-d[1], a[1] - w[1]),
            (d[1], w[3] - a[1]),
        ] {
            if p == 0.0 {
                if q < 0.0 {
                    return self.cut();
                }
            } else {
                let r = q / p;
                if p < 0.0 {
                    t0 = t0.max(r);
                } else {
                    t1 = t1.min(r);
                }
            }
        }
        if t0 > t1 {
            return self.cut();
        }
        if t0 > 0.0 {
            self.cut();
            self.put(at(t0));
        } else if !self.open {
            self.put(a);
        }
        self.put(if t1 < 1.0 { at(t1) } else { b });
        if t1 < 1.0 {
            self.cut();
        }
    }

    /// A quadratic curve from the pen's point through control point `c` to `p`.
    fn quad(&mut self, c: Point, p: Point) {
        if !self.on {
            self.to(p);
            return;
        }
        self.quad_piece(self.at, c, p, 0);
        self.at = p;
    }

    fn quad_piece(&mut self, a: Point, c: Point, b: Point, depth: u32) {
        if self.beyond(&[a, c, b]) {
            // Nothing of it shows: a line to its end does as well.
            return self.segment(a, b);
        }
        if depth < MAX_CUTS && !self.within(&[a, c, b]) {
            let (ac, cb) = (mid(a, c), mid(c, b));
            let m = mid(ac, cb);
            self.quad_piece(a, ac, m, depth + 1);
            self.quad_piece(m, cb, b, depth + 1);
            return;
        }
        self.put(a);
        self.b.quad_to(c, b);
        self.put = b;
    }

    /// Lifts a stroke's pen, as at a cut at the near plane; a fill's carries on along the plane.
    fn lift(&mut self) {
        if !self.fill {
            self.cut();
            self.on = false;
        }
    }

    /// Ends the run: closed when it's a fill's, or a stroke's that went all the way round unbroken.
    fn end(&mut self, closed: bool) {
        if self.fill && self.on {
            self.segment(self.at, self.start);
            self.b.close();
        } else if self.open && closed && !self.broke {
            self.b.close();
        }
        (self.on, self.open, self.broke) = (false, false, false);
    }

    fn finish(self) -> Option<Path> {
        let path = self.b.finish();
        (!path.is_empty()).then_some(path)
    }
}

fn mid(a: Point, b: Point) -> Point {
    [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0]
}

impl Projection {
    pub(super) fn new(cam: &Camera, content: Rect) -> Option<Projection> {
        if !cam.valid() || !(content.w > 0.0 && content.h > 0.0) {
            return None;
        }
        let forward = unit(sub(cam.target, cam.eye))?;
        let right = unit(cross(forward, cam.up))
            .or_else(|| unit(cross(forward, [0.0, 0.0, -1.0])))
            .or_else(|| unit(cross(forward, [1.0, 0.0, 0.0])))?;
        let up = cross(right, forward);
        let focal = content.h / 2.0 / (cam.fov_deg.to_radians() / 2.0).tan();
        Some(Projection {
            eye: cam.eye,
            right,
            up,
            forward,
            focal,
            center: [content.x + content.w / 2.0, content.y + content.h / 2.0],
            near: cam.near,
            height: content.h,
            window: [content.x, content.y, content.x + content.w, content.y + content.h],
            solids: Vec::new(),
        })
    }

    /// Scene point `p` in the camera's coordinates.
    fn view(&self, p: Vec3) -> Vec3 {
        let d = sub(p, self.eye);
        [dot(d, self.right), dot(d, self.up), dot(d, self.forward)]
    }

    /// A direction in the camera's coordinates.
    fn turn(&self, d: Vec3) -> Vec3 {
        [dot(d, self.right), dot(d, self.up), dot(d, self.forward)]
    }

    /// A point in the camera's coordinates on the page; it must be in front of the near plane.
    fn screen(&self, q: Vec3) -> Point {
        [
            self.center[0] + self.focal * q[0] / q[2],
            self.center[1] - self.focal * q[1] / q[2],
        ]
    }

    /// How fast a point on the page moves as `q` moves by `dq`.
    fn screen_deriv(&self, q: Vec3, dq: Vec3) -> Point {
        let z2 = q[2] * q[2];
        [
            self.focal * (dq[0] * q[2] - q[0] * dq[2]) / z2,
            -self.focal * (dq[1] * q[2] - q[1] * dq[2]) / z2,
        ]
    }

    fn visible(&self, q: Vec3) -> bool {
        q[2] >= self.near
    }

    /// Pixels a scene unit covers at depth `z` (held to the near plane).
    fn px_per_unit(&self, z: f32) -> f32 {
        self.focal / z.max(self.near)
    }

    pub(super) fn point(&self, p: Vec3) -> Option<Point> {
        let q = self.view(p);
        self.visible(q).then(|| self.screen(q))
    }

    /// A line between `q0` and `q1` (camera coordinates), less what's behind the near plane, and those parts
    /// hidden by a solid or in sight that the pen doesn't keep.
    fn line(&self, q0: Vec3, q1: Vec3, pen: &mut Pen) {
        let Some(want) = pen.keep.filter(|_| !self.solids.is_empty()) else {
            return self.line_cut(q0, q1, pen);
        };
        let mut spans = Vec::new();
        self.line_by_sight(q0, q1, want, &mut spans);
        let at = |t: f32| add(q0, scale(sub(q1, q0), t));
        if spans.first().is_none_or(|s| s[0] > 0.0) {
            pen.lift();
        }
        for (i, &[a, b]) in spans.iter().enumerate() {
            if i > 0 {
                pen.lift();
            }
            self.line_cut(at(a), at(b), pen);
        }
        if spans.last().is_none_or(|s| s[1] < 1.0) {
            pen.lift();
        }
    }

    /// A line between `q0` and `q1` (camera coordinates), less what's behind the near plane.
    fn line_cut(&self, q0: Vec3, q1: Vec3, pen: &mut Pen) {
        let (v0, v1) = (self.visible(q0), self.visible(q1));
        let cut = || {
            let t = (self.near - q0[2]) / (q1[2] - q0[2]);
            self.screen(add(q0, scale(sub(q1, q0), t)))
        };
        match (v0, v1) {
            (false, false) => pen.lift(),
            (true, true) => {
                pen.to(self.screen(q0));
                pen.to(self.screen(q1));
            }
            (true, false) => {
                pen.to(self.screen(q0));
                pen.to(cut());
                pen.lift();
            }
            (false, true) => {
                pen.lift();
                pen.to(cut());
                pen.to(self.screen(q1));
            }
        }
    }

    /// The stretches of `[t0, t1]` (t0 < t1) where conic `k` is in front of the near plane.
    fn spans(&self, k: &Conic, t0: f32, t1: f32, out: &mut Vec<[f32; 2]>) {
        // z(t) = c + a cos(t - phi): in front where cos(t - phi) >= (near - c) / a.
        let (uz, vz) = (k.u[2], k.v[2]);
        let a = uz.hypot(vz);
        let need = self.near - k.c[2];
        let level = a <= 1e-6 * (k.c[2].abs() + 1.0);
        if (level && need <= 0.0) || (!level && need <= -a) {
            out.push([t0, t1]);
            return;
        }
        if level || need >= a {
            return;
        }
        let phi = vz.atan2(uz);
        let half = (need / a).acos();
        // Crossings, as t in [t0, t1], leaving out those at its ends (a whole circle starts at one).
        let eps = 1e-5 * (t1 - t0).max(1.0);
        let mut cuts: Vec<f32> = Vec::with_capacity(4);
        for base in [phi - half, phi + half] {
            let mut t = base + ((t0 - base) / TAU).ceil() * TAU;
            while t < t1 - eps {
                if t > t0 + eps {
                    cuts.push(t);
                }
                t += TAU;
            }
        }
        cuts.sort_by(f32::total_cmp);
        let mut from = t0;
        for to in cuts.into_iter().chain(std::iter::once(t1)) {
            if to > from && self.visible(k.at((from + to) / 2.0)) {
                out.push([from, to]);
            }
            from = to;
        }
    }

    /// Conic `k` from `t0` to `t1` (all of it in front of the near plane) as quadratic curves, its start
    /// already the pen's point.
    fn fit(&self, k: &Conic, t0: f32, t1: f32, pen: &mut Pen, depth: u32) {
        let (q0, q1) = (k.at(t0), k.at(t1));
        let (p0, p1) = (self.screen(q0), self.screen(q1));
        let d0 = self.screen_deriv(q0, k.deriv(t0));
        let d1 = self.screen_deriv(q1, k.deriv(t1));
        // The tangents' crossing is the curve's control point.
        let den = d0[0] * d1[1] - d0[1] * d1[0];
        let control = (den.abs() > 1e-9).then(|| {
            let w = [p1[0] - p0[0], p1[1] - p0[1]];
            let s = (w[0] * d1[1] - w[1] * d1[0]) / den;
            [p0[0] + d0[0] * s, p0[1] + d0[1] * s]
        });
        let mid = self.screen(k.at((t0 + t1) / 2.0));
        // A piece wholly off the pen's window needn't fit: only that it stays off.
        if let Some(c) = control.filter(|c| c.iter().all(|v| v.is_finite()))
            && pen.beyond(&[p0, c, p1, mid])
        {
            return pen.quad(c, p1);
        }
        let fits = control.filter(|c| {
            let m = [
                0.25 * p0[0] + 0.5 * c[0] + 0.25 * p1[0],
                0.25 * p0[1] + 0.5 * c[1] + 0.25 * p1[1],
            ];
            (m[0] - mid[0]).hypot(m[1] - mid[1]) <= FIT && c.iter().all(|v| v.is_finite())
        });
        match fits {
            Some(c) => pen.quad(c, p1),
            None if depth < MAX_SPLITS => {
                let tm = (t0 + t1) / 2.0;
                self.fit(k, t0, tm, pen, depth + 1);
                self.fit(k, tm, t1, pen, depth + 1);
            }
            None => pen.to(p1),
        }
    }

    /// Conic `k` from `t0` to `t1`, less what's behind the near plane.
    fn conic(&self, k: &Conic, t0: f32, t1: f32, pen: &mut Pen) {
        let mut spans = Vec::with_capacity(2);
        self.spans(k, t0, t1, &mut spans);
        if let Some(want) = pen.keep.filter(|_| !self.solids.is_empty()) {
            let mut kept = Vec::with_capacity(spans.len() + 2);
            for &[a, b] in &spans {
                let n = Projection::arc_samples(b - a);
                self.sorted_by_sight(|t| k.at(t), [a, b], n, &[], want, &mut kept);
            }
            spans = kept;
        }
        if spans.first().is_none_or(|s| s[0] > t0) {
            pen.lift();
        }
        for (i, &[a, b]) in spans.iter().enumerate() {
            if i > 0 {
                pen.lift();
            }
            pen.to(self.screen(k.at(a)));
            let n = ((b - a) / FRAC_PI_4).ceil().max(1.0) as u32;
            let step = (b - a) / n as f32;
            for j in 0..n {
                self.fit(k, a + step * j as f32, a + step * (j + 1) as f32, pen, 0);
            }
        }
        if spans.last().is_none_or(|s| s[1] < t1) {
            pen.lift();
        }
    }

    /// A round shape's circle in the camera's coordinates, its parameter's start and its sweep: in its plane, or
    /// facing the camera. A whole circle cut by the near plane starts where it's cut, so it's drawn as one piece.
    fn circle(&self, r: &Round) -> Option<(Conic, f32, f32)> {
        let c = self.view(r.center);
        let ppu = self.px_per_unit(c[2]);
        let radius = r.radius.units(ppu, self.height);
        if !(radius > 0.0 && radius.is_finite()) || r.sweep == 0.0 {
            return None;
        }
        let (u, v) = match r.normal {
            // Facing the camera: in the plane at the center's depth, square to its axis.
            None => ([radius, 0.0, 0.0], [0.0, radius, 0.0]),
            Some(n) => {
                let n = unit(n)?;
                let from = sub(r.from, scale(n, dot(r.from, n)));
                let u = unit(from)
                    .or_else(|| unit(cross(n, [0.0, 0.0, 1.0])))
                    .or_else(|| unit(cross(n, [1.0, 0.0, 0.0])))?;
                let v = cross(n, u);
                (scale(self.turn(u), radius), scale(self.turn(v), radius))
            }
        };
        let k = Conic { c, u, v };
        let sweep = r.sweep.clamp(-TAU, TAU);
        // Drawn in increasing t: a clockwise sweep runs the other way round.
        let k = if sweep < 0.0 {
            Conic { v: scale(v, -1.0), ..k }
        } else {
            k
        };
        let sweep = sweep.abs();
        let mut start = 0.0;
        if sweep >= TAU {
            let mut spans = Vec::with_capacity(2);
            self.spans(&k, 0.0, TAU, &mut spans);
            if let Some(gap) = spans.iter().find(|s| s[0] > 0.0) {
                start = gap[0];
            }
        }
        Some((k, start, sweep))
    }

    /// The paths of `shape` on the page: its fill's (if it has one), and its stroke's.
    fn paths(&self, shape: &Shape3d, keep: Option<bool>) -> (Option<Path>, Option<Path>) {
        // Only the whole drawing has an area.
        let fill = shape.fill.is_some() && shape.geometry.has_area() && keep.is_none();
        let grow = |w: [f32; 4], by: f32| [w[0] - by, w[1] - by, w[2] + by, w[3] + by];
        let mut area = fill.then(|| Pen::new(true, grow(self.window, 2.0)));
        let mut line = shape.stroke.map(|s| {
            // As far as a stroke reaches past its line: half its width, or a miter's twice its width.
            let width = s.width.px(self.px_per_unit(self.depth(&shape.geometry)), self.height);
            let mut pen = Pen::new(false, grow(self.window, 2.0 * width.max(0.0) + 2.0));
            pen.keep = keep;
            pen
        });
        let mut each = |f: &mut dyn FnMut(&mut Pen)| {
            for pen in [area.as_mut(), line.as_mut()].into_iter().flatten() {
                f(pen);
            }
        };
        match &shape.geometry {
            Geometry::Segment([a, b]) => each(&mut |pen| self.line(self.view(*a), self.view(*b), pen)),
            Geometry::Polyline { points, closed } => each(&mut |pen| {
                let qs = points.iter().map(|p| self.view(*p));
                let mut prev: Option<Vec3> = None;
                for q in qs.clone().chain(qs.clone().take(usize::from(*closed))) {
                    if let Some(p) = prev {
                        self.line(p, q, pen);
                    } else if !*closed && points.len() == 1 && self.visible(q) {
                        pen.to(self.screen(q));
                    }
                    prev = Some(q);
                }
                pen.end(*closed);
            }),
            Geometry::Ring(r) => {
                if let Some((k, t0, sweep)) = self.circle(r) {
                    let pen = line.as_mut();
                    if let Some(pen) = pen {
                        self.conic(&k, t0, t0 + sweep, pen);
                        pen.end(sweep >= TAU);
                    }
                }
            }
            Geometry::Disc(r) => {
                if let Some((k, t0, sweep)) = self.circle(r) {
                    let whole = sweep >= TAU;
                    each(&mut |pen| {
                        if !whole {
                            self.line(k.c, k.at(t0), pen);
                        }
                        self.conic(&k, t0, t0 + sweep, pen);
                        if !whole {
                            self.line(k.at(t0 + sweep), k.c, pen);
                        }
                        pen.end(true);
                    });
                }
            }
            Geometry::Grid { origin, u, v, cells } => {
                if let Some(pen) = line.as_mut() {
                    let [cu, cv] = [cells[0].min(MAX_GRID_LINES), cells[1].min(MAX_GRID_LINES)];
                    let (o, u, v) = (self.view(*origin), self.turn(*u), self.turn(*v));
                    let (across, down) = (scale(u, f32::from(cu)), scale(v, f32::from(cv)));
                    for i in 0..=cu {
                        let a = add(o, scale(u, f32::from(i)));
                        self.line(a, add(a, down), pen);
                        pen.end(false);
                    }
                    for j in 0..=cv {
                        let a = add(o, scale(v, f32::from(j)));
                        self.line(a, add(a, across), pen);
                        pen.end(false);
                    }
                }
            }
            Geometry::Arrow { ends: [a, b], .. } => {
                if let Some(pen) = line.as_mut() {
                    self.line(self.view(*a), self.view(*b), pen);
                    pen.end(false);
                }
            }
            Geometry::Sphere { center, radius, .. } => {
                if let Some(k) = self.ball(self.view(*center), *radius) {
                    each(&mut |pen| {
                        self.conic(&k, 0.0, TAU, pen);
                        pen.end(true);
                    });
                }
            }
            Geometry::Capsule { ends, radius, .. } => {
                if let Some(pen) = area.as_mut() {
                    self.capsule(*ends, *radius, pen);
                }
            }
            Geometry::Block {
                center, axes, taper, ..
            } => each(&mut |pen| self.block_outline(*center, *axes, *taper, pen)),
            Geometry::Flat { path, at, size, plane } => {
                if let Some((lines, to)) = self.flat(path, *at, *size, *plane) {
                    each(&mut |pen| {
                        for (points, _) in lines.iter() {
                            self.polygon(points.iter().map(&to), pen);
                        }
                    });
                }
            }
        }
        (area.and_then(Pen::finish), line.and_then(Pen::finish))
    }

    /// Where a shape's lengths are measured: its middle's depth.
    fn depth(&self, g: &Geometry) -> f32 {
        let mid = match g {
            Geometry::Segment([a, b]) | Geometry::Arrow { ends: [a, b], .. } => scale(add(*a, *b), 0.5),
            Geometry::Polyline { points, .. } if !points.is_empty() => {
                let sum = points.iter().fold([0.0; 3], |s, p| add(s, *p));
                scale(sum, 1.0 / points.len() as f32)
            }
            Geometry::Polyline { .. } => return self.near,
            Geometry::Ring(r) | Geometry::Disc(r) => r.center,
            Geometry::Sphere { center, .. } | Geometry::Flat { at: center, .. } | Geometry::Block { center, .. } => {
                *center
            }
            Geometry::Capsule { ends: [a, b], .. } => scale(add(*a, *b), 0.5),
            Geometry::Grid { origin, u, v, cells } => add(
                *origin,
                add(
                    scale(*u, f32::from(cells[0]) / 2.0),
                    scale(*v, f32::from(cells[1]) / 2.0),
                ),
            ),
        };
        self.view(mid)[2]
    }

    /// How `stroke` draws `path` at a depth where a scene unit is `ppu` pixels: its width and dashes in pixels,
    /// a closed loop's dashes fitted to come out whole.
    fn stroke_style(&self, stroke: &Stroke, ppu: f32, path: &Path) -> Option<vector::Stroke> {
        let width = stroke.width.px(ppu, self.height);
        if !(width > 0.0 && width.is_finite()) {
            return None;
        }
        let dash = stroke.dash.and_then(|[on, off]| {
            let (mut on, mut off) = (on.px(ppu, self.height), off.px(ppu, self.height));
            let mut lines = Polylines::default();
            vector::flatten(path, &vector::IDENTITY, &vector::IDENTITY, &mut lines);
            if let [(points, true)] = lines.iter().collect::<Vec<_>>()[..] {
                let around: f32 = points
                    .windows(2)
                    .map(|w| (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]))
                    .sum::<f32>()
                    + points
                        .first()
                        .zip(points.last())
                        .map_or(0.0, |(a, b)| (a[0] - b[0]).hypot(a[1] - b[1]));
                let period = on + off;
                if period > 0.0 && around > 0.0 {
                    let fit = around / (around / period).round().max(1.0) / period;
                    on *= fit;
                    off *= fit;
                }
            }
            Dash::new(&[on, off], 0.0).map(Arc::new)
        });
        Some(vector::Stroke {
            width,
            cap: stroke.cap,
            join: stroke.join,
            miter_limit: 4.0,
            dash,
        })
    }

    /// An arrow's head, facing the camera at its tip: a triangle `head` long along the line's way on the page.
    fn head(&self, ends: [Vec3; 2], head: Length, ppu: f32) -> Option<Path> {
        let (qa, qb) = (self.view(ends[0]), self.view(ends[1]));
        if !self.visible(qb) {
            return None;
        }
        // Just short of the tip along the line, for its way on the page.
        let back = add(qb, scale(sub(qa, qb), 1e-3));
        let back = if self.visible(back) { back } else { qb };
        let (tip, from) = (self.screen(qb), self.screen(back));
        let d = [tip[0] - from[0], tip[1] - from[1]];
        let l = d[0].hypot(d[1]);
        let h = head.px(ppu, self.height);
        if !(l > 0.0 && h > 0.0 && h.is_finite()) {
            return None;
        }
        let (dx, dy) = (d[0] / l, d[1] / l);
        let base = [tip[0] - dx * h, tip[1] - dy * h];
        let w = h * 0.45;
        let mut b = PathBuilder::new();
        b.move_to(tip);
        b.line_to([base[0] - dy * w, base[1] + dx * w]);
        b.line_to([base[0] + dy * w, base[1] - dx * w]);
        b.close();
        Some(b.finish())
    }

    /// Draws `shape` as path commands after what `cmds` holds.
    pub(super) fn shape(&self, shape: &Shape3d, cmds: &mut Vec<Cmd>) {
        let ppu = self.px_per_unit(self.depth(&shape.geometry));
        // A line that solids can hide is drawn in two parts: in sight, then hidden, faded by the stroke's share.
        let split = shape
            .stroke
            .filter(|s| s.hidden < 1.0 && !self.solids.is_empty() && shape.geometry.has_lines());
        let (area, line) = self.paths(shape, split.map(|_| false));
        if let (
            Geometry::Block {
                center,
                axes,
                taper,
                light,
            },
            Some(color),
        ) = (&shape.geometry, shape.fill)
        {
            // Each face lit flat.
            self.block_fill((*center, *axes, *taper, *light), color, cmds);
        } else if let (Some(path), Some(color)) = (area, shape.fill) {
            cmds.push(Cmd::Path {
                path: Arc::new(path.live()),
                transform: vector::IDENTITY,
                style: PathStyle::Fill(FillRule::NonZero),
                brush: self.shade(&shape.geometry, color).unwrap_or(Brush::Solid(color)),
            });
        }
        let Some(stroke) = &shape.stroke else { return };
        if let Some(path) = line
            && let Some(style) = self.stroke_style(stroke, ppu, &path)
        {
            cmds.push(Cmd::Path {
                path: Arc::new(path.live()),
                transform: vector::IDENTITY,
                style: PathStyle::Stroke(style),
                brush: Brush::Solid(stroke.color),
            });
        }
        if let Some(s) = split.filter(|s| s.hidden > 0.0)
            && let (_, Some(path)) = self.paths(shape, Some(true))
            && let Some(style) = self.stroke_style(stroke, ppu, &path)
        {
            cmds.push(Cmd::Path {
                path: Arc::new(path.live()),
                transform: vector::IDENTITY,
                style: PathStyle::Stroke(style),
                brush: Brush::Solid(s.color.with_alpha(s.color.a * s.hidden)),
            });
        }
        if let Geometry::Arrow { ends, head } = &shape.geometry
            && let Some(path) = self.head(*ends, *head, ppu)
        {
            cmds.push(Cmd::Path {
                path: Arc::new(path.live()),
                transform: vector::IDENTITY,
                style: PathStyle::Fill(FillRule::NonZero),
                brush: Brush::Solid(stroke.color),
            });
        }
    }

    /// Whether page point `at` is in `shape`'s fill, or on its stroke or within `slop` pixels of it.
    /// A flat shape's outline flattened finely enough for its nearest part, in ems, and where a point of it is
    /// in view space; `None` when it has no size.
    fn flat(
        &self,
        path: &Path,
        at: Vec3,
        size: Length,
        plane: Option<[Vec3; 2]>,
    ) -> Option<(Polylines, impl Fn(&Point) -> Vec3)> {
        let o = self.view(at);
        let (u, v) = match plane {
            None => ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
            Some([a, b]) => (self.turn(a), self.turn(b)),
        };
        let ppu = self.px_per_unit(o[2]);
        let em = size.units(ppu, self.height);
        if !(em > 0.0 && em.is_finite()) {
            return None;
        }
        // Twice its size at its middle, for parts tilted nearer.
        let px = 2.0 * em * ppu;
        let mut lines = Polylines::default();
        vector::flatten(path, &[px, 0.0, 0.0, px, 0.0, 0.0], &vector::IDENTITY, &mut lines);
        Some((lines, move |p: &Point| {
            add(o, add(scale(u, p[0] * em), scale(v, p[1] * em)))
        }))
    }

    /// Draws the closed polygon through view-space `points` with `pen`, cut at the near plane.
    fn polygon(&self, points: impl Iterator<Item = Vec3> + Clone, pen: &mut Pen) {
        let mut prev: Option<Vec3> = None;
        let first = points.clone().next();
        for q in points.chain(first) {
            if let Some(p) = prev {
                self.line(p, q, pen);
            }
            prev = Some(q);
        }
        pen.end(true);
    }

    /// Whether `at` is in the box a flat shape's outline spans, as drawn: a click between two letters picks text.
    fn hits_flat(&self, geometry: &Geometry, at: Point) -> bool {
        let Geometry::Flat {
            path,
            at: o,
            size,
            plane,
        } = geometry
        else {
            return false;
        };
        let Some((lines, to)) = self.flat(path, *o, *size, *plane) else {
            return false;
        };
        let mut b = [f32::INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY];
        for p in lines.iter().flat_map(|(points, _)| points) {
            b = [b[0].min(p[0]), b[1].min(p[1]), b[2].max(p[0]), b[3].max(p[1])];
        }
        if b[0] > b[2] {
            return false;
        }
        let corners = [[b[0], b[1]], [b[2], b[1]], [b[2], b[3]], [b[0], b[3]]];
        let mut pen = Pen::new(true, self.window);
        self.polygon(corners.iter().map(&to), &mut pen);
        let Some(path) = pen.finish() else {
            return false;
        };
        let mut lines = Polylines::default();
        vector::flatten(&path, &vector::IDENTITY, &vector::IDENTITY, &mut lines);
        winding(&lines, at) != 0
    }

    pub(super) fn hits(&self, shape: &Shape3d, at: Point, slop: f32) -> bool {
        if self.hits_flat(&shape.geometry, at) {
            return true;
        }
        let ppu = self.px_per_unit(self.depth(&shape.geometry));
        let (area, line) = self.paths(shape, None);
        let mut lines = Polylines::default();
        let inside = |path: &Path, lines: &mut Polylines| {
            lines.clear();
            vector::flatten(path, &vector::IDENTITY, &vector::IDENTITY, lines);
            winding(lines, at) != 0
        };
        if area.as_ref().is_some_and(|p| inside(p, &mut lines)) {
            return true;
        }
        if let Geometry::Arrow { ends, head } = &shape.geometry
            && let Some(p) = self.head(*ends, *head, ppu)
            && inside(&p, &mut lines)
        {
            return true;
        }
        let (Some(stroke), Some(path)) = (&shape.stroke, line) else {
            return false;
        };
        let reach = stroke.width.px(ppu, self.height) / 2.0 + slop;
        lines.clear();
        vector::flatten(&path, &vector::IDENTITY, &vector::IDENTITY, &mut lines);
        lines.iter().any(|(points, closed)| {
            let back = closed.then(|| [*points.last().unwrap_or(&at), *points.first().unwrap_or(&at)]);
            points
                .windows(2)
                .map(|w| [w[0], w[1]])
                .chain(back)
                .any(|[a, b]| to_segment(at, a, b) <= reach)
                || (points.len() == 1 && to_segment(at, points[0], points[0]) <= reach)
        })
    }
}

/// How many times polylines (each closed) wind round point `p`.
pub(super) fn winding(lines: &Polylines, p: Point) -> i32 {
    let mut w = 0;
    for (points, _) in lines.iter() {
        let n = points.len();
        for i in 0..n {
            let (a, b) = (points[i], points[(i + 1) % n]);
            if (a[1] <= p[1]) != (b[1] <= p[1]) {
                let x = a[0] + (p[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0]);
                if x > p[0] {
                    w += if b[1] > a[1] { 1 } else { -1 };
                }
            }
        }
    }
    w
}

/// How far point `p` is from the segment from `a` to `b`.
fn to_segment(p: Point, a: Point, b: Point) -> f32 {
    let d = [b[0] - a[0], b[1] - a[1]];
    let l2 = d[0] * d[0] + d[1] * d[1];
    let t = if l2 > 0.0 {
        (((p[0] - a[0]) * d[0] + (p[1] - a[1]) * d[1]) / l2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (p[0] - a[0] - d[0] * t).hypot(p[1] - a[1] - d[1] * t)
}
