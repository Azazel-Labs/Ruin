//! 3D views drawn on the GPU: the image a view paints ([`Render3d`]) is an external texture that a backend draws
//! with [`VIEW3D_SHADER`], from geometry it keeps on the GPU, rather than uploading the pixels the CPU would draw
//! for it. A backend that doesn't draw 3D uploads the image's pixels instead.
//!
//! What the GPU keeps:
//!
//! - Shared unit meshes, the same for every view: a capsule at each of [`LODS`] (a sphere is a capsule whose ends
//!   meet) and a cube ([`unit_meshes`]).
//! - For each view, a [`Scene3d`]: instance buffers with stable slots, matched to the view's shapes by hash, so
//!   an unchanged shape keeps its slot and a changed one writes only its own ([`Slots::writes`]).
//!
//! A frame of a view ([`Frame3dJob`]) is a uniform write and a draw a kind: into a color target with
//! [`Frame3dJob::samples`] samples a pixel and a `Depth32Float` depth target, cleared to transparent and to 0, then
//! resolved into the image's texture (RGBA8 unorm, premultiplied sRGB values, as an external texture is):
//!
//! 1. Blocks: the cube's indices, an instance a slot, from the block slots' buffer (vertex buffer 1).
//! 2. Spheres and capsules: the capsule at [`Frame3dJob::lod`], an instance a slot, from the round slots' buffer.
//!
//! Depth is reversed (1 at the near plane, toward 0 far away), compared `Greater` and written; back faces of
//! capsules are culled, blocks' aren't (their axes may turn them inside out).

use std::collections::HashMap;
use std::ops::Range;
use std::sync::Arc;

use crate::image::Image;
use crate::paint::view3d::piece::{BLOCK_FLOATS, Piece, Pieces, ROUND_FLOATS, capsule_mesh, cube_mesh};
use crate::paint::view3d::render3d::{Frame3d, Render3d, UNIFORM_FLOATS};

/// The shader that draws 3D views: entry points `vs_round`, `vs_block` and `fs_lit`, its uniforms at group 0
/// binding 0.
pub const VIEW3D_SHADER: &str = include_str!("view3d.wgsl");

/// The bytes of [`VIEW3D_SHADER`]'s uniforms: [`Frame3d::uniforms`] as floats.
pub const VIEW3D_UNIFORMS_SIZE: u64 = (UNIFORM_FLOATS * 4) as u64;

/// The bytes of a round's instance: four `Float32x4` attributes at locations 1 to 4.
pub const ROUND_STRIDE: u64 = (ROUND_FLOATS * 4) as u64;

/// The bytes of a block's instance: six `Float32x4` attributes at locations 2 to 7.
pub const BLOCK_STRIDE: u64 = (BLOCK_FLOATS * 4) as u64;

/// The bytes of a capsule's vertex (a `Float32x4` at location 0) and a cube's (two `Float32x3` at 0 and 1).
pub const CAPSULE_VERTEX_STRIDE: u64 = 16;
pub const CUBE_VERTEX_STRIDE: u64 = 24;

/// The capsules' levels of detail: points round each.
pub const LODS: [u32; 4] = [16, 32, 64, 128];

/// The shared unit meshes, uploaded once per device.
pub struct UnitMeshes {
    /// A capsule at each of [`LODS`]: its vertices ([`CAPSULE_VERTEX_STRIDE`] bytes each) and indices.
    pub capsules: Vec<(Vec<[f32; 4]>, Vec<u32>)>,
    /// The cube: its vertices ([`CUBE_VERTEX_STRIDE`] bytes each) and indices.
    pub cube: (Vec<[f32; 6]>, Vec<u32>),
}

/// The shared unit meshes.
pub fn unit_meshes() -> UnitMeshes {
    UnitMeshes {
        capsules: LODS.iter().map(|&n| capsule_mesh(n, n / 4)).collect(),
        cube: cube_mesh(),
    }
}

/// What a 3D view's image draws, for an image a view painted.
pub fn render3d_of(image: &Image) -> Option<&Render3d> {
    Render3d::of(image)
}

/// Instance records in slots that keep their place: each matched to a shape by its hash.
#[derive(Debug)]
pub struct Slots<const N: usize> {
    /// The records, a slot each; a free slot's are zero, which draws nothing.
    pub data: Vec<[f32; N]>,
    by_hash: HashMap<u64, Vec<u32>>,
    free: Vec<u32>,
    dirty: Vec<u32>,
}

impl<const N: usize> Default for Slots<N> {
    fn default() -> Self {
        Slots {
            data: Vec::new(),
            by_hash: HashMap::new(),
            free: Vec::new(),
            dirty: Vec::new(),
        }
    }
}

impl<const N: usize> Slots<N> {
    /// Holds `want` (hashes and records, a shape each): slots whose shapes are gone are freed first, then each
    /// new shape takes a free slot (the last freed first) or a new one. Shapes kept keep their slots.
    fn sync(&mut self, want: &[(u64, &[f32; N])]) {
        let mut need: HashMap<u64, (usize, &[f32; N])> = HashMap::with_capacity(want.len());
        for &(h, r) in want {
            need.entry(h).or_insert((0, r)).0 += 1;
        }
        let mut freed = Vec::new();
        self.by_hash.retain(|h, slots| {
            let keep = need.get(h).map_or(0, |n| n.0);
            while slots.len() > keep {
                freed.push(slots.pop().expect("a slot"));
            }
            !slots.is_empty()
        });
        for s in freed {
            self.data[s as usize] = [0.0; N];
            self.dirty.push(s);
            self.free.push(s);
        }
        for (h, (count, record)) in need {
            let slots = self.by_hash.entry(h).or_default();
            while slots.len() < count {
                let s = match self.free.pop() {
                    Some(s) => s,
                    None => {
                        self.data.push([0.0; N]);
                        (self.data.len() - 1) as u32
                    }
                };
                self.data[s as usize] = *record;
                self.dirty.push(s);
                slots.push(s);
            }
        }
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

    /// How many slots there are, free ones too: the instances drawn.
    pub fn len(&self) -> u32 {
        self.data.len() as u32
    }

    /// Whether there are no slots.
    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    /// The slots in use.
    pub fn used(&self) -> usize {
        self.data.len() - self.free.len()
    }
}

/// The geometry a backend keeps for a 3D view.
#[derive(Debug, Default)]
pub struct Scene3d {
    pub rounds: Slots<ROUND_FLOATS>,
    pub blocks: Slots<BLOCK_FLOATS>,
    /// The pieces last held, so a camera move finds nothing to do.
    held: Option<Arc<Pieces>>,
}

impl Scene3d {
    /// Holds `pieces`: slots change only for shapes added, changed or gone. Returns whether any did.
    pub fn sync(&mut self, pieces: &Arc<Pieces>) -> bool {
        if self.held.as_ref().is_some_and(|h| Arc::ptr_eq(h, pieces)) {
            return false;
        }
        let mut rounds = Vec::new();
        let mut blocks = Vec::new();
        for s in &pieces.list {
            match &s.piece {
                Piece::Round(r) => rounds.push((s.hash, r)),
                Piece::Block(b) => blocks.push((s.hash, b)),
                Piece::None => {}
            }
        }
        self.rounds.sync(&rounds);
        self.blocks.sync(&blocks);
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
}

/// What drawing a frame of `r` takes. `None` when its camera can't draw.
pub fn frame3d_job(r: &Render3d) -> Option<Frame3dJob> {
    let frame = r.frame()?;
    Some(Frame3dJob {
        size: frame.size,
        samples: u32::from(r.samples.clamp(1, 8)),
        uniforms: frame.uniforms(),
        lod: lod(r, &frame),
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

/// The triangles a frame of `r` draws: twelve a block, and the capsule at `job`'s level of detail a sphere or
/// capsule.
pub fn triangles(r: &Render3d, job: &Frame3dJob) -> u64 {
    let n = u64::from(LODS[job.lod.min(LODS.len() - 1)]);
    // Rows of quads round, the equator twice: (n / 4) * 2 + 1 of them.
    let per_round = n * (n / 2 + 1) * 2;
    r.pieces
        .list
        .iter()
        .map(|s| match s.piece {
            Piece::Round(_) => per_round,
            Piece::Block(_) => 12,
            Piece::None => 0,
        })
        .sum()
}
