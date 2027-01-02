//! Image files, and the blocks GPUs read, turned into pixels: pixelsmelt reads them all, and this is what Ruin makes of
//! what it says.

use pixelsmelt::{Alpha, Block, Channels, ErrorKind, Info, Keep, Kind, Loader, Sample, Transfer};

use crate::image::{Error, Format, Image, check_room, encode_srgb, light};

/// The image in a file, or its first frame, layer, face and slice.
pub(super) fn decode(bytes: &[u8]) -> Result<Image, Error> {
    let mut loader = Loader::new().keep(Keep::FIRST);
    let info = match loader.probe(bytes, "") {
        // TGA files have nothing to tell them by, so whatever is no other kind may be one.
        Err(e) if e.kind() == ErrorKind::UnknownFormat => {
            loader = loader.kind(Kind::Tga);
            loader.probe(bytes, "").map_err(|_| e)
        }
        info => info,
    };
    let info = info.map_err(error)?;
    let (width, height) = (info.shape.width, info.shape.height);
    check_room(width, height)?;
    let animated = info.cut_from.is_some_and(|s| s.frames > 1);
    if animated
        && u64::from(width) * u64::from(height) <= super::animation::MOST_PIXELS
        && matches!(info.kind, Some(Kind::Gif | Kind::WebP | Kind::Png))
        && let Some(first) = super::animation::open(bytes)?
    {
        return Ok(first);
    }
    if let Some(format) = kept(&info) {
        let all = loader.keep(Keep {
            levels: true,
            ..Keep::FIRST
        });
        let image = all.read(bytes, "").map_err(error)?;
        // A file cut short has its first level, and Ruin makes the rest of that.
        let levels = if image.is_whole() { image.shape().levels } else { 1 };
        let blocks = image.views().take(levels as usize).map(|v| {
            // The first slice, of a volume.
            v.data[..format.level_bytes(v.width, v.height)].to_vec()
        });
        let premultiplied = info.alpha == Alpha::Premultiplied;
        let image = Image::blocks(width, height, format, blocks.collect(), premultiplied, is_linear(&info))?;
        return Ok(image.with_animated(animated));
    }
    let image = pixels(loader.read(bytes, "").map_err(error)?)?;
    Ok(image.with_animated(animated).with_orientation(info.orientation))
}

/// An image of the first picture of `image`, its pixels upright.
pub(super) fn pixels(image: pixelsmelt::Image) -> Result<Image, Error> {
    if let Some(signal) = light::signal(image.info()) {
        return light::pixels(image, signal);
    }
    let linear = is_linear(image.info());
    let (info, mut pixels) = image.to_rgba8().into_parts();
    let (width, height) = (info.shape.width, info.shape.height);
    pixels.truncate(width as usize * height as usize * 4);
    if linear {
        encode_srgb(&mut pixels);
    }
    if info.alpha == Alpha::Premultiplied {
        Image::from_premultiplied_rgba8(width, height, pixels)
    } else {
        Image::from_rgba8(width, height, pixels)
    }
}

/// The format an image's blocks stay in, or `None` for one that's decoded as it's read: plain pixels, blocks GPUs may
/// not have, and those that have to be turned.
fn kept(info: &Info) -> Option<Format> {
    let pixelsmelt::Format::Block(block) = info.format else {
        return None;
    };
    if !info.upright {
        return None;
    }
    Some(match block {
        Block::Bc1 if info.alpha == Alpha::Opaque => Format::Bc1Opaque,
        Block::Bc1 => Format::Bc1,
        Block::Bc2 => Format::Bc2,
        Block::Bc3 => Format::Bc3,
        Block::Bc4 => Format::Bc4,
        Block::Bc5 => Format::Bc5,
        Block::Bc6h => Format::Bc6h,
        Block::Bc7 => Format::Bc7,
        _ => return None,
    })
}

/// Whether a KTX2 says that its colors are linear, so they need encoding. Values of one or two channels aren't
/// colors, and pixelsmelt encodes floats itself. The other kinds that can say so (a QOI's byte for it) say it of
/// ordinary pictures too.
fn is_linear(info: &Info) -> bool {
    let (channels, sample) = match info.format {
        pixelsmelt::Format::Plain(channels, sample) => (channels, sample),
        pixelsmelt::Format::Block(block) => block.plain(),
    };
    info.kind == Some(Kind::Ktx2)
        && info.color.declared
        && info.color.transfer == Transfer::Linear
        && matches!(channels, Channels::Rgb | Channels::Rgba)
        && matches!(sample, Sample::U8 | Sample::U16)
}

pub(super) fn error(e: pixelsmelt::Error) -> Error {
    if e.kind() == ErrorKind::FeatureDisabled && e.file() == Some(Kind::Jpeg) {
        return Error::Unsupported(
            "JPEG: this program was built without Ruin's feature `jpeg`, which reads them".into(),
        );
    }
    let what = e.to_string().into();
    match e.kind() {
        ErrorKind::Unsupported | ErrorKind::UnknownFormat | ErrorKind::FeatureDisabled | ErrorKind::LimitExceeded => {
            Error::Unsupported(what)
        }
        _ => Error::Malformed(what),
    }
}

/// Decodes a `width` by `height` level of `format` blocks into straight-alpha RGBA8 (`width * height * 4`
/// bytes in `out`, rows top to bottom). `blocks` holds [`Format::level_bytes`] of them, a row of blocks at a
/// time.
///
/// # Panics
///
/// When `blocks` or `out` is shorter than that.
pub fn decode_blocks(format: Format, blocks: &[u8], width: u32, height: u32, out: &mut [u8]) {
    let block = match format {
        Format::Bc1 | Format::Bc1Opaque => Block::Bc1,
        Format::Bc2 => Block::Bc2,
        Format::Bc3 => Block::Bc3,
        Format::Bc4 => Block::Bc4,
        Format::Bc5 => Block::Bc5,
        Format::Bc6h => Block::Bc6h,
        Format::Bc7 => Block::Bc7,
    };
    let count = width as usize * height as usize;
    if count == 0 {
        return;
    }
    let blocks = &blocks[..format.level_bytes(width, height)];
    let out = &mut out[..count * 4];
    let decode = |out: &mut [u8]| {
        block
            .decompress(width, height, blocks, out)
            .expect("as many bytes as the size takes");
    };
    let pixels = |out: &mut [u8], each: &mut dyn FnMut(usize, &mut [u8; 4])| {
        for (i, p) in out.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            each(i, p);
        }
    };
    match format {
        Format::Bc4 => {
            let mut gray = vec![0; count];
            decode(&mut gray);
            pixels(out, &mut |i, p| *p = [gray[i], gray[i], gray[i], 255]);
        }
        Format::Bc5 => {
            let mut two = vec![0; count * 2];
            decode(&mut two);
            pixels(out, &mut |i, p| *p = [two[i * 2], two[i * 2 + 1], 0, 255]);
        }
        Format::Bc6h => {
            let mut halves = vec![0; count * 6];
            decode(&mut halves);
            let halves = halves.as_chunks::<6>().0;
            pixels(out, &mut |i, p| *p = light::texel(&halves[i]));
        }
        Format::Bc1Opaque => {
            decode(out);
            pixels(out, &mut |_, p| p[3] = 255);
        }
        _ => decode(out),
    }
}
