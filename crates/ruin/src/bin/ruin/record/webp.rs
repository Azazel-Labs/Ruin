//! Animated WebP: each frame stores only the rectangle that changed since the one before, and a frame that changed
//! nothing makes the one before it last longer. UI changes in small places, so a clip stays small.

use image_webp::{ColorType, EncoderParams, WebPEncoder};

/// How frames are compressed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Quality {
    /// Every pixel exact: crisp text, larger files where big areas change.
    Lossless,
    /// Lossy at this quality, 0 to 100.
    Lossy(u8),
}

/// An animated WebP being written, frame by frame.
pub struct AnimatedWebp {
    width: u32,
    height: u32,
    quality: Quality,
    /// The last frame's pixels (RGB), to find what changed.
    last: Vec<u8>,
    /// Frames written, and the one waiting for its duration: its chunk with the duration left to fill in.
    chunks: Vec<u8>,
    pending: Option<Pending>,
    /// Where the clip is, in milliseconds, so durations rounded to whole milliseconds don't drift.
    shown_ms: u64,
    frames: usize,
}

struct Pending {
    /// Where its 24-bit duration is in `chunks`.
    duration_at: usize,
    start_ms: u64,
}

impl AnimatedWebp {
    pub fn new(width: u32, height: u32, quality: Quality) -> AnimatedWebp {
        AnimatedWebp {
            width,
            height,
            quality,
            last: Vec::new(),
            chunks: Vec::new(),
            pending: None,
            shown_ms: 0,
            frames: 0,
        }
    }

    /// Adds an opaque RGBA frame shown from `at_ms` milliseconds into the clip.
    pub fn frame(&mut self, rgba: &[u8], at_ms: u64) -> Result<(), String> {
        let (w, h) = (self.width as usize, self.height as usize);
        assert_eq!(rgba.len(), w * h * 4, "a frame of the clip's size");
        let rgb: Vec<u8> = rgba
            .as_chunks::<4>()
            .0
            .iter()
            .flat_map(|&[r, g, b, _]| [r, g, b])
            .collect();
        let changed = if self.last.is_empty() {
            Some((0, 0, w, h))
        } else {
            changed_rect(&self.last, &rgb, w, h)
        };
        let Some((x0, y0, x1, y1)) = changed else {
            // The same picture: the frame before lasts longer.
            return Ok(());
        };
        // Lossy frames are whole 16-pixel blocks of the picture: the encoder's blocks, which go wrong (green
        // streaks) when a frame is a sliver of a pixel or two.
        let (x0, y0, x1, y1) = match self.quality {
            Quality::Lossless => (x0, y0, x1, y1),
            Quality::Lossy(_) => {
                let (x0, x1) = blocks(x0, x1, w);
                let (y0, y1) = blocks(y0, y1, h);
                (x0, y0, x1, y1)
            }
        };
        // Frames start at even offsets.
        let (x0, y0) = (x0 & !1, y0 & !1);
        let (cw, ch) = (x1 - x0, y1 - y0);
        let mut region = Vec::with_capacity(cw * ch * 3);
        for y in y0..y1 {
            region.extend_from_slice(&rgb[(y * w + x0) * 3..(y * w + x1) * 3]);
        }
        let image = encode(&region, cw as u32, ch as u32, self.quality)?;
        self.close_pending(at_ms);
        // ANMF: where, how big, how long (filled in when the next frame comes), and no blending: its pixels
        // replace what's under them.
        let mut header = Vec::with_capacity(16);
        put24(&mut header, (x0 / 2) as u32);
        put24(&mut header, (y0 / 2) as u32);
        put24(&mut header, cw as u32 - 1);
        put24(&mut header, ch as u32 - 1);
        let duration_at = self.chunks.len() + 8 + header.len();
        put24(&mut header, 0);
        header.push(0b10);
        let mut payload = header;
        payload.extend_from_slice(&image);
        chunk(&mut self.chunks, b"ANMF", &payload);
        self.pending = Some(Pending {
            duration_at,
            start_ms: at_ms,
        });
        self.last = rgb;
        self.frames += 1;
        Ok(())
    }

    fn close_pending(&mut self, end_ms: u64) {
        if let Some(p) = self.pending.take() {
            let ms = end_ms.saturating_sub(p.start_ms).clamp(1, 0xff_ffff) as u32;
            self.chunks[p.duration_at..p.duration_at + 3].copy_from_slice(&ms.to_le_bytes()[..3]);
            self.shown_ms = end_ms;
        }
    }

    /// The file, with the last frame shown until `end_ms`, looping forever. Also how many frames it stores.
    pub fn finish(mut self, end_ms: u64) -> (Vec<u8>, usize) {
        self.close_pending(end_ms.max(self.shown_ms + 1));
        let mut body = Vec::new();
        body.extend_from_slice(b"WEBP");
        let mut vp8x = vec![0b0000_0010, 0, 0, 0];
        put24(&mut vp8x, self.width - 1);
        put24(&mut vp8x, self.height - 1);
        chunk(&mut body, b"VP8X", &vp8x);
        // White behind, and loop forever.
        chunk(&mut body, b"ANIM", &[255, 255, 255, 255, 0, 0]);
        body.extend_from_slice(&self.chunks);
        let mut file = Vec::with_capacity(body.len() + 8);
        file.extend_from_slice(b"RIFF");
        file.extend_from_slice(&(body.len() as u32).to_le_bytes());
        file.extend_from_slice(&body);
        (file, self.frames)
    }
}

/// The smallest rectangle `(x0, y0, x1, y1)` (end exclusive) holding every pixel that differs, if any does.
fn changed_rect(a: &[u8], b: &[u8], w: usize, h: usize) -> Option<(usize, usize, usize, usize)> {
    let row = w * 3;
    let differs = |y: usize| a[y * row..(y + 1) * row] != b[y * row..(y + 1) * row];
    let y0 = (0..h).find(|&y| differs(y))?;
    let y1 = (y0..h).rev().find(|&y| differs(y)).unwrap() + 1;
    let column = |x: usize| (y0..y1).any(|y| a[(y * w + x) * 3..][..3] != b[(y * w + x) * 3..][..3]);
    let x0 = (0..w).find(|&x| column(x)).unwrap();
    let x1 = (x0..w).rev().find(|&x| column(x)).unwrap() + 1;
    Some((x0, y0, x1, y1))
}

/// The span `start..end` grown to a whole number of 16-pixel blocks, kept inside `0..len`.
fn blocks(start: usize, end: usize, len: usize) -> (usize, usize) {
    let size = (end - start).div_ceil(16) * 16;
    if size >= len {
        return (0, len);
    }
    let start = start.min(len - size);
    (start, start + size)
}

/// One still image's chunks (`VP8 ` or `VP8L`), as image-webp writes them, without the RIFF header around them.
fn encode(rgb: &[u8], width: u32, height: u32, quality: Quality) -> Result<Vec<u8>, String> {
    let mut file = Vec::new();
    let mut encoder = WebPEncoder::new(&mut file);
    let mut params = EncoderParams::default();
    if let Quality::Lossy(q) = quality {
        params.use_lossy = true;
        params.lossy_quality = q;
    }
    encoder.set_params(params);
    encoder
        .encode(rgb, width, height, ColorType::Rgb8)
        .map_err(|e| format!("can't encode a frame: {e}"))?;
    // RIFF, size, WEBP; then the chunks, of which a frame keeps the image's own.
    let mut out = Vec::new();
    let mut at = 12;
    while at + 8 <= file.len() {
        let size = u32::from_le_bytes(file[at + 4..at + 8].try_into().unwrap()) as usize;
        let end = (at + 8 + size + (size & 1)).min(file.len());
        if matches!(&file[at..at + 4], b"VP8 " | b"VP8L" | b"ALPH") {
            out.extend_from_slice(&file[at..end]);
        }
        at = end;
    }
    Ok(out)
}

fn put24(out: &mut Vec<u8>, v: u32) {
    out.extend_from_slice(&v.to_le_bytes()[..3]);
}

fn chunk(out: &mut Vec<u8>, tag: &[u8; 4], payload: &[u8]) {
    out.extend_from_slice(tag);
    out.extend_from_slice(&(payload.len() as u32).to_le_bytes());
    out.extend_from_slice(payload);
    if payload.len() % 2 == 1 {
        out.push(0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn solid(w: usize, h: usize, c: [u8; 3]) -> Vec<u8> {
        (0..w * h).flat_map(|_| [c[0], c[1], c[2], 255]).collect()
    }

    #[test]
    fn a_clip_decodes_frame_by_frame_with_only_what_changed_stored() {
        for quality in [Quality::Lossless, Quality::Lossy(90)] {
            let (w, h) = (64, 48);
            let mut clip = AnimatedWebp::new(w as u32, h as u32, quality);
            let first = solid(w, h, [255, 255, 255]);
            let mut second = first.clone();
            for y in 10..26 {
                for x in 6..22 {
                    second[(y * w + x) * 4..][..3].copy_from_slice(&[20, 40, 200]);
                }
            }
            clip.frame(&first, 0).unwrap();
            clip.frame(&first, 33).unwrap();
            clip.frame(&second, 67).unwrap();
            let (file, frames) = clip.finish(500);
            assert_eq!(frames, 2, "the unchanged frame lengthens the first");

            let mut decoder = image_webp::WebPDecoder::new(std::io::Cursor::new(&file)).unwrap();
            assert!(decoder.is_animated());
            assert_eq!(decoder.dimensions(), (w as u32, h as u32));
            let mut buf = vec![0; decoder.output_buffer_size().unwrap()];
            let channels = buf.len() / (w * h);
            let at = |buf: &[u8], x: usize, y: usize| buf[(y * w + x) * channels..][..3].to_vec();
            let near = |a: Vec<u8>, b: [u8; 3]| a.iter().zip(b).all(|(a, b)| a.abs_diff(b) <= 12);
            assert_eq!(decoder.read_frame(&mut buf).unwrap(), 67);
            assert!(near(at(&buf, 12, 16), [255, 255, 255]));
            assert_eq!(decoder.read_frame(&mut buf).unwrap(), 433);
            assert!(
                near(at(&buf, 12, 16), [20, 40, 200]),
                "{quality:?}: {:?}",
                at(&buf, 12, 16)
            );
            assert!(near(at(&buf, 50, 40), [255, 255, 255]), "what didn't change stays");
        }
    }

    #[test]
    fn lossy_frames_are_whole_blocks_inside_the_picture() {
        assert_eq!(blocks(5, 6, 100), (5, 21));
        assert_eq!(blocks(95, 99, 100), (84, 100));
        assert_eq!(blocks(0, 17, 100), (0, 32));
        assert_eq!(blocks(3, 90, 100), (3, 99));
        assert_eq!(blocks(5, 99, 100), (4, 100));
        assert_eq!(blocks(1, 99, 100), (0, 100));
        // A pixel-high line changed in a picture keeps its color, not a green streak.
        let (w, h) = (64, 48);
        let mut clip = AnimatedWebp::new(w as u32, h as u32, Quality::Lossy(80));
        let first = solid(w, h, [26, 29, 37]);
        let mut second = first.clone();
        for x in 4..60 {
            second[(20 * w + x) * 4..][..3].copy_from_slice(&[230, 233, 239]);
        }
        clip.frame(&first, 0).unwrap();
        clip.frame(&second, 33).unwrap();
        let (file, _) = clip.finish(100);
        let mut decoder = image_webp::WebPDecoder::new(std::io::Cursor::new(&file)).unwrap();
        let mut buf = vec![0; decoder.output_buffer_size().unwrap()];
        decoder.read_frame(&mut buf).unwrap();
        decoder.read_frame(&mut buf).unwrap();
        let c = buf.len() / (w * h);
        for (x, y, want) in [
            (30, 20, [230, 233, 239]),
            (30, 24, [26, 29, 37]),
            (30, 17, [26, 29, 37]),
        ] {
            let got = &buf[(y * w + x) * c..][..3];
            assert!(
                got.iter().zip(want).all(|(a, b)| a.abs_diff(b) <= 40),
                "({x}, {y}): {got:?}"
            );
        }
    }

    #[test]
    fn the_changed_rectangle_is_the_smallest_that_holds_every_change() {
        let (w, h) = (10, 8);
        let a = vec![0; w * h * 3];
        let mut b = a.clone();
        b[(2 * w + 3) * 3] = 1;
        b[(5 * w + 7) * 3 + 2] = 1;
        assert_eq!(changed_rect(&a, &b, w, h), Some((3, 2, 8, 6)));
        assert_eq!(changed_rect(&a, &a, w, h), None);
    }
}
