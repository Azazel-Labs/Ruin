//! A filter's blur on the CPU: a Gaussian's taps summed along x, then along y, as the GPU's two passes do. One that
//! reaches far has hundreds of taps for each pixel. Its sums slide along instead ([`Slide`]), which takes the same work
//! however far it reaches.

use super::*;
use crate::paint::filter::{blur_reach, blur_weight};

impl Raster {
    /// `px` blurred by `sigma`, along x then y, in a layer of its own; `px`'s memory is kept for the next. Only what's in
    /// `from` is read, which holds every pixel of `px` near enough to matter that isn't transparent, and only `to` is
    /// worked out, which is no further from it than the blur reaches: what `px` had outside is left there. Only channels
    /// from `FIRST` on are blurred; the rest come out transparent.
    pub(crate) fn blurred<const FIRST: usize>(
        &mut self,
        (px, written): spare::Memory,
        sigma: f32,
        from: Region,
        to: Region,
    ) -> spare::Memory {
        let r = blur_reach(sigma) as i32;
        if r == 0 || from.area() == 0 || to.area() == 0 {
            return (px, written);
        }
        if r >= LONG_BLUR {
            return self.long_blurred::<FIRST>((px, written), &Slide::new(sigma, r), from, to);
        }
        let weights: Vec<f32> = (-r..=r).map(|i| blur_weight(i, sigma)).collect();
        let total: f32 = weights.iter().sum();
        let w = self.w;
        // Each pass writes every pixel it reads after, so `across` needn't be cleared first.
        let (mut across, across_written) = self.scratch();
        let r = r as usize;
        // Rows are blurred apart from one another, on the renderer's threads when there's enough to share: each
        // row's sums are the same however they're split. A small blur (a badge's shadow) stays on this thread, as
        // handing it out costs more than it saves.
        let wide = to.x1 - to.x0;
        let row = wide * weights.len().min(from.x1 - from.x0);
        let pool = self.pool_for(row * (from.y1 - from.y0));
        let jobs = threads(&pool);
        // Each thread's row of `px`, transparent outside `from`, as far as the blur reaches past `to`: whole, or its alpha
        // alone.
        let mut workers = vec![(Vec::<[f32; 4]>::new(), Vec::<f32>::new()); jobs.threads().max(1)];
        let mut rows: Vec<&mut [[f32; 4]]> = across[from.y0 * w..from.y1 * w].chunks_mut(w).collect();
        crate::jobs::split(
            jobs,
            &mut rows,
            &mut workers,
            (BLUR_RUN / row).max(1),
            |(whole, alpha), start, run| {
                for (j, out) in run.iter_mut().enumerate() {
                    let y = from.y0 + start + j;
                    let out = &mut out[to.x0..to.x1];
                    // What's near enough to matter, and where it goes in a row that starts `r` before `to`.
                    let a = from.x0.max(to.x0.saturating_sub(r)).min(to.x1 + r);
                    let b = from.x1.min(to.x1 + r).max(a);
                    let near = &px[y * w + a..y * w + b];
                    let at = a + r - to.x0;
                    if FIRST == 3 {
                        alpha.clear();
                        alpha.resize(wide + 2 * r, 0.0);
                        for (d, s) in alpha[at..].iter_mut().zip(near) {
                            *d = s[3];
                        }
                        wide::blur_alpha(alpha, &weights, total, out);
                    } else {
                        whole.clear();
                        whole.resize(wide + 2 * r, [0.0; 4]);
                        whole[at..at + near.len()].copy_from_slice(near);
                        wide::blur_across(whole, &weights, total, out);
                    }
                }
            },
        );
        drop(rows);
        let row = wide * weights.len().min(from.y1 - from.y0);
        let pool = self.pool_for(row * (to.y1 - to.y0));
        let jobs = threads(&pool);
        let mut down = px;
        let mut rows: Vec<&mut [[f32; 4]]> = down[to.y0 * w..to.y1 * w].chunks_mut(w).collect();
        crate::jobs::split(
            jobs,
            &mut rows,
            &mut workers,
            (BLUR_RUN / row).max(1),
            |_, start, run| {
                for (j, row) in run.iter_mut().enumerate() {
                    let y = to.y0 + start + j;
                    // The rows in `from`, as the rest are transparent and add nothing.
                    let (a, b) = (from.y0.max(y.saturating_sub(r)), from.y1.min(y + r + 1));
                    let weights = if a < b { &weights[a + r - y..b + r - y] } else { &[] };
                    let across = |i: usize| &across[(a + i) * w + to.x0..(a + i) * w + to.x1];
                    wide::blur_down(across, weights, total, &mut row[to.x0..to.x1]);
                }
            },
        );
        drop(rows);
        let held = Region {
            y0: from.y0,
            y1: from.y1,
            ..to
        };
        self.give((across, spare::add(across_written, held)));
        (down, spare::add(written, to))
    }

    /// [`Raster::blurred`] for a blur that reaches far, whose sums slide along each row, and then along each column.
    fn long_blurred<const FIRST: usize>(
        &mut self,
        (mut px, written): spare::Memory,
        slide: &Slide,
        from: Region,
        to: Region,
    ) -> spare::Memory {
        let w = self.w;
        let (wide, rows) = (to.x1 - to.x0, from.y1 - from.y0);
        let high = to.y1 - to.y0;
        let along = |a: usize, b: usize| a as isize - b as isize;
        // A step takes about what this many taps do.
        const STEP: usize = 64;
        let (row, column) = (wide * STEP, high * STEP);
        let pool = self.pool_for(row * rows.max(high));
        let jobs = threads(&pool);
        let mut workers = vec![Vec::new(); jobs.threads().max(1)];
        let mut across = vec![[0.0f32; 4]; wide * rows];
        let mut lines: Vec<&mut [[f32; 4]]> = across.chunks_mut(wide).collect();
        crate::jobs::split(
            jobs,
            &mut lines,
            &mut workers,
            (BLUR_RUN / row).max(1),
            |_, start, run| {
                for (j, out) in run.iter_mut().enumerate() {
                    let at = (from.y0 + start + j) * w;
                    slide.run::<FIRST>(&px[at + from.x0..at + from.x1], along(to.x0, from.x0), out);
                }
            },
        );
        // A line for each column, so that each slides apart from the others.
        let mut down = vec![[0.0f32; 4]; wide * high];
        let mut lines: Vec<&mut [[f32; 4]]> = down.chunks_mut(high).collect();
        crate::jobs::split(
            jobs,
            &mut lines,
            &mut workers,
            (BLUR_RUN / column).max(1),
            |columns, start, run| {
                for (b, block) in run.chunks_mut(BLOCK).enumerate() {
                    let x = start + b * BLOCK;
                    columns.clear();
                    columns.resize(rows * block.len(), [0.0f32; 4]);
                    for (y, row) in across.chunks(wide).enumerate() {
                        for (k, s) in row[x..x + block.len()].iter().enumerate() {
                            columns[k * rows + y] = *s;
                        }
                    }
                    for (src, out) in columns.chunks(rows).zip(block) {
                        slide.run::<FIRST>(src, along(to.y0, from.y0), out);
                    }
                }
            },
        );
        let mut lines: Vec<&mut [[f32; 4]]> = px[to.y0 * w..to.y1 * w].chunks_mut(w).collect();
        crate::jobs::split(jobs, &mut lines, &mut workers, BLOCK, |_, start, run| {
            for (b, block) in run.chunks_mut(BLOCK).enumerate() {
                let y = start + b * BLOCK;
                for (x, column) in down.chunks(high).enumerate() {
                    for (row, v) in block.iter_mut().zip(&column[y..]) {
                        row[to.x0 + x] = *v;
                    }
                }
            }
        });
        drop(lines);
        (px, spare::add(written, to))
    }

    /// The renderer's threads, when a pass that takes `work` taps is worth sharing across them.
    fn pool_for(&self, work: usize) -> Option<crate::jobs::Pool> {
        self.jobs.clone().filter(|_| work >= BLUR_SPLIT)
    }
}

/// The threads of `pool`, or this one alone.
fn threads(pool: &Option<crate::jobs::Pool>) -> &dyn crate::jobs::Jobs {
    match pool {
        Some(p) => &**p,
        None => &crate::jobs::Serial,
    }
}

/// How many taps' sums a blur's pass takes, at the least, to be shared across threads: a card's shadow (heroes'
/// at 1x, from 11 million) or a page's backdrop, not a small badge's (decoration's, all under 7 million), which
/// waking the threads costs more than it saves.
const BLUR_SPLIT: usize = 1 << 23;

/// About how many taps' sums a thread is given of a shared blur's pass, at the least.
const BLUR_RUN: usize = 1 << 20;

/// From how far on a blur's sums slide ([`Slide`]): one of more than 85 pixels, past what cards and glows have.
const LONG_BLUR: i32 = 256;

/// How many columns are gathered at a time, for the cache's sake.
const BLOCK: usize = 16;

/// How many cosines a blur's weights are a sum of, besides the constant.
const WAVES: usize = 5;

/// A blur's weights as a sum of a few cosines, each of which can be summed over a pixel's taps from the sum at the pixel
/// before: turned by a step, less what's left behind, and what's come into reach. A Gaussian repeated every `period` pixels
/// is exactly such a sum (Poisson's), its cosines smaller and smaller, and with the period this long the next one over
/// adds next to nothing within reach. The result is within a 25,000th of the taps' own, a tenth of a step of 8 bits.
struct Slide {
    reach: isize,
    /// For each cosine: what turns its sum by a pixel, what's taken off it for a pixel left behind, and what's added for
    /// one come into reach. Complex numbers, the last two as big as the cosine is.
    waves: [[[f64; 2]; 3]; WAVES],
    /// The sum of all the weights.
    total: f64,
}

impl Slide {
    fn new(sigma: f32, reach: i32) -> Slide {
        // Past this every weight in reach is 1.
        let sigma = f64::from(sigma.min(1e6));
        let period = f64::from(reach) + 4.6 * sigma;
        let r = f64::from(reach);
        let mut total = 2.0 * r + 1.0;
        let waves = std::array::from_fn(|k| {
            let step = std::f64::consts::TAU * (k + 1) as f64 / period;
            let size = 2.0 * (-0.5 * (step * sigma).powi(2)).exp();
            // The sum of cos(i step) for i from -r to r.
            total += size * ((r + 0.5) * step).sin() / (0.5 * step).sin();
            let turn = |by: f64, size: f64| [size * (by * step).cos(), size * (by * step).sin()];
            [turn(-1.0, 1.0), turn(-r - 1.0, size), turn(r, size)]
        });
        Slide {
            reach: reach as isize,
            waves,
            total,
        }
    }

    /// `src` blurred into `out`, whose first pixel is `start` from `src`'s first. It slides from before all of `src`
    /// each time, so a pixel comes out the same whatever else is asked for.
    fn run<const FIRST: usize>(&self, src: &[[f32; 4]], start: isize, out: &mut [[f32; 4]]) {
        let at = |i: isize| usize::try_from(i).ok().and_then(|i| src.get(i));
        let mut flat = [0.0f64; 4];
        let mut sums = [[[0.0f64; 4]; 2]; WAVES];
        for p in -self.reach..start + out.len() as isize {
            let ahead = at(p + self.reach).map_or([0.0; 4], |v| v.map(f64::from));
            let behind = at(p - self.reach - 1).map_or([0.0; 4], |v| v.map(f64::from));
            for c in FIRST..4 {
                flat[c] += ahead[c] - behind[c];
            }
            for ([re, im], [turn, less, more]) in sums.iter_mut().zip(&self.waves) {
                for c in FIRST..4 {
                    let (x, y) = (re[c], im[c]);
                    re[c] = turn[0] * x - turn[1] * y - less[0] * behind[c] + more[0] * ahead[c];
                    im[c] = turn[0] * y + turn[1] * x - less[1] * behind[c] + more[1] * ahead[c];
                }
            }
            let Some(out) = usize::try_from(p - start).ok().and_then(|i| out.get_mut(i)) else {
                continue;
            };
            for c in FIRST..4 {
                let v = (flat[c] + sums.iter().map(|s| s[0][c]).sum::<f64>()) / self.total;
                // What rounding leaves of nothing is nothing.
                out[c] = if v.abs() < 1e-9 { 0.0 } else { v as f32 };
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A blur of several pixels at a time is each pixel's taps summed one after another, to the last bit, whatever part of
    /// the page is read and worked out.
    #[test]
    fn blurs_are_each_pixels_taps() {
        let mut seed = 11u32;
        let mut below = |n: u32| {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (seed >> 8) % n
        };
        let (w, h) = (90, 60);
        for round in 0..60 {
            let sigma = [0.4, 1.0, 2.3, 7.0, 15.0][round % 5];
            let r = blur_reach(sigma) as usize;
            let px: Vec<[f32; 4]> = (0..w * h)
                .map(|_| {
                    let a = below(256) as f32 / 255.0;
                    [a * 0.3, a * below(256) as f32 / 255.0, a, a]
                })
                .collect();
            let (x0, y0) = (below(70) as usize, below(50) as usize);
            let from = Region {
                x0,
                y0,
                x1: x0 + 1 + below((w - x0) as u32) as usize,
                y1: y0 + 1 + below((h - y0) as u32) as usize,
            };
            let to = from.grown(below(r as u32 + 1) as f32, w, h);
            let weights: Vec<f32> = (-(r as i32)..=r as i32).map(|i| blur_weight(i, sigma)).collect();
            let total: f32 = weights.iter().sum();
            // Sums the taps in `lo..hi` of a line `at` reads.
            let sum = |p: usize, lo: usize, hi: usize, at: &dyn Fn(usize) -> [f32; 4]| {
                let mut acc = [0.0f32; 4];
                for (k, wt) in weights.iter().enumerate() {
                    if (lo..hi).contains(&(p + k).wrapping_sub(r)) {
                        let s = at(p + k - r);
                        for c in 0..4 {
                            acc[c] += wt * s[c];
                        }
                    }
                }
                acc.map(|v| v / total)
            };
            let mut across = vec![[0.0; 4]; w * h];
            for y in from.y0..from.y1 {
                for x in to.x0..to.x1 {
                    across[y * w + x] = sum(x, from.x0, from.x1, &|x| px[y * w + x]);
                }
            }
            let mut raster = Raster::default();
            raster.start(w, h, Color::rgba(0.0, 0.0, 0.0, 0.0), Region::all(w, h));
            let whole = raster.blurred::<0>((px.clone(), Default::default()), sigma, from, to).0;
            let alpha = raster.blurred::<3>((px.clone(), Default::default()), sigma, from, to).0;
            for y in to.y0..to.y1 {
                for x in to.x0..to.x1 {
                    let want = sum(y, from.y0, from.y1, &|y| across[y * w + x]);
                    let i = y * w + x;
                    assert_eq!(whole[i], want, "blur {sigma} at ({x}, {y}), {from:?} to {to:?}");
                    assert_eq!(alpha[i], [0.0, 0.0, 0.0, want[3]], "alpha, blur {sigma} at ({x}, {y})");
                }
            }
        }
    }

    /// Sums that slide come to what the taps summed one by one do, however far the blur reaches, wherever they start.
    #[test]
    fn sliding_sums_are_the_taps_sums() {
        let mut seed = 7u32;
        let mut next = || {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (seed >> 24) as f32 / 255.0
        };
        for sigma in [85.4, 133.3, 170.7, 400.0, 1e6, f32::INFINITY] {
            let r = blur_reach(sigma) as i32;
            assert!(r >= LONG_BLUR);
            let slide = Slide::new(sigma, r);
            let weights: Vec<f64> = (-r..=r).map(|i| f64::from(blur_weight(i, sigma))).collect();
            let total: f64 = weights.iter().sum();
            for n in [1, 40, 1100] {
                // Noise, then a hard edge, whose blur is off the most.
                let src: Vec<[f32; 4]> = (0..n)
                    .map(|i| {
                        let v = if i * 2 < n { next() } else { 1.0 };
                        [0.0, v * 0.5, v, v]
                    })
                    .collect();
                let start = -(r as isize);
                let mut out = vec![[0.0; 4]; n + 2 * r as usize];
                slide.run::<0>(&src, start, &mut out);
                for (i, got) in out.iter().enumerate().step_by(29) {
                    let p = start + i as isize;
                    let at = |t: i32| src.get(usize::try_from(p + t as isize).ok()?).map(|v| f64::from(v[3]));
                    let taps = (-r..=r).zip(&weights).filter_map(|(t, w)| Some(w * at(t)?));
                    let want = taps.sum::<f64>() / total;
                    let off = (f64::from(got[3]) - want).abs();
                    assert!(off < 4e-5, "blur {sigma}, {n} pixels, at {p}: {} for {want}", got[3]);
                    assert!(got[0] == 0.0 && got[2] == got[3] && (got[1] - got[3] * 0.5).abs() < 1e-6);
                }
                // Asked for a part of it alone, that part is the same.
                let mut part = vec![[0.0; 4]; 20];
                slide.run::<0>(&src, start + 90, &mut part);
                assert!(part == out[90..110]);
                let mut alpha = vec![[0.0; 4]; 20];
                slide.run::<3>(&src, start + 90, &mut alpha);
                assert!(alpha.iter().zip(&part).all(|(a, p)| a[..3] == [0.0; 3] && a[3] == p[3]));
            }
        }
    }
}
