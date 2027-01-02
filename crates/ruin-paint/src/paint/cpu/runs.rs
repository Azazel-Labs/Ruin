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
        if !mask && self.xf().draws_from_fields(&self.text_fields, size, blur) {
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
            );
            if !self.shared && self.keeps(size_of_val(&*mask.cov)) {
                // Kept with the cache held only here, so it isn't copied.
                drop(cache);
                Arc::make_mut(&mut self.glyphs).insert(key, mask);
                cache = Arc::clone(&self.glyphs);
            }
        }
    }

    /// [`Raster::glyph_run`] for a run drawn from its glyphs' distance fields ([`TextFields::draw`]): each at its
    /// own place across, not snapped to pixels ([`field_at`]).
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
        let (stroke_em, band) = stroke_from(stroke_em, self.text_fields.em);
        let seen = match self.xf().persp {
            Some(_) => Seen::InPerspective,
            None => Seen::Flat,
        };
        for g in glyphs {
            let at = field_at(origin, g, size, seen);
            let key = (font, g.glyph, skew.to_bits(), stroke_em.to_bits());
            if let Some(letter) = cache.get(&key) {
                self.field(letter, at, size, band, c);
                continue;
            }
            let outline = engine.outline(font, g.glyph);
            let letter = LetterField::new(sized_field(&outline, skew, stroke_em, self.text_fields.em));
            self.field(&letter, at, size, band, c);
            if !self.shared && self.keeps(letter.bytes()) {
                drop(cache);
                Arc::make_mut(&mut self.fields).insert(key, letter);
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

    /// Blends `c` through the distance field of a letter at `at`, `size` pixels to the em: the letter, or the band `band`
    /// ems wide around its outline when that isn't 0.
    pub(crate) fn field(&mut self, letter: &LetterField, at: [f32; 2], size: f32, band: f32, c: [f32; 4]) {
        let field = &letter.field;
        if field.w == 0 {
            return;
        }
        let k = size / letter.em;
        let at = field_corner(at, field, k);
        let (w, h) = (field.w as f32 * k, field.h as f32 * k);
        let Some(reg) = self.region([at[0], at[1], at[0] + w, at[1] + h]) else {
            return;
        };
        let xf = self.xf();
        let texels = 1.0 / k;
        let half = band * letter.em / 2.0 / FIELD_RANGE;
        if !self.per_pixel {
            self.field_rows(letter, reg, &xf, at, (texels, half), c);
            return;
        }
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

    /// [`Raster::field`] a row at a time, as a mask is drawn: in a transform that keeps rows level, each column's place in
    /// the field is worked out once.
    fn field_rows(
        &mut self,
        letter: &LetterField,
        reg: Region,
        xf: &Xf,
        corner: [f32; 2],
        (texels, half): (f32, f32),
        c: [f32; 4],
    ) {
        let mut row = std::mem::take(&mut self.row);
        let mut columns = std::mem::take(&mut self.columns);
        let field = &letter.field;
        let depths = &letter.depths;
        let level = xf.persp.is_none() && xf.inv[1] == 0.0 && xf.inv[2] == 0.0;
        columns.clear();
        if level {
            columns.extend((reg.x0..reg.x1).map(|x| field.column((local(xf, x, 0)[0] - corner[0]) * texels - 0.5)));
        }
        for y in reg.y0..reg.y1 {
            row.clear();
            if level {
                let scale = xf.scale / texels;
                let rows = field.rows_at((local(xf, 0, y)[1] - corner[1]) * texels - 0.5);
                match half > 0.0 {
                    true => row.extend(columns.iter().map(|x| band_coverage(rows.sample(x), scale, half))),
                    false => rows.coverage(&columns, depths, scale, &mut row),
                }
            } else {
                row.extend((reg.x0..reg.x1).map(|x| {
                    let [lx, ly] = local(xf, x, y);
                    let (u, v) = ((lx - corner[0]) * texels - 0.5, (ly - corner[1]) * texels - 0.5);
                    let scale = xf.scale_at(x, y) / texels;
                    match half > 0.0 {
                        true => band_coverage(field.sample(u, v), scale, half),
                        false => field.coverage(u, v, depths, scale),
                    }
                }));
            }
            let whole = self.inside(y, reg);
            self.put_mask_row(y, reg.x0, &row, c, whole);
        }
        (self.row, self.columns) = (row, columns);
    }
}
