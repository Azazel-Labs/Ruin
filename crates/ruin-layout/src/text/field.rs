//! Distance fields of glyphs, for text drawn big or scaled: one field of a glyph draws it sharp at any size.

use glyphux_gpu::glyphux::{
    Bitmap, ColoringStrategy, Contour, DEFAULT_ANGLE_THRESHOLD, Edge, FillRule, GeneratorConfig, Overlaps, Projection,
    Range, Segment, Shape, Transform, Vec2, edge_coloring, float_to_byte, generate_msdf,
};

mod hairline;

use crate::text::{FontId, GlyphSource, OutlineSegment};
use warpforge::wide as by_level;

/// How many texels of a field an em is, unless a page's [`TextFields`] say otherwise.
pub const FIELD_EM: f32 = 64.0;

/// How far, in texels, the distances a field holds reach: half each way from the outline, past which a texel holds
/// the nearest end of the range.
pub const FIELD_RANGE: f32 = 8.0;

/// Which text is drawn from its letters' distance fields rather than from masks, and how fine the fields are. A mask is
/// a letter's picture at one size, exact there; a field is one for every size and place, also turned and zoomed, which
/// takes more memory and longer to make.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextFields {
    /// The size from which text is drawn from fields, in device pixels to the em: [`FIELD_FROM`] by default. 0 draws all
    /// text from them, and [`f32::INFINITY`] none but text in perspective, which is always drawn from them. Blurred text
    /// (a shadow) never is.
    pub from: f32,
    /// The size from which text that's scaled or turned is, by a transform or by a transition of one while it runs, as big
    /// as that makes it: [`ZOOMED_FIELD_FROM`] by default.
    pub zoomed_from: f32,
    /// How many texels of a field an em is, [`FIELD_EM`] by default, from 16 to 256. More keep the strokes of a very light
    /// font as thin as they are when it's drawn big, and take memory by the square. A letter with strokes thinner
    /// than a texel gets twice as many.
    pub em: f32,
}

impl Default for TextFields {
    fn default() -> TextFields {
        TextFields {
            from: FIELD_FROM,
            zoomed_from: ZOOMED_FIELD_FROM,
            em: FIELD_EM,
        }
    }
}

impl TextFields {
    /// Whether text can be drawn so: from a size that's 0 or more, and from fields of a size there is.
    pub fn is_valid(&self) -> bool {
        self.from >= 0.0 && self.zoomed_from >= 0.0 && (16.0..=256.0).contains(&self.em)
    }

    /// Whether a run of glyphs `size` pixels to the em, blurred by `blur` and seen as `shown` through the transforms it's in,
    /// is drawn from distance fields rather than masks: big text, unblurred.
    #[inline]
    pub fn draw(&self, size: f32, shown: Shown, blur: f32) -> bool {
        blur == 0.0
            && match shown {
                Shown::Still => size >= self.from,
                Shown::Zoomed(scale) => size * scale >= self.zoomed_from,
            }
    }
}

/// How the transforms text is in show it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shown {
    /// As it was laid out, or moved: a mask's texels are pixels.
    Still,
    /// Scaled, turned or slanted, now or by a transition that's running, and this many times as big at most: a mask would be
    /// stretched, and look blurred.
    Zoomed(f32),
}

/// The most texels a side of a field [`sized_field`] makes has: 16 ems of letter and stroke at [`FIELD_EM`].
const MOST_TEXELS: f64 = 1024.0;

/// A glyph's multi-channel signed distance field: the median of a texel's red, green and blue is how far it is
/// from the outline, 0.5 on it and more inside, over [`FIELD_RANGE`] texels (so 0 and 1 are half of that out and
/// in). Its texels are [`FIELD_EM`] to an em, or as many as [`TextFields::em`] says, and it reaches past the outline by half the range and a texel.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GlyphField {
    /// Its top-left corner, in texels from the glyph's origin on its baseline (x right, y down).
    pub x: i32,
    pub y: i32,
    /// Its size in texels: 0 by 0 for a glyph without an outline.
    pub w: u32,
    pub h: u32,
    /// Its texels as RGBA8, rows top to bottom; alpha is 255.
    pub rgba: Vec<u8>,
}

impl GlyphField {
    /// Its red, green and blue (0 to 1) at texel coordinates (`u`, `v`), where texel (i, j)'s center is at (i, j):
    /// bilinear, clamped to its edge texels, as paint.wgsl samples it.
    pub fn sample(&self, u: f32, v: f32) -> [f32; 3] {
        self.rows_at(v).sample(&self.column(u))
    }

    /// The two columns of texels `u` is between, for [`FieldRows::sample`].
    #[doc(hidden)]
    pub fn column(&self, u: f32) -> FieldColumn {
        let i = floor(u);
        let (at, w) = (i as i64, i64::from(self.w));
        FieldColumn {
            at: [at, at + 1].map(|x| x.clamp(0, w - 1) as usize),
            past: u - i,
        }
    }

    /// The two rows of texels `v` is between.
    #[doc(hidden)]
    pub fn rows_at(&self, v: f32) -> FieldRows<'_> {
        let j = floor(v);
        let (at, w, h) = (j as i64, self.w as usize, i64::from(self.h));
        let texels = self.rgba.as_chunks::<4>().0;
        FieldRows {
            at: at.clamp(0, h - 1) as usize * w,
            rows: [at, at + 1].map(|y| {
                let o = y.clamp(0, h - 1) as usize * w;
                &texels[o..o + w]
            }),
            past: v - j,
        }
    }

    /// The [`field_coverage`] of a sample at (`u`, `v`), which only one near the outline needs: `depths` are
    /// [`GlyphField::depths`]'.
    #[doc(hidden)]
    pub fn coverage(&self, u: f32, v: f32, depths: &[i8], px_per_texel: f32) -> f32 {
        let (rows, column) = (self.rows_at(v), self.column(u));
        match (depths[rows.at + column.at[0]], whole_from(px_per_texel)) {
            (d, whole) if d > whole => 1.0,
            (d, whole) if d < -whole => 0.0,
            _ => field_coverage(rows.sample(&column), px_per_texel),
        }
    }

    /// For each texel, how far from the outline every sample between it and the next ones right and down is at least, in
    /// 255ths of [`FIELD_RANGE`]: more than 0 inside, less than 0 outside, and 0 where the outline may be. Most of a
    /// letter's box is so far from its outline that a pixel there needs no sample ([`FieldRows::coverage`]).
    #[doc(hidden)]
    pub fn depths(&self) -> Vec<i8> {
        let (w, h) = (self.w as usize, self.h as usize);
        let texels = self.rgba.as_chunks::<4>().0;
        let mut depths = Vec::with_capacity(w * h);
        for y in 0..h {
            let below = (y + 1).min(h - 1);
            for x in 0..w {
                let right = (x + 1).min(w - 1);
                let four = [(x, y), (right, y), (x, below), (right, below)].map(|(x, y)| texels[y * w + x]);
                // The median of what's between them is between the medians of the least and the most of each channel.
                let of = |pick: fn(u8, u8) -> u8| {
                    let [r, g, b] = [0, 1, 2].map(|c| four.iter().map(|t| t[c]).reduce(pick).unwrap_or(0));
                    2 * i16::from(r.max(g).min(b).max(r.min(g))) - 255
                };
                let depth = of(u8::min).max(0) + of(u8::max).min(0);
                depths.push((depth / 2) as i8);
            }
        }
        depths
    }
}

/// Two columns of a field's texels a sample is between, and how far past the first it is.
#[doc(hidden)]
#[derive(Clone, Copy, Debug)]
pub struct FieldColumn {
    at: [usize; 2],
    past: f32,
}

/// Two rows of a field's texels samples are between, and how far past the first they are.
#[doc(hidden)]
#[derive(Clone, Copy, Debug)]
pub struct FieldRows<'a> {
    /// The first one's first texel, among all of the field's.
    at: usize,
    rows: [&'a [[u8; 4]]; 2],
    past: f32,
}

impl FieldRows<'_> {
    /// [`GlyphField::sample`] in `column`.
    #[inline(always)]
    pub fn sample(&self, column: &FieldColumn) -> [f32; 3] {
        let ([top, bottom], [left, right]) = (self.rows, column.at);
        let (a, b, c, d) = (top[left], top[right], bottom[left], bottom[right]);
        let (u, v) = (column.past, self.past);
        let mut rgb = [0.0; 3];
        // A loop over the channels, which the compiler does side by side.
        for k in 0..3 {
            let top = f32::from(a[k]) * (1.0 - u) + f32::from(b[k]) * u;
            let bottom = f32::from(c[k]) * (1.0 - u) + f32::from(d[k]) * u;
            rgb[k] = (top * (1.0 - v) + bottom * v) / 255.0;
        }
        rgb
    }

    /// How much of a row of pixels, whose centers are in `columns`, a letter covers, added to `row`: the
    /// [`field_coverage`] of each one's sample, which only those near its outline need. `depths` are the field's
    /// ([`GlyphField::depths`]).
    pub fn coverage(&self, columns: &[FieldColumn], depths: &[i8], px_per_texel: f32, row: &mut Vec<f32>) {
        field_row(self, columns, depths, px_per_texel, row);
    }

    /// [`FieldRows::coverage`], for each level of processor.
    #[inline(always)]
    fn covered(&self, columns: &[FieldColumn], depths: &[i8], px_per_texel: f32, row: &mut Vec<f32>) {
        let whole = whole_from(px_per_texel);
        let depths = &depths[self.at..];
        row.extend(columns.iter().map(|x| match depths[x.at[0]] {
            d if d > whole => 1.0,
            d if d < -whole => 0.0,
            _ => field_coverage(self.sample(x), px_per_texel),
        }));
    }
}

by_level! {
/// [`FieldRows::coverage`].
fn field_row(rows: &FieldRows<'_>, columns: &[FieldColumn], depths: &[i8], px_per_texel: f32, row: &mut Vec<f32>) {
    rows.covered(columns, depths, px_per_texel, row);
}
}

/// How deep in or out of a letter ([`GlyphField::depths`]) a pixel is all inside or all outside: half of one, and a little
/// for rounding.
fn whole_from(px_per_texel: f32) -> i8 {
    let whole = 127.5 / (FIELD_RANGE * px_per_texel).max(1.0) + 1.0;
    if whole < 127.0 { whole.ceil() as i8 } else { i8::MAX }
}

/// `x.floor()`, by a conversion where `x` has a fraction: `floor` is a call into libm where the CPU isn't known to have a
/// rounding instruction.
#[inline]
fn floor(x: f32) -> f32 {
    if x.abs() < 8_388_608.0 {
        let t = x as i32 as f32;
        if t > x { t - 1.0 } else { t }
    } else {
        x.floor()
    }
}

/// The distance field of `font`'s glyph `glyph`, sheared by `skew` as [`glyph masks`](crate) are (x moves by
/// `skew` times the height above the baseline).
pub fn glyph_field(engine: &mut dyn GlyphSource, font: FontId, glyph: u32, skew: f32) -> GlyphField {
    outline_field(&engine.outline(font, glyph), skew)
}

/// A distance field of an outline in em units, with the same orientation and padding as [`glyph_field`].
/// Hosts can use this for derived glyph outlines while retaining the normal field sampling contract.
pub fn outline_field(outline: &[Vec<OutlineSegment>], skew: f32) -> GlyphField {
    field_of(outline, skew, 0.0, f64::INFINITY, FIELD_EM).0
}

/// The field of the stroke `width_em` wide (in ems) centered on `outline` (as `-webkit-text-stroke` has it), skewed
/// like [`outline_field`]: how far a texel is inside the band within half the width of the outline the glyph's
/// contours make together, so it outlines neither the edges buried where they overlap nor anything twice. Its
/// corners are mitered: the outline's field keeps them sharp. Empty for a width that isn't positive.
pub fn stroke_field(outline: &[Vec<OutlineSegment>], skew: f32, width_em: f32) -> GlyphField {
    if !(width_em > 0.0 && width_em.is_finite()) {
        return GlyphField::default();
    }
    field_of(outline, skew, width_em, f64::INFINITY, FIELD_EM).0
}

/// [`outline_field`] with no stroke (`stroke_em` 0), else [`stroke_field`], and how many of its texels an em is:
/// `em`; twice that for a letter with hairlines, thinner than a texel, which come out pale and wide otherwise;
/// or fewer where the letter and its stroke are so many ems wide that the field would be too big.
#[doc(hidden)]
pub fn sized_field(outline: &[Vec<OutlineSegment>], skew: f32, stroke_em: f32, em: f32) -> (GlyphField, f32) {
    if !stroke_em.is_finite() {
        return (GlyphField::default(), em);
    }
    field_of(outline, skew, stroke_em.max(0.0), MOST_TEXELS, em)
}

/// About how many texels [`sized_field`]'s field of a letter has, without making it: that many or a few more, or a quarter
/// of them for a letter with hairlines.
#[doc(hidden)]
pub fn field_texels(outline: &[Vec<OutlineSegment>], skew: f32, stroke_em: f32, em: f32) -> f32 {
    let (mut least, mut most) = ([f32::INFINITY; 2], [f32::NEG_INFINITY; 2]);
    let points = outline.iter().flatten().flat_map(|s| match s {
        OutlineSegment::Line(p) => p.as_slice(),
        OutlineSegment::Quad(p) => p.as_slice(),
        OutlineSegment::Cubic(p) => p.as_slice(),
    });
    for &[x, y] in points {
        for (k, v) in [x + skew * y, y].into_iter().enumerate() {
            (least[k], most[k]) = (least[k].min(v), most[k].max(v));
        }
    }
    let size = [0, 1].map(|k| most[k] - least[k] + stroke_em.max(0.0));
    if !size.iter().all(|s| s.is_finite()) {
        return 0.0;
    }
    let around = FIELD_RANGE + 4.0;
    let texels = em.min((MOST_TEXELS as f32 - around) / size[0].max(size[1]));
    size.iter().map(|s| s * texels + around).product()
}

/// The widest stroke drawn from its letter's own field, in texels: two, whose edges are well within how far the
/// field's distances reach. One drawn from a field of its own as thin as this is paler, down to nothing: its texels
/// are too far apart to hold its middle.
const BAND: f32 = 2.0;

/// How a stroke `stroke_em` wide is drawn from fields of `em` texels to an em: the width of the stroke its field is made for ([`sized_field`]),
/// and how much around the letter's outline is taken of a field made for none ([`band_coverage`]), in ems. One of them
/// is 0, and both are where there's no stroke.
#[doc(hidden)]
pub fn stroke_from(stroke_em: f32, em: f32) -> (f32, f32) {
    if stroke_em <= BAND / em {
        (0.0, stroke_em.max(0.0))
    } else {
        (stroke_em, 0.0)
    }
}

/// [`sized_field`], with at most `most` texels a side.
fn field_of(outline: &[Vec<OutlineSegment>], skew: f32, stroke: f32, most: f64, em: f32) -> (GlyphField, f32) {
    let skew = f64::from(skew);
    let p = |q: [f32; 2]| {
        let (x, y) = (f64::from(q[0]), f64::from(q[1]));
        Vec2::new(x + skew * y, y)
    };
    let mut shape = Shape::new();
    for contour in outline.iter() {
        let mut c = Contour::new();
        for seg in contour {
            c.add_edge(match *seg {
                OutlineSegment::Line([a, b]) => Edge::line(p(a), p(b)),
                OutlineSegment::Quad([a, b, d]) => Edge::quadratic(p(a), p(b), p(d)),
                OutlineSegment::Cubic([a, b, d, e]) => Edge::cubic(p(a), p(b), p(d), p(e)),
            });
        }
        if !c.edges.is_empty() {
            shape.add_contour(c);
        }
    }
    let bounds = shape.bounds();
    if shape.contours.is_empty() || bounds.is_empty() {
        return (GlyphField::default(), em);
    }
    shape.normalize();
    // Fonts overlap strokes (A's apex, M's notch); a field of overlapping
    // contours shows specks where they cross, so merge them first.
    let overlaps = shape.merge_overlaps(FillRule::NonZero);
    if overlaps == Overlaps::Merged {
        shape.normalize();
    }
    if overlaps.remain() {
        shape.orient_contours(FillRule::NonZero);
    }
    edge_coloring(&mut shape, ColoringStrategy::InkTrap, DEFAULT_ANGLE_THRESHOLD, 0);
    // Around the letter and its stroke: half the range and a texel each side, and what whole texels round up.
    let around = f64::from(FIELD_RANGE) + 4.0;
    let across = (bounds.right - bounds.left).max(bounds.top - bounds.bottom) + f64::from(stroke);
    let mut texels = f64::from(em);
    if most.is_finite() && stroke == 0.0 && hairline::has(&shape, texels) {
        texels *= 2.0;
    }
    // As the caller has it, in single precision.
    let texels = texels.min((most - around) / across) as f32;
    let em = f64::from(texels);
    // Half the stroke in texels; the field reaches past the stroke's edge as a glyph's reaches past its outline.
    let half = f64::from(stroke) * em / 2.0;
    let pad = half + f64::from(FIELD_RANGE) / 2.0 + 1.0;
    let left = (bounds.left * em - pad).floor();
    let right = (bounds.right * em + pad).ceil();
    let bottom = (bounds.bottom * em - pad).floor();
    let top = (bounds.top * em + pad).ceil();
    let (w, h) = ((right - left) as u32, (top - bottom) as u32);
    // Texel (x, y), y up from the bottom row, is at (shape + translate) * em.
    let projection = Projection::uniform(em, Vec2::new(-left / em, -bottom / em));
    // A stroke's band is measured from the outline out to where the field ends: its distances reach that far.
    let reach = if stroke > 0.0 {
        2.0 * pad
    } else {
        f64::from(FIELD_RANGE)
    };
    let transform = Transform::new(projection, Range::symmetric(reach / em));
    let mut msdf = Bitmap::<3>::new(w, h);
    let config = GeneratorConfig {
        sign_correction: Some(FillRule::NonZero),
        ..GeneratorConfig::default()
    }
    // It takes a letter of many contours, as most Chinese ones are, twice as long.
    .with_overlap_support(overlaps.remain())
    .with_threads(1);
    generate_msdf(&mut msdf, &shape, &transform, &config);
    let mut rgba = Vec::with_capacity(w as usize * h as usize * 4);
    for t in msdf.data().as_chunks::<3>().0 {
        if stroke > 0.0 {
            // Texels from the outline, inside or out, then from the band's edge: the same in every channel.
            let d = (f64::from(median(t[0], t[1], t[2])) - 0.5) * reach;
            let v = float_to_byte(((half - d.abs()) / f64::from(FIELD_RANGE) + 0.5) as f32);
            rgba.extend_from_slice(&[v, v, v, 255]);
        } else {
            rgba.extend_from_slice(&[float_to_byte(t[0]), float_to_byte(t[1]), float_to_byte(t[2]), 255]);
        }
    }
    let field = GlyphField {
        x: left as i32,
        y: -(top as i32),
        w,
        h,
        rgba,
    };
    (field, texels)
}

/// The outline of the region `outline`'s contours fill (nonzero), where they overlap: a variable font keeps a
/// glyph's strokes as contours of their own (an R's bowl, stem and leg), or one contour that crosses itself (a
/// P's bowl over its stem), whose edges run inside it. A stroke
/// along every contour outlines those buried edges too; along this one it outlines only the glyph. `None` when
/// the contours don't overlap, or don't link up into a cleaner outline.
pub fn merged_outline(outline: &[Vec<OutlineSegment>]) -> Option<Vec<Vec<OutlineSegment>>> {
    let p = |q: [f32; 2]| Vec2::new(f64::from(q[0]), f64::from(q[1]));
    let mut shape = Shape::new();
    for contour in outline {
        let mut c = Contour::new();
        for seg in contour {
            c.add_edge(match *seg {
                OutlineSegment::Line([a, b]) => Edge::line(p(a), p(b)),
                OutlineSegment::Quad([a, b, d]) => Edge::quadratic(p(a), p(b), p(d)),
                OutlineSegment::Cubic([a, b, d, e]) => Edge::cubic(p(a), p(b), p(d), p(e)),
            });
        }
        if !c.edges.is_empty() {
            shape.add_contour(c);
        }
    }
    if !shape.resolve_overlaps(FillRule::NonZero) {
        return None;
    }
    let q = |v: Vec2| [v.x as f32, v.y as f32];
    let merged = shape
        .contours
        .iter()
        .map(|c| {
            c.edges
                .iter()
                .map(|e| match e.segment {
                    Segment::Linear([a, b]) => OutlineSegment::Line([q(a), q(b)]),
                    Segment::Quadratic([a, b, d]) => OutlineSegment::Quad([q(a), q(b), q(d)]),
                    Segment::Cubic([a, b, d, e]) => OutlineSegment::Cubic([q(a), q(b), q(d), q(e)]),
                })
                .collect()
        })
        .filter(|c: &Vec<OutlineSegment>| !c.is_empty())
        .collect();
    Some(merged)
}

/// [`TextFields::draw`] of the fields text is drawn from by default.
pub fn draws_from_fields(size: f32, scale: f32, blur: f32) -> bool {
    let shown = if scale == 1.0 {
        Shown::Still
    } else {
        Shown::Zoomed(scale)
    };
    TextFields::default().draw(size, shown, blur)
}

/// The size, in device pixels to the em, from which text that isn't scaled or turned is drawn from fields, unless a page's
/// [`TextFields`] say otherwise. It would look the same from 20 pixels up, but a field takes hundreds of times as long to
/// make as a mask, which a page of text would take to open.
pub const FIELD_FROM: f32 = 48.0;

/// [`FIELD_FROM`] for text that's scaled or turned, whose masks would be stretched. From here up a field is as near to the
/// letter's exact outline as a mask that isn't; smaller, the strokes of very light fonts get heavier in one.
pub const ZOOMED_FIELD_FROM: f32 = 20.0;

/// The median of three numbers: what a field's texel says of the distance.
#[inline(always)]
pub fn median(r: f32, g: f32, b: f32) -> f32 {
    r.min(g).max(r.max(g).min(b))
}

/// The coverage of a pixel whose sample of a field (red, green and blue, 0 to 1) is `rgb`, where a texel is
/// `px_per_texel` device pixels: as paint.wgsl's `field_coverage` works it out. The edge is softened over a pixel,
/// or over the field's whole range when that's less (a glyph drawn smaller than a pixel to eight texels): the ends
/// of the range then still cover nothing and everything, so the glyph's field doesn't show as a faint box.
#[inline(always)]
pub fn field_coverage(rgb: [f32; 3], px_per_texel: f32) -> f32 {
    let d = median(rgb[0], rgb[1], rgb[2]) - 0.5;
    (d * (FIELD_RANGE * px_per_texel).max(1.0) + 0.5).clamp(0.0, 1.0)
}

/// [`field_coverage`] of a band around the glyph's outline, `half` of its width in parts of [`FIELD_RANGE`]: what's
/// within its outer edge less what's within its inner one, so a band thinner than a pixel covers as much of it. Past
/// the field's reach it's nothing, also where a glyph is drawn tiny.
#[doc(hidden)]
#[inline]
pub fn band_coverage(rgb: [f32; 3], px_per_texel: f32, half: f32) -> f32 {
    let d = median(rgb[0], rgb[1], rgb[2]) - 0.5;
    let within = |d: f32| (d * (FIELD_RANGE * px_per_texel).max(1.0) + 0.5).clamp(0.0, 1.0);
    (within(d + half) - within(d - half) - within(half - 0.5)).max(0.0)
}
