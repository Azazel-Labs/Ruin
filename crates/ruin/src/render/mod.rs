//! Ruin's render core: the draw data of a display list, for any GPU API.
//!
//! A [`RenderCore`] turns a [`DisplayList`] into compact instance records, one per fill, border, shadow or glyph,
//! drawn as instanced quads by one shader ([`SHADER`], in WGSL) whose fragment stage computes the same analytic
//! coverage as the CPU reference renderer ([`ruin::paint::cpu`]). Glyphs and vector paths are rasterized once, by
//! the CPU reference's rasterizer, into an atlas of coverage, so text matches it pixel for pixel. The atlas is a
//! texture array that grows a layer at a time as a frame's masks need, up to a budget
//! ([`RenderCore::set_atlas_budget`]); before it grows past its usual size, the pages of masks a frame doesn't draw are
//! let go of, least recently used first. A picture ([`Cmd::Image`]) has a texture of its own, just the size of the mip
//! level it draws from (see [`ruin::paint::cpu::image_sampling`]), let go of once nothing draws it; only those drawn
//! from 64 texels a side or less, icons and color emoji, share a second atlas, of RGBA8 texels. Both are held to one
//! budget ([`RenderCore::set_image_budget`]). A host's own texture is drawn from as it is. Opacity layers, masks and
//! rounded canvases draw into textures of their own and composite back.
//!
//! It owns no GPU objects. A backend (Ruin's wgpu renderer, or one for an engine's own renderer) owns nine
//! buffers, two atlas textures, the pictures' textures and the passes', and after each call that changes the draw data:
//!
//! 1. makes each [`Buffer`] at least [`RenderCore::capacity`] bytes, replacing a smaller one (its contents are
//!    written whole after any growth, so the new one can start empty), and the atlas texture, a 2D array of
//!    [`RenderCore::atlas_layers`] layers [`RenderCore::atlas_size`] texels square (R8 unorm). One replaced for
//!    another size starts empty, and the core sends every mask again; one with more layers of the same size starts
//!    with the old one's layers copied into its first ([`RenderCore::forget_glyphs`] before preparing the page again
//!    has them all sent instead, for an API that can't copy). A mask may be written over another the core let go of,
//!    and its texel of padding isn't written, so nothing may sample past a mask's own texels. And it makes the image atlas texture [`RenderCore::image_atlas_size`]
//!    texels square (RGBA8 unorm, not sRGB; one replaced starts empty, and the core sends every image again);
//! 2. lets go of the pictures' textures [`RenderCore::texture_drops`] names, makes and fills those of
//!    [`RenderCore::texture_writes`] (RGBA8 unorm, not sRGB, one level; or, for a host's key, takes the texture the host
//!    gave for it), copies [`RenderCore::atlas_writes`], [`RenderCore::image_writes`] and [`RenderCore::writes`] in
//!    order, then calls [`RenderCore::clear_writes`];
//! 3. after [`RenderCore::prepare`] (or a [`RenderCore::patch`] that returned `false`), makes a texture of
//!    each of [`RenderCore::targets`]' sizes, for the layer passes ([`Pass::target`]) to share;
//! 4. draws the targets from last to first, then the frame: deeper layers' textures come later, so a layer is
//!    finished before the pass that composites it. Each target is one render pass, cleared to transparent and
//!    drawn with the viewport its size, in which each of its passes draws scissored to its own rectangle
//!    ([`Pass::offset`], [`Pass::size`]) with its own uniforms, drawing [`RenderCore::draw_items`] (its items
//!    without the instances opaque ones drawn after them hide, and those they hide in part scissored to the rest,
//!    [`PassItem::Trimmed`]). The items of [`PassItem::Textured`] draw with that picture's texture bound beside the
//!    image atlas, as does a trimmed instance that has one ([`RenderCore::texture_of`]).
//!
//! Writes wait until then, so a backend may make several calls first: each write names its range of the core's
//! own copy, and is read when it's copied.
//!
//! # Bindings
//!
//! The shader's entry points are `vs` and `fs`; it draws a triangle strip of four vertices per instance, blended
//! with premultiplied alpha (`one`, `one - src alpha`) into a non-sRGB target (Ruin blends in sRGB, as browsers
//! do).
//!
//! - Vertex buffer 0: [`Buffer::Instances`], stepped per instance, [`INSTANCE_STRIDE`] bytes: `float32x4` at
//!   location 0 (offset 0) and `uint32x4` at location 1 (offset 16).
//! - Vertex buffer 1: [`Buffer::Colors`], stepped per instance, 4 bytes: `uint32` at location 2.
//! - Group 0: binding 0 is [`Buffer::Globals`], a uniform buffer bound [`GLOBALS_SIZE`] bytes at a time, at
//!   dynamic offset `pass * GLOBALS_STRIDE`; bindings 1, 2, 4 and 5 are the read-only storage buffers
//!   [`Buffer::Clips`], [`Buffer::Stops`], [`Buffer::Xforms`] and [`Buffer::Colds`]; binding 3 is the atlas
//!   (a 2D array float texture, whatever its layers) and binding 6 the image atlas (a 2D float texture: a 1 by 1 one
//!   will do until an image is written), both read unfiltered.
//! - Group 1: two 2D float textures read unfiltered, a layer's and a mask's: what [`PassItem::Layer`] and
//!   [`PassItem::Masked`] composite, and a 1 by 1 texture for each otherwise.
//! - Group 2: binding 0 is the 2D float texture of the picture that [`PassItem::Textured`] draws (an array of them in
//!   [`SHADER_BINDLESS`]), and binding 1 a sampler that filters linearly and clamps at the edges.
//!
//! [`Buffer::Effects`] and [`Buffer::EffectGlobals`] are for the pipeline that draws effects, [`ruin::fx::SHADER`].
//!
//! The root pass is loaded, or cleared to a backdrop of the host's own (its canvas color, [`RenderCore::canvas`],
//! is its first instance); the others are cleared to transparent.
mod atlas;
mod buffers;
mod build;
pub mod capture;
mod clip_animation;
mod cmd;
mod costs;
mod exact;
mod fallback;
mod filter;
mod filter_animation;
pub mod hdr;
pub(crate) mod heat;
mod host_animation;
mod image_batches;
mod letters;
mod lights;
mod moves;
mod occlusion;
mod overlay;
#[doc(hidden)]
pub mod parts;
mod passes;
mod passes3d;
mod patch;
mod path;
mod plain;
mod programs;
mod projection;
mod recorder;
mod records;
mod render_core;
mod report;
mod reuse;
mod saves;
pub mod shaders;
mod sheet;
mod shown;
mod stats;
mod strip;
mod textures;
mod tracks;
mod view3d;
mod world;
mod world_panel;

pub use atlas::*;
pub use buffers::*;
use build::*;
use clip_animation::*;
pub(crate) use costs::CostCounter;
pub use costs::*;
use exact::*;
pub use fallback::*;
use filter::*;
use filter_animation::*;
use host_animation::*;
pub use image_batches::{ImageBatches, TextureBatches, TextureSource};
pub use lights::LIGHTS_WIDTH;
pub(crate) use lights::Lights;
use moves::*;
pub use occlusion::Culled;
pub use overlay::*;
pub use passes::*;
pub use passes3d::*;
use plain::*;
use programs::Programs;
pub use recorder::*;
#[cfg(feature = "remote")]
pub(crate) use recorder::{read_report, write_report};
use records::*;
pub use render_core::*;
pub use report::*;
#[cfg(any(feature = "wgpu", feature = "wgpu-30"))]
pub(crate) use reuse::BUSY;
use reuse::Reuse;
pub use saves::SavedCapture;
pub(crate) use saves::Saves;
use shown::TextLimits;
pub use stats::*;
pub use textures::{ImageStats, TEXTURES_AT_ONCE, TextureInfo, TextureWrite};
pub(crate) use textures::{Sources, Textures};
pub use view3d::*;
pub use world::*;
pub use world_panel::*;

use crate::hash::{FastHasher, FastSet, SlimMap};
use std::hash::{Hash, Hasher};
use std::ops::Range;
use std::sync::Arc;

use crate::paint::cpu::{
    Emoji, EmojiAt, Emojis, GlyphMask, MaskScratch, Motion, Seen, WORLD_EM, WORLD_LEVELS, Xf, blur_mask, clip_key,
    clip_mask_with, field_at, glyph_mask_with, host_shape, image_sampling, level_sampling, path_mask_with, round_px,
    sampling_scales, snap_glyph, snap_glyph_at, snap_glyph_x, snap_glyph_y, snap_path,
};
use crate::paint::image::Image;
use crate::paint::vector::{self, MaskKey};
use crate::paint::{
    Brush, ClipPath, Cmd, Dash, DisplayList, DrawnIn, GlyphPos, ImageFilter, NodeId, Paint, RRect, Rgba8, Splice,
    Spread, Stop, Tile, fit, room, with_spare,
};
use crate::style::computed::BlendMode;
use crate::style::corner;
use crate::style::transition::{AnimatedValue, Easing, StepPosition, Track};
use crate::style::values::Color;
use crate::text::{FontId, GlyphSource, Shown, TextFields};

/// The paint shader, in WGSL: one pipeline draws everything. Translate it with a shader compiler (naga, Tint)
/// for a backend that doesn't take WGSL.
pub const SHADER: &str = concat!(
    include_str!("paint.wgsl"),
    include_str!("paths.wgsl"),
    include_str!("paint_wgpu.wgsl"),
    include_str!("picture_one.wgsl"),
    include_str!("blend_srgb.wgsl")
);
/// [`SHADER`] for a target that blends in linear light: `ruin_linear_blend` says so.
pub const SHADER_LINEAR: &str = concat!(
    include_str!("paint.wgsl"),
    include_str!("paths.wgsl"),
    include_str!("paint_wgpu.wgsl"),
    include_str!("picture_one.wgsl"),
    include_str!("blend_linear.wgsl")
);
/// [`SHADER`] for a GPU that binds many pictures' textures at once ([`RenderCore::set_textures_at_once`]): group 2 is an
/// array of [`TEXTURES_AT_ONCE`] of them.
pub const SHADER_BINDLESS: &str = concat!(
    "enable wgpu_binding_array;\n",
    include_str!("paint.wgsl"),
    include_str!("paths.wgsl"),
    include_str!("paint_wgpu.wgsl"),
    include_str!("picture_many.wgsl"),
    include_str!("blend_srgb.wgsl")
);
/// [`SHADER_BINDLESS`] for a target that blends in linear light.
pub const SHADER_BINDLESS_LINEAR: &str = concat!(
    "enable wgpu_binding_array;\n",
    include_str!("paint.wgsl"),
    include_str!("paths.wgsl"),
    include_str!("paint_wgpu.wgsl"),
    include_str!("picture_many.wgsl"),
    include_str!("blend_linear.wgsl")
);
/// The paint math alone, without bindings or entry points: [`SHADER`] is it and the wgpu renderer's bindings.
/// It reads its records through `ruin_*` accessors that whoever binds them defines (see paint_wgpu.wgsl).
pub const SHADER_CORE: &str = concat!(include_str!("paint.wgsl"), include_str!("paths.wgsl"));
/// The math that draws a page straight into a 3D scene (`Document::set_in_world`), after [`SHADER_CORE`]: it answers
/// `ruin_xform` and `ruin_clip` itself, and reads its records through `ruin_xform_record`, `ruin_clip_record`, `ruin_world`
/// ([`WorldView::record`]) and `ruin_world_depths` instead (docs/world.md). A scene is linear light, so `ruin_linear_blend`
/// says so.
pub const WORLD_CORE: &str = include_str!("world.wgsl");
/// [`SHADER_CORE`] and [`WORLD_CORE`] with the wgpu renderer's bindings.
pub const WORLD_SHADER: &str = concat!(
    include_str!("paint.wgsl"),
    include_str!("paths.wgsl"),
    include_str!("world.wgsl"),
    include_str!("world_wgpu.wgsl"),
    include_str!("picture_one.wgsl"),
    include_str!("blend_linear.wgsl")
);
/// [`WORLD_SHADER`] for a GPU that binds many pictures' textures at once, as [`SHADER_BINDLESS`] is.
pub const WORLD_SHADER_BINDLESS: &str = concat!(
    "enable wgpu_binding_array;\n",
    include_str!("paint.wgsl"),
    include_str!("paths.wgsl"),
    include_str!("world.wgsl"),
    include_str!("world_wgpu.wgsl"),
    include_str!("picture_many.wgsl"),
    include_str!("blend_linear.wgsl")
);

/// The bytes of one instance in [`Buffer::Instances`].
pub const INSTANCE_STRIDE: u64 = size_of::<Hot>() as u64;

/// The bytes of one pass's uniforms in [`Buffer::Globals`], as bound.
pub const GLOBALS_SIZE: u64 = size_of::<Globals>() as u64;

const FILL: u32 = 0;
/// How far from the page's origin, each way, the canvas color's instance reaches, in device pixels.
const CANVAS_REACH: f32 = 1048576.0;
const LINEAR: u32 = 1;
const RADIAL: u32 = 2;
const BORDER: u32 = 3;
const SHADOW: u32 = 4;
/// A sharp shadow whose radius binding constrains a child's seam fill to its parent.
const SEAM_UNDERLAY: u32 = 1;
const INSET: u32 = 5;
const GLYPH: u32 = 6;
const LAYER: u32 = 7;
const HOST: u32 = 8;
const MASKED: u32 = 9;
/// A [`MASKED`] composite's flag: its second layer is a copy of what's under it, which its layer mixes with by
/// the blend mode in the flags from [`MASKED_BLEND_SHIFT`] (paint.wgsl `blend_mixed`, cpu `mix::mixed`).
const MASKED_BLEND: u32 = 4;
const MASKED_BLEND_SHIFT: u32 = 8;
const CONIC: u32 = 10;
const IMAGE: u32 = 11;
/// One pass of a filter's blur, of the layer it's drawn with: along x, or along y with flag [`BLUR_DOWN`]
/// (`BLUR` in `paint.wgsl`).
const BLUR: u32 = 12;
/// A glyph drawn from its distance field in the image atlas (paint.wgsl `FIELD`).
const FIELD: u32 = 13;
/// A path covered exactly from its edges, by the program in the stops its `aux0.x` names (paint.wgsl `PATH`; see
/// `path.rs`).
const PATH: u32 = 14;
/// A [`BLUR`]'s flag: it blurs along y.
const BLUR_DOWN: u32 = 1;
/// A [`BLUR`]'s flag: it shrinks its layer by a whole factor, its param, along x (or y with [`BLUR_DOWN`])
/// through a tent filter, for a big blur to run at a fraction of the size (`filter.rs` `shrunk_blur`).
const BLUR_SHRINK: u32 = 2;
/// A [`BLUR`]'s flag: it grows its layer, shrunk by the factor its param holds, back to full size, bilinearly.
const BLUR_GROW: u32 = 4;
/// A [`BLUR`]'s flag: it's in one of the chains of passes an animated blur runs in, one for each level of
/// shrinking its sigma may take (`filter_animation.rs` `retained_blur`). Its param is the blur's sigma in page
/// pixels, and it draws only while that sigma's level ([`shrink_factor`], 1 for none) is its chain's, the factor
/// in the bits from [`BLUR_LEVEL_SHIFT`]: with [`BLUR_FLOOR`] also below it, and with [`BLUR_CEIL`] above. The
/// shader then takes the param its pass would have: the factor shrinking or growing, the sigma left to blur
/// shrunk ([`shrunk_sigma`]) otherwise (`gated_blur` in `paint.wgsl`).
const BLUR_GATED: u32 = 8;
const BLUR_FLOOR: u32 = 16;
const BLUR_CEIL: u32 = 32;
const BLUR_LEVEL_SHIFT: u32 = 8;
/// A [`LAYER`] composite's flag: its color goes through the matrix in the cold record its `stops` names (a
/// filter's; `LAYER_MATRIX` in `paint.wgsl`).
const LAYER_MATRIX: u32 = 1;
/// A [`LAYER`] composite's flag: its color goes through the tritone in the cold record after its matrix's, or in
/// the one its `stops` names when it has no [`LAYER_MATRIX`] (`LAYER_TRITONE` in `paint.wgsl`; see `filter.rs`
/// `tritone_cold`).
const LAYER_TRITONE: u32 = 16;
/// A [`LAYER`] composite's flag: it reads its pass through the projection in the cold record its `stops` names
/// (`LAYER_PROJECT` in `paint.wgsl`; see `projection.rs`).
const LAYER_PROJECT: u32 = 4;
/// A [`LAYER`] composite's flag: it reads a blur still shrunk by the factor in `aux1.x`, whose shrunk pixels
/// are `aux0`, growing it back bilinearly as [`BLUR_GROW`] does; `aux1.yz` (f32 bits) is the page pixel its
/// rectangle's corner shows when not moved (`LAYER_GROW` in `paint.wgsl`; `filter.rs` `layer_composite`).
const LAYER_GROW: u32 = 8;
/// An [`XformRecord`]'s `t.w` when it's a transform seen in perspective, its inverse whole (`PROJECTIVE` in
/// `paint.wgsl`).
const PROJECTIVE: f32 = 2.0;
/// A glyph with nothing but its atlas corner (a text glyph, or a solid path's mask), in the instance buffer only:
/// the shader draws it as a [`GLYPH`] (`BARE_GLYPH` in `paint.wgsl`).
const BARE_GLYPH: u32 = 16;
/// The bits of a [`Hot::kind`] that are the kind; above them is the transition the instance follows, if any (see
/// [`tag`]).
const KIND: u32 = 0xffff;
/// A border's flag, after its four dashed sides': every side is the instance's color (`ONE_COLOR` in
/// `paint.wgsl`), so recoloring it writes only that.
const ONE_COLOR: u32 = 16;
/// A border's flags, after that: its dotted sides, from top to left (`DOTTED` in `paint.wgsl`).
const DOTTED: u32 = 32;
// A gradient's flags in aux1.x: its stops repeat; it's drawn in a tile; the tile repeats across; and down.
const REPEATING: u32 = 1;
const TILED: u32 = 2;
const TILE_X: u32 = 4;
const TILE_Y: u32 = 8;
// Shared-edge flags for FILL/LINEAR/RADIAL/CONIC in aux1.x, above tiling flags.
const FILL_JOIN_TOP: u32 = 32;
const TILE_GAPS: u32 = 16;
/// A fill gradient's flag in aux1.x, after its joins: a ramp header and strip follow its stops ([`strip`]).
const GRADIENT_RAMP: u32 = 512;
/// An image's flags, in aux1.z: the nearest texel rather than four blended, and each axis that repeats.
const IMAGE_NEAREST: u32 = 1;
const IMAGE_REPEAT_X: u32 = 2;
const IMAGE_REPEAT_Y: u32 = 4;
/// An image's sides another meets edge to edge, after that, from top to left (`IMAGE_JOIN_TOP` in `paint.wgsl`).
const IMAGE_JOIN_TOP: u32 = 8;
/// A non-repeating tile ends inside its rounded shape.
const IMAGE_CUT: u32 = 128;
const IMAGE_GAPS: u32 = 256;
/// A pixelated image drawn bigger: its texels' squares span the drawn pixels in bits 16-23 across and 24-31 down
/// ([`ruin::paint::cpu::ImageSampling::pixelated`]).
const IMAGE_PIXELATED: u32 = 512;
/// An image that's a color glyph: as opaque as the instance's color, which transitions with its text's.
const IMAGE_GLYPH: u32 = 1024;
/// How an image's texels are read, for a texture that holds other than premultiplied sRGB-encoded colors
/// ([`ruin::paint::image::Texels`]): straight alpha, linear light, no alpha, one channel of gray.
const IMAGE_STRAIGHT: u32 = 2048;
const IMAGE_LINEAR: u32 = 4096;
const IMAGE_OPAQUE: u32 = 8192;
const IMAGE_GRAY: u32 = 16384;
/// A color glyph on a page in a 3D scene, its levels side by side in its texture ([`Emojis::in_world`]).
const IMAGE_LEVELS: u32 = 32768;
/// Side of the glyph atlas texture to start with, one layer of it: it grows a layer at a time, up to its budget (see
/// [`RenderCore::set_atlas_budget`]), and to a bigger side for a mask that needs one.
const ATLAS_SIZE: u32 = 2048;
/// The bytes the atlas of glyph and path masks may take to begin with (see [`RenderCore::set_atlas_budget`]): 64 MiB,
/// 16 layers 2048 texels square. Only a frame whose own masks need more than 16 MiB takes it past that.
pub const ATLAS_BUDGET: u64 = 1 << 26;
/// The bytes the atlas of glyph and path masks grows to before it lets go of masks a frame doesn't draw, 16 MiB, and
/// goes back to after a while of frames that need less.
const ATLAS_USUAL: u64 = 1 << 24;
/// The full builds in a row that would have fit in half of [`ATLAS_USUAL`] before a bigger atlas goes back to it.
const ATLAS_IDLE: u32 = 60;
/// Side of the image atlas texture to start with; it doubles when a page's icons don't fit, up to its share of the
/// pictures' budget.
const IMAGE_ATLAS_SIZE: u32 = 512;
/// The bytes of GPU memory pictures may take to begin with (see [`RenderCore::set_image_budget`]): 256 MiB, eight
/// pictures that fill a 4K screen.
pub const IMAGE_BUDGET: u64 = 1 << 28;

/// The side of the biggest atlas `bytes` holds, in whole pages: at least one, at most a `max`-texel texture's.
fn atlas_side(bytes: u64, max: u32) -> u32 {
    let side = bytes.isqrt().min(u64::from(max)) as u32;
    (side / PAGE).max(1) * PAGE
}

/// The side of the biggest layer an atlas of `bytes` of masks may have.
fn mask_side(bytes: u64, max: u32) -> u32 {
    atlas_side(bytes, max.min(ATLAS_LAYER_ROWS))
}

/// The most layers `side` texels square an atlas of `bytes` of masks may have: at least one.
fn mask_layers(bytes: u64, side: u32) -> u32 {
    (bytes / u64::from(side).pow(2)).clamp(1, u64::from(ATLAS_LAYERS)) as u32
}

/// Stride of the per-pass uniforms (the minimum uniform offset alignment WebGPU guarantees).
pub const GLOBALS_STRIDE: u64 = 256;

/// The texels a frame's layers may have to begin with (see [`RenderCore::set_layer_budget`]): 128 MiB of
/// RGBA8, four 4K frames' worth.
pub const LAYER_BUDGET: u64 = 1 << 25;

#[cfg(test)]
mod tests;
