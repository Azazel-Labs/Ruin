//! 3D views drawn on the GPU: the image a view paints ([`Render3d`]) is an external texture that a backend draws
//! with [`VIEW3D_SHADER`], from geometry it keeps on the GPU, rather than uploading the pixels the CPU would draw
//! for it. A backend that doesn't draw 3D uploads the image's pixels instead.
//!
//! [`Passes3d`](super::Passes3d) keeps all of it and lists what to draw, so a backend only makes the GPU's calls.
//!
//! What the GPU keeps:
//!
//! - Shared unit meshes, the same for every view: a capsule at each of [`LODS`] (a sphere is a capsule whose ends
//!   meet) and a cube ([`unit_capsule`], [`unit_cube`]).
//! - For each view, a [`Scene3d`]: instance buffers a slot a shape, in the order the view draws its shapes (as a
//!   fresh view's are, so solids at the same depth draw alike however the view came to them), so an unchanged
//!   shape writes nothing and a changed one only its own slot ([`Slots::writes`]); and its flat shapes' chunks
//!   in a vertex and an index arena ([`FlatArena`]), each kept where it was put while its shape stays, so a
//!   changed shape writes only its own chunk and the draws are a few runs of indices. Its meshes are kept in an
//!   arena the same way.
//! - For each model any view draws ([`crate::view3d::Model3d`]), three buffers ([`ModelBuffers`]), found by the model's
//!   key: written once, whoever draws it and wherever it's placed.
//!
//! A frame of a view ([`Frame3dJob`]) is a uniform write and a draw a kind: into a color target with
//! [`Frame3dJob::samples`] samples a pixel and a `Depth32Float` depth target, cleared to transparent and to 0, then
//! resolved into the image's texture (RGBA8 unorm, premultiplied sRGB values, as an external texture is):
//!
//! 1. Blocks: the cube's indices, an instance a slot, from the block slots' buffer (vertex buffer 1); spheres and
//!    capsules: the capsule at [`Frame3dJob::lod`], an instance a slot, from the round slots' buffer; meshes
//!    (`vs_mesh`): [`Scene3d::mesh_draws`] of the mesh arena.
//! 2. The same of each of [`Frame3dJob::models`], with its own uniforms: first those that aren't faded, then those
//!    that are, blended over (premultiplied) and writing depth too. A faded one is drawn twice, so that only its near
//!    side shows: clear and a hair farther than it is, for its depth, then in its colors.
//! 3. Lines hidden by solids, faded and dashed, unbroken inside a solid (`vs_hidden`): [`Scene3d::hidden_draws`] of the flat arena, depth compared
//!    `Less`, not written, blended over; and the models' that have any.
//! 4. Flat shapes (`vs_flat`): [`Scene3d::flat_draws`], in recorded order, compared `Greater`, not written,
//!    blended over, each model's in its place among them ([`steps`]).
//!
//! Depth is reversed (1 at the near plane, toward 0 far away), compared `Greater` and written by solids; back
//! faces of capsules are culled, blocks' by the shader (their axes may turn them inside out). Flat vertices are
//! [`FLAT_STRIDE`] bytes: nine `Float32x4` attributes at locations 0 to 8 and a `Uint32x4` at 9, entry points
//! `vs_flat`, `vs_hidden` and `fs_flat`. Mesh vertices are [`MESH_STRIDE`] bytes: a `Float32x3`, a `Unorm8x4` and
//! two `Snorm8x4` at locations 0 to 3, drawn from both sides.

use ruin_css::sort::{Sort as _, Starts as _};
use std::collections::{HashMap, HashSet};
use std::ops::Range;
use std::sync::Arc;

use super::SceneDepth;
use crate::image::Image;
use crate::paint::view3d::flat::FLAT_WORDS;
use crate::paint::view3d::model::{MESH_WORDS, MeshPiece, ModelPieces, sighted};
use crate::paint::view3d::piece::{BLOCK_FLOATS, Piece, Pieces, ROUND_FLOATS, capsule_mesh, cube_mesh};
use crate::paint::view3d::render3d::{Frame3d, Render3d, UNIFORM_FLOATS};

/// The shader that draws 3D views: entry points `vs_round`, `vs_block`, `vs_mesh` and `fs_lit`, its uniforms at group 0
/// binding 0.
pub const VIEW3D_SHADER: &str = include_str!("view3d.wgsl");

/// The bytes of [`VIEW3D_SHADER`]'s uniforms: [`Frame3d::uniforms`] as floats.
pub const VIEW3D_UNIFORMS_SIZE: u64 = (UNIFORM_FLOATS * 4) as u64;

/// [`VIEW3D_SHADER`] for a view laid over a game's scene, with two more entry points, `fs_lit_in_scene` and
/// `fs_flat_in_scene`: used in place of `fs_lit` and `fs_flat`, they fade what the scene's own depth hides. At group 1
/// they read [`SceneDepth::view3d_uniforms`] (binding 0) and the depth: a `texture_depth_2d` (1) and a
/// `texture_depth_multisampled_2d` (2), of which the one not used may be of one texel.
pub const VIEW3D_SCENE_SHADER: &str = concat!(include_str!("view3d.wgsl"), "\n", include_str!("view3d_scene.wgsl"));

/// The floats of [`SceneDepth::view3d_uniforms`].
pub const VIEW3D_SCENE_FLOATS: usize = 8;

impl SceneDepth {
    /// What [`VIEW3D_SCENE_SHADER`] reads at group 1 binding 0 to have a 3D view over the scene this is the depth of, with
    /// `samples` samples a pixel: [`SceneDepth::view`] is the view's content box in it, and `hidden` how much still shows
    /// of what the scene hides, from 0 to 1.
    pub fn view3d_uniforms(&self, samples: u32, hidden: f32) -> [f32; VIEW3D_SCENE_FLOATS] {
        let ([x, y, w, h], [a, b]) = (self.view, self.decode);
        [x, y, w, h, a, b, hidden.clamp(0.0, 1.0), samples as f32]
    }
}

/// The bytes of a round's instance: four `Float32x4` attributes at locations 1 to 4.
pub const ROUND_STRIDE: u64 = (ROUND_FLOATS * 4) as u64;

/// The bytes of a block's instance: six `Float32x4` attributes at locations 2 to 7.
pub const BLOCK_STRIDE: u64 = (BLOCK_FLOATS * 4) as u64;

/// The bytes of a capsule's vertex (a `Float32x4` at location 0) and a cube's (two `Float32x3` at 0 and 1).
pub const CAPSULE_VERTEX_STRIDE: u64 = 16;
pub const CUBE_VERTEX_STRIDE: u64 = 24;

/// The bytes of a flat vertex ([`FLAT_WORDS`] words).
pub const FLAT_STRIDE: u64 = (FLAT_WORDS * 4) as u64;

/// The bytes of a mesh's vertex ([`MESH_WORDS`] words).
pub const MESH_STRIDE: u64 = (MESH_WORDS * 4) as u64;

/// The capsules' levels of detail: points round each.
pub const LODS: [u32; 5] = [8, 16, 32, 64, 128];

/// The unit capsule at level of detail `lod` of [`LODS`]: its vertices ([`CAPSULE_VERTEX_STRIDE`] bytes each) and indices.
pub fn unit_capsule(lod: usize) -> (Vec<[f32; 4]>, Vec<u32>) {
    let n = LODS[lod.min(LODS.len() - 1)];
    capsule_mesh(n, n / 4)
}

/// The unit cube: its vertices ([`CUBE_VERTEX_STRIDE`] bytes each) and indices.
pub fn unit_cube() -> (Vec<[f32; 6]>, Vec<u32>) {
    cube_mesh()
}

/// The shared unit meshes, uploaded once per device.
pub struct UnitMeshes {
    /// [`unit_capsule`] at each of [`LODS`].
    pub capsules: Vec<(Vec<[f32; 4]>, Vec<u32>)>,
    /// [`unit_cube`].
    pub cube: (Vec<[f32; 6]>, Vec<u32>),
}

/// The shared unit meshes, all at once.
pub fn unit_meshes() -> UnitMeshes {
    UnitMeshes {
        capsules: (0..LODS.len()).map(unit_capsule).collect(),
        cube: unit_cube(),
    }
}

/// What a 3D view's image draws, for an image a view painted.
pub fn render3d_of(image: &Image) -> Option<&Render3d> {
    Render3d::of(image)
}

/// Instance records, a slot a shape in the order the view draws its shapes: a fresh view's order, so solids that
/// meet at the same depth draw alike however the view came to its shapes (the first drawn shows).
#[derive(Debug)]
pub struct Slots<const N: usize> {
    /// The records, a slot each.
    pub data: Vec<[f32; N]>,
    /// The hash of the shape in each slot.
    hashes: Vec<u64>,
    dirty: Vec<u32>,
}

impl<const N: usize> Default for Slots<N> {
    fn default() -> Self {
        Slots {
            data: Vec::new(),
            hashes: Vec::new(),
            dirty: Vec::new(),
        }
    }
}

impl<const N: usize> Slots<N> {
    /// Holds `want` (hashes and records, a shape each, in drawing order): a slot whose shape hashes as it did
    /// keeps its record, the others are written, and the slots past the last shape are let go of.
    fn sync<'a>(&mut self, want: impl Iterator<Item = (u64, &'a [f32; N])>) {
        let mut n = 0;
        for (s, (h, record)) in want.enumerate() {
            n = s + 1;
            match self.hashes.get_mut(s) {
                Some(held) if *held == h => continue,
                Some(held) => {
                    *held = h;
                    self.data[s] = *record;
                }
                None => {
                    self.hashes.push(h);
                    self.data.push(*record);
                }
            }
            self.dirty.push(s as u32);
        }
        self.hashes.truncate(n);
        self.data.truncate(n);
        self.dirty.retain(|&s| (s as usize) < n);
    }

    /// The slots written since last asked, as runs: what a backend copies to its buffer.
    pub fn writes(&mut self) -> Vec<Range<u32>> {
        self.dirty.sort_unstable();
        self.dirty.dedup();
        let mut runs: Vec<Range<u32>> = Vec::new();
        for &s in &self.dirty {
            match runs.last_mut() {
                Some(r) if r.end == s => r.end += 1,
                _ => runs.push(s..s + 1),
            }
        }
        self.dirty.clear();
        runs
    }

    /// How many slots there are: the instances drawn.
    pub fn len(&self) -> u32 {
        self.data.len() as u32
    }

    /// Whether there are no slots.
    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }
}

/// Where a chunk is in a [`FlatArena`]: its vertices and its indices.
#[derive(Clone, Debug)]
struct Placed {
    verts: Range<u32>,
    index: Range<u32>,
    /// Whether it's wanted, while [`Arena3d::sync`] finds those that aren't.
    wanted: bool,
}

/// A view's flat shapes' chunks, or its meshes, in two arenas, vertices of `N` words and indices, the indices naming
/// vertices where they are in the arena. A chunk is put once and kept in place while a shape with its hash stays (shapes the same share
/// one); a gone shape's room is freed and taken by the next that fits.
#[derive(Debug)]
pub struct Arena3d<const N: usize> {
    /// Every vertex, those in freed room too.
    pub verts: Vec<[u32; N]>,
    pub index: Vec<u32>,
    by_hash: HashMap<u64, Placed>,
    free_verts: Vec<Range<u32>>,
    free_index: Vec<Range<u32>>,
    dirty_verts: Vec<Range<u32>>,
    dirty_index: Vec<Range<u32>>,
    /// Packed afresh since last asked: everything is to be written.
    repacked: bool,
}

/// Flat shapes' chunks.
pub type FlatArena = Arena3d<FLAT_WORDS>;
/// Meshes.
pub type MeshArena = Arena3d<MESH_WORDS>;

impl<const N: usize> Default for Arena3d<N> {
    fn default() -> Self {
        Arena3d {
            verts: Vec::new(),
            index: Vec::new(),
            by_hash: HashMap::new(),
            free_verts: Vec::new(),
            free_index: Vec::new(),
            dirty_verts: Vec::new(),
            dirty_index: Vec::new(),
            repacked: false,
        }
    }
}

/// `n` from the first of `free` with room, or the end of `data`, which grows.
fn take<T: Copy>(free: &mut Vec<Range<u32>>, data: &mut Vec<T>, n: u32, zero: T) -> Range<u32> {
    if let Some(k) = free.iter().position(|r| r.len() as u32 >= n) {
        let r = free[k].clone();
        if r.len() as u32 == n {
            free.remove(k);
        } else {
            free[k].start += n;
        }
        return r.start..r.start + n;
    }
    let start = data.len() as u32;
    data.resize(data.len() + n as usize, zero);
    start..start + n
}

/// Merges touching ranges of `free`, after sorting it.
fn coalesce(free: &mut Vec<Range<u32>>) {
    free.order_by_start();
    free.dedup_by(|r, last| {
        let touch = last.end == r.start;
        if touch {
            last.end = r.end;
        }
        touch
    });
}

/// `ranges` sorted and merged where they touch or overlap.
fn runs(ranges: &mut Vec<Range<u32>>) -> Vec<Range<u32>> {
    if !ranges.is_sorted_by_key(|r| r.start) {
        ranges.order_by_start();
    }
    ranges.dedup_by(|r, last| {
        let touch = last.end >= r.start;
        if touch {
            last.end = last.end.max(r.end);
        }
        touch
    });
    std::mem::take(ranges)
}

/// A shape's or a chunk's hash, its vertices and its indices.
type Wanted<'a, const N: usize> = (u64, &'a [[u32; N]], &'a [u32]);

impl<const N: usize> Arena3d<N> {
    /// Holds `want`: chunks whose shapes are gone are freed, then each new one put. When more than half the room is free it's all packed again.
    fn sync<'a>(&mut self, want: impl Iterator<Item = Wanted<'a, N>> + Clone) {
        for (h, ..) in want.clone() {
            if let Some(p) = self.by_hash.get_mut(&h) {
                p.wanted = true;
            }
        }
        let mut freed = false;
        self.by_hash.retain(|_, p| {
            let kept = std::mem::take(&mut p.wanted);
            if !kept {
                self.free_verts.push(p.verts.clone());
                self.free_index.push(p.index.clone());
                freed = true;
            }
            kept
        });
        if freed {
            coalesce(&mut self.free_verts);
            coalesce(&mut self.free_index);
        }
        let free: u32 = self.free_verts.iter().map(|r| r.len() as u32).sum();
        if free > 0 && free as usize * 2 > self.verts.len() {
            self.repack();
        }
        for (h, chunk_verts, chunk_index) in want {
            if self.by_hash.contains_key(&h) {
                continue;
            }
            let verts = take(&mut self.free_verts, &mut self.verts, chunk_verts.len() as u32, [0; N]);
            let index = take(&mut self.free_index, &mut self.index, chunk_index.len() as u32, 0);
            self.verts[verts.start as usize..verts.end as usize].copy_from_slice(chunk_verts);
            for (d, &i) in self.index[index.start as usize..index.end as usize]
                .iter_mut()
                .zip(chunk_index)
            {
                *d = verts.start + i;
            }
            self.dirty_verts.push(verts.clone());
            self.dirty_index.push(index.clone());
            let placed = Placed {
                verts,
                index,
                wanted: false,
            };
            self.by_hash.insert(h, placed);
        }
    }

    /// Packs every chunk kept to the arenas' starts, in the order they were put.
    fn repack(&mut self) {
        let mut placed: Vec<(u64, Placed)> = self.by_hash.drain().collect();
        placed.order_by_key(|(_, p)| p.verts.start);
        let (mut verts, mut index) = (Vec::new(), Vec::new());
        for (h, p) in placed {
            let v0 = verts.len() as u32;
            let i0 = index.len() as u32;
            verts.extend_from_slice(&self.verts[p.verts.start as usize..p.verts.end as usize]);
            index.extend(
                self.index[p.index.start as usize..p.index.end as usize]
                    .iter()
                    .map(|&i| i - p.verts.start + v0),
            );
            let placed = Placed {
                verts: v0..verts.len() as u32,
                index: i0..index.len() as u32,
                wanted: false,
            };
            self.by_hash.insert(h, placed);
        }
        self.verts = verts;
        self.index = index;
        self.free_verts.clear();
        self.free_index.clear();
        self.dirty_verts.clear();
        self.dirty_index.clear();
        self.repacked = true;
    }

    /// The indices of the chunk kept for hash `h`.
    fn indices(&self, h: u64) -> Option<Range<u32>> {
        self.by_hash.get(&h).map(|p| p.index.clone())
    }

    /// What was written since last asked, as runs of vertices and of indices; `None` when everything was
    /// packed afresh and is to be written whole.
    pub fn writes(&mut self) -> Option<Writes> {
        if std::mem::take(&mut self.repacked) {
            self.dirty_verts.clear();
            self.dirty_index.clear();
            return None;
        }
        Some((runs(&mut self.dirty_verts), runs(&mut self.dirty_index)))
    }

    /// How many chunks are kept.
    pub fn chunks(&self) -> usize {
        self.by_hash.len()
    }
}

/// Runs of vertices and of indices written: see [`Arena3d::writes`].
pub type Writes = (Vec<Range<u32>>, Vec<Range<u32>>);

/// Appends index range `r` to `draws`, merged with the last when it follows on.
fn push_draw(draws: &mut Vec<Range<u32>>, r: Range<u32>) {
    match draws.last_mut() {
        Some(l) if l.end == r.start => l.end = r.end,
        _ => draws.push(r),
    }
}

/// The geometry a backend keeps for a 3D view.
#[derive(Debug, Default)]
pub struct Scene3d {
    pub rounds: Slots<ROUND_FLOATS>,
    pub blocks: Slots<BLOCK_FLOATS>,
    pub flats: FlatArena,
    /// The runs of the flat arena's indices drawn, in recorded order.
    pub flat_draws: Vec<Range<u32>>,
    /// Those of chunks with lines faded where solids hide them.
    pub hidden_draws: Vec<Range<u32>>,
    pub meshes: MeshArena,
    /// The runs of the mesh arena's indices drawn.
    pub mesh_draws: Vec<Range<u32>>,
    /// For each model the view records, in order, how many of [`Scene3d::flat_draws`] are drawn before its own flat
    /// shapes.
    pub models: Vec<usize>,
    /// The keys of the models the view draws, those drawn by models too.
    pub model_keys: HashSet<u64>,
    /// The pieces last held, so a camera move finds nothing to do.
    held: Option<Arc<Pieces>>,
}

impl Scene3d {
    /// Holds `pieces`: slots change only for shapes added, changed or gone. Returns whether any did.
    pub fn sync(&mut self, pieces: &Arc<Pieces>) -> bool {
        if self.held.as_ref().is_some_and(|h| Arc::ptr_eq(h, pieces)) {
            return false;
        }
        let shapes = pieces.list.iter();
        self.rounds.sync(shapes.clone().filter_map(|s| match &s.piece {
            Piece::Round(r) => Some((s.hash, r)),
            _ => None,
        }));
        self.blocks.sync(shapes.clone().filter_map(|s| match &s.piece {
            Piece::Block(b) => Some((s.hash, b)),
            _ => None,
        }));
        self.flats.sync(shapes.clone().filter_map(|s| {
            let c = s.chunk.as_ref()?;
            Some((s.hash, &c.verts[..], &c.index[..]))
        }));
        self.meshes.sync(shapes.filter_map(|s| match &s.piece {
            Piece::Mesh(m) => Some((s.hash, &m.verts[..], &m.index[..])),
            _ => None,
        }));
        self.flat_draws.clear();
        self.hidden_draws.clear();
        self.mesh_draws.clear();
        self.models.clear();
        self.model_keys.clear();
        // Which of the draws come after the last model: those before it stay as they are.
        let mut after = 0;
        for s in &pieces.list {
            match &s.piece {
                Piece::Mesh(_) => {
                    if let Some(r) = self.meshes.indices(s.hash) {
                        push_draw(&mut self.mesh_draws, r);
                    }
                }
                Piece::Model(m) => {
                    m.keys(&mut self.model_keys);
                    after = self.flat_draws.len();
                    self.models.push(after);
                }
                _ => {}
            }
            let Some(r) = s.chunk.as_ref().and_then(|_| self.flats.indices(s.hash)) else {
                continue;
            };
            if s.hides {
                push_draw(&mut self.hidden_draws, r.clone());
            }
            if self.flat_draws.len() == after {
                self.flat_draws.push(r);
            } else {
                push_draw(&mut self.flat_draws, r);
            }
        }
        self.held = Some(pieces.clone());
        true
    }
}

/// What drawing a frame of a 3D view into its image's texture takes.
#[derive(Clone, Debug, PartialEq)]
pub struct Frame3dJob {
    /// The texture's size, the image's.
    pub size: (u32, u32),
    /// Samples a pixel asked for: 1, 2, 4 or 8. A backend holds it to what its device supports.
    pub samples: u32,
    /// The uniforms: [`VIEW3D_UNIFORMS_SIZE`] bytes as floats.
    pub uniforms: [f32; UNIFORM_FLOATS],
    /// Which of [`LODS`] spheres and capsules are drawn at.
    pub lod: usize,
    /// The models its camera may see, in the order drawn.
    pub models: Vec<ModelJob>,
}

/// A model a frame draws.
#[derive(Clone, Debug, PartialEq)]
pub struct ModelJob {
    pub model: Arc<ModelPieces>,
    /// Which of the view's models it is, or is drawn by: its place in [`Scene3d::models`].
    pub nth: usize,
    /// The frame's uniforms, with where the model is placed.
    pub uniforms: [f32; UNIFORM_FLOATS],
    /// Which of [`LODS`] its spheres and capsules are drawn at.
    pub lod: usize,
    /// Whether it's drawn over what's behind it rather than in place of it.
    pub faded: bool,
}

/// What of a view's flat shapes is drawn next: see [`steps`].
#[derive(Clone, Debug, PartialEq)]
pub enum FlatStep {
    /// Some of [`Scene3d::flat_draws`].
    Own(Range<usize>),
    /// The flat shapes of one of [`Frame3dJob::models`].
    Model(usize),
}

/// A view's own flat shapes and its models', in the order it records them.
pub fn steps(scene: &Scene3d, job: &Frame3dJob) -> Vec<FlatStep> {
    let mut out = Vec::new();
    let mut own = 0;
    for (k, m) in job.models.iter().enumerate() {
        let before = scene.models.get(m.nth).copied().unwrap_or(own);
        if before > own {
            out.push(FlatStep::Own(own..before));
            own = before;
        }
        if !m.model.flat.index.is_empty() {
            out.push(FlatStep::Model(k));
        }
    }
    if own < scene.flat_draws.len() {
        out.push(FlatStep::Own(own..scene.flat_draws.len()));
    }
    out
}

/// A model's geometry as a backend keeps it: a buffer of vertices and instances and one of indices.
#[derive(Clone, Debug, Default)]
pub struct ModelBuffers {
    pub verts: Vec<u32>,
    /// Its flat shapes' vertices, apart from the rest: Godot's backend reads them as storage, and Godot has a buffer be
    /// one thing at a time.
    pub flats: Vec<u32>,
    pub index: Vec<u32>,
    /// The bytes of `verts` its instances of the capsule and the cube, and its meshes' vertices take.
    pub rounds: Range<u64>,
    pub blocks: Range<u64>,
    pub mesh: Range<u64>,
    /// The indices its meshes and its flat shapes take, each counting from its own first vertex.
    pub mesh_index: Range<u32>,
    pub flat_index: Range<u32>,
}

impl ModelBuffers {
    pub fn new(m: &ModelPieces) -> ModelBuffers {
        let mut b = ModelBuffers::default();
        let mut put = |words: &mut dyn Iterator<Item = u32>| {
            let from = b.verts.len() as u64 * 4;
            b.verts.extend(words);
            from..b.verts.len() as u64 * 4
        };
        b.rounds = put(&mut m.rounds.iter().flatten().map(|v| v.to_bits()));
        b.blocks = put(&mut m.blocks.iter().flatten().map(|v| v.to_bits()));
        b.mesh = put(&mut m.mesh.verts.iter().flatten().copied());
        b.flats = m.flat.verts.iter().flatten().copied().collect();
        b.index = [&m.mesh.index[..], &m.flat.index[..]].concat();
        let n = m.mesh.index.len() as u32;
        b.mesh_index = 0..n;
        b.flat_index = n..b.index.len() as u32;
        b
    }
}

/// What drawing a frame of `r` takes. `None` when its camera can't draw.
pub fn frame3d_job(r: &Render3d) -> Option<Frame3dJob> {
    let frame = r.frame()?;
    Some(Frame3dJob {
        size: frame.size,
        samples: u32::from(r.samples.clamp(1, 8)),
        uniforms: frame.uniforms(),
        lod: lod(r, &frame),
        models: sighted(&r.pieces, &frame)
            .into_iter()
            .map(|m| {
                let placed = frame.placed(m.place);
                ModelJob {
                    nth: m.nth,
                    uniforms: placed.uniforms(),
                    lod: model_lod(&m.model, &placed),
                    faded: m.place.opacity < 1.0,
                    model: m.model,
                }
            })
            .collect(),
    })
}

/// The coarsest of [`LODS`] whose sides' middles are within a quarter pixel of the biggest round on screen.
fn lod(r: &Render3d, f: &Frame3d) -> usize {
    let mut px = 0f32;
    for s in &r.pieces.list {
        let Piece::Round(i) = &s.piece else { continue };
        let (za, zb) = (f.view([i[0], i[1], i[2]])[2], f.view([i[4], i[5], i[6]])[2]);
        let z = za.min(zb);
        if z <= f.near {
            continue;
        }
        let radius = f.units(i[3], i[7], (za + zb) / 2.0);
        px = px.max(radius * f.px_per_unit(z));
    }
    lod_of(px)
}

/// [`lod`] for a model, from the biggest radius in it and the nearest corner of the box round it.
fn model_lod(m: &ModelPieces, f: &Frame3d) -> usize {
    if m.rounds.is_empty() {
        return 0;
    }
    let [lo, hi] = f.place.bounds(m.bounds);
    let z = (0..8)
        .map(|c| f.view([0, 1, 2].map(|k| if c >> k & 1 == 0 { lo[k] } else { hi[k] }))[2])
        .fold(f32::INFINITY, f32::min)
        .max(f.near);
    let radius = |k: usize| f.units(m.radii[k], k as f32, z);
    lod_of((radius(0) * f.place.grown()).max(radius(1)).max(radius(2)) * f.px_per_unit(z))
}

/// The coarsest of [`LODS`] whose sides' middles are within a quarter pixel of a round `px` pixels in radius.
fn lod_of(px: f32) -> usize {
    let around = std::f32::consts::PI * (2.0 * px).sqrt();
    LODS.iter().position(|&n| n as f32 >= around).unwrap_or(LODS.len() - 1)
}

/// The sample counts every device supports for a 3D view's targets, 1 and 4, a bit each as
/// [`supported_samples`] takes them.
pub const BASE_SAMPLES: u32 = 1 << 1 | 1 << 4;

/// `asked` samples held to those in `supported` (a bit for each count: 1 << n for n samples): the most it
/// supports at or below what's asked, else 1.
pub fn supported_samples(asked: u32, supported: u32) -> u32 {
    [8, 4, 2, 1]
        .into_iter()
        .find(|&n| n <= asked && supported & (1 << n) != 0)
        .unwrap_or(1)
}

/// The triangles a frame of `r` draws, its models in sight with it: twelve a block, the capsule at `job`'s level of detail a sphere or
/// capsule, and its chunk's for a flat shape (hidden lines not counted twice).
pub fn triangles(r: &Render3d, job: &Frame3dJob) -> u64 {
    let per_round = |lod: usize| {
        let n = u64::from(LODS[lod.min(LODS.len() - 1)]);
        // Rows of quads round, the equator twice: (n / 4) * 2 + 1 of them.
        n * (n / 2 + 1) * 2
    };
    let of = |m: &MeshPiece| m.index.len() as u64 / 3;
    let models = job.models.iter().map(|m| {
        let p = &m.model;
        let solids = p.rounds.len() as u64 * per_round(m.lod) + p.blocks.len() as u64 * 12 + of(&p.mesh);
        // A faded one's are drawn for their depth, then in their colors.
        solids * if m.faded { 2 } else { 1 } + p.flat.index.len() as u64 / 3
    });
    r.pieces
        .list
        .iter()
        .map(|s| {
            let flat = s.chunk.as_ref().map_or(0, |c| c.index.len() as u64 / 3);
            flat + match s.piece {
                Piece::Round(_) => per_round(job.lod),
                Piece::Block(_) => 12,
                Piece::Mesh(ref m) => of(m),
                Piece::Model(_) | Piece::None => 0,
            }
        })
        .chain(models)
        .sum()
}
