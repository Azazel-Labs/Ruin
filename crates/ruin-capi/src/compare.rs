//! A backend's test: what it drew, compared with what Ruin's CPU renderer does, by the rule that Ruin's own GPU renderer is
//! held to.
//!
//! ```c
//! ruin_document_update(doc, width, height, scale);
//! ruin_core_update(core, doc);
//! my_backend_draw(core);
//! RuinImage cpu;
//! ruin_document_render_cpu(doc, &cpu);
//! RuinComparison c;
//! ruin_image_compare(&cpu, my_pixels, my_len, width, height, RUIN_PIXELS_RGBA_PREMULTIPLIED, &c);
//! ruin_image_free(&cpu);
//! if (!c.matches) printf("%llu pixels are off, the worst at %u, %u\n", c.off, c.x, c.y);
//! ```

#![cfg_attr(abi, values(RuinPixels = RUIN_PIXELS_*))]

use ruin::Image;
use ruin::test::{Drawing, Pixels};

use crate::document::{RuinImage, byte_slice};
use crate::ffi::{Fail, RuinStatus, status};

/// Pixels of red, green, blue and alpha, the colors not multiplied by it: as a [`RuinImage`] has them.
pub const RUIN_PIXELS_RGBA: u32 = 0;
/// Pixels of red, green, blue and alpha, the colors multiplied by it: as Ruin's shader draws them.
pub const RUIN_PIXELS_RGBA_PREMULTIPLIED: u32 = 1;
/// Pixels of blue, green, red and alpha, the colors multiplied by it: as Unreal and many windows have them.
pub const RUIN_PIXELS_BGRA_PREMULTIPLIED: u32 = 2;

/// How far a renderer's drawing is from the CPU's ([`ruin_image_compare`]).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RuinComparison {
    /// How many pixels are off: a channel differs by more than 3 in 255, which is rounding, over black or over white. All
    /// of them when the sizes differ.
    pub off: u64,
    /// The mean of every pixel's largest difference.
    pub mean: f64,
    /// Whether the two are the same picture: of the same size, with at most one pixel in a thousand off, and not blank where
    /// the CPU drew something.
    pub matches: bool,
    /// The largest difference in a channel, 0 to 255.
    pub worst: u32,
    /// The first pixel that differs by `worst`, from the left and from the top.
    pub x: u32,
    pub y: u32,
    /// What the CPU drew there, and what the renderer did: RGBA, premultiplied.
    pub want: [u8; 4],
    pub drawn: [u8; 4],
    /// The first and last column and row with a pixel off: left, top, right, bottom. All 0 when none is.
    pub bounds: [u32; 4],
}

/// Compares what a renderer drew with `cpu`, the same frame drawn by
/// [`ruin_document_render_cpu`](crate::document::ruin_document_render_cpu) or
/// [`ruin_document_render_cpu_over`](crate::document::ruin_document_render_cpu_over). The renderer's is `width` by `height`
/// pixels at `pixels`, `len` bytes in all: 4 for each, laid out as `format` says (one of the `RUIN_PIXELS_*`), rows from the
/// top, with nothing between them. Fails with [`RUIN_ERROR_RANGE`](crate::ffi::RUIN_ERROR_RANGE) when there are fewer bytes
/// than that, or for a format there isn't; a picture that differs is no failure, and `out` says so.
///
/// # Safety
///
/// `cpu` is null or an image that hasn't been freed; `pixels` points to `len` readable bytes; `out` is null or writable.
#[unsafe(no_mangle)]
#[cfg_attr(abi, required(out), values(format = RuinPixels))]
pub unsafe extern "C" fn ruin_image_compare(
    cpu: *const RuinImage,
    pixels: *const u8,
    len: usize,
    width: u32,
    height: u32,
    format: u32,
    out: *mut RuinComparison,
) -> RuinStatus {
    status(|| {
        // SAFETY: the caller promises `cpu` is null or an image that hasn't been freed, and `out` null or writable.
        let (cpu, out) = unsafe { (cpu.as_ref(), out.as_mut()) };
        let cpu = cpu.ok_or_else(|| Fail::null("cpu"))?;
        let out = out.ok_or_else(|| Fail::null("out"))?;
        // SAFETY: the caller promises `len` readable bytes at `pixels`; an image's pixels are its own `len` bytes.
        let (pixels, want) = unsafe {
            (
                byte_slice(pixels, len, "pixels")?,
                byte_slice(cpu.pixels, cpu.len, "cpu")?,
            )
        };
        let need = (u64::from(width) * u64::from(height)).saturating_mul(4);
        if (len as u64) < need {
            return Err(Fail::range(format!(
                "{width} by {height} pixels take {need} bytes, not {len}"
            )));
        }
        let format = match format {
            RUIN_PIXELS_RGBA => Pixels::Rgba,
            RUIN_PIXELS_RGBA_PREMULTIPLIED => Pixels::RgbaPremultiplied,
            RUIN_PIXELS_BGRA_PREMULTIPLIED => Pixels::BgraPremultiplied,
            f => return Err(Fail::range(format!("{f} isn't a layout of pixels"))),
        };
        let drawing = Drawing {
            width,
            height,
            pixels,
            format,
        };
        let compared = drawing.compare(&Image {
            width: cpu.width,
            height: cpu.height,
            pixels: want.to_vec(),
        });
        *out = RuinComparison {
            off: compared.off,
            mean: compared.mean,
            matches: compared.matches(),
            worst: compared.worst.into(),
            bounds: compared.bounds.unwrap_or_default(),
            ..RuinComparison::default()
        };
        if let Some(at) = compared.worst_at {
            (out.x, out.y, out.want, out.drawn) = (at.x, at.y, at.want, at.drawn);
        }
        Ok(())
    })
}
