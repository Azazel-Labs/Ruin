//! What formulas draw besides text: fractions' bars, roots' signs and the lines over what's under them.

use super::*;

impl Builder<'_> {
    /// The lines and the sign of box `b`, if it's one of a formula's that has any, in its text's color.
    pub(crate) fn math_marks(&mut self, b: &BoxLayout, style: &ComputedStyle) {
        let layout = self.layout;
        let Some(marks) = layout.box_index(b.node).and_then(|i| layout.math_marks(i)) else {
            return;
        };
        if style.visibility != Visibility::Visible {
            return;
        }
        let color = style.text_color();
        let (x, y) = (b.rect.x, b.rect.y);
        for bar in &marks.bars {
            // On whole pixels, as underlines are, so that a thin line is crisp.
            let rect = Rect::new(x + bar.x, (y + bar.y).round(), bar.w, bar.h.round().max(1.0));
            self.cmds.push(Cmd::Fill {
                joins: [false; 4],
                shape: RRect::new(rect, [0.0; 4]),
                paint: Paint::Solid(color),
            });
        }
        if let Some((sx, sy, sign)) = &marks.sign
            && let Some(&crate::text::Glyph { font, size, .. }) = sign.glyphs.first()
        {
            let glyphs = sign.glyphs.iter().map(|g| GlyphPos {
                glyph: g.glyph,
                x: g.x,
                y: g.y,
            });
            self.push_glyphs(font, size, color, [0.0; 2], [x + sx, y + sy], glyphs);
        }
    }
}
