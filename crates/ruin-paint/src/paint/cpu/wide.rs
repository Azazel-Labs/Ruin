//! The busiest loops over pixels, written a few pixels at a time, so that the compiler does them side by side with
//! whatever the processor it builds for has. Each pixel comes out as the renderer's one pixel at a time makes it, bit for
//! bit: the same operations in the same order.

use super::gradient::{Gradient, Ramp, Shape};
use super::span::EXACT_LIMIT;
use super::*;

/// How many pixels a blur's row works out together.
const TOGETHER: usize = 8;

/// Every `N` in a row of `src`.
fn windows<T, const N: usize>(src: &[T]) -> impl Iterator<Item = &[T; N]> {
    src.windows(N).map(|s| s.first_chunk().expect("a window's length"))
}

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

/// `weights` summed over the rows `row(0)`, `row(1)` and so on, one for each, into `out`, and divided by `total`.
pub(super) fn blur_down<'a>(row: impl Fn(usize) -> &'a [[f32; 4]], weights: &[f32], total: f32, out: &mut [[f32; 4]]) {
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

/// Blends a linear or radial gradient that neither repeats nor has a tile over `row`, pixels `x0..` of row `y`, drawn
/// moved by `e` alone and faded by `alpha`: what [`super::gradient::Gradient::color`] and
/// [`super::blend`] do.
pub(super) fn mix_gradient(row: &mut [[f32; 4]], g: &Gradient<'_>, (x0, y): (usize, usize), e: [f32; 2], alpha: f32) {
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

/// [`super::blend`] of two pixels.
#[inline(always)]
fn blend2(d: &mut [[f32; 4]; 2], c: [f32; 8], cov: f32) {
    let a = [c[3], c[3], c[3], c[3], c[7], c[7], c[7], c[7]];
    let d = d.as_flattened_mut();
    for i in 0..8 {
        d[i] = c[i] * cov + d[i] * (1.0 - a[i] * cov);
    }
}

/// Blends an image over `row`, times `tint`, faded by `alpha`. `at` has each pixel's texel and how far it is toward the next
/// ([`Between`]), and it's `fy` of the way from texels `top` to those under them, `bottom`.
pub(super) fn mix_between(
    row: &mut [[f32; 4]],
    at: &[(u32, f32)],
    [top, bottom]: [&[[f32; 4]]; 2],
    fy: f32,
    tint: [f32; 4],
    alpha: f32,
) {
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
