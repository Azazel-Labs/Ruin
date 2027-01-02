//! The passes that draw 3D views on a GPU, for a backend to replay: [`Passes3d`] keeps every view's geometry in step
//! with what the page draws, and says which buffers to make, what to copy into them and what to draw with them. Calls
//! to a GPU's API are all that's left to a backend.
//!
//! After [`RenderCore::prepare`], and before [`RenderCore::clear_writes`]:
//!
//! 1. [`Passes3d::update`] with the core.
//! 2. Let go of [`Passes3d::drops`], once the frames that drew with them are done.
//! 3. Copy [`Passes3d::writes`] into their buffers, making each the first time it's named.
//! 4. Put [`Passes3d::uniforms`] where the shader reads them.
//! 5. Draw each of [`Passes3d::passes`] into its texture, the one of the [`TextureWrite`] with its id, whose pixels
//!    aren't needed: into a color target of the pass' samples and a depth target, its [`Call3d`]s in order, resolved
//!    into the texture (RGBA8 unorm, premultiplied sRGB values). The targets are cleared, the color to transparent and
//!    the depth to 0.
//! 6. [`Passes3d::clear`].
//!
//! [`Pipeline3d`] says how each pipeline is made.
//!
//! A line that a solid hides is dashed where it's behind one and unbroken inside one. To tell which, a pass that has such lines
//! first draws where its solids end, [`Passes3d::far_calls`], with one sample a pixel and no color: into a `Depth32Float` target
//! of the pass' size, cleared to 0, compared `Greater` and written, for `fs_hidden` to read at group 2 binding 0. A backend that
//! draws its [`Pipeline3d::Hidden`] calls with `fs_flat` instead needs none of that, and has those lines dashed in both.

use std::collections::{HashMap, HashSet};
use std::ops::Range;
use std::sync::Arc;

use super::view3d::*;
use super::{RenderCore, TextureWrite};
use crate::paint::view3d::flat::DEPTH_BIAS;
use crate::paint::view3d::model::ModelPieces;
use crate::paint::view3d::render3d::{EVEN_BIAS, RANGE};
use crate::paint::view3d::render3d::{Render3d, UNIFORM_FLOATS};

/// How a [`Call3d`] draws. Each is triangles from 32-bit indices, with [`VIEW3D_SHADER`]'s entry points and its
/// uniforms at group 0 binding 0, into a `Rgba8Unorm` color target and a `Depth32Float` one whose depth is reversed. Front
/// faces wind counterclockwise, seen with y up.
///
/// | Pipeline | Entry points | Vertex stride | Instance stride | Depth | Culls |
/// | --- | --- | --- | --- | --- | --- |
/// | `Block` | `vs_block`, `fs_lit` | [`CUBE_VERTEX_STRIDE`] | [`BLOCK_STRIDE`] | `Greater`, written | nothing |
/// | `Round` | `vs_round`, `fs_lit` | [`CAPSULE_VERTEX_STRIDE`] | [`ROUND_STRIDE`] | `Greater`, written | back faces |
/// | `Mesh` | `vs_mesh`, `fs_lit` | [`MESH_STRIDE`] | none | `Greater`, written | nothing |
/// | `Flat` | `vs_flat`, `fs_flat` | [`FLAT_STRIDE`] | none | `Greater`, kept | nothing |
/// | `Hidden` | `vs_hidden`, `fs_hidden` or `fs_flat` | [`FLAT_STRIDE`] | none | `Less`, kept | nothing |
///
/// The first three replace what's there, and their `Faded` ones are the same but blended over it, premultiplied, as the
/// last two are. The attributes are listed with the strides.
///
/// Among [`Passes3d::far_calls`], those that say where solids end, the first three are made another way, with the same buffers:
///
/// | Pipeline | Entry points | Culls |
/// | --- | --- | --- |
/// | `Block` | `vs_block_far`, no fragment stage | nothing |
/// | `Round` | `vs_round`, no fragment stage | front faces |
/// | `Mesh` | `vs_mesh_far`, `fs_mesh_far` | nothing |
#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Pipeline3d {
    Block = 0,
    Round = 1,
    Mesh = 2,
    FadedBlock = 3,
    FadedRound = 4,
    FadedMesh = 5,
    Flat = 6,
    Hidden = 7,
}

impl Pipeline3d {
    /// Whether it blends over what's there.
    pub fn blends(self) -> bool {
        !matches!(self, Pipeline3d::Block | Pipeline3d::Round | Pipeline3d::Mesh)
    }

    /// Whether only pages with meshes or models draw with it.
    pub fn of_models(self) -> bool {
        use Pipeline3d::*;
        matches!(self, Mesh | FadedBlock | FadedRound | FadedMesh)
    }
}

/// A draw of a [`Pass3d`]: `index_count` indices from `first_index` on, for each of `instance_count` instances.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Call3d {
    pub pipeline: Pipeline3d,
    /// Which of [`Passes3d::uniforms`] it's drawn with.
    pub uniforms: u32,
    /// The vertices' buffer and where in it they start, in bytes: vertex buffer 0. Flat shapes' are in buffers that hold
    /// nothing else, for a backend that reads them as storage.
    pub vertices: (u32, u64),
    /// The instances', for the blocks and rounds: vertex buffer 1.
    pub instances: Option<(u32, u64)>,
    pub instance_count: u32,
    /// The indices' buffer.
    pub indices: u32,
    pub first_index: u32,
    pub index_count: u32,
}

/// A 3D view to draw.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pass3d {
    /// The texture to draw into, by its id ([`TextureWrite::id`]).
    pub texture: u32,
    /// The view's key ([`TextureWrite::key`]), the same from frame to frame.
    pub key: u64,
    /// The texture's size.
    pub size: (u32, u32),
    /// The samples a pixel asked for: draw with the most the GPU has at or under it ([`supported_samples`]).
    pub samples: u32,
    /// Which of [`Passes3d::calls`] draw it.
    pub calls: Range<usize>,
}

/// Bytes to copy into a buffer of a view's or a model's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BufferWrite3d<'a> {
    /// The buffer. An id is never used again for another.
    pub buffer: u32,
    /// The size it's made with, in bytes, always the same for a buffer.
    pub size: u64,
    /// Whether it holds indices, or vertices and instances.
    pub index: bool,
    /// Where the bytes go, a multiple of 4, as their length is.
    pub offset: u64,
    pub bytes: &'a [u8],
}

/// A buffer the backend has.
#[derive(Clone, Copy, Debug)]
struct Held {
    id: u32,
    size: u64,
    index: bool,
}

/// The writes waiting: their bytes one after another.
#[derive(Default)]
struct Pending {
    last: u32,
    bytes: Vec<u8>,
    writes: Vec<(Held, u64, Range<usize>)>,
    drops: Vec<u32>,
}

/// Where in a call's uniforms the near plane's depth is, and how faded a model is (`eye.w` and `at.w` in the shader).
const NEAR: usize = 3;
const OPACITY: usize = 23;

/// Room for this many bytes is kept from one frame to the next, whatever the last one wrote.
const SCRATCH: usize = 1 << 20;

impl Pending {
    fn make(&mut self, size: u64, index: bool) -> Held {
        self.last += 1;
        Held {
            id: self.last,
            size,
            index,
        }
    }

    fn write<T: bytemuck::Pod>(&mut self, to: Held, offset: u64, data: &[T]) {
        if data.is_empty() {
            return;
        }
        let from = self.bytes.len();
        self.bytes.extend_from_slice(bytemuck::cast_slice(data));
        self.writes.push((to, offset, from..self.bytes.len()));
    }

    fn drop(&mut self, held: Held) {
        self.writes.retain(|(to, ..)| to.id != held.id);
        self.drops.push(held.id);
    }

    /// Copies runs `runs` of `data` (`None`: all of it) into the buffer `held` keeps, or all of it into a bigger one of
    /// `room(bytes)` when it has outgrown that.
    fn sync<T: bytemuck::Pod>(
        &mut self,
        held: &mut Option<Held>,
        data: &[T],
        runs: Option<&[Range<u32>]>,
        index: bool,
        room: impl FnOnce(u64) -> u64,
    ) {
        let stride = size_of::<T>() as u64;
        let need = data.len() as u64 * stride;
        let to = match *held {
            Some(h) if need <= h.size => h,
            _ => {
                if let Some(old) = held.take() {
                    self.drop(old);
                }
                let new = self.make(room(need), index);
                *held = Some(new);
                return self.write(new, 0, data);
            }
        };
        match runs {
            None => self.write(to, 0, data),
            Some(runs) => {
                for r in runs {
                    self.write(to, u64::from(r.start) * stride, &data[r.start as usize..r.end as usize]);
                }
            }
        }
    }
}

/// A view's geometry and the buffers it's in.
#[derive(Default)]
struct View {
    scene: Scene3d,
    rounds: Option<Held>,
    blocks: Option<Held>,
    flats: [Option<Held>; 2],
    meshes: [Option<Held>; 2],
    seen: bool,
}

/// A buffer of vertices and one of indices, and how many of those there are.
type Mesh = (Held, Held, u32);

/// Every 3D view a [`RenderCore`] draws, as passes for a GPU to replay.
#[derive(Default)]
pub struct Passes3d {
    views: HashMap<u64, View>,
    /// By their keys: the buffers of their solids' vertices, their flat shapes' and their indices, none where it has none.
    models: HashMap<u64, ([Option<Held>; 3], ModelBuffers)>,
    /// The unit meshes drawn so far.
    cube: Option<Mesh>,
    capsules: [Option<Mesh>; LODS.len()],
    pending: Pending,
    uniforms: Vec<[f32; UNIFORM_FLOATS]>,
    passes: Vec<Pass3d>,
    calls: Vec<Call3d>,
    /// Where the solids end of each of the passes that ask, by its texture.
    fars: Vec<(u32, Range<usize>)>,
    far_calls: Vec<Call3d>,
}

/// Room for `need` bytes of arena.
fn arena_room(need: u64) -> u64 {
    need.max(4096).next_power_of_two()
}

/// Room for `need` bytes of instances of `N` floats.
fn slot_room<const N: usize>(need: u64) -> u64 {
    let stride = N as u64 * 4;
    (need / stride).max(16).next_power_of_two() * stride
}

impl Passes3d {
    pub fn new() -> Passes3d {
        Passes3d::default()
    }

    /// Takes in the 3D views among `textures`, those a backend is about to draw: [`RenderCore::texture_writes`] of `core`,
    /// but any the host has a texture of its own for. The passes are theirs alone; the writes and drops are added to
    /// those not cleared yet.
    pub fn update<'a>(&mut self, core: &RenderCore, textures: impl IntoIterator<Item = TextureWrite<'a>>) {
        self.uniforms.clear();
        self.passes.clear();
        self.calls.clear();
        self.fars.clear();
        self.far_calls.clear();
        for view in core.textures().filter_map(|t| render3d_of(t.image?)) {
            if let Some(v) = self.views.get_mut(&view.key()) {
                v.seen = true;
            }
        }
        for w in textures {
            self.add(&w);
        }
        self.sweep();
    }

    /// What to draw, a pass a view.
    pub fn passes(&self) -> &[Pass3d] {
        &self.passes
    }

    /// The passes' draws.
    pub fn calls(&self) -> &[Call3d] {
        &self.calls
    }

    /// The draws of `pass`, one of [`Passes3d::passes`], that say where its solids end, for its hidden lines to be dashed behind
    /// them and not inside: none where it has no such lines or no solids.
    pub fn far_calls(&self, pass: &Pass3d) -> &[Call3d] {
        let of = self.fars.iter().find(|(texture, _)| *texture == pass.texture);
        of.map_or(&[], |(_, calls)| &self.far_calls[calls.clone()])
    }

    /// The uniforms the calls name, [`VIEW3D_UNIFORMS_SIZE`] bytes each.
    pub fn uniforms(&self) -> &[[f32; UNIFORM_FLOATS]] {
        &self.uniforms
    }

    /// The bytes to copy into buffers, in order.
    pub fn writes(&self) -> impl ExactSizeIterator<Item = BufferWrite3d<'_>> {
        self.pending.writes.iter().map(|(to, offset, bytes)| BufferWrite3d {
            buffer: to.id,
            size: to.size,
            index: to.index,
            offset: *offset,
            bytes: &self.pending.bytes[bytes.clone()],
        })
    }

    /// The buffers nothing draws with any more, by id. One may be one the backend never made.
    pub fn drops(&self) -> &[u32] {
        &self.pending.drops
    }

    /// Forgets what's to be written, let go of and drawn, once a backend has.
    pub fn clear(&mut self) {
        self.pending.writes.clear();
        self.pending.drops.clear();
        // A frame like the last needs no more room than it did, and gets it without asking: only what's much more goes, such
        // as a scene's first frame leaves.
        let keep = self.pending.bytes.len().max(SCRATCH);
        self.pending.bytes.clear();
        if self.pending.bytes.capacity() > keep * 4 {
            self.pending.bytes.shrink_to(keep);
        }
        self.uniforms.clear();
        self.passes.clear();
        self.calls.clear();
        self.fars.clear();
        self.far_calls.clear();
    }

    /// The pass of the view whose texture `w` writes, if it's one a GPU can draw: its geometry's writes, then its draws.
    fn add(&mut self, w: &TextureWrite<'_>) {
        let Some((view, job)) = render3d_of(w.image).and_then(|r| Some((r, frame3d_job(r)?))) else {
            return;
        };
        if job.size != (w.width, w.height) {
            return;
        }
        self.sync(view);
        for m in &job.models {
            self.keep_model(&m.model);
        }
        let first = self.calls.len();
        self.draw(view.key(), &job);
        self.end(w.id, first);
        self.passes.push(Pass3d {
            texture: w.id,
            key: view.key(),
            size: job.size,
            samples: job.samples,
            calls: first..self.calls.len(),
        });
    }

    /// Brings the buffers of view `r` up to its shapes.
    fn sync(&mut self, r: &Render3d) {
        let view = self.views.entry(r.key()).or_default();
        view.seen = true;
        view.scene.sync(&r.pieces);
        let (scene, out) = (&mut view.scene, &mut self.pending);
        fn slots<const N: usize>(out: &mut Pending, held: &mut Option<Held>, slots: &mut Slots<N>) {
            let runs = slots.writes();
            if !slots.is_empty() {
                out.sync(held, &slots.data, Some(&runs), false, slot_room::<N>);
            }
        }
        fn arena<const N: usize>(out: &mut Pending, [verts, index]: &mut [Option<Held>; 2], arena: &mut Arena3d<N>) {
            if arena.verts.is_empty() {
                return;
            }
            let runs = arena.writes();
            let (v, i) = runs.as_ref().map(|(v, i)| (&v[..], &i[..])).unzip();
            out.sync(verts, &arena.verts, v, false, arena_room);
            out.sync(index, &arena.index, i, true, arena_room);
        }
        slots(out, &mut view.rounds, &mut scene.rounds);
        slots(out, &mut view.blocks, &mut scene.blocks);
        arena(out, &mut view.flats, &mut scene.flats);
        arena(out, &mut view.meshes, &mut scene.meshes);
    }

    /// Writes `model`'s buffers, unless some view has drawn it.
    fn keep_model(&mut self, model: &Arc<ModelPieces>) {
        let out = &mut self.pending;
        self.models.entry(model.key).or_insert_with(|| {
            let mut parts = ModelBuffers::new(model);
            let mut make = |words: Vec<u32>, index| {
                let held = (!words.is_empty()).then(|| out.make(words.len() as u64 * 4, index))?;
                out.write(held, 0, &words);
                Some(held)
            };
            let verts = make(std::mem::take(&mut parts.verts), false);
            let flats = make(std::mem::take(&mut parts.flats), false);
            let index = make(std::mem::take(&mut parts.index), true);
            ([verts, flats, index], parts)
        });
    }

    /// The buffers of a unit mesh, written the first time it's drawn.
    fn unit<const N: usize>(out: &mut Pending, (verts, index): &(Vec<[f32; N]>, Vec<u32>)) -> Mesh
    where
        [f32; N]: bytemuck::Pod,
    {
        let v = out.make(size_of_val(&verts[..]) as u64, false);
        let i = out.make(size_of_val(&index[..]) as u64, true);
        out.write(v, 0, verts);
        out.write(i, 0, index);
        (v, i, index.len() as u32)
    }

    /// The draws of a frame of the view whose key is `key`.
    fn draw(&mut self, key: u64, job: &Frame3dJob) {
        let Some(view) = self.views.get(&key) else { return };
        let scene = &view.scene;
        let own = self.uniforms.len() as u32;
        self.uniforms.push(job.uniforms);
        self.uniforms.extend(job.models.iter().map(|m| m.uniforms));
        let of = |k: usize| own + 1 + k as u32;
        // What a faded model is drawn with to leave its depth alone: clear, and with the near plane, which every depth is a
        // share of, a hair nearer the eye, so that all of it is a hair farther than it is and doesn't hide itself.
        let faded = job.models.iter().enumerate().filter(|(_, m)| m.faded);
        let hiding: HashMap<usize, u32> = faded
            .map(|(k, m)| {
                let mut u = m.uniforms;
                u[NEAR] -= if u[RANGE] > 0.0 {
                    EVEN_BIAS * u[RANGE]
                } else {
                    DEPTH_BIAS * u[NEAR]
                };
                u[OPACITY] = 0.0;
                self.uniforms.push(u);
                (k, self.uniforms.len() as u32 - 1)
            })
            .collect();
        let (calls, out) = (&mut self.calls, &mut self.pending);

        // Solids: the view's own, then the models', the faded ones over all the others.
        let instances = |mesh: &Mesh, pipeline, uniforms, at: (u32, u64), count: u32| Call3d {
            pipeline,
            uniforms,
            vertices: (mesh.0.id, 0),
            instances: Some(at),
            instance_count: count,
            indices: mesh.1.id,
            first_index: 0,
            index_count: mesh.2,
        };
        let triangles = |pipeline, uniforms, vertices: (u32, u64), indices: Held, r: &Range<u32>| Call3d {
            pipeline,
            uniforms,
            vertices,
            instances: None,
            instance_count: 1,
            indices: indices.id,
            first_index: r.start,
            index_count: r.end - r.start,
        };
        let cube = &mut self.cube;
        let mut blocks = |out: &mut Pending, pipeline, uniforms, at, count| {
            let mesh = cube.get_or_insert_with(|| Self::unit(out, &unit_cube()));
            instances(mesh, pipeline, uniforms, at, count)
        };
        let capsules = &mut self.capsules;
        let mut rounds = |out: &mut Pending, pipeline, uniforms, lod: usize, at, count| {
            let lod = lod.min(LODS.len() - 1);
            let mesh = capsules[lod].get_or_insert_with(|| Self::unit(out, &unit_capsule(lod)));
            instances(mesh, pipeline, uniforms, at, count)
        };
        if let (Some(b), n @ 1..) = (view.blocks, scene.blocks.len()) {
            calls.push(blocks(out, Pipeline3d::Block, own, (b.id, 0), n));
        }
        if let (Some(b), n @ 1..) = (view.rounds, scene.rounds.len()) {
            calls.push(rounds(out, Pipeline3d::Round, own, job.lod, (b.id, 0), n));
        }
        if let [Some(v), Some(i)] = view.meshes {
            let draws = scene.mesh_draws.iter();
            calls.extend(draws.map(|r| triangles(Pipeline3d::Mesh, own, (v.id, 0), i, r)));
        }
        let mut solids = |m: &ModelJob, uniforms: u32| {
            let Some(([Some(v), _, index], p)) = self.models.get(&m.model.key) else {
                return;
            };
            let [block, round, mesh] = if m.faded {
                [Pipeline3d::FadedBlock, Pipeline3d::FadedRound, Pipeline3d::FadedMesh]
            } else {
                [Pipeline3d::Block, Pipeline3d::Round, Pipeline3d::Mesh]
            };
            if !p.blocks.is_empty() {
                let count = (p.blocks.end - p.blocks.start) / BLOCK_STRIDE;
                calls.push(blocks(out, block, uniforms, (v.id, p.blocks.start), count as u32));
            }
            if !p.rounds.is_empty() {
                let count = (p.rounds.end - p.rounds.start) / ROUND_STRIDE;
                calls.push(rounds(
                    out,
                    round,
                    uniforms,
                    m.lod,
                    (v.id, p.rounds.start),
                    count as u32,
                ));
            }
            if let (Some(i), false) = (index, p.mesh_index.is_empty()) {
                calls.push(triangles(mesh, uniforms, (v.id, p.mesh.start), *i, &p.mesh_index));
            }
        };
        let (faded, whole): (Vec<_>, Vec<_>) = job.models.iter().enumerate().partition(|(_, m)| m.faded);
        for (k, m) in whole {
            solids(m, of(k));
        }
        // A faded one is its near side alone, whatever order its shapes come in: its depth first, then its colors where
        // nothing of it is nearer. Kept in step with the CPU's (`draw_on` in paint/view3d/raster.rs).
        for one in faded.chunk_by(|(_, a), (_, b)| a.nth == b.nth) {
            for (k, m) in one {
                solids(m, hiding[k]);
            }
            for &(k, m) in one {
                solids(m, of(k));
            }
        }

        // Flat shapes: lines where solids hide them, then all of them in recorded order.
        let flats = |calls: &mut Vec<Call3d>, pipeline, draws: &[Range<u32>]| {
            if let [Some(v), Some(i)] = view.flats {
                calls.extend(draws.iter().map(|r| triangles(pipeline, own, (v.id, 0), i, r)));
            }
        };
        let models = &self.models;
        let of_model = |calls: &mut Vec<Call3d>, pipeline, k: usize| {
            if let Some(([_, Some(v), Some(i)], p)) = models.get(&job.models[k].model.key) {
                calls.push(triangles(pipeline, of(k), (v.id, 0), *i, &p.flat_index));
            }
        };
        flats(calls, Pipeline3d::Hidden, &scene.hidden_draws);
        for (k, _) in job.models.iter().enumerate().filter(|(_, m)| m.model.hides) {
            of_model(calls, Pipeline3d::Hidden, k);
        }
        for step in steps(scene, job) {
            match step {
                FlatStep::Own(r) => flats(calls, Pipeline3d::Flat, &scene.flat_draws[r]),
                FlatStep::Model(k) => of_model(calls, Pipeline3d::Flat, k),
            }
        }
    }

    /// The draws that say where the solids end of the pass into `texture`, whose calls start at `first`, if a line may be hidden by
    /// one: those solids', each once.
    fn end(&mut self, texture: u32, first: usize) {
        let calls = &self.calls[first..];
        if !calls.iter().any(|c| c.pipeline == Pipeline3d::Hidden) {
            return;
        }
        let start = self.far_calls.len();
        let (uniforms, far) = (&self.uniforms, &mut self.far_calls);
        far.extend(calls.iter().filter_map(|c| {
            use Pipeline3d::*;
            let pipeline = match c.pipeline {
                Block | FadedBlock => Block,
                Round | FadedRound => Round,
                Mesh | FadedMesh => Mesh,
                Flat | Hidden => return None,
            };
            // A faded one is drawn twice: clear, a hair farther than it is, and then in its colors.
            let shows = !c.pipeline.blends() || uniforms[c.uniforms as usize][OPACITY] > 0.0;
            shows.then_some(Call3d { pipeline, ..*c })
        }));
        if self.far_calls.len() > start {
            self.fars.push((texture, start..self.far_calls.len()));
        }
    }

    /// Lets go of the views no longer on the page, and of the models none records.
    fn sweep(&mut self) {
        let out = &mut self.pending;
        self.views.retain(|_, v| {
            let kept = std::mem::take(&mut v.seen);
            if !kept {
                let own = [v.rounds, v.blocks].into_iter().chain(v.flats).chain(v.meshes);
                own.flatten().for_each(|b| out.drop(b));
            }
            kept
        });
        // A model stays while any view records it, in its sight or not, so one that comes back into sight is there.
        if self.models.is_empty() {
            return;
        }
        let recorded: HashSet<u64> = self.views.values().flat_map(|v| &v.scene.model_keys).copied().collect();
        self.models.retain(|key, (buffers, _)| {
            let kept = recorded.contains(key);
            if !kept {
                buffers.iter().flatten().for_each(|b| out.drop(*b));
            }
            kept
        });
    }
}

#[cfg(test)]
mod tests;
