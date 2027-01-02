//! The backend's contract: what the buffers hold, what the shader reads from them, and the numbers it reads.
//!
//! A backend owns nine buffers ([`RUIN_BUFFER_INSTANCES`] to [`RUIN_BUFFER_EFFECT_GLOBALS`]), an atlas texture,
//! an image atlas texture, pictures' textures and the layer passes' textures. After each `ruin_core_update` (and `ruin_core_set_view`, `ruin_core_set_time`)
//! it:
//!
//! 1. makes each buffer at least `ruin_core_capacity` bytes, replacing a smaller one (its contents are written
//!    whole after any growth, so the new one can start empty), and the atlas texture a 2D array of
//!    `ruin_core_atlas_layers` layers `ruin_core_atlas_size` texels square, R8 unorm (one replaced for another size
//!    starts empty, and the core sends every mask again; one with more layers of the same size starts with the old
//!    one's layers copied into its first), and, once `ruin_core_image_writes` has any, the image atlas texture `ruin_core_image_atlas_size` texels square, RGBA8
//!    unorm (likewise);
//! 2. copies `ruin_core_atlas_writes` (rows of `width` bytes, tightly packed, into layer `layer`), `ruin_core_image_writes` (rows of
//!    `width * 4` bytes) and `ruin_core_writes` in order (a later write may cover an earlier one), lets go of the
//!    textures `ruin_core_texture_drops` names once the GPU is done with them, makes and fills one for each of
//!    `ruin_core_texture_writes` (a picture bigger than an icon has a texture of its own; a write with a `key` is the
//!    host's own texture, used as it is; one with no pixels is a 3D view the backend draws, after
//!    `ruin_core_set_draws_3d`), then calls `ruin_core_clear_writes`;
//! 3. makes a texture of each of `ruin_core_targets`' sizes for the layer passes to draw into, in the target
//!    format, after any update that rebuilt the passes (it may simply do so whenever the sizes change);
//! 4. draws the targets from the last to the first, then its own target (target 0): each is one render pass,
//!    begun at its start even when all it holds is a host canvas, with the viewport the target's size from its
//!    top-left corner. A layer target is cleared to transparent (a backend that opens a target at its first draw
//!    must still clear it). Target 0 is loaded, so the page draws over what the engine drew there, or cleared to a
//!    backdrop of the host's own (white, as a browser's) when nothing is: the page's canvas color, when it has
//!    one, is pass 0's first instance, not a clear. In each, it draws the passes whose `target` it is (but not
//!    those whose `composited` is 2: a backdrop item draws those),
//!    from the last pass to the first (pass 0 is target 0's only pass), each with its globals at
//!    `globals_offset`, and, for layer targets, the scissor its rectangle (`offset`, `size`). A pass draws its
//!    items in order:
//!
//!    - [`RUIN_ITEM_INSTANCES`]: instances `first` to `end` of the paint pipeline, with a 1 by 1 texture as
//!      both the layer and the mask texture;
//!    - [`RUIN_ITEM_IMAGE`]: instances `first` to `end`, with the texture of id `texture`
//!      (`ruin_core_texture_writes`) as the picture. It's bound beside the image atlas, which stays;
//!    - [`RUIN_ITEM_LAYER`]: instance `first` alone, with pass `pass`'s target texture as the layer texture
//!      (skipped when that pass has no texture: it isn't composited);
//!    - [`RUIN_ITEM_MASKED`]: instance `first` alone, with pass `pass`'s target texture as the layer texture and
//!      pass `mask_pass`'s as the mask texture (a 1 by 1 transparent texture when it's [`RUIN_NO_PASS`] or
//!      wasn't composited);
//!    - [`RUIN_ITEM_HOST`]: the host's own drawing for canvas `index`, placed by `ruin_core_host_place`: the
//!      render pass is ended for it and begun again after, keeping what's drawn (load, not clear);
//!    - [`RUIN_ITEM_EFFECT`]: effect `index`'s shapes with the effect pipeline (below), placed
//!      by `ruin_core_effect_place`, then back to the paint pipeline and the pass's bindings and scissor;
//!    - [`RUIN_ITEM_BACKDROP`]: a backdrop filter, over all that's drawn in the target by then (the engine's
//!      drawing too). The render pass is ended (begun first if it wasn't, so a target that clears is cleared);
//!      the rectangle `ruin_core_backdrop_copy` gives for backdrop `index` is copied from this pass's target
//!      texture into pass `pass`'s texture (cleared to transparent first, unless the copy covers its rectangle);
//!      then passes `first_pass` to `end_pass` are drawn in order, each as a layer target is, a render pass of
//!      its own into its own texture; and the render pass is begun again, keeping what's drawn. A target that
//!      can't be copied from leaves the copy transparent: the glass shows nothing under it.
//!
//! The paint pipeline draws four vertices per instance, as a triangle strip, blended with premultiplied alpha (src
//! factor one, dst factor one minus src alpha, for color and alpha) into a non-sRGB RGBA target: Ruin blends in
//! sRGB, as browsers do, so the hardware mustn't convert. No depth or stencil. Its shader is math that reads
//! records through accessors ([`shaders`](crate::shaders)), and what each one reads is the contract:
//!
//! - the vertex math's `Instance`: `rect` and `head` from record `instance` of [`RUIN_BUFFER_INSTANCES`]
//!   ([`RuinInstance`], [`RUIN_INSTANCE_STRIDE`] bytes each), and `color` from [`RUIN_BUFFER_COLORS`]
//!   ([`RUIN_COLOR_STRIDE`] bytes each), with the vertex's number, 0 to 3;
//! - `ruin_globals()`: the pass's [`RuinGlobals`], [`RUIN_GLOBALS_SIZE`] bytes at its `globals_offset` in
//!   [`RUIN_BUFFER_GLOBALS`];
//! - `ruin_clip(i)`, `ruin_stop(i)`, `ruin_xform(i)` and `ruin_cold(i)`: record `i` of [`RUIN_BUFFER_CLIPS`],
//!   [`RUIN_BUFFER_STOPS`], [`RUIN_BUFFER_XFORMS`] and [`RUIN_BUFFER_COLDS`] ([`RuinClip`], [`RuinStop`],
//!   [`RuinXform`], [`RuinCold`]; the transition records that follow the colds are read as colds);
//! - `ruin_atlas(p)`: the red of texel (`p.x`, `p.y & 4095`) in layer `p.y >> 12` of the atlas
//!   ([`RUIN_ATLAS_LAYER_ROWS`]); `ruin_image(p, source)`: texel `p` of the image atlas (a 1 by 1
//!   texture before there's one) when `source` is 0, or else of the item's picture. A backend using
//!   `ruin_core_pass_items_batched` writes its resolved selector to `Varyings.tail.z`
//!   after `ruin_vertex`; IMAGE instances select their external source or the atlas,
//!   and FIELD glyphs always select the image atlas. The fragment accessor uses that
//!   selector with the backend's non-uniform texture indexing annotation;
//! - `ruin_picture(p, source)`: the item's picture at `p`, in texels, blended between the four around. The HLSL has
//!   one made of `ruin_image`, unless you define `RUIN_PICTURE` and your own, which samples the texture linearly once;
//! - `ruin_layer(p, source)` and `ruin_mask_layer(p)`: texel `p` of the item's layer and mask textures (above).
//!   Uniform backends ignore `source`. With `ruin_core_pass_items_bindless`, resolve
//!   `ruin_core_texture_sources` into the same primary selector in `Varyings.tail.z`:
//!   LAYER, BLUR and HOST select their source pass target, IMAGE its image, FIELD the
//!   atlas. MASKED keeps its per-draw layer selector and separate mask binding. The
//!   layer accessor also annotates non-uniform indexing. Neither selector changes
//!   pass order, target offsets or when a late backdrop pass is rendered.
//!
//! `ruin_fragment` draws every instance, and is big: slow to compile for some compilers, and to run on some GPUs. A
//! backend can make a pipeline of each of the smaller fragment functions instead (`ruin_plain_fragment`,
//! `ruin_page_fragment`, `ruin_path_fragment`, `ruin_filter_fragment`, `ruin_clipped_fragment` and
//! `ruin_clipped_filter_fragment`, all with the same vertex math and bindings), and draw an item's instances as the
//! runs `ruin_core_runs` cuts them into, each with the pipeline its [`RuinRun`] names. The frame is the same.
//!
//! Every texel is read whole, at an integer position inside its texture: no sampler, no filtering.
//!
//! The wgpu renderer binds them this way, and so do the WGSL shader's entry points and the HLSL bindings (a
//! register's number is the binding and its space the group):
//!
//! - Vertex buffer 0 is [`RUIN_BUFFER_INSTANCES`], stepped per instance: a `float32x4` at location
//!   [`RUIN_LOCATION_RECT`] (offset 0) and a `uint32x4` at [`RUIN_LOCATION_HEAD`] (offset 16). Vertex buffer 1
//!   is [`RUIN_BUFFER_COLORS`], stepped per instance: a `uint32` at [`RUIN_LOCATION_COLOR`]. In HLSL the
//!   locations are semantics `LOC0` to `LOC2`.
//! - Group [`RUIN_GROUP_PAINT`]: [`RUIN_BINDING_GLOBALS`] is [`RUIN_BUFFER_GLOBALS`], a uniform buffer bound
//!   [`RUIN_GLOBALS_SIZE`] bytes at a time at a dynamic offset; [`RUIN_BINDING_CLIPS`],
//!   [`RUIN_BINDING_STOPS`], [`RUIN_BINDING_XFORMS`] and [`RUIN_BINDING_COLDS`] are read-only storage buffers;
//!   [`RUIN_BINDING_ATLAS`] is the atlas, a 2D array float texture (an array even with one layer), and
//!   [`RUIN_BINDING_IMAGES`] the image atlas, a 2D float texture. The
//!   uniform and the storage buffers are read by both the vertex and the fragment stage; the textures only by
//!   the fragment stage.
//!   A core that keeps colors past white (`ruin_core_set_keeps_light`) has one more, [`RUIN_BINDING_LIGHTS`]: a word whose alpha
//!   is 1 names a color of that texture by its other 24 bits, and `ruin_light(i)` reads it, straight and sRGB-encoded, on
//!   past 1 along its curve.
//! - Group [`RUIN_GROUP_LAYER`]: [`RUIN_BINDING_LAYER`] and [`RUIN_BINDING_MASK_LAYER`], 2D float textures.
//! - Group [`RUIN_GROUP_PICTURE`]: [`RUIN_BINDING_PICTURE`], the 2D float texture of a [`RUIN_ITEM_IMAGE`]'s picture, and
//!   [`RUIN_BINDING_PICTURE_SAMPLER`], a sampler that filters linearly and clamps at the edges.
//!
//! The effect pipeline draws six vertices per instance, as a triangle list, blended as the paint pipeline is. Its
//! `Inst` is record `instance` of [`RUIN_BUFFER_EFFECTS`] ([`RuinFxInstance`], [`RUIN_FX_INSTANCE_STRIDE`]
//! bytes each), and `ruin_fx_globals()` is the effect's [`RuinFxGlobals`], [`RUIN_FX_GLOBALS_SIZE`] bytes at
//! its offset in [`RUIN_BUFFER_EFFECT_GLOBALS`]. With wgpu's binding: vertex buffer 0, stepped per instance, a
//! `uint32x4` at location 0 and four `float32x4` at locations 1 to 4; group 0's binding
//! [`RUIN_FX_BINDING_GLOBALS`] a uniform buffer at a dynamic offset.
//!
//! Both vertex shaders give clip space with +y up, as Direct3D, Metal and wgpu take it; Vulkan's has +y down, so a
//! Vulkan backend negates y in its entry point (the HLSL bindings do when `RUIN_CLIP_Y_DOWN` is defined) or
//! flips its viewport. A backend that draws on the CPU, as `examples/c/backend.h` does, reads the records below.
//!
//! The records' sizes are asserted in Rust and in the header; colors are straight-alpha RGBA8 packed in a
//! `uint32_t`, red in the low byte. Positions are in device pixels: CSS pixels times the scale, with page pixel
//! (0, 0) at the page's top-left corner.

#![cfg_attr(abi, values(RuinKind = RUIN_KIND_* !RUIN_KIND_MASK !RUIN_KIND_TRACK_SHIFT))]
#![cfg_attr(abi, values(RuinItemKind = RUIN_ITEM_*, RuinShading = RUIN_SHADING_*))]
#![cfg_attr(abi, flags(RuinBorderFlags = RUIN_BORDER_*, RuinGradientFlags = RUIN_GRADIENT_* RUIN_FILL_JOIN_TOP))]
#![cfg_attr(abi, flags(RuinBlurFlags = RUIN_BLUR_* !RUIN_BLUR_LEVEL_SHIFT))]
#![cfg_attr(abi, flags(RuinLayerFlags = RUIN_LAYER_* !RUIN_LAYER_BUDGET, RuinMaskedFlags = RUIN_MASKED_*))]
#![cfg_attr(abi, flags(RuinImageFlags = RUIN_IMAGE_* !RUIN_IMAGE_BUDGET))]
#![cfg_attr(abi, values(RuinTexelFormat = RUIN_TEXEL_*))]
#![cfg_attr(abi, flags(RuinTrackFlags = RUIN_TRACK_* !RUIN_TRACK_STRIDE !RUIN_TRACK_BORDER_SIDE_SHIFT))]

/// A buffer's number.
pub type RuinBuffer = u32;

/// The instances, [`RuinInstance`]s: vertex buffer 0 of the paint pipeline.
pub const RUIN_BUFFER_INSTANCES: RuinBuffer = 0;
/// Each instance's color: vertex buffer 1 of the paint pipeline.
pub const RUIN_BUFFER_COLORS: RuinBuffer = 1;
/// The rest of each instance that isn't a bare glyph ([`RuinCold`]), then the transitions' records
/// ([`RuinTrack`]): a storage buffer.
pub const RUIN_BUFFER_COLDS: RuinBuffer = 2;
/// Clip and fade records ([`RuinClip`]): a storage buffer.
pub const RUIN_BUFFER_CLIPS: RuinBuffer = 3;
/// Gradient stops ([`RuinStop`]): a storage buffer.
pub const RUIN_BUFFER_STOPS: RuinBuffer = 4;
/// Transform records ([`RuinXform`]): a storage buffer.
pub const RUIN_BUFFER_XFORMS: RuinBuffer = 5;
/// Each pass's uniforms ([`RuinGlobals`]), [`RUIN_GLOBALS_STRIDE`] bytes apart: a uniform buffer.
pub const RUIN_BUFFER_GLOBALS: RuinBuffer = 6;
/// The effects' shapes ([`RuinFxInstance`]): vertex buffer 0 of the effect pipeline.
pub const RUIN_BUFFER_EFFECTS: RuinBuffer = 7;
/// Each effect draw's uniforms ([`RuinFxGlobals`]), [`RUIN_GLOBALS_STRIDE`] bytes apart: a uniform buffer.
pub const RUIN_BUFFER_EFFECT_GLOBALS: RuinBuffer = 8;
/// How many buffers there are.
pub const RUIN_BUFFER_COUNT: u32 = 9;

/// The bytes of one [`RuinInstance`] in [`RUIN_BUFFER_INSTANCES`].
pub const RUIN_INSTANCE_STRIDE: u32 = 32;
/// The bytes of one color in [`RUIN_BUFFER_COLORS`].
pub const RUIN_COLOR_STRIDE: u32 = 4;
/// The bytes of one [`RuinCold`] in [`RUIN_BUFFER_COLDS`].
pub const RUIN_COLD_STRIDE: u32 = 64;
/// The bytes of one [`RuinTrack`], occupying two cold slots in [`RUIN_BUFFER_COLDS`].
pub const RUIN_TRACK_STRIDE: u32 = 128;
/// The bytes of one [`RuinClip`] in [`RUIN_BUFFER_CLIPS`].
pub const RUIN_CLIP_STRIDE: u32 = 64;
/// The bytes of one [`RuinStop`] in [`RUIN_BUFFER_STOPS`].
pub const RUIN_STOP_STRIDE: u32 = 8;
/// The bytes of one [`RuinXform`] in [`RUIN_BUFFER_XFORMS`].
pub const RUIN_XFORM_STRIDE: u32 = 64;
/// The bytes of one pass's uniforms ([`RuinGlobals`]), as bound.
pub const RUIN_GLOBALS_SIZE: u32 = 32;
/// How far apart the passes' uniforms are in [`RUIN_BUFFER_GLOBALS`], and the effect draws' in
/// [`RUIN_BUFFER_EFFECT_GLOBALS`], in bytes: the uniform offset alignment every GPU API allows.
pub const RUIN_GLOBALS_STRIDE: u32 = 256;
/// The bytes of one [`RuinFxInstance`] in [`RUIN_BUFFER_EFFECTS`].
pub const RUIN_FX_INSTANCE_STRIDE: u32 = 80;
/// The bytes of one effect draw's uniforms ([`RuinFxGlobals`]), as bound.
pub const RUIN_FX_GLOBALS_SIZE: u32 = 32;
/// Vertices drawn per instance by the paint pipeline, a triangle strip.
pub const RUIN_VERTICES_PER_INSTANCE: u32 = 4;
/// An instance range may be drawn with these vertices instead, from [`RUIN_RING_FIRST_VERTEX`]: a strip around
/// what a border or a box shadow leaves untouched inside it, so it isn't shaded; other instances draw their quad
/// with them. Drawing four from 0 draws the same pixels.
pub const RUIN_RING_VERTICES: u32 = 10;
/// The first vertex of a ring draw ([`RUIN_RING_VERTICES`]).
pub const RUIN_RING_FIRST_VERTEX: u32 = 4;
/// Vertices drawn per instance by the effect pipeline, a triangle list.
pub const RUIN_FX_VERTICES_PER_INSTANCE: u32 = 6;

/// The bytes the atlas may take to begin with (see `ruin_core_set_atlas_budget`): 64 MiB, 16 layers 2048 texels
/// square.
pub const RUIN_ATLAS_BUDGET: u64 = 1 << 26;
/// The bytes pictures may take on the GPU to begin with (see `ruin_core_set_image_budget`): 256 MiB.
pub const RUIN_IMAGE_BUDGET: u64 = 1 << 28;
/// The texels a frame's layers may have to begin with (see `ruin_core_set_layer_budget`).
pub const RUIN_LAYER_BUDGET: u64 = 1 << 25;
/// The side of an atlas page in texels: the atlas grows, and lets masks go, a page at a time.
pub const RUIN_ATLAS_PAGE: u32 = 256;
/// The rows of a mask's `v` that are a layer of the atlas' array, whatever the texture's side: texel (u, v) of a record's
/// atlas corner is (u, v % 4096) in layer v / 4096.
pub const RUIN_ATLAS_LAYER_ROWS: u32 = 4096;

/// The paint shader's bind group of buffers and the atlas.
pub const RUIN_GROUP_PAINT: u32 = 0;
/// The paint shader's bind group of the textures a composite reads.
pub const RUIN_GROUP_LAYER: u32 = 1;
/// The paint shader's bind group of the picture a [`RUIN_ITEM_IMAGE`] draws.
pub const RUIN_GROUP_PICTURE: u32 = 2;
/// [`RUIN_BUFFER_GLOBALS`]' binding: a uniform buffer with a dynamic offset.
pub const RUIN_BINDING_GLOBALS: u32 = 0;
/// [`RUIN_BUFFER_CLIPS`]' binding: a read-only storage buffer.
pub const RUIN_BINDING_CLIPS: u32 = 1;
/// [`RUIN_BUFFER_STOPS`]' binding: a read-only storage buffer.
pub const RUIN_BINDING_STOPS: u32 = 2;
/// The atlas' binding: a 2D array float texture (R8 unorm), read with `textureLoad`.
pub const RUIN_BINDING_ATLAS: u32 = 3;
/// [`RUIN_BUFFER_XFORMS`]' binding: a read-only storage buffer.
pub const RUIN_BINDING_XFORMS: u32 = 4;
/// [`RUIN_BUFFER_COLDS`]' binding: a read-only storage buffer.
pub const RUIN_BINDING_COLDS: u32 = 5;
/// The image atlas' binding: a 2D float texture (RGBA8 unorm), read with `textureLoad`.
pub const RUIN_BINDING_IMAGES: u32 = 6;
/// The binding of the colors past white (`ruin_core_lights`), for a core that keeps them: a 2D float texture (RGBA32
/// float, unfilterable), [`RUIN_LIGHTS_WIDTH`] texels wide, read with `textureLoad` by both stages.
pub const RUIN_BINDING_LIGHTS: u32 = 7;
/// The colors in a row of the texture at [`RUIN_BINDING_LIGHTS`].
pub const RUIN_LIGHTS_WIDTH: u32 = 256;
/// In [`RUIN_GROUP_LAYER`]: the texture a composite draws (a layer's, what a mask masks, a rounded canvas').
pub const RUIN_BINDING_LAYER: u32 = 0;
/// In [`RUIN_GROUP_LAYER`]: the mask's texture, for [`RUIN_ITEM_MASKED`].
pub const RUIN_BINDING_MASK_LAYER: u32 = 1;
/// In [`RUIN_GROUP_PICTURE`]: the picture's texture, a 2D float texture that can be filtered.
pub const RUIN_BINDING_PICTURE: u32 = 0;
/// In [`RUIN_GROUP_PICTURE`]: the sampler the picture is read with, which filters linearly and clamps at the edges.
pub const RUIN_BINDING_PICTURE_SAMPLER: u32 = 1;
/// The effect shader's binding of [`RUIN_BUFFER_EFFECT_GLOBALS`], in group 0: a uniform buffer with a dynamic
/// offset.
pub const RUIN_FX_BINDING_GLOBALS: u32 = 0;
/// The vertex location of [`RuinInstance::rect`], a `float32x4` at offset 0.
pub const RUIN_LOCATION_RECT: u32 = 0;
/// The vertex location of [`RuinInstance::kind`] to [`RuinInstance::more`], a `uint32x4` at offset 16.
pub const RUIN_LOCATION_HEAD: u32 = 1;
/// The vertex location of an instance's color, a `uint32` from vertex buffer 1.
pub const RUIN_LOCATION_COLOR: u32 = 2;

/// A rectangle, rounded by [`RuinCold::radii`], filled with the instance's color.
pub const RUIN_KIND_FILL: u32 = 0;
/// A rounded rectangle filled with a linear gradient: [`RuinCold::aux0`] is its start (x, y) and end (z, w).
pub const RUIN_KIND_LINEAR: u32 = 1;
/// A rounded rectangle filled with a radial gradient: [`RuinCold::aux0`] is its center (x, y) and radii (z, w).
pub const RUIN_KIND_RADIAL: u32 = 2;
/// A rounded rectangle's border: [`RuinCold::aux0`] is its widths (top, right, bottom, left).
pub const RUIN_KIND_BORDER: u32 = 3;
/// A box shadow outside a rounded rectangle.
pub const RUIN_KIND_SHADOW: u32 = 4;
/// An inset box shadow.
pub const RUIN_KIND_INSET: u32 = 5;
/// A glyph or path mask from the atlas, with a cold record (it has a transform's filtering or a gradient).
pub const RUIN_KIND_GLYPH: u32 = 6;
/// A layer's composite: its texture, faded by [`RuinCold::param`], and with [`RUIN_LAYER_MATRIX`] in
/// [`RuinCold::flags`] run through the color matrix in cold record [`RuinCold::stops`].
pub const RUIN_KIND_LAYER: u32 = 7;
/// A canvas the host drew into a texture of its own, composited with its rounded shape.
pub const RUIN_KIND_HOST: u32 = 8;
/// What a mask masks, composited through the mask.
pub const RUIN_KIND_MASKED: u32 = 9;
/// A rounded rectangle filled with a conic gradient: [`RuinCold::aux0`] is its center (x, y) and start angle (z,
/// radians clockwise from up), with horizontal-to-vertical stretch in w (1 for an undistorted gradient).
pub const RUIN_KIND_CONIC: u32 = 10;
/// A rounded rectangle filled with an image level from the image atlas, or, when [`RuinCold::tracks`] isn't 0, from the
/// picture's texture of that id (`ruin_core_texture_writes`). [`RuinCold::aux0`] is the image's tile:
/// its origin (x, y) and texels per pixel (z, w); [`RuinCold::aux1`] is the level's top-left texel in the image
/// atlas (u in the low 16 bits, v in the high), its size (width low, height high), and its flags
/// ([`RUIN_IMAGE_NEAREST`] and the rest). A texel is `floor((p - origin) * texels)` for the nearest, or
/// bilinear between the four around `(p - origin) * texels - 0.5`; clamped to the level, or wrapped on an axis that
/// repeats.
pub const RUIN_KIND_IMAGE: u32 = 11;
/// One pass of a filter's Gaussian blur over the layer texture, along x, or along y with [`RUIN_BLUR_DOWN`] in
/// [`RuinCold::flags`]: sigma in [`RuinCold::param`] (in device pixels), the blurred pass' rectangle on the page
/// in [`RuinCold::aux0`] (x, y, width, height; reads outside it are transparent) and its top-left texel in
/// [`RuinCold::radii`] x, y. Taps run from `-r` to `r`, `r = min(ceil(3 * sigma), 512)`, weighted
/// `exp(-i * i / (2 * sigma * sigma))` and divided by their sum. A big blur runs at a fraction of the size: two
/// with [`RUIN_BLUR_SHRINK`] shrink the layer along x and then y, the blur runs in passes whose rectangles are in
/// shrunk pixels, and the composite that reads it grows it back ([`RUIN_LAYER_GROW`]), or one with
/// [`RUIN_BLUR_GROW`] does; the factor is in [`RuinCold::param`]. An animated blur's passes are gated
/// ([`RUIN_BLUR_GATED`]).
pub const RUIN_KIND_BLUR: u32 = 12;
/// A glyph of big or scaled text, drawn from its multi-channel signed distance field in the image atlas:
/// [`RuinCold::aux1`] is the field's top-left texel (u in the low 16 bits, v in the high) and its size (width
/// low, height high), and [`RuinCold::aux0`] z its texels to a pixel of the instance's rectangle. The field is
/// sampled bilinearly at `(p - rect.xy) * aux0.z - 0.5`, clamped to its edge texels; `d` is the median of red,
/// green and blue, less 0.5, and the coverage `clamp(d * 8 * s / aux0.z + 0.5, 0, 1)`, where `s` is how much the
/// instance's transform scales distances (1 for none). The color is the instance's.
pub const RUIN_KIND_FIELD: u32 = 13;
/// A path covered exactly from its edges: its program is in [`RUIN_BUFFER_STOPS`] from stop [`RuinCold::aux0`]
/// x, with room for aux0 y stops, and the shader's `path_coverage` (in `ruin_shader_wgsl`) evaluates it at the
/// pixel's center in the instance's coordinates. Its paint is a glyph's: the instance's color, or a gradient as
/// [`RUIN_KIND_GLYPH`] has it.
pub const RUIN_KIND_PATH: u32 = 14;
/// A glyph with nothing but its atlas corner, in [`RuinInstance::more`], and no cold record: most of what a page
/// draws.
pub const RUIN_KIND_BARE_GLYPH: u32 = 16;
/// The bits of [`RuinInstance::kind`] that are the kind.
pub const RUIN_KIND_MASK: u32 = 0xffff;
/// The shift of the transition in [`RuinInstance::kind`]'s high bits.
pub const RUIN_KIND_TRACK_SHIFT: u32 = 16;

/// A border's [`RuinCold::flags`]: side `s` (0 top, 1 right, 2 bottom, 3 left) is dashed when bit
/// `RUIN_BORDER_DASHED << s` is set.
pub const RUIN_BORDER_DASHED: u32 = 1;
/// A border's [`RuinCold::flags`]: every side is the instance's color, not its own in [`RuinCold::aux1`].
pub const RUIN_BORDER_ONE_COLOR: u32 = 16;
/// A border's [`RuinCold::flags`]: side `s` is dotted when bit `RUIN_BORDER_DOTTED << s` is set.
pub const RUIN_BORDER_DOTTED: u32 = 32;
/// A gradient's flag in `aux1[0]`: its stops repeat.
pub const RUIN_GRADIENT_REPEATING: u32 = 1;
/// A gradient's flag in `aux1[0]`: it's drawn in a tile, whose origin is in `aux1[1]` and `aux1[2]`, width in
/// `aux1[3]` (f32 bits) and height in [`RuinCold::param`].
pub const RUIN_GRADIENT_TILED: u32 = 2;
/// A gradient's flag in `aux1[0]`: its tile repeats across.
pub const RUIN_GRADIENT_TILE_X: u32 = 4;
/// A gradient's flag in `aux1[0]`: its tile repeats down.
pub const RUIN_GRADIENT_TILE_Y: u32 = 8;
/// A gradient's flag in `aux1[0]`: a second cold record immediately follows its own. That
/// record's `radii[0..2]` hold the empty distances between repeating tiles, in local coordinates;
/// the other words are zero. Ordinary backgrounds and glyphs do not allocate this record.
pub const RUIN_GRADIENT_TILE_GAPS: u32 = 16;
/// FILL/LINEAR/RADIAL/CONIC aux1.x: shared top edge; shift left by 1/2/3 for right/bottom/left.
/// Joined edges use a half-open partition instead of independently antialiasing both pieces.
pub const RUIN_FILL_JOIN_TOP: u32 = 32;
/// A gradient's flag in `aux1[0]` (LINEAR, RADIAL and CONIC), above the shared-edge flags: a ramp header follows
/// its stops in [`RUIN_BUFFER_STOPS`] (see [`RuinStop`]). The shared shader reads it; nothing else needs to.
pub const RUIN_GRADIENT_RAMP: u32 = 512;
/// A blur's [`RuinCold::flags`]: it blurs along y, not x.
pub const RUIN_BLUR_DOWN: u32 = 1;
/// A blur's [`RuinCold::flags`]: it shrinks the layer by the whole factor `f` in [`RuinCold::param`] along x
/// instead, or along y with [`RUIN_BLUR_DOWN`]. Its rectangle is in pixels shrunk along that axis (pixel `i`
/// covers `f i` to `f (i + 1)`), the layer's in [`RuinCold::aux0`] in the layer's own pixels. Each of the `2f`
/// layer pixels around a shrunk pixel's center along the axis counts `(f - |d|) / f²`, `d` its center's distance
/// from there.
pub const RUIN_BLUR_SHRINK: u32 = 2;
/// A blur's [`RuinCold::flags`]: it grows a layer shrunk by the factor `f` in [`RuinCold::param`] back
/// instead, bilinearly between the four shrunk pixels around `(p + 0.5) / f - 0.5`; the layer's rectangle in
/// [`RuinCold::aux0`] is in shrunk pixels.
pub const RUIN_BLUR_GROW: u32 = 4;
/// A blur's [`RuinCold::flags`]: it's in one of the chains of passes an animated blur runs in, one for each
/// level of shrinking its sigma may take. [`RuinCold::param`] is then the blur's sigma in page pixels, and the
/// vertex shader draws it only while that sigma's level is its chain's, the factor in the bits from
/// [`RUIN_BLUR_LEVEL_SHIFT`] (1 for none): with [`RUIN_BLUR_FLOOR`] also when the level is below it, with
/// [`RUIN_BLUR_CEIL`] when above. A sigma's level is 1 below 4 or above `512 / 3`, 8 from 32, 4 from 14 and 2
/// otherwise. While it draws, its param is what its pass needs: the sigma itself at level 1, the factor `f` with
/// [`RUIN_BLUR_SHRINK`] or [`RUIN_BLUR_GROW`], and otherwise the sigma left to blur shrunk,
/// `sqrt(max(sigma² / f² - 1 / 3 - 1 / (6 f²), 0))`.
pub const RUIN_BLUR_GATED: u32 = 8;
/// A gated blur's [`RuinCold::flags`] ([`RUIN_BLUR_GATED`]): it also draws when its sigma's level is below its
/// chain's.
pub const RUIN_BLUR_FLOOR: u32 = 16;
/// A gated blur's [`RuinCold::flags`] ([`RUIN_BLUR_GATED`]): it also draws when its sigma's level is above its
/// chain's.
pub const RUIN_BLUR_CEIL: u32 = 32;
/// The shift of a gated blur's chain factor in its [`RuinCold::flags`] (8 bits).
pub const RUIN_BLUR_LEVEL_SHIFT: u32 = 8;
/// A layer composite's [`RuinCold::flags`]: its texel (premultiplied) is multiplied by the 4x4 color matrix in
/// cold record [`RuinCold::stops`], whose rows are that record's `radii`, `aux0`, `aux1` (f32 bits) and its last
/// four words (`param` and the f32 bits of `stops`, `tracks`, `flags`), then clamped (alpha to 0..1, color to
/// 0..alpha).
pub const RUIN_LAYER_MATRIX: u32 = 1;
/// A layer composite uses its texture's alpha tinted by its instance color, instead of its color matrix.
pub const RUIN_LAYER_TINT: u32 = 2;
/// A layer composite's [`RuinCold::flags`]: its texture holds a blur still shrunk by the factor `f` in
/// `aux1[0]`, over the shrunk pixels in [`RuinCold::aux0`] (x, y, width, height; reads outside it are
/// transparent), and it grows it back as [`RUIN_BLUR_GROW`] does: page pixel `p` shows the blur's page pixel
/// `q = p - rect.xy + (aux1[1], aux1[2])` (f32 bits), bilinearly between the four shrunk pixels around
/// `(q + 0.5) / f - 0.5`. Its other flags, param and clip apply as to any composite.
pub const RUIN_LAYER_GROW: u32 = 8;
/// A layer composite's [`RuinCold::flags`]: its texel (premultiplied, after any [`RUIN_LAYER_MATRIX`]) goes
/// through a tritone, in the cold record after the matrix's, or in [`RuinCold::stops`] when there's no matrix.
/// The record holds the dark color and the blend in `radii`, the midtone in `aux0` (its first three) and the bright
/// color in `aux1` (f32 bits, its first three). With `a` the texel's alpha and `l` the luminance (0.2126 r +
/// 0.7152 g + 0.0722 b) of its straight color, clamped to 0..1, the tone is the dark color mixed `2l` of the way to
/// the midtone below a half, or the midtone mixed `2l - 1` of the way to the bright color from a half; the texel
/// becomes the tone times `a` mixed the blend of the way back to the texel, clamped to 0..`a`, with alpha `a` (a
/// texel with no alpha stays transparent).
pub const RUIN_LAYER_TRITONE: u32 = 16;
/// A masked composite's [`RuinCold::flags`]: the mask shows by its luminance, not its alpha.
pub const RUIN_MASKED_LUMINANCE: u32 = 1;
/// A masked composite's [`RuinCold::flags`]: the mask is inverted.
pub const RUIN_MASKED_INVERTED: u32 = 2;
/// A clip record's [`RuinClip::flags`]: it fades what's drawn in it by its opacity, in `rect[0]`, instead of
/// clipping. A clip that can't cut anything drawn in it (its edges on whole pixels, wherever what's in it is cut to
/// its bounds) has it too, with bit 4 beside it: a shader passes it over as it does a fade's, and no instance's
/// fades lead to it.
pub const RUIN_CLIP_FADES: u32 = 1;
/// An image's flag in `aux1[2]`: it samples the nearest texel, not bilinear.
pub const RUIN_IMAGE_NEAREST: u32 = 1;
/// An image's flag in `aux1[2]`: it repeats across.
pub const RUIN_IMAGE_REPEAT_X: u32 = 2;
/// An image's flag in `aux1[2]`: it repeats down.
pub const RUIN_IMAGE_REPEAT_Y: u32 = 4;
/// An image's flag in `aux1[2]`: another image meets its top side edge to edge, each pixel there wholly the one's
/// its center is in. Its right, bottom and left sides' flags follow, each the one before shifted left by one.
pub const RUIN_IMAGE_JOIN_TOP: u32 = 8;
/// An image's flag in `aux1[2]`: cut non-repeating tile edges that end inside its rounded shape.
/// Tile size is the packed region size in `aux1[1]` divided by `aux0.zw`; shared outer edges are antialiased once.
pub const RUIN_IMAGE_CUT: u32 = 128;
/// An image's flag in `aux1[2]`: it's pixel art drawn bigger, each texel a square a whole number of pixels wide,
/// `kx` across in bits 16-23 and `ky` down in bits 24-31. On each axis, with `q = u * k - 0.5` (`u` being
/// `(p - origin) * texels`), `i = floor(q)` and `t = floor(i / k)`, bilinear blending starts from `t + (q - i)` when
/// `i + 1 == k * (t + 1)` (the last pixel of a square) and from `t` otherwise, rather than from `u - 0.5`.
pub const RUIN_IMAGE_PIXELATED: u32 = 512;
/// An image's flag in `aux1[2]`: it's a glyph its font draws in its own colors (an emoji), as opaque as the
/// instance's color, whose alpha goes in place of the tint's.
pub const RUIN_IMAGE_GLYPH: u32 = 1024;
/// An image's flag in `aux1[2]`: the following cold record's `radii[0..2]` are its tile gaps,
/// as for [`RUIN_GRADIENT_TILE_GAPS`]. Spaced axes clamp image texels at each copy's edge.
pub const RUIN_IMAGE_GAPS: u32 = 256;
/// An image's flag in `aux1[2]`: its texels' colors aren't multiplied by their alpha yet.
pub const RUIN_IMAGE_STRAIGHT: u32 = 2048;
/// An image's flag in `aux1[2]`: its texels are linear light, as an sRGB texture is read.
pub const RUIN_IMAGE_LINEAR: u32 = 4096;
/// An image's flag in `aux1[2]`: its texels' alpha is 1, whatever they hold.
pub const RUIN_IMAGE_OPAQUE: u32 = 8192;
/// An image's flag in `aux1[2]`: its texels are gray, as red says.
pub const RUIN_IMAGE_GRAY: u32 = 16384;
/// An image's flag in `aux1[2]`, beside [`RUIN_IMAGE_GLYPH`] on a page in a 3D scene: its texture holds the glyph 7 times.
/// The biggest, whose size `aux1[1]` packs, is at the left; each other is half as big as the one before, down the
/// right of it: with that size `(w, h)`, copy `k` is `(w >> k, h >> k)` from `(w, h - (h >> (k - 1)))`. Each pixel reads the
/// two copies nearest to how big it sees the glyph (`world_glyph` in the paint shader).
pub const RUIN_IMAGE_LEVELS: u32 = 32768;

/// What a picture's texture is made of ([`RuinTextureWrite`](crate::render::RuinTextureWrite)): RGBA8 unorm.
pub const RUIN_TEXEL_RGBA8: u32 = 0;
/// BC1 blocks, 8 bytes each. Every block format is read as unorm, not sRGB.
pub const RUIN_TEXEL_BC1: u32 = 1;
/// BC2 blocks, 16 bytes each.
pub const RUIN_TEXEL_BC2: u32 = 2;
/// BC3 blocks, 16 bytes each.
pub const RUIN_TEXEL_BC3: u32 = 3;
/// BC4 blocks, 8 bytes each: one channel, red.
pub const RUIN_TEXEL_BC4: u32 = 4;
/// BC5 blocks, 16 bytes each: two channels, red and green.
pub const RUIN_TEXEL_BC5: u32 = 5;
/// BC6H blocks, 16 bytes each: half-float light, none below 0.
pub const RUIN_TEXEL_BC6H: u32 = 6;
/// BC7 blocks, 16 bytes each.
pub const RUIN_TEXEL_BC7: u32 = 7;
/// RGBA16F, half floats, 8 bytes each: a picture brighter than white, premultiplied and sRGB-encoded on past 1. Only a
/// core that keeps light (`ruin_core_set_keeps_light`) has one.
pub const RUIN_TEXEL_RGBA16F: u32 = 16;
/// A sharp shadow's flag in `flags`: fills a child's seam against its parent's border.
/// Its radius binding stores the parent's inner bound rectangle in `to` and the
/// child's unconstrained corner radii in `extra_from`, both as f32 bits.
pub const RUIN_SHADOW_SEAM_UNDERLAY: u32 = 1;
/// A transition record's flag in `head[0]`: it's a keyframe animation.
pub const RUIN_TRACK_ANIMATION: u32 = 1 << 16;
/// A corner-radius track's flag in [`RuinTrack::head`]`[0]`.
pub const RUIN_TRACK_RADIUS: u32 = 1 << 17;
/// A linked command binding: `head[1]` is its track, `head[2]` its next binding (0 ends), `from` the base box.
/// For host/effect radius bindings, `to` is the local shape's rectangle and `head[3]` its radius scale as f32 bits.
/// For seam underlays, see [`RUIN_SHADOW_SEAM_UNDERLAY`].
pub const RUIN_TRACK_BINDING: u32 = 1 << 18;
/// A shadow track: geometry in `from`/`to`, color and presence/inset flags in `extra_from`/`extra_to`.
pub const RUIN_TRACK_SHADOW: u32 = 1 << 19;
/// A discrete segment: eased progress below 0.5 draws the start, otherwise the end.
pub const RUIN_TRACK_DISCRETE: u32 = 1 << 20;
/// Filter-pass geometry: `from`/`to` hold sigma, x offset and y offset as f32 bits.
pub const RUIN_TRACK_FILTER: u32 = 1 << 21;
/// A filter track also colors a shadow-only layer from packed colors in `extra_from[0]`/`extra_to[0]`.
pub const RUIN_TRACK_FILTER_TINT: u32 = 1 << 22;
/// A color track changes only one border side. Its color is repeated in `from`/`to`;
/// the side index (top, right, bottom, left) occupies two bits at RUIN_TRACK_BORDER_SIDE_SHIFT.
pub const RUIN_TRACK_BORDER_COLOR: u32 = 1 << 23;
pub const RUIN_TRACK_BORDER_SIDE_SHIFT: u32 = 24;

/// What every instance has, in [`RUIN_BUFFER_INSTANCES`]: 32 bytes. Its color is in [`RUIN_BUFFER_COLORS`], at
/// the same index; the rest of it, unless it's a bare glyph, is cold record `more`.
///
/// The paint shader draws it over the device pixels its rectangle (padded by a shadow's blur, through its
/// transform) may touch inside its clips' bounds, out to whole pixels; a pixel's coverage is worked out at its
/// top-left corner `p`, the pixel's position in the target plus [`RuinGlobals::origin`].
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RuinInstance {
    /// Its rectangle in its transform's coordinates: x, y, width, height. A glyph's is its mask's: its top-left
    /// device pixel and size.
    pub rect: [f32; 4],
    /// Its kind ([`RUIN_KIND_FILL`] and the rest) in the low 16 bits, and in the high 16 the transition it
    /// follows: its record after [`RuinGlobals::tracks`], or 0 for none. A transition sets a layer's opacity, a
    /// border's colors or anything else's color from the time.
    pub kind: u32,
    /// The clip record it's drawn in ([`RuinClip`]), 0 for none: its coverage is multiplied by that clip's and its
    /// parents', and its alpha by the fades they're in.
    pub clip: u32,
    /// The transform record it's drawn through ([`RuinXform`]), 0 for the identity.
    pub transform: u32,
    /// A bare glyph's atlas corner, u in the low 16 bits and v in the high; for any other kind, its cold record
    /// in [`RUIN_BUFFER_COLDS`] (record 0 is all zeros).
    pub more: u32,
}

/// The rest of an instance that isn't a bare glyph, in [`RUIN_BUFFER_COLDS`]: 64 bytes. What each field means
/// depends on the instance's kind.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RuinCold {
    /// The corner radii: top left, top right, bottom right, bottom left. A corner is a circle's, at most half the
    /// rectangle's shorter side, or, negative, an ellipse's, with two lengths in the float's bits: across, bits 16 to
    /// 30 less 128, and down, bits 0 to 13, both in units of 4 to the power of bits 14 and 15, over 64, pixels. A layer's, a blur's or a masked composite's are where its texture's rectangle starts: the
    /// layer's top-left texel in x, y and, for a masked composite, the mask's in z, w. A glyph painted with a
    /// path gradient has the matrix to the gradient's unit space here, its translation in `aux0` z, w.
    pub radii: [f32; 4],
    /// By kind: a gradient's geometry (see its kind); a border's widths (top, right, bottom, left); a shadow's
    /// box, which it isn't drawn inside (outset) or casts from (inset), as x, y, width, height; a glyph's atlas
    /// corner in x, y; a masked composite's mask rectangle on the page (x, y, width, height); a host canvas'
    /// texture position on the page in x, y.
    pub aux0: [f32; 4],
    /// By kind: a gradient's flags ([`RUIN_GRADIENT_REPEATING`] and the rest) in x and its tile in y, z, w; a
    /// border's side colors (top, right, bottom, left); a shadow's box radii (f32 bits); a path gradient's focal
    /// point in x, y (f32 bits), whether it's radial in z and its spread in w (0 pad, 1 reflect, 2 repeat).
    pub aux1: [u32; 4],
    /// By kind: a shadow's or a blur's sigma; a layer's or masked composite's opacity; a tiled gradient's tile
    /// height.
    pub param: f32,
    /// A gradient's first stop in [`RUIN_BUFFER_STOPS`]; a [`RUIN_LAYER_MATRIX`] composite's matrix record.
    pub stops: u32,
    /// Reserved: 0.
    pub tracks: u32,
    /// By kind: a gradient's stop count; a border's [`RUIN_BORDER_DASHED`], [`RUIN_BORDER_ONE_COLOR`] and
    /// [`RUIN_BORDER_DOTTED`] bits; a glyph's path gradient stop count (0 for a solid glyph); a masked
    /// composite's [`RUIN_MASKED_LUMINANCE`] and [`RUIN_MASKED_INVERTED`]; a layer composite's
    /// [`RUIN_LAYER_MATRIX`] or [`RUIN_LAYER_GROW`]; a blur's [`RUIN_BLUR_DOWN`], [`RUIN_BLUR_SHRINK`],
    /// [`RUIN_BLUR_GROW`] or [`RUIN_BLUR_GATED`] and its level.
    pub flags: u32,
}

/// A running transition or keyframe animation, in [`RUIN_BUFFER_COLDS`] from record [`RuinGlobals::tracks`]
/// on: 128 bytes, two cold records. Track `k` starts at byte `tracks * RUIN_COLD_STRIDE + k * RUIN_TRACK_STRIDE`.
/// Record 0 holds the time in `head[2]` (f32 bits, seconds from the core's base); `ruin_core_set_time` writes only that.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RuinTrack {
    /// A transition's easing kind (0 a curve, 1 steps, 2 linear points) with its step position `<< 8`,
    /// its step/point count, and its start
    /// and duration (f32 bits, seconds). A keyframe animation's has [`RUIN_TRACK_ANIMATION`] in `head[0]`, and
    /// in `head[1]` its stop count (the low 8 bits, and what's over 255 `<< 13`), direction `<< 8`, fill `<< 10` and
    /// whether it's paused (`1 << 12`).
    /// A border-color longhand sets [`RUIN_TRACK_BORDER_COLOR`] in `head[0]`, with its side
    /// (top/right/bottom/left = 0/1/2/3) at [`RUIN_TRACK_BORDER_SIDE_SHIFT`].
    pub head: [u32; 4],
    /// A transition's cubic Bézier curve: x1, y1, x2, y2. A keyframe animation's iteration count (-1 forever), the
    /// seconds it's held at while paused, and its first stop's record (u32 bits).
    /// For linear easing, `ease[0]` contains the first point record index as u32 bits. Each such 128-byte
    /// record packs sixteen consecutive [input, output] f32 pairs, zero-padded at the end. These data
    /// records occupy track-buffer slots but are not track headers; only follow explicit indices.
    pub ease: [f32; 4],
    /// Where it starts: packed colors or an opacity's f32 bits in `from[0]`. A border-color longhand
    /// uses `from[0]` for its selected side; other components repeat that color. A keyframe stop's value.
    pub from: [u32; 4],
    /// Where it ends, as `from`.
    pub to: [u32; 4],
    /// Additional start components. Shadows store packed color in `[0]` and flags in `[1]`: present (bit 0),
    /// inset (bit 1); their `from` holds x offset, y offset, CSS blur radius and spread as f32 bits.
    /// Radius tracks store the retained-corner mask in `[0]`: TL, TR, BR, BL in bits 0..3 (normally 15).
    /// Apply this mask after reducing overlapping radii; sliced inline fragments omit their cut corners.
    pub extra_from: [u32; 4],
    /// Additional end components, as `extra_from`.
    pub extra_to: [u32; 4],
    /// Radius command bindings use [0..4] for additional TL/TR/BR/BL track-record indices;
    /// zero retains that corner from the primary track. Sample all corners before overlap reduction.
    /// Other records and [4..8] are reserved, zero. Follow linked bindings, not consecutive slots.
    pub reserved: [u32; 8],
}

/// A clip or a fade, in [`RUIN_BUFFER_CLIPS`]: 64 bytes. Record 0 clips nothing and fades nothing; its bounds are
/// the whole page.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RuinClip {
    /// The clip's rectangle in its transform's coordinates: x, y, width, height. A fade's opacity is in `rect[0]`;
    /// a masked clip path's mask size is in z, w; an exact clip path's rectangle is where it reaches, past which
    /// its inverted parts cover nothing.
    pub rect: [f32; 4],
    /// The clip's corner radii, as [`RuinCold::radii`]. `radii[3]` of -1 or -2, which no
    /// corner has, marks a clip path. -1: its mask is in the
    /// atlas at corner x, y, filtered bilinearly. -2: it's covered exactly by its clip program, in
    /// [`RUIN_BUFFER_STOPS`] from stop `radii[0]`, of `radii[1]` parts and `radii[2]` stops (see [`RuinStop`]);
    /// a part that is a path has its own program after its header (the shader's `clip_path_coverage`).
    pub radii: [f32; 4],
    /// The device pixels it and its parents let through: x0, y0, x1, y1. Instances are drawn only inside these.
    pub bounds: [f32; 4],
    /// The clip it's inside, 0 for none.
    pub parent: u32,
    /// The transform its rectangle is in.
    pub xform: u32,
    /// The fade that multiplies the alpha of what's drawn in it: itself, for a fade; its parent's, for a clip; 0
    /// for none.
    pub alpha: u32,
    /// [`RUIN_CLIP_FADES`] for a fade, with the transition of its opacity in the high 16 bits; or for a clip that
    /// can't cut what's drawn in it, which a shader skips.
    pub flags: u32,
}

/// A 2D transform, in [`RUIN_BUFFER_XFORMS`]: 64 bytes. Record 0 is the identity. A point (x, y) goes to
/// (`m[0] x + m[2] y + t[0]`, `m[1] x + m[3] y + t[1]`); `im` and `it` undo it.
///
/// A 3D transform seen in perspective has 2 in `t[3]` and holds only its inverse, a projective map, whole: rows
/// (`m[0] m[2] t[0]`), (`m[1] m[3] t[1]`), (`im[0] im[1] im[2]`), from device points to local ones (`it` is 0). A
/// device point c goes back to `l = (row0 · (c, 1), row1 · (c, 1)) / w`, `w = row2 · (c, 1)`, and is behind the
/// eye, drawing nothing, when `w <= 0`; edges antialias through that map's Jacobian at c. The vertex stage inverts
/// it again and draws each instance's rectangle, grown by how far its edges' antialiasing reaches, through it in
/// homogeneous coordinates (the shader's `forward`, `corner_reach` and `ruin_vertex`).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RuinXform {
    /// The matrix: a, b, c, d.
    pub m: [f32; 4],
    /// The translation in x, y; how much it scales distances in z (0 or less flattens everything, which then
    /// draws nothing); 0 in w when it only moves things, so coverage is exact, 2 when it's seen in perspective,
    /// else 1.
    pub t: [f32; 4],
    /// The inverse's matrix.
    pub im: [f32; 4],
    /// The inverse's translation in x, y. When `it[3]` is nonzero the record only moves by `t[0]`, `t[1]` from its
    /// parent's, whose index is `it[2]`'s bits: compose them before use (the parent's matrix, its translation
    /// plus its matrix times this move, its inverse's translation minus the move).
    pub it: [f32; 4],
}

/// A gradient stop, in [`RUIN_BUFFER_STOPS`]: 8 bytes. Colors interpolate in premultiplied sRGB.
///
/// A fill gradient with [`RUIN_GRADIENT_RAMP`] has a ramp after its stops: a three-record header (its first
/// offset and the strip's intervals per unit, where it's all transparent, the interval count), then the strip's
/// points, its colors baked as 16-bit premultiplied channels, which the shader reads one interval of rather than
/// walking the stops. The core writes and patches them with the stops; a backend uploads the buffer as it is.
///
/// The buffer also holds exact clip paths' programs ([`RuinClip::radii`]), as pairs of numbers: `offset` and the
/// f32 bits in `color`. Each part starts with its alpha and a word: its kind in bits 0 and 1 (0 nothing, 1 a polygon,
/// 2 an ellipse, 3 a rounded rectangle), bit 2 for the even-odd rule, its operation in bits 5 and 6 (union,
/// subtract, intersect, difference), bit 7 if it's inverted, bit 8 if a transform follows, and a polygon's point
/// count from bit 16. Then its shape: a polygon's points; an ellipse's center and radii; a rounded rectangle's
/// corner, size and corner radii (two stops); and, with bit 8, the transform from the clip's coordinates to the
/// shape's (a b, c d, e f). Coverage starts at 0, and each part's (1 minus it, inverted, then times its alpha)
/// combines into it by its operation: the larger, `c * (1 - m)`, the smaller, `|c - m|`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RuinStop {
    /// Where it is along the gradient, from 0 to 1 (a repeating gradient's may go past).
    pub offset: f32,
    /// Its color.
    pub color: u32,
}

/// A pass's uniforms, in [`RUIN_BUFFER_GLOBALS`] at `pass * RUIN_GLOBALS_STRIDE`: 32 bytes.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RuinGlobals {
    /// The size of the target the pass draws into, in pixels: the vertex shader maps page pixel `origin + q` to
    /// position `q` of a viewport this size.
    pub size: [f32; 2],
    /// The page pixel at the target's top-left corner.
    pub origin: [f32; 2],
    /// The record in [`RUIN_BUFFER_COLDS`] the transitions' records start from.
    pub tracks: u32,
    /// Padding: 0.
    pub pad: [u32; 3],
}

/// An effect's shape, in [`RUIN_BUFFER_EFFECTS`]: 80 bytes, drawn by the effect shader from a signed distance.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RuinFxInstance {
    /// Its kind and flags, its start color and its end color (straight alpha), and 0.
    pub u: [u32; 4],
    /// A segment's ends; a disc's, ring's, arc's or pie's center in x, y; a rectangle's center and half size.
    pub ab: [f32; 4],
    /// A segment's points before and after it on its polyline; an arc's middle direction and the cosine and sine
    /// of half its sweep.
    pub pn: [f32; 4],
    /// Two radii (a segment's half widths at each end; a disc's radius and a ring's half thickness; a rectangle's
    /// corner radius and half its stroke), the glow's radius and strength.
    pub rg: [f32; 4],
    /// The dash and gap lengths, the distance along the line at the segment's start, and the feather.
    pub dash: [f32; 4],
}

/// An effect draw's uniforms, in [`RUIN_BUFFER_EFFECT_GLOBALS`]: 32 bytes. A shape's point `q` is drawn at
/// `q * scale + offset` in a target of `size`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RuinFxGlobals {
    /// The target's size in pixels.
    pub size: [f32; 2],
    /// Where the shapes' origin is in the target.
    pub offset: [f32; 2],
    /// Target pixels per unit of the shapes.
    pub scale: f32,
    /// Padding: 0.
    pub pad: [f32; 3],
}

const _: () = assert!(size_of::<RuinInstance>() == 32);
const _: () = assert!(size_of::<RuinCold>() == 64);
const _: () = assert!(size_of::<RuinTrack>() == 128);
const _: () = assert!(size_of::<RuinClip>() == 64);
const _: () = assert!(size_of::<RuinXform>() == 64);
const _: () = assert!(size_of::<RuinStop>() == 8);
const _: () = assert!(size_of::<RuinGlobals>() == 32);
const _: () = assert!(size_of::<RuinFxInstance>() == 80);
const _: () = assert!(size_of::<RuinFxGlobals>() == 32);

// What the records and numbers above must agree with in the render core (the private ones are checked against
// the shader's source by the tests).
const _: () = assert!(RUIN_INSTANCE_STRIDE as u64 == ruin::render::INSTANCE_STRIDE);
const _: () = assert!(RUIN_INSTANCE_STRIDE as usize == size_of::<RuinInstance>());
const _: () = assert!(RUIN_COLD_STRIDE as usize == size_of::<RuinCold>());
const _: () = assert!(RUIN_CLIP_STRIDE as usize == size_of::<RuinClip>());
const _: () = assert!(RUIN_STOP_STRIDE as usize == size_of::<RuinStop>());
const _: () = assert!(RUIN_XFORM_STRIDE as usize == size_of::<RuinXform>());
const _: () = assert!(RUIN_GLOBALS_SIZE as u64 == ruin::render::GLOBALS_SIZE);
const _: () = assert!(RUIN_GLOBALS_SIZE as usize == size_of::<RuinGlobals>());
const _: () = assert!(RUIN_GLOBALS_STRIDE as u64 == ruin::render::GLOBALS_STRIDE);
const _: () = assert!(RUIN_FX_INSTANCE_STRIDE as u64 == ruin::fx::INSTANCE_STRIDE);
const _: () = assert!(RUIN_FX_INSTANCE_STRIDE as usize == size_of::<RuinFxInstance>());
const _: () = assert!(size_of::<RuinFxInstance>() == size_of::<ruin::fx::Instance>());
const _: () = assert!(RUIN_FX_GLOBALS_SIZE as usize == size_of::<RuinFxGlobals>());
const _: () = assert!(RUIN_ATLAS_BUDGET == ruin::render::ATLAS_BUDGET);
const _: () = assert!(RUIN_LAYER_BUDGET == ruin::render::LAYER_BUDGET);
const _: () = assert!(RUIN_IMAGE_BUDGET == ruin::render::IMAGE_BUDGET);
const _: () = assert!(RUIN_ATLAS_PAGE == ruin::render::ATLAS_PAGE);
const _: () = assert!(RUIN_ATLAS_LAYER_ROWS == ruin::render::ATLAS_LAYER_ROWS);
const _: () = assert!(RUIN_BUFFER_COUNT as usize == ruin::render::Buffer::ALL.len());

/// The render core's buffer for number `b`, if there's one.
pub(crate) fn buffer_of(b: RuinBuffer) -> Option<ruin::render::Buffer> {
    ruin::render::Buffer::ALL.get(b as usize).copied()
}

/// The number of buffer `b`: its place in [`ruin::render::Buffer::ALL`].
pub(crate) fn buffer_number(b: ruin::render::Buffer) -> RuinBuffer {
    ruin::render::Buffer::ALL.iter().position(|&x| x == b).unwrap_or(0) as RuinBuffer
}

/// What a pass item draws (see [`RuinPassItem`]): instances.
pub const RUIN_ITEM_INSTANCES: u32 = 0;
/// A child layer's composite, or a rounded canvas'.
pub const RUIN_ITEM_LAYER: u32 = 1;
/// What a mask masks, composited through the mask.
pub const RUIN_ITEM_MASKED: u32 = 2;
/// Where the host draws a canvas.
pub const RUIN_ITEM_HOST: u32 = 3;
/// An effect's shapes.
pub const RUIN_ITEM_EFFECT: u32 = 4;
/// A backdrop filter: a copy of the target under it, filtered.
pub const RUIN_ITEM_BACKDROP: u32 = 5;
/// Instances `first` to `end`, with the picture's texture of id `texture` bound beside the image atlas.
pub const RUIN_ITEM_IMAGE: u32 = 6;
/// One instance, `first`, partly hidden by opaque ones drawn after it in the pass: draw it scissored to the
/// rectangle `ruin_core_pass_trims` holds at `index`, then set the pass' scissor again. An instance may come
/// as several, one for each rectangle of it that shows. Only `ruin_core_pass_items_trimmed` returns these.
pub const RUIN_ITEM_TRIMMED: u32 = 7;
/// No pass: a masked composite whose mask drew nothing.
pub const RUIN_NO_PASS: u32 = u32::MAX;

/// One thing a pass draws, in order.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RuinPassItem {
    /// [`RUIN_ITEM_INSTANCES`] and the rest.
    #[cfg_attr(abi, values(RuinItemKind))]
    pub kind: u32,
    /// For [`RUIN_ITEM_LAYER`] and [`RUIN_ITEM_MASKED`], the pass whose texture it composites; for
    /// [`RUIN_ITEM_BACKDROP`], the pass to copy into; else [`RUIN_NO_PASS`].
    pub pass: u32,
    /// For [`RUIN_ITEM_MASKED`], the mask's pass, or [`RUIN_NO_PASS`] when the mask drew nothing; else
    /// [`RUIN_NO_PASS`].
    pub mask_pass: u32,
    /// For [`RUIN_ITEM_HOST`], the canvas, for `ruin_core_host_place`; for [`RUIN_ITEM_EFFECT`], the effect, for
    /// `ruin_core_effect_place`; for [`RUIN_ITEM_BACKDROP`], the backdrop, for `ruin_core_backdrop_copy`; for
    /// [`RUIN_ITEM_TRIMMED`], its rectangle in `ruin_core_pass_trims`; else 0.
    pub index: u32,
    /// The first instance it draws (for a composite, its one instance).
    pub first: u32,
    /// One past the last instance it draws.
    pub end: u32,
    /// For [`RUIN_ITEM_IMAGE`], and a [`RUIN_ITEM_TRIMMED`] that's a picture with a texture of its own, that texture's
    /// id (`ruin_core_texture_writes`); else 0.
    pub texture: u32,
    /// Padding: 0.
    pub reserved: u32,
}

const _: () = assert!(size_of::<RuinPassItem>() == 32);

/// What shows of an instance that opaque ones drawn after it in its pass hide in part
/// ([`RUIN_ITEM_TRIMMED`]): a rectangle of its pass' target, in texels.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RuinTrim {
    /// The instance.
    pub instance: u32,
    /// The rectangle's top left, x then y.
    pub origin: [u32; 2],
    /// Its width and height.
    pub size: [u32; 2],
}

const _: () = assert!(size_of::<RuinTrim>() == 20);

/// The paint fragment function a run of instances can be drawn with ([`RuinRun`]): `ruin_plain_fragment`, the
/// smallest. Four vertices from 0 do.
pub const RUIN_SHADING_PLAIN: u32 = 0;
/// `ruin_plain_fragment` too, for shapes with a clear part to go around: draw [`RUIN_RING_VERTICES`] vertices from
/// [`RUIN_RING_FIRST_VERTEX`].
pub const RUIN_SHADING_SHAPED: u32 = 1;
/// `ruin_page_fragment`: most of what isn't plain.
pub const RUIN_SHADING_PAGE: u32 = 2;
/// `ruin_path_fragment`: paths.
pub const RUIN_SHADING_PATH: u32 = 3;
/// `ruin_filter_fragment`: a filter's passes.
pub const RUIN_SHADING_FILTER: u32 = 4;
/// `ruin_clipped_fragment`: what `ruin_page_fragment` draws, in a `clip-path` that curves.
pub const RUIN_SHADING_CLIPPED: u32 = 5;
/// `ruin_clipped_filter_fragment`: a filter's passes, in a `clip-path` that curves.
pub const RUIN_SHADING_CLIPPED_FILTER: u32 = 6;
/// `ruin_boxes_fragment`: boxes, borders, shadows and text, of what `ruin_page_fragment` draws, once
/// its page goes into a 3D scene (`ruin_core_world_runs`).
pub const RUIN_SHADING_BOXES: u32 = 7;
/// `ruin_gradients_fragment`: its gradients.
pub const RUIN_SHADING_GRADIENTS: u32 = 8;
/// `ruin_pictures_fragment`: its pictures, layers and masks.
pub const RUIN_SHADING_PICTURES: u32 = 9;
/// `ruin_world_plain_gradients_fragment`: gradients of a page in a 3D scene that aren't tiled or repeated, in no clip
/// that cuts them (`ruin_core_world_runs` alone).
pub const RUIN_SHADING_PLAIN_GRADIENTS: u32 = 10;

/// A run of instances and the fragment function to draw it with (`ruin_core_runs`).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RuinRun {
    /// The first instance.
    pub first: u32,
    /// One past the last.
    pub end: u32,
    /// [`RUIN_SHADING_PLAIN`] and the rest.
    #[cfg_attr(abi, values(RuinShading))]
    pub shading: u32,
}

const _: () = assert!(size_of::<RuinRun>() == 12);

/// The id of the texture (`ruin_core_texture_writes`) that the picture at a global paint instance draws from.
/// Other image instances sample the image atlas. An id isn't a descriptor's index: the backend resolves it.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RuinImageSource {
    pub texture: u32,
    pub instance: u32,
}
const _: () = assert!(size_of::<RuinImageSource>() == 8);

/// A primary texture for an image or unmasked composite, indexed by global paint instance.
/// Resolve `texture` as a picture's texture when `pass` is RUIN_NO_PASS; otherwise resolve the
/// composited pass's target (including late backdrop passes). Masks keep per-draw bindings.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RuinTextureSource {
    /// A picture's texture's id (`ruin_core_texture_writes`), or zero for a layer source.
    pub texture: u32,
    pub instance: u32,
    /// Source layer pass, or RUIN_NO_PASS for a picture.
    pub pass: u32,
}
const _: () = assert!(size_of::<RuinTextureSource>() == 12);
