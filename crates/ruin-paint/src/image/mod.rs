//! Ruin's images: pixels from an image file, or from the host, ready to draw.
//!
//! An [`Image`] is made once, from a file's bytes ([`Image::decode`]: PNG, JPEG, GIF, WebP, QOI, BMP, TGA, DDS or
//! KTX2, told apart by their first bytes), from RGBA8 pixels ([`Image::from_rgba8`]), or from GPU blocks
//! ([`Image::from_blocks`]: BC1 to BC7, as DDS and KTX2 files hold them), and shared as an `Arc<Image>`. What
//! draws it asks for the mip level that suits the size it's drawn at ([`Image::level_for`]) as premultiplied
//! RGBA8 ([`Image::rgba`]): each level is made the first time it's asked for (decoded from its blocks, or halved
//! from the level above), then kept, so an image drawn small never decodes its full size.
//!
//! Colors stay as the file has them, sRGB-encoded, and alpha is premultiplied in that encoding, as browsers do
//! (Ruin blends in sRGB). An image is the same image as another only if it's the same `Image`: equality and
//! hashing go by [`Image::id`], never by its pixels.
//!
//! A picture may have pixels brighter than white ([`Image::has_light`]): a PNG whose cICP chunk says PQ or HLG, a DDS or
//! KTX2 of floats, or the host's own ([`Image::from_light`]). It keeps them for a renderer that draws light
//! ([`Image::light`]); [`Image::rgba`] has them clipped to white.
//!
//! ```
//! # extern crate ruin_paint as ruin;
//! use ruin::image::Image;
//!
//! // A 2 by 1 image: red, and half-transparent white.
//! let image = Image::from_rgba8(2, 1, vec![255, 0, 0, 255, 255, 255, 255, 128]).unwrap();
//! assert_eq!(image.rgba(0), &[255, 0, 0, 255, 128, 128, 128, 128]);
//! // Its 1 by 1 level averages them.
//! assert_eq!(image.level_size(1), (1, 1));
//! assert_eq!(image.levels(), 2);
//! ```

mod bc;
mod bc6;
mod bmp;
mod dds;
mod gif;
mod jpeg;
mod ktx2;
mod light;
mod orient;
mod qoi;
mod tga;
mod webp;

use std::any::Any;
use std::borrow::Cow;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, OnceLock};

pub use bc::decode_blocks;

/// The widest and tallest image there may be, in pixels: wider than any GPU's textures, but past it an image is
/// more likely a broken file than a picture.
pub const MAX_SIDE: u32 = 1 << 15;

/// A GPU block format: 4 by 4 pixels a block.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Format {
    /// Colors and a 1-bit alpha, 8 bytes a block.
    Bc1,
    /// BC1 whose blocks are never transparent: a block of three colors has black for its fourth.
    Bc1Opaque,
    /// Colors and a 4-bit alpha, 16 bytes a block.
    Bc2,
    /// Colors and an interpolated alpha, 16 bytes a block.
    Bc3,
    /// One channel, 8 bytes a block, drawn gray.
    Bc4,
    /// Two channels, 16 bytes a block, drawn as red and green.
    Bc5,
    /// Half-float colors in linear light, none below 0, 16 bytes a block: a picture brighter than white.
    Bc6h,
    /// Colors and alpha in eight modes, 16 bytes a block.
    Bc7,
}

impl Format {
    /// The bytes of one 4 by 4 block.
    pub fn block_bytes(self) -> usize {
        match self {
            Format::Bc1 | Format::Bc1Opaque | Format::Bc4 => 8,
            Format::Bc2 | Format::Bc3 | Format::Bc5 | Format::Bc6h | Format::Bc7 => 16,
        }
    }

    /// Whether it holds light, which may be past white.
    pub fn is_light(self) -> bool {
        self == Format::Bc6h
    }

    /// The bytes of a `width` by `height` level in this format.
    pub fn level_bytes(self, width: u32, height: u32) -> usize {
        width.div_ceil(4) as usize * height.div_ceil(4) as usize * self.block_bytes()
    }
}

/// Why an image couldn't be made.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// A kind of file, or a form of one, that Ruin doesn't read (yet).
    Unsupported(&'static str),
    /// Bytes that aren't the file they start like.
    Malformed(&'static str),
    /// No pixels, or a side past [`MAX_SIDE`].
    Size(u32, u32),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Unsupported(what) => write!(f, "unsupported image: {what}"),
            Error::Malformed(what) => write!(f, "malformed image: {what}"),
            Error::Size(w, h) => write!(f, "an image can't be {w} by {h} pixels"),
        }
    }
}

impl std::error::Error for Error {}

/// What an image's pixels come from.
enum Source {
    /// Premultiplied RGBA8, in the first of [`Image::cache`].
    Rgba,
    /// Pixels some of which are brighter than white: premultiplied half floats (see [`Image::light`]).
    Light(Box<[u8]>),
    /// No CPU pixels: a texture supplied by the rendering host.
    External,
    /// Pixels drawn the first time they're asked for, by what a GPU renderer may draw itself instead.
    Drawn(Arc<dyn Drawn>),
    /// GPU blocks: the levels the file had, at least the first.
    Blocks {
        format: Format,
        levels: Vec<Box<[u8]>>,
        premultiplied: bool,
        /// Whether its colors are linear, so they're encoded as sRGB when decoded.
        linear: bool,
    },
}

/// An image, drawn by `img` elements and `url()` backgrounds: see the [crate docs](crate).
pub struct Image {
    id: u64,
    width: u32,
    height: u32,
    source: Source,
    texture: Option<u64>,
    /// How that texture's texels are to be read.
    texels: Texels,
    /// Whether it's the first frame of an animated file.
    animated: bool,
    /// The EXIF orientation (1 to 8) its pixels were turned upright by: 1 when its file recorded none.
    orientation: u8,
    /// The image as its file stored it, before that turn, made the first time it's asked for.
    encoded: OnceLock<Arc<Image>>,
    /// Each mip level's premultiplied RGBA8, made the first time it's asked for.
    cache: Box<[OnceLock<Box<[u8]>>]>,
}

/// How the texels of a host's texture are read ([`Image::with_texels`]): as they are by default, sRGB-encoded colors
/// multiplied by their alpha, from the full size alone.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Texels {
    /// The mip levels the texture has, each half the last's size, rounded down: a picture drawn smaller reads the one
    /// that suits its size, as Ruin's own do. 0 and 1 are the full size alone.
    pub levels: u32,
    /// Its colors come as linear light: an sRGB format's, which the GPU decodes as it reads, or a float render
    /// target's.
    pub linear: bool,
    /// Its colors aren't multiplied by their alpha.
    pub straight: bool,
    /// Its alpha means nothing, and it's opaque: a camera's render target, say.
    pub opaque: bool,
}

/// What draws an image's pixels the first time they're asked for ([`Image::drawn`]): something a GPU renderer
/// may draw into its texture itself, knowing what it is (it's `Any`), rather than upload the pixels it draws.
pub trait Drawn: Any + Send + Sync + fmt::Debug {
    /// The image's pixels, `width` by `height`, premultiplied RGBA8, rows top to bottom.
    fn draw(&self, width: u32, height: u32) -> Vec<u8>;
}

/// Every image's id, counted from 1.
static NEXT_ID: AtomicU64 = AtomicU64::new(1);

/// How many mip levels a `width` by `height` image has, halving down to 1 by 1.
fn chain(width: u32, height: u32) -> usize {
    (32 - width.max(height).leading_zeros()) as usize
}

fn check(width: u32, height: u32) -> Result<(), Error> {
    if width == 0 || height == 0 || width > MAX_SIDE || height > MAX_SIDE {
        return Err(Error::Size(width, height));
    }
    Ok(())
}

impl Image {
    fn new(width: u32, height: u32, source: Source) -> Image {
        Image {
            id: NEXT_ID.fetch_add(1, Ordering::Relaxed),
            width,
            height,
            source,
            texture: None,
            texels: Texels::default(),
            animated: false,
            orientation: 1,
            encoded: OnceLock::new(),
            cache: (0..chain(width, height)).map(|_| OnceLock::new()).collect(),
        }
    }

    /// An engine texture, identified by an opaque nonzero host key. GPU backends bind the host's texture;
    /// CPU rendering is transparent unless a reference image is provided with [`Image::with_texture`].
    /// The texture is single-sampled, with premultiplied, sRGB-encoded RGBA values and a non-sRGB view, and only its full
    /// size is read, unless [`Image::with_texels`] says otherwise.
    /// Its dimensions must match. Ruin does not own the texture or synchronize host writes to it.
    pub fn external(width: u32, height: u32, key: u64) -> Result<Image, Error> {
        check(width, height)?;
        Image::new(width, height, Source::External).with_texture(key)
    }

    /// An image `width` by `height` whose pixels `by` draws the first time they're asked for, behind host
    /// texture `key` (nonzero), so a GPU renderer that knows what `by` is ([`Image::drawer`]) can draw the texture
    /// itself, and one that doesn't uploads the pixels: a 3D view.
    pub fn drawn(width: u32, height: u32, key: u64, by: Arc<dyn Drawn>) -> Result<Image, Error> {
        check(width, height)?;
        Image::new(width, height, Source::Drawn(by)).with_texture(key)
    }

    /// What draws its pixels, for one made by [`Image::drawn`].
    pub fn drawer(&self) -> Option<&Arc<dyn Drawn>> {
        match &self.source {
            Source::Drawn(by) => Some(by),
            _ => None,
        }
    }

    /// Uses this image as the CPU reference for a host texture. GPU rendering reads mip zero of the host
    /// texture directly, without atlas copies. The reference must have the same size and content for parity.
    pub fn with_texture(mut self, key: u64) -> Result<Image, Error> {
        if key == 0 {
            return Err(Error::Malformed("an external texture key must be nonzero"));
        }
        self.texture = Some(key);
        // External textures use mip zero on every backend; references must use the same sampling.
        self.cache = self.cache.into_vec().into_iter().take(1).collect();
        Ok(self)
    }

    /// Says how the texels of its host texture are to be read, for one made by [`Image::external`] or
    /// [`Image::with_texture`]: its mip levels, and what its colors and alpha are.
    pub fn with_texels(mut self, texels: Texels) -> Image {
        if self.texture.is_some() && !matches!(self.source, Source::Drawn(_)) {
            let levels = (texels.levels.max(1) as usize).min(chain(self.width, self.height));
            let mut cache = self.cache.into_vec();
            cache.resize_with(levels, OnceLock::new);
            self.cache = cache.into_boxed_slice();
            self.texels = Texels {
                levels: levels as u32,
                ..texels
            };
        }
        self
    }

    /// How its texels on the GPU are read: a host texture's, as [`Image::with_texels`] said; and, for the blocks of an
    /// image made of them ([`Image::blocks_at`]), what the shader has to do that [`Image::rgba`] did as it decoded them.
    pub fn texels(&self) -> Texels {
        match &self.source {
            Source::Blocks {
                format,
                premultiplied,
                linear,
                ..
            } if self.texture.is_none() => Texels {
                levels: self.levels(),
                linear: *linear || format.is_light(),
                straight: !*premultiplied && !format.is_light(),
                opaque: matches!(format, Format::Bc1Opaque | Format::Bc4 | Format::Bc5) || format.is_light(),
            },
            _ => self.texels,
        }
    }

    /// The opaque host texture key, if this is an external image.
    pub fn texture_key(&self) -> Option<u64> {
        self.texture
    }

    /// Whether this image has CPU pixels (possibly decoded lazily), including a host texture's reference.
    /// External textures without a reference cannot be displayed by a software window backend.
    pub fn has_cpu_pixels(&self) -> bool {
        !matches!(self.source, Source::External)
    }

    /// An image of straight-alpha RGBA8 pixels, rows top to bottom.
    pub fn from_rgba8(width: u32, height: u32, mut pixels: Vec<u8>) -> Result<Image, Error> {
        check(width, height)?;
        if pixels.len() != width as usize * height as usize * 4 {
            return Err(Error::Malformed("the pixels aren't width * height * 4 bytes"));
        }
        premultiply(&mut pixels);
        Image::from_premultiplied_rgba8(width, height, pixels)
    }

    /// An image of RGBA8 pixels whose colors are already multiplied by their alpha, rows top to bottom.
    pub fn from_premultiplied_rgba8(width: u32, height: u32, pixels: Vec<u8>) -> Result<Image, Error> {
        check(width, height)?;
        if pixels.len() != width as usize * height as usize * 4 {
            return Err(Error::Malformed("the pixels aren't width * height * 4 bytes"));
        }
        let image = Image::new(width, height, Source::Rgba);
        let _ = image.cache[0].set(pixels.into_boxed_slice());
        Ok(image)
    }

    /// An image of mip levels of premultiplied RGBA8 pixels, rows top to bottom: its first, and as many after
    /// it as there are (each half the last's size, rounded down, at least 1); levels past them are made by
    /// halving, as for any image. What a frame capture keeps of an image, so that it draws the same pixels.
    pub fn from_premultiplied_levels(width: u32, height: u32, levels: Vec<Vec<u8>>) -> Result<Image, Error> {
        check(width, height)?;
        if levels.is_empty() || levels.len() > chain(width, height) {
            return Err(Error::Malformed("an image needs from one level to a whole mip chain"));
        }
        for (i, level) in levels.iter().enumerate() {
            let (w, h) = size_at(width, height, i as u32);
            if level.len() != w as usize * h as usize * 4 {
                return Err(Error::Malformed("a level's pixels aren't the bytes its size needs"));
            }
        }
        let image = Image::new(width, height, Source::Rgba);
        for (cache, level) in image.cache.iter().zip(levels) {
            let _ = cache.set(level.into_boxed_slice());
        }
        Ok(image)
    }

    /// An image of GPU blocks: its first mip level, and as many after it as there are (each half the last's
    /// size, rounded down, at least 1), each [`Format::level_bytes`] long. Its colors are sRGB-encoded, and
    /// multiplied by their alpha if `premultiplied`.
    pub fn from_blocks(
        width: u32,
        height: u32,
        format: Format,
        levels: Vec<Vec<u8>>,
        premultiplied: bool,
    ) -> Result<Image, Error> {
        Image::blocks(width, height, format, levels, premultiplied, false)
    }

    fn blocks(
        width: u32,
        height: u32,
        format: Format,
        levels: Vec<Vec<u8>>,
        premultiplied: bool,
        linear: bool,
    ) -> Result<Image, Error> {
        check(width, height)?;
        if levels.is_empty() || levels.len() > chain(width, height) {
            return Err(Error::Malformed(
                "an image's blocks need from one level to a whole mip chain",
            ));
        }
        for (i, level) in levels.iter().enumerate() {
            let (w, h) = size_at(width, height, i as u32);
            if level.len() != format.level_bytes(w, h) {
                return Err(Error::Malformed("a level's blocks aren't the bytes its size needs"));
            }
        }
        let levels = levels.into_iter().map(Vec::into_boxed_slice).collect();
        Ok(Image::new(
            width,
            height,
            Source::Blocks {
                format,
                levels,
                premultiplied,
                linear,
            },
        ))
    }

    /// An image from a file's bytes: PNG, JPEG (baseline or progressive), GIF or WebP (lossy or lossless), each
    /// an animation's first frame ([`Image::is_animated`] says it was one) and turned upright by its EXIF
    /// orientation, as CSS's default `image-orientation: from-image` shows it ([`Image::as_encoded`] has it as
    /// stored); QOI, BMP, TGA, DDS (its first
    /// image) or KTX2 (its first image, uncompressed or in BC blocks, not supercompressed), by its first bytes;
    /// TGA, which has none to tell it by, when nothing else matches.
    pub fn decode(bytes: &[u8]) -> Result<Image, Error> {
        profiling::scope!("ruin decode image");
        match bytes {
            [0x89, b'P', b'N', b'G', ..] => decode_png(bytes),
            [b'q', b'o', b'i', b'f', ..] => qoi::decode(bytes),
            [b'B', b'M', ..] => bmp::decode(bytes),
            [b'D', b'D', b'S', b' ', ..] => dds::decode(bytes),
            [0xab, b'K', b'T', b'X', b' ', b'2', b'0', ..] => ktx2::decode(bytes),
            [0xff, 0xd8, 0xff, ..] => jpeg::decode(bytes),
            [b'G', b'I', b'F', b'8', ..] => gif::decode(bytes),
            [b'R', b'I', b'F', b'F', _, _, _, _, b'W', b'E', b'B', b'P', ..] => webp::decode(bytes),
            [0xab, b'K', b'T', b'X', b' ', b'1', b'1', ..] => Err(Error::Unsupported("KTX 1")),
            _ => tga::decode(bytes),
        }
    }

    /// Whether it's the first frame of an animation (a GIF, WebP or PNG of several frames): Ruin shows only that
    /// one.
    pub fn is_animated(&self) -> bool {
        self.animated
    }

    fn with_animated(mut self, animated: bool) -> Image {
        self.animated = animated;
        self
    }

    fn with_orientation(mut self, o: u16) -> Image {
        self.orientation = o.clamp(1, 8) as u8;
        self
    }

    /// The EXIF orientation, 1 to 8, that [`Image::decode`] turned its pixels upright by (1, upright already,
    /// when its file recorded none): what CSS's `image-orientation: none` undoes ([`Image::as_encoded`]).
    pub fn orientation(&self) -> u8 {
        self.orientation
    }

    /// The image as its file stored it, not turned upright: itself when it wasn't turned
    /// ([`Image::orientation`] is 1), or else an image of its own (made the first time it's asked for, then kept),
    /// for CSS's `image-orientation: none`.
    pub fn as_encoded(self: &Arc<Image>) -> Arc<Image> {
        if self.orientation == 1 || !matches!(self.source, Source::Rgba | Source::Light(_)) {
            return Arc::clone(self);
        }
        Arc::clone(self.encoded.get_or_init(|| {
            let image = self.turned(orient::inverse(u16::from(self.orientation)));
            Arc::new(image.expect("the same pixels, turned").with_animated(self.animated))
        }))
    }

    /// An image of its pixels as orientation `o` shows them.
    fn turned(&self, o: u16) -> Result<Image, Error> {
        let turn = |pixels: &[u8]| orient::apply(o, self.width, self.height, pixels.to_vec());
        if let Source::Light(pixels) = &self.source {
            let (w, h, pixels) = turn(pixels);
            return Ok(Image::new(w, h, Source::Light(pixels.into_boxed_slice())));
        }
        let (w, h, pixels) = turn(self.rgba(0));
        Image::from_premultiplied_rgba8(w, h, pixels)
    }

    /// Where region `r` (x, y, width, height) of its upright pixels is in [`Image::as_encoded`]'s: the same
    /// pixels, as its file stored them.
    pub fn encoded_region(&self, r: [u32; 4]) -> [u32; 4] {
        let o = u16::from(self.orientation);
        if o == 1 || r[2] == 0 || r[3] == 0 {
            return r;
        }
        let (w, h) = if o >= 5 {
            (self.height, self.width)
        } else {
            (self.width, self.height)
        };
        let a = orient::stored_at(o, w, h, r[0], r[1]);
        let b = orient::stored_at(o, w, h, r[0] + r[2] - 1, r[1] + r[3] - 1);
        let (x, y) = (a.0.min(b.0), a.1.min(b.1));
        [x, y, a.0.max(b.0) - x + 1, a.1.max(b.1) - y + 1]
    }

    /// What tells this image apart from every other: equal images have equal ids, and only they do.
    pub fn id(&self) -> u64 {
        self.id
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    /// Its width and height, in pixels.
    pub fn size(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    /// Its mip levels, halving down to 1 by 1: level 0 is the image.
    pub fn levels(&self) -> u32 {
        self.cache.len() as u32
    }

    /// The size of mip level `level` (past the last, the last's).
    pub fn level_size(&self, level: u32) -> (u32, u32) {
        size_at(self.width, self.height, level.min(self.levels() - 1))
    }

    /// The level to draw at `scale` image pixels a drawn pixel (the less shrunk way, for one drawn squashed):
    /// the smallest that has at least one pixel for each drawn.
    pub fn level_for(&self, scale: f32) -> u32 {
        if scale.is_nan() || scale < 2.0 {
            return 0;
        }
        (scale.log2().floor() as u32).min(self.levels() - 1)
    }

    /// Its block format, for one made of blocks.
    pub fn format(&self) -> Option<Format> {
        match &self.source {
            Source::Rgba | Source::Light(_) | Source::External | Source::Drawn(_) => None,
            Source::Blocks { format, .. } => Some(*format),
        }
    }

    /// The blocks of mip level `level`, for one made of blocks that has that level: for a backend that keeps
    /// them compressed on the GPU.
    pub fn blocks_at(&self, level: u32) -> Option<&[u8]> {
        match &self.source {
            Source::Rgba | Source::Light(_) | Source::External | Source::Drawn(_) => None,
            Source::Blocks { levels, .. } => levels.get(level as usize).map(|l| &l[..]),
        }
    }

    /// Mip level `level` (past the last, the last) in premultiplied RGBA8, rows top to bottom: made the first
    /// time it's asked for, from the image's blocks or by halving the level above (averaging each 2 by 2
    /// square), then kept.
    pub fn rgba(&self, level: u32) -> &[u8] {
        let level = level.min(self.levels() - 1);
        self.cache[level as usize].get_or_init(|| self.make(level))
    }

    /// [`Image::rgba`]'s pixels, made without keeping them or any level between: for what copies them once, as a GPU
    /// renderer does.
    pub fn pixels(&self, level: u32) -> Cow<'_, [u8]> {
        let level = level.min(self.levels() - 1);
        let ready = |l: u32| self.cache[l as usize].get();
        // From the nearest level that's there, or comes from the source.
        let from = (1..=level)
            .rev()
            .find(|&l| ready(l).is_some() || self.blocks_at(l).is_some());
        let from = from.unwrap_or(0);
        let mut px = match ready(from) {
            Some(px) => Cow::Borrowed(&px[..]),
            None => Cow::Owned(self.make(from).into_vec()),
        };
        for l in from..level {
            let (w, h) = self.level_size(l);
            px = Cow::Owned(halve(&px, w, h).into_vec());
        }
        px
    }

    /// Whether mip level `level` is ready, so [`Image::rgba`] won't make it.
    pub fn has_level(&self, level: u32) -> bool {
        self.cache.get(level as usize).is_some_and(|c| c.get().is_some())
    }

    /// Lets go of the levels made from blocks or from the level above, to be made again when asked for: what
    /// an image keeps besides its own pixels.
    pub fn trim(&mut self) {
        let keep = usize::from(matches!(self.source, Source::Rgba | Source::Drawn(_)));
        for c in &mut self.cache[keep..] {
            c.take();
        }
    }

    fn make(&self, level: u32) -> Box<[u8]> {
        let (w, h) = self.level_size(level);
        if matches!(self.source, Source::External) {
            return vec![0; w as usize * h as usize * 4].into_boxed_slice();
        }
        if let Source::Light(pixels) = &self.source
            && level == 0
        {
            return light::clipped(pixels);
        }
        if let Source::Drawn(by) = &self.source
            && level == 0
        {
            let mut px = by.draw(w, h);
            // What it draws is its size, whatever it says.
            px.resize(w as usize * h as usize * 4, 0);
            return px.into_boxed_slice();
        }
        if let Source::Blocks {
            format,
            levels,
            premultiplied,
            linear,
        } = &self.source
            && let Some(blocks) = levels.get(level as usize)
        {
            let mut out = vec![0; w as usize * h as usize * 4];
            decode_blocks(*format, blocks, w, h, &mut out);
            if *linear && !format.is_light() {
                encode_srgb(&mut out);
            }
            if !*premultiplied {
                premultiply(&mut out);
            }
            return out.into_boxed_slice();
        }
        // Level 0 always comes from the source.
        let (pw, ph) = self.level_size(level - 1);
        halve(self.rgba(level - 1), pw, ph)
    }
}

/// The size of mip level `level` of a `width` by `height` image.
fn size_at(width: u32, height: u32, level: u32) -> (u32, u32) {
    ((width >> level).max(1), (height >> level).max(1))
}

/// A level half the size of `src` (`w` by `h`, rounded down, at least 1), each pixel the average of the 2 by 2
/// square it covers (clamped at an odd edge).
fn halve(src: &[u8], w: u32, h: u32) -> Box<[u8]> {
    let (nw, nh) = ((w / 2).max(1), (h / 2).max(1));
    let (w, h) = (w as usize, h as usize);
    let mut out = vec![0u8; nw as usize * nh as usize * 4];
    for y in 0..nh as usize {
        let (y0, y1) = ((2 * y).min(h - 1), (2 * y + 1).min(h - 1));
        for x in 0..nw as usize {
            let (x0, x1) = ((2 * x).min(w - 1), (2 * x + 1).min(w - 1));
            for c in 0..4 {
                let at = |x: usize, y: usize| u32::from(src[(y * w + x) * 4 + c]);
                let sum = at(x0, y0) + at(x1, y0) + at(x0, y1) + at(x1, y1);
                out[(y * nw as usize + x) * 4 + c] = ((sum + 2) / 4) as u8;
            }
        }
    }
    out.into_boxed_slice()
}

/// Multiplies each pixel's colors by its alpha, rounding to nearest.
pub fn premultiply(pixels: &mut [u8]) {
    for p in pixels.as_chunks_mut::<4>().0 {
        let a = u32::from(p[3]);
        if a == 255 {
            continue;
        }
        for c in &mut p[..3] {
            let v = u32::from(*c) * a + 128;
            *c = ((v + (v >> 8)) >> 8) as u8;
        }
    }
}

/// Encodes linear colors as sRGB, in place.
fn encode_srgb(pixels: &mut [u8]) {
    static TABLE: OnceLock<[u8; 256]> = OnceLock::new();
    let table = TABLE.get_or_init(|| {
        std::array::from_fn(|i| {
            let l = i as f32 / 255.0;
            let s = if l <= 0.003_130_8 {
                12.92 * l
            } else {
                1.055 * l.powf(1.0 / 2.4) - 0.055
            };
            (s * 255.0 + 0.5) as u8
        })
    });
    for p in pixels.as_chunks_mut::<4>().0 {
        for c in &mut p[..3] {
            *c = table[*c as usize];
        }
    }
}

fn decode_png(bytes: &[u8]) -> Result<Image, Error> {
    let bad = |_| Error::Malformed("PNG");
    let mut decoder = png::Decoder::new(std::io::Cursor::new(bytes));
    decoder.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = decoder.read_info().map_err(bad)?;
    let (width, height) = {
        let info = reader.info();
        (info.width, info.height)
    };
    check(width, height)?;
    if let Some(image) = light::decode_png(bytes, reader.info()) {
        return image;
    }
    let mut buf = vec![0; reader.output_buffer_size().ok_or(Error::Size(width, height))?];
    let frame = reader.next_frame(&mut buf).map_err(bad)?;
    let (w, h) = (frame.width as usize, frame.height as usize);
    let src = &buf[..frame.buffer_size()];
    let line = frame.line_size;
    let mut out = Vec::with_capacity(w * h * 4);
    for row in src.chunks(line).take(h) {
        match frame.color_type {
            png::ColorType::Rgba => out.extend_from_slice(&row[..w * 4]),
            png::ColorType::Rgb => {
                for p in row[..w * 3].as_chunks::<3>().0 {
                    out.extend_from_slice(&[p[0], p[1], p[2], 255]);
                }
            }
            png::ColorType::GrayscaleAlpha => {
                for p in row[..w * 2].as_chunks::<2>().0 {
                    out.extend_from_slice(&[p[0], p[0], p[0], p[1]]);
                }
            }
            png::ColorType::Grayscale => {
                for &g in &row[..w] {
                    out.extend_from_slice(&[g, g, g, 255]);
                }
            }
            png::ColorType::Indexed => return Err(Error::Unsupported("PNG palette left unexpanded")),
        }
    }
    let info = reader.info();
    let animated = info.animation_control.is_some_and(|a| a.num_frames > 1);
    let (w, h, out, o) = orient::upright(info.exif_metadata.as_deref(), frame.width, frame.height, out);
    Ok(Image::from_rgba8(w, h, out)?
        .with_animated(animated)
        .with_orientation(o))
}

impl PartialEq for Image {
    fn eq(&self, other: &Image) -> bool {
        self.id == other.id
    }
}

impl Eq for Image {}

impl Hash for Image {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.id.hash(state);
    }
}

impl fmt::Debug for Image {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Image")
            .field("id", &self.id)
            .field("width", &self.width)
            .field("height", &self.height)
            .field("format", &self.format())
            .finish()
    }
}

/// Little-endian readers over a file's bytes, failing as malformed past its end.
struct Bytes<'a> {
    bytes: &'a [u8],
    what: &'static str,
}

impl<'a> Bytes<'a> {
    fn new(bytes: &'a [u8], what: &'static str) -> Bytes<'a> {
        Bytes { bytes, what }
    }

    fn slice(&self, at: usize, len: usize) -> Result<&'a [u8], Error> {
        at.checked_add(len)
            .and_then(|end| self.bytes.get(at..end))
            .ok_or(Error::Malformed(self.what))
    }

    fn u8(&self, at: usize) -> Result<u8, Error> {
        Ok(self.slice(at, 1)?[0])
    }

    fn u16(&self, at: usize) -> Result<u16, Error> {
        let b = self.slice(at, 2)?;
        Ok(u16::from_le_bytes([b[0], b[1]]))
    }

    fn u32(&self, at: usize) -> Result<u32, Error> {
        let b = self.slice(at, 4)?;
        Ok(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }

    fn i32(&self, at: usize) -> Result<i32, Error> {
        Ok(self.u32(at)? as i32)
    }

    fn u64(&self, at: usize) -> Result<u64, Error> {
        let b = self.slice(at, 8)?;
        Ok(u64::from_le_bytes(b.try_into().expect("8 bytes")))
    }
}

/// A channel `mask` picks out of a pixel, scaled to 8 bits; 255 for an empty mask when `or` is 255.
fn masked(pixel: u32, mask: u32, or: u8) -> u8 {
    if mask == 0 {
        return or;
    }
    let shift = mask.trailing_zeros();
    let bits = (mask >> shift).count_ones();
    let v = (pixel & mask) >> shift;
    if bits >= 8 {
        (v >> (bits - 8)) as u8
    } else {
        // Scaled so the largest value is 255.
        ((v * 255 + ((1 << bits) - 1) / 2) / ((1 << bits) - 1)) as u8
    }
}

#[cfg(test)]
mod tests;
