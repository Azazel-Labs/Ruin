//! Glyph outlines, apart from shaping and layout: what a renderer needs from the fonts to draw glyphs.

use std::sync::Arc;

use crate::hash::SlimMap;
use glyphux_gpu::glyphux::Segment;
use glyphux_gpu::glyphux::io::font::{Font, FontScaling};

use glyphux_gpu::glyphux::color::FontPalette;
pub use glyphux_gpu::glyphux::color::{ColorArt, ColorPicture};

use crate::text::bytes::FontBytes;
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

/// A loaded font instance as outlines need it: the font file's data (shared, not copied), which face of it, and
/// where its axes are.
#[derive(Clone, Debug)]
pub struct GlyphFont {
    data: FontBytes,
    index: u32,
    /// Where a variable font's axes are.
    axes: Box<[([u8; 4], f32)]>,
    /// Whether its letters are drawn thicker than it has them (`font-synthesis`).
    bold: bool,
    /// How much bigger it's drawn than its file has it (`size-adjust`, `font-size-adjust`).
    scale: f32,
    /// Whether it has glyphs in colors of its own.
    color: bool,
    /// The colors its glyphs are drawn in, if they aren't the font's own (`font-palette`).
    palette: Option<Arc<FontPalette>>,
    /// How far under where the font puts them its pictures are drawn, in em.
    lowered: f64,
}

/// Whether the font in `data` has glyphs in colors of its own.
pub(super) fn has_color(data: &[u8], index: u32) -> bool {
    Font::from_bytes(data, index, FontScaling::EmNormalized).is_ok_and(|f| f.has_color())
}

impl GlyphFont {
    pub(super) fn new(data: FontBytes, index: u32, axes: &[([u8; 4], f32)], bold: bool, scale: f32) -> GlyphFont {
        let color = has_color(&data, index);
        GlyphFont {
            data,
            index,
            axes: axes.into(),
            bold,
            scale,
            color,
            palette: None,
            lowered: 0.0,
        }
    }

    /// The font with its glyphs drawn in the colors of `palette`.
    pub(crate) fn colored(self, palette: Option<Arc<FontPalette>>) -> GlyphFont {
        GlyphFont { palette, ..self }
    }

    /// The font with its pictures (emoji) drawn `em` lower than it says.
    pub(crate) fn lowered(self, em: f64) -> GlyphFont {
        GlyphFont { lowered: em, ..self }
    }

    /// What it's made of its face.
    pub(crate) fn made(&self) -> super::tuned::Making<'_> {
        super::tuned::Making {
            axes: &self.axes,
            bold: self.bold,
            scale: self.scale,
            palette: self.palette.as_ref(),
        }
    }

    /// How tall the font says its capitals and its lowercase letters are, in em.
    pub(crate) fn heights(&self) -> [Option<f32>; 2] {
        let Some(font) = self.parse() else { return [None; 2] };
        let face = font.face();
        let em = f32::from(face.units_per_em()) / self.scale;
        [face.capital_height(), face.x_height()].map(|h| h.filter(|h| *h > 0).map(|h| f32::from(h) / em))
    }

    fn parse(&self) -> Option<Font<'_>> {
        let mut font = Font::from_bytes(&self.data, self.index, FontScaling::EmNormalized).ok()?;
        for (tag, value) in &self.axes {
            font.set_variation(std::str::from_utf8(tag).ok()?, *value);
        }
        Some(font.scaled(f64::from(self.scale)))
    }

    fn color_art(&self, glyph: u32, color: [u8; 4]) -> Option<ColorArt> {
        if !self.color || self.scale == 0.0 {
            return None;
        }
        let (font, glyph) = (self.parse()?, u16::try_from(glyph).ok()?);
        let mut art = match &self.palette {
            Some(palette) => font.color_art_in(glyph, palette, color).ok()?,
            None => font.color_art(glyph, 0, color).ok()?,
        };
        if let ColorArt::Picture(picture) = &mut art {
            picture.origin[1] -= self.lowered * f64::from(self.scale);
        }
        Some(art)
    }

    /// Parses the font's tables (a few microseconds) and loads one glyph: fine for a glyph new to an atlas.
    fn outline(&self, glyph: u32) -> Outline {
        if self.scale == 0.0 {
            return Vec::new().into();
        }
        let p = |v: glyphux_gpu::glyphux::Vec2| [v.x as f32, v.y as f32];
        let shape = self
            .parse()
            .and_then(|f| Some(f.glyph_by_index(u16::try_from(glyph).ok()?).ok()?.shape));
        let mut contours: Outline = shape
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
        // One the font has no shape for stays empty, which every such glyph shares.
        if self.bold && !contours.is_empty() {
            let contours = Arc::get_mut(&mut contours).expect("an outline nobody else has yet");
            super::tuned::embolden(contours, self.scale);
        }
        contours
    }
}

/// Glyph outlines for a list of fonts, each loaded once and kept. A [`TextEngine`](crate::text::TextEngine) only ever
/// adds fonts, so a renderer on another thread keeps its own `Glyphs` in step by adding the ones
/// [`TextEngine::glyph_fonts`](crate::text::TextEngine::glyph_fonts) gained since it last looked.
#[derive(Clone, Debug, Default)]
pub struct Glyphs {
    fonts: Vec<GlyphFont>,
    outlines: SlimMap<(FontId, u32), Outline>,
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
