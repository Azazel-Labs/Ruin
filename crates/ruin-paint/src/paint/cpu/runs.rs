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
                self.mask(
                    mask,
                    (ox as i32).saturating_add(mask.x),
                    (oy as i32).saturating_add(mask.y),
                    c,
                    None,
                );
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
            self.mask(
                &mask,
                (ox as i32).saturating_add(mask.x),
                (oy as i32).saturating_add(mask.y),
                c,
                None,
            );
            if !self.shared && self.keeps(size_of_val(&*mask.cov)) {
                // Kept with the cache held only here, so it isn't copied.
                drop(cache);
                Arc::make_mut(&mut self.glyphs).insert(key, mask);
                cache = Arc::clone(&self.glyphs);
            }
        }
    }

    /// [`Raster::glyph_run`] for a run drawn from its glyphs' distance fields ([`draws_from_fields`]): each at its
    /// own place, not snapped to pixels.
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
        let mut cache = Arc::clone(&self.fields);
        let (stroke_em, band) = stroke_from(stroke_em);
        for g in glyphs {
            let key = (font, g.glyph, skew.to_bits(), stroke_em.to_bits());
            if let Some((field, em)) = cache.get(&key) {
                if field.w > 0 {
                    self.field(
                        field,
                        field_corner(origin, g, field, size / em),
                        size / em,
                        band * em,
                        c,
                    );
                }
                continue;
            }
            let (field, em) = sized_field(&engine.outline(font, g.glyph), skew, stroke_em);
            if field.w > 0 {
                self.field(
                    &field,
                    field_corner(origin, g, &field, size / em),
                    size / em,
                    band * em,
                    c,
                );
            }
            if !self.shared && self.keeps(field.rgba.len()) {
                drop(cache);
                Arc::make_mut(&mut self.fields).insert(key, (field, em));
                cache = Arc::clone(&self.fields);
            }
        }
    }

    /// Whether a letter's mask or field of `bytes` is kept for the next time it's drawn: until the page's letters
    /// have [`KEPT_BYTES`], past which each is made again where it's drawn.
    fn keeps(&mut self, bytes: usize) -> bool {
        self.kept = self.kept.saturating_add(bytes);
        self.kept <= KEPT_BYTES
    }

    /// Blends `c` through a glyph's distance field whose top-left corner is at `at`, a texel `k` pixels wide: the glyph,
    /// or the band `band` texels wide around its outline when that isn't 0.
    pub(crate) fn field(&mut self, field: &GlyphField, at: [f32; 2], k: f32, band: f32, c: [f32; 4]) {
        let (w, h) = (field.w as f32 * k, field.h as f32 * k);
        let Some(reg) = self.region([at[0], at[1], at[0] + w, at[1] + h]) else {
            return;
        };
        let xf = self.xf();
        let texels = 1.0 / k;
        let half = band / 2.0 / FIELD_RANGE;
        for y in reg.y0..reg.y1 {
            for x in reg.x0..reg.x1 {
                let [lx, ly] = local(&xf, x, y);
                let rgb = field.sample((lx - at[0]) * texels - 0.5, (ly - at[1]) * texels - 0.5);
                let scale = xf.scale_at(x, y) / texels;
                let a = match half > 0.0 {
                    true => band_coverage(rgb, scale, half),
                    false => field_coverage(rgb, scale),
                };
                if a > 0.0 {
                    self.put(x, y, c, a);
                }
            }
        }
    }
}
