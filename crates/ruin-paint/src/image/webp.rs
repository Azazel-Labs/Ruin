//! WebP: lossy or lossless, with or without alpha (an animation's first frame), turned upright by its EXIF
//! orientation.

use std::io::Cursor;

use crate::image::{Error, Image, orient};

pub(crate) fn decode(bytes: &[u8]) -> Result<Image, Error> {
    let bad = |_| Error::Malformed("WebP");
    let mut decoder = image_webp::WebPDecoder::new(Cursor::new(bytes)).map_err(bad)?;
    let (width, height) = decoder.dimensions();
    crate::image::check(width, height)?;
    let size = decoder.output_buffer_size().ok_or(Error::Size(width, height))?;
    let mut buf = vec![0; size];
    decoder.read_image(&mut buf).map_err(bad)?;
    let pixels = if decoder.has_alpha() {
        buf
    } else {
        let mut out = Vec::with_capacity(buf.len() / 3 * 4);
        for p in buf.as_chunks::<3>().0 {
            out.extend_from_slice(&[p[0], p[1], p[2], 255]);
        }
        out
    };
    let animated = decoder.is_animated() && decoder.num_frames() > 1;
    let exif = decoder.exif_metadata().ok().flatten();
    let (width, height, pixels, o) = orient::upright(exif.as_deref(), width, height, pixels);
    Ok(Image::from_rgba8(width, height, pixels)?
        .with_animated(animated)
        .with_orientation(o))
}
