//! Pictures brighter than white: those that say their colors are BT.2100's PQ or HLG, as a PNG's cICP chunk does, and
//! the half and full floats of DDS and KTX2 files, which are linear light. BC6H's blocks are too, and stay blocks on a
//! GPU that reads them.
//!
//! Such an image keeps its pixels as half floats, premultiplied and sRGB-encoded like any other's, going on past 1 along
//! sRGB's curve: up to white they're what its 8-bit pixels are. A renderer that keeps light uploads those
//! ([`Image::light`]), and every other draws [`Image::rgba`], clipped to white by channel as CSS colors are.

use std::borrow::Cow;
use std::sync::OnceLock;

use pixelsmelt::{Alpha, Block, Channels, Info, Primaries, Sample, Transfer};

use super::{Error, Format, Image, Source, check};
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
        return Err(Error::Malformed("the pixels aren't width * height".into()));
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

/// A texel of BC6H, three linear half floats, sRGB-encoded.
fn encoded(p: &[u8; 6]) -> [f32; 3] {
    std::array::from_fn(|c| encode(from_half(u16::from_ne_bytes([p[c * 2], p[c * 2 + 1]]))))
}

/// A texel of BC6H, three linear half floats, as RGBA8.
pub(super) fn texel(p: &[u8; 6]) -> [u8; 4] {
    let [r, g, b] = encoded(p).map(|c| (c.min(1.0) * 255.0 + 0.5) as u8);
    [r, g, b, 255]
}

/// A `width` by `height` level of BC6H blocks as this module's pixels.
fn unblock(blocks: &[u8], width: u32, height: u32) -> Vec<u8> {
    let mut halves = vec![0; width as usize * height as usize * 6];
    Block::Bc6h
        .decompress(width, height, blocks, &mut halves)
        .expect("as many bytes as the size takes");
    let texels = halves.as_chunks::<6>().0.iter();
    texels
        .flat_map(|p| {
            let [r, g, b] = encoded(p);
            [r, g, b, 1.0]
        })
        .flat_map(|c| half(c).to_ne_bytes())
        .collect()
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
            return Err(Error::Malformed("the pixels aren't width * height".into()));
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

/// How a file's values become light.
#[derive(Clone, Copy)]
pub(super) enum Signal {
    /// They are, as floats.
    Linear,
    Pq,
    Hlg,
}

/// What a file's values are, when they may be brighter than white.
pub(super) fn signal(info: &Info) -> Option<Signal> {
    match info.color.transfer {
        Transfer::Linear if info.format.is_hdr() => Some(Signal::Linear),
        // Of colors Ruin doesn't know, they're as good as any others'.
        Transfer::Pq if primaries(info).is_some() => Some(Signal::Pq),
        Transfer::Hlg if primaries(info).is_some() => Some(Signal::Hlg),
        _ => None,
    }
}

/// The color space of a file's primaries, for which a channel alone is the same in it encoded or not.
fn primaries(info: &Info) -> Option<Space> {
    match info.color.primaries {
        Primaries::Bt709 => Some(Space::SrgbLinear),
        Primaries::Bt2020 => Some(Space::Rec2100Linear),
        Primaries::DisplayP3 => Some(Space::DisplayP3),
        _ => None,
    }
}

/// The image of the first picture of `image`, whose values are `signal`.
pub(super) fn pixels(image: pixelsmelt::Image, signal: Signal) -> Result<Image, Error> {
    let info = image.info();
    let (width, height) = (info.shape.width, info.shape.height);
    let space = primaries(info).unwrap_or(Space::SrgbLinear);
    let has_alpha = info.has_alpha();
    let premultiplied = info.alpha == Alpha::Premultiplied;
    // The primaries as sRGB has them. A color outside its gamut loses what's below 0.
    let to_srgb: [[f32; 3]; 3] = std::array::from_fn(|k| {
        let one = std::array::from_fn(|c| f64::from(u8::from(c == k)));
        convert(space, Space::SrgbLinear, one).map(|v| v as f32)
    });
    let mixed = |v: [f32; 3]| -> [f32; 3] {
        if space == Space::SrgbLinear {
            return v;
        }
        std::array::from_fn(|c| to_srgb[0][c] * v[0] + to_srgb[1][c] * v[1] + to_srgb[2][c] * v[2])
    };
    let plain = |sample| {
        let image = image.convert(pixelsmelt::Format::Plain(Channels::Rgba, sample));
        image.map_err(super::decode::error).map(|image| image.into_parts().1)
    };
    let alpha = |a: f32| if has_alpha { a } else { 1.0 };

    if let Signal::Linear = signal {
        // No finer than the table that encodes them.
        let data = plain(Sample::F16)?;
        let pixels = data.as_chunks::<PIXEL>().0.iter().map(|p| {
            let [r, g, b, a] = read(p);
            let a = alpha(a);
            // Multiplied in linear light, where Ruin does as it blends: encoded.
            let k = if premultiplied && a > 0.0 { a.min(1.0) } else { 1.0 };
            let [r, g, b] = mixed([r / k, g / k, b / k]);
            [r, g, b, a]
        });
        return self::image(width, height, pixels);
    }

    // What each value of a channel is on its own: light, for PQ, and for HLG the scene's, which the display's
    // brightness changes all three of together.
    let most = f64::from(u16::MAX);
    let table: Vec<f32> = (0..=u16::MAX)
        .map(|v| match signal {
            Signal::Hlg => hlg_scene(f64::from(v) / most) as f32,
            _ => pq_to_linear(f64::from(v) / most) as f32,
        })
        .collect();
    let data = plain(Sample::U16)?;
    let pixels = data.as_chunks::<8>().0.iter().map(|p| {
        let v: [u16; 4] = std::array::from_fn(|c| u16::from_ne_bytes([p[c * 2], p[c * 2 + 1]]));
        let mut rgb = [v[0], v[1], v[2]].map(|c| table[usize::from(c)]);
        if let Signal::Hlg = signal {
            rgb = hlg_shown(rgb.map(f64::from)).map(|v| v as f32);
        }
        let [r, g, b] = mixed(rgb);
        [r, g, b, alpha(f32::from(v[3]) / f32::from(u16::MAX))]
    });
    self::image(width, height, pixels)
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

    /// Six blocks of random bits in each mode and in a code that's no mode, as bcdec decodes them: the blocks, then their
    /// halves, 16 texels of 3 for each.
    #[test]
    fn every_mode_of_bc6h_decodes_to_the_bit() {
        const FIXTURE: &[u8] = include_bytes!("../../tests/image/fixtures/bc6h.bin");
        const BLOCKS: usize = 15 * 6;
        let (blocks, halves) = FIXTURE.split_at(BLOCKS * 16);
        assert_eq!(halves.len(), BLOCKS * 96);
        for (block, want) in blocks.as_chunks::<16>().0.iter().zip(halves.as_chunks::<96>().0) {
            let mut got = [0; 96];
            Block::Bc6h.decompress(4, 4, block, &mut got).unwrap();
            let words = |b: &[u8; 96], read: fn([u8; 2]) -> u16| -> Vec<u16> {
                b.as_chunks::<2>().0.iter().map(|v| read(*v)).collect()
            };
            assert_eq!(
                words(&got, u16::from_ne_bytes),
                words(want, u16::from_le_bytes),
                "the mode of code {}",
                block[0] & 31
            );
        }
    }
}
