//! Coverage and color: rounded boxes, edges, shadows, paints, gradients, images and blur.

use super::*;

/// A mask's coverage at texel coordinates (`u`, `v`), where texel (i, j)'s center is at (i, j): bilinear, and 0
/// outside the mask.
#[inline(always)]
pub fn bilinear(mask: &GlyphMask, u: f32, v: f32) -> f32 {
    let (i, j) = (u.floor(), v.floor());
    let (fu, fv) = (u - i, v - j);
    let (i, j) = (i as i64, j as i64);
    let at = |x: i64, y: i64| {
        if x < 0 || y < 0 || x >= mask.w as i64 || y >= mask.h as i64 {
            0.0
        } else {
            mask.cov[y as usize * mask.w + x as usize]
        }
    };
    let top = at(i, j) * (1.0 - fu) + at(i + 1, j) * fu;
    let bottom = at(i, j + 1) * (1.0 - fu) + at(i + 1, j + 1) * fu;
    top * (1.0 - fv) + bottom * fv
}

/// How an image command samples its image (see [`image_sampling`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ImageSampling {
    /// The mip level it draws, the region's corner and size in that level (see [`level_region`]), and the
    /// level's width.
    pub level: u32,
    pub offset: (u32, u32),
    pub size: (u32, u32),
    pub pitch: u32,
    /// The level's texels a unit of the tile spans, across and down.
    pub texels: [f32; 2],
    /// Whether it takes the nearest texel, rather than blending the four around.
    pub nearest: bool,
    /// For a pixelated image drawn bigger, the whole number of drawn pixels each texel's square spans across and
    /// down (at most [`MAX_PIXELATED`]): it's sampled as though scaled up that much nearest and then blended to
    /// the size it's drawn. 1 on an axis it isn't.
    pub pixelated: [u32; 2],
}

/// The most drawn pixels a pixelated image's texel squares span on an axis (8 bits each in the GPU's flags).
pub const MAX_PIXELATED: u32 = 255;

/// How `region` of an image (x, y, width, height in its pixels), drawn in `tile` through a transform that scales
/// by `scale`, is sampled, as the GPU renderer samples it: from the mip level with at least one texel for each
/// drawn pixel the less shrunk way ([`crate::image::Image::level_for`]), blended bilinearly; [`ImageFilter::Crisp`],
/// from the image itself, nearest; [`ImageFilter::Pixelated`], drawn at its size or bigger on some axis, from the
/// image itself, in squares of whole pixels ([`ImageSampling::pixelated`]).
pub fn image_sampling(
    image: &crate::image::Image,
    region: [u32; 4],
    tile: &Tile,
    scale: f32,
    filter: ImageFilter,
) -> ImageSampling {
    let per = |n: u32, len: f32| n as f32 / (len * scale).abs();
    let per_axis = [per(region[2], tile.size[0]), per(region[3], tile.size[1])];
    let shrink = per_axis[0].min(per_axis[1]);
    let whole = filter == ImageFilter::Crisp || (filter == ImageFilter::Pixelated && shrink <= 1.0);
    let level = if whole { 0 } else { image.level_for(shrink) };
    let mut s = level_sampling(image, region, tile, level, filter);
    if filter == ImageFilter::Pixelated && whole {
        s.pixelated = per_axis.map(|t| {
            let k = (1.0 / t).round();
            if k.is_finite() {
                (k as u32).clamp(1, MAX_PIXELATED)
            } else {
                1
            }
        });
    }
    s
}

/// How much smaller and bigger than at `scale` an image may be drawn with [`image_sampling`] still sampling it as it
/// does there, as factors of `scale`: from the same level. A pixelated one drawn bigger is sampled in squares of a whole
/// number of pixels, which is another number at nearly every scale: within a doubling, the squares it has only make its
/// edges a pixel softer. Only 1 where it's drawn with no size at all.
pub fn sampling_scales(
    image: &crate::image::Image,
    region: [u32; 4],
    tile: &Tile,
    scale: f32,
    filter: ImageFilter,
) -> [f32; 2] {
    if filter == ImageFilter::Crisp {
        return [0.0, f32::INFINITY];
    }
    let per = |n: u32, len: f32| n as f32 / (len * scale).abs();
    let per_axis = [per(region[2], tile.size[0]), per(region[3], tile.size[1])];
    let shrink = per_axis[0].min(per_axis[1]);
    if !(shrink > 0.0 && per_axis.iter().all(|t| t.is_finite())) {
        return [1.0; 2];
    }
    let mut out = [0.0, f32::INFINITY];
    if filter == ImageFilter::Pixelated && shrink <= 1.0 {
        out = [shrink.max(0.5), 2.0];
    } else {
        let level = image.level_for(shrink);
        let at = |level: u32| shrink / (level as f32).exp2();
        if level + 1 < image.levels() {
            out[0] = at(level + 1);
        }
        if level > 0 {
            out[1] = at(level);
        }
        if filter == ImageFilter::Pixelated {
            out[1] = out[1].min(shrink);
        }
    }
    // Give or take rounding, so one drawn at exactly half its size and turned stays where it is.
    [out[0] * (1.0 - 1e-5), out[1] * (1.0 + 1e-5)]
}

/// [`image_sampling`] from mip `level`.
pub fn level_sampling(
    image: &crate::image::Image,
    region: [u32; 4],
    tile: &Tile,
    level: u32,
    filter: ImageFilter,
) -> ImageSampling {
    let full = image.level_size(level);
    let (offset, size) = level_region(region, level, full);
    ImageSampling {
        level,
        offset,
        size,
        pitch: full.0,
        texels: [size.0 as f32 / tile.size[0], size.1 as f32 / tile.size[1]],
        nearest: filter == ImageFilter::Crisp,
        pixelated: [1; 2],
    }
}

/// `region` (x, y, width, height in an image's pixels) in its mip `level`, which is `full` big: its corner and
/// size there, each edge halved for each level and rounded to the nearest texel, never empty.
pub fn level_region(region: [u32; 4], level: u32, full: (u32, u32)) -> ((u32, u32), (u32, u32)) {
    let edge = |v: u32| ((u64::from(v) + ((1u64 << level) >> 1)) >> level) as u32;
    let axis = |start: u32, len: u32, n: u32| {
        let a = edge(start).min(n.saturating_sub(1));
        let b = edge(start + len).clamp(a + 1, n.max(a + 1));
        (a, b - a)
    };
    let (x, w) = axis(region[0], region[2], full.0);
    let (y, h) = axis(region[1], region[3], full.1);
    ((x, y), (w, h))
}

/// What an image's pixels are multiplied by for `tint` (sRGB, straight alpha), premultiplied, as paint.wgsl's
/// `IMAGE` case does.
pub fn tint_factors(tint: [u8; 4]) -> [f32; 4] {
    let a = f32::from(tint[3]) / 255.0;
    let c = |k: usize| f32::from(tint[k]) / 255.0 * a;
    [c(0), c(1), c(2), a]
}

/// The premultiplied color an image shows at `p` in its tile's coordinates, from `rgba`, the level `s` samples
/// (texel (i, j)'s center at i + 0.5, j + 0.5 in texels): on a repeating axis texels wrap around, on another
/// they stop at the edge, so the level's edge pixels carry on past it. As paint.wgsl's `image_color`.
pub fn image_color(rgba: &[u8], s: &ImageSampling, tile: &Tile, p: [f32; 2]) -> [f32; 4] {
    let p = if tile.has_gaps() { tile.place(p) } else { p };
    let u = (p[0] - tile.origin[0]) * s.texels[0];
    let v = (p[1] - tile.origin[1]) * s.texels[1];
    let fetch = |x: i64, y: i64| image_texel(rgba, s, tile, x, y);
    if s.nearest {
        return fetch(u.floor() as i64, v.floor() as i64);
    }
    let (x, y) = (pixelated(u, s.pixelated[0]), pixelated(v, s.pixelated[1]));
    let (i, j) = (x.floor(), y.floor());
    let (fx, fy) = (x - i, y - j);
    let (i, j) = (i as i64, j as i64);
    let (a, b, c, d) = (fetch(i, j), fetch(i + 1, j), fetch(i, j + 1), fetch(i + 1, j + 1));
    std::array::from_fn(|k| {
        let top = a[k] * (1.0 - fx) + b[k] * fx;
        let bottom = c[k] * (1.0 - fx) + d[k] * fx;
        top * (1.0 - fy) + bottom * fy
    })
}

/// Texel (`x`, `y`) of the level `s` samples, from `rgba`, premultiplied: on a repeating axis texels wrap around,
/// on another they stop at the edge. What [`image_color`] blends.
#[inline]
pub fn image_texel(rgba: &[u8], s: &ImageSampling, tile: &Tile, x: i64, y: i64) -> [f32; 4] {
    let (w, h) = (s.size.0 as i64, s.size.1 as i64);
    let (ox, oy, pitch) = (s.offset.0 as i64, s.offset.1 as i64, s.pitch as i64);
    let x = if tile.repeat[0] && tile.gap[0] <= 0.0 {
        x.rem_euclid(w)
    } else {
        x.clamp(0, w - 1)
    };
    let y = if tile.repeat[1] && tile.gap[1] <= 0.0 {
        y.rem_euclid(h)
    } else {
        y.clamp(0, h - 1)
    };
    let i = (((y + oy) * pitch + x + ox) * 4) as usize;
    std::array::from_fn(|k| f32::from(rgba[i + k]) / 255.0)
}

/// Where an image is drawn texel for pixel, moved by whole pixels, without gaps (pixels up to `ends`): the
/// offset from a pixel to its texel. Each pixel's center is then a texel's, where [`image_color`]'s blend takes that
/// texel alone (its fractions are exactly 0), so [`image_texel`] reads it directly, the same.
pub(crate) fn texel_for_pixel(xf: &Xf, s: &ImageSampling, tile: &Tile, ends: [usize; 2]) -> Option<[i64; 2]> {
    let whole = |v: f32| v.abs() < 1_048_576.0 && v as i32 as f32 == v;
    let direct = xf.whole_pixels()
        && !tile.has_gaps()
        && s.texels == [1.0; 2]
        && s.pixelated == [1; 2]
        && [xf.fwd[4], xf.fwd[5], tile.origin[0], tile.origin[1]]
            .into_iter()
            .all(whole)
        && ends[0].max(ends[1]) < 1 << 20
        && !general_images();
    direct.then(|| [xf.fwd[4] + tile.origin[0], xf.fwd[5] + tile.origin[1]].map(|v| v as i64))
}

/// Tests turn on the general path for every image, to compare images drawn texel for pixel both ways.
#[cfg(test)]
pub(crate) static GENERAL_IMAGES: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn general_images() -> bool {
    #[cfg(test)]
    return GENERAL_IMAGES.load(std::sync::atomic::Ordering::Relaxed);
    #[cfg(not(test))]
    false
}

/// Where to blend from on an axis, at `u` texels along it, for an image whose texels are squares `k` drawn pixels
/// wide (1 for none): `u - 0.5`, the point bilinear blending starts from. Scaled up `k` times nearest, the pixel
/// before `u` is in texel `t` and only the last of each texel's `k` blends with the next texel's first, so it's `t`
/// (its center, unblended) or, in that last pixel, `t` and as far toward `t + 1` as `u` is past that pixel's
/// center. As paint.wgsl's `pixelated`.
pub fn pixelated(u: f32, k: u32) -> f32 {
    if k <= 1 {
        return u - 0.5;
    }
    let k = k as f32;
    let q = u * k - 0.5;
    let i = q.floor();
    // Half a pixel in, as a GPU's division is inexact: i / k may land a hair under a whole number.
    let t = ((i + 0.5) / k).floor();
    if i + 1.0 == k * (t + 1.0) { t + (q - i) } else { t }
}

/// Where a canvas goes in device pixels: its shape moved, or the bounds of its shape through a transform that
/// turns or stretches it (corners scaled by how much it scales).
pub fn host_shape(xf: &Xf, shape: &RRect) -> RRect {
    let r = shape.rect;
    if xf.moves_only() {
        return shape.translate(xf.fwd[4], xf.fwd[5]);
    }
    let b = vector::bounds(&xf.fwd, [r.x, r.y, r.right(), r.bottom()]);
    RRect::new(
        crate::paint::Rect::new(b[0], b[1], b[2] - b[0], b[3] - b[1]),
        shape.radii.map(|v| corner::scale(v, xf.scale)),
    )
}

#[inline(always)]
pub(crate) fn blend(dst: &mut [f32; 4], src: [f32; 4], cov: f32) {
    let k = 1.0 - src[3] * cov;
    for i in 0..4 {
        dst[i] = src[i] * cov + dst[i] * k;
    }
}

/// Where a pixel behind the eye is taken to be in local coordinates: far from anything drawn.
pub(crate) const BEHIND: [f32; 2] = [-1e9, -1e9];

/// The center of device pixel (x, y) in `xf`'s local coordinates ([`BEHIND`] for one behind the eye).
#[inline(always)]
pub(crate) fn local(xf: &Xf, x: usize, y: usize) -> [f32; 2] {
    let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
    if xf.moves_only() {
        return [px - xf.fwd[4], py - xf.fwd[5]];
    }
    if let Some(p) = &xf.persp {
        return vector::projective_frame(&p.inv, [px, py]).map_or(BEHIND, |f| f.0);
    }
    vector::apply(&xf.inv, [px, py])
}

/// How much of device pixel (x, y) a rounded rectangle in `xf`'s coordinates covers. A plain rectangle that's
/// only moved, exactly, by area; otherwise as much of the pixel's square as lies inside the edge nearest its
/// center, taken as straight there ([`edge_coverage`]), its distance and direction carried into device pixels
/// through the transform (exact for any affine transform, skews and uneven scales too). As paint.wgsl's
/// `coverage_x`.
pub(crate) fn coverage(s: &RRect, xf: &Xf, x: usize, y: usize) -> f32 {
    if xf.moves_only() {
        let (fx, fy) = (x as f32 - xf.fwd[4], y as f32 - xf.fwd[5]);
        let r = s.rect;
        if s.is_rect() {
            let w = ((fx + 1.0).min(r.right()) - fx.max(r.x)).clamp(0.0, 1.0);
            let h = ((fy + 1.0).min(r.bottom()) - fy.max(r.y)).clamp(0.0, 1.0);
            return w * h;
        }
        let (d, n) = edge(s, fx + 0.5, fy + 0.5);
        return edge_coverage(d, n);
    }
    if let Some(p) = &xf.persp {
        return projective_coverage(s, &p.inv, x, y);
    }
    let [lx, ly] = local(xf, x, y);
    let (d, n) = edge(s, lx, ly);
    let i = &xf.inv;
    affine_edge_coverage(d, [i[0] * n[0] + i[1] * n[1], i[2] * n[0] + i[3] * n[1]])
}

by_level! {
/// [`coverage`] of pixels `x0..` of row `y` by `s`, into `out`, through `xf`, which only moves: the same
/// arithmetic, pixel by pixel, with what it branches on picked rather than branched on, so the compiler can work
/// several out side by side and none is mispredicted. [`edge`]'s normal is taken without its signs, as
/// [`edge_coverage`] takes it.
pub(crate) fn coverage_row(s: &RRect, xf: &Xf, y: usize, x0: usize, out: &mut [f32]) {
    debug_assert!(xf.moves_only());
    let (ex, ey) = (xf.fwd[4], xf.fwd[5]);
    let fy = y as f32 - ey;
    let r = s.rect;
    if s.is_rect() {
        let h = ((fy + 1.0).min(r.bottom()) - fy.max(r.y)).clamp(0.0, 1.0);
        let right = r.right();
        for (x, o) in (x0..).zip(out.iter_mut()) {
            let fx = x as f32 - ex;
            let w = ((fx + 1.0).min(right) - fx.max(r.x)).clamp(0.0, 1.0);
            *o = w * h;
        }
        return;
    }
    if s.is_elliptical() {
        for (x, o) in (x0..).zip(out.iter_mut()) {
            let (d, n) = elliptical_edge(s, x as f32 - ex + 0.5, fy + 0.5);
            *o = edge_coverage(d, n);
        }
        return;
    }
    // `edge`'s, at the pixels' centers: what's the same along the row, for the left half and the right.
    let (hw, hh) = (r.w / 2.0, r.h / 2.0);
    let middle = r.x + hw;
    let py = (fy + 0.5) - (r.y + hh);
    let corners = if py < 0.0 { [0, 1] } else { [3, 2] };
    let radius = corners.map(|k| s.radii[k].min(hw.min(hh)));
    let qy = radius.map(|radius| py.abs() - hh + radius);
    for (x, o) in (x0..).zip(out.iter_mut()) {
        let px = (x as f32 - ex + 0.5) - middle;
        // As `edge` picks the corner: the right's unless left of the middle.
        let k = if px < 0.0 { 0 } else { 1 };
        let (radius, qy) = (radius[k], qy[k]);
        let qx = px.abs() - hw + radius;
        // In a corner, out from its center; else to the nearest side, along an axis.
        let corner = qx > 0.0 && qy > 0.0;
        let l = (qx * qx + qy * qy).sqrt();
        let d = if corner { l - radius } else { qx.max(qy) - radius };
        let (nx, ny) = if corner { (qx / l, qy / l) } else { (1.0, 0.0) };
        *o = edge_coverage_picked(d, nx, ny);
    }
}
}

/// [`edge_coverage`] of an edge whose normal's parts are `nx` and `ny` without their signs, its cases picked
/// rather than branched on.
#[inline(always)]
pub(super) fn edge_coverage_picked(d: f32, nx: f32, ny: f32) -> f32 {
    let (a, b) = (nx.max(ny), nx.min(ny));
    let (flat, end) = ((a - b) * 0.5, (a + b) * 0.5);
    let t = d.abs();
    let u = end - t;
    let (straight, curved) = (0.5 + t / a, 1.0 - u * u / (2.0 * a * b));
    let near = if t <= flat {
        straight
    } else if t < end {
        curved
    } else {
        1.0
    };
    if d <= 0.0 { near } else { 1.0 - near }
}

/// [`edge_coverage`] of an edge `d` local units from a pixel's center (negative inside), where `g` is how fast
/// that distance changes across the device: the local normal through the inverse's transpose, whose length is how
/// many local units a device pixel spans along the normal. The distance in device pixels is `d / |g|` (a transform
/// that scales by 2 halves `|g|`, so an edge 1 local unit away is 2 pixels away), the direction `g / |g|`. As
/// paint.wgsl's `affine_edge_coverage`.
#[inline]
pub(crate) fn affine_edge_coverage(d: f32, g: [f32; 2]) -> f32 {
    let len2 = g[0] * g[0] + g[1] * g[1];
    if len2 <= 0.0 {
        return 0.0;
    }
    let k = 1.0 / len2.sqrt();
    edge_coverage(d * k, [g[0] * k, g[1] * k])
}

/// [`coverage`] through a transform seen in perspective, whose inverse is `inv`: the edge's distance and normal
/// carried into device pixels through the inverse's Jacobian at the pixel's center, the distance divided by how
/// many local units a device pixel is along the normal there. Nothing behind the eye. As paint.wgsl's
/// `coverage_x`.
pub(crate) fn projective_coverage(s: &RRect, inv: &Projective, x: usize, y: usize) -> f32 {
    let Some(([lx, ly], j)) = vector::projective_frame(inv, [x as f32 + 0.5, y as f32 + 0.5]) else {
        return 0.0;
    };
    let (d, n) = edge(s, lx, ly);
    let g = [j[0] * n[0] + j[1] * n[1], j[2] * n[0] + j[3] * n[1]];
    let len = (g[0] * g[0] + g[1] * g[1]).sqrt();
    if len.is_nan() || len <= 0.0 {
        return 0.0;
    }
    edge_coverage(d / len, [g[0] / len, g[1] / len])
}

/// How far past a joined side its rectangle is taken to reach, in its own units, so that side's antialiasing
/// doesn't reach back to where it is (paint.wgsl `JOIN_PAST`).
const JOIN_PAST: f32 = 1024.0;

/// How much of device pixel (x, y) a rectangle in `xf`'s coordinates covers whose sides `joins` (top, right, bottom,
/// left) meet another's edge to edge: each pixel there wholly the one's whose side its center is on, at or past the left and top
/// sides and before the right and bottom ones, so two that meet split it between them; its other sides as
/// [`coverage`] has them. As paint.wgsl's `joined_coverage`.
pub(crate) fn joined_coverage(s: &RRect, joins: [bool; 4], xf: &Xf, x: usize, y: usize) -> f32 {
    if joins == [false; 4] {
        return coverage(s, xf, x, y);
    }
    let [lx, ly] = local(xf, x, y);
    let r = s.rect;
    let out = (joins[0] && ly < r.y)
        || (joins[1] && lx >= r.x + r.w)
        || (joins[2] && ly >= r.y + r.h)
        || (joins[3] && lx < r.x);
    if out {
        return 0.0;
    }
    let past = joins.map(|j| if j { JOIN_PAST } else { 0.0 });
    let mut grown = *s;
    grown.rect.x -= past[3];
    grown.rect.y -= past[0];
    grown.rect.w += past[1] + past[3];
    grown.rect.h += past[0] + past[2];
    coverage(&grown, xf, x, y)
}

/// How much of a device pixel's square lies inside a straight edge `d` device pixels from its center (negative
/// inside) whose outward normal is `n` (of length 1): the square seen along `n` spreads its area as a trapezoid,
/// so this is where that trapezoid's area is cut. An edge along an axis gives `0.5 - d`; one at an angle spreads
/// further, as a pixel's diagonal is longer. As paint.wgsl's `edge_coverage`.
#[inline(always)]
pub(crate) fn edge_coverage(d: f32, n: [f32; 2]) -> f32 {
    let (nx, ny) = (n[0].abs(), n[1].abs());
    let (a, b) = (nx.max(ny), nx.min(ny));
    let (flat, end) = ((a - b) * 0.5, (a + b) * 0.5);
    let t = d.abs();
    // How much is covered on the side of the edge the center is on.
    let near = if t <= flat {
        0.5 + t / a
    } else if t < end {
        let u = end - t;
        1.0 - u * u / (2.0 * a * b)
    } else {
        1.0
    };
    if d <= 0.0 { near } else { 1.0 - near }
}

/// Distance from (x, y) to a rounded rectangle's edge (negative inside), and the edge's outward normal there:
/// along an axis by a side, out from the corner's center by a corner. As paint.wgsl's `edge`.
pub(crate) fn edge(s: &RRect, x: f32, y: f32) -> (f32, [f32; 2]) {
    if s.is_elliptical() {
        return elliptical_edge(s, x, y);
    }
    let r = s.rect;
    let (hw, hh) = (r.w / 2.0, r.h / 2.0);
    let (px, py) = (x - (r.x + hw), y - (r.y + hh));
    let radius = match (px < 0.0, py < 0.0) {
        (true, true) => s.radii[0],
        (false, true) => s.radii[1],
        (false, false) => s.radii[2],
        (true, false) => s.radii[3],
    }
    .min(hw.min(hh));
    let qx = px.abs() - hw + radius;
    let qy = py.abs() - hh + radius;
    let (sx, sy) = (if px < 0.0 { -1.0 } else { 1.0 }, if py < 0.0 { -1.0 } else { 1.0 });
    if qx > 0.0 && qy > 0.0 {
        let l = (qx * qx + qy * qy).sqrt();
        return (l - radius, [sx * qx / l, sy * qy / l]);
    }
    let d = qx.max(qy) - radius;
    if qx > qy { (d, [sx, 0.0]) } else { (d, [0.0, sy]) }
}

/// [`edge`] of a box with an ellipse's corner: the edge that (x, y) is farthest out from, or least far in from, of its
/// sides and of the ellipse of each corner whose box (x, y) is in, going on past the sides. Corners may pass the box's
/// middle, and two opposite ones cross. As paint.wgsl's `elliptical_edge`.
#[cold]
fn elliptical_edge(s: &RRect, x: f32, y: f32) -> (f32, [f32; 2]) {
    let r = s.rect;
    let (hw, hh) = (r.w / 2.0, r.h / 2.0);
    let (px, py) = (x - (r.x + hw), y - (r.y + hh));
    let (qx, qy) = (px.abs() - hw, py.abs() - hh);
    let (sx, sy) = (if px < 0.0 { -1.0 } else { 1.0 }, if py < 0.0 { -1.0 } else { 1.0 });
    let mut out = if qx > qy { (qx, [sx, 0.0]) } else { (qy, [0.0, sy]) };
    for (k, [sx, sy]) in [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]]
        .into_iter()
        .enumerate()
    {
        let [rx, ry] = corner::radii(s.radii[k]);
        // From the corner's center.
        let (qx, qy) = (sx * px - hw + rx, sy * py - hh + ry);
        if rx > 0.0 && qx > 0.0 && qy > 0.0 {
            let (d, n) = ellipse_edge([0.0; 2], [rx, ry], [qx, qy]);
            if d > out.0 {
                out = (d, [sx * n[0], sy * n[1]]);
            }
        }
    }
    out
}

/// The least of an inset shadow that's drawn (`INSET_CLEAR` in paint.wgsl): less moves no 8-bit channel by half a
/// step. Five blurs inside its hole, the four samples down the blur ([`shadow_value`]) leave under a 600th, so the
/// GPU leaves that middle out of the inset's ring and doesn't shade it at all.
pub(crate) const INSET_CLEAR: f32 = 1.0 / 512.0;

/// The blurred coverage of a rounded box at device pixel (x, y), blurred in the box's own coordinates.
pub(crate) fn shadow_value(shape: &RRect, sigma: f32, xf: &Xf, x: usize, y: usize) -> f32 {
    if sigma < 0.05 {
        return coverage(shape, xf, x, y);
    }
    let r = shape.rect;
    let corner = shadow_corner(shape);
    rounded_box_shadow([r.x, r.y], [r.right(), r.bottom()], local(xf, x, y), sigma, corner)
}

/// The corners a shadow of `shape` has: every one as its longest, across and down.
pub(crate) fn shadow_corner(shape: &RRect) -> [f32; 2] {
    let r = shape.rect;
    if shape.is_elliptical() {
        let most = shape.radii.map(corner::radii).into_iter();
        let most = most.fold([0.0f32; 2], |a, b| [a[0].max(b[0]), a[1].max(b[1])]);
        [most[0].min(r.w / 2.0), most[1].min(r.h / 2.0)]
    } else {
        let most = shape.radii.iter().fold(0.0f32, |a, &b| a.max(b));
        [most.min(r.w.min(r.h) / 2.0); 2]
    }
}

// Evan Wallace, "Fast Rounded Rectangle Shadows" (2015): exact along x through erf, four samples along y.

#[inline(always)]
pub(crate) fn erf(x: f32) -> f32 {
    let s = x.signum();
    let a = x.abs();
    let t = 1.0 + (0.278393 + (0.230389 + 0.078108 * (a * a)) * a) * a;
    let t = t * t;
    s - s / (t * t)
}

/// A Gaussian's weight over a step of 1.5 blurs around 0.75 and 2.25 blurs from its center ([`gaussian`] times
/// the step): the inner and outer samples of a shadow whose blur reaches less than its box's height.
pub(crate) const SHADOW_INNER_WEIGHT: f32 = 0.451_706_14;
pub(crate) const SHADOW_OUTER_WEIGHT: f32 = 0.047_609_48;

#[inline(always)]
pub(crate) fn gaussian(x: f32, sigma: f32) -> f32 {
    const SQRT_2PI: f32 = 2.506_628_3;
    (-(x * x) / (2.0 * sigma * sigma)).exp() / (SQRT_2PI * sigma)
}

/// How much of a pixel centered `along` a dotted side of width `w` and length `len`, and `across` from its outer
/// edge, its nearest dot covers, where a local unit is `scale` device pixels ([`Xf::scale_at`]): the dot's edge
/// is antialiased over a device pixel ([`Dash::Dotted`]; paint.wgsl `dot_coverage`).
pub(crate) fn dot_coverage(along: f32, across: f32, w: f32, len: f32, scale: f32) -> f32 {
    let r = 0.5 * w;
    let steps = ((len - w) / (2.0 * w) + 0.5).floor().max(0.0);
    let mut center = 0.5 * len;
    if steps > 0.0 {
        let step = (len - w) / steps;
        center = r + ((along - r) / step + 0.5).floor().clamp(0.0, steps) * step;
    }
    let (dx, dy) = (along - center, across - r);
    ((r - (dx * dx + dy * dy).sqrt()) * scale + 0.5).clamp(0.0, 1.0)
}

/// `corner` is every corner's radii, across and down, and the first over the second.
#[inline(always)]
pub(crate) fn rounded_box_shadow_x(x: f32, y: f32, sigma: f32, corner: [f32; 3], half: [f32; 2]) -> f32 {
    let delta = (half[1] - corner[1] - y.abs()).min(0.0);
    let curved = half[0] - corner[0] + (corner[1] * corner[1] - delta * delta).max(0.0).sqrt() * corner[2];
    let k = std::f32::consts::FRAC_1_SQRT_2 / sigma;
    let lo = 0.5 + 0.5 * erf((x - curved) * k);
    let hi = 0.5 + 0.5 * erf((x + curved) * k);
    hi - lo
}

#[inline(always)]
pub(crate) fn rounded_box_shadow(
    lower: [f32; 2],
    upper: [f32; 2],
    point: [f32; 2],
    sigma: f32,
    mut corner: [f32; 2],
) -> f32 {
    let center = [(lower[0] + upper[0]) / 2.0, (lower[1] + upper[1]) / 2.0];
    let mut half = [(upper[0] - lower[0]) / 2.0, (upper[1] - lower[1]) / 2.0];
    let mut p = [point[0] - center[0], point[1] - center[1]];
    // Sampled along its longer side, crossed exactly along its shorter: more of the samples then lie along a
    // straight side, sharing a crossing, and more reach no farther than the box, taking fixed weights (paint.wgsl
    // `shadow_value`).
    if half[0] > half[1] {
        half.swap(0, 1);
        p.swap(0, 1);
        corner.swap(0, 1);
    }
    let [across, down] = corner;
    let corner = [across, down, if across == down { 1.0 } else { across / down }];
    let mut value = 0.0;
    for (y, weight) in shadow_samples(p[1], half[1], half[1] - down, sigma)
        .into_iter()
        .flatten()
    {
        value += rounded_box_shadow_x(p[0], y, sigma, corner, half) * weight;
    }
    value
}

/// Where a shadow is sampled at `p` from the middle of its box's longer side, which is `half` long each way and straight for
/// `flat` each way: each sample's place along that side and what it weighs.
#[inline(always)]
pub(crate) fn shadow_samples(p: f32, half: f32, flat: f32, sigma: f32) -> [Option<(f32, f32)>; 5] {
    let low = p - half;
    let high = p + half;
    // Not `clamp`, which wants numbers: the box may be so large that its edges are none.
    let start = (-3.0 * sigma).max(low).min(high);
    let end = (3.0 * sigma).max(low).min(high);
    let step = (end - start) / 4.0;
    // With the blur's whole reach inside the box's height, the samples sit at -2.25, -0.75, 0.75 and 2.25 blurs
    // and weigh the same at any blur: no exp.
    let whole = start == -3.0 * sigma && end == 3.0 * sigma;
    let mut y = start + step * 0.5;
    // Otherwise each sample's Gaussian is the last one's times a ratio that itself changes by a fixed factor: three
    // exp for the four (paint.wgsl `shadow_value`).
    let (mut next, mut ratio, mut turn) = (0.0, 0.0, 0.0);
    if !whole {
        let k = 0.5 / (sigma * sigma);
        next = gaussian(y, sigma) * step;
        ratio = (-(2.0 * y + step) * step * k).exp();
        turn = (-2.0 * step * step * k).exp();
    }
    // A sample along the box's straight sides crosses it as any other there does: one crossing (two erf) stands
    // for all of those, weighed together (paint.wgsl `shadow_value`). Beside the box it's all four.
    let mut samples = [None; 5];
    let mut straight = 0.0;
    for (i, sample) in samples.iter_mut().take(4).enumerate() {
        let weight = if whole {
            if i == 0 || i == 3 {
                SHADOW_OUTER_WEIGHT
            } else {
                SHADOW_INNER_WEIGHT
            }
        } else {
            let weight = next;
            next *= ratio;
            ratio *= turn;
            weight
        };
        if (p - y).abs() <= flat {
            straight += weight;
        } else {
            *sample = Some((p - y, weight));
        }
        y += step;
    }
    if straight > 0.0 {
        samples[4] = Some((0.0, straight));
    }
    samples
}

/// The color of a gradient paint at (x, y), premultiplied, as if its tile went on (where it ends is
/// [`Tile::cut`]'s).
pub(crate) fn paint_at(paint: &Paint, x: f32, y: f32, width: f32) -> [f32; 4] {
    let tile = match paint {
        Paint::Solid(_) => None,
        Paint::Linear { tile, .. } | Paint::Radial { tile, .. } | Paint::Conic { tile, .. } => tile.as_deref().copied(),
    };
    let [x, y] = tile.map_or([x, y], |t| t.place([x, y]));
    paint_point(paint, x, y, width)
}

pub(crate) fn spaced_paint(
    paint: &Paint,
    tile: &Tile,
    shape: crate::paint::Rect,
    p: [f32; 2],
    footprint: [f32; 2],
) -> [f32; 4] {
    let axes = tile.samples(shape, p, footprint);
    let mut color = [0.0; 4];
    for (x, wx) in axes[0] {
        for (y, wy) in axes[1] {
            let w = wx * wy;
            if w > 0.0 {
                let c = paint_point(paint, x, y, 0.0);
                for k in 0..4 {
                    color[k] += c[k] * w;
                }
            }
        }
    }
    color
}

fn paint_point(paint: &Paint, x: f32, y: f32, width: f32) -> [f32; 4] {
    match paint {
        Paint::Solid(c) => premul(*c),
        Paint::Linear {
            start,
            end,
            stops,
            repeat,
            ..
        } => {
            let (dx, dy) = (end[0] - start[0], end[1] - start[1]);
            let len2 = dx * dx + dy * dy;
            let t = if len2 > 0.0 {
                ((x - start[0]) * dx + (y - start[1]) * dy) / len2
            } else {
                0.0
            };
            if *repeat && width > 0.0 {
                gradient::repeated(stops, t, width)
            } else {
                sample(stops, if *repeat { wrap(stops, t) } else { t })
            }
        }
        Paint::Radial {
            center,
            radius,
            stops,
            repeat,
            ..
        } => {
            let t = ((x - center[0]) / radius[0]).hypot((y - center[1]) / radius[1]);
            sample(stops, if *repeat { wrap(stops, t) } else { t })
        }
        Paint::Conic {
            center,
            from,
            aspect,
            stops,
            repeat,
            ..
        } => {
            // Clockwise from up, in turns from `from`.
            let a = ((x - center[0]) / aspect).atan2(center[1] - y);
            let t = (a - from) / std::f32::consts::TAU;
            let t = t - t.floor();
            sample(stops, if *repeat { wrap(stops, t) } else { t })
        }
    }
}

/// A repeating gradient's `t` brought into its first repeat, from its first stop to its last (paint.wgsl `wrap`).
#[doc(hidden)]
pub fn wrap(stops: &[Stop], t: f32) -> f32 {
    let (Some(first), Some(last)) = (stops.first(), stops.last()) else {
        return t;
    };
    let span = last.offset - first.offset;
    if span <= 0.0 {
        return t;
    }
    let d = t - first.offset;
    first.offset + d - span * (d / span).floor()
}

/// Interpolates between stops in premultiplied sRGB.
pub(crate) fn sample(stops: &[Stop], t: f32) -> [f32; 4] {
    let Some(first) = stops.first() else { return [0.0; 4] };
    if t <= first.offset {
        return premul(first.color);
    }
    for w in stops.windows(2) {
        let (a, b) = (w[0], w[1]);
        if t <= b.offset {
            let span = b.offset - a.offset;
            let f = if span > 0.0 { (t - a.offset) / span } else { 1.0 };
            let (pa, pb) = (premul(a.color), premul(b.color));
            return [0, 1, 2, 3].map(|i| pa[i] + (pb[i] - pa[i]) * f);
        }
    }
    premul(stops.last().expect("stops").color)
}

/// `mask` blurred by a Gaussian of standard deviation `sigma` pixels, grown by three of them on each side (a
/// text shadow's glyph), up to a filter's own reach ([`blur_reach`](crate::paint::blur_reach)). Unchanged when `sigma` isn't positive.
pub fn blur_mask(mask: GlyphMask, sigma: f32) -> GlyphMask {
    if sigma.is_nan() || sigma <= 0.0 || mask.w == 0 || mask.h == 0 {
        return mask;
    }
    let r = crate::paint::blur_reach(sigma) as usize;
    let mut kernel: Vec<f32> = (0..=2 * r)
        .map(|i| {
            // At the center the weight is one even when sigma squared underflows to zero.
            if i == r {
                1.0
            } else {
                crate::paint::blur_weight(i as i32 - r as i32, sigma)
            }
        })
        .collect();
    let sum: f32 = kernel.iter().sum();
    kernel.iter_mut().for_each(|k| *k /= sum);
    let (w, h) = (mask.w + 2 * r, mask.h + 2 * r);
    // The lowest row this row reaches hasn't been touched yet. Sum across into it, spread the
    // result into the rows above, then scale it in place for the last tap. Each output pixel still
    // sums the source rows from top to bottom, without a second mask for the horizontal pass.
    let mut cov = vec![0.0; w * h];
    for (y, row) in mask.cov.chunks_exact(mask.w).enumerate() {
        let (above, last) = cov[y * w..].split_at_mut(2 * r * w);
        let across = &mut last[..w];
        for (x, &c) in row.iter().enumerate() {
            if c != 0.0 {
                for (out, weight) in across[x..].iter_mut().zip(&kernel) {
                    *out += c * weight;
                }
            }
        }
        // Only spread the runs with ink. Read and write along rows, including for the vertical pass.
        let mut x = 0;
        for run in across.chunk_by_mut(|a, b| (*a == 0.0) == (*b == 0.0)) {
            if run[0] != 0.0 {
                for (dest, weight) in above.chunks_exact_mut(w).zip(&kernel) {
                    for (out, c) in dest[x..].iter_mut().zip(run.iter()) {
                        *out += c * weight;
                    }
                }
                for c in run.iter_mut() {
                    *c *= kernel[2 * r];
                }
            }
            x += run.len();
        }
    }
    GlyphMask {
        x: mask.x - r as i32,
        y: mask.y - r as i32,
        w,
        h,
        cov,
    }
}
