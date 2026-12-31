
use super::*;
use crate::style::computed::FontStyle;
use crate::text::{Outline, TextEngine};

struct Square;
impl GlyphSource for Square {
    fn outline(&mut self, _: FontId, _: u32) -> Outline {
        let p = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
        vec![(0..4).map(|i| OutlineSegment::Line([p[i], p[(i + 1) % 4]])).collect()].into()
    }
}

#[test]
fn centered_stroke_keeps_its_hole_and_wide_mitered_corners() {
    let font = TextEngine::new().choose(&[], 400, FontStyle::Normal).font;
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

/// A stem and a crossbar through it, as a variable font keeps a glyph's strokes: two contours that overlap.
struct Cross;
impl GlyphSource for Cross {
    fn outline(&mut self, _: FontId, _: u32) -> Outline {
        let rect = |[x0, y0, x1, y1]: [f32; 4]| {
            let p = [[x0, y0], [x1, y0], [x1, y1], [x0, y1]];
            (0..4).map(|i| OutlineSegment::Line([p[i], p[(i + 1) % 4]])).collect()
        };
        vec![rect([0.4, 0.0, 0.6, 1.0]), rect([0.0, 0.4, 1.0, 0.6])].into()
    }
}

#[test]
fn a_stroke_outlines_overlapping_contours_once() {
    let font = TextEngine::new().choose(&[], 400, FontStyle::Normal).font;
    let (size, width) = (64.0, 4.0);
    let mask = glyph_stroke_mask(&mut Cross, font, 0, size, 0.0, width, 0);
    let field = glyph_stroke_field(&mut Cross, font, 0, 0.0, width / size);
    let masked = |x: f32, y: f32| {
        let (x, y) = ((x - mask.x as f32) as usize, (y - mask.y as f32) as usize);
        mask.cov[y * mask.w + x]
    };
    let sampled =
        |x: f32, y: f32| field_coverage(field.sample(x - field.x as f32 - 0.5, y - field.y as f32 - 0.5), 1.0);
    // Pixel centers, y down from the baseline: the stem's edges where the crossbar runs over them, and the
    // crossbar's where the stem does, then the outline of the cross itself.
    for (x, y) in [(25.6, -32.0), (38.4, -32.0), (32.0, -25.6), (32.0, -38.4)] {
        let (x, y) = (x + 0.5, y + 0.5);
        assert_eq!(masked(x, y), 0.0, "mask at ({x}, {y})");
        assert_eq!(sampled(x, y), 0.0, "field at ({x}, {y})");
    }
    for (x, y) in [(0.5, -32.0), (25.6, -50.0), (32.0, -63.5)] {
        assert!(
            masked(x, y) > 0.9 && sampled(x, y) > 0.9,
            "the cross's outline at ({x}, {y})"
        );
    }
}
