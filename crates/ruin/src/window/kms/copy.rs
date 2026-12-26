//! The page's picture and the mouse's arrow, into the screen's memory. Its rows are `pitch` bytes, of pixels of four:
//! blue, green, red and nothing.

use super::arrow::Arrow;
use crate::document::Image;

/// A piece of the screen, in device pixels: x, y, width, height.
pub(super) type Rect = (u32, u32, u32, u32);

/// The page's picture, the screen's size.
#[derive(Clone, Copy)]
pub(super) enum Picture<'a> {
    Image(&'a Image),
    /// 0xRRGGBB pixels, row by row.
    Flat(&'a [u32]),
}

/// Copies `rect` of the picture.
pub(super) fn copy(picture: Picture<'_>, size: (u32, u32), rect: Rect, memory: &mut [u8], pitch: usize) {
    let (x, y) = (rect.0.min(size.0), rect.1.min(size.1));
    let (w, h) = (rect.2.min(size.0 - x), rect.3.min(size.1 - y));
    let (x, w, across) = (x as usize, w as usize, size.0 as usize);
    for row in y as usize..(y + h) as usize {
        let to = memory[row * pitch + x * 4..][..w * 4].as_chunks_mut::<4>().0;
        let from = row * across + x;
        match picture {
            Picture::Image(image) => {
                let from = image.pixels[from * 4..][..w * 4].as_chunks::<4>().0;
                for (d, s) in to.iter_mut().zip(from) {
                    *d = [s[2], s[1], s[0], 0];
                }
            }
            Picture::Flat(pixels) => {
                for (d, s) in to.iter_mut().zip(&pixels[from..][..w]) {
                    *d = s.to_le_bytes();
                }
            }
        }
    }
}

/// Lays the arrow over the picture, its tip at `at`, and says where it is.
pub(super) fn lay(
    arrow: &Arrow,
    at: (f32, f32),
    picture: Picture<'_>,
    size: (u32, u32),
    memory: &mut [u8],
    pitch: usize,
) -> Option<Rect> {
    let (left, top) = (at.0 as i32 - arrow.tip.0, at.1 as i32 - arrow.tip.1);
    let (x0, y0) = (left.max(0), top.max(0));
    let x1 = (left + arrow.size.0 as i32).min(size.0 as i32);
    let y1 = (top + arrow.size.1 as i32).min(size.1 as i32);
    if x0 >= x1 || y0 >= y1 {
        return None;
    }
    for y in y0..y1 {
        for x in x0..x1 {
            let from = y as usize * size.0 as usize + x as usize;
            // The picture's own pixel is under it, as reading the screen's memory is slow.
            let under = match picture {
                Picture::Image(image) => {
                    let p = &image.pixels[from * 4..][..4];
                    u32::from_be_bytes([0, p[0], p[1], p[2]])
                }
                Picture::Flat(pixels) => pixels[from],
            };
            let pixel = arrow.over((x - left) as u32, (y - top) as u32, under);
            memory[y as usize * pitch + x as usize * 4..][..4].copy_from_slice(&pixel.to_le_bytes());
        }
    }
    Some((x0 as u32, y0 as u32, (x1 - x0) as u32, (y1 - y0) as u32))
}
