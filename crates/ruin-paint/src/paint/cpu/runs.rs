//! Drawing runs of glyphs: from masks, or from distance fields where they're big or a transform scales them.

use super::*;

impl Raster {
    /// Draws a run of `glyphs` from `origin`: color glyphs in their own colors, unless it's a `mask` or blurred.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn glyph_run(
        &mut self,
        engine: &mut dyn GlyphSource,
        font: FontId,
        size: f32,
        color: Color,
        [skew, blur, stroke]: [f32; 3],
        mask: bool,
        origin: [f32; 2],
        glyphs: &[GlyphPos],
    ) {
        if !mask && blur == 0.0 && self.color_font(engine, font) {
            self.emoji_run(engine, font, size, color, [skew, stroke], origin, glyphs);
            return;
        }
        self.plain_run(engine, font, size, color, [skew, blur, stroke], mask, origin, glyphs);
    }

    /// [`Raster::glyph_run`] for glyphs of one color.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn plain_run(
        &mut self,
        engine: &mut dyn GlyphSource,
        font: FontId,
        size: f32,
        color: Color,
        [skew, blur, stroke]: [f32; 3],
        mask: bool,
        origin: [f32; 2],
        glyphs: &[GlyphPos],
    ) {
        let c = self.space.ink(premul(color));
        if !mask && self.xf().draws_from_fields(size, blur) {
            self.field_run(engine, font, size, c, [skew, stroke / size], origin, glyphs);
            return;
        }
        let mut cache = Arc::clone(&self.glyphs);
        for g in glyphs {
            let (ox, oy, sub) = snap_glyph_at(origin, g.x, g.y);
            let key = (
                font,
                g.glyph,
                size.to_bits(),
                sub,
                skew.to_bits(),
                blur.to_bits(),
                stroke.to_bits(),
            );
            if let Some(mask) = cache.get(&key) {
                self.mask(mask, ox as i32 + mask.x, oy as i32 + mask.y, c, None);
                continue;
            }
            let mask = blur_mask(
                if stroke > 0.0 {
                    glyph_stroke_mask(engine, font, g.glyph, size, skew, stroke, sub)
                } else {
                    glyph_mask(engine, font, g.glyph, size, skew, sub)
                },
                blur,
            );
            self.mask(&mask, ox as i32 + mask.x, oy as i32 + mask.y, c, None);
            if !self.shared {
                // Kept with the cache held only here, so it isn't copied.
                drop(cache);
                Arc::make_mut(&mut self.glyphs).insert(key, mask);
                cache = Arc::clone(&self.glyphs);
            }
        }
    }

    /// [`Raster::glyph_run`] for a run drawn from its glyphs' distance fields ([`draws_from_fields`]): each at its
    /// own place, not snapped to pixels, a field texel [`FIELD_EM`]th of an em.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn field_run(
        &mut self,
        engine: &mut dyn GlyphSource,
        font: FontId,
        size: f32,
        c: [f32; 4],
        [skew, stroke_em]: [f32; 2],
        origin: [f32; 2],
        glyphs: &[GlyphPos],
    ) {
        let k = size / FIELD_EM;
        let mut cache = Arc::clone(&self.fields);
        for g in glyphs {
            let key = (font, g.glyph, skew.to_bits(), stroke_em.to_bits());
            if let Some(field) = cache.get(&key) {
                if field.w > 0 {
                    self.field(field, field_corner(origin, g, field, k), size, c);
                }
                continue;
            }
            let field = if stroke_em > 0.0 {
                glyph_stroke_field(engine, font, g.glyph, skew, stroke_em)
            } else {
                glyph_field(engine, font, g.glyph, skew)
            };
            if field.w > 0 {
                self.field(&field, field_corner(origin, g, &field, k), size, c);
            }
            if !self.shared {
                drop(cache);
                Arc::make_mut(&mut self.fields).insert(key, field);
                cache = Arc::clone(&self.fields);
            }
        }
    }

    /// Blends `c` through a glyph's distance field whose top-left corner is at `at`, drawn `size` pixels to the em.
    pub(crate) fn field(&mut self, field: &GlyphField, at: [f32; 2], size: f32, c: [f32; 4]) {
        let k = size / FIELD_EM;
        let (w, h) = (field.w as f32 * k, field.h as f32 * k);
        let Some(reg) = self.region([at[0], at[1], at[0] + w, at[1] + h]) else {
            return;
        };
        let xf = self.xf();
        let texels = FIELD_EM / size;
        for y in reg.y0..reg.y1 {
            for x in reg.x0..reg.x1 {
                let [lx, ly] = local(&xf, x, y);
                let rgb = field.sample((lx - at[0]) * texels - 0.5, (ly - at[1]) * texels - 0.5);
                let a = field_coverage(rgb, xf.scale_at(x, y) / texels);
                if a > 0.0 {
                    self.put(x, y, c, a);
                }
            }
        }
    }
}
