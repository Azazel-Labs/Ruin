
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
