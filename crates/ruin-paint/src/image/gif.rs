//! GIF: its first frame, on a transparent screen of the file's size.

use crate::image::{Error, Image};

pub(crate) fn decode(bytes: &[u8]) -> Result<Image, Error> {
    let bad = Error::Malformed("GIF");
    let mut r = Reader(bytes);
    if !matches!(r.bytes(6), Some(b"GIF87a" | b"GIF89a")) {
        return Err(bad);
    }
    let (Some(w), Some(h)) = (r.u16(), r.u16()) else {
        return Err(bad);
    };
    let (width, height) = (w as u32, h as u32);
    crate::image::check(width, height)?;
    let (pixels, animated) = first_frame(r, w, h).ok_or(bad)?;
    Ok(Image::from_rgba8(width, height, pixels)?.with_animated(animated))
}

/// The first frame's pixels on a screen of `w` by `h`, and whether another comes after it. `r` is past the size.
fn first_frame(mut r: Reader<'_>, w: usize, h: usize) -> Option<(Vec<u8>, bool)> {
    let flags = r.u8()?;
    r.bytes(2)?;
    let shared = r.colors(flags)?;
    let mut clear = None;
    loop {
        match r.u8()? {
            0x2C => break,
            0x21 => {
                let kind = r.u8()?;
                r.blocks(|b| {
                    if kind == 0xF9 && b.len() == 4 {
                        clear = (b[0] & 1 != 0).then_some(b[3]);
                    }
                })?;
            }
            _ => return None,
        }
    }
    let (left, top, fw, fh) = (r.u16()?, r.u16()?, r.u16()?, r.u16()?);
    let flags = r.u8()?;
    let table = r.colors(flags)?.or(shared)?;
    let laced = flags & 0x40 != 0;
    let bits = u32::from(r.u8()?);
    let mut data = Vec::with_capacity(r.0.len());
    r.blocks(|b| data.extend_from_slice(b))?;
    let dots = unpack(&data, bits, fw * fh)?;
    let mut colors = [[0u8; 4]; 256];
    for (c, t) in colors.iter_mut().zip(table.as_chunks::<3>().0) {
        *c = [t[0], t[1], t[2], 255];
    }
    if let Some(i) = clear {
        colors[usize::from(i)] = [0; 4];
    }
    let mut pixels = vec![0u8; w * h * 4];
    // Interlaced: every 8th row, those between, and so on.
    let order = [(0, 8), (4, 8), (2, 4), (1, 2)]
        .into_iter()
        .flat_map(|(from, by)| (from..fh).step_by(by));
    let mut rows = dots.chunks_exact(fw.max(1));
    let mut put = |y: usize| {
        let Some(row) = rows.next() else { return };
        if top + y < h && left < w {
            let n = fw.min(w - left);
            let at = ((top + y) * w + left) * 4;
            for (o, &i) in pixels[at..at + n * 4].as_chunks_mut::<4>().0.iter_mut().zip(row) {
                *o = colors[usize::from(i)];
            }
        }
    };
    if laced {
        order.for_each(&mut put);
    } else {
        (0..fh).for_each(&mut put);
    }
    // A file cut off past its first frame still shows it.
    let animated = loop {
        match r.u8() {
            Some(0x2C) => break true,
            Some(0x21) if r.u8().and_then(|_| r.blocks(|_| {})).is_some() => {}
            _ => break false,
        }
    };
    Some((pixels, animated))
}

struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn bytes(&mut self, n: usize) -> Option<&'a [u8]> {
        let (head, rest) = self.0.split_at_checked(n)?;
        self.0 = rest;
        Some(head)
    }

    fn u8(&mut self) -> Option<u8> {
        Some(self.bytes(1)?[0])
    }

    fn u16(&mut self) -> Option<usize> {
        let b = self.bytes(2)?;
        Some(usize::from(u16::from_le_bytes([b[0], b[1]])))
    }

    /// The color table a size byte says there is.
    fn colors(&mut self, flags: u8) -> Option<Option<&'a [u8]>> {
        if flags & 0x80 == 0 {
            return Some(None);
        }
        self.bytes(3 << ((flags & 7) + 1)).map(Some)
    }

    /// Goes past a run of sub-blocks, each given to `each`.
    fn blocks(&mut self, mut each: impl FnMut(&'a [u8])) -> Option<()> {
        loop {
            let n = usize::from(self.u8()?);
            if n == 0 {
                return Some(());
            }
            each(self.bytes(n)?);
        }
    }
}

/// GIF's LZW: `size` color numbers from codes that start at `bits` + 1 bits. What a code stands for is always
/// somewhere in what's been written already, so the codes are places there.
fn unpack(data: &[u8], bits: u32, size: usize) -> Option<Vec<u8>> {
    // A code stands for 4096 bytes at most, so a frame's size that its codes can't fill is a lie, and takes no memory.
    if !(1..=11).contains(&bits) || size > (data.len() * 8 / (bits as usize + 1)).saturating_mul(4096) {
        return None;
    }
    let mut out = vec![0u8; size];
    let clear = 1usize << bits;
    let mut words = [(0u32, 0u32); 4096];
    let (mut next, mut width) = (clear + 2, bits + 1);
    let mut before: Option<(usize, usize)> = None;
    let (mut buf, mut n, mut pos, mut at) = (0u64, 0u32, 0usize, 0usize);
    while at < size {
        if n < width {
            if let Some(word) = data.get(pos..pos + 4) {
                buf |= u64::from(u32::from_le_bytes(word.try_into().unwrap())) << n;
                pos += 4;
                n += 32;
            } else {
                while pos < data.len() {
                    buf |= u64::from(data[pos]) << n;
                    pos += 1;
                    n += 8;
                }
                if n < width {
                    return None;
                }
            }
        }
        let code = (buf & ((1 << width) - 1)) as usize;
        buf >>= width;
        n -= width;
        if code == clear {
            (next, width, before) = (clear + 2, bits + 1, None);
            continue;
        }
        if code == clear + 1 {
            break;
        }
        // The code this one makes: the last one's word, and the byte after it, which is this one's first.
        if let Some((from, len)) = before
            && next < 4096
        {
            words[next] = (from as u32, len as u32 + 1);
            next += 1;
            if next == 1 << width && width < 12 {
                width += 1;
            }
        }
        let start = at;
        if code < clear {
            out[at] = code as u8;
            at += 1;
        } else if code < next && code > clear + 1 {
            let (from, len) = (words[code].0 as usize, (words[code].1 as usize).min(size - at));
            if from + len <= at {
                if len <= 8 && at + 8 <= size && from + 8 <= at {
                    let w: [u8; 8] = out[from..from + 8].try_into().unwrap();
                    out[at..at + 8].copy_from_slice(&w);
                } else {
                    out.copy_within(from..from + len, at);
                }
            } else {
                // The word being made: its last byte is its first.
                out.copy_within(from..at, at);
                for i in at - from..len {
                    out[at + i] = out[from + i];
                }
            }
            at += len;
        } else {
            return None;
        }
        before = Some((start, at - start));
    }
    // One that ends early leaves the rest of its rows clear.
    out.truncate(at);
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    /// A GIF of one frame that fills it, its colors `i` written as (i, 255 - i, 7). `full` says what its writer does
    /// with a table of 4096 words: begins another, or keeps to the words it has.
    fn gif(w: u16, h: u16, bits: u8, dots: &[u8], laced: bool, full: bool) -> Vec<u8> {
        let mut out = b"GIF89a".to_vec();
        out.extend([w.to_le_bytes(), h.to_le_bytes()].concat());
        out.extend([0x80 | (bits - 1), 0, 0]);
        out.extend((0..1u16 << bits).flat_map(|i| [i as u8, 255 - i as u8, 7]));
        out.extend([0x2C, 0, 0, 0, 0]);
        out.extend([w.to_le_bytes(), h.to_le_bytes()].concat());
        let bits = bits.max(2);
        out.extend([if laced { 0x40 } else { 0 }, bits]);
        let clear = 1usize << bits;
        let (mut packed, mut buf, mut n) = (Vec::new(), 0u32, 0);
        let mut put = |code: usize, width: u32| {
            buf |= (code as u32) << n;
            n += width;
            while n >= 8 {
                packed.push(buf as u8);
                buf >>= 8;
                n -= 8;
            }
        };
        let mut words = HashMap::new();
        let (mut next, mut width) = (clear + 2, u32::from(bits) + 1);
        put(clear, width);
        let mut word = usize::from(dots[0]);
        for &d in &dots[1..] {
            if let Some(&longer) = words.get(&(word, d)) {
                word = longer;
                continue;
            }
            put(word, width);
            if next == 1 << width && width < 12 {
                width += 1;
            }
            if next < 4096 {
                words.insert((word, d), next);
                next += 1;
            } else if full {
                put(clear, width);
                words.clear();
                (next, width) = (clear + 2, u32::from(bits) + 1);
            }
            word = usize::from(d);
        }
        put(word, width);
        if next == 1 << width && width < 12 {
            width += 1;
        }
        put(clear + 1, width);
        put(0, 7);
        for block in packed.chunks(255) {
            out.push(block.len() as u8);
            out.extend(block);
        }
        out.extend([0, 0x3B]);
        out
    }

    #[test]
    fn frames_of_every_kind_are_read() {
        let (w, h) = (211u16, 157u16);
        for bits in [1, 2, 4, 8] {
            for (laced, full) in [(false, false), (false, true), (true, true)] {
                // Runs of one color with noise between them, so that words come both long and short.
                let mut seed = 0x9E37_79B9u32;
                let rows: Vec<Vec<u8>> = (0..h)
                    .map(|y| {
                        let dot = |x| {
                            seed ^= seed << 13;
                            seed ^= seed >> 17;
                            seed ^= seed << 5;
                            let v = if (x / 40 + y / 30) % 2 == 0 {
                                x / 9
                            } else {
                                (seed >> 16) as u16
                            };
                            v as u8 & (0xFF >> (8 - bits))
                        };
                        (0..w).map(dot).collect()
                    })
                    .collect();
                let by = [(0, 8), (4, 8), (2, 4), (1, 2)];
                let order: Vec<usize> = match laced {
                    true => by.iter().flat_map(|&(from, by)| (from..h.into()).step_by(by)).collect(),
                    false => (0..h.into()).collect(),
                };
                let dots: Vec<u8> = order.iter().flat_map(|&y| rows[y].clone()).collect();
                let image = decode(&gif(w, h, bits, &dots, laced, full)).unwrap();
                let want: Vec<u8> = rows.iter().flatten().flat_map(|&i| [i, 255 - i, 7, 255]).collect();
                assert_eq!(image.size(), (w.into(), h.into()));
                assert!(image.rgba(0) == &want[..], "{bits} bits, laced {laced}, full {full}");
            }
        }
    }

    #[test]
    fn a_file_cut_off_after_its_first_frame_still_shows_it() {
        let whole = gif(3, 1, 2, &[1, 2, 3], false, false);
        let at = whole.len() - 1;
        let image = decode(&[&whole[..at], &[0x21, 0xFF, 11]].concat()).unwrap();
        assert!(!image.is_animated());
        assert_eq!(image.rgba(0)[..4], [1, 254, 7, 255]);
        assert!(decode(&whole[..at - 3]).is_err(), "cut off in it");
    }

    #[test]
    fn a_size_that_a_file_cannot_fill_is_refused() {
        let mut file = gif(3, 1, 2, &[1, 2, 3], false, false);
        assert!(decode(&file).is_ok());
        // The frame's size, past the screen's and the colors.
        let at = 6 + 7 + 12 + 5;
        file[at..at + 4].fill(0xFF);
        assert!(decode(&file).is_err());
        file[6..10].fill(0xFF);
        assert!(matches!(decode(&file), Err(Error::Size(65535, 65535))));
    }
}
