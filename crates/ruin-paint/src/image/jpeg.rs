//! JPEG: baseline and progressive, in grayscale, YCbCr, RGB or CMYK, turned upright by its EXIF orientation.

use zune_jpeg::JpegDecoder;
use zune_jpeg::zune_core::bytestream::ZCursor;
use zune_jpeg::zune_core::colorspace::ColorSpace;
use zune_jpeg::zune_core::options::DecoderOptions;

use crate::image::{Error, Image, MAX_SIDE, orient};

pub(crate) fn decode(bytes: &[u8]) -> Result<Image, Error> {
    // RGB, not RGBA: zune-jpeg 0.5.15 turns CMYK and YCCK into RGBA 3 bytes a step, misplacing every pixel. A
    // JPEG has no alpha to keep.
    let options = DecoderOptions::default()
        .jpeg_set_out_colorspace(ColorSpace::RGB)
        .set_max_width(MAX_SIDE as usize)
        .set_max_height(MAX_SIDE as usize);
    let mut decoder = JpegDecoder::new_with_options(ZCursor::new(bytes), options);
    decoder.decode_headers().map_err(|_| Error::Malformed("JPEG"))?;
    let info = decoder.info().ok_or(Error::Malformed("JPEG"))?;
    let (width, height) = (u32::from(info.width), u32::from(info.height));
    crate::image::check(width, height)?;
    let rgb = decoder.decode().map_err(|_| Error::Malformed("JPEG"))?;
    if decoder.output_colorspace() != Some(ColorSpace::RGB) || rgb.len() != width as usize * height as usize * 3 {
        return Err(Error::Unsupported("JPEG in a color space Ruin can't turn into RGB"));
    }
    let mut pixels = Vec::with_capacity(rgb.len() / 3 * 4);
    for p in rgb.as_chunks::<3>().0 {
        pixels.extend_from_slice(&[p[0], p[1], p[2], 255]);
    }
    let (width, height, pixels, o) = orient::upright(decoder.exif().map(Vec::as_slice), width, height, pixels);
    Ok(Image::from_rgba8(width, height, pixels)?.with_orientation(o))
}
