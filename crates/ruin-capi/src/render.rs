//! The render core: a document's draw data, for a backend to upload and draw (see [`records`](crate::records) for
//! the contract).
//!
//! Arrays a core returns (writes, atlas writes, targets, a pass' items, runs) stay valid until the next call that
//! changes it ([`ruin_core_update`], [`ruin_core_apply_frame`](crate::frames::ruin_core_apply_frame), [`ruin_core_clear_writes`], [`ruin_core_set_view`], [`ruin_core_set_time`],
//! [`ruin_core_forget_glyphs`] and the budgets' setters) or the next call of the same function, and the bytes
//! they point to as long. The ordinary, trimmed and batched pass-item getters share scratch storage;
//! calling any invalidates the array returned by any pass-item getter.

mod frames;

use std::borrow::Cow;
use std::ops::Range;

use ruin::image::Format;
use ruin::render::{PassItem, RenderCore, Shading, TextureSource};
use ruin::{Damage, ListChange, ScaledList};

use crate::document::{RuinDocument, RuinNode, handle_of};
use crate::ffi::{Fail, Handle, RUIN_ERROR_STATE, RuinStatus, free, guard, handle, put, with, with_status};
use crate::records::{
    RUIN_GLOBALS_STRIDE, RUIN_ITEM_BACKDROP, RUIN_ITEM_EFFECT, RUIN_ITEM_HOST, RUIN_ITEM_IMAGE, RUIN_ITEM_INSTANCES,
    RUIN_ITEM_LAYER, RUIN_ITEM_MASKED, RUIN_ITEM_TRIMMED, RUIN_NO_PASS, RUIN_SHADING_CLIPPED,
    RUIN_SHADING_CLIPPED_FILTER, RUIN_SHADING_FILTER, RUIN_SHADING_PAGE, RUIN_SHADING_PATH, RUIN_SHADING_PLAIN,
    RUIN_SHADING_SHAPED, RUIN_TEXEL_BC1, RUIN_TEXEL_BC2, RUIN_TEXEL_BC3, RUIN_TEXEL_BC4, RUIN_TEXEL_BC5,
    RUIN_TEXEL_BC7, RUIN_TEXEL_RGBA8, RuinBuffer, RuinImageSource, RuinPassItem, RuinRun, RuinTextureSource, RuinTrim,
    buffer_number, buffer_of,
};

/// The render core: the draw data of a document's frames, kept up to date by [`ruin_core_update`]. It owns no GPU
/// objects; the program's backend copies what it writes and draws its passes. Make one with [`ruin_core_new`],
/// free it with [`ruin_core_free`].
pub struct RuinCore {
    pub(crate) core: RenderCore,
    /// 3D views for a backend that draws them.
    pub(crate) views3d: crate::passes3d::Views,
    frame: Option<crate::frames::MirrorState>,
    /// The display list drawn, in device pixels, and the scale it was made at.
    list: ScaledList,
    scale: f32,
    /// The document drawn (0 for none) and how many of its updates were seen.
    doc: u64,
    seen: u64,
    /// The view the program set, if it did: otherwise the document's target, from the page's top left.
    view: Option<((u32, u32), (f32, f32))>,
    /// The target size of the document last drawn, for the view it falls back to.
    target: (u32, u32),
    writes: Vec<RuinBufferWrite>,
    atlas_writes: Vec<RuinAtlasWrite>,
    image_writes: Vec<RuinAtlasWrite>,
    texture_writes: Vec<RuinTextureWrite>,
    /// The texels of those writes that the picture itself doesn't hold.
    texels: Vec<Vec<u8>>,
    targets: Vec<RuinSize>,
    items: Vec<RuinPassItem>,
    trims: Vec<RuinTrim>,
    /// The last runs asked for, as the core cuts them and as C reads them.
    cut: Vec<(Range<u32>, Shading)>,
    runs: Vec<RuinRun>,
    image_sources: Vec<RuinImageSource>,
    texture_sources: Vec<RuinTextureSource>,
    poisoned: bool,
}

impl Handle for RuinCore {
    const NAME: &'static str = "core";

    fn poisoned(&mut self) -> &mut bool {
        &mut self.poisoned
    }
}

/// A size in pixels.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RuinSize {
    pub width: u32,
    pub height: u32,
}

/// Bytes to copy into one of the backend's buffers.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RuinBufferWrite {
    /// Which buffer: [`RUIN_BUFFER_INSTANCES`](crate::records::RUIN_BUFFER_INSTANCES) and the rest.
    pub buffer: RuinBuffer,
    /// Where they go in it, in bytes: a multiple of 4.
    pub offset: u64,
    /// The bytes, `len` of them: a multiple of 4.
    pub data: *const u8,
    pub len: usize,
}

/// Texels to copy into an atlas texture: `width` by `height` of them at (`x`, `y`) in layer `layer` of its array (0 for
/// the image atlas, which isn't one), rows tightly packed, `len` bytes in all. A mask for the atlas has one byte a texel; an image level for the image atlas four (premultiplied
/// RGBA8, sRGB-encoded).
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RuinAtlasWrite {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
    pub layer: u32,
    pub pixels: *const u8,
    pub len: usize,
}

/// A picture's texture to make and fill, or a host's to draw from ([`ruin_core_texture_writes`]).
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RuinTextureWrite {
    /// What names it in [`RuinPassItem::texture`]. An id is never used again for another picture, but a host's or a 3D
    /// view's may come again, for a new picture of it.
    pub id: u32,
    /// Its size in texels. A texture of blocks has whole ones, so its size is these rounded up to fours.
    pub width: u32,
    pub height: u32,
    /// [`RUIN_TEXEL_RGBA8`], premultiplied and sRGB-encoded, or the blocks it's made of.
    #[cfg_attr(abi, values(RuinTexelFormat))]
    pub format: u32,
    /// The host's key for a texture of its own (`ruin_document_set_image_texture`), else 0: draw from the host's
    /// texture itself, through a view of mip level `level` alone. The pixels are only for when it has none.
    pub key: u64,
    /// The mip level of the picture.
    pub level: u32,
    /// Padding: 0.
    pub reserved: u32,
    /// The texels, or the blocks, in rows from the top, tightly packed: `len` bytes. Null, and `len` 0, for a 3D view
    /// the backend draws itself ([`ruin_core_passes3d`](crate::passes3d::ruin_core_passes3d)).
    pub pixels: *const u8,
    pub len: usize,
}

/// How much GPU memory pictures take ([`ruin_core_image_stats`]).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RuinImageStats {
    /// The bytes of pictures' own textures. Those a host made aren't counted.
    pub bytes: u64,
    /// Of those, the bytes of the ones nothing on the page draws, kept for a while.
    pub spare_bytes: u64,
    /// The bytes of the image atlas, which icons share.
    pub atlas_bytes: u64,
    /// The most bytes all of it may take ([`ruin_core_set_image_budget`]).
    pub budget: u64,
    /// How many textures of pictures' own there are, and how many of them nothing on the page draws.
    pub textures: u32,
    pub spare: u32,
    /// The longest side a picture is drawn from: less than the core's largest texture when the page's pictures don't
    /// fit the budget, and the biggest draw softer.
    pub longest_side: u32,
    /// Padding: 0.
    pub reserved: u32,
}

/// One drawing pass: the root target's (pass 0), or a layer's, a mask's, what a mask masks, or a rounded canvas'.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RuinPass {
    /// The page pixels it covers, whole: x0, y0, x1, y1.
    pub bounds: [i32; 4],
    /// Where its rectangle's top-left corner is in its target, in pixels (0, 0 for pass 0).
    pub offset: [u32; 2],
    /// Its rectangle's size in its target: its bounds, at least a pixel each way (pass 0 draws its whole target).
    pub size: [u32; 2],
    /// The page pixel at its target's top-left corner, as its uniforms have it.
    pub frame_origin: [f32; 2],
    /// Its target's size, as its uniforms have it: the viewport to draw it with.
    pub frame_size: [u32; 2],
    /// The target it draws into: 0 for the backend's own, else the layer texture of `ruin_core_targets()[target -
    /// 1]`'s size.
    pub target: u32,
    /// 1 when something draws this pass; 0 for a layer that turned out empty, which has no texture and isn't drawn;
    /// 2 for a backdrop filter's pass, which has a texture but is drawn by its [`RUIN_ITEM_BACKDROP`] item, not
    /// with its target's other passes.
    pub composited: u32,
    /// How many items it draws ([`ruin_core_pass_items`]).
    pub item_count: u32,
    /// Its uniforms' offset in [`RUIN_BUFFER_GLOBALS`](crate::records::RUIN_BUFFER_GLOBALS), in bytes: the
    /// dynamic offset to bind group 0 at.
    pub globals_offset: u32,
}

/// Where the host draws a canvas, for [`RUIN_ITEM_HOST`].
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RuinHostPlace {
    /// The canvas element.
    pub node: RuinNode,
    /// 1 when some of it shows; 0 when none does, and there's nothing to draw.
    pub visible: u32,
    /// The size of the target it's drawn in.
    pub target_size: [u32; 2],
    /// The page pixel at the target's top-left corner.
    pub origin: [f32; 2],
    /// The canvas' border box in the target's pixels: x, y, width, height.
    pub rect: [f32; 4],
    /// Its corner radii, top left, top right, bottom right, bottom left: of a corner with two, the shorter (drawing
    /// into a texture of its own when rounded, which Ruin composites with them).
    pub radii: [f32; 4],
    /// The target pixels it may draw: x, y, width, height. Set it as the scissor.
    pub scissor: [u32; 4],
    /// The target it's drawn in, as its pass's [`RuinPass::target`] has it: 0 for the backend's own, else a layer
    /// texture. A backend whose layers have another format than its own target picks its pipeline by it.
    pub target: u32,
}

/// Where an effect draws, for [`RUIN_ITEM_EFFECT`].
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RuinEffectPlace {
    /// 1 when it draws; 0 when it has nothing to draw.
    pub visible: u32,
    /// Its instances in [`RUIN_BUFFER_EFFECTS`](crate::records::RUIN_BUFFER_EFFECTS): draw six vertices for each
    /// from `first` to `end`.
    pub first: u32,
    pub end: u32,
    /// Its uniforms' offset in [`RUIN_BUFFER_EFFECT_GLOBALS`](crate::records::RUIN_BUFFER_EFFECT_GLOBALS), in
    /// bytes: the dynamic offset to bind the effect pipeline's group 0 at.
    pub globals_offset: u32,
    /// The target pixels it may change: x, y, width, height. Set it as the scissor.
    pub scissor: [u32; 4],
}

/// What a [`RUIN_ITEM_BACKDROP`] item copies, and the passes it draws then.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RuinBackdropCopy {
    /// The rectangle of the item's pass's target texture to copy: x, y, width, height. Empty (width 0) when none
    /// of it is in the target, and nothing is copied.
    pub src: [u32; 4],
    /// The pass to copy into: the copy lands in its texture with its top-left corner at `dst`, in texels.
    pub pass: u32,
    pub dst: [u32; 2],
    /// 1 when the copy covers that pass's whole rectangle; 0 when its texture is to be cleared to transparent
    /// first.
    pub covers: u32,
    /// The passes to draw after the copy, in order, from `first_pass` to one before `end_pass`.
    pub first_pass: u32,
    pub end_pass: u32,
}

/// A color, premultiplied, each channel from 0 to 1.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RuinColor {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

/// A color of the palette a core that keeps light past white has ([`ruin_core_lights`]): straight alpha, sRGB-encoded, on
/// past 1 along its curve.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RuinLight {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

/// The root target's size and the page pixel at its top-left corner.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RuinView {
    pub width: u32,
    pub height: u32,
    pub x: f32,
    pub y: f32,
}

/// How the atlas is doing (see `ruin_core_set_atlas_budget`).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RuinAtlasStats {
    /// The side of the atlas texture, in texels.
    pub size: u32,
    /// The side its budget lets it grow to.
    pub limit: u32,
    /// The layers of its array, each `size` square, and the most of them its budget holds.
    pub layers: u32,
    pub max_layers: u32,
    /// Its pages, and those holding masks.
    pub pages: u32,
    pub used_pages: u32,
    /// The masks it holds.
    pub masks: u64,
    /// Pages let go of to make room, ever.
    pub evicted_pages: u64,
    /// Times it was emptied whole, ever.
    pub clears: u64,
}

const _: () = assert!(size_of::<RuinSize>() == 8);
const _: () = assert!(size_of::<RuinPass>() == 64);
const _: () = assert!(size_of::<RuinHostPlace>() == 80);
const _: () = assert!(size_of::<RuinEffectPlace>() == 32);
const _: () = assert!(size_of::<RuinColor>() == 16);
const _: () = assert!(size_of::<RuinLight>() == 16);
const _: () = assert!(size_of::<RuinView>() == 16);
const _: () = assert!(size_of::<RuinAtlasStats>() == 48);
const _: () = assert!(size_of::<RuinImageStats>() == 48);

/// Makes a render core whose textures are at most `max_texture` texels on a side: the GPU's largest 2D texture
/// (8192 is safe nearly everywhere). Returns null on a failure.
#[unsafe(no_mangle)]
#[cfg_attr(abi, returns(owned))]
pub extern "C" fn ruin_core_new(max_texture: u32) -> *mut RuinCore {
    guard(std::ptr::null_mut(), || {
        let core = RuinCore {
            core: RenderCore::new(max_texture.max(crate::records::RUIN_ATLAS_PAGE)),
            views3d: Default::default(),
            frame: None,
            list: ScaledList::new(),
            scale: 1.0,
            doc: 0,
            seen: 0,
            view: None,
            target: (0, 0),
            writes: Vec::new(),
            atlas_writes: Vec::new(),
            image_writes: Vec::new(),
            texture_writes: Vec::new(),
            texels: Vec::new(),
            targets: Vec::new(),
            items: Vec::new(),
            trims: Vec::new(),
            cut: Vec::new(),
            runs: Vec::new(),
            image_sources: Vec::new(),
            texture_sources: Vec::new(),
            poisoned: false,
        };
        Ok(Box::into_raw(Box::new(core)))
    })
}

/// Frees a render core. Null does nothing.
///
/// # Safety
///
/// `core` is null or a core from this library that isn't used again.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_core_free(core: *mut RuinCore) {
    // SAFETY: the caller promises `core` is null or a core made by `Box::into_raw` and not used again.
    unsafe { free(core) }
}

/// Brings the core up to the document's last update, doing only the work that update's damage needs: nothing for
/// none (but the clock, for running transitions), the changed instances for a paint, what was added for a splice,
/// everything otherwise or when it missed an update, the scale changed, or it's given another document. Then the
/// backend uploads the writes and draws the passes.
///
/// Fails with [`RUIN_ERROR_STATE`] when the document was never updated.
///
/// # Safety
///
/// `core` and `doc` are null or live, and not used by anything else during the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_core_update(core: *mut RuinCore, doc: *mut RuinDocument) -> RuinStatus {
    // SAFETY: the caller promises both handles are null or live and used by nothing else during the call.
    unsafe {
        with_status(core, |c| {
            let d = handle(doc)?;
            if d.seq == 0 {
                return Err(Fail::new(
                    RUIN_ERROR_STATE,
                    "the document has no frame yet: call ruin_document_update first",
                ));
            }
            c.frame = None;
            c.target = d.size;
            if c.view.is_none() && c.core.view() != Some((d.size, (0.0, 0.0))) {
                c.core.set_view(d.size, (0.0, 0.0));
            }
            if c.doc != d.id {
                if c.doc != 0 {
                    c.core.forget_glyphs();
                }
                c.list.forget();
            } else if c.seen == d.seq && c.core.is_prepared() {
                return Ok(());
            }
            // A core a budget change emptied builds whole, document changed or not.
            let next = c.doc == d.id && c.seen + 1 == d.seq && c.scale == d.scale && c.core.is_prepared();
            let scale = d.scale;
            let (frame, engine) = d
                .doc
                .current_with_engine()
                .ok_or_else(|| Fail::new(RUIN_ERROR_STATE, "no frame"))?;
            if !next {
                c.list.forget();
            }
            match c
                .list
                .update(&frame.display_list, d.damage.as_ref().unwrap_or(&Damage::Full), scale)
            {
                ListChange::Time(t) => c.core.set_time(t),
                ListChange::Patch(list, ranges) => {
                    c.core.patch(list, ranges, engine);
                }
                ListChange::Splice(list, edit) => {
                    c.core.splice(list, edit, engine);
                }
                ListChange::Full(list) => c.core.prepare(list, engine),
            }
            c.doc = d.id;
            c.seen = d.seq;
            c.scale = scale;
            // The inspector and the perf overlay hear where the core built the frame again, and why.
            #[cfg(feature = "inspector")]
            if let Some(inspector) = d.inspector.as_mut() {
                inspector.rendered(&mut d.doc, c.core.last_update().note());
            }
            if let Some(perf) = d.perf.as_mut() {
                perf.rendered(&d.doc, c.core.last_update().note());
            }
            Ok(())
        })
    }
}

/// The bytes buffer `buffer` must have room for: make it at least this big before copying the writes (0 for a
/// buffer number past [`RUIN_BUFFER_COUNT`](crate::records::RUIN_BUFFER_COUNT), or on a failure).
///
/// # Safety
///
/// `core` is null or a live core.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_core_capacity(core: *mut RuinCore, buffer: RuinBuffer) -> u64 {
    // SAFETY: the caller promises `core` is null or live.
    unsafe {
        with(core, 0, |c| {
            let b = buffer_of(buffer).ok_or_else(|| Fail::range(format!("{buffer} isn't a buffer")))?;
            Ok(c.core.capacity(b))
        })
    }
}

/// The buffer writes waiting, in order (a later one may write over an earlier), and their count at `count`.
///
/// # Safety
///
/// `core` is null or a live core; `count` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_core_writes(core: *mut RuinCore, count: *mut usize) -> *const RuinBufferWrite {
    // SAFETY: the caller promises `core` is null or live, and `count` null or writable.
    unsafe {
        put(count, 0);
        with(core, std::ptr::null(), |c| {
            let RuinCore { core, writes, .. } = c;
            writes.clear();
            writes.extend(core.writes().map(|w| RuinBufferWrite {
                buffer: buffer_number(w.buffer),
                offset: w.offset,
                data: w.data.as_ptr(),
                len: w.data.len(),
            }));
            put(count, writes.len());
            Ok(writes.as_ptr())
        })
    }
}

/// The side of the atlas texture in texels: R8 unorm, a 2D array of [`ruin_core_atlas_layers`] square layers. Replace
/// the texture when it changes (the new one starts empty; the core sends every mask again).
///
/// # Safety
///
/// `core` is null or a live core.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_core_atlas_size(core: *mut RuinCore) -> u32 {
    // SAFETY: the caller promises `core` is null or live.
    unsafe { with(core, 0, |c| Ok(c.core.atlas_size())) }
}

/// The layers of the atlas texture's array, 1 to 16. When there are more and [`ruin_core_atlas_size`] is what it was,
/// replace the texture with one of that many and copy the old one's layers into its first, before the writes: the core
/// sends only what's new. When there are fewer, keep the texture, or replace it with an empty one: the core sends every
/// mask again.
///
/// # Safety
///
/// `core` is null or a live core.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_core_atlas_layers(core: *mut RuinCore) -> u32 {
    // SAFETY: the caller promises `core` is null or live.
    unsafe { with(core, 0, |c| Ok(c.core.atlas_layers())) }
}

/// The masks waiting to be copied into the atlas texture, in order, and their count at `count`. A mask may be
/// written over another the core let go of; nothing samples past a mask's own texels.
///
/// # Safety
///
/// `core` is null or a live core; `count` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_core_atlas_writes(core: *mut RuinCore, count: *mut usize) -> *const RuinAtlasWrite {
    // SAFETY: the caller promises `core` is null or live, and `count` null or writable.
    unsafe {
        put(count, 0);
        with(core, std::ptr::null(), |c| {
            let RuinCore { core, atlas_writes, .. } = c;
            atlas_writes.clear();
            atlas_writes.extend(core.atlas_writes().map(|w| RuinAtlasWrite {
                x: w.x,
                y: w.y,
                width: w.width,
                height: w.height,
                layer: w.layer,
                pixels: w.pixels.as_ptr(),
                len: w.pixels.len(),
            }));
            put(count, atlas_writes.len());
            Ok(atlas_writes.as_ptr())
        })
    }
}

/// The side of the image atlas texture, in texels: RGBA8 unorm (not sRGB), square. A backend makes it once
/// [`ruin_core_image_writes`] has any (until then a 1 by 1 texture will do at
/// [`RUIN_BINDING_IMAGES`](crate::records::RUIN_BINDING_IMAGES)), and makes it again when this changes (the new
/// one starts empty; the core sends every image again).
///
/// # Safety
///
/// `core` is null or a live core.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_core_image_atlas_size(core: *mut RuinCore) -> u32 {
    // SAFETY: the caller promises `core` is null or live.
    unsafe { with(core, 0, |c| Ok(c.core.image_atlas_size())) }
}

/// The image levels waiting to be copied into the image atlas texture, in order, four bytes a texel, and their
/// count at `count`. Each points into the image itself, good until the next call that changes the core.
///
/// # Safety
///
/// `core` is null or a live core; `count` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_core_image_writes(core: *mut RuinCore, count: *mut usize) -> *const RuinAtlasWrite {
    // SAFETY: the caller promises `core` is null or live, and `count` null or writable.
    unsafe {
        put(count, 0);
        with(core, std::ptr::null(), |c| {
            let RuinCore { core, image_writes, .. } = c;
            image_writes.clear();
            image_writes.extend(core.image_writes().map(|w| RuinAtlasWrite {
                x: w.x,
                y: w.y,
                width: w.width,
                height: w.height,
                layer: 0,
                pixels: w.pixels.as_ptr(),
                len: w.pixels.len(),
            }));
            put(count, image_writes.len());
            Ok(image_writes.as_ptr())
        })
    }
}

/// The textures to make and fill for pictures with one of their own, in order, and their count at `count`: every picture
/// bigger than an icon has one, just the size of the mip level it's drawn from. Each has one mip level. A write for an
/// id the backend has a texture for replaces what's in it. Do [`ruin_core_texture_drops`] first. Good until the next call
/// that changes the core, or of this function.
///
/// # Safety
///
/// `core` is null or a live core; `count` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_core_texture_writes(core: *mut RuinCore, count: *mut usize) -> *const RuinTextureWrite {
    // SAFETY: the caller promises `core` is null or live, and `count` null or writable.
    unsafe {
        put(count, 0);
        with(core, std::ptr::null(), |c| {
            let RuinCore {
                core,
                views3d,
                texture_writes,
                texels,
                ..
            } = c;
            texture_writes.clear();
            texels.clear();
            for w in core.texture_writes() {
                // What's lent is the picture's own, which the core holds on to until the writes are cleared.
                let (pixels, len) = match (!views3d.draws(w.id)).then(|| w.bytes()) {
                    None => (std::ptr::null(), 0),
                    Some(Cow::Borrowed(b)) => (b.as_ptr(), b.len()),
                    Some(Cow::Owned(b)) => {
                        let lent = (b.as_ptr(), b.len());
                        texels.push(b);
                        lent
                    }
                };
                texture_writes.push(RuinTextureWrite {
                    id: w.id,
                    width: w.width,
                    height: w.height,
                    format: match w.format {
                        None => RUIN_TEXEL_RGBA8,
                        Some(Format::Bc1 | Format::Bc1Opaque) => RUIN_TEXEL_BC1,
                        Some(Format::Bc2) => RUIN_TEXEL_BC2,
                        Some(Format::Bc3) => RUIN_TEXEL_BC3,
                        Some(Format::Bc4) => RUIN_TEXEL_BC4,
                        Some(Format::Bc5) => RUIN_TEXEL_BC5,
                        Some(Format::Bc7) => RUIN_TEXEL_BC7,
                    },
                    key: w.key.unwrap_or(0),
                    level: w.level,
                    reserved: 0,
                    pixels,
                    len,
                });
            }
            put(count, texture_writes.len());
            Ok(texture_writes.as_ptr())
        })
    }
}

/// The ids of the pictures' textures nothing draws any more, to let go of once the frames that drew with them are done,
/// and their count at `count`. One may be an id the backend never made a texture for.
///
/// # Safety
///
/// `core` is null or a live core; `count` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_core_texture_drops(core: *mut RuinCore, count: *mut usize) -> *const u32 {
    // SAFETY: the caller promises `core` is null or live, and `count` null or writable.
    unsafe {
        put(count, 0);
        with(core, std::ptr::null(), |c| {
            let drops = c.core.texture_drops();
            put(count, drops.len());
            Ok(drops.as_ptr())
        })
    }
}

/// Says whether the backend's GPU reads block-compressed textures (BC1 to BC7), which it doesn't to begin with: pictures
/// made of blocks then come as they are ([`RuinTextureWrite::format`]) rather than decoded, at a quarter of the memory or
/// less.
///
/// # Safety
///
/// `core` is null or a live core.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_core_set_blocks(core: *mut RuinCore, read: bool) -> RuinStatus {
    // SAFETY: the caller promises `core` is null or live.
    unsafe {
        with_status(core, |c| {
            c.core.set_blocks(read);
            Ok(())
        })
    }
}

/// Forgets the writes waiting, once the backend copied them.
///
/// # Safety
///
/// `core` is null or a live core.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_core_clear_writes(core: *mut RuinCore) -> RuinStatus {
    // SAFETY: the caller promises `core` is null or live.
    unsafe {
        with_status(core, |c| {
            c.core.clear_writes();
            c.views3d.clear();
            Ok(())
        })
    }
}

/// Whether there's something to draw: a document was drawn.
///
/// # Safety
///
/// `core` is null or a live core.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_core_is_prepared(core: *mut RuinCore) -> bool {
    // SAFETY: the caller promises `core` is null or live.
    unsafe { with(core, false, |c| Ok(c.core.is_prepared())) }
}

/// The sizes of the textures the layer passes draw into, and their count at `count`: a pass whose `target` is `t`
/// draws into a texture of `targets[t - 1]`'s size. Draw them from the last to the first, then the backend's own
/// target, so every layer is finished before the pass that composites it.
///
/// # Safety
///
/// `core` is null or a live core; `count` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_core_targets(core: *mut RuinCore, count: *mut usize) -> *const RuinSize {
    // SAFETY: the caller promises `core` is null or live, and `count` null or writable.
    unsafe {
        put(count, 0);
        with(core, std::ptr::null(), |c| {
            let RuinCore { core, targets, .. } = c;
            targets.clear();
            targets.extend(core.targets().iter().map(|&(width, height)| RuinSize { width, height }));
            put(count, targets.len());
            Ok(targets.as_ptr())
        })
    }
}

/// How many passes there are. Pass 0 draws into the backend's own target.
///
/// # Safety
///
/// `core` is null or a live core.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_core_pass_count(core: *mut RuinCore) -> u32 {
    // SAFETY: the caller promises `core` is null or live.
    unsafe { with(core, 0, |c| Ok(c.core.passes().len() as u32)) }
}

/// The pass checked to be in range.
fn pass_index(c: &RuinCore, pass: u32) -> Result<usize, Fail> {
    let i = pass as usize;
    if i < c.core.passes().len() {
        Ok(i)
    } else {
        Err(Fail::range(format!(
            "pass {pass} is past the last of {}",
            c.core.passes().len()
        )))
    }
}

/// Writes pass `pass` to `out`.
///
/// # Safety
///
/// `core` is null or a live core; `out` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_core_pass(core: *mut RuinCore, pass: u32, out: *mut RuinPass) -> RuinStatus {
    // SAFETY: the caller promises `core` is null or live, and `out` null or writable.
    unsafe {
        with_status(core, |c| {
            let i = pass_index(c, pass)?;
            let p = &c.core.passes()[i];
            let (origin, frame) = c.core.pass_frame(i);
            let size = if i == 0 { frame } else { p.size() };
            put(
                out,
                RuinPass {
                    bounds: p.bounds,
                    offset: if i == 0 { [0, 0] } else { p.offset },
                    size: [size.0, size.1],
                    frame_origin: [origin.0, origin.1],
                    frame_size: [frame.0, frame.1],
                    target: if i == 0 { 0 } else { p.target as u32 },
                    composited: if i > 0 && p.late {
                        2
                    } else {
                        u32::from(i == 0 || p.composited)
                    },
                    item_count: c.core.whole_draw_items(i).count() as u32,
                    globals_offset: pass * RUIN_GLOBALS_STRIDE,
                },
            );
            Ok(())
        })
    }
}

/// Pass `pass`'s items, in the order they're drawn, and their count at `count`. Instances that opaque ones drawn
/// after them in the pass hide are left out of their runs.
///
/// # Safety
///
/// `core` is null or a live core; `count` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_core_pass_items(
    core: *mut RuinCore,
    pass: u32,
    count: *mut usize,
) -> *const RuinPassItem {
    // SAFETY: this function and the helper have the same pointer contract.
    unsafe { pass_items(core, pass, count, Batching::None) }
}

/// Optional texture-array drawing: adjacent image/instance runs with contiguous
/// indices become one RUIN_ITEM_INSTANCES run. No draw order or other boundary changes.
/// The returned count can differ from RuinPass.item_count. Shares scratch storage
/// with both other pass-item getters; calling any invalidates all returned arrays.
///
/// Use only when the backend supports and enables non-uniform sampled-image indexing
/// and supplies a per-instance image selector to its shader. Resolve every texture from
/// ruin_core_image_sources, default other image instances to the atlas, and keep all
/// sampled textures alive through GPU completion. The ordinary function remains the
/// fallback for backends that bind one image texture per draw.
///
/// # Safety
/// `core` is null or a live core; `count` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_core_pass_items_batched(
    core: *mut RuinCore,
    pass: u32,
    count: *mut usize,
) -> *const RuinPassItem {
    // SAFETY: this function and the helper have the same pointer contract.
    unsafe { pass_items(core, pass, count, Batching::Images) }
}

/// Optional non-uniform texture drawing: also merges unmasked composites with adjacent
/// image/instance runs when their global indices are contiguous. Resolve every entry
/// from ruin_core_texture_sources and select its texture per vertex for IMAGE, LAYER,
/// BLUR and HOST kinds. FIELD uses the atlas; MASKED keeps ordinary per-draw bindings.
/// No pass, mask, host callback, effect or backdrop-copy boundary is crossed. Draw late
/// backdrop passes at their original position, even though their selectors are ready.
/// Shares scratch storage with both other pass-item getters; any invalidates all views.
/// Requires enabled non-uniform sampled-image indexing and immutable selector/texture
/// lifetime through GPU completion. The ordinary getter remains the fallback.
///
/// # Safety
/// `core` is null or a live core; `count` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_core_pass_items_bindless(
    core: *mut RuinCore,
    pass: u32,
    count: *mut usize,
) -> *const RuinPassItem {
    // SAFETY: this function and the helper have the same pointer contract.
    unsafe { pass_items(core, pass, count, Batching::Textures) }
}

/// Pass `pass`'s items as [`ruin_core_pass_items`] returns them, but for instances that opaque ones drawn after
/// them in the pass hide in part: each comes as [`RUIN_ITEM_TRIMMED`] items, one for each rectangle of it that
/// shows (see [`ruin_core_pass_trims`]), for a backend to draw scissored to it. What's left out is only ever
/// drawn over whole later in the pass, so the frame is the same; a big panel over a page's background draws the
/// background once around it rather than under it too. The count can differ from `RuinPass.item_count`.
///
/// # Safety
///
/// `core` is null or a live core; `count` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_core_pass_items_trimmed(
    core: *mut RuinCore,
    pass: u32,
    count: *mut usize,
) -> *const RuinPassItem {
    // SAFETY: this function and the helper have the same pointer contract.
    unsafe { pass_items(core, pass, count, Batching::Trimmed) }
}

/// The rectangles of pass `pass`'s instances that show, of those opaque ones drawn after them in the pass hide in
/// part, in order, and their count at `count`: what a [`RUIN_ITEM_TRIMMED`] item's `index` names. The array stays
/// valid as a pass' items do, but isn't shared with them.
///
/// # Safety
///
/// `core` is null or a live core; `count` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_core_pass_trims(core: *mut RuinCore, pass: u32, count: *mut usize) -> *const RuinTrim {
    // SAFETY: the caller promises `core` is null or live, and `count` null or writable.
    unsafe {
        put(count, 0);
        with(core, std::ptr::null(), |c| {
            let i = pass_index(c, pass)?;
            let RuinCore { core, trims, .. } = c;
            trims.clear();
            trims.extend(core.trimmed(i).iter().map(|&(instance, [x, y, w, h])| RuinTrim {
                instance,
                origin: [x, y],
                size: [w, h],
            }));
            put(count, trims.len());
            Ok(trims.as_ptr())
        })
    }
}

/// Instances `first` to `end` (one past the last) cut into runs, in order, each with the fragment function that draws
/// it ([`RUIN_SHADING_PLAIN`] and the rest), and their count at `count`. For a backend with a pipeline for each
/// rather than one of `ruin_fragment`: ask for each pass item's instances, a composite's one too, and draw the
/// runs as the item says. Plain instances come as a run of their own only when there's enough of them to be worth
/// changing pipelines. The array stays valid until the core changes or this is called again.
///
/// Fails with [`RUIN_ERROR_RANGE`](crate::ffi::RUIN_ERROR_RANGE) when `end` is past
/// [`ruin_core_instance_count`] or before `first`.
///
/// # Safety
///
/// `core` is null or a live core; `count` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_core_runs(
    core: *mut RuinCore,
    first: u32,
    end: u32,
    count: *mut usize,
) -> *const RuinRun {
    // SAFETY: the caller promises `core` is null or live, and `count` null or writable.
    unsafe {
        put(count, 0);
        with(core, std::ptr::null(), |c| {
            let RuinCore { core, cut, runs, .. } = c;
            let instances = core.instance_count();
            if first > end || end > instances {
                return Err(Fail::range(format!(
                    "{first} to {end} aren't instances: there are {instances}"
                )));
            }
            core.runs(first..end, cut);
            runs.clear();
            runs.extend(cut.iter().map(|(run, shading)| RuinRun {
                first: run.start,
                end: run.end,
                shading: match shading {
                    Shading::Plain => RUIN_SHADING_PLAIN,
                    Shading::Shaped => RUIN_SHADING_SHAPED,
                    // The page shader's stand-ins come only to a renderer that asks for them, which this API can't.
                    Shading::Page | Shading::Boxes | Shading::Gradients | Shading::Pictures => RUIN_SHADING_PAGE,
                    Shading::Path => RUIN_SHADING_PATH,
                    Shading::Filter => RUIN_SHADING_FILTER,
                    Shading::Clipped => RUIN_SHADING_CLIPPED,
                    Shading::ClippedFilter => RUIN_SHADING_CLIPPED_FILTER,
                },
            }));
            put(count, runs.len());
            Ok(runs.as_ptr())
        })
    }
}

enum Batching {
    None,
    Trimmed,
    Images,
    Textures,
}

unsafe fn pass_items(core: *mut RuinCore, pass: u32, count: *mut usize, batched: Batching) -> *const RuinPassItem {
    // SAFETY: the caller promises `core` is null or live, and `count` null or writable.
    unsafe {
        put(count, 0);
        with(core, std::ptr::null(), |c| {
            let i = pass_index(c, pass)?;
            let RuinCore { core, items, .. } = c;
            items.clear();
            // A trimmed instance's rectangles come in the order they're kept.
            let (trims, mut trim) = (core.trimmed(i), 0usize);
            let mut convert = |item: &PassItem| {
                let none = RuinPassItem {
                    pass: RUIN_NO_PASS,
                    mask_pass: RUIN_NO_PASS,
                    ..RuinPassItem::default()
                };
                match *item {
                    PassItem::Textured(id, ref r) => RuinPassItem {
                        kind: RUIN_ITEM_IMAGE,
                        first: r.start,
                        end: r.end,
                        texture: id,
                        ..none
                    },
                    PassItem::Instances(ref r) => RuinPassItem {
                        kind: RUIN_ITEM_INSTANCES,
                        first: r.start,
                        end: r.end,
                        ..none
                    },
                    PassItem::Trimmed(instance, rect) => {
                        let k = trim
                            + trims[trim..]
                                .iter()
                                .position(|&t| t == (instance, rect))
                                .expect("a trimmed item's rectangle is kept");
                        trim = k + 1;
                        RuinPassItem {
                            kind: RUIN_ITEM_TRIMMED,
                            first: instance,
                            end: instance + 1,
                            index: k as u32,
                            texture: core.texture_of(instance).unwrap_or(0),
                            ..none
                        }
                    }
                    PassItem::Layer(child, instance) => RuinPassItem {
                        kind: RUIN_ITEM_LAYER,
                        pass: child as u32,
                        first: instance,
                        end: instance + 1,
                        ..none
                    },
                    PassItem::Masked(content, mask, instance) => RuinPassItem {
                        kind: RUIN_ITEM_MASKED,
                        pass: content as u32,
                        mask_pass: mask.map_or(RUIN_NO_PASS, |m| m as u32),
                        first: instance,
                        end: instance + 1,
                        ..none
                    },
                    PassItem::Host(h) => RuinPassItem {
                        kind: RUIN_ITEM_HOST,
                        index: h as u32,
                        ..none
                    },
                    PassItem::Effect(e) => RuinPassItem {
                        kind: RUIN_ITEM_EFFECT,
                        index: e as u32,
                        ..none
                    },
                    PassItem::Backdrop(k) => RuinPassItem {
                        kind: RUIN_ITEM_BACKDROP,
                        pass: core.backdrop_passes(k).start.saturating_sub(1) as u32,
                        index: k as u32,
                        ..none
                    },
                }
            };
            match batched {
                Batching::Images => items.extend(core.image_batches(i).map(|item| convert(&item))),
                Batching::Textures => items.extend(core.texture_batches(i).map(|item| convert(&item))),
                Batching::None => items.extend(core.whole_draw_items(i).map(|item| convert(&item))),
                Batching::Trimmed => items.extend(core.draw_items(i).map(|item| convert(&item))),
            }
            put(count, items.len());
            Ok(items.as_ptr())
        })
    }
}

/// The current instance address space, including unused reserved slots. A per-instance
/// texture-selector buffer needs this many entries, independently of retained buffer capacity.
///
/// # Safety
/// `core` is null or a live core.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_core_instance_count(core: *mut RuinCore) -> u32 {
    // SAFETY: the caller promises `core` is null or live.
    unsafe { with(core, 0, |c| Ok(c.core.instance_count())) }
}

/// The instances of pictures with a texture of their own, and its id. Other images use the atlas.
/// Refresh the backend's resolved table after core changes or texture-registration
/// changes. Valid until a core mutation or the next call to this function.
///
/// # Safety
/// `core` is null or a live core; `count` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_core_image_sources(core: *mut RuinCore, count: *mut usize) -> *const RuinImageSource {
    // SAFETY: the caller promises `core` is null or live and `count` null or writable.
    unsafe {
        put(count, 0);
        with(core, std::ptr::null(), |c| {
            c.image_sources.clear();
            c.image_sources.extend(
                c.core
                    .image_sources()
                    .map(|(instance, texture)| RuinImageSource { texture, instance }),
            );
            put(count, c.image_sources.len());
            Ok(c.image_sources.as_ptr())
        })
    }
}

/// Primary texture sources for ruin_core_pass_items_bindless, each with a unique
/// global instance. Other IMAGE instances and all FIELD instances use the atlas.
/// Refresh after core changes, target allocation or texture-registration changes.
/// Valid until a core mutation or the next call to this function.
///
/// # Safety
/// `core` is null or a live core; `count` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_core_texture_sources(core: *mut RuinCore, count: *mut usize) -> *const RuinTextureSource {
    // SAFETY: the caller promises `core` is null or live and `count` null or writable.
    unsafe {
        put(count, 0);
        with(core, std::ptr::null(), |c| {
            c.texture_sources.clear();
            c.texture_sources
                .extend(c.core.texture_sources().map(|(instance, source)| {
                    let (texture, pass) = match source {
                        TextureSource::Image(key) => (key, RUIN_NO_PASS),
                        TextureSource::Layer(pass) => (0, pass as u32),
                    };
                    RuinTextureSource {
                        texture,
                        instance,
                        pass,
                    }
                }));
            put(count, c.texture_sources.len());
            Ok(c.texture_sources.as_ptr())
        })
    }
}

/// Writes where the host draws canvas `host` of pass `pass` (a [`RUIN_ITEM_HOST`] item's `index`) to `out`.
///
/// # Safety
///
/// `core` is null or a live core; `out` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_core_host_place(
    core: *mut RuinCore,
    pass: u32,
    host: u32,
    out: *mut RuinHostPlace,
) -> RuinStatus {
    // SAFETY: the caller promises the handles are null or live, and `out` null or writable.
    unsafe {
        with_status(core, |c| {
            let i = pass_index(c, pass)?;
            if !c.core.passes()[i].items.contains(&PassItem::Host(host as usize)) {
                return Err(Fail::range(format!("pass {pass} has no canvas {host}")));
            }
            let place = match c.core.host_place(i, host as usize) {
                Some(p) => RuinHostPlace {
                    node: handle_of(p.node),
                    visible: 1,
                    target_size: [p.target_size.0, p.target_size.1],
                    origin: [p.origin.0, p.origin.1],
                    rect: p.rect,
                    radii: p.radii,
                    scissor: p.scissor,
                    target: if i == 0 { 0 } else { c.core.passes()[i].target as u32 },
                },
                None => RuinHostPlace::default(),
            };
            put(out, place);
            Ok(())
        })
    }
}

/// Writes where effect `effect` of pass `pass` (a [`RUIN_ITEM_EFFECT`] item's `index`) draws to `out`.
///
/// # Safety
///
/// `core` is null or a live core; `out` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_core_effect_place(
    core: *mut RuinCore,
    pass: u32,
    effect: u32,
    out: *mut RuinEffectPlace,
) -> RuinStatus {
    // SAFETY: the caller promises `core` is null or live, and `out` null or writable.
    unsafe {
        with_status(core, |c| {
            let i = pass_index(c, pass)?;
            if !c.core.passes()[i].items.contains(&PassItem::Effect(effect as usize)) {
                return Err(Fail::range(format!("pass {pass} has no effect {effect}")));
            }
            let place = match c.core.effect_place(i, effect as usize) {
                Some(p) => RuinEffectPlace {
                    visible: 1,
                    first: p.instances.start,
                    end: p.instances.end,
                    globals_offset: p.globals as u32,
                    scissor: p.scissor,
                },
                None => RuinEffectPlace::default(),
            };
            put(out, place);
            Ok(())
        })
    }
}

/// Writes what backdrop `backdrop` of pass `pass` (a [`RUIN_ITEM_BACKDROP`] item's `index`) copies, and the
/// passes it draws then, to `out`.
///
/// # Safety
///
/// `core` is null or a live core; `out` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_core_backdrop_copy(
    core: *mut RuinCore,
    pass: u32,
    backdrop: u32,
    out: *mut RuinBackdropCopy,
) -> RuinStatus {
    // SAFETY: the caller promises `core` is null or live, and `out` null or writable.
    unsafe {
        with_status(core, |c| {
            let i = pass_index(c, pass)?;
            let k = backdrop as usize;
            if !c.core.passes()[i].items.contains(&PassItem::Backdrop(k)) {
                return Err(Fail::range(format!("pass {pass} has no backdrop {backdrop}")));
            }
            let passes = c.core.backdrop_passes(k);
            let into = passes.start.saturating_sub(1);
            let p = &c.core.passes()[into];
            let (offset, (w, h)) = (p.offset, p.size());
            let copy = c.core.backdrop_copy(i, k);
            let ([x, y, cw, ch], [dx, dy]) = copy.map_or(([0; 4], [0; 2]), |b| (b.src, b.dst));
            put(
                out,
                RuinBackdropCopy {
                    src: [x, y, cw, ch],
                    pass: into as u32,
                    dst: [dx, dy],
                    covers: u32::from(
                        cw > 0
                            && dx <= offset[0]
                            && dy <= offset[1]
                            && dx + cw >= offset[0] + w
                            && dy + ch >= offset[1] + h,
                    ),
                    first_pass: passes.start as u32,
                    end_pass: passes.end as u32,
                },
            );
            Ok(())
        })
    }
}

/// The page's canvas color, premultiplied: its root's background, or its body's, or else transparent. It's drawn
/// as pass 0's first instance, over what the backend's own target held, so a backend needn't clear to it.
///
/// # Safety
///
/// `core` is null or a live core.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_core_canvas(core: *mut RuinCore) -> RuinColor {
    // SAFETY: the caller promises `core` is null or live.
    unsafe {
        with(core, RuinColor::default(), |c| {
            let k = c.core.canvas();
            Ok(RuinColor {
                r: k.r * k.a,
                g: k.g * k.a,
                b: k.b * k.a,
                a: k.a,
            })
        })
    }
}

/// Sets the backend's own target's size and the page pixel at its top-left corner: to scroll the page, or draw a
/// part of it. It's one small write. A `width` or `height` of 0 goes back to what the core does by itself: the
/// document's target size, from the page's top left.
///
/// # Safety
///
/// `core` is null or a live core.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_core_set_view(
    core: *mut RuinCore,
    width: u32,
    height: u32,
    x: f32,
    y: f32,
) -> RuinStatus {
    // SAFETY: the caller promises `core` is null or live.
    unsafe {
        with_status(core, |c| {
            if width == 0 || height == 0 {
                c.view = None;
                if c.target != (0, 0) {
                    c.core.set_view(c.target, (0.0, 0.0));
                }
                return Ok(());
            }
            c.view = Some(((width, height), (x, y)));
            c.core.set_view((width, height), (x, y));
            Ok(())
        })
    }
}

/// The backend's own target's size and the page pixel at its top-left corner, as the core draws them (all 0
/// before the first update).
///
/// # Safety
///
/// `core` is null or a live core.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_core_view(core: *mut RuinCore) -> RuinView {
    // SAFETY: the caller promises `core` is null or live.
    unsafe {
        with(core, RuinView::default(), |c| {
            Ok(c.core
                .view()
                .map_or(RuinView::default(), |((width, height), (x, y))| RuinView {
                    width,
                    height,
                    x,
                    y,
                }))
        })
    }
}

/// Sets the time transitions are drawn at, in seconds on the document's clock: a write of four bytes.
/// [`ruin_core_update`] does this by itself; it's for a host that draws a frame without updating the document.
///
/// # Safety
///
/// `core` is null or a live core.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_core_set_time(core: *mut RuinCore, seconds: f64) -> RuinStatus {
    // SAFETY: the caller promises `core` is null or live.
    unsafe {
        with_status(core, |c| {
            c.core.set_time(seconds);
            Ok(())
        })
    }
}

/// Caps the bytes the atlas may take, [`RUIN_ATLAS_BUDGET`](crate::records::RUIN_ATLAS_BUDGET) to begin with. At 16 MiB
/// (or its budget, if that's less) the pages of masks a frame doesn't draw are let go of, least recently used first,
/// before it grows; it takes more only for a frame whose own masks need it, and gives it back after a while of frames
/// that don't.
///
/// # Safety
///
/// `core` is null or a live core.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_core_set_atlas_budget(core: *mut RuinCore, bytes: u64) -> RuinStatus {
    // SAFETY: the caller promises `core` is null or live.
    unsafe {
        with_status(core, |c| {
            c.core.set_atlas_budget(bytes);
            Ok(())
        })
    }
}

/// Caps the bytes pictures may take on the GPU, [`RUIN_IMAGE_BUDGET`](crate::records::RUIN_IMAGE_BUDGET) to begin with:
/// their own textures and the image atlas. Where a page's pictures don't fit, the biggest are drawn from smaller mip
/// levels, softer, until they do. A host's own textures don't count.
///
/// # Safety
///
/// `core` is null or a live core.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_core_set_image_budget(core: *mut RuinCore, bytes: u64) -> RuinStatus {
    // SAFETY: the caller promises `core` is null or live.
    unsafe {
        with_status(core, |c| {
            c.core.set_image_budget(bytes);
            Ok(())
        })
    }
}

/// Caps the texels a frame's layers may have, [`RUIN_LAYER_BUDGET`](crate::records::RUIN_LAYER_BUDGET) to begin
/// with: a layer opened past it fades each thing it draws on its own. It takes effect from the next full build.
///
/// # Safety
///
/// `core` is null or a live core.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_core_set_layer_budget(core: *mut RuinCore, texels: u64) -> RuinStatus {
    // SAFETY: the caller promises `core` is null or live.
    unsafe {
        with_status(core, |c| {
            c.core.set_layer_budget(texels);
            Ok(())
        })
    }
}

/// How the atlas is doing.
///
/// # Safety
///
/// `core` is null or a live core.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_core_atlas_stats(core: *mut RuinCore) -> RuinAtlasStats {
    // SAFETY: the caller promises `core` is null or live.
    unsafe { with(core, RuinAtlasStats::default(), |c| Ok(stats(c.core.atlas_stats()))) }
}

/// How the image atlas is doing: its `masks` count image levels.
///
/// # Safety
///
/// `core` is null or a live core.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_core_image_atlas_stats(core: *mut RuinCore) -> RuinAtlasStats {
    // SAFETY: the caller promises `core` is null or live.
    unsafe {
        with(core, RuinAtlasStats::default(), |c| {
            Ok(stats(c.core.image_atlas_stats()))
        })
    }
}

/// How much GPU memory pictures take.
///
/// # Safety
///
/// `core` is null or a live core.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_core_image_stats(core: *mut RuinCore) -> RuinImageStats {
    // SAFETY: the caller promises `core` is null or live.
    unsafe {
        with(core, RuinImageStats::default(), |c| {
            let s = c.core.image_stats();
            Ok(RuinImageStats {
                bytes: s.bytes,
                spare_bytes: s.spare_bytes,
                atlas_bytes: s.atlas_bytes,
                budget: s.budget,
                textures: s.textures as u32,
                spare: s.spare as u32,
                longest_side: s.longest_side,
                reserved: 0,
            })
        })
    }
}

fn stats(s: ruin::render::AtlasStats) -> RuinAtlasStats {
    RuinAtlasStats {
        size: s.size,
        limit: s.limit,
        layers: s.layers,
        max_layers: s.max_layers,
        pages: s.pages,
        used_pages: s.used_pages,
        masks: s.masks as u64,
        evicted_pages: s.evicted_pages,
        clears: s.clears,
    }
}

/// Keeps colors brighter than white (`color(srgb-linear 4 2 1)`) as they are, for a float target, rather than clip them
/// to it, which it does at first. The page is then drawn with the HDR shaders
/// ([`ruin_shader_wgsl_hdr`](crate::shaders::ruin_shader_wgsl_hdr), or the HLSL with `RUIN_HDR` defined as 1), and
/// [`ruin_core_lights`] in a texture at [`RUIN_BINDING_LIGHTS`](crate::records::RUIN_BINDING_LIGHTS). What the target holds is
/// for the host to bloom, tone map and show. The next [`ruin_core_update`] builds the frame again. It doesn't change what
/// `@media (dynamic-range: high)` answers: [`ruin_document_set_high_dynamic_range`](crate::environment::ruin_document_set_high_dynamic_range) does.
///
/// # Safety
///
/// `core` is null or a live core.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_core_keep_light(core: *mut RuinCore, on: bool) -> RuinStatus {
    // SAFETY: the caller promises `core` is null or live.
    unsafe {
        with_status(core, |c| {
            c.core.keep_light(on);
            c.list.forget();
            c.seen = 0;
            Ok(())
        })
    }
}

/// Whether anything drawn is brighter than white, so there's something to bloom: only a core that keeps light says so
/// ([`ruin_core_keep_light`]). A host's own canvases and textures may be all the same.
///
/// # Safety
///
/// `core` is null or a live core.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_core_has_light(core: *mut RuinCore) -> bool {
    // SAFETY: the caller promises `core` is null or live.
    unsafe { with(core, false, |c| Ok(c.core.has_light())) }
}

/// The colors brighter than white, their count at `count`, and at `changed` the first that changed since
/// [`ruin_core_clear_writes`]: copy it and those after it to the texture at
/// [`RUIN_BINDING_LIGHTS`](crate::records::RUIN_BINDING_LIGHTS), color `i` to texel (`i % 256`, `i / 256`); it's `count` when none did.
/// There are at most 65536, so a texture 256 texels square holds all there can be. One that's replaced for a bigger is
/// written whole. They're valid until the core changes, or it's cleared.
///
/// # Safety
///
/// `core` is null or a live core; `count` and `changed` are null or writable.
#[unsafe(no_mangle)]
#[cfg_attr(abi, out(changed))]
pub unsafe extern "C" fn ruin_core_lights(
    core: *mut RuinCore,
    count: *mut usize,
    changed: *mut usize,
) -> *const RuinLight {
    // SAFETY: the caller promises `core` is null or live, and `count` and `changed` null or writable.
    unsafe {
        put(count, 0);
        put(changed, 0);
        with(core, std::ptr::null(), |c| {
            let lights = c.core.lights();
            put(count, lights.len());
            put(changed, c.core.lights_changed().unwrap_or(lights.len()));
            // A color is four floats, as a `RuinLight` is.
            Ok(lights.as_ptr().cast::<RuinLight>())
        })
    }
}

/// Forgets the glyphs and paths the atlas holds, for a page whose fonts changed. A core given another document
/// does this by itself.
///
/// # Safety
///
/// `core` is null or a live core.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_core_forget_glyphs(core: *mut RuinCore) -> RuinStatus {
    // SAFETY: the caller promises `core` is null or live.
    unsafe {
        with_status(core, |c| {
            c.core.forget_glyphs();
            c.list.forget();
            c.seen = 0;
            Ok(())
        })
    }
}

/// Bytes the last update wrote to buffers (not counting the atlas).
///
/// # Safety
///
/// `core` is null or a live core.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_core_uploaded(core: *mut RuinCore) -> u64 {
    // SAFETY: the caller promises `core` is null or live.
    unsafe { with(core, 0, |c| Ok(c.core.uploaded())) }
}
