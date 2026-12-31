//! Text outlines, shared by the mask and distance-field renderers.

use super::*;
use crate::paint::vector::{PathBuilder, Stroke};

/// A glyph's centered stroke at `size` pixels per em. Width is in pixels; the synthetic italic shear
/// changes the outline before stroking, so the pen stays circular. Joins are mitered with limit four.
pub fn glyph_stroke_mask(
    engine: &mut dyn GlyphSource,
    font: FontId,
    glyph: u32,
    size: f32,
    skew: f32,
    width: f32,
    sub: u8,
) -> GlyphMask {
    if !(width > 0.0 && width.is_finite() && size > 0.0 && size.is_finite()) {
        return GlyphMask {
            x: 0,
            y: 0,
            w: 0,
            h: 0,
            cov: Vec::new(),
        };
    }
    let path = glyph_path(&stroked_outline(engine, font, glyph), size, skew);
    path_mask(
        &path,
        &vector::IDENTITY,
        &PathStyle::Stroke(Stroke {
            width,
            ..Stroke::default()
        }),
        [sub, 0],
    )
}

/// A distance field of the actual stroked glyph, with width in em units. Its bounds include the stroke;
/// sampling it does not widen or exhaust the distance range of the original glyph's field.
pub fn glyph_stroke_field(
    engine: &mut dyn GlyphSource,
    font: FontId,
    glyph: u32,
    skew: f32,
    width_em: f32,
) -> GlyphField {
    crate::text::stroke_field(&engine.outline(font, glyph), skew, width_em)
}

/// The outline a glyph's stroke follows: its contours merged where they overlap
/// ([`crate::text::merged_outline`]), so a variable font's R or A isn't outlined inside as well.
fn stroked_outline(engine: &mut dyn GlyphSource, font: FontId, glyph: u32) -> Vec<Vec<OutlineSegment>> {
    let outline = engine.outline(font, glyph);
    crate::text::merged_outline(&outline).unwrap_or_else(|| outline.to_vec())
}

/// The outline at the baseline origin in page units, shared with SVG export.
#[doc(hidden)]
pub fn glyph_path(outline: &[Vec<OutlineSegment>], size: f32, skew: f32) -> Path {
    let mut path = PathBuilder::new();
    let p = |[x, y]: [f32; 2]| [(x + skew * y) * size, -y * size];
    for contour in outline {
        let Some(first) = contour.first() else { continue };
        let a = match *first {
            OutlineSegment::Line([a, _]) | OutlineSegment::Quad([a, _, _]) | OutlineSegment::Cubic([a, _, _, _]) => a,
        };
        path.move_to(p(a));
        for seg in contour {
            match *seg {
                OutlineSegment::Line([_, b]) => {
                    path.line_to(p(b));
                }
                OutlineSegment::Quad([_, b, c]) => {
                    path.quad_to(p(b), p(c));
                }
                OutlineSegment::Cubic([_, b, c, d]) => {
                    path.cubic_to(p(b), p(c), p(d));
                }
            }
        }
        path.close();
    }
    path.finish()
}

#[cfg(test)]
mod tests;
