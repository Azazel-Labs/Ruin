//! Text in a 3D view: set by a text engine into one path of glyph outlines, then laid in the scene as a flat
//! shape, facing the camera or in a plane.

use std::sync::Arc;

use crate::text::{FontChoice, FontId, LaterFonts, OutlineSegment, ParagraphParams, TextAlign, TextEngine, TextRun};

use crate::paint::vector::{Path, PathBuilder};

/// What a 3D view's text is set with: a text engine and the font it chose.
pub struct Letters<'a> {
    engine: &'a mut TextEngine,
    font: FontId,
    later: LaterFonts,
    /// The slant added when no italic face matched.
    skew: f32,
}

/// The size text is laid out at, so outlines keep their precision; the path is scaled back to ems.
const SET_SIZE: f32 = 100.0;

impl<'a> Letters<'a> {
    /// Text set by `engine` in the font it chose, `choice`: slanted when that's a synthetic italic.
    pub fn new(engine: &'a mut TextEngine, choice: FontChoice) -> Letters<'a> {
        Letters {
            engine,
            font: choice.font,
            later: choice.later,
            skew: if choice.synthetic_italic {
                crate::paint::text::ITALIC_SKEW
            } else {
                0.0
            },
        }
    }

    /// `text` as one path of its glyphs' outlines, in ems with y up: each line centered across x = 0, the first
    /// line's baseline on y = 0 and the rest under it. `None` when nothing draws (all spaces).
    pub(super) fn set(&mut self, text: &str) -> Option<Arc<Path>> {
        let params = ParagraphParams {
            width: None,
            wrap: false,
            break_words: crate::text::BreakWords::Overflowing,
            align: TextAlign::Center,
            metrics: (None).into(),
            base_rtl: None,
            max_lines: None,
            fit: None,
            wrap_style: Default::default(),
        };
        let run = TextRun {
            emoji: Default::default(),
            features: Default::default(),
            line_height: None,
            range: 0..text.len(),
            font: self.font,
            later: self.later,
            size: SET_SIZE,
            style: 0,
            letter_spacing: 0.0,
            inline_box: None,
            vertical_align: crate::text::VerticalAlign::default(),
            edges: [0.0; 2],
            spaces: Default::default(),
            spacing: Default::default(),
        };
        let p = self.engine.layout(text, &[run], &params);
        let baseline = p.lines.first().map_or(0.0, |l| l.baseline);
        let middle = p.content_width / 2.0;
        let skew = self.skew;
        let mut b = PathBuilder::new();
        for g in &p.glyphs {
            let outline = self.engine.outline(g.font, g.glyph);
            // Em units at the glyph's size, y up, to ems of the text, y up.
            let at = |q: [f32; 2]| {
                [
                    (g.x - middle + (q[0] + skew * q[1]) * g.size) / SET_SIZE,
                    (baseline - g.y + q[1] * g.size) / SET_SIZE,
                ]
            };
            for contour in outline.iter() {
                let start = match contour.first() {
                    Some(OutlineSegment::Line(q)) => q[0],
                    Some(OutlineSegment::Quad(q)) => q[0],
                    Some(OutlineSegment::Cubic(q)) => q[0],
                    None => continue,
                };
                b.move_to(at(start));
                for seg in contour {
                    match *seg {
                        OutlineSegment::Line([_, q]) => b.line_to(at(q)),
                        OutlineSegment::Quad([_, k, q]) => b.quad_to(at(k), at(q)),
                        OutlineSegment::Cubic([_, k1, k2, q]) => b.cubic_to(at(k1), at(k2), at(q)),
                    }
                }
                b.close();
            }
        }
        let path = b.finish();
        (!path.is_empty()).then(|| Arc::new(path))
    }
}
