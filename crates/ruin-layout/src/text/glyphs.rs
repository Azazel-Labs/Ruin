//! Glyph outlines, apart from shaping and layout: what a renderer needs from the fonts to draw glyphs.

use std::sync::Arc;

use crate::hash::FastMap;
use glyphux_gpu::glyphux::Segment;
use glyphux_gpu::glyphux::io::font::{Font, FontScaling};

pub use glyphux_gpu::glyphux::color::{ColorArt, ColorPicture};

use super::axes::Look;
use crate::text::{FontId, Outline, OutlineSegment};

/// Where a renderer gets the outlines of the glyphs it hasn't drawn before: a [`TextEngine`](crate::text::TextEngine),
/// or a [`Glyphs`] of its own, to draw on another thread while the engine lays out the next frame.
pub trait GlyphSource {
    /// A glyph's outline, in em units with y up; empty for glyphs without one (spaces).
    fn outline(&mut self, font: FontId, glyph: u32) -> Outline;

    /// Whether the font has glyphs in colors of its own (emoji), which [`color_art`](Self::color_art) gives.
    fn has_color(&self, _font: FontId) -> bool {
        false
    }

    /// A glyph's own artwork, for text in `color` (sRGB), or `None` for one drawn by its outline.
    fn color_art(&mut self, _font: FontId, _glyph: u32, _color: [u8; 4]) -> Option<ColorArt> {
        None
    }
}

/// A loaded font instance as outlines need it: the font file's data (shared, not copied), which face of it, and at
/// which point of its axes.
#[derive(Clone, Debug)]
pub struct GlyphFont {
    data: Arc<Vec<u8>>,
    index: u32,
    axes: Arc<[([u8; 4], f32)]>,
    /// How far its outlines are pushed out, in em, for a bold it lacks.
    bolder: f32,
    /// Whether it has glyphs in colors of its own.
    color: bool,
    /// Which palette those are painted from.
    palette: u16,
    /// How far under where the font puts them its pictures are drawn, in em.
    lowered: f64,
}

/// Whether the font in `data` has glyphs in colors of its own.
pub(super) fn has_color(data: &[u8], index: u32) -> bool {
    Font::from_bytes(data, index, FontScaling::EmNormalized).is_ok_and(|f| f.has_color())
}

impl GlyphFont {
    /// Face `index` of `data` at `axes`, drawn otherwise as `look` says.
    pub(crate) fn new(mut data: Arc<Vec<u8>>, index: u32, axes: Vec<([u8; 4], f32)>, look: &Look) -> GlyphFont {
        let color = has_color(&data, index);
        if let Some(colors) = look.colors.as_deref().filter(|_| color) {
            // A copy of the file: a palette is a few bytes of it, but the reader takes it whole.
            super::patch::palette(Arc::<Vec<u8>>::make_mut(&mut data), index, look.palette, colors);
        }
        GlyphFont {
            data,
            index,
            axes: axes.into(),
            bolder: f32::from(look.bolder) / 1024.0,
            color,
            palette: look.palette,
            lowered: 0.0,
        }
    }

    /// The font with its pictures (emoji) drawn `em` lower than it says.
    pub(crate) fn lowered(self, em: f64) -> GlyphFont {
        GlyphFont { lowered: em, ..self }
    }

    fn parse(&self) -> Option<Font<'_>> {
        let mut font = Font::from_bytes(&self.data, self.index, FontScaling::EmNormalized).ok()?;
        for (tag, v) in self.axes.iter() {
            if let Ok(tag) = std::str::from_utf8(tag) {
                font.set_variation(tag, *v);
            }
        }
        Some(font)
    }

    fn color_art(&self, glyph: u32, color: [u8; 4]) -> Option<ColorArt> {
        if !self.color {
            return None;
        }
        let mut art = self
            .parse()?
            .color_art(u16::try_from(glyph).ok()?, self.palette, color)
            .ok()?;
        if let ColorArt::Picture(picture) = &mut art {
            picture.origin[1] -= self.lowered;
        }
        Some(art)
    }

    /// Parses the font's tables (a few microseconds) and loads one glyph: fine for a glyph new to an atlas.
    fn outline(&self, glyph: u32) -> Outline {
        let p = |v: glyphux_gpu::glyphux::Vec2| [v.x as f32, v.y as f32];
        let shape = self
            .parse()
            .and_then(|f| Some(f.glyph_by_index(u16::try_from(glyph).ok()?).ok()?.shape));
        let mut contours: Vec<Vec<OutlineSegment>> = shape
            .map(|shape| {
                shape
                    .contours
                    .iter()
                    .map(|c| {
                        c.edges
                            .iter()
                            .map(|e| match e.segment {
                                Segment::Linear([a, b]) => OutlineSegment::Line([p(a), p(b)]),
                                Segment::Quadratic([a, b, c]) => OutlineSegment::Quad([p(a), p(b), p(c)]),
                                Segment::Cubic([a, b, c, d]) => OutlineSegment::Cubic([p(a), p(b), p(c), p(d)]),
                            })
                            .collect()
                    })
                    .collect()
            })
            .unwrap_or_default();
        if self.bolder != 0.0 {
            super::bolder::push_out(&mut contours, self.bolder);
        }
        contours.into()
    }
}

/// Glyph outlines for a list of fonts, each loaded once and kept. A [`TextEngine`](crate::text::TextEngine) only ever
/// adds fonts, so a renderer on another thread keeps its own `Glyphs` in step by adding the ones
/// [`TextEngine::glyph_fonts`](crate::text::TextEngine::glyph_fonts) gained since it last looked.
#[derive(Clone, Debug, Default)]
pub struct Glyphs {
    fonts: Vec<GlyphFont>,
    outlines: FastMap<(FontId, u32), Outline>,
}

impl Glyphs {
    /// No fonts yet.
    pub fn new() -> Glyphs {
        Glyphs::default()
    }

    /// The fonts it has, in [`FontId`] order.
    pub fn fonts(&self) -> &[GlyphFont] {
        &self.fonts
    }

    /// Adds fonts after the ones it has: the next [`FontId`]s.
    pub fn add_fonts(&mut self, fonts: &[GlyphFont]) {
        self.fonts.extend_from_slice(fonts);
    }

    pub(crate) fn push(&mut self, font: GlyphFont) {
        self.fonts.push(font);
    }

    /// Forgets the outlines it loaded (not its fonts).
    pub fn clear_outlines(&mut self) {
        self.outlines.clear();
    }
}

impl GlyphSource for Glyphs {
    /// # Panics
    ///
    /// If `font` isn't one of its fonts: a font the engine added that wasn't passed on with
    /// [`add_fonts`](Self::add_fonts).
    fn outline(&mut self, font: FontId, glyph: u32) -> Outline {
        if let Some(o) = self.outlines.get(&(font, glyph)) {
            return o.clone();
        }
        let f = self.fonts.get(font.0 as usize).unwrap_or_else(|| {
            panic!(
                "font {} isn't among the {} fonts given to these glyphs: pass on what the engine's glyph_fonts gained",
                font.0,
                self.fonts.len()
            )
        });
        let o = f.outline(glyph);
        self.outlines.insert((font, glyph), o.clone());
        o
    }

    fn has_color(&self, font: FontId) -> bool {
        self.fonts.get(font.0 as usize).is_some_and(|f| f.color)
    }

    fn color_art(&mut self, font: FontId, glyph: u32, color: [u8; 4]) -> Option<ColorArt> {
        self.fonts.get(font.0 as usize)?.color_art(glyph, color)
    }
}
