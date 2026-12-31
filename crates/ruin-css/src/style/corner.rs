//! A box's corners: each a circle's quarter with one radius, or an ellipse's with two.
//!
//! Nearly every corner is a circle's, and radii are in every command and record that draws a box, so a corner stays one
//! number. A radius is positive, a square corner 0, and an ellipse's two radii are packed in a negative one: with the
//! sign bit set, bits 16 to 30 hold the radius across plus 128 and bits 0 to 13 the radius down, which is never 0,
//! both in units of 1/64 pixel, or 4, 16 or 64 times that for longer ones, by bits 14 and 15. Read as a float it's an
//! ordinary negative number, never a NaN or one a GPU flushes to 0, nor a whole power of two such as -1 or -2.
//! paint.wgsl's `radii_x` and `radii_y` read it as [`radii`] does, and its `corner_pairs` packs it.

mod shape;
pub use shape::{CornerShape, CornerShapes};

/// The smallest unit a packed radius counts in: a 64th of a pixel, for radii up to 508 across and 255 down.
const UNIT: f32 = 1.0 / 64.0;
/// Added to the radius across, which is where a float's exponent is: it keeps that from being all zeros.
const BIAS: u32 = 128;
/// The most units a radius takes across, so that the exponent isn't all ones, and down, for its bits.
const MOST: [f32; 2] = [32511.0, 16383.0];
/// How far a corner's radii, or what they grow by, may differ and still make a circle's: less than shows.
const SAME: f32 = 1.0 / 128.0;

#[cold]
fn pack([x, y]: [f32; 2]) -> f32 {
    let unit = (x / MOST[0]).max(y / MOST[1]);
    let step = u32::from(unit >= UNIT) + u32::from(unit >= 4.0 * UNIT) + u32::from(unit >= 16.0 * UNIT);
    let unit = UNIT * (1 << (2 * step)) as f32;
    let units = |r: f32, most: f32| (r / unit).round().clamp(1.0, most) as u32;
    f32::from_bits(1 << 31 | (units(x, MOST[0]) + BIAS) << 16 | step << 14 | units(y, MOST[1]))
}

#[cold]
fn unpack(r: f32) -> [f32; 2] {
    let bits = r.to_bits();
    let unit = UNIT * (1 << (2 * (bits >> 14 & 3))) as f32;
    let across = (bits >> 16 & 0x7fff).saturating_sub(BIAS);
    [across as f32 * unit, (bits & 0x3fff) as f32 * unit]
}

/// A corner with radii `x` across and `y` down, square when either is 0, as CSS has it.
#[inline]
pub fn corner([x, y]: [f32; 2]) -> f32 {
    if !(x > UNIT && y > UNIT) {
        if x == y { x.max(0.0) } else { 0.0 }
    } else if x == y {
        x
    } else {
        pack([x, y])
    }
}

/// [`corner`], but keeping one radius where the other is 0: what a corner is drawn with depends on both once they've
/// moved.
#[inline]
pub fn animated([x, y]: [f32; 2]) -> f32 {
    let (x, y) = (x.max(0.0), y.max(0.0));
    if x == y { x } else { pack([x, y]) }
}

/// The radii of corner `r`, across and down.
#[inline]
pub fn radii(r: f32) -> [f32; 2] {
    if r >= 0.0 { [r; 2] } else { unpack(r) }
}

/// Corner `r` with its radii longer by `x` across and `y` down, or shorter: square when that leaves nothing of one. A
/// square corner stays square.
#[inline]
pub fn grow(r: f32, [x, y]: [f32; 2]) -> f32 {
    if r == 0.0 {
        0.0
    } else if r > 0.0 && (x - y).abs() <= SAME {
        (r + x.min(y)).max(0.0)
    } else {
        let [a, b] = radii(r);
        let grown = [a + x, b + y];
        // A pair stays one, though its radii are now the same: a circle's is held to half its box (see `fit`).
        if grown[0] > UNIT && grown[1] > UNIT {
            pack(grown)
        } else {
            0.0
        }
    }
}

/// Corner `r` drawn `s` times as big.
#[inline]
pub fn scale(r: f32, s: f32) -> f32 {
    if r >= 0.0 {
        r * s
    } else {
        pack(unpack(r).map(|v| v * s))
    }
}

/// Corner `a`'s radii times `k` and corner `b`'s times `m`, added, each at least 0.
#[inline]
pub fn sum(a: f32, k: f32, b: f32, m: f32) -> f32 {
    let of = |a: f32, b: f32| a * k + b * m;
    if a >= 0.0 && b >= 0.0 {
        return of(a, b).max(0.0);
    }
    let (a, b) = (radii(a), radii(b));
    animated([of(a[0], b[0]), of(a[1], b[1])])
}

/// Corner `a` on its way to `b`, `e` of the way there (`e` may pass 0 or 1).
#[inline]
pub fn mix(a: f32, b: f32, e: f32) -> f32 {
    let of = |a: f32, b: f32| a + (b - a) * e;
    if a >= 0.0 && b >= 0.0 {
        return of(a, b).max(0.0);
    }
    let (a, b) = (radii(a), radii(b));
    animated([of(a[0], b[0]), of(a[1], b[1])])
}

/// The longer of corner `r`'s radii: the side of the square it's in.
#[inline]
pub fn longest(r: f32) -> f32 {
    if r >= 0.0 {
        r
    } else {
        let [x, y] = unpack(r);
        x.max(y)
    }
}

/// The radius of the circle's corner that fits in corner `r`, for what takes one radius a corner.
#[inline]
pub fn round(r: f32) -> f32 {
    if r >= 0.0 {
        r
    } else {
        let [x, y] = unpack(r);
        x.min(y)
    }
}

/// Whether any of `r` is an ellipse's corner.
#[inline]
pub fn elliptical(r: &[f32; 4]) -> bool {
    r[0] < 0.0 || r[1] < 0.0 || r[2] < 0.0 || r[3] < 0.0
}

/// The radii of a box `w` by `h` whose corners were given `r`, reduced together where neighbors would overlap, as CSS
/// does. A circle's corner longer than half a side comes back as a pair, as renderers hold one radius to that.
pub fn fit(r: [f32; 4], (w, h): (f32, f32)) -> [f32; 4] {
    let half = w.min(h) * 0.5;
    if r.iter().all(|&r| r >= 0.0 && r <= half) {
        return r;
    }
    let r = r.map(radii);
    let mut f: f32 = 1.0;
    for (sum, side) in [
        (r[0][0] + r[1][0], w),
        (r[1][1] + r[2][1], h),
        (r[2][0] + r[3][0], w),
        (r[3][1] + r[0][1], h),
    ] {
        if sum > side && sum > 0.0 {
            f = f.min(side / sum);
        }
    }
    r.map(|r| {
        let [x, y] = r.map(|v| v * f);
        if x == y && x > half + SAME {
            pack([x, y])
        } else {
            corner([x, y])
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_radii_go_in_one_number_and_come_back() {
        for pair in [
            [30.0, 12.5],
            [0.03125, 255.0],
            [507.5, 0.03125],
            [1.0, 2.0],
            [1920.0, 120.5],
            [8000.0, 3.0],
            [32000.0, 16000.0],
        ] {
            let r = corner(pair);
            assert!(r < 0.0 && r.is_normal() && r != -1.0 && r != -2.0, "{pair:?} is {r}");
            assert_eq!(radii(r), pair);
        }
        // A circle's corner is its radius, whatever it is, and a corner without one of its radii is square.
        assert_eq!(corner([7.03, 7.03]), 7.03);
        assert_eq!(corner([7.0, 0.0]), 0.0);
        assert_eq!(corner([-1.0, 4.0]), 0.0);
        assert_eq!(radii(0.0), [0.0; 2]);
        // Past the longest, the longest.
        assert_eq!(radii(corner([1e9, 64.0])), [32511.0, 64.0]);
    }

    #[test]
    fn corners_grow_and_shrink_by_each_side() {
        assert_eq!(radii(grow(corner([20.0, 10.0]), [-4.0, -2.0])), [16.0, 8.0]);
        assert_eq!(grow(corner([20.0, 10.0]), [-4.0, -10.0]), 0.0);
        assert_eq!(radii(grow(8.0, [-4.0, -2.0])), [4.0, 6.0]);
        assert_eq!(grow(8.0, [-4.0, -4.0]), 4.0);
        assert_eq!(grow(0.0, [4.0, 4.0]), 0.0);
        assert_eq!(radii(scale(corner([20.0, 10.0]), 1.5)), [30.0, 15.0]);
        assert_eq!(
            (longest(corner([20.0, 10.0])), round(corner([20.0, 10.0]))),
            (20.0, 10.0)
        );
    }

    #[test]
    fn corners_mix_radius_by_radius() {
        assert_eq!(mix(4.0, 8.0, 0.5), 6.0);
        assert_eq!(radii(mix(4.0, corner([8.0, 16.0]), 0.5)), [6.0, 10.0]);
        // `20px / 0` is square, and keeps its 20px on the way to a round corner.
        let [x, y] = radii(mix(animated([20.0, 0.0]), 20.0, 0.5));
        assert!(x == 20.0 && (y - 10.0).abs() < 0.02, "{x} {y}");
        assert_eq!(corner([20.0, 0.0]), 0.0);
    }

    #[test]
    fn overlapping_corners_are_reduced_together() {
        // `border-radius: 50% / 60% 60% 40% 40%`, an egg, fits; twice as long down, everything is halved.
        let egg = |y: [f32; 4]| fit(y.map(|y| animated([50.0, y])), (100.0, 100.0)).map(radii);
        assert_eq!(
            egg([60.0, 60.0, 40.0, 40.0]),
            [[50.0, 60.0], [50.0, 60.0], [50.0, 40.0], [50.0, 40.0]]
        );
        assert_eq!(
            egg([120.0, 120.0, 80.0, 80.0]),
            [[25.0, 60.0], [25.0, 60.0], [25.0, 40.0], [25.0, 40.0]]
        );
        // A pill, and a corner rounder than half its box, which no neighbor reduces.
        assert_eq!(fit([9999.0; 4], (100.0, 20.0)), [10.0; 4]);
        let tab = fit([16.0, 16.0, 0.0, 0.0], (100.0, 20.0));
        assert!(tab[0] < 0.0 && tab[2] == 0.0);
        assert_eq!(radii(tab[0]), [16.0; 2]);
    }
}
