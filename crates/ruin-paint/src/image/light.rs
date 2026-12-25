//! Pictures brighter than white: PNGs whose cICP chunk says their colors are BT.2100's PQ or HLG, and the half and
//! full floats of DDS and KTX2 files, which are linear light. BC6H's blocks
//! are too, and stay blocks on a GPU that reads them.
//!
//! Such an image keeps its pixels as half floats, premultiplied and sRGB-encoded like any other's, going on past 1 along
//! sRGB's curve: up to white they're what its 8-bit pixels are. A renderer that keeps light uploads those
//! ([`Image::light`]), and every other draws [`Image::rgba`], clipped to white by channel as CSS colors are.

use std::borrow::Cow;
use std::sync::OnceLock;

use super::{Bytes, Error, Format, Image, Source, bc6, check, orient};
use crate::style::values::{Space, convert, hlg_scene, hlg_shown, pq_to_linear};

/// The bytes of a pixel: four half floats.
pub(super) const PIXEL: usize = 8;

/// The brightest a channel gets, in SDR whites, as a CSS color's.
const MOST: f32 = 128.0;

/// `v`, no less than 0, as a half float, rounded to nearest.
fn half(v: f32) -> u16 {
    if v < 6.103_515_6e-5 {
        // Below the smallest normal one, in steps of 2^-24; the last rounds up into it.
        return (v * 16_777_216.0).round() as u16;
    }
    // The exponent's bias goes from 127 to 15, and 13 bits of the fraction go.
    let bits = v.to_bits() - (112 << 23);
    ((bits + 0xfff + (bits >> 13 & 1)) >> 13).min(0x7bff) as u16
}

/// A half float's value: 0 for one that's negative or not a number, and the largest there is for infinity.
fn from_half(bits: u16) -> f32 {
    match bits {
        0..0x400 => f32::from(bits) / 16_777_216.0,
        0x400..0x7c00 => f32::from_bits((u32::from(bits) << 13) + (112 << 23)),
        0x7c00 => 65504.0,
        _ => 0.0,
    }
}

/// Light `v` as an sRGB channel, on past 1 along the curve: read from a table of every half float, which is finer than
/// what the pixels keep.
fn encode(v: f32) -> f32 {
    static TABLE: OnceLock<Box<[f32]>> = OnceLock::new();
    let table = TABLE.get_or_init(|| {
        let encoded = |bits| match from_half(bits) {
            v if v <= 0.003_130_8 => 12.92 * v,
            v => 1.055 * v.powf(1.0 / 2.4) - 0.055,
        };
        (0..=half(MOST)).map(encoded).collect()
    });
    // NaN is as good as black.
    let v = if v > 0.0 { v.min(MOST) } else { 0.0 };
    table[usize::from(half(v))]
}

/// An image of straight linear light, 1 being white, one pixel after another. One with nothing past white is an
/// ordinary image.
pub(super) fn image(width: u32, height: u32, pixels: impl Iterator<Item = [f32; 4]>) -> Result<Image, Error> {
    check(width, height)?;
    let n = width as usize * height as usize;
    let mut out = Vec::with_capacity(n * PIXEL);
    let mut light = false;
    for [r, g, b, a] in pixels.take(n) {
        // NaN too: it draws nothing.
        let a = if a > 0.0 { a.min(1.0) } else { 0.0 };
        // Eight bits hold a hair past white as white.
        light |= a > 0.0 && [r, g, b].iter().any(|&c| c > 1.005);
        for c in [encode(r) * a, encode(g) * a, encode(b) * a, a] {
            out.extend_from_slice(&half(c).to_ne_bytes());
        }
    }
    if out.len() != n * PIXEL {
        return Err(Error::Malformed("the pixels aren't width * height"));
    }
    if light {
        Ok(Image::new(width, height, Source::Light(out.into_boxed_slice())))
    } else {
        Image::from_premultiplied_rgba8(width, height, clipped(&out).into_vec())
    }
}

fn read(p: &[u8; PIXEL]) -> [f32; 4] {
    std::array::from_fn(|c| from_half(u16::from_ne_bytes([p[c * 2], p[c * 2 + 1]])))
}

/// Pixels as RGBA8, each channel no brighter than white.
pub(super) fn clipped(pixels: &[u8]) -> Box<[u8]> {
    let pixels = pixels.as_chunks::<PIXEL>().0;
    let mut out = Vec::with_capacity(pixels.len() * 4);
    for p in pixels {
        let [r, g, b, a] = read(p);
        out.extend([r.min(a), g.min(a), b.min(a), a].map(|v| (v * 255.0 + 0.5) as u8));
    }
    out.into_boxed_slice()
}

/// A texel of BC6H, linear half floats, as RGBA8.
pub(super) fn texel(c: [u16; 3]) -> [u8; 4] {
    let [r, g, b] = c.map(|c| (encode(from_half(c)).min(1.0) * 255.0 + 0.5) as u8);
    [r, g, b, 255]
}

/// A `width` by `height` level of BC6H blocks as this module's pixels.
fn unblock(blocks: &[u8], width: u32, height: u32) -> Vec<u8> {
    let (w, h) = (width as usize, height as usize);
    let mut out = vec![0; w * h * PIXEL];
    let pixels = out.as_chunks_mut::<PIXEL>().0;
    for (i, block) in blocks.as_chunks::<16>().0.iter().enumerate() {
        let (bx, by) = (i % w.div_ceil(4) * 4, i / w.div_ceil(4) * 4);
        for (k, [r, g, b]) in bc6::block(block).into_iter().enumerate() {
            let (x, y) = (bx + k % 4, by + k / 4);
            if x < w && y < h {
                let c = [encode(from_half(r)), encode(from_half(g)), encode(from_half(b)), 1.0];
                for (to, c) in pixels[y * w + x].as_chunks_mut::<2>().0.iter_mut().zip(c) {
                    *to = half(c).to_ne_bytes();
                }
            }
        }
    }
    out
}

/// A level half the size, as [`super::halve`] makes one.
fn halve(src: &[u8], w: u32, h: u32) -> Vec<u8> {
    let (nw, nh) = ((w / 2).max(1) as usize, (h / 2).max(1) as usize);
    let (w, h) = (w as usize, h as usize);
    let src = src.as_chunks::<PIXEL>().0;
    let mut out = Vec::with_capacity(nw * nh * PIXEL);
    for y in 0..nh {
        let rows = [(2 * y).min(h - 1), (2 * y + 1).min(h - 1)];
        for x in 0..nw {
            let columns = [(2 * x).min(w - 1), (2 * x + 1).min(w - 1)];
            let mut sum = [0.0; 4];
            for (row, column) in rows.iter().flat_map(|r| columns.iter().map(move |c| (r, c))) {
                let p = read(&src[row * w + column]);
                sum = std::array::from_fn(|c| sum[c] + p[c]);
            }
            for v in sum {
                out.extend_from_slice(&half(v / 4.0).to_ne_bytes());
            }
        }
    }
    out
}

impl Image {
    /// An image of straight-alpha pixels in linear light, red, green, blue and alpha, rows top to bottom: sRGB's
    /// primaries, with 1 for white and more for what's brighter, as a renderer's or a camera's are. One with nothing past
    /// white is an ordinary image.
    pub fn from_light(width: u32, height: u32, pixels: &[[f32; 4]]) -> Result<Image, Error> {
        if pixels.len() != width as usize * height as usize {
            return Err(Error::Malformed("the pixels aren't width * height"));
        }
        image(width, height, pixels.iter().copied())
    }

    /// Whether it has pixels brighter than white, which [`Image::light`] keeps, or may have: BC6H's aren't looked at.
    pub fn has_light(&self) -> bool {
        matches!(self.source, Source::Light(_)) || self.format().is_some_and(Format::is_light)
    }

    /// Mip level `level` (past the last, the last) of an image with pixels brighter than white, as half floats
    /// (RGBA16F, in the machine's byte order), rows top to bottom: premultiplied and sRGB-encoded as [`Image::rgba`] has
    /// them, on past 1 along the curve. `None` for any other image. All but the first of one that isn't BC6H are made each
    /// time.
    pub fn light(&self, level: u32) -> Option<Cow<'_, [u8]>> {
        let level = level.min(self.levels() - 1);
        // From the nearest level the file had.
        let (from, mut px) = match &self.source {
            Source::Light(pixels) => (0, Cow::Borrowed(&pixels[..])),
            Source::Blocks { format, levels, .. } if format.is_light() => {
                let from = level.min(levels.len() as u32 - 1);
                let (w, h) = self.level_size(from);
                (from, Cow::Owned(unblock(&levels[from as usize], w, h)))
            }
            _ => return None,
        };
        for l in from..level {
            let (w, h) = self.level_size(l);
            px = Cow::Owned(halve(&px, w, h));
        }
        Some(px)
    }
}

/// How a PNG's signal becomes light.
#[derive(Clone, Copy)]
enum Curve {
    Pq,
    Hlg,
}

/// The curve and primaries of a PNG whose cICP says it may be brighter than white.
fn signal(info: &png::Info<'_>) -> Option<(Curve, Space)> {
    let c = info.coding_independent_code_points?;
    let curve = match c.transfer_function {
        16 => Curve::Pq,
        18 => Curve::Hlg,
        _ => return None,
    };
    let primaries = match c.color_primaries {
        1 => Space::SrgbLinear,
        9 => Space::Rec2100Linear,
        12 => Space::DisplayP3,
        _ => return None,
    };
    // PNG's colors are always RGB, and nothing writes ones of a narrow range.
    (c.matrix_coefficients == 0 && c.is_video_full_range_image).then_some((curve, primaries))
}

/// The image of a PNG that says its colors are PQ or HLG ([`signal`]); `None` for any other.
pub(super) fn decode_png(bytes: &[u8], info: &png::Info<'_>) -> Option<Result<Image, Error>> {
    let (curve, primaries) = signal(info)?;
    Some(decode_signal(bytes, curve, primaries))
}

fn decode_signal(bytes: &[u8], curve: Curve, primaries: Space) -> Result<Image, Error> {
    let bad = |_| Error::Malformed("PNG");
    let mut decoder = png::Decoder::new(std::io::Cursor::new(bytes));
    // All 16 bits, where it has them.
    decoder.set_transformations(png::Transformations::EXPAND);
    let mut reader = decoder.read_info().map_err(bad)?;
    let size = (reader.info().width, reader.info().height);
    let mut buf = vec![0; reader.output_buffer_size().ok_or(Error::Size(size.0, size.1))?];
    let frame = reader.next_frame(&mut buf).map_err(bad)?;
    let channels = frame.color_type.samples();
    let deep = frame.bit_depth == png::BitDepth::Sixteen;
    let most = if deep { 65535.0 } else { 255.0 };

    // What each value of a channel is on its own: light, for PQ, and for HLG the scene's, which the display's
    // brightness changes all three of together.
    let table: Vec<f32> = (0..=most as u32)
        .map(|v| {
            let v = f64::from(v) / most;
            (match curve {
                Curve::Pq => pq_to_linear(v),
                Curve::Hlg => hlg_scene(v),
            }) as f32
        })
        .collect();
    // The primaries as sRGB has them. A color outside its gamut loses what's below 0.
    let to_srgb: [[f32; 3]; 3] = std::array::from_fn(|k| {
        let one = std::array::from_fn(|c| f64::from(u8::from(c == k)));
        convert(primaries, Space::SrgbLinear, one).map(|v| v as f32)
    });
    let pixel = |p: &[u8]| {
        let sample = |c: usize| match deep {
            true => usize::from(u16::from_be_bytes([p[c * 2], p[c * 2 + 1]])),
            false => usize::from(p[c]),
        };
        let (rgb, alpha) = match channels {
            1 | 2 => ([0; 3], (channels == 2).then_some(1)),
            _ => ([0, 1, 2], (channels == 4).then_some(3)),
        };
        let mut v = rgb.map(|c| table[sample(c)]);
        if let Curve::Hlg = curve {
            v = hlg_shown(v.map(f64::from)).map(|v| v as f32);
        }
        let mixed = |c: usize| to_srgb[0][c] * v[0] + to_srgb[1][c] * v[1] + to_srgb[2][c] * v[2];
        let a = alpha.map_or(1.0, |c| sample(c) as f32 / most as f32);
        [mixed(0), mixed(1), mixed(2), a]
    };
    let rows = buf[..frame.buffer_size()].chunks(frame.line_size);
    let bytes = channels * if deep { 2 } else { 1 };
    let pixels = rows
        .flat_map(|row| row.chunks_exact(bytes).take(size.0 as usize))
        .map(pixel);
    let image = image(size.0, size.1, pixels)?;

    let info = reader.info();
    let animated = info.animation_control.is_some_and(|a| a.num_frames > 1);
    let o = (info.exif_metadata.as_deref())
        .and_then(orient::orientation)
        .unwrap_or(1);
    Ok(image.turned(o)?.with_animated(animated).with_orientation(o))
}

/// An image of the floats at `at` in a DDS or KTX2: linear light, red, green, blue and alpha, of 2 or 4 bytes each.
pub(super) fn floats(
    r: &Bytes<'_>,
    at: usize,
    (width, height): (u32, u32),
    bytes: usize,
    premultiplied: bool,
) -> Result<Image, Error> {
    let src = r.slice(at, width as usize * height as usize * bytes * 4)?;
    let pixel = |p: &[u8]| {
        let v: [f32; 4] = std::array::from_fn(|c| {
            let b = &p[c * bytes..];
            match bytes {
                2 => from_half(u16::from_le_bytes([b[0], b[1]])),
                _ => f32::from_le_bytes([b[0], b[1], b[2], b[3]]),
            }
        });
        // Multiplied in linear light, where Ruin does as it blends: encoded.
        let k = if premultiplied && v[3] > 0.0 {
            v[3].min(1.0)
        } else {
            1.0
        };
        [v[0] / k, v[1] / k, v[2] / k, v[3]]
    };
    image(width, height, src.chunks_exact(bytes * 4).map(pixel))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A PNG of `size` whose cICP says `primaries` and `transfer`, of the samples `data`.
    fn png(
        size: (u32, u32),
        color: png::ColorType,
        deep: bool,
        code: [u8; 2],
        exif: Option<u8>,
        data: &[u8],
    ) -> Vec<u8> {
        let mut out = Vec::new();
        let mut info = png::Info::with_size(size.0, size.1);
        info.color_type = color;
        info.bit_depth = if deep {
            png::BitDepth::Sixteen
        } else {
            png::BitDepth::Eight
        };
        // EXIF of one entry, its orientation.
        info.exif_metadata = exif.map(|o| {
            let tiff = [
                b"MM\0*\0\0\0\x08\0\x01\x01\x12\0\x03\0\0\0\x01\0",
                &[o, 0, 0, 0, 0, 0, 0][..],
            ]
            .concat();
            tiff.into()
        });
        let mut writer = png::Encoder::with_info(&mut out, info).unwrap().write_header().unwrap();
        let cicp = png::chunk::ChunkType(*b"cICP");
        writer.write_chunk(cicp, &[code[0], code[1], 0, 1]).unwrap();
        writer.write_image_data(data).unwrap();
        writer.finish().unwrap();
        out
    }

    fn samples(v: &[f64]) -> Vec<u8> {
        v.iter()
            .flat_map(|v| ((v * 65535.0).round() as u16).to_be_bytes())
            .collect()
    }

    /// Pixel `k` of level `level`.
    fn at(image: &Image, level: u32, k: usize) -> [f32; 4] {
        read(&image.light(level).expect("light").as_chunks::<PIXEL>().0[k])
    }

    fn near(got: [f32; 4], want: [f32; 4]) {
        let close = got.iter().zip(want).all(|(g, w)| (g - w).abs() <= 0.004 * w.max(1.0));
        assert!(close, "{got:?}, not {want:?}");
    }

    #[test]
    fn halves_round_to_nearest() {
        for bits in 0..0x7c00 {
            assert_eq!(half(from_half(bits)), bits);
        }
        // Between two of them, whichever is nearer; at the middle, the even one.
        let (a, b) = (from_half(0x3c01), from_half(0x3c02));
        assert_eq!(half(a + (b - a) * 0.4), 0x3c01);
        assert_eq!(half(a + (b - a) * 0.6), 0x3c02);
        assert_eq!(half(a + (b - a) * 0.5), 0x3c02);
        assert_eq!(half(from_half(0x3c00) + (b - a) * 0.5), 0x3c00);
        assert_eq!(half(1e9), 0x7bff);
    }

    /// The colors are what the page's own `color()` makes of the same numbers, in every space and depth.
    #[test]
    fn a_png_that_says_it_is_hdr_has_the_colors_css_does() {
        let grays = [0.0, 0.3, 0.58, 0.75, 0.9];
        let spaces = [([9, 16], Space::Rec2100Pq), ([9, 18], Space::Rec2100Hlg)];
        for (code, space) in spaces {
            let rgb: Vec<f64> = grays.iter().flat_map(|&v| [v, v * 0.98, v * 0.95]).collect();
            let image = Image::decode(&png((5, 1), png::ColorType::Rgb, true, code, None, &samples(&rgb))).unwrap();
            assert!(image.has_light(), "{space:?}");
            for (k, c) in rgb.chunks(3).enumerate() {
                let want = convert(space, Space::Srgb, [c[0], c[1], c[2]]).map(|v| v.max(0.0) as f32);
                near(at(&image, 0, k), [want[0], want[1], want[2], 1.0]);
            }
        }
        // Gray with alpha, 8 bits, and Display P3's primaries, whose white is the same.
        let v = [255, 128, 0, 255];
        let image = Image::decode(&png((2, 1), png::ColorType::GrayscaleAlpha, false, [12, 16], None, &v)).unwrap();
        let white = encode(10_000.0 / 203.0);
        let a = 128.0 / 255.0;
        near(at(&image, 0, 0), [white * a, white * a, white * a, a]);
        // An ordinary renderer has it as white.
        assert_eq!(image.rgba(0), [128, 128, 128, 128, 0, 0, 0, 255]);
    }

    #[test]
    fn a_png_with_nothing_past_white_is_an_ordinary_image() {
        // PQ's 0.58 is 203 cd/m², white; half its light is an sRGB gray of 188.
        let half_white = convert(Space::SrgbLinear, Space::Rec2100Pq, [0.5; 3]);
        let v = samples(&[
            0.5806889,
            0.5806889,
            0.5806889,
            half_white[0],
            half_white[1],
            half_white[2],
        ]);
        let image = Image::decode(&png((2, 1), png::ColorType::Rgb, true, [9, 16], None, &v)).unwrap();
        assert!(!image.has_light());
        assert!(image.light(0).is_none());
        assert_eq!(image.rgba(0), [255, 255, 255, 255, 188, 188, 188, 255]);
        // sRGB's own code points mean nothing special, and nor do ones Ruin doesn't know.
        for code in [[1, 13], [9, 1], [4, 16]] {
            let image = Image::decode(&png((1, 1), png::ColorType::Rgb, false, code, None, &[200, 100, 50])).unwrap();
            assert_eq!(image.rgba(0), [200, 100, 50, 255]);
        }
    }

    #[test]
    fn light_is_averaged_and_turned_like_any_pixels() {
        // Two pixels side by side, turned a quarter clockwise by their EXIF: one above the other.
        let v = samples(&[0.75, 0.75, 0.75, 0.0, 0.0, 0.0]);
        let bytes = png((2, 1), png::ColorType::Rgb, true, [9, 16], Some(6), &v);
        let image = std::sync::Arc::new(Image::decode(&bytes).unwrap());
        assert_eq!((image.size(), image.orientation()), ((1, 2), 6));
        let bright = at(&image, 0, 0);
        assert!(bright[0] > 1.8, "{bright:?}");
        near(at(&image, 0, 1), [0.0, 0.0, 0.0, 1.0]);
        near(
            at(&image, 1, 0),
            [bright[0] / 2.0, bright[1] / 2.0, bright[2] / 2.0, 1.0],
        );
        near(at(&image, 9, 0), at(&image, 1, 0));
        let stored = image.as_encoded();
        assert_eq!(stored.size(), (2, 1));
        near(at(&stored, 0, 0), bright);
    }

    #[test]
    fn floats_of_a_dds_or_a_ktx2_are_linear_light() {
        let want = [encode(4.0), encode(0.5), 0.0, 1.0];
        let halves: Vec<u8> = [0x4400u16, 0x3800, 0, 0x3c00]
            .iter()
            .flat_map(|v| v.to_le_bytes())
            .collect();
        let floats: Vec<u8> = [4.0f32, 0.5, -1.0, 1.0].iter().flat_map(|v| v.to_le_bytes()).collect();
        for (dxgi, vk, pixel) in [(10u32, 97u32, &halves), (2, 109, &floats)] {
            let words = |words: &[(usize, u32)], len: usize| {
                let mut out = vec![0; len];
                for &(at, v) in words {
                    out[at..at + 4].copy_from_slice(&v.to_le_bytes());
                }
                out
            };
            let ten = u32::from_le_bytes(*b"DX10");
            let magic = u32::from_le_bytes(*b"DDS ");
            let header = [(0, magic), (4, 124), (12, 1), (16, 1), (80, 4), (84, ten), (128, dxgi)];
            let dds = [words(&header, 148), pixel.clone()].concat();
            near(at(&Image::decode(&dds).unwrap(), 0, 0), want);

            // A level index of one, and a data format descriptor that says linear.
            let index = [
                (12, vk),
                (20, 1),
                (24, 1),
                (40, 1),
                (48, 104),
                (80, 124),
                (88, pixel.len() as u32),
            ];
            let mut ktx = words(&index, 124);
            ktx[..12].copy_from_slice(b"\xabKTX 20\xbb\r\n\x1a\n");
            ktx[104 + 14] = 1;
            ktx.extend_from_slice(pixel);
            near(at(&Image::decode(&ktx).unwrap(), 0, 0), want);
        }
        assert!(Image::from_light(2, 1, &[[1.0; 4]]).is_err());
        assert!(
            !Image::from_light(1, 1, &[[f32::NAN, 1.0, 0.0, 1.0]])
                .unwrap()
                .has_light()
        );
        assert!(
            Image::from_light(1, 1, &[[f32::INFINITY, 1.0, 0.0, 1.0]])
                .unwrap()
                .has_light()
        );
    }

    /// BC6H stays blocks for a GPU that reads them, and is half floats or clipped bytes for what doesn't, from the levels
    /// its file has.
    #[test]
    fn a_bc6h_dds_is_light() {
        // Mode 11's endpoints are as they are, 10 bits each: both the same, so its texels all are.
        let block = |rgb: [u128; 3]| {
            let mut bits = 3u128;
            for (k, v) in rgb.iter().chain(&rgb).enumerate() {
                bits |= v << (5 + 10 * k);
            }
            bits.to_le_bytes()
        };
        // 8 by 4 pixels in two blocks, and a level of 4 by 2 in one, all of other colors.
        let (bright, dim, small) = (block([600, 300, 0]), block([400, 400, 400]), block([500, 0, 0]));
        let mut dds = vec![0; 148];
        for (at, v) in [
            (0, u32::from_le_bytes(*b"DDS ")),
            (4, 124),
            (12, 4),
            (16, 8),
            (28, 2),
            (80, 4),
        ] {
            dds[at..at + 4].copy_from_slice(&v.to_le_bytes());
        }
        dds[84..88].copy_from_slice(b"DX10");
        dds[128] = 95;
        dds.extend([bright, dim, small].concat());
        let image = Image::decode(&dds).unwrap();
        assert!(image.has_light());
        assert_eq!(
            (image.format(), image.blocks_at(1)),
            (Some(Format::Bc6h), Some(&small[..]))
        );
        // An endpoint of n bits is this half float, once it's widened and scaled to 31 parts of 64.
        let light = |v: u32| encode(from_half(((((v << 16) + 0x8000) >> 10) * 31 / 64) as u16));
        assert!(light(600) > 1.0 && light(400) < 1.0, "{} {}", light(600), light(400));
        near(at(&image, 0, 0), [light(600), light(300), 0.0, 1.0]);
        near(at(&image, 0, 7), [light(400), light(400), light(400), 1.0]);
        near(at(&image, 1, 0), [light(500), 0.0, 0.0, 1.0]);
        near(at(&image, 2, 0), at(&image, 1, 0));
        let byte = |v: u32| (light(v).min(1.0) * 255.0 + 0.5) as u8;
        assert_eq!(image.rgba(0)[..4], [255, byte(300), 0, 255]);
        assert_eq!(image.rgba(0)[28..32], [byte(400), byte(400), byte(400), 255]);
        let texels = image.texels();
        assert!(texels.linear && texels.opaque && !texels.straight);
    }
}
