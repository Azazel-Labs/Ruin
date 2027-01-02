//! The busiest loops over pixels, written a few pixels at a time, so that the compiler does them side by side with
//! whatever the processor it builds for has. Each pixel comes out as the renderer's one pixel at a time makes it, bit for
//! bit: the same operations in the same order.

use super::coverage::edge_coverage_picked;
use super::gradient::{Gradient, Ramp, Shape};
use super::span::EXACT_LIMIT;
use super::*;

/// How many pixels a blur's row works out together.
const TOGETHER: usize = 8;

/// Every `N` in a row of `src`.
#[inline(always)]
fn windows<T, const N: usize>(src: &[T]) -> impl Iterator<Item = &[T; N]> {
    src.windows(N).map(|s| s.first_chunk().expect("a window's length"))
}

by_level! {
/// Blurs a row: pixel `x` of `out` is `weights` summed over the pixels of `src` from `x` on, divided by `total`. `src` has
/// all of them.
pub(super) fn blur_across(src: &[[f32; 4]], weights: &[f32], total: f32, out: &mut [[f32; 4]]) {
    let n = weights.len();
    let (groups, rest) = out.as_chunks_mut::<TOGETHER>();
    for (g, out) in groups.iter_mut().enumerate() {
        let src = &src[g * TOGETHER..][..n + TOGETHER - 1];
        let mut acc = [[0.0f32; 8]; TOGETHER / 2];
        for (wt, s) in weights.iter().zip(windows::<_, TOGETHER>(src)) {
            let s = s.as_flattened().as_chunks::<8>().0;
            for (acc, s) in acc.iter_mut().zip(s) {
                for i in 0..8 {
                    acc[i] += wt * s[i];
                }
            }
        }
        for (o, a) in out.as_flattened_mut().iter_mut().zip(acc.as_flattened()) {
            *o = a / total;
        }
    }
    let done = groups.len() * TOGETHER;
    for (x, out) in rest.iter_mut().enumerate() {
        let mut acc = [0.0f32; 4];
        for (wt, s) in weights.iter().zip(&src[done + x..]) {
            for c in 0..4 {
                acc[c] += wt * s[c];
            }
        }
        *out = acc.map(|v| v / total);
    }
}
}

by_level! {
/// [`blur_across`] of alpha alone.
pub(super) fn blur_alpha(src: &[f32], weights: &[f32], total: f32, out: &mut [[f32; 4]]) {
    const WIDE: usize = 32;
    let n = weights.len();
    let (groups, rest) = out.as_chunks_mut::<WIDE>();
    for (g, out) in groups.iter_mut().enumerate() {
        let src = &src[g * WIDE..][..n + WIDE - 1];
        let mut acc = [0.0f32; WIDE];
        for (wt, s) in weights.iter().zip(windows::<_, WIDE>(src)) {
            for i in 0..WIDE {
                acc[i] += wt * s[i];
            }
        }
        for (o, a) in out.iter_mut().zip(acc) {
            *o = [0.0, 0.0, 0.0, a / total];
        }
    }
    let done = groups.len() * WIDE;
    for (x, out) in rest.iter_mut().enumerate() {
        let sum = weights.iter().zip(&src[done + x..]).fold(0.0, |a, (wt, s)| a + wt * s);
        *out = [0.0, 0.0, 0.0, sum / total];
    }
}
}

by_level! {
/// `weights` summed over the rows `row(0)`, `row(1)` and so on, one for each, into `out`, and divided by `total`.
pub(super) fn blur_down<'a>(row: &dyn Fn(usize) -> &'a [[f32; 4]], weights: &[f32], total: f32, out: &mut [[f32; 4]]) {
    let out = out.as_flattened_mut();
    out.fill(0.0);
    // Four rows are added at a time, one after another, so what's summed so far is read and written once for them.
    let (fours, rest) = weights.as_chunks::<4>();
    for (k, w) in fours.iter().enumerate() {
        let s: [&[f32]; 4] = std::array::from_fn(|i| &row(k * 4 + i).as_flattened()[..out.len()]);
        for (i, d) in out.iter_mut().enumerate() {
            *d = (((*d + w[0] * s[0][i]) + w[1] * s[1][i]) + w[2] * s[2][i]) + w[3] * s[3][i];
        }
    }
    for (k, w) in rest.iter().enumerate() {
        for (d, s) in out.iter_mut().zip(row(fours.len() * 4 + k).as_flattened()) {
            *d += w * s;
        }
    }
    for d in out {
        *d /= total;
    }
}
}

by_level! {
/// [`super::shadow_value`] of pixels `x0..` of row `y`, into `out`, drawn moved by `e` alone, with a blur of 0.05 or more.
pub(super) fn shadow_row(shape: &RRect, sigma: f32, e: [f32; 2], y: usize, x0: usize, out: &mut [f32]) {
    let r = shape.rect;
    let corner = shadow_corner(shape);
    let (lower, upper) = ([r.x, r.y], [r.right(), r.bottom()]);
    let center = [(lower[0] + upper[0]) / 2.0, (lower[1] + upper[1]) / 2.0];
    let half = [(upper[0] - lower[0]) / 2.0, (upper[1] - lower[1]) / 2.0];
    let py = y as f32 + 0.5 - e[1];
    let k = std::f32::consts::FRAC_1_SQRT_2 / sigma;
    if half[0] <= half[1] {
        // Sampled down the box: the samples and their weights are the row's.
        let ratio = if corner[0] == corner[1] {
            1.0
        } else {
            corner[0] / corner[1]
        };
        let samples = shadow_samples(py - center[1], half[1], half[1] - corner[1], sigma);
        out.fill(0.0);
        for (y, weight) in samples.into_iter().flatten() {
            let delta = (half[1] - corner[1] - y.abs()).min(0.0);
            let curved = half[0] - corner[0] + (corner[1] * corner[1] - delta * delta).max(0.0).sqrt() * ratio;
            for (i, o) in out.iter_mut().enumerate() {
                let x = (x0 + i) as f32 + 0.5 - e[0] - center[0];
                let lo = 0.5 + 0.5 * erf((x - curved) * k);
                let hi = 0.5 + 0.5 * erf((x + curved) * k);
                *o += (hi - lo) * weight;
            }
        }
        return;
    }
    // Sampled along it: where the whole blur is by its straight sides, every pixel of the row has the same.
    let flat = half[0] - corner[0];
    let straight = (SHADOW_OUTER_WEIGHT + SHADOW_INNER_WEIGHT) + SHADOW_INNER_WEIGHT + SHADOW_OUTER_WEIGHT;
    let swapped = [
        corner[1],
        corner[0],
        if corner[0] == corner[1] {
            1.0
        } else {
            corner[1] / corner[0]
        },
    ];
    let mut middle = None;
    let step = (3.0 * sigma - -3.0 * sigma) / 4.0;
    let first = -3.0 * sigma + step * 0.5;
    let at = [first, first + step, first + step + step, first + step + step + step];
    for (i, o) in out.iter_mut().enumerate() {
        let px = (x0 + i) as f32 + 0.5 - e[0];
        let along = px - center[0];
        let whole = along - half[0] <= -3.0 * sigma && along + half[0] >= 3.0 * sigma;
        *o = if whole && at.iter().all(|y| (along - y).abs() <= flat) {
            *middle.get_or_insert_with(|| {
                rounded_box_shadow_x(py - center[1], 0.0, sigma, swapped, [half[1], half[0]]) * straight
            })
        } else {
            rounded_box_shadow(lower, upper, [px, py], sigma, corner)
        };
    }
}
}

by_level! {
/// Blends a linear or radial gradient that neither repeats nor has a tile over `row`, pixels `x0..` of row `y`, drawn
/// moved by `e` alone and faded by `alpha`: what [`super::gradient::Gradient::color`] and
/// [`super::blend`] do.
pub(super) fn mix_gradient(row: &mut [[f32; 4]], g: &Gradient<'_>, from: (usize, usize), e: [f32; 2], alpha: f32) {
    let (x0, y) = from;
    let py = y as f32 + 0.5 - e[1];
    match g.shape {
        Shape::Linear { start, k } => {
            let down = (py - start[1]) * k[1];
            mix_ramp(row, &g.ramp, x0, e[0], alpha, |px| (px - start[0]) * k[0] + down);
        }
        Shape::Radial { center, inverse } => {
            let v = (py - center[1]) * inverse[1];
            mix_ramp(row, &g.ramp, x0, e[0], alpha, |px| {
                let u = (px - center[0]) * inverse[0];
                (u * u + v * v).sqrt()
            });
        }
        Shape::Conic { .. } => unreachable!("only linear and radial gradients are drawn by the row"),
    }
}
}

/// The stops that all of `ts` are between, past the first and up to the second.
#[inline(always)]
fn within<'a>(ramp: &'a [Ramp], ts: &[f32; 8]) -> Option<&'a [Ramp; 2]> {
    let near = windows::<_, 2>(ramp).find(|[_, b]| ts[0] <= b.offset)?;
    let mut all = true;
    for t in ts {
        all &= *t > near[0].offset && *t <= near[1].offset;
    }
    all.then_some(near)
}

/// Blends the colors of `ramp` over `row`, pixels `x0..` moved by `ex`, `t` finding how far along it a pixel's center is.
#[inline(always)]
fn mix_ramp(row: &mut [[f32; 4]], ramp: &[Ramp], x0: usize, ex: f32, alpha: f32, t: impl Fn(f32) -> f32) {
    const N: usize = 8;
    const FLAT: [f32; 4] = [0.0; 4];
    let last = ramp.len() - 1;
    // The stretch between stops the pixel before was in, which the next is mostly in too.
    let mut k = 0;
    let mut find = |t: f32| {
        if t <= ramp[0].offset {
            return (&ramp[0].color, &FLAT, 0.0);
        }
        // Past every stop, as one that isn't a number is, it's the last's.
        while k < last && (t > ramp[k + 1].offset || t.is_nan()) {
            k += 1;
        }
        while k > 0 && t <= ramp[k].offset {
            k -= 1;
        }
        match k == last {
            true => (&ramp[last].color, &FLAT, 0.0),
            false => (&ramp[k].color, &ramp[k].slope, t - ramp[k].offset),
        }
    };
    let (chunks, rest) = row.as_chunks_mut::<N>();
    for (chunk, row) in chunks.iter_mut().enumerate() {
        let ts: [f32; N] = std::array::from_fn(|i| t((x0 + chunk * N + i) as f32 + 0.5 - ex));
        // All between two stops, as most are.
        if let Some([a, b]) = within(ramp, &ts) {
            let (c, s): ([f32; 8], [f32; 8]) = (
                std::array::from_fn(|i| a.color[i % 4]),
                std::array::from_fn(|i| a.slope[i % 4]),
            );
            debug_assert!(a.offset <= b.offset);
            for (d, t) in row.as_chunks_mut::<2>().0.iter_mut().zip(ts.as_chunks::<2>().0) {
                let by = [t[0], t[0], t[0], t[0], t[1], t[1], t[1], t[1]];
                blend2(d, std::array::from_fn(|i| c[i] + s[i] * (by[i] - a.offset)), alpha);
            }
            continue;
        }
        for (d, t) in row.as_chunks_mut::<2>().0.iter_mut().zip(ts.as_chunks::<2>().0) {
            let (c0, s0, d0) = find(t[0]);
            let (c1, s1, d1) = find(t[1]);
            let c = [c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3]];
            let s = [s0[0], s0[1], s0[2], s0[3], s1[0], s1[1], s1[2], s1[3]];
            let by = [d0, d0, d0, d0, d1, d1, d1, d1];
            blend2(d, std::array::from_fn(|i| c[i] + s[i] * by[i]), alpha);
        }
    }
    let done = x0 + chunks.len() * N;
    for (i, d) in rest.iter_mut().enumerate() {
        let (c, s, by) = find(t((done + i) as f32 + 0.5 - ex));
        blend(d, std::array::from_fn(|i| c[i] + s[i] * by), alpha);
    }
}

by_level! {
/// Blends `rgba`, a texel for each pixel, times `tint`, over `row`, faded by `alpha`.
pub(super) fn mix_texels(row: &mut [[f32; 4]], rgba: &[u8], tint: [f32; 4], alpha: f32) {
    let tint2: [f32; 8] = std::array::from_fn(|i| tint[i % 4]);
    let (pairs, rest) = row.as_chunks_mut::<2>();
    let (texels, texels_rest) = rgba.as_chunks::<8>();
    for (d, s) in pairs.iter_mut().zip(texels) {
        let c: [f32; 8] = std::array::from_fn(|i| f32::from(s[i]) / 255.0 * tint2[i]);
        blend2(d, c, alpha);
    }
    for (d, s) in rest.iter_mut().zip(texels_rest.as_chunks::<4>().0) {
        blend(d, std::array::from_fn(|k| f32::from(s[k]) / 255.0 * tint[k]), alpha);
    }
}
}

/// [`super::blend`] of two pixels.
#[inline(always)]
fn blend2(d: &mut [[f32; 4]; 2], c: [f32; 8], cov: f32) {
    let a = [c[3], c[3], c[3], c[3], c[7], c[7], c[7], c[7]];
    let d = d.as_flattened_mut();
    for i in 0..8 {
        d[i] = c[i] * cov + d[i] * (1.0 - a[i] * cov);
    }
}

by_level! {
/// Blends an image over `row`, times `tint`, faded by `alpha`. `at` has each pixel's texel and how far it is toward the next
/// ([`Between`]), and it's `fy` of the way from texels `top` to those under them, `bottom`.
pub(super) fn mix_between(
    row: &mut [[f32; 4]],
    at: &[(u32, f32)],
    rows: [&[[f32; 4]]; 2],
    fy: f32,
    tint: [f32; 4],
    alpha: f32,
) {
    let [top, bottom] = rows;
    let four = |row: &[[f32; 4]], [i, j]: [usize; 2]| -> ([f32; 8], [f32; 8]) {
        let (p, q) = (&row[i..i + 2], &row[j..j + 2]);
        let pair = |a: [f32; 4], b: [f32; 4]| [a[0], a[1], a[2], a[3], b[0], b[1], b[2], b[3]];
        (pair(p[0], q[0]), pair(p[1], q[1]))
    };
    let tint2: [f32; 8] = std::array::from_fn(|i| tint[i % 4]);
    let (pairs, rest) = row.as_chunks_mut::<2>();
    let (at2, at_rest) = at.as_chunks::<2>();
    for (d, [(i, f), (j, g)]) in pairs.iter_mut().zip(at2) {
        let both = [*i as usize, *j as usize];
        let fx = [*f, *f, *f, *f, *g, *g, *g, *g];
        let ((a, b), (p, q)) = (four(top, both), four(bottom, both));
        let mut c = [0.0; 8];
        for k in 0..8 {
            let top = a[k] * (1.0 - fx[k]) + b[k] * fx[k];
            let bottom = p[k] * (1.0 - fx[k]) + q[k] * fx[k];
            c[k] = (top * (1.0 - fy) + bottom * fy) * tint2[k];
        }
        blend2(d, c, alpha);
    }
    for (d, &(i, fx)) in rest.iter_mut().zip(at_rest) {
        let i = i as usize;
        let c = std::array::from_fn(|k| {
            let up = top[i][k] * (1.0 - fx) + top[i + 1][k] * fx;
            let down = bottom[i][k] * (1.0 - fx) + bottom[i + 1][k] * fx;
            (up * (1.0 - fy) + down * fy) * tint[k]
        });
        blend(d, c, alpha);
    }
}
}

by_level! {
/// Makes all of `row` `c`.
pub(super) fn fill(row: &mut [[f32; 4]], c: [f32; 4]) {
    row.fill(c);
}

/// [`mix_mask`] where the clips cover each pixel as `clip` has it.
pub(super) fn mix_clipped(row: &mut [[f32; 4]], cov: &[f32], clip: &[f32], c: [f32; 4], alpha: f32) {
    for ((d, v), clip) in row.iter_mut().zip(cov).zip(clip) {
        let v = v * alpha * clip;
        if v > 0.0 {
            blend(d, c, v);
        }
    }
}

/// [`mix_layer`] of a layer shown by a mask's row `mask`, as strong as `opacity`: how it's read is `by`, the space it blends
/// in first and whether it's turned round last.
pub(super) fn mix_masked(row: &mut [[f32; 4]], top: &[[f32; 4]], mask: &[[f32; 4]], by: (Blend, MaskBy, bool), opacity: f32) {
    let (space, by, inverted) = by;
    for ((d, s), m) in row.iter_mut().zip(top).zip(mask) {
        if shows(s) {
            let shown = mask_value(space.encoded(*m), by);
            let shown = if inverted { 1.0 - shown } else { shown };
            blend(d, *s, opacity * shown);
        }
    }
}

/// [`bilinear`] of `mask`, a clip's with its top-left texel at `at`, at pixels `x0..` of row `y` seen through `xf`.
pub(super) fn mask_row(mask: &GlyphMask, at: [f32; 2], xf: &Xf, y: usize, x0: usize, out: &mut [f32]) {
    for (x, o) in (x0..).zip(out) {
        let [lx, ly] = local(xf, x, y);
        *o = bilinear(mask, lx - at[0] - 0.5, ly - at[1] - 0.5);
    }
}

/// A filter's shadow under what casts it, into `out`: `cur`'s row run through `m`, over `from`'s run through `shadow`, which
/// starts at pixel `at`. What casts it is left out where it's the shadow `only`.
pub(super) fn cast_row(
    out: &mut [[f32; 4]],
    cur: &[[f32; 4]],
    from: &[[f32; 4]],
    at: usize,
    by: (&[f32; 16], Option<&[f32; 16]>, bool),
) {
    let (shadow, m, only) = by;
    out.fill([0.0; 4]);
    for (d, s) in out[at..].iter_mut().zip(from) {
        if s[3] > 0.0 {
            blend(d, crate::paint::apply_matrix(shadow, *s), 1.0);
        }
    }
    match (only, m) {
        (true, _) => {}
        (_, Some(m)) => {
            for (d, c) in out.iter_mut().zip(cur) {
                blend(d, crate::paint::apply_matrix(m, *c), 1.0);
            }
        }
        (_, None) => {
            for (d, c) in out.iter_mut().zip(cur) {
                blend(d, *c, 1.0);
            }
        }
    }
}

/// [`blend`] of one color over `row`, covered `cov`.
pub(super) fn mix_flat(row: &mut [[f32; 4]], c: [f32; 4], cov: f32) {
    // Two pixels at a time from where two are 32 bytes the processor reads and writes at once.
    let odd = usize::from(row.as_ptr().addr() & 16 != 0).min(row.len());
    let (first, row) = row.split_at_mut(odd);
    for d in first {
        blend(d, c, cov);
    }
    span::blend_all(row, c, cov);
}

/// [`blend`] of `c` over `row`, as much as `cov` has for each pixel, faded by `alpha`.
pub(super) fn mix_mask(row: &mut [[f32; 4]], cov: &[f32], c: [f32; 4], alpha: f32) {
    let put = |d: &mut [f32; 4], v: f32| {
        if v > 0.0 {
            // `put`'s coverage, the clips' being 1.
            let v = v * alpha;
            if v > 0.0 {
                blend(d, c, v);
            }
        }
    };
    // Four pixels at a time, passing over four the mask covers nothing of, as much of a shape's box is.
    let (row4, row_rest) = row.as_chunks_mut::<4>();
    let (cov4, cov_rest) = cov.as_chunks::<4>();
    for (d, v) in row4.iter_mut().zip(cov4) {
        if (v[0] > 0.0) | (v[1] > 0.0) | (v[2] > 0.0) | (v[3] > 0.0) {
            for (d, &v) in d.iter_mut().zip(v) {
                put(d, v);
            }
        }
    }
    for (d, &v) in row_rest.iter_mut().zip(cov_rest) {
        put(d, v);
    }
}

/// [`blend`] of a layer's row `top` over `row`, where it shows, as strong as `opacity`.
pub(super) fn mix_layer(row: &mut [[f32; 4]], top: &[[f32; 4]], opacity: f32) {
    for (d, s) in row.iter_mut().zip(top) {
        if shows(s) {
            blend(d, *s, opacity);
        }
    }
}

/// [`mix_layer`] of a layer that `mode` mixes with what's under it, where neither blends linearly.
pub(super) fn mix_blended(row: &mut [[f32; 4]], top: &[[f32; 4]], mode: BlendMode, opacity: f32) {
    // A sum is of the layer as faded as it is, not a sum that's faded.
    let (fade, cov) = match mode {
        BlendMode::PlusLighter => (opacity, 1.0),
        _ => (1.0, opacity),
    };
    for (d, s) in row.iter_mut().zip(top) {
        if shows(s) {
            let mixed = mix::mixed(mode, *d, s.map(|c| c * fade));
            blend(d, mixed, cov);
        }
    }
}

/// [`blend`] of a filtered layer's row `top` over `row`, run through `m`, as strong as `alpha`, which isn't 0.
pub(super) fn mix_filtered(row: &mut [[f32; 4]], top: &[[f32; 4]], m: &[f32; 16], alpha: f32) {
    for (d, s) in row.iter_mut().zip(top) {
        let c = crate::paint::apply_matrix(m, *s);
        if c[3] > 0.0 {
            blend(d, c, alpha);
        }
    }
}

/// [`super::coverage`] of pixels `x0..` of row `y` by `s`, whose corners are circles, into `out`, through `xf`, which
/// turns or scales but isn't in perspective: what [`edge`] and [`affine_edge_coverage`] branch on is picked.
pub(super) fn turned_row(s: &RRect, xf: &Xf, y: usize, x0: usize, out: &mut [f32]) {
    let (r, i) = (s.rect, xf.inv);
    let (hw, hh) = (r.w / 2.0, r.h / 2.0);
    let middle = [r.x + hw, r.y + hh];
    let radii = s.radii.map(|radius| radius.min(hw.min(hh)));
    let py = y as f32 + 0.5;
    for (x, o) in (x0..).zip(out) {
        let [lx, ly] = vector::apply(&i, [x as f32 + 0.5, py]);
        let (px, py) = (lx - middle[0], ly - middle[1]);
        let (left, top) = (px < 0.0, py < 0.0);
        let upper = if left { radii[0] } else { radii[1] };
        let lower = if left { radii[3] } else { radii[2] };
        let radius = if top { upper } else { lower };
        let (qx, qy) = (px.abs() - hw + radius, py.abs() - hh + radius);
        let (sx, sy) = (if left { -1.0 } else { 1.0 }, if top { -1.0 } else { 1.0 });
        let corner = (qx > 0.0) & (qy > 0.0);
        let l = (qx * qx + qy * qy).sqrt();
        let d = if corner { l - radius } else { qx.max(qy) - radius };
        let side = qx > qy;
        let nx = if corner { sx * qx / l } else if side { sx } else { 0.0 };
        let ny = if corner { sy * qy / l } else if side { 0.0 } else { sy };
        let g = [i[0] * nx + i[1] * ny, i[2] * nx + i[3] * ny];
        let len2 = g[0] * g[0] + g[1] * g[1];
        let k = 1.0 / len2.sqrt();
        let cov = edge_coverage_picked(d * k, (g[0] * k).abs(), (g[1] * k).abs());
        *o = if len2 <= 0.0 { 0.0 } else { cov };
    }
}
}

/// Each pixel's texel to the left and how far past its center it is, and the rows of texels over and under them.
type BetweenRows<'a> = (&'a [(u32, f32)], [&'a [[f32; 4]]; 2]);

/// An image's texels by the row, for rows of pixels that blend between two of them: the two last used, and where between
/// texels each pixel of a row is, the same for all rows.
pub(super) struct Between {
    rows: [(Option<i64>, Vec<[f32; 4]>); 2],
    /// Each pixel's texel to the left, from `first`, and how far past its center it is.
    at: Vec<(u32, f32)>,
    first: i64,
    /// How many texels of a row the pixels are between.
    len: i64,
}

impl Between {
    /// For pixels `at` along the image, in texels from the first one's center. None where the pixels are between so many
    /// more texels than there are pixels that reading them all isn't worth it.
    pub(super) fn new(at: impl Iterator<Item = f32> + Clone) -> Option<Between> {
        let (least, most) = at
            .clone()
            .fold((f32::INFINITY, f32::NEG_INFINITY), |(a, b), x| (a.min(x), b.max(x)));
        let pixels = at.clone().count() as i64;
        if !(least > -EXACT_LIMIT && most < EXACT_LIMIT) {
            return None;
        }
        let first = least.floor() as i64;
        let len = most.floor() as i64 - first + 2;
        (len <= 4 * pixels + 2).then(|| Between {
            rows: Default::default(),
            at: at.map(|x| ((x.floor() as i64 - first) as u32, x - x.floor())).collect(),
            first,
            len,
        })
    }

    /// Where pixels `run` are between texels, and rows `y` and the next of them, a texel of which `fetch` reads.
    pub(super) fn rows(&mut self, run: Range<usize>, y: i64, fetch: impl Fn(i64, i64) -> [f32; 4]) -> BetweenRows<'_> {
        if self.rows[0].0 != Some(y) {
            self.rows.swap(0, 1);
        }
        for ((is, row), y) in self.rows.iter_mut().zip(y..) {
            if *is != Some(y) {
                row.clear();
                row.extend((0..self.len).map(|i| fetch(self.first + i, y)));
                *is = Some(y);
            }
        }
        (&self.at[run], [&self.rows[0].1, &self.rows[1].1])
    }
}
