//! GIF: its first frame, on a transparent screen of the file's size.

use crate::image::{Error, Image};

pub(crate) fn decode(bytes: &[u8]) -> Result<Image, Error> {
    let bad = |_| Error::Malformed("GIF");
    let mut options = ::gif::DecodeOptions::new();
    options.set_color_output(::gif::ColorOutput::RGBA);
    let mut decoder = options.read_info(bytes).map_err(bad)?;
    let (width, height) = (u32::from(decoder.width()), u32::from(decoder.height()));
    crate::image::check(width, height)?;
    let (w, h) = (width as usize, height as usize);
    let mut screen = vec![0; w * h * 4];
    let frame = decoder
        .read_next_frame()
        .map_err(bad)?
        .ok_or(Error::Malformed("GIF without a frame"))?;
    let (left, top) = (usize::from(frame.left), usize::from(frame.top));
    let fw = usize::from(frame.width);
    // The part of the frame on the screen: a frame may reach past it.
    for (y, row) in frame.buffer.chunks_exact(fw * 4).enumerate() {
        let sy = top + y;
        if sy >= h || left >= w {
            break;
        }
        let n = fw.min(w - left);
        screen[(sy * w + left) * 4..(sy * w + left + n) * 4].copy_from_slice(&row[..n * 4]);
    }
    let animated = decoder.next_frame_info().map_err(bad)?.is_some();
    Ok(Image::from_rgba8(width, height, screen)?.with_animated(animated))
}
