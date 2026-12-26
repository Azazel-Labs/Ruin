//! Engine-owned texture sources for markup images, backgrounds and nine-slice borders.
#![cfg_attr(abi, flags(RuinTextureFlags = RUIN_TEXTURE_*))]

use crate::document::RuinDocument;
use crate::ffi::{Fail, RuinStatus, RuinStr, with_status};
use crate::immediate_widgets::{slice, string};

/// A texture's texels aren't multiplied by their alpha ([`ruin_document_set_image_texture_as`]).
pub const RUIN_TEXTURE_STRAIGHT: u32 = 1;
/// A texture is read as linear light: it's in an sRGB format, or a float one ([`ruin_document_set_image_texture_as`]).
pub const RUIN_TEXTURE_LINEAR: u32 = 2;
/// A texture is opaque whatever its alpha holds, as many a render target is ([`ruin_document_set_image_texture_as`]).
pub const RUIN_TEXTURE_OPAQUE: u32 = 4;

/// Has the image address `src` draw from a texture of the host's own, such as a render target, named by an opaque nonzero
/// key: every img/src, background-image, mask and border-image that says `src`, sprites included. It draws as any
/// picture does, with object-fit, corners, clips and filters, and is never copied: `ruin_core_texture_writes` hands the
/// backend the key, and the items that draw it name that write's id.
///
/// The texture is single-sampled 2D, `width` by `height`, with premultiplied sRGB-encoded RGBA read as it is (a
/// non-sRGB view); [`ruin_document_set_image_texture_as`] takes others. The host owns it, synchronizes writes to it before
/// draws, and resolves MSAA first. What's in it may change every frame without a document update. Resize it by calling this
/// again as the new texture is bound.
///
/// The optional reference, `width * height` straight-alpha RGBA8 pixels, is copied for the CPU renderer; pass null and
/// zero for nothing there.
/// # Safety
/// `doc` is live and exclusive; src and reference bytes are readable for this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_set_image_texture(
    doc: *mut RuinDocument,
    src: RuinStr,
    width: u32,
    height: u32,
    texture: u64,
    reference: *const u8,
    reference_len: usize,
) -> RuinStatus {
    // SAFETY: this function and the one it calls have the same contract.
    unsafe { ruin_document_set_image_texture_as(doc, src, width, height, texture, 1, 0, reference, reference_len) }
}

/// [`ruin_document_set_image_texture`] for a texture with `levels` mip levels, the full one included, and texels of
/// another kind: `flags` is 0 or [`RUIN_TEXTURE_STRAIGHT`], [`RUIN_TEXTURE_LINEAR`] and [`RUIN_TEXTURE_OPAQUE`], or'ed. A
/// texture drawn smaller than it is draws from the mip level that suits its size
/// ([`RuinTextureWrite::level`](crate::render::RuinTextureWrite)).
/// # Safety
/// `doc` is live and exclusive; src and reference bytes are readable for this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_set_image_texture_as(
    doc: *mut RuinDocument,
    src: RuinStr,
    width: u32,
    height: u32,
    texture: u64,
    levels: u32,
    flags: u32,
    reference: *const u8,
    reference_len: usize,
) -> RuinStatus {
    // SAFETY: the caller lends the document and readable input views for the duration of this call.
    unsafe {
        with_status(doc, |d| {
            let src = string(src)?;
            if flags & !(RUIN_TEXTURE_STRAIGHT | RUIN_TEXTURE_LINEAR | RUIN_TEXTURE_OPAQUE) != 0 {
                return Err(Fail::range(format!("{flags} has flags no texture has")));
            }
            // Validate dimensions and key before reading a potentially large reference.
            let mut image =
                ruin::image::Image::external(width, height, texture).map_err(|e| Fail::range(e.to_string()))?;
            let most = width.max(height).ilog2() + 1;
            if levels == 0 || levels > most {
                return Err(Fail::range(format!(
                    "a {width} by {height} texture has 1 to {most} mip levels, not {levels}"
                )));
            }
            if reference_len != 0 {
                let expected = (width as usize)
                    .checked_mul(height as usize)
                    .and_then(|n| n.checked_mul(4));
                if Some(reference_len) != expected {
                    return Err(Fail::range("reference must contain width * height * 4 bytes"));
                }
                image = ruin::image::Image::from_rgba8(width, height, slice(reference, reference_len)?.to_vec())
                    .and_then(|i| i.with_texture(texture))
                    .map_err(|e| Fail::range(e.to_string()))?;
            }
            let image = image.with_texels(ruin::image::Texels {
                levels,
                linear: flags & RUIN_TEXTURE_LINEAR != 0,
                straight: flags & RUIN_TEXTURE_STRAIGHT != 0,
                opaque: flags & RUIN_TEXTURE_OPAQUE != 0,
            });
            d.doc.set_image(src, std::sync::Arc::new(image));
            Ok(())
        })
    }
}
