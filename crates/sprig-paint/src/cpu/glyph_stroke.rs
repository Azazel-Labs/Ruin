//! Text outlines, shared by the mask and distance-field renderers.

use super::*;
use crate::vector::{PathBuilder, Stroke};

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
    let path = glyph_path(&engine.outline(font, glyph), size, skew);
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
    if !(width_em > 0.0 && width_em.is_finite()) {
        return GlyphField::default();
    }
    let path = glyph_path(&engine.outline(font, glyph), 1.0, skew);
    let mut lines = Polylines::default();
    // Flatten more finely than the field's texels: at most 1/40 texel of curve error. The geometry is
    // cached by width/em, so changing font size with the same ratio reuses it.
    let precision = FIELD_EM * 4.0;
    flatten(
        &path,
        &[precision, 0.0, 0.0, precision, 0.0, 0.0],
        &vector::IDENTITY,
        &mut lines,
    );
    let mut polys = Polylines::default();
    stroke(
        &lines,
        &Stroke {
            width: width_em,
            ..Stroke::default()
        },
        precision,
        &mut polys,
    );
    let mut outline = Vec::with_capacity(polys.len());
    for i in 0..polys.len() {
        let poly = polys.get_mut(i);
        // Every stroke piece contributes positively to the nonzero union, including overlaps at joins.
        if signed_area(poly) < 0.0 {
            poly.reverse();
        }
        if poly.len() < 3 {
            continue;
        }
        outline.push(
            (0..poly.len())
                .map(|j| {
                    let [x0, y0] = poly[j];
                    let [x1, y1] = poly[(j + 1) % poly.len()];
                    OutlineSegment::Line([[x0, -y0], [x1, -y1]])
                })
                .collect(),
        );
    }
    sprig_text::outline_field(&outline, 0.0)
}

fn glyph_path(outline: &[Vec<OutlineSegment>], size: f32, skew: f32) -> Path {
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
mod tests {
    use super::*;
    use sprig_text::{Outline, TextEngine};

    struct Square;
    impl GlyphSource for Square {
        fn outline(&mut self, _: FontId, _: u32) -> Outline {
            let p = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
            vec![(0..4).map(|i| OutlineSegment::Line([p[i], p[(i + 1) % 4]])).collect()].into()
        }
    }

    #[test]
    fn centered_stroke_keeps_its_hole_and_wide_mitered_corners() {
        let font = TextEngine::new().choose(&[], 400, false).font;
        for width in [2.0, 12.0, 80.0] {
            let size = 64.0;
            let mask = glyph_stroke_mask(&mut Square, font, 0, size, 0.0, width, 0);
            let field = glyph_stroke_field(&mut Square, font, 0, 0.0, width / size);
            let sample =
                |x: f32, y: f32| field_coverage(field.sample(x - field.x as f32 - 0.5, y - field.y as f32 - 0.5), 1.0);
            let half = width / 2.0;
            assert!((field.x as f32) < -half && (field.y as f32) < -size - half);
            assert!(sample(-half + 0.75, -size - half + 0.75) > 0.98, "miter corner {width}");
            assert_eq!(sample(-half - 1.0, -size - half - 1.0), 0.0);
            assert_eq!(sample(size / 2.0, -size / 2.0), if width < size { 0.0 } else { 1.0 });
            for y in 0..mask.h {
                for x in 0..mask.w {
                    let actual = mask.cov[y * mask.w + x];
                    let expected = sample(x as f32 + mask.x as f32 + 0.5, y as f32 + mask.y as f32 + 0.5);
                    assert!(
                        (actual - expected).abs() < 0.08,
                        "{width}: ({x}, {y}) mask {actual}, field {expected}"
                    );
                }
            }
        }
    }
}
