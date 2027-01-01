//! Masks: glyphs, clip paths and paths rasterized into coverage, and drawn through it.

use super::*;

/// Fills a glyph outline at `size` pixels per em, sheared by `skew`, shifted right by `sub` quarter pixels; for a
/// color glyph, the coverage of its colors. Cut off past [`MAX_PATH_MASK`] pixels, as a path's mask is.
pub fn glyph_mask(engine: &mut dyn GlyphSource, font: FontId, glyph: u32, size: f32, skew: f32, sub: u8) -> GlyphMask {
    glyph_mask_with(engine, font, glyph, size, skew, sub, &mut MaskScratch::default())
}

/// [`glyph_mask`] with room for its lines and coverage kept in `scratch`: hand the mask back with
/// [`MaskScratch::reuse`] once it's been used.
#[doc(hidden)]
pub fn glyph_mask_with(
    engine: &mut dyn GlyphSource,
    font: FontId,
    glyph: u32,
    size: f32,
    skew: f32,
    sub: u8,
    scratch: &mut MaskScratch,
) -> GlyphMask {
    if let Some(mask) = emoji::emoji_mask(engine, font, glyph, size, skew, sub) {
        return mask;
    }
    outline_mask(&engine.outline(font, glyph), size, skew, sub, &mut scratch.letter)
}

/// The most texels of a letter's mask kept for the next one's: 128 KB, a letter of about 180 pixels.
const MOST_KEPT: usize = 32 << 10;

/// The room [`outline_mask`] draws a letter in, whatever it holds.
#[doc(hidden)]
#[derive(Debug, Default)]
pub struct LetterRoom {
    /// The outline's straight lines, each from one end to the other.
    lines: Vec<([f32; 2], [f32; 2])>,
    /// Room for the next mask's coverage, which leaves with the mask.
    cov: Vec<f32>,
}

/// A malformed outline can put a control point far enough away to overflow even before we check the
/// mask's bounds. Limit each curve to 256 lines, well past what a curve the size of a mask takes.
#[inline]
fn curve_lines(dev: f32, factor: f32) -> usize {
    if dev < 0.333 {
        1
    } else {
        1 + ((factor * dev).sqrt().sqrt() as usize).min(255)
    }
}

/// [`glyph_mask`] of a glyph that's its `outline` alone, on any thread.
#[doc(hidden)]
pub fn outline_mask(
    outline: &[Vec<OutlineSegment>],
    size: f32,
    skew: f32,
    sub: u8,
    room: &mut LetterRoom,
) -> GlyphMask {
    let LetterRoom { lines, cov } = room;
    let sub = f32::from(sub) / 4.0;
    let tf = |p: [f32; 2]| [p[0] * size + skew * p[1] * size + sub, -p[1] * size];
    // A curve is about three lines at the sizes text is.
    lines.clear();
    lines.reserve(3 * outline.iter().map(Vec::len).sum::<usize>());
    for contour in outline.iter() {
        for seg in contour {
            match *seg {
                OutlineSegment::Line([a, b]) => lines.push((tf(a), tf(b))),
                OutlineSegment::Quad([a, b, c]) => {
                    let (a, b, c) = (tf(a), tf(b), tf(c));
                    let dev = (a[0] - 2.0 * b[0] + c[0]).hypot(a[1] - 2.0 * b[1] + c[1]);
                    let n = curve_lines(dev, 3.0);
                    let mut prev = a;
                    for i in 1..=n {
                        let t = i as f32 / n as f32;
                        let u = 1.0 - t;
                        let p = [
                            u * u * a[0] + 2.0 * u * t * b[0] + t * t * c[0],
                            u * u * a[1] + 2.0 * u * t * b[1] + t * t * c[1],
                        ];
                        lines.push((prev, p));
                        prev = p;
                    }
                }
                OutlineSegment::Cubic([a, b, c, d]) => {
                    let (a, b, c, d) = (tf(a), tf(b), tf(c), tf(d));
                    let dev1 = (a[0] - 2.0 * b[0] + c[0]).hypot(a[1] - 2.0 * b[1] + c[1]);
                    let dev2 = (b[0] - 2.0 * c[0] + d[0]).hypot(b[1] - 2.0 * c[1] + d[1]);
                    let dev = dev1.max(dev2);
                    let n = curve_lines(dev, 6.0);
                    let mut prev = a;
                    for i in 1..=n {
                        let t = i as f32 / n as f32;
                        let u = 1.0 - t;
                        let (k0, k1, k2, k3) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
                        let p = [
                            k0 * a[0] + k1 * b[0] + k2 * c[0] + k3 * d[0],
                            k0 * a[1] + k1 * b[1] + k2 * c[1] + k3 * d[1],
                        ];
                        lines.push((prev, p));
                        prev = p;
                    }
                }
            }
        }
    }
    let (mut x0, mut y0, mut x1, mut y1) = (f32::INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY);
    // Compared rather than `min` and `max`, which do more to pass a NaN over, as this does.
    for (a, b) in lines.iter() {
        for p in [a, b] {
            x0 = if p[0] < x0 { p[0] } else { x0 };
            y0 = if p[1] < y0 { p[1] } else { y0 };
            x1 = if p[0] > x1 { p[0] } else { x1 };
            y1 = if p[1] > y1 { p[1] } else { y1 };
        }
    }
    let Some([mx, my]) = corner(x0, y0) else {
        return GlyphMask::default();
    };
    let (w, h) = (side(mx, x1, 2), side(my, y1, 1));
    // One cut off has two spare columns, so what's past the right still ends each row's sum within the row.
    let aw = w + if w == MAX_PATH_MASK { 2 } else { 0 };
    let right = w as f32;
    let mut acc = std::mem::take(cov);
    acc.clear();
    acc.resize(aw * h + 2, 0.0);
    for (a, b) in lines.iter() {
        let a = [(a[0] - mx as f32).min(right), a[1] - my as f32];
        let b = [(b[0] - mx as f32).min(right), b[1] - my as f32];
        accumulate_line(&mut acc, aw, h, a, b);
    }
    // Summed up where it is: each texel is read before the ones written so far reach it.
    acc.truncate(aw * h);
    let mut sum = 0.0;
    let mut covered = |d: f32| {
        sum += d;
        sum.abs().min(1.0)
    };
    if aw == w {
        acc.iter_mut().for_each(|d| *d = covered(*d));
    } else {
        for y in 0..h {
            for x in 0..aw {
                let c = covered(acc[y * aw + x]);
                if x < w {
                    acc[y * w + x] = c;
                }
            }
        }
        acc.truncate(w * h);
    }
    GlyphMask {
        x: mx,
        y: my,
        w,
        h,
        cov: acc,
    }
}

/// The top-left pixel of the mask of what reaches from `x0` and `y0`, a pixel out; none for one further from its origin
/// than floats tell pixels apart, which no screen shows: a broken font can put a letter there.
fn corner(x0: f32, y0: f32) -> Option<[i32; 2]> {
    let near = |v: f32| v.abs() < 16_777_216.0;
    (near(x0) && near(y0)).then(|| [x0, y0].map(|v| v.floor() as i32 - 1))
}

/// How many pixels a mask has from `from` to `to` and `more`: [`MAX_PATH_MASK`] at most.
fn side(from: i32, to: f32, more: i32) -> usize {
    let n = (to.ceil() as i32).saturating_sub(from).saturating_add(more);
    (n.max(0) as usize).min(MAX_PATH_MASK)
}

/// `x.floor()`, by a conversion where `x` has a fraction: `floor` is a call into libm where the CPU isn't known to have
/// a rounding instruction, and a glyph asks for every row of every line.
#[inline]
fn floor(x: f32) -> f32 {
    if x.abs() < 8_388_608.0 {
        let t = x as i32 as f32;
        if t > x { t - 1.0 } else { t }
    } else {
        x.floor()
    }
}

/// `x.ceil()`, as [`floor`] is.
#[inline]
fn ceil(x: f32) -> f32 {
    if x.abs() < 8_388_608.0 {
        let t = x as i32 as f32;
        if t < x { t + 1.0 } else { t }
    } else {
        x.ceil()
    }
}

/// Adds a line's signed area to the accumulation buffer (Raph Levien's font-rs method).
pub(crate) fn accumulate_line(acc: &mut [f32], w: usize, h: usize, p0: [f32; 2], p1: [f32; 2]) {
    if (p0[1] - p1[1]).abs() <= f32::EPSILON {
        return;
    }
    let (dir, p0, p1) = if p0[1] < p1[1] { (1.0, p0, p1) } else { (-1.0, p1, p0) };
    let dxdy = (p1[0] - p0[0]) / (p1[1] - p0[1]);
    let mut x = p0[0];
    let y0 = p0[1].max(0.0) as usize;
    if p0[1] < 0.0 {
        x -= p0[1] * dxdy;
    }
    let y_end = (p1[1].ceil() as usize).min(h);
    for y in y0..y_end {
        let ls = y * w;
        let dy = ((y + 1) as f32).min(p1[1]) - (y as f32).max(p0[1]);
        let xnext = x + dxdy * dy;
        let d = dy * dir;
        let (xa, xb) = if x < xnext { (x, xnext) } else { (xnext, x) };
        let (xa_floor, xb_ceil) = (floor(xa), ceil(xb));
        let (xa_i, xb_i) = (xa_floor as i64, xb_ceil as i64);
        let last = acc.len() as i64 - 1;
        let at = |i: i64| (ls as i64 + i).clamp(0, last) as usize;
        if xb_i <= xa_i + 1 {
            let xmf = 0.5 * (x + xnext) - xa_floor;
            // Within one pixel, as most of a letter's lines are in a row.
            if let Some([a, b]) = usize::try_from(ls as i64 + xa_i)
                .ok()
                .and_then(|i| acc.get_mut(i..)?.first_chunk_mut::<2>())
            {
                *a += d - d * xmf;
                *b += d * xmf;
            } else {
                acc[at(xa_i)] += d - d * xmf;
                acc[at(xa_i + 1)] += d * xmf;
            }
        } else {
            let s = (xb - xa).recip();
            let xa_f = xa - xa_floor;
            let a0 = 0.5 * s * (1.0 - xa_f) * (1.0 - xa_f);
            let xb_f = xb - xb_ceil + 1.0;
            let am = 0.5 * s * xb_f * xb_f;
            acc[at(xa_i)] += d * a0;
            if xb_i == xa_i + 2 {
                acc[at(xa_i + 1)] += d * (1.0 - a0 - am);
            } else {
                let a1 = s * (1.5 - xa_f);
                acc[at(xa_i + 1)] += d * (a1 - a0);
                for xi in xa_i + 2..xb_i - 1 {
                    acc[at(xi)] += d * s;
                }
                let a2 = a1 + (xb_i - xa_i - 3) as f32 * s;
                acc[at(xb_i - 1)] += d * (1.0 - a2 - am);
            }
            acc[at(xb_i)] += d * am;
        }
        x = xnext;
    }
}

/// The largest mask a path is drawn into, on each side: what fits in a renderer's glyph atlas. Past it, the
/// path is cut off at the right and bottom.
pub const MAX_PATH_MASK: usize = 2048;

/// The longest a clip's mask may be, and the most texels it may have, 64 MB of them: its parts can be any distance
/// apart. One covered from its edges ([`super::exact_clip`]) has no such end.
const MAX_CLIP_MASK: usize = 4 * MAX_PATH_MASK;
const MAX_CLIP_TEXELS: usize = 4096 * 4096;

/// The first pixel from `from` to `to` that a mask at most `most` long has, and how many: past that, those nearest
/// the origin, which what's clipped is drawn around.
fn near_origin(from: i32, to: i32, most: usize) -> (i32, usize) {
    let n = i64::from(to) - i64::from(from);
    if n <= most as i64 {
        return (from, n.max(0) as usize);
    }
    let start = (-(most as i64) / 2).clamp(i64::from(from), i64::from(to) - most as i64);
    (start as i32, most)
}

/// Where a path drawn through `t` is drawn: `t` with its translation cut to a quarter pixel (0 to 3 on each
/// axis), and the whole-pixel origin the mask goes at. Every renderer snaps paths the same way, so their pixels
/// agree.
pub fn snap_path(t: &Transform) -> (f32, f32, [u8; 2]) {
    let snap = |v: f32| {
        // Below 2^23 every float with a fraction converts exactly, so whole pixels and the quarter they round to
        // come from conversions, not the library calls floor and round are on targets without them; the
        // quarter rounds half up in f64, where adding the half is exact, as round has it for a positive value.
        let (o, sub) = if v.abs() < 8_388_608.0 {
            let t = v as i32 as f32;
            let o = if t > v { t - 1.0 } else { t };
            (o, (f64::from((v - o) * 4.0) + 0.5) as u8)
        } else {
            let o = v.floor();
            (o, ((v - o) * 4.0).round() as u8)
        };
        if sub == 4 { (o + 1.0, 0) } else { (o, sub) }
    };
    let (ox, sx) = snap(t[4]);
    let (oy, sy) = snap(t[5]);
    (ox, oy, [sx, sy])
}

/// The key of a clip path's mask, shifted by `sub` quarter pixels.
pub fn clip_key(clip: &ClipPath, sub: [u8; 2]) -> vector::MaskKey {
    vector::clip_key(&clip.parts, &clip.transform, sub)
}

/// A clip path's mask: its parts' coverage combined in order, over the union of their bounds, drawn through its
/// transform's linear part shifted by `sub` quarter pixels, positioned as [`path_mask`]'s.
pub fn clip_mask(clip: &ClipPath, sub: [u8; 2]) -> GlyphMask {
    let mut scratch = MaskScratch::default();
    clip_mask_with(clip, sub, &mut scratch);
    scratch.mask
}

/// [`clip_mask`] in `scratch`, which holds the mask until the next.
pub fn clip_mask_with<'a>(clip: &ClipPath, sub: [u8; 2], scratch: &'a mut MaskScratch) -> &'a GlyphMask {
    let t = &clip.transform;
    let empty = |m: &GlyphMask| m.w == 0 || m.h == 0;
    if let [part] = &clip.parts[..]
        && part.is_plain()
    {
        // The part's mask is the clip's, or nothing when it covers nothing.
        path_mask_with(&part.path, t, &PathStyle::Fill(part.rule), sub, scratch);
        if empty(&scratch.mask) {
            scratch.mask.cov.clear();
            (scratch.mask.x, scratch.mask.y, scratch.mask.w, scratch.mask.h) = (0, 0, 0, 0);
        }
        return &scratch.mask;
    }
    // Each part's mask, swapped out of the one `path_mask_with` fills so that both keep their memory.
    let n = clip.parts.len();
    if scratch.parts.len() < n {
        scratch.parts.resize_with(n, GlyphMask::default);
    }
    for (i, part) in clip.parts.iter().enumerate() {
        path_mask_with(&part.path, t, &PathStyle::Fill(part.rule), sub, scratch);
        std::mem::swap(&mut scratch.mask, &mut scratch.parts[i]);
    }
    let MaskScratch { parts, mask, .. } = scratch;
    let masks = &parts[..n];
    let bounds = masks
        .iter()
        .filter(|m| !empty(m))
        .map(|m| (m.x, m.y, m.x + m.w as i32, m.y + m.h as i32))
        .reduce(|a, b| (a.0.min(b.0), a.1.min(b.1), a.2.max(b.2), a.3.max(b.3)));
    mask.cov.clear();
    let Some((x0, y0, x1, y1)) = bounds else {
        (mask.x, mask.y, mask.w, mask.h) = (0, 0, 0, 0);
        return mask;
    };
    let (x0, w) = near_origin(x0, x1, MAX_CLIP_MASK);
    let (y0, h) = near_origin(y0, y1, MAX_CLIP_TEXELS / w);
    mask.cov.resize(w * h, 0.0);
    for (part, m) in clip.parts.iter().zip(masks) {
        // Where it starts, before the clip's mask when that was cut.
        let (dx, dy) = ((m.x - x0) as isize, (m.y - y0) as isize);
        for row in 0..h {
            let y = row as isize - dy;
            let inside = y >= 0 && y < m.h as isize;
            for (col, c) in mask.cov[row * w..][..w].iter_mut().enumerate() {
                let x = col as isize - dx;
                let v = if inside && x >= 0 && x < m.w as isize {
                    m.cov[y as usize * m.w + x as usize]
                } else {
                    0.0
                };
                let v = if part.inverted { 1.0 - v } else { v };
                *c = part.op.apply(*c, v * part.alpha);
            }
        }
    }
    (mask.x, mask.y, mask.w, mask.h) = (x0, y0, w, h);
    mask
}

/// Fills or strokes `path` drawn through `t`'s linear part, shifted by `sub` quarter pixels, into a mask
/// positioned relative to the origin [`snap_path`] gives.
pub fn path_mask(path: &Path, t: &Transform, style: &PathStyle, sub: [u8; 2]) -> GlyphMask {
    let mut scratch = MaskScratch::default();
    path_mask_with(path, t, style, sub, &mut scratch);
    scratch.mask
}

/// What [`path_mask_with`] and [`clip_mask_with`] work in and leave their mask in, kept from mask to mask so that making one allocates
/// nothing once they've grown to the biggest.
#[derive(Debug, Default)]
pub struct MaskScratch {
    pub(crate) polys: Polylines,
    pub(crate) lines: Polylines,
    pub(crate) dashes: Polylines,
    pub(crate) acc: Vec<f32>,
    pub(crate) mask: GlyphMask,
    /// A clip's parts' masks, for [`clip_mask_with`] to combine.
    pub(crate) parts: Vec<GlyphMask>,
    letter: LetterRoom,
}

impl MaskScratch {
    /// Takes back a mask that's been used: the next letter's is drawn in its room.
    pub fn reuse(&mut self, mask: GlyphMask) {
        // A space's mask has no room of its own to give, and a huge letter's isn't worth holding.
        let room = mask.cov.capacity();
        if room > self.letter.cov.capacity() && room <= MOST_KEPT {
            self.letter.cov = mask.cov;
        }
    }
}

/// [`path_mask`] in `scratch`, which holds the mask until the next.
pub fn path_mask_with<'a>(
    path: &Path,
    t: &Transform,
    style: &PathStyle,
    sub: [u8; 2],
    scratch: &'a mut MaskScratch,
) -> &'a mut GlyphMask {
    let MaskScratch {
        polys,
        lines,
        dashes,
        acc,
        mask,
        ..
    } = scratch;
    let t = [t[0], t[1], t[2], t[3], f32::from(sub[0]) / 4.0, f32::from(sub[1]) / 4.0];
    // Polygons to fill: every subpath of a fill (fills close them), the outlines of a stroke.
    polys.clear();
    let rule = match style {
        PathStyle::Fill(rule) => {
            flatten(path, &t, &t, polys);
            *rule
        }
        PathStyle::Stroke(s) => {
            lines.clear();
            flatten(path, &t, &vector::IDENTITY, lines);
            let lines = match &s.dash {
                Some(d) => {
                    dashes.clear();
                    vector::dash(lines, d, dashes);
                    &*dashes
                }
                None => &*lines,
            };
            stroke(lines, s, max_scale(&t), polys);
            // Turned the same way, so where the pieces overlap they add instead of cancelling.
            for i in 0..polys.len() {
                let p = polys.get_mut(i);
                for q in p.iter_mut() {
                    *q = vector::apply(&t, *q);
                }
                if signed_area(p) < 0.0 {
                    p.reverse();
                }
            }
            FillRule::NonZero
        }
    };
    mask.cov.clear();
    (mask.x, mask.y, mask.w, mask.h) = (0, 0, 0, 0);
    let (mut x0, mut y0, mut x1, mut y1) = (f32::INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY);
    for p in polys.points() {
        x0 = x0.min(p[0]);
        y0 = y0.min(p[1]);
        x1 = x1.max(p[0]);
        y1 = y1.max(p[1]);
    }
    if !(x0 < x1 && y0 < y1) {
        return mask;
    }
    let Some([mx, my]) = corner(x0, y0) else {
        return mask;
    };
    let (w, h) = (side(mx, x1, 2), side(my, y1, 1));
    // Two spare columns, so what's cut off at the right still ends each row's sum within the row.
    let aw = w + 2;
    acc.clear();
    acc.resize(aw * h + 2, 0.0);
    let right = w as f32;
    for (poly, _) in polys.iter() {
        let n = poly.len();
        if n < 2 {
            continue;
        }
        for i in 0..n {
            let (a, b) = (poly[i], poly[(i + 1) % n]);
            let a = [(a[0] - mx as f32).min(right), a[1] - my as f32];
            let b = [(b[0] - mx as f32).min(right), b[1] - my as f32];
            accumulate_line(acc, aw, h, a, b);
        }
    }
    let mut sum = 0.0;
    let cov = &mut mask.cov;
    cov.reserve(w * h);
    for (i, &d) in acc[..aw * h].iter().enumerate() {
        sum += d;
        if i % aw < w {
            cov.push(match rule {
                FillRule::NonZero => sum.abs().min(1.0),
                FillRule::EvenOdd => {
                    let s = sum.abs() % 2.0;
                    if s > 1.0 { 2.0 - s } else { s }
                }
            });
        }
    }
    (mask.x, mask.y, mask.w, mask.h) = (mx, my, w, h);
    mask
}

impl Raster {
    /// Blends `c`, or `gradient` when there is one, through `mask`, with its top-left pixel at (`mx`, `my`) in
    /// local coordinates. Through a transform that doesn't land it on whole pixels, the mask is filtered
    /// bilinearly.
    pub(crate) fn mask(&mut self, mask: &GlyphMask, mx: i32, my: i32, c: [f32; 4], gradient: Option<&PathGradient>) {
        let space = self.space;
        let color = |xf: &Xf, x: usize, y: usize| match gradient {
            None => c,
            Some(g) => space.ink(sample(&g.stops, g.t(local(xf, x, y)))),
        };
        let xf = self.xf();
        // It may be anywhere, billions of pixels away too: on whole pixels, its place on the screen is worked out in
        // whole numbers, which a `f32` that size doesn't hold.
        let whole = xf.whole_pixels();
        let (mx, my) = match whole {
            true => (mx.saturating_add(xf.fwd[4] as i32), my.saturating_add(xf.fwd[5] as i32)),
            false => (mx, my),
        };
        let end = |from: i32, by: usize| from.saturating_add(by as i32) as f32;
        let r = [mx as f32, my as f32, end(mx, mask.w), end(my, mask.h)];
        let Some(reg) = (if whole { self.device_region(r) } else { self.region(r) }) else {
            return;
        };
        if whole && gradient.is_none() && !self.per_pixel {
            for y in reg.y0..reg.y1 {
                let row = (y as i32 - my) as usize * mask.w;
                let (a, b) = (row + (reg.x0 as i32 - mx) as usize, row + (reg.x1 as i32 - mx) as usize);
                let interior = self.clip_interior(y, reg);
                self.put_mask_row(y, reg.x0, &mask.cov[a..b], c, interior);
            }
            return;
        }
        if whole {
            for y in reg.y0..reg.y1 {
                let (row, inside) = ((y as i32 - my) as usize, self.inside(y, reg));
                for x in reg.x0..reg.x1 {
                    let a = mask.cov[row * mask.w + (x as i32 - mx) as usize];
                    if a > 0.0 {
                        self.put_within(x, y, color(&xf, x, y), a, inside);
                    }
                }
            }
            return;
        }
        for y in reg.y0..reg.y1 {
            let inside = self.inside(y, reg);
            for x in reg.x0..reg.x1 {
                let [lx, ly] = local(&xf, x, y);
                let a = bilinear(mask, lx - mx as f32 - 0.5, ly - my as f32 - 0.5);
                if a > 0.0 {
                    self.put_within(x, y, color(&xf, x, y), a, inside);
                }
            }
        }
    }
}
