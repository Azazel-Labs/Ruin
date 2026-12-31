//! Clip paths covered exactly, per pixel, rather than from a mask: basic shapes ([`ExactShape`]) from their
//! geometry, and any other path from its edges ([`crate::paint::edges`]). paint.wgsl's `exact_clip` evaluates the same
//! parts, from the program `ruin::render` encodes them as.

use super::*;
use crate::paint::edges::{self, PathProgram};
use crate::paint::{ClipOp, ClipPart, CutEdge, ExactShape};
use ruin_css::sort::Sort as _;

/// The most edges a polygon covered from its points has: one with more is covered from its edges.
pub const MAX_EXACT_EDGES: usize = 16;
/// The most parts a clip path covered exactly has: one with more is drawn from its mask.
pub const MAX_EXACT_PARTS: usize = 8;
/// The most stops a part's edge program takes: a part whose program is longer is drawn from its mask (paint.wgsl
/// reads its length from 16 bits).
pub const MAX_PART_STOPS: usize = 0xffff;

/// A clip path's part as renderers cover it exactly ([`exact_clip`]): its shape in the page's coordinates (those
/// its clip's transform takes its own to), and how it combines with the parts before it, as [`ClipPart`]'s.
#[derive(Clone, Debug, PartialEq)]
pub struct ExactPart {
    pub geom: ExactGeom,
    pub rule: FillRule,
    pub op: ClipOp,
    pub inverted: bool,
    pub alpha: f32,
    /// Whether it's a cut ([`ExactShape::Cut`]), covered edge by edge as `edges` says: only a polygon is.
    pub whole: bool,
    /// A cut's [`CutEdge`]s, two bits an edge (0 for any other part).
    pub edges: u32,
}

/// An [`ExactPart`]'s shape.
#[derive(Clone, Debug, PartialEq)]
pub enum ExactGeom {
    /// A shape with no area: an ellipse with a radius of 0, an empty rectangle.
    Empty,
    /// A polygon through the first `len` points, closed: in the page's coordinates, or in device pixels once
    /// [`ExactPart::placed`].
    Polygon {
        points: [vector::Point; MAX_EXACT_EDGES],
        len: usize,
    },
    /// An ellipse, in the coordinates `to_shape` takes the page's to (the page's own for `None`).
    Ellipse {
        center: vector::Point,
        radii: [f32; 2],
        to_shape: Option<Transform>,
    },
    /// A rectangle with rounded corners, in the coordinates `to_shape` takes the page's to.
    Rounded { shape: RRect, to_shape: Option<Transform> },
    /// Any other path, covered from its edges: its program from the page's coordinates.
    Program(Arc<PathProgram>),
}

impl ExactPart {
    /// It with a polygon's points in device pixels, through `xf` (paint.wgsl places them per pixel).
    pub fn placed(mut self, xf: &Xf) -> ExactPart {
        if let ExactGeom::Polygon { points, len } = &mut self.geom {
            for p in &mut points[..*len] {
                *p = vector::apply(&xf.fwd, *p);
            }
        }
        self
    }
}

/// A clip path whose parts renderers cover exactly (see [`exact_clip`]).
#[derive(Clone, Debug)]
pub struct ExactClip<'a> {
    parts: &'a [ClipPart],
    /// Each part's edge program, for those not covered from their shape.
    programs: Vec<Option<Arc<PathProgram>>>,
    /// How much coarser its programs were made than for their scale, at least and at most (`exact_clip_snapped`).
    coarser: [f32; 2],
    t: Transform,
    inv: Transform,
}

/// The programs clip paths' parts were cut into ([`edges::cut`]), `None` for one that makes none, which takes the longest
/// to find out: one clip may be opened round each of many shapes, moved for each, and again in every frame.
#[doc(hidden)]
#[derive(Debug, Default)]
pub struct Cuts {
    /// By a path's key, its rule and how big its pixels are.
    kept: FastMap<(u64, bool, u32), Option<Arc<edges::Cut>>>,
    /// About how many stops they have.
    stops: usize,
}

/// The most stops [`Cuts`] keeps, 8 bytes each: past them it starts again.
const KEPT_STOPS: usize = 1 << 20;

impl Cuts {
    fn program(&mut self, path: &Path, t: &Transform, rule: FillRule, unit: f32) -> Option<PathProgram> {
        let key = (path.key(), rule == FillRule::EvenOdd, unit.to_bits());
        if !self.kept.contains_key(&key) {
            let cut = edges::cut(path, t, &PathStyle::Fill(rule), unit).map(Arc::new);
            // A path that makes none takes its room in the map.
            self.stops += 16 + cut.as_ref().map_or(0, |c| c.len());
            if self.stops > KEPT_STOPS {
                self.kept.clear();
                self.stops = 0;
            }
            self.kept.insert(key, cut);
        }
        Some(self.kept.get(&key)?.as_ref()?.through(t))
    }
}

/// A clip path renderers cover exactly, drawn through `xf`: at most [`MAX_EXACT_PARTS`] parts, through a transform
/// that doesn't flatten them, each an [`ExactShape`] (a polygon of at most [`MAX_EXACT_EDGES`] edges) or a path
/// whose edges make a program ([`edges::program`], at most [`MAX_PART_STOPS`] long). `None` for any other, which
/// is drawn from its mask ([`clip_mask`]).
pub fn exact_clip<'a>(c: &'a ClipPath, xf: &Xf) -> Option<ExactClip<'a>> {
    exact_clip_snapped(c, xf, &edges::Units::Drawn, &mut Cuts::default())
}

/// [`exact_clip`], with its programs made for what `units` says (a power of two at or below their scale, or a
/// zoomed transform's cut): the GPU renderer's, made for a range of a transform's scales. `cuts` has those made before.
#[doc(hidden)]
pub fn exact_clip_snapped<'a>(
    c: &'a ClipPath,
    xf: &Xf,
    units: &edges::Units,
    cuts: &mut Cuts,
) -> Option<ExactClip<'a>> {
    let snap = !matches!(units, edges::Units::Drawn);
    if c.parts.len() > MAX_EXACT_PARTS {
        return None;
    }
    let inv = vector::invert(&c.transform)?;
    let mut programs = Vec::new();
    let mut coarser = [f32::INFINITY, 1.0];
    for p in c.parts.iter() {
        let program = match &p.exact {
            Some(ExactShape::Polygon(points)) if points.len() > MAX_EXACT_EDGES => true,
            // A cut, covered edge by edge, which a program doesn't do: past its edges, a mask.
            Some(ExactShape::Cut { points, .. }) if points.len() > MAX_EXACT_EDGES => return None,
            Some(_) => false,
            None => true,
        };
        if !program {
            programs.push(None);
            continue;
        }
        // Not magnified nor in perspective, a mask is as sharp and cheaper (`edges::from_edges`), unless it would be
        // cut off, or its programs are made for a range of scales.
        if !snap && !edges::from_edges(xf) && !outgrows_mask(c) {
            return None;
        }
        let t = &c.transform;
        let prog = match edges::bounds_through(&p.path, t) {
            Some(b) => {
                let (unit, k) = units.unit(xf, t, b)?;
                coarser = [coarser[0].min(k), coarser[1].max(k)];
                cuts.program(&p.path, t, p.rule, unit)?
            }
            // No points: nothing.
            None => cuts.program(&p.path, t, p.rule, 1.0)?,
        };
        if prog.stops.len() > MAX_PART_STOPS {
            return None;
        }
        programs.push(Some(Arc::new(prog)));
    }
    Some(ExactClip {
        parts: &c.parts,
        programs,
        coarser,
        t: c.transform,
        inv,
    })
}

/// Whether clip `c` is longer than a mask can be.
fn outgrows_mask(c: &ClipPath) -> bool {
    let of = c.parts.iter().filter(|p| !p.inverted);
    let bounds = of.filter_map(|p| edges::bounds_through(&p.path, &c.transform));
    let whole = bounds.reduce(|a, b| [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])]);
    whole.is_some_and(|b| edges::too_long(b, 0.0))
}

impl ExactClip<'_> {
    /// Whether a part is covered from its edges, by a program made for the scale it's drawn at.
    #[doc(hidden)]
    pub fn has_programs(&self) -> bool {
        self.programs.iter().any(Option::is_some)
    }

    /// How much coarser its programs were made than for their scale, at least and at most.
    #[doc(hidden)]
    pub fn coarser(&self) -> [f32; 2] {
        self.coarser
    }

    /// Its parts, in order, in the page's coordinates.
    pub fn parts(&self) -> impl Iterator<Item = ExactPart> + '_ {
        self.parts.iter().zip(&self.programs).map(|(p, prog)| ExactPart {
            geom: match prog {
                Some(prog) if prog.is_empty() => ExactGeom::Empty,
                Some(prog) => ExactGeom::Program(Arc::clone(prog)),
                None => self.geom(p.exact.as_ref().expect("exact_clip takes exact shapes or programs")),
            },
            rule: p.rule,
            op: p.op,
            inverted: p.inverted,
            alpha: p.alpha,
            whole: matches!(p.exact, Some(ExactShape::Cut { .. })),
            edges: match &p.exact {
                Some(ExactShape::Cut { edges, .. }) => *edges,
                _ => 0,
            },
        })
    }

    /// A shape in the page's coordinates: in its own, moved and scaled there, where that keeps it the shape it is
    /// (an ellipse scaled along its axes, a rounded rectangle scaled evenly); otherwise with the transform back.
    fn geom(&self, shape: &ExactShape) -> ExactGeom {
        let t = &self.t;
        let along_axes = t[1] == 0.0 && t[2] == 0.0;
        match shape {
            ExactShape::Polygon(ps) | ExactShape::Cut { points: ps, .. } => {
                let mut points = [[0.0; 2]; MAX_EXACT_EDGES];
                for (q, p) in points.iter_mut().zip(ps.iter()) {
                    *q = vector::apply(t, *p);
                }
                ExactGeom::Polygon { points, len: ps.len() }
            }
            ExactShape::Ellipse { center, radii } => {
                if !(radii[0] > 0.0 && radii[1] > 0.0) {
                    ExactGeom::Empty
                } else if along_axes {
                    ExactGeom::Ellipse {
                        center: vector::apply(t, *center),
                        radii: [radii[0] * t[0].abs(), radii[1] * t[3].abs()],
                        to_shape: None,
                    }
                } else {
                    ExactGeom::Ellipse {
                        center: *center,
                        radii: *radii,
                        to_shape: Some(self.inv),
                    }
                }
            }
            ExactShape::Rounded(s) => {
                let r = s.rect;
                if !(r.w > 0.0 && r.h > 0.0) {
                    return ExactGeom::Empty;
                }
                let radii = s.radii;
                if !(along_axes && (s.is_rect() || t[0].abs() == t[3].abs())) {
                    return ExactGeom::Rounded {
                        shape: RRect::new(r, radii),
                        to_shape: Some(self.inv),
                    };
                }
                let [x0, y0] = vector::apply(t, [r.x, r.y]);
                let [x1, y1] = vector::apply(t, [r.right(), r.bottom()]);
                let mut radii = radii.map(|v| corner::scale(v, t[0].abs()));
                // Mirrored, the corners trade places.
                if t[0] < 0.0 {
                    radii = [radii[1], radii[0], radii[3], radii[2]];
                }
                if t[3] < 0.0 {
                    radii = [radii[3], radii[2], radii[1], radii[0]];
                }
                let rect = crate::paint::Rect::new(x0.min(x1), y0.min(y1), (x1 - x0).abs(), (y1 - y0).abs());
                ExactGeom::Rounded {
                    shape: RRect::new(rect, radii),
                    to_shape: None,
                }
            }
        }
    }

    /// Where it reaches in the page's coordinates, x0, y0, x1, y1: the union of its parts' bounds, a unit wider on
    /// each side (as a mask is a pixel wider), within which an inverted part covers what its shape doesn't. Empty
    /// (all 0) when no part has any area.
    pub fn bounds(&self) -> [f32; 4] {
        let t = &self.t;
        let mut b: Option<[f32; 4]> = None;
        for p in self.parts() {
            let r = match p.geom {
                ExactGeom::Empty => continue,
                ExactGeom::Polygon { points, len } => {
                    let mut r = [f32::INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY];
                    for q in &points[..len] {
                        r = [r[0].min(q[0]), r[1].min(q[1]), r[2].max(q[0]), r[3].max(q[1])];
                    }
                    // A polygon with no area has no mask, nor bounds.
                    if !(r[0] < r[2] && r[1] < r[3]) {
                        continue;
                    }
                    r
                }
                ExactGeom::Ellipse {
                    center: c,
                    radii: [rx, ry],
                    to_shape,
                } => {
                    let r = [c[0] - rx, c[1] - ry, c[0] + rx, c[1] + ry];
                    if to_shape.is_some() { vector::bounds(t, r) } else { r }
                }
                ExactGeom::Rounded { shape, to_shape } => {
                    let s = shape.rect;
                    let r = [s.x, s.y, s.right(), s.bottom()];
                    if to_shape.is_some() { vector::bounds(t, r) } else { r }
                }
                ExactGeom::Program(prog) => prog.bounds,
            };
            b = Some(match b {
                Some(b) => [b[0].min(r[0]), b[1].min(r[1]), b[2].max(r[2]), b[3].max(r[3])],
                None => r,
            });
        }
        b.map_or([0.0; 4], |b| [b[0] - 1.0, b[1] - 1.0, b[2] + 1.0, b[3] + 1.0])
    }
}

/// How much of device pixel (x, y) a clip's exact parts cover, combined in order from 0, as [`clip_mask`] combines
/// parts' masks: polygons [`ExactPart::placed`] in device pixels, the other shapes through `xf`. As paint.wgsl's
/// `exact_clip`.
#[inline]
pub fn exact_coverage(parts: &[ExactPart], xf: &Xf, x: usize, y: usize) -> f32 {
    let mut c = 0.0;
    for p in parts {
        let v = part_coverage(p, xf, x, y);
        let v = if p.inverted { 1.0 - v } else { v };
        c = p.op.apply(c, v * p.alpha);
    }
    c
}

/// How much of device pixel (x, y) part `p` covers, before it's inverted or weighed.
#[inline]
fn part_coverage(p: &ExactPart, xf: &Xf, x: usize, y: usize) -> f32 {
    match &p.geom {
        ExactGeom::Empty => 0.0,
        ExactGeom::Polygon { points, len } if p.whole => cut_coverage(&points[..*len], p.edges, x as f32, y as f32),
        ExactGeom::Polygon { points, len } => polygon_coverage(&points[..*len], p.rule, x as f32, y as f32),
        ExactGeom::Ellipse {
            center,
            radii,
            to_shape,
        } => shape_coverage(xf, to_shape.as_ref(), x, y, |q| ellipse_edge(*center, *radii, q)),
        ExactGeom::Rounded { shape, to_shape: None } => coverage(shape, xf, x, y),
        ExactGeom::Rounded {
            shape,
            to_shape: Some(s),
        } => shape_coverage(xf, Some(s), x, y, |q| edge(shape, q[0], q[1])),
        ExactGeom::Program(prog) => edges::coverage(&prog.stops, local(xf, x, y), xf.axes(x, y)),
    }
}

/// How many of a row's pixels [`exact_coverage_run`] works out together.
pub(crate) const RUN: usize = 8;

/// [`exact_coverage`] at pixels `xs` (at most [`RUN`]) of row `y`, into `out`: part by part, each over all the
/// pixels in a loop of its own, so a part's math is laid out a pixel to a lane, or not packed at all, rather than
/// packed within one pixel, which leaves lanes over and is slower than not packing whenever the compiler does it.
pub(crate) fn exact_coverage_run(parts: &[ExactPart], xf: &Xf, y: usize, xs: &[usize], out: &mut [f32]) {
    out.fill(0.0);
    let mut v = [0.0; RUN];
    let v = &mut v[..xs.len()];
    for p in parts {
        match &p.geom {
            ExactGeom::Ellipse {
                center,
                radii,
                to_shape,
            } => shape_coverage_run(xf, to_shape.as_ref(), y, xs, v, |q| ellipse_edge(*center, *radii, q)),
            ExactGeom::Rounded {
                shape,
                to_shape: Some(s),
            } => shape_coverage_run(xf, Some(s), y, xs, v, |q| edge(shape, q[0], q[1])),
            _ => {
                for (v, &x) in v.iter_mut().zip(xs) {
                    *v = part_coverage(p, xf, x, y);
                }
            }
        }
        for (c, &v) in out.iter_mut().zip(v.iter()) {
            let v = if p.inverted { 1.0 - v } else { v };
            *c = p.op.apply(*c, v * p.alpha);
        }
    }
}

/// [`shape_coverage`] at pixels `xs` of row `y`, into `out`.
fn shape_coverage_run(
    xf: &Xf,
    to_shape: Option<&Transform>,
    y: usize,
    xs: &[usize],
    out: &mut [f32],
    edge: impl Fn(vector::Point) -> (f32, [f32; 2]),
) {
    for (o, &x) in out.iter_mut().zip(xs) {
        *o = shape_coverage(xf, to_shape, x, y, &edge);
    }
}

/// How much of device pixel (x, y) a shape covers whose edge nearest a point (in its coordinates) `edge` gives,
/// as `coverage` covers a rounded rectangle: the shape in the coordinates `to_shape` takes `xf`'s local ones to,
/// the distance and normal carried into device pixels through both. As paint.wgsl's `shape_coverage`.
pub fn shape_coverage(
    xf: &Xf,
    to_shape: Option<&Transform>,
    x: usize,
    y: usize,
    edge: impl Fn(vector::Point) -> (f32, [f32; 2]),
) -> f32 {
    let moves = xf.moves_only();
    let l = if moves {
        [x as f32 - xf.fwd[4] + 0.5, y as f32 - xf.fwd[5] + 0.5]
    } else {
        local(xf, x, y)
    };
    let (l, s) = match to_shape {
        Some(s) => (vector::apply(s, l), s),
        None if moves => {
            let (d, n) = edge(l);
            return edge_coverage(d, n);
        }
        None => (l, &vector::IDENTITY),
    };
    let (d, n) = edge(l);
    // The normal back through the shape's transform, then the page's: each inverse's transpose.
    let n = [s[0] * n[0] + s[1] * n[1], s[2] * n[0] + s[3] * n[1]];
    let i = &xf.inv;
    let g = if moves {
        n
    } else {
        [i[0] * n[0] + i[1] * n[1], i[2] * n[0] + i[3] * n[1]]
    };
    affine_edge_coverage(d, g)
}

/// Distance from `p` to an ellipse's edge (negative inside), to first order (exact for a circle), and the edge's
/// outward normal there. As paint.wgsl's `ellipse_edge`.
#[inline]
pub fn ellipse_edge(center: vector::Point, radii: [f32; 2], p: vector::Point) -> (f32, [f32; 2]) {
    let q = [p[0] - center[0], p[1] - center[1]];
    let u = [q[0] / radii[0], q[1] / radii[1]];
    let g = [u[0] / radii[0], u[1] / radii[1]];
    let k1 = (u[0] * u[0] + u[1] * u[1]).sqrt();
    let k2 = (g[0] * g[0] + g[1] * g[1]).sqrt();
    if k2 <= 0.0 {
        return (-radii[0].min(radii[1]), [1.0, 0.0]);
    }
    (k1 * (k1 - 1.0) / k2, [g[0] / k2, g[1] / k2])
}

/// How much of the pixel whose top-left corner is (px, py) a polygon (in device pixels) covers by `rule`: the area
/// of each edge's trapezoid to its right within the pixel, signed by which way it goes, summed (the winding
/// number's integral over the pixel, as [`path_mask`] accumulates it) and taken as `rule` takes a mask's sum. Exact
/// for any polygon that doesn't cross itself within the pixel. As paint.wgsl's `polygon_coverage`.
pub fn polygon_coverage(points: &[vector::Point], rule: FillRule, px: f32, py: f32) -> f32 {
    let Some(&last) = points.last() else {
        return 0.0;
    };
    let mut a = 0.0;
    let mut prev = last;
    for &p in points {
        a += edge_area(prev, p, px, py);
        prev = p;
    }
    fill_value(a, rule)
}

/// How much of the pixel whose top-left corner is (px, py) a convex polygon (in device pixels) covers, each edge
/// k covering it as [`CutEdge::of`] `edges` says, the pixel taking the least of them: [`ExactShape::Cut`]'s
/// coverage. A polygon with no area covers nothing. As paint.wgsl's `cut_coverage`.
pub fn cut_coverage(points: &[vector::Point], edges: u32, px: f32, py: f32) -> f32 {
    let n = points.len();
    if n < 3 {
        return 0.0;
    }
    // Which way round it goes, for which side of each edge is inside.
    let o = points[0];
    let mut area = 0.0;
    for k in 1..n - 1 {
        let (a, b) = (points[k], points[k + 1]);
        area += (a[0] - o[0]) * (b[1] - o[1]) - (b[0] - o[0]) * (a[1] - o[1]);
    }
    if area == 0.0 {
        return 0.0;
    }
    let turn = if area > 0.0 { 1.0 } else { -1.0 };
    let c = [px + 0.5, py + 0.5];
    let mut v: f32 = 1.0;
    for k in 0..n {
        let (a, b) = (points[k], points[(k + 1) % n]);
        let e = [b[0] - a[0], b[1] - a[1]];
        let len = (e[0] * e[0] + e[1] * e[1]).sqrt();
        if len <= 0.0 {
            continue;
        }
        // The inward normal, and how far inside the center is along it.
        let m = [-e[1] * turn / len, e[0] * turn / len];
        let d = (c[0] - a[0]) * m[0] + (c[1] - a[1]) * m[1];
        let edge = match CutEdge::of(edges, k) {
            // On the line, the side its normal points to the right (or down) of takes the pixel, so two pieces
            // cut along it don't both.
            CutEdge::Whole => {
                if d > 0.0 || (d == 0.0 && (m[0] > 0.0 || (m[0] == 0.0 && m[1] > 0.0))) {
                    1.0
                } else {
                    0.0
                }
            }
            CutEdge::Grown => {
                if d + 0.5 * (m[0].abs() + m[1].abs()) > 0.0 {
                    1.0
                } else {
                    0.0
                }
            }
            CutEdge::Smooth => edge_coverage(-d, m),
        };
        v = v.min(edge);
    }
    v
}

/// A winding number's integral over a pixel, as `rule` fills it (as [`path_mask`] takes its sums).
pub(crate) fn fill_value(a: f32, rule: FillRule) -> f32 {
    match rule {
        FillRule::NonZero => a.abs().min(1.0),
        FillRule::EvenOdd => {
            let s = a.abs() % 2.0;
            if s > 1.0 { 2.0 - s } else { s }
        }
    }
}

/// The signed area of the pixel whose top-left corner is (px, py) to the right of the edge from `p0` to `p1`, within
/// the rows the edge spans: positive going down. As paint.wgsl's `edge_area`.
pub fn edge_area(p0: vector::Point, p1: vector::Point, px: f32, py: f32) -> f32 {
    if p0[1] == p1[1] {
        return 0.0;
    }
    let (dir, a, b) = if p0[1] < p1[1] { (1.0, p0, p1) } else { (-1.0, p1, p0) };
    let y0 = a[1].max(py);
    let y1 = b[1].min(py + 1.0);
    if y1 <= y0 {
        return 0.0;
    }
    // Where along the edge those rows start and end, which stays within it however flat it is.
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let x0 = a[0] + (y0 - a[1]) / dy * dx;
    let x1 = a[0] + (y1 - a[1]) / dy * dx;
    dir * (y1 - y0) * mean_clamped(px + 1.0 - x0, px + 1.0 - x1)
}

/// The mean of `u` clamped to 0..1 as `u` goes evenly from `u0` to `u1`: the share of a pixel's row to the right
/// of an edge that crosses it from `u0` to `u1` short of its right side. As paint.wgsl's `mean_clamped`.
pub fn mean_clamped(u0: f32, u1: f32) -> f32 {
    let (lo, hi) = (u0.min(u1), u0.max(u1));
    if hi <= 0.0 {
        return 0.0;
    }
    if lo >= 1.0 {
        return 1.0;
    }
    let span = hi - lo;
    if span < 1e-6 {
        return (0.5 * (lo + hi)).clamp(0.0, 1.0);
    }
    // Where along it u passes 0 and 1: 0 before the first, rising evenly between, 1 after the second.
    let t0 = (-lo / span).clamp(0.0, 1.0);
    let t1 = ((1.0 - lo) / span).clamp(0.0, 1.0);
    (t1 - t0) * 0.5 * (lo.max(0.0) + hi.min(1.0)) + (1.0 - t1)
}

/// The widest run of pixels `a..b` of row `y`, within `reg`, that `parts` cover exactly whole, as
/// [`exact_coverage`] finds each: of polygons (and parts with no area) by where no edge crosses the row's pixels,
/// or of a lone circle through a transform that only moves. None (`a >= b`) of any other clip, or where it finds
/// none.
pub(crate) fn exact_interior(parts: &[ExactPart], xf: &Xf, y: usize, reg: Region) -> (usize, usize) {
    const NONE: (usize, usize) = (0, 0);
    // Pixel corners as `f32`s exactly, and far from where `edge_area`'s arithmetic loses whole pixels.
    if reg.x0 >= reg.x1 || reg.x1 as f32 > span::EXACT_LIMIT || y as f32 >= span::EXACT_LIMIT {
        return NONE;
    }
    match parts {
        [
            ExactPart {
                geom:
                    ExactGeom::Ellipse {
                        center,
                        radii,
                        to_shape: None,
                    },
                ..
            },
        ] if radii[0] == radii[1] && xf.moves_only() => circle_interior(parts, xf, (*center, radii[0]), y, reg),
        _ => polygons_interior(parts, xf, y, reg).unwrap_or(NONE),
    }
}

/// [`exact_interior`] of polygons: the columns no edge reaches into in row `y`, where each edge adds the same to
/// every pixel's sum ([`edge_area`]: all of it, the edge being left of the pixel, or none), so every pixel of a
/// run of them is covered alike; the widest run that's covered whole.
fn polygons_interior(parts: &[ExactPart], xf: &Xf, y: usize, reg: Region) -> Option<(usize, usize)> {
    let (py, py1) = (y as f32, y as f32 + 1.0);
    let mut reached: smallvec::SmallVec<[(usize, usize); 32]> = smallvec::SmallVec::new();
    for p in parts {
        let points = match &p.geom {
            ExactGeom::Empty => continue,
            ExactGeom::Polygon { points, len } if !p.whole => &points[..*len],
            _ => return None,
        };
        let Some(&last) = points.last() else { continue };
        let mut prev = last;
        for &q in points {
            let (a, b) = if prev[1] < q[1] { (prev, q) } else { (q, prev) };
            prev = q;
            // As `edge_area` finds where the edge crosses the row.
            let (y0, y1) = (a[1].max(py), b[1].min(py1));
            if a[1] == b[1] || y1 <= y0 {
                continue;
            }
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let x0 = a[0] + (y0 - a[1]) / dy * dx;
            let x1 = a[0] + (y1 - a[1]) / dy * dx;
            let (lo, hi) = (x0.min(x1), x0.max(x1));
            if !(lo.is_finite() && hi.is_finite()) {
                return None;
            }
            // A pixel at least two left of it and one right of it takes none of it or all, with room to spare
            // for `px + 1 - x`'s rounding.
            let from = (lo.floor() - 2.0).max(0.0) as usize;
            let to = (hi.ceil() + 2.0).clamp(0.0, span::EXACT_LIMIT) as usize;
            reached.push((from.max(reg.x0), to.min(reg.x1)));
        }
    }
    reached.order();
    let mut best = (0, 0);
    let mut at = reg.x0;
    let gap = |a: usize, b: usize, best: &mut (usize, usize)| {
        if b > a && b - a > best.1 - best.0 && exact_coverage(parts, xf, a, y) == 1.0 {
            *best = (a, b);
        }
    };
    for &(a, b) in &reached {
        gap(at, a.min(reg.x1), &mut best);
        at = at.max(b);
    }
    gap(at, reg.x1, &mut best);
    Some(best)
}

/// [`exact_interior`] of a lone circle at `center` of `radius`, moved only: the pixels whose centers are more
/// than a pixel and a half inside it, which [`shape_coverage`] finds over a pixel inside its edge (from its
/// center, the distance to its edge), so covered whole; the run's ends found so as well.
fn circle_interior(
    parts: &[ExactPart],
    xf: &Xf,
    (center, radius): (vector::Point, f32),
    y: usize,
    reg: Region,
) -> (usize, usize) {
    let [_, _, _, _, ex, ey] = xf.fwd;
    let dy = y as f32 - ey + 0.5 - center[1];
    let room = radius - 1.5;
    let span = room * room - dy * dy;
    if !(room > 0.0 && span > 0.0) {
        return (0, 0);
    }
    let half = span.sqrt();
    // Pixel x's center is at x - ex + 0.5 locally.
    let first = (center[0] - half + ex - 0.5).ceil();
    let last = (center[0] + half + ex - 0.5).floor();
    if !(first.is_finite() && last.is_finite()) || last < first {
        return (0, 0);
    }
    let a = (first.max(0.0) as usize).max(reg.x0);
    let b = ((last + 1.0).clamp(0.0, span::EXACT_LIMIT) as usize).min(reg.x1);
    // Along a row the distance to a circle's edge is greatest at the ends: whole there, whole between.
    let whole = |x: usize| {
        let l = [x as f32 - ex + 0.5, y as f32 - ey + 0.5];
        ellipse_edge(center, [radius; 2], l).0 <= -1.0 && exact_coverage(parts, xf, x, y) == 1.0
    };
    if a < b && whole(a) && whole(b - 1) {
        (a, b)
    } else {
        (0, 0)
    }
}

/// The polygon of a clip path that is one plainly (added, not inverted, nor a cut): its points and fill rule, and
/// how strongly it covers.
pub fn lone_polygon(parts: &[ExactPart]) -> Option<(&[vector::Point], FillRule, f32)> {
    let [p] = parts else {
        return None;
    };
    match &p.geom {
        ExactGeom::Polygon { points, len } if p.op == ClipOp::Union && !p.inverted && !p.whole => {
            Some((&points[..*len], p.rule, p.alpha))
        }
        _ => None,
    }
}

/// A rectangle (x0, y0, x1, y1) inside a polygon, which covers every pixel wholly inside it: one around a point
/// inside it (the middle of its points, or one of a grid of three by three across its bounds) that no edge reaches
/// into, as big as a few tries at its shape find. `None` for a polygon with none found. Renderers pass over the polygon's edges there (paint.wgsl
/// `inside_box`).
pub fn inscribed_box(points: &[vector::Point], rule: FillRule) -> Option<[f32; 4]> {
    if points.len() < 3 {
        return None;
    }
    let mut b = [f32::INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY];
    let mut mean = [0.0f32; 2];
    for q in points {
        b = [b[0].min(q[0]), b[1].min(q[1]), b[2].max(q[0]), b[3].max(q[1])];
        mean = [mean[0] + q[0], mean[1] + q[1]];
    }
    let (w, h) = (b[2] - b[0], b[3] - b[1]);
    if !(w > 0.0 && h > 0.0) || !w.is_finite() || !h.is_finite() {
        return None;
    }
    let n = points.len() as f32;
    let grid = (0..9).map(|k| {
        [
            b[0] + w * (1 + k % 3) as f32 * 0.25,
            b[1] + h * (1 + k / 3) as f32 * 0.25,
        ]
    });
    let centers = std::iter::once([mean[0] / n, mean[1] / n]).chain(grid);
    let shapes = [[1.0, 1.0], [1.0, 0.5], [0.5, 1.0], [1.0, 0.75], [0.75, 1.0]];
    let area = |r: [f32; 4]| (r[2] - r[0]) * (r[3] - r[1]);
    let mut best: Option<[f32; 4]> = None;
    for c in centers {
        if !winds(points, rule, c) {
            continue;
        }
        for [fx, fy] in shapes {
            let at = |s: f32| {
                [
                    c[0] - s * fx * w * 0.5,
                    c[1] - s * fy * h * 0.5,
                    c[0] + s * fx * w * 0.5,
                    c[1] + s * fy * h * 0.5,
                ]
            };
            // The largest scale that keeps it clear of the edges.
            let (mut lo, mut hi) = (0.0f32, 1.0f32);
            for _ in 0..16 {
                let mid = 0.5 * (lo + hi);
                if clear(points, at(mid)) { lo = mid } else { hi = mid }
            }
            if lo <= 0.0 {
                continue;
            }
            // Then each side out as far as it stays clear.
            let mut r = at(lo);
            for side in 0..4 {
                let (mut a, mut z) = (0.0f32, if side % 2 == 0 { w } else { h });
                for _ in 0..12 {
                    let mid = 0.5 * (a + z);
                    let mut t = r;
                    t[side] += if side < 2 { -mid } else { mid };
                    if clear(points, t) { a = mid } else { z = mid }
                }
                r[side] += if side < 2 { -a } else { a };
            }
            if best.is_none_or(|b| area(r) > area(b)) {
                best = Some(r);
            }
        }
    }
    best
}

/// Whether point `c` is inside a polygon by `rule`: its winding number there.
fn winds(points: &[vector::Point], rule: FillRule, c: vector::Point) -> bool {
    let mut n = 0i32;
    let mut prev = points[points.len() - 1];
    for &q in points {
        if (prev[1] <= c[1]) != (q[1] <= c[1]) {
            let x = prev[0] + (c[1] - prev[1]) / (q[1] - prev[1]) * (q[0] - prev[0]);
            if x > c[0] {
                n += if q[1] > prev[1] { 1 } else { -1 };
            }
        }
        prev = q;
    }
    match rule {
        FillRule::NonZero => n != 0,
        FillRule::EvenOdd => n % 2 != 0,
    }
}

/// Whether no edge of a polygon reaches rectangle `r` (its sides included), so the winding number is the same all
/// over it.
fn clear(points: &[vector::Point], r: [f32; 4]) -> bool {
    let mut prev = points[points.len() - 1];
    for &q in points {
        // The segment clipped to the rectangle's slab on each axis in turn: what's left is inside it.
        let (mut t0, mut t1) = (0.0f32, 1.0f32);
        let d = [q[0] - prev[0], q[1] - prev[1]];
        let mut meets = true;
        for k in 0..2 {
            if d[k] == 0.0 {
                if prev[k] < r[k] || prev[k] > r[k + 2] {
                    meets = false;
                    break;
                }
            } else {
                let (a, b) = ((r[k] - prev[k]) / d[k], (r[k + 2] - prev[k]) / d[k]);
                t0 = t0.max(a.min(b));
                t1 = t1.min(a.max(b));
            }
        }
        if meets && t0 <= t1 {
            return false;
        }
        prev = q;
    }
    true
}
