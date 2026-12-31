//! Glyphs a font draws in its own colors (emoji): each is drawn as an image, by the CPU renderer and the GPU ones
//! alike.
//!
//! An image is made for a glyph at a size, on whole pixels around its origin, and a few times bigger than it's
//! drawn: its mip level at that size is then exactly the glyph's pixels, and there are more for a transform that
//! enlarges it.

use super::*;
use crate::image::{Drawn, Image};
use crate::paint::{Rect, Tile};
use crate::text::ColorArt;
use std::sync::Mutex;

/// How many times bigger than it's drawn an image is made, at most, to look sharp enlarged; how many for a drawing
/// shown at any size ([`Emoji::in_drawing`]).
const TIMES: f32 = 4.0;
const DRAWING_TIMES: f32 = 256.0;

/// The most pixels to an em an image is made with to look sharp enlarged, and the most it's made with at all.
const SHARP: f32 = 256.0;
const MOST: f32 = 1024.0;

/// The bytes of images [`Emojis`] keeps, about: past it, it starts again.
const KEPT: usize = 64 << 20;

/// A color glyph at a size: its image, and where that goes from the glyph's origin, in pixels.
#[derive(Clone, Debug)]
pub struct Emoji {
    pub image: Arc<Image>,
    pub rect: Rect,
}

impl Emoji {
    /// `glyph` at `size` pixels per em, sheared by `skew`, in text of `color`; `None` when its font has no colors of
    /// its own for it.
    pub fn new(
        engine: &mut dyn GlyphSource,
        font: FontId,
        glyph: u32,
        size: f32,
        skew: f32,
        color: Rgba8,
    ) -> Option<Emoji> {
        make(engine, font, glyph, size, skew, color, TIMES).0
    }

    /// [`Emoji::new`] in a drawing that may be shown at any size, where `size` says little of how big it's seen.
    pub(crate) fn in_drawing(
        engine: &mut dyn GlyphSource,
        font: FontId,
        glyph: u32,
        size: f32,
        skew: f32,
        color: Rgba8,
    ) -> Option<Emoji> {
        make(engine, font, glyph, size, skew, color, DRAWING_TIMES).0
    }

    /// The command that draws it with its origin at `at`, as opaque as `alpha`.
    pub fn draw(&self, at: [f32; 2], alpha: u8) -> Cmd {
        let (tile, shape) = self.place(at);
        Cmd::Image {
            region: [0, 0, self.image.width(), self.image.height()],
            image: Arc::clone(&self.image),
            tint: [255, 255, 255, alpha],
            tile,
            shape,
            filter: ImageFilter::Smooth,
            joins: [false; 4],
        }
    }

    /// The tile and shape of its image, its origin at `at`.
    pub fn place(&self, at: [f32; 2]) -> (Tile, RRect) {
        let r = Rect::new(at[0] + self.rect.x, at[1] + self.rect.y, self.rect.w, self.rect.h);
        let tile = Tile {
            origin: [r.x, r.y],
            size: [r.w, r.h],
            repeat: [false; 2],
            gap: [0.0; 2],
        };
        (tile, RRect::new(r, [0.0; 4]))
    }
}

/// How many times bigger than it's drawn at `size` pixels per em a glyph's image is made: a power of two, `most` at
/// most.
fn detail(size: f32, most: f32) -> f32 {
    let mut k = most;
    while k > 1.0 && size * k > SHARP || size * k > MOST {
        k *= 0.5;
    }
    k
}

/// [`Emoji::new`], and whether it draws in the text's color anywhere.
fn make(
    engine: &mut dyn GlyphSource,
    font: FontId,
    glyph: u32,
    size: f32,
    skew: f32,
    color: Rgba8,
    times: f32,
) -> (Option<Emoji>, bool) {
    if !(size > 0.0 && size.is_finite()) {
        return (None, false);
    }
    let Some(art) = engine.color_art(font, glyph, opaque(color).to_le_bytes()) else {
        return (None, false);
    };
    let k = detail(size, times);
    let Some(drawn) = art.render(f64::from(size * k), f64::from(skew)) else {
        return (None, art.uses_foreground());
    };
    // Grown to whole pixels of the size it's drawn at.
    let step = k.max(1.0) as i32;
    let (x0, y0) = (drawn.x.div_euclid(step) * step, drawn.y.div_euclid(step) * step);
    let side = |from: i32, start: i32, len: u32| ((start - from + len as i32) as u32).next_multiple_of(step as u32);
    let (w, h) = (side(x0, drawn.x, drawn.width), side(y0, drawn.y, drawn.height));
    let mut pixels = vec![0; w as usize * h as usize * 4];
    let (left, top) = ((drawn.x - x0) as usize, (drawn.y - y0) as usize);
    for (y, row) in drawn.rgba.chunks_exact(drawn.width as usize * 4).enumerate() {
        let at = ((top + y) * w as usize + left) * 4;
        pixels[at..at + row.len()].copy_from_slice(row);
    }
    let emoji = Image::from_premultiplied_rgba8(w, h, pixels).ok().map(|image| Emoji {
        image: Arc::new(image),
        rect: Rect::new(x0 as f32 / k, y0 as f32 / k, w as f32 / k, h as f32 / k),
    });
    (emoji, art.uses_foreground())
}

/// The pixels to an em of the biggest level of a glyph in a 3D scene ([`Emojis::in_world`]), and how many levels it has,
/// each half as big as the one before.
pub const WORLD_EM: f32 = 256.0;
pub const WORLD_LEVELS: u32 = 7;

/// What draws all the levels of a glyph in a 3D scene: side by side in one image, the biggest at the left and the others down
/// its right, so that each pixel reads the ones it sees (`world_glyph` in paint.wgsl).
#[derive(Debug)]
struct Levels {
    art: ColorArt,
    skew: f32,
    /// Its pixels as they were drawn to know their size, for the first to ask: a page may have hundreds of emoji, and the GPU
    /// has them from then on.
    first: Mutex<Option<Vec<u8>>>,
}

impl Drawn for Levels {
    fn draw(&self, _: u32, _: u32) -> Vec<u8> {
        let first = self.first.lock().unwrap_or_else(|e| e.into_inner()).take();
        first
            .or_else(|| Some(levels(&self.art, self.skew)?.0))
            .unwrap_or_default()
    }
}

/// The pixels of [`Levels`], the biggest's rectangle on a grid of [`WORLD_EM`] to the em from the glyph's origin.
fn levels(art: &ColorArt, skew: f32) -> Option<(Vec<u8>, [i32; 2], [u32; 2])> {
    let drawn = art.render(f64::from(WORLD_EM), f64::from(skew))?;
    // Grown to whole texels of the smallest level, and clear all around, for its edges to blend into nothing.
    let step = 1u32 << (WORLD_LEVELS - 1);
    let (w, h) = (
        (drawn.width + 2).next_multiple_of(step),
        (drawn.height + 2).next_multiple_of(step),
    );
    let (left, top) = ((w - drawn.width) / 2, (h - drawn.height) / 2);
    let mut biggest = vec![0; w as usize * h as usize * 4];
    for (y, row) in drawn.rgba.chunks_exact(drawn.width as usize * 4).enumerate() {
        let at = ((top as usize + y) * w as usize + left as usize) * 4;
        biggest[at..at + row.len()].copy_from_slice(row);
    }
    let whole = Image::from_premultiplied_rgba8(w, h, biggest).ok()?;
    let wide = w as usize + w as usize / 2;
    let mut pixels = vec![0; wide * h as usize * 4];
    for k in 0..WORLD_LEVELS {
        let (x, y) = match k {
            0 => (0, 0),
            _ => (w, h - (h >> (k - 1))),
        };
        let row = whole.level_size(k).0 as usize * 4;
        for (i, texels) in whole.rgba(k).chunks_exact(row).enumerate() {
            let at = ((y as usize + i) * wide + x as usize) * 4;
            pixels[at..at + row].copy_from_slice(texels);
        }
    }
    Some((pixels, [drawn.x - left as i32, drawn.y - top as i32], [w, h]))
}

/// [`Emojis::in_world`]'s glyph, whether it draws in the text's color anywhere, and about how many bytes it holds.
fn in_world(
    engine: &mut dyn GlyphSource,
    font: FontId,
    glyph: u32,
    skew: f32,
    color: Rgba8,
) -> (Option<Emoji>, bool, usize) {
    let Some(art) = engine.color_art(font, glyph, opaque(color).to_le_bytes()) else {
        return (None, false, 0);
    };
    let colored = art.uses_foreground();
    let Some((pixels, [x, y], [w, h])) = levels(&art, skew) else {
        return (None, colored, 0);
    };
    let bytes = match &art {
        ColorArt::Picture(p) => p.png.len(),
        // A shape has some tens of edges.
        ColorArt::Shapes(s) => s.steps.len() * 2048,
    };
    let first = Mutex::new(Some(pixels));
    let by = Arc::new(Levels { art, skew, first });
    let em = |v: f32| v / WORLD_EM;
    let emoji = Image::drawn_when_asked(w + w / 2, h, by).ok().map(|image| Emoji {
        image: Arc::new(image),
        rect: Rect::new(em(x as f32), em(y as f32), em(w as f32), em(h as f32)),
    });
    (emoji, colored, bytes)
}

/// The size in the [`Key`] of a glyph drawn by [`in_world`], the bits of no size.
const ANY_SIZE: u32 = u32::MAX;

/// A font, glyph, size, skew, and the text's color where the glyph draws in it (else 0).
type Key = (FontId, u32, u32, u32, u32);

/// The color glyphs drawn before, and which fonts have any.
#[derive(Clone, Debug, Default)]
pub struct Emojis {
    /// By font: whether it has color glyphs, where that was asked.
    fonts: Vec<Option<bool>>,
    /// Each glyph drawn, or `None` for one that isn't in color, and whether it draws in the text's color: that one
    /// is under its color's key too.
    glyphs: SlimMap<Key, (Option<Emoji>, bool)>,
    bytes: usize,
}

impl Emojis {
    /// Whether `font` has color glyphs, if it was asked before.
    pub fn knows_font(&self, font: FontId) -> Option<bool> {
        self.fonts.get(font.to_bits() as usize).copied().flatten()
    }

    /// Whether `font` has color glyphs.
    #[inline]
    pub fn font(&mut self, engine: &mut dyn GlyphSource, font: FontId) -> bool {
        match self.knows_font(font) {
            Some(has) => has,
            None => self.ask_font(engine, font),
        }
    }

    /// [`Emojis::font`], of a font that wasn't asked before.
    #[cold]
    fn ask_font(&mut self, engine: &mut dyn GlyphSource, font: FontId) -> bool {
        let at = font.to_bits() as usize;
        if self.fonts.len() <= at {
            self.fonts.resize(at + 1, None);
        }
        let has = engine.has_color(font);
        self.fonts[at] = Some(has);
        has
    }

    /// [`Emoji::new`]'s glyph, if it was drawn before.
    pub fn knows(&self, font: FontId, glyph: u32, size: f32, skew: f32, color: Rgba8) -> Option<Option<Emoji>> {
        self.kept((font, glyph, size.to_bits(), skew.to_bits()), color)
    }

    fn kept(&self, (font, glyph, size, skew): (FontId, u32, u32, u32), color: Rgba8) -> Option<Option<Emoji>> {
        let (emoji, colored) = self.glyphs.get(&(font, glyph, size, skew, 0))?;
        if !colored {
            return Some(emoji.clone());
        }
        let own = (font, glyph, size, skew, opaque(color));
        Some(self.glyphs.get(&own)?.0.clone())
    }

    /// [`Emoji::new`]'s glyph, drawn the first time.
    pub fn glyph(
        &mut self,
        engine: &mut dyn GlyphSource,
        font: FontId,
        glyph: u32,
        size: f32,
        skew: f32,
        color: Rgba8,
    ) -> Option<Emoji> {
        self.keep((font, glyph, size.to_bits(), skew.to_bits()), color, || {
            let (emoji, colored) = make(engine, font, glyph, size, skew, color, TIMES);
            // With its mip levels, a third more.
            let bytes = emoji.as_ref().map_or(0, |e| e.image.rgba(0).len() / 3 * 4);
            (emoji, colored, bytes)
        })
    }

    /// `glyph` for a page that a camera sees from anywhere, drawn the first time: its image is [`WORLD_LEVELS`] of them, from
    /// [`WORLD_EM`] pixels to the em, and its rectangle is in ems. `None` as [`Emoji::new`] has it.
    pub fn in_world(
        &mut self,
        engine: &mut dyn GlyphSource,
        font: FontId,
        glyph: u32,
        skew: f32,
        color: Rgba8,
    ) -> Option<Emoji> {
        self.keep((font, glyph, ANY_SIZE, skew.to_bits()), color, || {
            in_world(engine, font, glyph, skew, color)
        })
    }

    /// The glyph kept under this key, or the one `draw` gives, with whether it draws in the text's color and its bytes, kept from
    /// now on.
    fn keep(
        &mut self,
        key: (FontId, u32, u32, u32),
        color: Rgba8,
        draw: impl FnOnce() -> (Option<Emoji>, bool, usize),
    ) -> Option<Emoji> {
        if let Some(known) = self.kept(key, color) {
            return known;
        }
        if self.bytes > KEPT {
            self.glyphs.clear();
            self.bytes = 0;
        }
        let (emoji, colored, bytes) = draw();
        self.bytes += 64 + bytes;
        let key = |own| (key.0, key.1, key.2, key.3, own);
        if colored {
            self.glyphs.insert(key(opaque(color)), (emoji.clone(), true));
            self.glyphs.insert(key(0), (None, true));
        } else {
            self.glyphs.insert(key(0), (emoji.clone(), false));
        }
        emoji
    }
}

/// `color` made opaque, packed: a key that's never 0.
fn opaque(color: Rgba8) -> u32 {
    color.0 | 0xff00_0000
}

/// The coverage of a color glyph's own shape, as [`glyph_mask`] has an outline's: its shadow. `None` for a glyph
/// that isn't in color.
pub(super) fn emoji_mask(
    engine: &mut dyn GlyphSource,
    font: FontId,
    glyph: u32,
    size: f32,
    skew: f32,
    sub: u8,
) -> Option<GlyphMask> {
    if !engine.has_color(font) {
        return None;
    }
    let art = engine.color_art(font, glyph, [0, 0, 0, 255])?;
    let empty = GlyphMask {
        x: 0,
        y: 0,
        w: 0,
        h: 0,
        cov: Vec::new(),
    };
    let Some(drawn) = art.render(f64::from(size), f64::from(skew)) else {
        return Some(empty);
    };
    Some(GlyphMask {
        // Whole pixels, as the glyph itself is drawn.
        x: drawn.x + i32::from(sub >= 2),
        y: drawn.y,
        w: drawn.width as usize,
        h: drawn.height as usize,
        cov: drawn
            .rgba
            .as_chunks::<4>()
            .0
            .iter()
            .map(|c| f32::from(c[3]) / 255.0)
            .collect(),
    })
}

impl Raster {
    /// Whether `font` has color glyphs, noted for the bands' rasters.
    pub(crate) fn color_font(&mut self, engine: &mut dyn GlyphSource, font: FontId) -> bool {
        match self.emojis.knows_font(font) {
            Some(has) => has,
            None if self.shared => engine.has_color(font),
            None => Arc::make_mut(&mut self.emojis).font(engine, font),
        }
    }

    /// [`Raster::glyph_run`] in a font with color glyphs: each of those as its image, with the color's alpha, and
    /// the font's other glyphs as any font's. A stroke draws nothing around a color glyph.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn emoji_run(
        &mut self,
        engine: &mut dyn GlyphSource,
        font: FontId,
        size: f32,
        color: Color,
        [skew, stroke]: [f32; 2],
        origin: [f32; 2],
        glyphs: &[GlyphPos],
    ) {
        let packed = Rgba8::pack(color);
        let smooth = self.xf().draws_from_fields(&self.text_fields, size, 0.0);
        for g in glyphs {
            let emoji = match self.emojis.knows(font, g.glyph, size, skew, packed) {
                Some(known) => known,
                None if self.shared => Emoji::new(engine, font, g.glyph, size, skew, packed),
                None => Arc::make_mut(&mut self.emojis).glyph(engine, font, g.glyph, size, skew, packed),
            };
            let Some(emoji) = emoji else {
                let g = std::slice::from_ref(g);
                self.plain_run(engine, font, size, color, [skew, 0.0, stroke], false, origin, g);
                continue;
            };
            if stroke > 0.0 {
                continue;
            }
            let (tile, shape) = emoji.place(emoji_at(origin, g, EmojiAt::when(smooth)));
            let (w, h) = emoji.image.size();
            let tint = [255, 255, 255, packed.0.to_le_bytes()[3]];
            let how = (ImageFilter::Smooth, [false; 4]);
            self.image(&emoji.image, [0, 0, w, h], tint, &tile, &shape, how);
        }
    }
}

/// Where [`emoji_at`] puts a color glyph.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EmojiAt {
    WholePixel,
    OwnPlace,
}

ruin_css::when!(EmojiAt: OwnPlace else WholePixel);

/// Where a color glyph's origin goes, in a run from `origin`: on a whole pixel, or for one drawn as big or scaled
/// text is, at its own place.
pub fn emoji_at(origin: [f32; 2], g: &GlyphPos, at: EmojiAt) -> [f32; 2] {
    if at == EmojiAt::OwnPlace {
        return [origin[0] + g.x, origin[1] + g.y];
    }
    let (x, y, sub) = snap_glyph_at(origin, g.x, g.y);
    [x + f32::from(u8::from(sub >= 2)), y]
}
