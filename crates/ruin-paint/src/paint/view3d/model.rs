//! Meshes, and models: shapes recorded once and drawn as often as wanted.
//!
//! A view records its shapes afresh each frame and tells what changed by hashing them. That's cheap for a gizmo and
//! dear for a town. A [`Model3d`] is recorded once, off the frame, and a view that draws it
//! ([`super::Draw3d::model`]) records one shape however much is in it: where it is, how far it's turned and
//! stretched and how faded it is ([`Placement`]). A GPU renderer keeps a model's geometry in buffers of its own while any view draws
//! it, so moving, turning, raising and fading one writes a few floats, and two views (a map and its minimap) share it.
//!
//! So a scene too big to draw at once is cut into models by the app, which draws the ones in sight at the detail
//! they're seen at. One the camera can't see at all costs a test of its box.

use std::hash::Hasher;
use std::sync::{Arc, OnceLock};

use super::flat::Chunk;
use super::piece::{BLOCK_FLOATS, Piece, Pieces, ROUND_FLOATS, Shaped, add, cross, dot, pack, scale, sub, unit};
use super::render3d::Frame3d;
use super::text::Letters;
use super::{Camera, Color, Draw3d, Geometry, Shape3d, Vec3, View3d};

/// Triangles in a 3D view: terrain, a hull, anything the other shapes don't make. Each point can have a color, which
/// the fill it's drawn with tints, and a normal, which has it lit; without normals it's drawn in its plain colors.
///
/// ```
/// # extern crate ruin_paint as ruin;
/// use std::sync::Arc;
/// use ruin::paint::view3d::{Camera, Color, Mesh, View3d};
///
/// let slope = Mesh::new(vec![[0.0; 3], [4.0, 1.0, 0.0], [0.0, 0.0, -4.0]], vec![[0, 1, 2]])
///     .colors(vec![Color::from_hex(0x3f6b45), Color::WHITE, Color::from_hex(0x3f6b45)]);
/// let slope = Arc::new(slope);
/// let mut view = View3d::new(Camera::orbit([0.0; 3], 20.0, 40.0, 12.0));
/// view.record(|d| {
///     d.no_stroke().fill(Color::WHITE).mesh(&slope);
/// });
/// ```
#[derive(Clone, Debug, Default)]
pub struct Mesh {
    points: Vec<Vec3>,
    triangles: Vec<[u32; 3]>,
    colors: Vec<Color>,
    normals: Vec<Vec3>,
    matte: bool,
    /// Whether it has an inside: every triangle counterclockwise seen from outside, and no way in.
    closed: bool,
    key: OnceLock<u64>,
}

/// Equal when they draw the same.
impl PartialEq for Mesh {
    fn eq(&self, other: &Mesh) -> bool {
        self.key() == other.key()
    }
}

impl Mesh {
    /// Whether it has colors of its own.
    pub(crate) fn colored(&self) -> bool {
        !self.colors.is_empty()
    }

    /// `triangles` of `points`, three of them each by their place in the list. Both sides are drawn, so the order
    /// round doesn't matter. A triangle that names a point there isn't is left out.
    pub fn new(points: Vec<Vec3>, triangles: Vec<[u32; 3]>) -> Mesh {
        let n = points.len();
        let there = |t: &[u32; 3]| {
            t.iter()
                .all(|&i| (i as usize) < n && points[i as usize].iter().all(|v| v.is_finite()))
        };
        let triangles = triangles.into_iter().filter(there).collect();
        Mesh {
            points,
            triangles,
            ..Mesh::default()
        }
    }

    /// Colors its points, one each and blended between them; points past the end of the list are white.
    pub fn colors(self, colors: Vec<Color>) -> Mesh {
        Mesh {
            colors,
            key: OnceLock::new(),
            ..self
        }
    }

    /// Lights it: the way it faces at each of its points. Points past the end of the list aren't lit.
    pub fn normals(self, normals: Vec<Vec3>) -> Mesh {
        Mesh {
            normals,
            key: OnceLock::new(),
            ..self
        }
    }

    /// Lights it with no highlight, as earth, cloth and plaster are: where its normals have it lit, it's only lighter
    /// or darker.
    pub fn matte(self) -> Mesh {
        Mesh {
            matte: true,
            key: OnceLock::new(),
            ..self
        }
    }

    /// Has an inside: it's wound counterclockwise seen from outside, with no way in.
    pub(super) fn closed(self) -> Mesh {
        Mesh {
            closed: true,
            key: OnceLock::new(),
            ..self
        }
    }

    pub(crate) fn is_matte(&self) -> bool {
        self.matte
    }

    /// Its points through `p` and its normals through `n`.
    pub(crate) fn placed(&self, p: impl Fn(Vec3) -> Vec3, n: impl Fn(Vec3) -> Vec3) -> Mesh {
        Mesh {
            points: self.points.iter().map(|&v| p(v)).collect(),
            triangles: self.triangles.clone(),
            colors: self.colors.clone(),
            normals: self.normals.iter().map(|&v| n(v)).collect(),
            matte: self.matte,
            closed: self.closed,
            key: OnceLock::new(),
        }
    }

    pub fn points(&self) -> &[Vec3] {
        &self.points
    }

    pub fn triangles(&self) -> &[[u32; 3]] {
        &self.triangles
    }

    /// Whether none of its points' colors lets anything through.
    pub(crate) fn opaque(&self) -> bool {
        self.colors.iter().all(|c| c.a >= 1.0)
    }

    /// Point `i`'s color under `tint`.
    pub(crate) fn color(&self, i: usize, tint: Color) -> Color {
        let c = self.colors.get(i).copied().unwrap_or(Color::WHITE);
        Color::rgba(c.r * tint.r, c.g * tint.g, c.b * tint.b, c.a * tint.a)
    }

    /// Point `i`'s unit normal, or none where it isn't lit.
    pub(crate) fn normal(&self, i: usize) -> Option<Vec3> {
        self.normals.get(i).copied().and_then(unit)
    }

    /// A hash of what it holds.
    pub(crate) fn key(&self) -> u64 {
        *self.key.get_or_init(|| {
            let mut h = std::hash::DefaultHasher::new();
            h.write_u8(u8::from(self.matte) | u8::from(self.closed) << 1);
            let mut f = |v: f32| h.write_u32(v.to_bits());
            self.points.iter().flatten().for_each(|&v| f(v));
            f(self.colors.len() as f32);
            self.colors
                .iter()
                .for_each(|c| [c.r, c.g, c.b, c.a].into_iter().for_each(&mut f));
            self.normals.iter().flatten().for_each(|&v| f(v));
            self.triangles.iter().flatten().for_each(|&i| h.write_u32(i));
            h.finish()
        })
    }
}

/// The words of a mesh's vertex: its point (three floats), its color (RGBA8, red in the low byte, straight alpha), and
/// its normal and its light's direction (each three signed bytes from -1 to 1), both zero where it isn't lit. The
/// normal's fourth byte is 1 (as a signed byte's share, 127) where the mesh has an inside, and the light's where it's matte.
pub const MESH_WORDS: usize = 6;

/// Triangles as a renderer takes them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MeshPiece {
    pub verts: Vec<[u32; MESH_WORDS]>,
    pub index: Vec<u32>,
}

/// Direction `v` in three signed bytes, x in the low one.
fn pack_dir(v: Vec3) -> u32 {
    let q = |v: f32| u32::from(((v.clamp(-1.0, 1.0) * 127.0).round() as i8) as u8);
    q(v[0]) | q(v[1]) << 8 | q(v[2]) << 16
}

/// What's in a matte vertex's light besides its direction.
const MATTE: u32 = 127 << 24;

/// What's in a closed mesh's normals besides their direction.
const CLOSED: u32 = 127 << 24;

/// Whether a vertex whose normal is `w` is a mesh's that has an inside.
pub(crate) fn is_closed(w: u32) -> bool {
    w & CLOSED != 0
}

/// Whether a vertex whose light is `w` has no highlight.
pub(crate) fn is_matte(w: u32) -> bool {
    w & MATTE != 0
}

/// What [`pack_dir`] packed.
pub(crate) fn unpack_dir(w: u32) -> Vec3 {
    [0, 8, 16].map(|s| f32::from((w >> s) as u8 as i8) / 127.0)
}

impl MeshPiece {
    /// `mesh` tinted `tint`, lit from `light` where it has normals.
    pub fn new(mesh: &Mesh, tint: Color, light: Vec3) -> MeshPiece {
        let l = pack_dir(unit(light).unwrap_or([0.0, 1.0, 0.0])) | if mesh.matte { MATTE } else { 0 };
        let closed = if mesh.closed { CLOSED } else { 0 };
        let verts = (mesh.points.iter().enumerate())
            .map(|(i, p)| {
                let (n, l) = mesh.normal(i).map_or((0, 0), |n| (pack_dir(n), l));
                [
                    p[0].to_bits(),
                    p[1].to_bits(),
                    p[2].to_bits(),
                    pack(mesh.color(i, tint)),
                    n | closed,
                    l,
                ]
            })
            .collect();
        MeshPiece {
            verts,
            index: mesh.triangles.iter().flatten().copied().collect(),
        }
    }
}

/// Turn `p` then turn `q`, as unit quaternions (x, y, z then w).
pub(crate) fn turned(q: [f32; 4], p: [f32; 4]) -> [f32; 4] {
    [
        q[3] * p[0] + q[0] * p[3] + q[1] * p[2] - q[2] * p[1],
        q[3] * p[1] - q[0] * p[2] + q[1] * p[3] + q[2] * p[0],
        q[3] * p[2] + q[0] * p[1] - q[1] * p[0] + q[2] * p[3],
        q[3] * p[3] - q[0] * p[0] - q[1] * p[1] - q[2] * p[2],
    ]
}

/// The turn by `deg` degrees round `axis`, counterclockwise looking down it toward the origin, as a unit quaternion:
/// `None` when the axis isn't a direction.
pub(crate) fn turn_round(axis: Vec3, deg: f32) -> Option<[f32; 4]> {
    let axis = unit(axis).filter(|_| deg.is_finite())?;
    let (s, c) = (deg.to_radians() / 2.0).sin_cos();
    Some([axis[0] * s, axis[1] * s, axis[2] * s, c])
}

/// Direction `v` turned by unit quaternion `q`.
pub(crate) fn spun(q: [f32; 4], v: Vec3) -> Vec3 {
    let a = [q[0], q[1], q[2]];
    let t = add(cross(a, v), scale(v, q[3]));
    add(v, scale(cross(a, t), 2.0))
}

/// Where a model is drawn: its points stretched along each axis from its own origin, turned, then moved; and how
/// opaque.
///
/// Its light turns round it as it turns, but stretching leaves its faces lit as they were recorded, so buildings
/// rising out of a flat map keep their shades. Lengths in scene units stretch with it, but for lines' widths.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placement {
    pub at: Vec3,
    /// How its points are turned and stretched, by rows.
    grid: [Vec3; 3],
    /// How it's turned, a unit quaternion: what its faces' normals turn by.
    turn: [f32; 4],
    /// From 0, nothing drawn, to 1. A faded model's solids still hide each other.
    pub opacity: f32,
}

impl Default for Placement {
    fn default() -> Placement {
        Placement::HERE
    }
}

impl Placement {
    /// A model as it was recorded.
    pub const HERE: Placement = Placement {
        at: [0.0; 3],
        grid: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        turn: [0.0, 0.0, 0.0, 1.0],
        opacity: 1.0,
    };

    /// Points turned and stretched by `grid` (rows) and moved to `at`, normals turned by `turn`.
    pub(crate) fn new(at: Vec3, grid: [Vec3; 3], turn: [f32; 4]) -> Placement {
        let mut p = Placement {
            at,
            grid,
            turn,
            opacity: 1.0,
        };
        // A model isn't mirrored: its faces would be inside out.
        if dot(grid[0], cross(grid[1], grid[2])) < 0.0 {
            p.grid = grid.map(|r| [-r[0], r[1], r[2]]);
        }
        p
    }

    /// Its origin at `at`.
    pub(crate) fn moved(self, at: Vec3) -> Placement {
        Placement { at, ..self }
    }

    /// Stretched by `by` along the model's own axes; by less than 0, never drawn.
    pub(crate) fn stretched(self, by: Vec3) -> Placement {
        let grid = if by.iter().all(|v| *v >= 0.0) && self.grid[0][0].is_finite() {
            self.grid.map(|r| [r[0] * by[0], r[1] * by[1], r[2] * by[2]])
        } else {
            [[f32::INFINITY; 3]; 3]
        };
        Placement { grid, ..self }
    }

    /// Turned a further `deg` degrees round `axis`, through its origin.
    pub(crate) fn turned(self, axis: Vec3, deg: f32) -> Placement {
        match turn_round(axis, deg) {
            Some(q) if self.grid[0][0].is_finite() => {
                let columns = [0, 1, 2].map(|k| spun(q, self.grid.map(|r| r[k])));
                Placement {
                    grid: [0, 1, 2].map(|i| columns.map(|c| c[i])),
                    turn: turned(q, self.turn),
                    ..self
                }
            }
            _ => self,
        }
    }

    /// Where the model's point `p` is in the scene.
    pub fn put(&self, p: Vec3) -> Vec3 {
        add(self.at, self.way(p))
    }

    /// Where the model's direction `v` points in the scene, as long as it's stretched.
    pub(crate) fn way(&self, v: Vec3) -> Vec3 {
        self.grid.map(|r| dot(r, v))
    }

    /// Unit normal `n` turned as the model is: what lights it.
    pub(crate) fn spin(&self, n: Vec3) -> Vec3 {
        if self.turn[3] == 1.0 { n } else { spun(self.turn, n) }
    }

    /// The scene's direction `v` in the model, but for how it's stretched.
    pub(crate) fn unspin(&self, v: Vec3) -> Vec3 {
        let [x, y, z, w] = self.turn;
        spun([-x, -y, -z, w], v)
    }

    /// Which way a face whose normal is `n` in the model faces, stretched and turned: longer or shorter than `n`, and
    /// nothing where it's flattened edge on.
    pub(crate) fn facing(&self, n: Vec3) -> Vec3 {
        let [a, b, c] = self.grid;
        [dot(cross(b, c), n), dot(cross(c, a), n), dot(cross(a, b), n)]
    }

    /// The most it stretches along any of the model's axes.
    pub fn grown(&self) -> f32 {
        let column = |k: usize| self.grid.iter().map(|r| r[k] * r[k]).sum::<f32>().sqrt();
        column(0).max(column(1)).max(column(2))
    }

    /// The model's point and direction that scene point `p` and direction `d` are: `None` where it's flattened.
    pub(crate) fn unplaced(&self, p: Vec3, d: Vec3) -> Option<[Vec3; 2]> {
        let [a, b, c] = self.grid;
        let det = dot(a, cross(b, c));
        // The inverse's columns.
        let inverse = [cross(b, c), cross(c, a), cross(a, b)].map(|v| scale(v, 1.0 / det));
        let of = |v: Vec3| {
            add(
                add(scale(inverse[0], v[0]), scale(inverse[1], v[1])),
                scale(inverse[2], v[2]),
            )
        };
        let out = [of(sub(p, self.at)), of(d)];
        out.iter().flatten().all(|v| v.is_finite()).then_some(out)
    }

    /// This one after `inner`: what places a model that a model placed by this one draws.
    pub fn then(&self, inner: &Placement) -> Placement {
        let columns = [0, 1, 2].map(|k| self.way(inner.grid.map(|r| r[k])));
        Placement {
            at: self.put(inner.at),
            grid: [0, 1, 2].map(|i| columns.map(|c| c[i])),
            turn: turned(self.turn, inner.turn),
            opacity: self.opacity * inner.opacity,
        }
    }

    /// Whether it can be drawn: finite and not wholly faded.
    pub(crate) fn valid(&self) -> bool {
        self.at.iter().chain(self.grid.iter().flatten()).all(|v| v.is_finite()) && self.opacity > 0.0
    }

    /// The box round `bounds` as it's placed.
    pub fn bounds(&self, [lo, hi]: [Vec3; 2]) -> [Vec3; 2] {
        if lo[0] > hi[0] {
            return [lo, hi];
        }
        // Each axis by itself: where its least and its greatest end go.
        let mut out = [self.at; 2];
        for (i, r) in self.grid.iter().enumerate() {
            for k in 0..3 {
                let (a, b) = (r[k] * lo[k], r[k] * hi[k]);
                out[0][i] += a.min(b);
                out[1][i] += a.max(b);
            }
        }
        out
    }

    /// Its floats as the shaders take them: `at, opacity`, its grid's rows, the most it stretches after the first, and
    /// its turn.
    pub(crate) fn floats(&self) -> [f32; 20] {
        let ([x, y, z], [a, b, c], q) = (self.at, self.grid, self.turn);
        [
            x,
            y,
            z,
            self.opacity,
            a[0],
            a[1],
            a[2],
            self.grown(),
            b[0],
            b[1],
            b[2],
            0.0,
            c[0],
            c[1],
            c[2],
            0.0,
            q[0],
            q[1],
            q[2],
            q[3],
        ]
    }

    pub(crate) fn hash(&self, h: &mut impl Hasher) {
        for v in self.floats() {
            h.write_u32(v.to_bits());
        }
    }
}

/// Shapes recorded once, to draw in any view as one ([`super::Draw3d::model`]): a tile of a map, a building, a prop.
/// A copy is the same model, and costs nothing.
///
/// One drawn with a pick id ([`Draw3d::pick`]) is picked whole, wherever a shape of it is. Drawn without one, its shapes
/// are picked by the ids they were recorded with: the rooms of a house, the regions of a map.
///
/// ```
/// # extern crate ruin_paint as ruin;
/// use ruin::paint::view3d::{Camera, Color, Model3d, View3d};
///
/// let house = Model3d::record(|d| {
///     d.no_stroke().fill(Color::from_hex(0xc3c9cd)).block([0.0, 0.5, 0.0], [1.4, 1.0, 1.0]);
///     d.fill(Color::from_hex(0x8a949c)).block([0.0, 1.3, 0.0], [1.6, 0.6, 1.2]).taper(1.0);
/// });
/// let mut view = View3d::new(Camera::orbit([0.0; 3], 20.0, 40.0, 60.0));
/// view.record(|d| {
///     for x in 0..10 {
///         // The far ones half risen from the ground.
///         let rise = if x > 5 { 0.5 } else { 1.0 };
///         d.model(&house).at([x as f32 * 3.0, 0.0, 0.0]).stretch([1.0, rise, 1.0]);
///     }
/// });
/// ```
#[derive(Clone, Debug)]
pub struct Model3d(pub(crate) Arc<ModelPieces>);

/// Equal when they draw the same.
impl PartialEq for Model3d {
    fn eq(&self, other: &Model3d) -> bool {
        Arc::ptr_eq(&self.0, &other.0) || self.0.key == other.0.key
    }
}

impl Model3d {
    /// The model of what `f` draws, but for text, which draws nothing ([`Model3d::record_with`]).
    pub fn record(f: impl FnOnce(&mut Draw3d<'_>)) -> Model3d {
        Model3d::made(None, f)
    }

    /// The model of what `f` draws, its text set by `letters` (`Document::letters3d`).
    pub fn record_with(letters: Letters<'_>, f: impl FnOnce(&mut Draw3d<'_>)) -> Model3d {
        Model3d::made(Some(letters), f)
    }

    fn made(letters: Option<Letters<'_>>, f: impl FnOnce(&mut Draw3d<'_>)) -> Model3d {
        // Only its shapes are used: any camera does.
        let mut v = View3d::new(Camera::look_at([0.0, 0.0, 1.0], [0.0; 3]));
        v.add_with(letters, f);
        Model3d::from_shapes(v.shapes())
    }

    /// The model of `shapes`.
    pub fn from_shapes(shapes: &[Shape3d]) -> Model3d {
        Model3d(Arc::new(ModelPieces::new(shapes)))
    }

    /// The box round it, least and greatest corners: least above greatest for one that draws nothing. Lengths in
    /// pixels may reach past it.
    pub fn bounds(&self) -> [Vec3; 2] {
        self.0.bounds
    }

    /// Whether it draws nothing.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// How many bytes its geometry takes, on the CPU and again on a GPU that draws it.
    pub fn bytes(&self) -> usize {
        let p = &*self.0;
        size_of_val(&p.rounds[..])
            + size_of_val(&p.blocks[..])
            + size_of_val(&p.mesh.verts[..])
            + size_of_val(&p.mesh.index[..])
            + size_of_val(&p.flat.verts[..])
            + size_of_val(&p.flat.index[..])
            + p.models.iter().map(|m| Model3d(m.model.clone()).bytes()).sum::<usize>()
    }
}

/// A model's shapes' pieces ([`super::piece`]), each kind in one list.
#[derive(Debug, Default)]
pub struct ModelPieces {
    /// A hash of its shapes: what a renderer keeps its geometry by.
    pub key: u64,
    pub rounds: Vec<[f32; ROUND_FLOATS]>,
    pub blocks: Vec<[f32; BLOCK_FLOATS]>,
    pub mesh: MeshPiece,
    /// Its flat shapes, in recorded order.
    pub flat: Chunk,
    /// Whether any of them is drawn faded where solids hide it.
    pub hides: bool,
    /// The models it draws, over the rest of it.
    pub models: Vec<PlacedModel>,
    /// What of it is picked by itself, in recorded order.
    pub(crate) picks: Vec<Picked>,
    pub bounds: [Vec3; 2],
    /// How many pixels lengths in pixels reach past the box.
    pub px: f32,
    /// The biggest radius of its rounds in each unit: scene units, pixels and shares of the view's height.
    pub radii: [f32; 3],
}

/// A shape of a model that's picked by itself.
#[derive(Clone, Debug)]
pub(crate) struct Picked {
    /// Its pick id: `None` for a model without one, whose shapes are picked by theirs.
    pub id: Option<u64>,
    pub shape: Arc<Shaped>,
    /// Whether it's text, picked in the box round its letters.
    pub text: bool,
}

/// Equal when they draw the same.
impl PartialEq for ModelPieces {
    fn eq(&self, other: &ModelPieces) -> bool {
        self.key == other.key
    }
}

/// A model where a view (or another model) draws it.
#[derive(Clone, Debug, PartialEq)]
pub struct PlacedModel {
    pub model: Arc<ModelPieces>,
    pub place: Placement,
}

impl ModelPieces {
    fn new(shapes: &[Shape3d]) -> ModelPieces {
        let pieces = Pieces::new(shapes.iter(), None);
        let mut h = std::hash::DefaultHasher::new();
        let mut m = ModelPieces {
            bounds: pieces.bounds,
            px: pieces.px,
            ..ModelPieces::default()
        };
        for (s, shape) in pieces.list.iter().zip(shapes) {
            h.write_u64(s.hash);
            m.add(s);
            let within = matches!(&s.piece, Piece::Model(p) if !p.model.picks.is_empty());
            if shape.pick.is_some() || within {
                m.picks.push(Picked {
                    id: shape.pick,
                    shape: s.clone(),
                    text: matches!(shape.geometry, Geometry::Flat { .. }),
                });
            }
        }
        m.key = h.finish();
        m
    }

    fn add(&mut self, s: &Shaped) {
        match &s.piece {
            Piece::Round(r) => {
                let widest = &mut self.radii[(r[7] as usize).min(2)];
                *widest = widest.max(r[3]);
                self.rounds.push(*r);
            }
            Piece::Block(b) => self.blocks.push(*b),
            Piece::Mesh(t) => {
                let base = self.mesh.verts.len() as u32;
                self.mesh.verts.extend_from_slice(&t.verts);
                self.mesh.index.extend(t.index.iter().map(|i| base + i));
            }
            Piece::Model(p) => self.models.push(p.clone()),
            Piece::None => {}
        }
        if let Some(c) = &s.chunk {
            let base = self.flat.verts.len() as u32;
            self.flat.verts.extend_from_slice(&c.verts);
            self.flat.index.extend(c.index.iter().map(|i| base + i));
            self.hides |= s.hides;
        }
    }

    /// Whether it draws nothing.
    pub fn is_empty(&self) -> bool {
        self.rounds.is_empty()
            && self.blocks.is_empty()
            && self.mesh.index.is_empty()
            && self.flat.index.is_empty()
            && self.models.is_empty()
    }
}

impl PlacedModel {
    /// Adds its key to `keys`, and those of the models it draws.
    pub fn keys(&self, keys: &mut std::collections::HashSet<u64>) {
        if keys.insert(self.model.key) {
            self.model.models.iter().for_each(|m| m.keys(keys));
        }
    }
}

/// A model a view draws that its camera may see, placed in the scene.
#[derive(Clone, Debug)]
pub struct Sighted {
    /// Which of the models the view records it is, or is drawn by, counting from 0.
    pub nth: usize,
    pub model: Arc<ModelPieces>,
    pub place: Placement,
}

/// The models `pieces` draws that `frame` may see, in the order drawn, each one's own models after it.
pub fn sighted(pieces: &Pieces, frame: &Frame3d) -> Vec<Sighted> {
    fn within(nth: usize, p: &PlacedModel, outer: &Placement, frame: &Frame3d, out: &mut Vec<Sighted>) {
        let place = outer.then(&p.place);
        if !place.valid() || !frame.sees(place.bounds(p.model.bounds), p.model.px) {
            return;
        }
        out.push(Sighted {
            nth,
            model: p.model.clone(),
            place,
        });
        for m in &p.model.models {
            within(nth, m, &place, frame, out);
        }
    }
    let mut out = Vec::new();
    let models = pieces.list.iter().filter_map(|s| match &s.piece {
        Piece::Model(p) => Some(p),
        _ => None,
    });
    for (nth, p) in models.enumerate() {
        within(nth, p, &Placement::HERE, frame, &mut out);
    }
    out
}
