//! The colors a color font's letters are drawn in (`font-palette`): one of the font's own palettes, one with some of its
//! colors changed (`@font-palette-values`), or a mix of these.

use super::*;
use crate::style::computed::FontPalette;
use crate::style::font_rules::{BasePalette, FontRules};
use crate::style::values::Color;
use glyphux_gpu::glyphux::color::FontPalette as Palette;
use glyphux_gpu::glyphux::io::font::{Font, FontScaling};

impl TextEngine {
    /// The palette text of `details` is drawn in, in `face`; `None` for the one the font is drawn in anyway, or no
    /// palettes.
    pub(super) fn palette_of(&self, face: usize, details: &FontDetails) -> Option<Arc<Palette>> {
        if details.palette == FontPalette::Normal {
            return None;
        }
        let face = &self.faces[face];
        let font = Font::from_bytes(&face.data, face.index, FontScaling::EmNormalized).ok()?;
        let own = font.palette(0)?;
        let of = Of {
            font: &font,
            family: face.name(),
            rules: details.rules.as_deref(),
        };
        let colors: Vec<[u8; 4]> = of.colors(&details.palette).into_iter().map(bytes).collect();
        let palette = Palette::new(&colors);
        (palette != own).then(|| Arc::new(palette))
    }
}

/// The font a palette is asked of.
struct Of<'a> {
    font: &'a Font<'a>,
    family: &'a str,
    rules: Option<&'a FontRules>,
}

impl Of<'_> {
    /// All of its colors in `palette`.
    fn colors(&self, palette: &FontPalette) -> Vec<Color> {
        match palette {
            FontPalette::Normal => self.own(BasePalette::Index(0)),
            FontPalette::Light => self.own(BasePalette::Light),
            FontPalette::Dark => self.own(BasePalette::Dark),
            FontPalette::Named(name) => {
                let Some(rule) = self.rules.and_then(|r| r.palette(name, self.family)) else {
                    return self.own(BasePalette::Index(0));
                };
                let mut colors = self.own(rule.base);
                for &(at, color) in &rule.colors {
                    if let Some(c) = colors.get_mut(at as usize) {
                        *c = color;
                    }
                }
                colors
            }
            FontPalette::Mix(mix) => {
                // One after another, each into the mix of those before it.
                let mut so_far = 0.0;
                let mut mixed: Vec<Color> = vec![Color::TRANSPARENT; self.own(BasePalette::Index(0)).len()];
                for (part, much) in &mix.parts {
                    let much = f64::from(*much);
                    if much <= 0.0 {
                        continue;
                    }
                    let share = much / (so_far + much);
                    for (into, color) in mixed.iter_mut().zip(self.colors(part)) {
                        *into = if so_far == 0.0 {
                            color
                        } else {
                            mix.mixing.mix([(*into, 1.0 - share), (color, share)])
                        };
                    }
                    so_far += much;
                }
                for c in &mut mixed {
                    c.a *= so_far.min(1.0) as f32;
                }
                mixed
            }
        }
    }

    /// The colors of one of the font's own palettes, its first where it hasn't `which`.
    fn own(&self, which: BasePalette) -> Vec<Color> {
        let marked = |dark: bool| {
            (0..self.font.palette_count()).find(|&i| {
                let used = self.font.palette_use(i);
                if dark { used.dark } else { used.light }
            })
        };
        let index = match which {
            BasePalette::Light => marked(false),
            BasePalette::Dark => marked(true),
            BasePalette::Index(i) => u16::try_from(i).ok(),
        };
        let palette = index
            .and_then(|i| self.font.palette(i))
            .or_else(|| self.font.palette(0));
        let part = |v: u8| f32::from(v) / 255.0;
        palette.map_or(Vec::new(), |p| {
            p.colors()
                .map(|[r, g, b, a]| Color::rgba(part(r), part(g), part(b), part(a)))
                .collect()
        })
    }
}

fn bytes(c: Color) -> [u8; 4] {
    [c.r, c.g, c.b, c.a].map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8)
}
