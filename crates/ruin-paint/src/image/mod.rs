//! Ruin's images: pixels from an image file, or from the host, ready to draw.
//!
//! An [`Image`] is made once, from a file's bytes ([`Image::decode`]: PNG, JPEG, GIF, WebP, ICO, QOI, BMP, TGA, DDS
//! or KTX2, told apart by their first bytes), from RGBA8 pixels ([`Image::from_rgba8`]), or from GPU blocks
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

mod animation;
mod decode;
mod light;
mod orient;

use std::any::Any;
use std::borrow::Cow;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::sync::atomic::Ordering;
use std::sync::{Arc, OnceLock};

use crate::atomic::AtomicU64;

pub use animation::{Animation, Reel};
pub use decode::decode_blocks;

/// The widest and tallest image there may be, in pixels: wider than any GPU's textures, but past it an image is
/// more likely a broken file than a picture.
pub const MAX_SIDE: u32 = 1 << 15;

/// The most pixels an image file may have, and one that's [drawn](Image::drawn): 134 million, which take 512 MB, and a
/// quarter of that where pointers are 32 bits. A file of a few kilobytes can say it has a billion. An image made of pixels,
/// blocks or a texture that the app has already may have more.
pub const MAX_PIXELS: u64 = if cfg!(target_pointer_width = "64") {
    1 << 27
} else {
    1 << 25
};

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
    Unsupported(Cow<'static, str>),
    /// Bytes that aren't the file they start like.
    Malformed(Cow<'static, str>),
    /// No pixels, a side past [`MAX_SIDE`], or more than [`MAX_PIXELS`] in a file.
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

/// Whether an image's colors were multiplied by their alpha before it was stored.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Alpha {
    /// Not multiplied, as PNG has them.
    Straight,
    Premultiplied,
}

ruin_css::when!(Alpha: Premultiplied else Straight);

/// An image, drawn by `img` elements and `url()` backgrounds: see the [crate docs](crate).
pub struct Image {
    id: u64,
    width: u32,
    height: u32,
    source: Source,
    texture: Option<u64>,
    /// How that texture's texels are to be read.
    texels: Texels,
    /// Whether it's the first of a file's several pictures.
    animated: bool,
    /// The animation it's a frame of, for a file that plays.
    animation: Option<Arc<Animation>>,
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

/// Whether an image can be this size.
fn check(width: u32, height: u32) -> Result<(), Error> {
    if width == 0 || height == 0 || width > MAX_SIDE || height > MAX_SIDE {
        return Err(Error::Size(width, height));
    }
    Ok(())
}

/// [`check`], for one whose pixels Ruin makes the room for.
fn check_room(width: u32, height: u32) -> Result<(), Error> {
    check(width, height)?;
    if u64::from(width) * u64::from(height) > MAX_PIXELS {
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
            animation: None,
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
        check_room(width, height)?;
        Image::new(width, height, Source::Drawn(by)).with_texture(key)
    }

    /// One whose pixels `by` draws whenever they're asked for and not kept, for a GPU renderer to upload as any picture's: it
    /// holds no more than `by` does once they're there.
    #[doc(hidden)]
    pub fn drawn_when_asked(width: u32, height: u32, by: Arc<dyn Drawn>) -> Result<Image, Error> {
        check_room(width, height)?;
        Ok(Image::new(width, height, Source::Drawn(by)))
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
            return Err(Error::Malformed("an external texture key must be nonzero".into()));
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
            return Err(Error::Malformed("the pixels aren't width * height * 4 bytes".into()));
        }
        premultiply(&mut pixels);
        Image::from_premultiplied_rgba8(width, height, pixels)
    }

    /// An image of RGBA8 pixels whose colors are already multiplied by their alpha, rows top to bottom.
    pub fn from_premultiplied_rgba8(width: u32, height: u32, pixels: Vec<u8>) -> Result<Image, Error> {
        check(width, height)?;
        if pixels.len() != width as usize * height as usize * 4 {
            return Err(Error::Malformed("the pixels aren't width * height * 4 bytes".into()));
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
            return Err(Error::Malformed(
                "an image needs from one level to a whole mip chain".into(),
            ));
        }
        for (i, level) in levels.iter().enumerate() {
            let (w, h) = size_at(width, height, i as u32);
            if level.len() != w as usize * h as usize * 4 {
                return Err(Error::Malformed(
                    "a level's pixels aren't the bytes its size needs".into(),
                ));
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
    /// multiplied by their alpha or not, as `alpha` says.
    pub fn from_blocks(
        width: u32,
        height: u32,
        format: Format,
        levels: Vec<Vec<u8>>,
        alpha: Alpha,
    ) -> Result<Image, Error> {
        Image::blocks(width, height, format, levels, alpha == Alpha::Premultiplied, false)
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
                "an image's blocks need from one level to a whole mip chain".into(),
            ));
        }
        for (i, level) in levels.iter().enumerate() {
            let (w, h) = size_at(width, height, i as u32);
            if level.len() != format.level_bytes(w, h) {
                return Err(Error::Malformed(
                    "a level's blocks aren't the bytes its size needs".into(),
                ));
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

    /// An image from a file's bytes, whose kind is told by its first ones: PNG, JPEG (baseline or progressive), GIF,
    /// WebP (lossy or lossless), ICO (its largest picture), QOI, BMP, TGA, DDS or KTX2.
    ///
    /// Of a GIF, WebP or PNG with several frames it's the first, and [`Image::animation`] is what plays the rest: a page
    /// that shows it does. Of an array, a cube map or a volume, it's the first picture. It's turned upright by its EXIF orientation, as CSS's default
    /// `image-orientation: from-image` shows it ([`Image::as_encoded`] has it as stored).
    ///
    /// Blocks in a [`Format`] stay as they are, and any others (ETC2, EAC, ASTC and PVRTC) are decoded. A KTX2 may
    /// be compressed with Zstandard or zlib, and have had its blocks rearranged by mipple to compress better. Colors
    /// brighter than white are kept ([`Image::has_light`]): those of BC6H, of floats, and of a PNG that says it's PQ or HLG.
    ///
    /// A file cut short shows what it has, the rest clear, as in browsers.
    ///
    /// The pixelsmelt crate reads them. An app that depends on it too and turns on more of its features, such as `tiff`
    /// or `psd`, has those kinds here as well.
    pub fn decode(bytes: &[u8]) -> Result<Image, Error> {
        profiling::scope!("ruin decode image");
        decode::decode(bytes)
    }

    /// Whether it's a frame of an animation: a GIF, WebP or PNG that plays ([`Image::animation`]), or a texture file of
    /// several frames, of which Ruin shows only the first.
    pub fn is_animated(&self) -> bool {
        self.animated || self.animation.is_some()
    }

    /// The animation it's a frame of, for one decoded from a GIF, WebP or PNG of several frames.
    pub fn animation(&self) -> Option<&Arc<Animation>> {
        self.animation.as_ref()
    }

    fn with_animation(mut self, animation: Arc<Animation>) -> Image {
        self.animation = Some(animation);
        self
    }

    fn with_animated(mut self, animated: bool) -> Image {
        self.animated = animated;
        self
    }

    fn with_orientation(mut self, o: u8) -> Image {
        self.orientation = o.clamp(1, 8);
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
            let (format, pixels) = match &self.source {
                Source::Light(pixels) => (pixelsmelt::Format::RGBA16F, pixels.to_vec()),
                _ => (pixelsmelt::Format::RGBA8, self.rgba(0).to_vec()),
            };
            let (info, pixels) = pixelsmelt::Image::flat(format, self.width, self.height, pixels)
                .and_then(|image| image.turned(pixelsmelt::inverse_orientation(self.orientation)))
                .expect("whole pixels, and an orientation")
                .into_parts();
            let (w, h) = (info.shape.width, info.shape.height);
            let image = match &self.source {
                Source::Light(_) => Image::new(w, h, Source::Light(pixels.into_boxed_slice())),
                _ => Image::from_premultiplied_rgba8(w, h, pixels).expect("the same pixels, turned"),
            };
            Arc::new(Image {
                animation: self.animation.clone(),
                ..image.with_animated(self.animated)
            })
        }))
    }

    /// Where region `r` (x, y, width, height) of its upright pixels is in [`Image::as_encoded`]'s: the same
    /// pixels, as its file stored them.
    pub fn encoded_region(&self, r: [u32; 4]) -> [u32; 4] {
        let o = self.orientation;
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

#[cfg(test)]
mod tests;
