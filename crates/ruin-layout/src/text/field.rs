//! Distance fields of glyphs, for text drawn big or scaled: one field of a glyph draws it sharp at any size.

use glyphux_gpu::glyphux::{
    Bitmap, ColoringStrategy, Contour, DEFAULT_ANGLE_THRESHOLD, Edge, FillRule, GeneratorConfig, Projection, Range,
    Segment, Shape, Transform, Vec2, edge_coloring, float_to_byte, generate_msdf,
};

mod hairline;

use crate::text::{FontId, GlyphSource, OutlineSegment};

/// How many texels of a field an em is.
pub const FIELD_EM: f32 = 64.0;

/// How far, in texels, the distances a field holds reach: half each way from the outline, past which a texel holds
/// the nearest end of the range.
pub const FIELD_RANGE: f32 = 8.0;

/// The most texels a side of a field [`sized_field`] makes has: 16 ems of letter and stroke at [`FIELD_EM`].
const MOST_TEXELS: f64 = 1024.0;

/// A glyph's multi-channel signed distance field: the median of a texel's red, green and blue is how far it is
/// from the outline, 0.5 on it and more inside, over [`FIELD_RANGE`] texels (so 0 and 1 are half of that out and
/// in). Its texels are [`FIELD_EM`] to an em, and it reaches past the outline by half the range and a texel.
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
        let (i, j) = (u.floor(), v.floor());
        let (fu, fv) = (u - i, v - j);
        let (i, j) = (i as i64, j as i64);
        let (w, h) = (i64::from(self.w), i64::from(self.h));
        let at = |x: i64, y: i64| {
            let o = (y.clamp(0, h - 1) * w + x.clamp(0, w - 1)) as usize * 4;
            let t = &self.rgba[o..o + 3];
            [t[0], t[1], t[2]].map(|c| f32::from(c) / 255.0)
        };
        let mix = |a: [f32; 3], b: [f32; 3], t: f32| [0, 1, 2].map(|c| a[c] * (1.0 - t) + b[c] * t);
        let top = mix(at(i, j), at(i + 1, j), fu);
        let bottom = mix(at(i, j + 1), at(i + 1, j + 1), fu);
        mix(top, bottom, fv)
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
    field_of(outline, skew, 0.0, f64::INFINITY).0
}

/// The field of the stroke `width_em` wide (in ems) centered on `outline` (as `-webkit-text-stroke` has it), skewed
/// like [`outline_field`]: how far a texel is inside the band within half the width of the outline the glyph's
/// contours make together, so it outlines neither the edges buried where they overlap nor anything twice. Its
/// corners are mitered: the outline's field keeps them sharp. Empty for a width that isn't positive.
pub fn stroke_field(outline: &[Vec<OutlineSegment>], skew: f32, width_em: f32) -> GlyphField {
    if !(width_em > 0.0 && width_em.is_finite()) {
        return GlyphField::default();
    }
    field_of(outline, skew, width_em, f64::INFINITY).0
}

/// [`outline_field`] with no stroke (`stroke_em` 0), else [`stroke_field`], and how many of its texels an em is:
/// [`FIELD_EM`]; twice that for a letter with hairlines, thinner than a texel, which come out pale and wide otherwise;
/// or fewer where the letter and its stroke are so many ems wide that the field would be too big.
#[doc(hidden)]
pub fn sized_field(outline: &[Vec<OutlineSegment>], skew: f32, stroke_em: f32) -> (GlyphField, f32) {
    if !stroke_em.is_finite() {
        return (GlyphField::default(), FIELD_EM);
    }
    field_of(outline, skew, stroke_em.max(0.0), MOST_TEXELS)
}

/// The widest stroke drawn from its letter's own field, in ems: two texels, whose edges are well within how far the
/// field's distances reach. One drawn from a field of its own as thin as this is paler, down to nothing: its texels
/// are too far apart to hold its middle.
const BAND: f32 = 2.0 / FIELD_EM;

/// How a stroke `stroke_em` wide is drawn from fields: the width of the stroke its field is made for ([`sized_field`]),
/// and how much around the letter's outline is taken of a field made for none ([`band_coverage`]), in ems. One of them
/// is 0, and both are where there's no stroke.
#[doc(hidden)]
pub fn stroke_from(stroke_em: f32) -> (f32, f32) {
    if stroke_em <= BAND {
        (0.0, stroke_em.max(0.0))
    } else {
        (stroke_em, 0.0)
    }
}

/// [`sized_field`], with at most `most` texels a side.
fn field_of(outline: &[Vec<OutlineSegment>], skew: f32, stroke: f32, most: f64) -> (GlyphField, f32) {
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
        return (GlyphField::default(), FIELD_EM);
    }
    shape.normalize();
    // Fonts overlap strokes (A's apex, M's notch); a field of overlapping
    // contours shows specks where they cross, so merge them first.
    if shape.resolve_overlaps(FillRule::NonZero) {
        shape.normalize();
    }
    shape.orient_contours(FillRule::NonZero);
    edge_coloring(&mut shape, ColoringStrategy::InkTrap, DEFAULT_ANGLE_THRESHOLD, 0);
    // Around the letter and its stroke: half the range and a texel each side, and what whole texels round up.
    let around = f64::from(FIELD_RANGE) + 4.0;
    let across = (bounds.right - bounds.left).max(bounds.top - bounds.bottom) + f64::from(stroke);
    let mut texels = f64::from(FIELD_EM);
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

/// Whether a run of glyphs `size` pixels to the em, drawn `scale` times as big by the transforms it's in and
/// blurred by `blur`, is drawn from distance fields rather than masks: big text, unblurred.
pub fn draws_from_fields(size: f32, scale: f32, blur: f32) -> bool {
    blur == 0.0 && size * scale >= FIELD_FROM
}

/// The size, in device pixels to the em, from which glyphs are drawn from their fields: smaller, a mask drawn at
/// the size is sharper, and as cheap.
pub const FIELD_FROM: f32 = 48.0;

/// The median of three numbers: what a field's texel says of the distance.
#[inline]
pub fn median(r: f32, g: f32, b: f32) -> f32 {
    r.min(g).max(r.max(g).min(b))
}

/// The coverage of a pixel whose sample of a field (red, green and blue, 0 to 1) is `rgb`, where a texel is
/// `px_per_texel` device pixels: as paint.wgsl's `field_coverage` works it out. The edge is softened over a pixel,
/// or over the field's whole range when that's less (a glyph drawn smaller than a pixel to eight texels): the ends
/// of the range then still cover nothing and everything, so the glyph's field doesn't show as a faint box.
#[inline]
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
