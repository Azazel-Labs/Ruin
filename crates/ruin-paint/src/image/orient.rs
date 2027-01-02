//! EXIF orientation: the turn or flip a camera records instead of moving its pixels, which CSS's default
//! `image-orientation: from-image` applies.

/// Where the pixel at (`x`, `y`) of an image shown in orientation `o` is stored, for one stored `w` by `h`.
pub(crate) fn stored_at(o: u8, w: u32, h: u32, x: u32, y: u32) -> (u32, u32) {
    match o {
        2 => (w - 1 - x, y),
        3 => (w - 1 - x, h - 1 - y),
        4 => (x, h - 1 - y),
        5 => (y, x),
        6 => (y, h - 1 - x),
        7 => (w - 1 - y, h - 1 - x),
        8 => (w - 1 - y, x),
        _ => (x, y),
    }
}
