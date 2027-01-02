//! Shapes that aren't opaque solids, as chunks of vertices and triangles in the scene's own units ([`Chunk`]):
//! fills, lines, arrow heads, text, and translucent solids. Each vertex places itself through the camera in the
//! vertex stage (`vs_flat` in the render module's `view3d.wgsl`, the view module's `raster` on the CPU): a point is
//!
//! `A + s · (U c.x + V c.y + N c.z)`
//!
//! with `A`, `U`, `V` and the length `s` (scene units, pixels or a share of the view's height) its shape's frame,
//! `N` = `U` × `V`, and `c` the point's coefficients in it. A point in the scene is `c` itself in the identity
//! frame; a ring's points are `(cos t, sin t, 0)` round its center; facing shapes take the camera's axes for `U`
//! and `V`. A line's vertex carries its segment's other end and the point beyond its own end, so the vertex
//! stage can widen it on screen, join it to the next and fit its dashes; it's drawn as a quad.

use ruin_css::sort::Sort as _;
use std::borrow::Cow;
use std::sync::Arc;

use super::piece::{CUBE_FACES, add, capsule_mesh, cross, dot, length, pack, scale, sub, unit};
use super::{Color, Geometry, Length, Mesh, Round, Shape3d, Stroke, Vec3};
use crate::paint::vector::{self, LineCap, LineJoin, Polylines};

/// The words of a flat vertex: nine `Float32x4` attributes (as `f32` bits) and one `Uint32x4`.
///
/// | words | what |
/// |---|---|
/// | 0-3 | `A.xyz`, `s` |
/// | 4-7 | `U.xyz`, `s`'s unit (0 scene units, 1 pixels, 2 a share of the view's height) |
/// | 8-11 | `V.xyz`, the line's width |
/// | 12-15 | `c.xyz`, the width's unit |
/// | 16-19 | a line's other end's coefficients (a lit triangle's normal's), how far along the line `c` is (in coefficients) |
/// | 20-23 | the point beyond `c` on the line (a lit triangle's light, a block edge's first face's normal), a closed line's length (in coefficients) |
/// | 24-27 | dash and gap lengths, the side of the line (±1), the share of alpha kept behind solids |
/// | 28-31 | the shape's middle in the scene, where pixel dashes are measured; 0 |
/// | 32-35 | a block edge's second face's normal; 0 |
/// | 36-39 | flags ([`MODE`] and the rest), color (RGBA8, red in the low byte, straight alpha), dash units (on, then off shifted by 2), the least width of a line in pixels (`f32` bits) |
pub const FLAT_WORDS: usize = 40;

/// A flat vertex ([`FLAT_WORDS`]).
pub type FlatVertex = [u32; FLAT_WORDS];

/// The flags' low four bits: what a vertex is part of.
pub const MODE: u32 = 0xf;
/// A fill's point.
pub const FILL: u32 = 0;
/// A corner of a line's quad.
pub const LINE: u32 = 1;
/// A corner of the quad of a sphere's outline: a line round the circle where the cone from the eye touches it,
/// `A` its center and `s` its radius.
pub const OUTLINE: u32 = 2;
/// A corner of an arrow's head, facing the camera: `A` its tip, `U` its tail's point (in the scene), `s` its
/// length, `c` the corner (along the line from the tip, across it).
pub const HEAD: u32 = 3;
/// A point of a lit triangle (a translucent solid), its normal's coefficients and the light in words 16 and 20.
pub const LIT: u32 = 4;
/// `U` and `V` are the camera's right and up.
pub const FACING: u32 = 1 << 4;
/// A line's caps, two bits: 0 butt, 1 round, 2 square.
pub const CAP_SHIFT: u32 = 5;
/// The point beyond `c` is there: the line goes on, joined (mitered) to the next.
pub const BEYOND: u32 = 1 << 7;
/// A bevel join: no miter.
pub const BEVEL: u32 = 1 << 8;
/// The line is dashed.
pub const DASHED: u32 = 1 << 9;
/// The line is a closed loop: its dashes fitted to come out whole round it.
pub const CLOSED: u32 = 1 << 10;
/// A lit triangle's back is left out.
pub const CULL_BACK: u32 = 1 << 11;
/// A block's edge: drawn only where one of its two faces faces the eye.
pub const EDGE: u32 = 1 << 12;
/// The vertex is at its segment's second end.
pub const SECOND: u32 = 1 << 13;
/// The segment's first end is joined to the line before it: no cap there.
pub const JOIN_FIRST: u32 = 1 << 14;
/// The segment's second end is joined to the line after it.
pub const JOIN_SECOND: u32 = 1 << 15;
/// A lit triangle has no highlight.
pub const MATTE: u32 = 1 << 16;

/// How much nearer than they are flat shapes are tested against solids' depth, as a share of their depth, so
/// lines on a solid's surface (a block's edges) aren't hidden by it.
pub const DEPTH_BIAS: f32 = 5e-4;

/// How many points round a whole turn a ring in the scene is drawn with.
const TURN_POINTS: f32 = 192.0;

/// How many grid lines each way at most.
const MAX_GRID_LINES: u16 = 1024;

/// A shape's vertices and triangles, in the order drawn: its fill's, then its stroke's; text's the other way round, so an
/// outline leaves its letters whole.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Chunk {
    pub verts: Vec<FlatVertex>,
    /// Three a triangle, into `verts`.
    pub index: Vec<u32>,
}

/// A shape's frame ([module docs](self)).
#[derive(Clone, Copy)]
struct Frame {
    a: Vec3,
    s: Length,
    u: Vec3,
    v: Vec3,
    flags: u32,
}

/// The identity frame: coefficients are points in the scene.
const SCENE: Frame = Frame {
    a: [0.0; 3],
    s: Length::World(1.0),
    u: [1.0, 0.0, 0.0],
    v: [0.0, 1.0, 0.0],
    flags: 0,
};

/// What's the same for every vertex of a shape's line.
#[derive(Clone, Copy)]
struct Pen {
    width: Length,
    color: Color,
    dash: Option<[Length; 2]>,
    cap: LineCap,
    join: LineJoin,
    hidden: f32,
    least_px: f32,
    mid: Vec3,
}

fn bits(v: Vec3) -> [u32; 3] {
    v.map(f32::to_bits)
}

impl Chunk {
    /// A vertex of `frame` at `c`, the rest of its words from `fill`.
    fn vertex(frame: &Frame, c: Vec3, flags: u32, color: Color, fill: impl FnOnce(&mut FlatVertex)) -> FlatVertex {
        let mut v = [0u32; FLAT_WORDS];
        let (s, unit) = length(frame.s);
        v[0..3].copy_from_slice(&bits(frame.a));
        v[3] = s.to_bits();
        v[4..7].copy_from_slice(&bits(frame.u));
        v[7] = unit.to_bits();
        v[8..11].copy_from_slice(&bits(frame.v));
        v[12..15].copy_from_slice(&bits(c));
        v[36] = frame.flags | flags;
        v[37] = pack(color);
        fill(&mut v);
        v
    }

    /// Fills triangles of `frame` at coefficients `points` (three a triangle).
    fn fill(&mut self, frame: &Frame, points: &[Vec3], color: Color) {
        let base = self.verts.len() as u32;
        self.verts.reserve(points.len());
        self.index.reserve(points.len());
        for &c in points {
            self.verts.push(Chunk::vertex(frame, c, FILL, color, |_| {}));
        }
        self.index.extend((0..points.len() as u32).map(|i| base + i));
    }

    /// Fills `cells` of `frame`, four coefficients each round its edge.
    fn cells(&mut self, frame: &Frame, cells: &[Cell], place: impl Fn([f32; 2]) -> Vec3, color: Color) {
        self.verts.reserve(cells.len() * 4);
        self.index.reserve(cells.len() * 6);
        for cell in cells {
            let base = self.verts.len() as u32;
            for &p in cell {
                self.verts.push(Chunk::vertex(frame, place(p), FILL, color, |_| {}));
            }
            self.index.extend(CELL.map(|i| base + i));
        }
    }

    /// Strokes the line of `frame` through coefficients `points`, closed back to the first when `closed`: a quad
    /// a segment, each corner knowing its segment's ends and the points beyond them.
    fn line(&mut self, frame: &Frame, points: &[Vec3], closed: bool, pen: &Pen, mode: u32) {
        // Most lines have no point to leave out.
        let finite = |q: &Vec3| q.iter().all(|v| v.is_finite());
        let points: Cow<'_, [Vec3]> = if points.iter().all(finite) && points.windows(2).all(|w| w[0] != w[1]) {
            points.into()
        } else {
            let mut p: Vec<Vec3> = Vec::with_capacity(points.len());
            for q in points {
                if p.last() != Some(q) && finite(q) {
                    p.push(*q);
                }
            }
            p.into()
        };
        let points = match &*points {
            [first, rest @ .., last] if closed && first == last => &points[..=rest.len()],
            all => all,
        };
        let n = points.len();
        if n < 2 {
            return;
        }
        let segments = if closed && n > 2 { n } else { n - 1 };
        let closed = closed && n > 2;
        let length_of = |i: usize| {
            let way = sub(points[(i + 1) % n], points[i]);
            dot(way, way).sqrt()
        };
        let total = (0..segments).fold(0.0, |d, i| d + length_of(i));
        self.verts.reserve(segments * 4);
        self.index.reserve(segments * 6);
        // How far along the line the segment ends.
        let mut to = 0.0;
        let (width, width_unit) = length(pen.width);
        let mut flags = mode | (pen.cap as u32) << CAP_SHIFT;
        if pen.join == LineJoin::Bevel {
            flags |= BEVEL;
        }
        let mut dash_units = 0;
        let mut dash = [0.0; 2];
        if let Some([on, off]) = pen.dash {
            let ((a, au), (b, bu)) = (length(on), length(off));
            if a > 0.0 && b >= 0.0 && a.is_finite() && b.is_finite() {
                flags |= DASHED;
                dash = [a, b];
                dash_units = au as u32 | (bu as u32) << 2;
            }
        }
        if closed {
            flags |= CLOSED;
        }
        for i in 0..segments {
            let from = to;
            to += length_of(i);
            let (ia, ib) = (i, (i + 1) % n);
            // The point before the segment's first end, and after its second.
            let before = if i > 0 || closed {
                Some(points[(i + n - 1) % n])
            } else {
                None
            };
            let after = if i + 1 < segments || closed {
                Some(points[(i + 2) % n])
            } else {
                None
            };
            let base = self.verts.len() as u32;
            let joins = if before.is_some() { JOIN_FIRST } else { 0 } | if after.is_some() { JOIN_SECOND } else { 0 };
            for (end, this, other, beyond, at) in [
                (0, points[ia], points[ib], before, from),
                (1, points[ib], points[ia], after, to),
            ] {
                for side in [-1.0f32, 1.0] {
                    let mut f = flags | joins | if end == 1 { SECOND } else { 0 };
                    if beyond.is_some() {
                        f |= BEYOND;
                    }
                    self.verts.push(Chunk::vertex(frame, this, f, pen.color, |v| {
                        v[11] = width.to_bits();
                        v[15] = width_unit.to_bits();
                        v[16..19].copy_from_slice(&bits(other));
                        v[19] = at.to_bits();
                        v[20..23].copy_from_slice(&bits(beyond.unwrap_or(this)));
                        v[23] = if closed { total } else { 0.0 }.to_bits();
                        v[24] = dash[0].to_bits();
                        v[25] = dash[1].to_bits();
                        v[26] = side.to_bits();
                        v[27] = pen.hidden.to_bits();
                        v[28..31].copy_from_slice(&bits(pen.mid));
                        v[38] = dash_units;
                        v[39] = pen.least_px.to_bits();
                    }));
                }
            }
            // Corners: first end's two sides, then the second's.
            self.index
                .extend_from_slice(&[base, base + 1, base + 3, base, base + 3, base + 2]);
        }
    }
}

/// `shape`'s chunk: its fill and its stroke. Empty for an opaque solid's fill (a piece of its own) and what
/// draws nothing.
pub fn chunk(shape: &Shape3d) -> Chunk {
    let mut out = Chunk::default();
    let solid = super::piece::is_solid(shape);
    let fill = shape.fill.filter(|c| c.a > 0.0 && !solid);
    let pen = shape
        .stroke
        .filter(|s| s.color.a > 0.0)
        .map(|s| pen(&s, middle(&shape.geometry)));
    let hidden = |p: Pen| Pen {
        hidden: if shape.geometry.has_lines() { p.hidden } else { 0.0 },
        ..p
    };
    match &shape.geometry {
        Geometry::Segment([a, b]) => {
            if let Some(p) = pen {
                out.line(&SCENE, &[*a, *b], false, &hidden(p), LINE);
            }
        }
        Geometry::Polyline { points, closed } => {
            if let (Some(c), true) = (fill, *closed) {
                polygon(&mut out, points, c);
            }
            if let Some(p) = pen {
                out.line(&SCENE, points, *closed, &hidden(p), LINE);
            }
        }
        Geometry::Ring(r) => {
            if let (Some(p), Some((frame, pts, whole))) = (pen, round(r)) {
                out.line(&frame, &pts, whole, &hidden(p), LINE);
            }
        }
        Geometry::Disc(r) => {
            if let Some((frame, pts, whole)) = round(r) {
                if let Some(c) = fill {
                    let mut tris = Vec::with_capacity(pts.len() * 3);
                    for w in pts.windows(2) {
                        tris.extend_from_slice(&[[0.0; 3], w[0], w[1]]);
                    }
                    if whole && let (Some(&first), Some(&last)) = (pts.first(), pts.last()) {
                        tris.extend_from_slice(&[[0.0; 3], last, first]);
                    }
                    out.fill(&frame, &tris, c);
                }
                if let Some(p) = pen {
                    let mut line = pts;
                    if !whole {
                        line.insert(0, [0.0; 3]);
                    }
                    out.line(&frame, &line, true, &hidden(p), LINE);
                }
            }
        }
        Geometry::Grid { origin, u, v, cells } => {
            if let Some(p) = pen {
                let [cu, cv] = [cells[0].min(MAX_GRID_LINES), cells[1].min(MAX_GRID_LINES)];
                let lines = usize::from(cu) + usize::from(cv) + 2;
                out.verts.reserve(lines * 4);
                out.index.reserve(lines * 6);
                let (across, down) = (scale(*u, f32::from(cu)), scale(*v, f32::from(cv)));
                for i in 0..=cu {
                    let a = add(*origin, scale(*u, f32::from(i)));
                    out.line(&SCENE, &[a, add(a, down)], false, &hidden(p), LINE);
                }
                for j in 0..=cv {
                    let a = add(*origin, scale(*v, f32::from(j)));
                    out.line(&SCENE, &[a, add(a, across)], false, &hidden(p), LINE);
                }
            }
        }
        Geometry::Arrow { ends: [a, b], head } => {
            if let Some(p) = pen {
                out.line(&SCENE, &[*a, *b], false, &hidden(p), LINE);
                let frame = Frame {
                    a: *b,
                    s: *head,
                    u: *a,
                    v: [0.0; 3],
                    flags: 0,
                };
                // The tip, then the base's corners: along the line back from the tip, and across it.
                out.fill(&frame, &[[0.0, 0.0, 0.0], [1.0, 0.45, 0.0], [1.0, -0.45, 0.0]], p.color);
                let n = out.verts.len();
                for v in &mut out.verts[n - 3..] {
                    v[36] = (v[36] & !MODE) | HEAD;
                    v[27] = hidden(p).hidden.to_bits();
                    v[28..31].copy_from_slice(&bits(p.mid));
                }
            }
        }
        Geometry::Sphere { center, radius, light } => {
            if let Some(c) = fill {
                lit_round(&mut out, [*center; 2], *radius, c, *light);
            }
            if let Some(p) = pen {
                let frame = Frame {
                    a: *center,
                    s: *radius,
                    u: [1.0, 0.0, 0.0],
                    v: [0.0, 1.0, 0.0],
                    flags: 0,
                };
                out.line(
                    &frame,
                    &circle(TURN_POINTS as usize / 2),
                    true,
                    &Pen { hidden: 0.0, ..p },
                    OUTLINE,
                );
            }
        }
        Geometry::Capsule { ends, radius, light } => {
            if let Some(c) = fill {
                lit_round(&mut out, *ends, *radius, c, *light);
            }
        }
        Geometry::Block {
            center,
            axes,
            taper,
            light,
        } => block(&mut out, *center, *axes, *taper, fill, *light, pen.map(hidden)),
        Geometry::Flat { path, at, size, plane } => {
            let (u, v, flags) = match plane {
                Some([u, v]) => (*u, *v, 0),
                None => ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], FACING),
            };
            let frame = Frame {
                a: *at,
                s: *size,
                u,
                v,
                flags,
            };
            let mut lines = Polylines::default();
            // Fine enough for text drawn a few hundred pixels an em, and no finer than small text shows on a screen with
            // two pixels to one of the page's: each point is four vertices of an outline.
            let em = match *size {
                Length::Px(px) => (px * 2.0).clamp(8.0, 64.0),
                Length::World(_) | Length::View(_) => 64.0,
            };
            vector::flatten(path, &[em, 0.0, 0.0, em, 0.0, 0.0], &vector::IDENTITY, &mut lines);
            let loops: Vec<Vec<[f32; 2]>> = lines.iter().map(|(p, _)| p.to_vec()).collect();
            if let Some(p) = pen {
                for l in &loops {
                    let pts: Vec<Vec3> = l.iter().map(|p| [p[0], p[1], 0.0]).collect();
                    out.line(&frame, &pts, true, &Pen { hidden: 0.0, ..p }, LINE);
                }
            }
            if let Some(c) = fill {
                out.cells(&frame, &cells(&loops), |p| [p[0], p[1], 0.0], c);
            }
        }
        Geometry::Mesh { mesh, light } => {
            if let Some(c) = fill {
                translucent(&mut out, mesh, c, *light);
            }
        }
        // Its own pieces are drawn, not a chunk of the view's.
        Geometry::Model { .. } => {}
    }
    out
}

/// A mesh something shows through: its triangles, lit where they have normals.
fn translucent(out: &mut Chunk, mesh: &Mesh, tint: Color, light: Vec3) {
    let base = out.verts.len() as u32;
    let l = unit(light).unwrap_or([0.0, 1.0, 0.0]);
    for (i, &p) in mesh.points().iter().enumerate() {
        let n = mesh.normal(i);
        let mode = match n {
            Some(_) if mesh.is_matte() => LIT | MATTE,
            Some(_) => LIT,
            None => FILL,
        };
        out.verts.push(Chunk::vertex(&SCENE, p, mode, mesh.color(i, tint), |w| {
            if let Some(n) = n {
                w[16..19].copy_from_slice(&bits(n));
                w[20..23].copy_from_slice(&bits(l));
            }
        }));
    }
    out.index.extend(mesh.triangles().iter().flatten().map(|i| base + i));
}

fn pen(s: &Stroke, mid: Vec3) -> Pen {
    Pen {
        width: s.width,
        color: s.color,
        dash: s.dash,
        cap: s.cap,
        join: s.join,
        hidden: s.hidden.clamp(0.0, 1.0),
        least_px: s.least_px,
        mid,
    }
}

/// Where a shape's lengths in pixels along its lines are measured: its middle.
fn middle(g: &Geometry) -> Vec3 {
    match g {
        Geometry::Segment([a, b]) | Geometry::Arrow { ends: [a, b], .. } | Geometry::Capsule { ends: [a, b], .. } => {
            scale(add(*a, *b), 0.5)
        }
        Geometry::Polyline { points, .. } if !points.is_empty() => {
            let sum = points.iter().fold([0.0; 3], |s, p| add(s, *p));
            scale(sum, 1.0 / points.len() as f32)
        }
        Geometry::Polyline { .. } => [0.0; 3],
        Geometry::Ring(r) | Geometry::Disc(r) => r.center,
        Geometry::Sphere { center, .. } | Geometry::Flat { at: center, .. } | Geometry::Block { center, .. } => *center,
        // A mesh has no lines, and a model's are measured in it.
        Geometry::Mesh { .. } | Geometry::Model { .. } => [0.0; 3],
        Geometry::Grid { origin, u, v, cells } => add(
            *origin,
            add(
                scale(*u, f32::from(cells[0]) / 2.0),
                scale(*v, f32::from(cells[1]) / 2.0),
            ),
        ),
    }
}

/// `n` points round the unit circle.
fn circle(n: usize) -> Vec<Vec3> {
    (0..n)
        .map(|i| {
            let (s, c) = (std::f32::consts::TAU * i as f32 / n as f32).sin_cos();
            [c, s, 0.0]
        })
        .collect()
}

/// A round shape's frame and its arc's points in it, and whether it's a whole turn. `None` for one that draws
/// nothing.
fn round(r: &Round) -> Option<(Frame, Vec<Vec3>, bool)> {
    let (radius, _) = length(r.radius);
    if !(radius > 0.0 && radius.is_finite()) || r.sweep == 0.0 || !r.sweep.is_finite() {
        return None;
    }
    let (u, v, flags) = match r.normal {
        None => ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], FACING),
        Some(n) => {
            let n = unit(n)?;
            let from = sub(r.from, scale(n, dot(r.from, n)));
            let u = unit(from)
                .or_else(|| unit(cross(n, [0.0, 0.0, 1.0])))
                .or_else(|| unit(cross(n, [1.0, 0.0, 0.0])))?;
            (u, cross(n, u), 0)
        }
    };
    let sweep = r.sweep.clamp(-std::f32::consts::TAU, std::f32::consts::TAU);
    // A clockwise sweep runs the other way round.
    let v = if sweep < 0.0 { scale(v, -1.0) } else { v };
    let sweep = sweep.abs();
    let whole = sweep >= std::f32::consts::TAU;
    let steps = ((TURN_POINTS * sweep / std::f32::consts::TAU).ceil() as usize).max(2);
    let count = if whole { steps } else { steps + 1 };
    let pts = (0..count)
        .map(|i| {
            let (s, c) = (sweep * i as f32 / steps as f32).sin_cos();
            [c, s, 0.0]
        })
        .collect();
    let frame = Frame {
        a: r.center,
        s: r.radius,
        u,
        v,
        flags,
    };
    Some((frame, pts, whole))
}

/// Points round a round shape's arc in its plane, a unit from its center, and the plane's axes in the scene (the
/// camera's right and up stand for them where it faces the camera): every fourth it's drawn with, and its last.
pub(super) fn arc(r: &Round) -> Option<(Vec<Vec3>, Vec3, Vec3)> {
    let (frame, pts, whole) = round(r)?;
    let mut arc: Vec<Vec3> = pts.iter().step_by(4).copied().collect();
    if !whole {
        arc.extend(pts.last());
    }
    Some((arc, frame.u, frame.v))
}

/// A translucent sphere or capsule as lit triangles, its back left out.
fn lit_round(out: &mut Chunk, ends: [Vec3; 2], radius: Length, color: Color, light: Vec3) {
    let [a, b] = ends;
    let z = unit(sub(b, a)).unwrap_or([0.0, 0.0, 1.0]);
    let x = unit(cross(z, [0.0, 1.0, 0.0]))
        .or_else(|| unit(cross(z, [1.0, 0.0, 0.0])))
        .unwrap_or([1.0, 0.0, 0.0]);
    let y = cross(z, x);
    let l = unit(light).unwrap_or([0.0, 1.0, 0.0]);
    let (verts, index) = capsule_mesh(48, 12);
    let base = out.verts.len() as u32;
    for v in &verts {
        let frame = Frame {
            a: if v[3] == 0.0 { a } else { b },
            s: radius,
            u: x,
            v: y,
            flags: 0,
        };
        let c = [v[0], v[1], v[2]];
        out.verts.push(Chunk::vertex(&frame, c, LIT | CULL_BACK, color, |w| {
            w[16..19].copy_from_slice(&bits(c));
            w[20..23].copy_from_slice(&bits(l));
        }));
    }
    out.index.extend(index.iter().map(|i| base + i));
}

/// A block's faces (translucent: lit triangles) and its edges, each drawn where a face beside it faces the eye.
fn block(
    out: &mut Chunk,
    center: Vec3,
    axes: [Vec3; 3],
    taper: f32,
    fill: Option<Color>,
    light: Vec3,
    pen: Option<Pen>,
) {
    let fine = axes
        .iter()
        .all(|a| dot(*a, *a) > 0.0 && a.iter().all(|v| v.is_finite()));
    if !fine || !center.iter().all(|v| v.is_finite()) {
        return;
    }
    let taper = taper.clamp(0.0, 1.0);
    let corners = super::piece::block_corners(center, axes, taper);
    let inv = axes.map(|a| scale(a, 1.0 / dot(a, a)));
    let normals: Vec<Option<Vec3>> = CUBE_FACES
        .iter()
        .enumerate()
        .map(|(k, (face, n))| {
            if k == 1 && taper >= 1.0 {
                return None;
            }
            let ny = if n[0] != 0.0 { taper / 2.0 } else { n[1] };
            let mut m = unit(add(add(scale(inv[0], n[0]), scale(inv[1], ny)), scale(inv[2], n[2])))?;
            if dot(m, sub(corners[face[0]], center)) < 0.0 {
                m = scale(m, -1.0);
            }
            Some(m)
        })
        .collect();
    let l = unit(light).unwrap_or([0.0, 1.0, 0.0]);
    if let Some(color) = fill {
        for ((face, _), n) in CUBE_FACES.iter().zip(&normals) {
            let Some(n) = n else { continue };
            let base = out.verts.len() as u32;
            for &i in face {
                out.verts
                    .push(Chunk::vertex(&SCENE, corners[i], LIT | CULL_BACK, color, |w| {
                        w[16..19].copy_from_slice(&bits(*n));
                        w[20..23].copy_from_slice(&bits(l));
                    }));
            }
            out.index
                .extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
        }
    }
    let Some(pen) = pen else { return };
    // Each edge once, with the faces either side.
    let mut edges: Vec<([usize; 2], [Option<Vec3>; 2])> = Vec::new();
    for ((face, _), n) in CUBE_FACES.iter().zip(&normals) {
        for k in 0..4 {
            let (i, j) = (face[k], face[(k + 1) % 4]);
            let key = [i.min(j), i.max(j)];
            match edges.iter_mut().find(|e| e.0 == key) {
                Some(e) => e.1[1] = *n,
                None => edges.push((key, [*n, None])),
            }
        }
    }
    for ([i, j], [n1, n2]) in edges {
        if n1.is_none() && n2.is_none() {
            continue;
        }
        let start = out.verts.len();
        out.line(&SCENE, &[corners[i], corners[j]], false, &pen, LINE);
        for v in &mut out.verts[start..] {
            v[36] |= EDGE;
            v[20..23].copy_from_slice(&bits(n1.unwrap_or([0.0; 3])));
            v[32..35].copy_from_slice(&bits(n2.unwrap_or([0.0; 3])));
        }
    }
}

impl Chunk {
    /// Whether it draws nothing.
    pub fn is_empty(&self) -> bool {
        self.index.is_empty()
    }

    /// Whether any of it is drawn faded where solids hide it.
    pub fn hides(&self) -> bool {
        self.verts.iter().any(|v| f32::from_bits(v[27]) > 0.0)
    }

    /// The box round it in the scene, least and greatest corners, and how many pixels its lengths in pixels
    /// may reach past it (infinite for lengths that are a share of the view).
    pub fn bounds(&self) -> ([Vec3; 2], f32) {
        let mut b = [[f32::INFINITY; 3], [f32::NEG_INFINITY; 3]];
        let mut px = 0f32;
        let mut grow = 0f32;
        let put = |b: &mut [Vec3; 2], p: Vec3, r: f32| {
            for k in 0..3 {
                b[0][k] = b[0][k].min(p[k] - r);
                b[1][k] = b[1][k].max(p[k] + r);
            }
        };
        // A length's reach: in the scene, or in pixels.
        let reach = |value: f32, unit: f32| -> (f32, f32) {
            match unit {
                0.0 => (value.abs(), 0.0),
                1.0 => (0.0, value.abs()),
                _ => (0.0, f32::INFINITY),
            }
        };
        for v in &self.verts {
            let w = |i: usize| f32::from_bits(v[i]);
            let a = [w(0), w(1), w(2)];
            let (s, unit) = (w(3), w(7));
            let c = [w(12), w(13), w(14)];
            let flags = v[36];
            let mode = flags & MODE;
            let far = dot(c, c).sqrt().max(1.0);
            if mode == HEAD {
                let (r, p) = reach(s, unit);
                put(&mut b, a, r * 1.2);
                px = px.max(p * 1.2);
                put(&mut b, [w(4), w(5), w(6)], 0.0);
            } else if unit == 0.0 && flags & FACING == 0 && mode != OUTLINE {
                let u = [w(4), w(5), w(6)];
                let vv = [w(8), w(9), w(10)];
                let n = cross(u, vv);
                put(
                    &mut b,
                    add(a, scale(add(add(scale(u, c[0]), scale(vv, c[1])), scale(n, c[2])), s)),
                    0.0,
                );
            } else {
                let (r, p) = reach(s, unit);
                put(&mut b, a, r * far);
                px = px.max(p * far);
            }
            if matches!(mode, LINE | OUTLINE) {
                // Half the width, out to a miter four times that.
                let (r, p) = reach(w(11), w(15));
                grow = grow.max(2.0 * r);
                px = px.max(2.0 * p.max(w(39)));
            }
        }
        if b[0][0] <= b[1][0] {
            b = [b[0].map(|x| x - grow), b[1].map(|x| x + grow)];
        }
        (b, px)
    }
}

/// Fills the closed polygon through scene points `points` by the nonzero rule, in the plane that best fits it.
fn polygon(out: &mut Chunk, points: &Arc<[Vec3]>, color: Color) {
    let n = points.len();
    if n < 3 {
        return;
    }
    // Newell's normal, and the middle.
    let mut normal = [0.0; 3];
    let mut mid = [0.0; 3];
    for i in 0..n {
        let (a, b) = (points[i], points[(i + 1) % n]);
        normal[0] += (a[1] - b[1]) * (a[2] + b[2]);
        normal[1] += (a[2] - b[2]) * (a[0] + b[0]);
        normal[2] += (a[0] - b[0]) * (a[1] + b[1]);
        mid = add(mid, a);
    }
    let mid = scale(mid, 1.0 / n as f32);
    let Some(normal) = unit(normal) else {
        return;
    };
    let e1 = unit(cross(normal, [0.0, 1.0, 0.0]))
        .or_else(|| unit(cross(normal, [1.0, 0.0, 0.0])))
        .unwrap_or([1.0, 0.0, 0.0]);
    let e2 = cross(normal, e1);
    let flat: Vec<[f32; 2]> = points
        .iter()
        .map(|p| {
            let d = sub(*p, mid);
            [dot(d, e1), dot(d, e2)]
        })
        .collect();
    let place = |p: [f32; 2]| add(mid, add(scale(e1, p[0]), scale(e2, p[1])));
    out.cells(&SCENE, &cells(&[flat]), place, color);
}

/// An edge of a polygon for [`cells`]: from its lower end to its upper, and which way it went (+1 up).
#[derive(Clone, Copy)]
struct Edge {
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    dir: i32,
}

impl Edge {
    fn x(&self, y: f32) -> f32 {
        if self.y1 == self.y0 {
            return self.x0;
        }
        self.x0 + (self.x1 - self.x0) * (y - self.y0) / (self.y1 - self.y0)
    }
}

/// A trapezoid of a filled region: its corners in order round it, the two at the bottom first.
type Cell = [[f32; 2]; 4];

/// The corners of a [`Cell`]'s two triangles.
const CELL: [u32; 6] = [0, 1, 2, 0, 2, 3];

/// The region closed `loops` enclose by the nonzero rule, as triangles (three points each) after what `out`
/// holds: cut into trapezoids where an edge ends or two cross.
pub fn nonzero(loops: &[Vec<[f32; 2]>], out: &mut Vec<[f32; 2]>) {
    out.extend(cells(loops).iter().flat_map(|c| CELL.map(|i| c[i as usize])));
}

/// The region closed `loops` enclose by the nonzero rule. Each trapezoid goes up as far as the two edges beside it do, or
/// to where one crosses another, so there are about as many as edges however many heights those end at.
fn cells(loops: &[Vec<[f32; 2]>]) -> Vec<Cell> {
    let mut edges = Vec::new();
    for l in loops {
        let n = l.len();
        for i in 0..n {
            let (p, q) = (l[i], l[(i + 1) % n]);
            if p[1] == q[1] || !(p.iter().chain(&q).all(|v| v.is_finite())) {
                continue;
            }
            edges.push(if p[1] < q[1] {
                Edge {
                    x0: p[0],
                    y0: p[1],
                    x1: q[0],
                    y1: q[1],
                    dir: 1,
                }
            } else {
                Edge {
                    x0: q[0],
                    y0: q[1],
                    x1: p[0],
                    y1: p[1],
                    dir: -1,
                }
            });
        }
    }
    edges.order_by(|a, b| a.y0.total_cmp(&b.y0));
    let mut ys: Vec<f32> = edges.iter().flat_map(|e| [e.y0, e.y1]).collect();
    ys.order_by(f32::total_cmp);
    ys.dedup();
    let mut sweep = Sweep {
        edges: &edges,
        active: Vec::new(),
        order: Vec::new(),
        open: Vec::new(),
        done: Vec::with_capacity(edges.len()),
    };
    let mut next = 0;
    for w in ys.windows(2) {
        let (ya, yb) = (w[0], w[1]);
        sweep.active.retain(|&e| edges[e].y1 > ya);
        while next < edges.len() && edges[next].y0 <= ya {
            sweep.active.push(next);
            next += 1;
        }
        sweep.slab(ya, yb, 0);
    }
    sweep.done.extend(sweep.open.iter().map(|(_, c)| *c));
    sweep.done
}

/// An edge across a slab, by its place in the list: where it is at the slab's middle, bottom and top.
struct Across {
    edge: usize,
    middle: f32,
    ends: [f32; 2],
}

/// Going up over the edges, slab by slab: between each two heights where one ends or two cross.
struct Sweep<'a> {
    edges: &'a [Edge],
    active: Vec<usize>,
    /// The slab's edges from left to right, kept to be used again.
    order: Vec<Across>,
    /// The trapezoids that reach the top of the slab before, by the edges on their left and right.
    open: Vec<([usize; 2], Cell)>,
    done: Vec<Cell>,
}

impl Sweep<'_> {
    /// Fills between heights `ya` and `yb`, every active edge spanning them: cut again where two cross inside.
    fn slab(&mut self, ya: f32, yb: f32, depth: u32) {
        let ym = (ya + yb) / 2.0;
        self.order.clear();
        self.order.extend(self.active.iter().filter_map(|&edge| {
            let e = &self.edges[edge];
            (e.y0 <= ym && e.y1 >= ym).then(|| Across {
                edge,
                middle: e.x(ym),
                ends: [e.x(ya), e.x(yb)],
            })
        }));
        self.order.order_by(|a, b| a.middle.total_cmp(&b.middle));
        if depth < 16
            && let Some(y) = self.order.windows(2).find_map(|w| crossing(&w[0], &w[1], [ya, ym, yb]))
        {
            self.slab(ya, y, depth + 1);
            self.slab(y, yb, depth + 1);
            return;
        }
        let mut winding = 0;
        let mut start = None;
        for e in &self.order {
            let was = winding;
            winding += self.edges[e.edge].dir;
            if was == 0 && winding != 0 {
                start = Some(e);
            } else if was != 0
                && winding == 0
                && let Some(s) = start.take()
            {
                let beside = [s.edge, e.edge];
                let [c, d] = [[e.ends[1], yb], [s.ends[1], yb]];
                match self.open.iter_mut().find(|(b, cell)| *b == beside && cell[2][1] == ya) {
                    Some((_, cell)) => (cell[2], cell[3]) = (c, d),
                    None => self.open.push((beside, [[s.ends[0], ya], [e.ends[0], ya], c, d])),
                }
            }
        }
        // What this slab didn't carry on ends below it.
        let done = &mut self.done;
        self.open.retain(|(_, cell)| {
            let on = cell[2][1] == yb;
            if !on {
                done.push(*cell);
            }
            on
        });
    }
}

/// The height at which `a`, on the left at the middle of a slab, crosses `b`, if they do inside it.
fn crossing(a: &Across, b: &Across, [ya, ym, yb]: [f32; 3]) -> Option<f32> {
    let [bottom, top] = [a.ends[0] - b.ends[0], a.ends[1] - b.ends[1]];
    if bottom <= 1e-6 && top <= 1e-6 {
        return None;
    }
    let middle = a.middle - b.middle;
    let (t0, t1, d0, d1) = if bottom > 1e-6 {
        (ya, ym, bottom, middle)
    } else {
        (ym, yb, middle, top)
    };
    let t = if d0 != d1 { d0 / (d0 - d1) } else { 0.5 };
    let y = t0 + (t1 - t0) * t.clamp(0.0, 1.0);
    (y > ya && y < yb).then_some(y)
}
