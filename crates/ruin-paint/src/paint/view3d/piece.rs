//! Each shape of a 3D view as a piece of geometry in the scene's own units, made once and kept by a hash of the
//! shape ([`Pieces`]), so shapes recorded again unchanged keep theirs and a GPU renderer keeps their slots.
//!
//! Nothing here depends on the camera. What does (a pixel length's size in the scene, a facing shape's plane) is
//! left to the vertex stage, which both renderers run: the render module's `view3d.wgsl` and the CPU rasterizer.
//!
//! - **Rounds**: an opaque sphere or capsule, an instance ([`ROUND_FLOATS`] floats) of a shared unit capsule.
//! - **Blocks**: an opaque block, an instance ([`BLOCK_FLOATS`] floats) of a shared unit cube.
//! - **Meshes**: an opaque mesh, vertices of a few words ([`super::model::MESH_WORDS`]) and triangles.
//! - **Models**: a model where it's placed ([`super::model`]), its geometry its own.
//! - **Chunks**: everything else (fills, lines, arrow heads, text, translucent solids, and solids' outlines and
//!   edges) as vertices and triangles of their own ([`super::flat`]).

use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::sync::{Arc, Mutex};

use super::flat::Chunk;
use super::model::{MeshPiece, PlacedModel};
use super::{Color, Geometry, Length, Shape3d, Stroke, Vec3};

/// The floats of a round's instance: `a.xyz, radius, b.xyz, unit, color.rgba, light.xyz, 0`. Its radius's unit is
/// 0 for scene units, 1 for pixels and 2 for a share of the view's height. Colors are sRGB, straight alpha.
pub const ROUND_FLOATS: usize = 16;

/// The floats of a block's instance: `center.xyz, taper, across.xyz, 0, up.xyz, 0, deep.xyz, 0, color.rgba,
/// light.xyz, 0`: its axes are its half sides.
pub const BLOCK_FLOATS: usize = 24;

/// What a shape is drawn as.
#[derive(Clone, Debug, PartialEq)]
pub enum Piece {
    Round([f32; ROUND_FLOATS]),
    Block([f32; BLOCK_FLOATS]),
    Mesh(Arc<MeshPiece>),
    Model(PlacedModel),
    /// Drawn some other way, or not at all.
    None,
}

/// A shape's piece and the hash it's kept by.
#[derive(Clone, Debug)]
pub struct Shaped {
    /// A hash of the shape: equal shapes have equal hashes.
    pub hash: u64,
    pub piece: Piece,
    /// What else it draws, over the solids: `None` for nothing.
    pub chunk: Option<Arc<Chunk>>,
    /// Whether any of its chunk is drawn faded where solids hide it.
    pub hides: bool,
    /// The box round it in the scene, least and greatest corners, and how many pixels its lengths in pixels may
    /// reach past it. Empty (least above greatest) for none.
    pub bounds: [Vec3; 2],
    pub px: f32,
}

impl PartialEq for Shaped {
    fn eq(&self, other: &Shaped) -> bool {
        self.hash == other.hash
    }
}

/// Whether `shape` is drawn as a solid, with depth: an opaque filled sphere, capsule, block or mesh.
pub fn is_solid(shape: &Shape3d) -> bool {
    let kind = match &shape.geometry {
        Geometry::Sphere { .. } | Geometry::Capsule { .. } | Geometry::Block { .. } => true,
        Geometry::Mesh { mesh, .. } => mesh.opaque(),
        _ => false,
    };
    kind && shape.fill.is_some_and(|c| c.a >= 1.0)
}

/// A color packed as RGBA8, red in the low byte, straight alpha.
pub fn pack(c: Color) -> u32 {
    let q = |v: f32| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u32;
    q(c.r) | q(c.g) << 8 | q(c.b) << 16 | q(c.a) << 24
}

/// What [`pack`] packed.
pub(crate) fn unpack(c: u32) -> [f32; 4] {
    std::array::from_fn(|k| ((c >> (8 * k)) & 0xff) as f32 / 255.0)
}

pub(crate) fn sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub(crate) fn add(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

pub(crate) fn scale(a: Vec3, s: f32) -> Vec3 {
    [a[0] * s, a[1] * s, a[2] * s]
}

pub(crate) fn dot(a: Vec3, b: Vec3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub(crate) fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

pub(crate) fn unit(a: Vec3) -> Option<Vec3> {
    let l = dot(a, a).sqrt();
    (l > 0.0 && l.is_finite()).then(|| scale(a, 1.0 / l))
}

/// A length's value and unit as an instance or a vertex carries them: 0 scene units, 1 pixels, 2 a share of the
/// view's height.
pub(crate) fn length(l: Length) -> (f32, f32) {
    match l {
        Length::World(v) => (v, 0.0),
        Length::Px(v) => (v, 1.0),
        Length::View(v) => (v, 2.0),
    }
}

/// Feeds `shape` to `h`, its floats by their bits.
fn hash_shape(shape: &Shape3d, h: &mut impl Hasher) {
    let f = |h: &mut _, v: f32| Hasher::write_u32(h, v.to_bits());
    let v3 = |h: &mut _, p: Vec3| p.iter().for_each(|&v| f(h, v));
    let len = |h: &mut _, l: Length| {
        let (v, u) = length(l);
        f(h, v);
        f(h, u);
    };
    let color = |h: &mut _, c: Color| [c.r, c.g, c.b, c.a].iter().for_each(|&v| f(h, v));
    let round = |h: &mut _, r: &super::Round| {
        v3(h, r.center);
        match r.normal {
            Some(n) => v3(h, n),
            None => Hasher::write_u8(h, 9),
        }
        len(h, r.radius);
        v3(h, r.from);
        f(h, r.sweep);
    };
    match &shape.geometry {
        Geometry::Segment(e) => {
            h.write_u8(0);
            e.iter().for_each(|&p| v3(h, p));
        }
        Geometry::Polyline { points, closed } => {
            h.write_u8(1);
            h.write_u8(*closed as u8);
            h.write_usize(points.len());
            points.iter().for_each(|&p| v3(h, p));
        }
        Geometry::Ring(r) => {
            h.write_u8(2);
            round(h, r);
        }
        Geometry::Disc(r) => {
            h.write_u8(3);
            round(h, r);
        }
        Geometry::Grid { origin, u, v, cells } => {
            h.write_u8(4);
            [*origin, *u, *v].iter().for_each(|&p| v3(h, p));
            cells.hash(h);
        }
        Geometry::Arrow { ends, head } => {
            h.write_u8(5);
            ends.iter().for_each(|&p| v3(h, p));
            len(h, *head);
        }
        Geometry::Sphere { center, radius, light } => {
            h.write_u8(6);
            v3(h, *center);
            len(h, *radius);
            v3(h, *light);
        }
        Geometry::Capsule { ends, radius, light } => {
            h.write_u8(7);
            ends.iter().for_each(|&p| v3(h, p));
            len(h, *radius);
            v3(h, *light);
        }
        Geometry::Block {
            center,
            axes,
            taper,
            light,
        } => {
            h.write_u8(8);
            v3(h, *center);
            axes.iter().for_each(|&p| v3(h, p));
            f(h, *taper);
            v3(h, *light);
        }
        Geometry::Flat { path, at, size, plane } => {
            h.write_u8(10);
            h.write_u64(path.key());
            v3(h, *at);
            len(h, *size);
            match plane {
                Some(p) => p.iter().for_each(|&p| v3(h, p)),
                None => h.write_u8(9),
            }
        }
        Geometry::Mesh { mesh, light } => {
            h.write_u8(11);
            h.write_u64(mesh.key());
            v3(h, *light);
        }
        Geometry::Model { model, place } => {
            h.write_u8(12);
            h.write_u64(model.0.key);
            place.hash(h);
        }
    }
    match shape.fill {
        Some(c) => color(h, c),
        None => h.write_u8(9),
    }
    match shape.stroke {
        Some(s) => hash_stroke(&s, h),
        None => h.write_u8(9),
    }
    shape.pick.hash(h);
}

fn hash_stroke(s: &Stroke, h: &mut impl Hasher) {
    let (w, u) = length(s.width);
    for v in [w, u, s.color.r, s.color.g, s.color.b, s.color.a, s.hidden, s.least_px] {
        h.write_u32(v.to_bits());
    }
    if let Some(d) = s.dash {
        for l in d {
            let (v, u) = length(l);
            h.write_u32(v.to_bits());
            h.write_u32(u.to_bits());
        }
    }
    h.write_u8(s.cap as u8);
    h.write_u8(s.join as u8);
}

/// A hash of `shape`: equal shapes have equal hashes.
pub fn shape_hash(shape: &Shape3d) -> u64 {
    let mut h = std::hash::DefaultHasher::new();
    hash_shape(shape, &mut h);
    h.finish()
}

impl Shaped {
    /// `shape`'s piece.
    pub fn new(shape: &Shape3d) -> Shaped {
        let mut s = Shaped {
            hash: shape_hash(shape),
            piece: Piece::None,
            chunk: None,
            hides: false,
            bounds: [[f32::INFINITY; 3], [f32::NEG_INFINITY; 3]],
            px: 0.0,
        };
        let chunk = super::flat::chunk(shape);
        if !chunk.is_empty() {
            let ([lo, hi], px) = chunk.bounds();
            s.bound(lo, 0.0);
            s.bound(hi, 0.0);
            s.px = s.px.max(px);
            s.hides = chunk.hides();
            s.chunk = Some(Arc::new(chunk));
        }
        if let Geometry::Model { model, place } = &shape.geometry
            && place.valid()
            && !model.is_empty()
        {
            s.bounds = place.bounds(model.0.bounds);
            s.px = model.0.px;
            s.piece = Piece::Model(PlacedModel {
                model: model.0.clone(),
                place: *place,
            });
        }
        if !is_solid(shape) {
            return s;
        }
        let fill = shape.fill.unwrap_or(Color::WHITE);
        match &shape.geometry {
            Geometry::Sphere { center, radius, light } => s.round([*center; 2], *radius, fill, *light),
            Geometry::Capsule { ends, radius, light } => s.round(*ends, *radius, fill, *light),
            Geometry::Block {
                center,
                axes,
                taper,
                light,
            } => s.block(*center, *axes, *taper, fill, *light),
            Geometry::Mesh { mesh, light } if !mesh.triangles().is_empty() => {
                for &p in mesh.points() {
                    s.bound(p, 0.0);
                }
                s.piece = Piece::Mesh(Arc::new(MeshPiece::new(mesh, fill, *light)));
            }
            _ => {}
        }
        s
    }

    fn bound(&mut self, p: Vec3, r: f32) {
        let [lo, hi] = &mut self.bounds;
        for k in 0..3 {
            lo[k] = lo[k].min(p[k] - r);
            hi[k] = hi[k].max(p[k] + r);
        }
    }

    fn round(&mut self, ends: [Vec3; 2], radius: Length, fill: Color, light: Vec3) {
        let (r, u) = length(radius);
        let finite = ends.iter().flatten().all(|v| v.is_finite());
        if !(r > 0.0 && r.is_finite() && finite) {
            return;
        }
        let l = unit(light).unwrap_or([0.0, 1.0, 0.0]);
        let [a, b] = ends;
        self.piece = Piece::Round([
            a[0], a[1], a[2], r, b[0], b[1], b[2], u, fill.r, fill.g, fill.b, fill.a, l[0], l[1], l[2], 0.0,
        ]);
        // A radius in pixels or a share of the view is a scene length only through a camera.
        let (r, px) = match u {
            0.0 => (r, 0.0),
            1.0 => (0.0, r),
            _ => (0.0, f32::INFINITY),
        };
        self.px = self.px.max(px);
        self.bound(a, r);
        self.bound(b, r);
    }

    fn block(&mut self, center: Vec3, axes: [Vec3; 3], taper: f32, fill: Color, light: Vec3) {
        let fine = axes
            .iter()
            .all(|a| dot(*a, *a) > 0.0 && a.iter().all(|v| v.is_finite()));
        if !fine || !center.iter().all(|v| v.is_finite()) {
            return;
        }
        let taper = taper.clamp(0.0, 1.0);
        let l = unit(light).unwrap_or([0.0, 1.0, 0.0]);
        let [u, v, w] = axes;
        let c = center;
        self.piece = Piece::Block([
            c[0], c[1], c[2], taper, u[0], u[1], u[2], 0.0, v[0], v[1], v[2], 0.0, w[0], w[1], w[2], 0.0, fill.r,
            fill.g, fill.b, fill.a, l[0], l[1], l[2], 0.0,
        ]);
        for p in block_corners(center, axes, taper) {
            self.bound(p, 0.0);
        }
    }
}

/// A block's corners round `center`: the bottom's four, then the top's (meeting in pairs where it's a ridge).
pub fn block_corners(center: Vec3, axes: [Vec3; 3], taper: f32) -> [Vec3; 8] {
    let top = 1.0 - taper;
    std::array::from_fn(|i| {
        let [x, y, z] = CUBE[i];
        let x = if y > 0.0 { x * top } else { x };
        [0, 1, 2].map(|k| center[k] + axes[0][k] * x + axes[1][k] * y + axes[2][k] * z)
    })
}

/// A unit cube's corners: the bottom's four (y = -1), then the top's.
pub const CUBE: [Vec3; 8] = [
    [-1.0, -1.0, -1.0],
    [1.0, -1.0, -1.0],
    [1.0, -1.0, 1.0],
    [-1.0, -1.0, 1.0],
    [-1.0, 1.0, -1.0],
    [1.0, 1.0, -1.0],
    [1.0, 1.0, 1.0],
    [-1.0, 1.0, 1.0],
];

/// Each face of the cube: its corners (in [`CUBE`]), wound counterclockwise seen from outside, and its normal
/// before a taper tilts it; the sides across (x = ±1) lean in by half the taper, as `[±1, taper / 2, 0]`.
pub const CUBE_FACES: [([usize; 4], Vec3); 6] = [
    ([0, 1, 2, 3], [0.0, -1.0, 0.0]),
    ([4, 7, 6, 5], [0.0, 1.0, 0.0]),
    ([0, 4, 5, 1], [0.0, 0.0, -1.0]),
    ([3, 2, 6, 7], [0.0, 0.0, 1.0]),
    ([1, 5, 6, 2], [1.0, 0.0, 0.0]),
    ([0, 3, 7, 4], [-1.0, 0.0, 0.0]),
];

/// The unit cube as the shared mesh blocks are instances of: four vertices a face, each its corner and its face's
/// normal (`x, y, z, nx, ny, nz`; a side across has `ny` 1, its lean by the taper left to the vertex stage), and
/// two triangles a face.
pub fn cube_mesh() -> (Vec<[f32; 6]>, Vec<u32>) {
    let mut verts = Vec::new();
    let mut index = Vec::new();
    for (corners, n) in CUBE_FACES {
        let base = verts.len() as u32;
        let ny = if n[0] != 0.0 { 1.0 } else { n[1] };
        for i in corners {
            let p = CUBE[i];
            verts.push([p[0], p[1], p[2], n[0], ny, n[2]]);
        }
        index.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }
    (verts, index)
}

/// A unit capsule's mesh, `around` points round and `rings` rings in each half: each vertex its direction from
/// the end it belongs to (a unit vector, the axis along z) and which end (0 the first, its half at z ≤ 0, or 1
/// the second), and the triangles' indices, wound counterclockwise seen from outside. A sphere is a capsule
/// whose ends meet.
pub fn capsule_mesh(around: u32, rings: u32) -> (Vec<[f32; 4]>, Vec<u32>) {
    let around = around.max(3);
    let rings = rings.max(1);
    let mut rows: Vec<(f32, f32)> = Vec::new();
    let quarter = std::f32::consts::FRAC_PI_2;
    for i in 0..=rings {
        rows.push((-quarter * (1.0 - i as f32 / rings as f32), 0.0));
    }
    for i in 0..=rings {
        rows.push((quarter * i as f32 / rings as f32, 1.0));
    }
    let mut verts = Vec::new();
    for &(lat, end) in &rows {
        let (sz, cz) = lat.sin_cos();
        for j in 0..=around {
            let (s, c) = (std::f32::consts::TAU * j as f32 / around as f32).sin_cos();
            verts.push([cz * c, cz * s, sz, end]);
        }
    }
    let row = around + 1;
    let mut index = Vec::new();
    for r in 0..rows.len() as u32 - 1 {
        for j in 0..around {
            let (a, b) = (r * row + j, r * row + j + 1);
            let (c, d) = (a + row, b + row);
            index.extend_from_slice(&[a, b, d, a, d, c]);
        }
    }
    (verts, index)
}

/// A view's shapes' pieces in recorded order, and the box round them.
#[derive(Debug, Default)]
pub struct Pieces {
    pub list: Vec<Arc<Shaped>>,
    pub bounds: [Vec3; 2],
    /// How many pixels lengths in pixels reach past the box.
    pub px: f32,
}

impl Pieces {
    /// `shapes`' pieces, reusing those of `old` that hash the same.
    pub fn new<'a>(shapes: impl Iterator<Item = &'a Shape3d>, old: Option<&Pieces>) -> Pieces {
        Pieces::found(shapes, old, &mut HashMap::new())
    }

    /// The same, finding `old`'s in `places`, by their hashes: left empty, its room kept for the next time.
    fn found<'a>(
        shapes: impl Iterator<Item = &'a Shape3d>,
        old: Option<&Pieces>,
        places: &mut HashMap<u64, u32>,
    ) -> Pieces {
        let old = old.map_or(&[][..], |o| &o.list);
        // Most frames change a few shapes and leave the rest in their order, so where the last one was says where the next
        // is. The places are put down at the first that isn't there.
        let mut next = 0;
        let mut p = Pieces {
            list: Vec::with_capacity(shapes.size_hint().1.unwrap_or(0)),
            bounds: [[f32::INFINITY; 3], [f32::NEG_INFINITY; 3]],
            px: 0.0,
        };
        for shape in shapes {
            let hash = shape_hash(shape);
            let at = if old.get(next).is_some_and(|s| s.hash == hash) {
                Some(next)
            } else {
                if places.is_empty() {
                    places.extend(old.iter().enumerate().map(|(i, s)| (s.hash, i as u32)));
                }
                places.get(&hash).map(|&i| i as usize)
            };
            next = at.unwrap_or(next) + 1;
            let s = match at {
                Some(i) => old[i].clone(),
                None => Arc::new(Shaped::new(shape)),
            };
            for k in 0..3 {
                p.bounds[0][k] = p.bounds[0][k].min(s.bounds[0][k]);
                p.bounds[1][k] = p.bounds[1][k].max(s.bounds[1][k]);
            }
            p.px = p.px.max(s.px);
            p.list.push(s);
        }
        places.clear();
        places.shrink_to(p.list.len() * 2);
        p
    }

    /// Whether nothing is drawn.
    pub fn is_empty(&self) -> bool {
        self.list.iter().all(|s| s.piece == Piece::None && s.chunk.is_none())
    }
}

/// A view's pieces, made when first asked for after its shapes change.
#[derive(Default)]
pub(crate) struct PieceCache {
    state: Mutex<Cached>,
}

#[derive(Default)]
struct Cached {
    pieces: Option<Arc<Pieces>>,
    /// Whether they're of the shapes as they are.
    fresh: bool,
    /// Room to find the last ones in ([`Pieces::found`]).
    places: HashMap<u64, u32>,
}

impl PieceCache {
    /// The pieces of those of `shapes`, the view's shapes, that are `on_top`, or of those that aren't.
    pub(crate) fn get(&self, shapes: &[Shape3d], on_top: bool) -> Arc<Pieces> {
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        let Cached { pieces, fresh, places } = &mut *state;
        match pieces {
            Some(p) if *fresh => p.clone(),
            _ => {
                let p = Arc::new(Pieces::found(
                    shapes.iter().filter(|s| s.on_top == on_top),
                    pieces.as_deref(),
                    places,
                ));
                *pieces = Some(p.clone());
                *fresh = true;
                p
            }
        }
    }

    /// Marks the pieces out of date: the shapes changed.
    pub(crate) fn stale(&mut self) {
        self.state.get_mut().unwrap_or_else(|e| e.into_inner()).fresh = false;
    }
}

impl Clone for PieceCache {
    fn clone(&self) -> PieceCache {
        let state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        PieceCache {
            state: Mutex::new(Cached {
                pieces: state.pieces.clone(),
                fresh: state.fresh,
                places: HashMap::new(),
            }),
        }
    }
}

impl std::fmt::Debug for PieceCache {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("PieceCache")
    }
}
