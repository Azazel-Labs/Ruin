//! EXIF orientation: the turn or flip a camera records instead of moving its pixels, which CSS's default
//! `image-orientation: from-image` applies.

/// The orientation (1 to 8) that EXIF data `exif` records, from its TIFF header on (a leading `Exif\0\0` is
/// skipped); `None` when it records none, or isn't EXIF.
pub(crate) fn orientation(exif: &[u8]) -> Option<u16> {
    let tiff = exif.strip_prefix(b"Exif\0\0").unwrap_or(exif);
    let little = match tiff.get(..4)? {
        [b'I', b'I', 42, 0] => true,
        [b'M', b'M', 0, 42] => false,
        _ => return None,
    };
    let u16_at = |at: usize| -> Option<u16> {
        let b: [u8; 2] = tiff.get(at..at + 2)?.try_into().ok()?;
        Some(if little {
            u16::from_le_bytes(b)
        } else {
            u16::from_be_bytes(b)
        })
    };
    let u32_at = |at: usize| -> Option<u32> {
        let b: [u8; 4] = tiff.get(at..at + 4)?.try_into().ok()?;
        Some(if little {
            u32::from_le_bytes(b)
        } else {
            u32::from_be_bytes(b)
        })
    };
    let ifd = u32_at(4)? as usize;
    let entries = u16_at(ifd)? as usize;
    (0..entries).find_map(|k| {
        let entry = ifd + 2 + k * 12;
        // Tag 0x0112, a SHORT, its value in the entry itself.
        (u16_at(entry)? == 0x0112 && u16_at(entry + 2)? == 3)
            .then(|| u16_at(entry + 8))
            .flatten()
            .filter(|o| (1..=8).contains(o))
    })
}

/// `pixels` (`width` by `height`, of any number of bytes each) as orientation `o` shows them, with their new width and height.
pub(crate) fn apply(o: u16, width: u32, height: u32, pixels: Vec<u8>) -> (u32, u32, Vec<u8>) {
    if o <= 1 || o > 8 {
        return (width, height, pixels);
    }
    let (w, h) = (width as usize, height as usize);
    let (ow, oh) = if o >= 5 { (h, w) } else { (w, h) };
    let n = pixels.len() / (w * h);
    let mut out = vec![0; pixels.len()];
    for y in 0..oh {
        for x in 0..ow {
            let (sx, sy) = stored_at(o, w as u32, h as u32, x as u32, y as u32);
            let (from, to) = ((sy as usize * w + sx as usize) * n, (y * ow + x) * n);
            out[to..to + n].copy_from_slice(&pixels[from..from + n]);
        }
    }
    (ow as u32, oh as u32, out)
}

/// The orientation that undoes `o`: each is its own but the quarter turns, which undo each other.
pub(crate) fn inverse(o: u16) -> u16 {
    match o {
        6 => 8,
        8 => 6,
        o => o,
    }
}

/// Where the pixel at (`x`, `y`) of an image shown in orientation `o` is stored, for one stored `w` by `h`.
pub(crate) fn stored_at(o: u16, w: u32, h: u32, x: u32, y: u32) -> (u32, u32) {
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

/// `pixels` turned or flipped as the EXIF data `exif`, if any, says, and the orientation that was (1 for none).
pub(crate) fn upright(exif: Option<&[u8]>, width: u32, height: u32, pixels: Vec<u8>) -> (u32, u32, Vec<u8>, u16) {
    match exif.and_then(orientation) {
        Some(o) => {
            let (w, h, pixels) = apply(o, width, height, pixels);
            (w, h, pixels, o)
        }
        None => (width, height, pixels, 1),
    }
}
