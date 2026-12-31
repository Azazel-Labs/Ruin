//! ## 3D views on the backend's GPU
//!
//! A 3D view is a picture with a texture of its own, and to begin with the core draws it on the CPU:
//! [`ruin_core_texture_writes`](crate::render::ruin_core_texture_writes) has its pixels, all of them whenever the view
//! changes or its camera moves. A backend that draws views itself gets their geometry instead: buffers that change only
//! where a shape did, and a list of draws, so a camera that moves costs a few hundred bytes. It's what the wgpu renderer
//! does, and the pictures are the same.
//!
//! Ask for it once with [`ruin_core_set_draws_3d`]. Then after each `ruin_core_update` (`_apply_frame`, `_set_view`):
//!
//! 1. [`ruin_core_passes3d`], before `ruin_core_texture_writes`: the views to draw again.
//! 2. Let go of the buffers [`ruin_core_buffer_drops3d`] names, once the GPU is done with them.
//! 3. Copy [`ruin_core_buffer_writes3d`], in order, making a buffer of `size` bytes the first time its id comes.
//! 4. Put [`ruin_core_uniforms3d`] where the shader reads them: a constant buffer each, or all in one.
//! 5. For each texture write with no pixels, make its texture (or keep the one it has) as something to draw into, and
//!    draw the pass whose `texture` is its id, before the page: into a color target (RGBA8 unorm) and a depth target (32-bit float) of
//!    the pass' size and samples, cleared to transparent and to 0, its [`RuinCall3d`]s in order, resolved into the texture.
//! 6. `ruin_core_clear_writes`, as always, which clears these too.
//!
//! A line that a solid hides is dashed where it's behind one, and unbroken inside one if the backend says which it is: before a
//! pass, draw the calls [`ruin_core_far_calls3d`] gives for it, where there are any, into a depth target (32-bit float) alone,
//! of the pass' size and a sample a pixel, cleared to 0. Then draw the pass' [`RUIN_PIPELINE3D_HIDDEN`] calls with `fs_hidden`,
//! that target bound as a texture at group 2 binding 0 (register t0), or one of a texel holding 0 where there are none. With
//! `fs_flat` instead it needs none of this, and those lines are dashed in both.
//!
//! The shader is [`ruin_view3d_shader_wgsl`] or [`ruin_view3d_shader_hlsl`], whole: uniforms at group 0 binding 0 (register
//! b0), [`RUIN_UNIFORMS3D_FLOATS`] floats, and no textures but `fs_hidden`'s. Its positions have +y up, as Direct3D, Metal and wgpu want. The
//! pipelines draw triangles from 32-bit indices:
//!
//! | Pipeline | Stages | Buffer 0, a vertex | Buffer 1, an instance | Depth test | Culls |
//! | --- | --- | --- | --- | --- | --- |
//! | [`RUIN_PIPELINE3D_BLOCK`] | `vs_block`, `fs_lit` | 24 bytes: float3 at 0 and 1 | 96 bytes: float4 at 2 to 7 | greater, writes | nothing |
//! | [`RUIN_PIPELINE3D_ROUND`] | `vs_round`, `fs_lit` | 16 bytes: float4 at 0 | 64 bytes: float4 at 1 to 4 | greater, writes | back faces |
//! | [`RUIN_PIPELINE3D_MESH`] | `vs_mesh`, `fs_lit` | 24 bytes: float3 at 0, unorm8x4 at 1, snorm8x4 at 2 and 3 | none | greater, writes | nothing |
//! | [`RUIN_PIPELINE3D_FLAT`] | `vs_flat`, `fs_flat` | 160 bytes: float4 at 0 to 8, uint4 at 9 | none | greater, doesn't write | nothing |
//! | [`RUIN_PIPELINE3D_HIDDEN`] | `vs_hidden`, `fs_hidden` or `fs_flat` | as flat's | none | less, doesn't write | nothing |
//!
//! The first three replace what's drawn. [`RUIN_PIPELINE3D_FADED_BLOCK`], `_FADED_ROUND` and `_FADED_MESH` are the same, blended
//! over it (premultiplied: one, one minus source alpha), as flat and hidden shapes are. Front faces wind counterclockwise
//! seen with y up. The numbers are the attributes' locations, and in HLSL the semantics `LOC0` to `LOC9`.
//!
//! The pipelines of [`ruin_core_far_calls3d`]'s draws read the same buffers, test greater and write depth:
//!
//! | Pipeline | Stages | Culls |
//! | --- | --- | --- |
//! | [`RUIN_PIPELINE3D_BLOCK`] | `vs_block_far`, and no fragment stage | nothing |
//! | [`RUIN_PIPELINE3D_ROUND`] | `vs_round`, and no fragment stage | front faces |
//! | [`RUIN_PIPELINE3D_MESH`] | `vs_mesh_far`, `fs_mesh_far` | nothing |
//!
//! An engine that binds no vertex buffers, or no constant buffers of its own, wraps the HLSL: with `RUIN_OWN_UNIFORMS` defined
//! its uniforms are a variable, `cam`, for a wrapper's entry points to set, its texture is `far_sides`, at no register, and its entry points are functions to call with
//! what a wrapper read. The Unity package's `RuinView3D.shader` is made so.

#![cfg_attr(abi, values(RuinPipeline3d = RUIN_PIPELINE3D_*))]

use ruin::Change;
use std::ops::Range;
use std::sync::LazyLock;

use ruin::packed::joined;
use ruin::render::{Call3d, Passes3d, Pipeline3d, RenderCore};

use crate::ffi::{RuinChange, RuinStr, guard, put, with, with_change};
use crate::render::RuinCore;
use crate::shaders::END;

/// The floats of a call's uniforms ([`ruin_core_uniforms3d`]).
pub const RUIN_UNIFORMS3D_FLOATS: u32 = 40;

/// How a [`RuinCall3d`] draws: blocks, instances of a cube.
pub const RUIN_PIPELINE3D_BLOCK: u32 = 0;
/// Spheres and capsules, instances of a capsule.
pub const RUIN_PIPELINE3D_ROUND: u32 = 1;
/// Triangles, lit at their vertices' normals.
pub const RUIN_PIPELINE3D_MESH: u32 = 2;
/// A faded model's blocks, over what's drawn.
pub const RUIN_PIPELINE3D_FADED_BLOCK: u32 = 3;
/// A faded model's spheres and capsules.
pub const RUIN_PIPELINE3D_FADED_ROUND: u32 = 4;
/// A faded model's triangles.
pub const RUIN_PIPELINE3D_FADED_MESH: u32 = 5;
/// Fills, lines and text.
pub const RUIN_PIPELINE3D_FLAT: u32 = 6;
/// Lines where solids hide them.
pub const RUIN_PIPELINE3D_HIDDEN: u32 = 7;

const _: () = assert!(RUIN_UNIFORMS3D_FLOATS as u64 * 4 == ruin::render::VIEW3D_UNIFORMS_SIZE);
const _: () = assert!(ruin::render::CUBE_VERTEX_STRIDE == 24 && ruin::render::BLOCK_STRIDE == 96);
const _: () = assert!(ruin::render::CAPSULE_VERTEX_STRIDE == 16 && ruin::render::ROUND_STRIDE == 64);
const _: () = assert!(ruin::render::MESH_STRIDE == 24 && ruin::render::FLAT_STRIDE == 160);
const _: () = assert!(Pipeline3d::Block as u32 == RUIN_PIPELINE3D_BLOCK);
const _: () = assert!(Pipeline3d::Round as u32 == RUIN_PIPELINE3D_ROUND);
const _: () = assert!(Pipeline3d::Mesh as u32 == RUIN_PIPELINE3D_MESH);
const _: () = assert!(Pipeline3d::FadedBlock as u32 == RUIN_PIPELINE3D_FADED_BLOCK);
const _: () = assert!(Pipeline3d::FadedRound as u32 == RUIN_PIPELINE3D_FADED_ROUND);
const _: () = assert!(Pipeline3d::FadedMesh as u32 == RUIN_PIPELINE3D_FADED_MESH);
const _: () = assert!(Pipeline3d::Flat as u32 == RUIN_PIPELINE3D_FLAT);
const _: () = assert!(Pipeline3d::Hidden as u32 == RUIN_PIPELINE3D_HIDDEN);

/// A 3D view to draw ([`ruin_core_passes3d`]).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RuinPass3d {
    /// The view's own key, the same from frame to frame.
    pub key: u64,
    /// The texture to draw into: [`RuinTextureWrite::id`](crate::render::RuinTextureWrite::id).
    pub texture: u32,
    /// The texture's size.
    pub width: u32,
    pub height: u32,
    /// The samples a pixel asked for, 1 to 8: draw with the most the GPU has at or under it.
    pub samples: u32,
    /// Which of [`ruin_core_calls3d`] draw it.
    pub first_call: u32,
    pub call_count: u32,
}

/// A draw of a [`RuinPass3d`]: `index_count` indices from `first_index` on, for each of `instance_count` instances.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RuinCall3d {
    /// Where in `vertex_buffer` the vertices start, in bytes: what an index of 0 names.
    pub vertex_offset: u64,
    /// Where in `instance_buffer` the instances start, in bytes.
    pub instance_offset: u64,
    /// `RUIN_PIPELINE3D_*`.
    #[cfg_attr(abi, values(RuinPipeline3d))]
    pub pipeline: u32,
    /// Which of [`ruin_core_uniforms3d`] it's drawn with.
    pub uniforms: u32,
    /// The buffer bound as vertex buffer 0, by its id.
    pub vertex_buffer: u32,
    /// The buffer bound as vertex buffer 1, or 0 for none.
    pub instance_buffer: u32,
    pub instance_count: u32,
    /// The buffer of its 32-bit indices.
    pub index_buffer: u32,
    pub first_index: u32,
    pub index_count: u32,
}

/// Bytes to copy into a buffer of a 3D view's ([`ruin_core_buffer_writes3d`]).
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RuinBufferWrite3d {
    /// The size to make the buffer, in bytes, always the same for one.
    pub size: u64,
    /// Where the bytes go in it: a multiple of 4.
    pub offset: u64,
    /// The bytes, `len` of them: a multiple of 4.
    pub data: *const u8,
    pub len: usize,
    /// The buffer's id, never 0 nor used again for another.
    pub buffer: u32,
    /// 1 for a buffer of indices, 0 for vertices and instances.
    pub index: u32,
}

const _: () = assert!(size_of::<RuinPass3d>() == 32);
const _: () = assert!(size_of::<RuinCall3d>() == 48);

/// What a core keeps for a backend that draws 3D views.
#[derive(Default)]
pub(crate) struct Views {
    /// `None` until the backend asks to.
    kept: Option<Passes3d>,
    passes: Vec<RuinPass3d>,
    calls: Vec<RuinCall3d>,
    /// Those that say where each pass' solids end, and which of them each has.
    far_calls: Vec<RuinCall3d>,
    fars: Vec<Range<usize>>,
    writes: Vec<RuinBufferWrite3d>,
}

impl Views {
    /// Whether the backend draws texture `id`, so its pixels aren't needed.
    pub(crate) fn draws(&self, id: u32) -> bool {
        (self.kept.as_ref()).is_some_and(|k| k.passes().iter().any(|p| p.texture == id))
    }

    pub(crate) fn clear(&mut self) {
        if let Some(kept) = &mut self.kept {
            kept.clear();
        }
    }

    /// Takes in what `core` draws, and lists it as C reads it.
    fn update(&mut self, core: &RenderCore) {
        self.passes.clear();
        self.calls.clear();
        self.far_calls.clear();
        self.fars.clear();
        let Some(kept) = &mut self.kept else { return };
        kept.update(core, core.texture_writes());
        self.passes.extend(kept.passes().iter().map(|p| RuinPass3d {
            key: p.key,
            texture: p.texture,
            width: p.size.0,
            height: p.size.1,
            samples: p.samples,
            first_call: p.calls.start as u32,
            call_count: p.calls.len() as u32,
        }));
        self.calls.extend(kept.calls().iter().map(given));
        for pass in kept.passes() {
            let first = self.far_calls.len();
            self.far_calls.extend(kept.far_calls(pass).iter().map(given));
            self.fars.push(first..self.far_calls.len());
        }
    }
}

/// `c`, as C reads it.
fn given(c: &Call3d) -> RuinCall3d {
    let (instance_buffer, instance_offset) = c.instances.unwrap_or((0, 0));
    RuinCall3d {
        vertex_offset: c.vertices.1,
        instance_offset,
        pipeline: c.pipeline as u32,
        uniforms: c.uniforms,
        vertex_buffer: c.vertices.0,
        instance_buffer,
        instance_count: c.instance_count,
        index_buffer: c.indices,
        first_index: c.first_index,
        index_count: c.index_count,
    }
}

/// Says whether the backend draws 3D views itself, which it doesn't to begin with. Turning it on or off writes every
/// buffer again under new ids: what the backend had is to be let go of.
///
/// # Safety
///
/// `core` is null or a live core.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_core_set_draws_3d(core: *mut RuinCore, draws: bool) -> RuinChange {
    // SAFETY: the caller promises `core` is null or live.
    unsafe {
        with_change(core, |c| {
            let changed = c.views3d.kept.is_some() != draws;
            if changed {
                c.views3d = Views {
                    kept: draws.then(Passes3d::new),
                    ..Views::default()
                };
            }
            Ok(Change::when(changed))
        })
    }
}

/// The 3D views to draw again, and their count at `count`: none unless [`ruin_core_set_draws_3d`] said so. It works out
/// what the other functions here give, so call it first, after each change to the core and before
/// `ruin_core_texture_writes`, whose writes for these have no pixels then. Good until the next call that changes the
/// core, or of this function, as the others' are.
///
/// # Safety
///
/// `core` is null or a live core; `count` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_core_passes3d(core: *mut RuinCore, count: *mut usize) -> *const RuinPass3d {
    // SAFETY: the caller promises `core` is null or live, and `count` null or writable.
    unsafe {
        put(count, 0);
        with(core, std::ptr::null(), |c| {
            c.views3d.update(&c.core);
            put(count, c.views3d.passes.len());
            Ok(c.views3d.passes.as_ptr())
        })
    }
}

/// The draws of all the passes [`ruin_core_passes3d`] gave, and their count at `count`.
///
/// # Safety
///
/// `core` is null or a live core; `count` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_core_calls3d(core: *mut RuinCore, count: *mut usize) -> *const RuinCall3d {
    // SAFETY: the caller promises `core` is null or live, and `count` null or writable.
    unsafe {
        put(count, 0);
        with(core, std::ptr::null(), |c| {
            put(count, c.views3d.calls.len());
            Ok(c.views3d.calls.as_ptr())
        })
    }
}

/// The draws that say where the solids end of the pass at `pass` among those [`ruin_core_passes3d`] gave, and their count at
/// `count`: none where it has no lines that a solid may hide, or no solids. With them a backend has hidden lines dashed behind
/// solids and unbroken inside them, as the start of this part of the header says.
///
/// # Safety
///
/// `core` is null or a live core; `count` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_core_far_calls3d(
    core: *mut RuinCore,
    pass: usize,
    count: *mut usize,
) -> *const RuinCall3d {
    // SAFETY: the caller promises `core` is null or live, and `count` null or writable.
    unsafe {
        put(count, 0);
        with(core, std::ptr::null(), |c| {
            let of = c.views3d.fars.get(pass).cloned().unwrap_or_default();
            let calls = &c.views3d.far_calls[of];
            put(count, calls.len());
            Ok(calls.as_ptr())
        })
    }
}

/// The uniforms those draws name, [`RUIN_UNIFORMS3D_FLOATS`] floats each, one after another, and the count of floats in all
/// at `count`.
///
/// # Safety
///
/// `core` is null or a live core; `count` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_core_uniforms3d(core: *mut RuinCore, count: *mut usize) -> *const f32 {
    // SAFETY: the caller promises `core` is null or live, and `count` null or writable.
    unsafe {
        put(count, 0);
        with(core, std::ptr::null(), |c| {
            let floats = c.views3d.kept.as_ref().map_or(&[][..], |k| k.uniforms().as_flattened());
            put(count, floats.len());
            Ok(floats.as_ptr())
        })
    }
}

/// The bytes to copy into 3D views' buffers, in order, and how many writes there are at `count`.
///
/// # Safety
///
/// `core` is null or a live core; `count` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_core_buffer_writes3d(core: *mut RuinCore, count: *mut usize) -> *const RuinBufferWrite3d {
    // SAFETY: the caller promises `core` is null or live, and `count` null or writable.
    unsafe {
        put(count, 0);
        with(core, std::ptr::null(), |c| {
            let Views { kept, writes, .. } = &mut c.views3d;
            writes.clear();
            writes.extend(kept.iter().flat_map(Passes3d::writes).map(|w| RuinBufferWrite3d {
                size: w.size,
                offset: w.offset,
                data: w.bytes.as_ptr(),
                len: w.bytes.len(),
                buffer: w.buffer,
                index: u32::from(w.index),
            }));
            put(count, writes.len());
            Ok(writes.as_ptr())
        })
    }
}

/// The ids of the buffers no 3D view draws with any more, and their count at `count`: let go of them once the frames that
/// drew with them are done. One may be an id the backend never made a buffer for.
///
/// # Safety
///
/// `core` is null or a live core; `count` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_core_buffer_drops3d(core: *mut RuinCore, count: *mut usize) -> *const u32 {
    // SAFETY: the caller promises `core` is null or live, and `count` null or writable.
    unsafe {
        put(count, 0);
        with(core, std::ptr::null(), |c| {
            let drops = c.views3d.kept.as_ref().map_or(&[][..], Passes3d::drops);
            put(count, drops.len());
            Ok(drops.as_ptr())
        })
    }
}

/// 3D views' shader sources, each with a NUL byte after it.
static SHADER: LazyLock<String> = LazyLock::new(|| joined(&[ruin::render::parts::VIEW3D, END]));
static SHADER_HLSL: LazyLock<String> = LazyLock::new(|| joined(&[ruin::__packed!("../shaders/ruin_view3d.hlsl"), END]));

/// The shader that draws 3D views, in WGSL, whole. Valid for as long as the library is loaded, and NUL-terminated.
#[unsafe(no_mangle)]
#[cfg_attr(abi, returns(forever), fails(never))]
pub extern "C" fn ruin_view3d_shader_wgsl() -> RuinStr {
    guard(RuinStr::EMPTY, || Ok(RuinStr::of_terminated(SHADER.as_str())))
}

/// The same in HLSL (`ruin_view3d.hlsl`), translated from the WGSL, so the two can't drift.
#[unsafe(no_mangle)]
#[cfg_attr(abi, returns(forever), fails(never))]
pub extern "C" fn ruin_view3d_shader_hlsl() -> RuinStr {
    guard(RuinStr::EMPTY, || Ok(RuinStr::of_terminated(SHADER_HLSL.as_str())))
}
