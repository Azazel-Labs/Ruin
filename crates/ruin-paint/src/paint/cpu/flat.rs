//! Flat runs: the pixels of a row that a box covers alike, its straight top or bottom edge passing through them
//! (or none, or all of each), so their coverage is worked out once. [`coverage`]'s own arithmetic finds where they
//! are and what they're covered, so they draw what each pixel would on its own.

use std::ops::Range;

use super::span::{EXACT_LIMIT, columns, corner_box, exact, interior};
use super::*;

/// Pixels `a..b` of a row, each covered `cov`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Run {
    pub(crate) a: usize,
    pub(crate) b: usize,
    pub(crate) cov: f32,
}

/// Up to four runs of a row, in order, apart.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Runs {
    runs: [Run; 4],
    n: usize,
}

impl Runs {
    pub(crate) fn as_slice(&self) -> &[Run] {
        &self.runs[..self.n]
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.n == 0
    }

    fn push(&mut self, a: usize, b: usize, cov: f32) {
        if a < b && self.n < self.runs.len() {
            self.runs[self.n] = Run { a, b, cov };
            self.n += 1;
        }
    }

    /// Where both have runs, covered `f` of their coverages.
    pub(crate) fn meet(&self, o: &Runs, f: impl Fn(f32, f32) -> f32) -> Runs {
        let mut out = Runs::default();
        for p in self.as_slice() {
            for q in o.as_slice() {
                out.push(p.a.max(q.a), p.b.min(q.b), f(p.cov, q.cov));
            }
        }
        out
    }

    /// Its runs that cover something cut to pixels `a..b` (which the clips cover whole), and those that cover
    /// nothing as they are: nothing's drawn there, whatever the clips.
    pub(crate) fn clipped(&self, (a, b): (usize, usize)) -> Runs {
        let mut out = Runs::default();
        for r in self.as_slice() {
            match r.cov > 0.0 {
                true => out.push(r.a.max(a), r.b.min(b), r.cov),
                false => out.push(r.a, r.b, r.cov),
            }
        }
        out
    }

    /// Only its runs that cover nothing.
    pub(crate) fn empty_only(&self) -> Runs {
        let mut out = Runs::default();
        for r in self.as_slice().iter().filter(|r| r.cov <= 0.0) {
            out.push(r.a, r.b, r.cov);
        }
        out
    }

    /// The pixels from `x0` to `x1` outside its runs, in order.
    pub(crate) fn gaps(&self, x0: usize, x1: usize) -> impl Iterator<Item = usize> + use<> {
        self.gap_ranges(x0, x1).into_iter().flatten()
    }

    /// The pixels from `x0` to `x1` outside its runs, in order, as the ranges between them (some empty).
    pub(crate) fn gap_ranges(&self, x0: usize, x1: usize) -> [Range<usize>; 5] {
        let mut gaps = [x1..x1, x1..x1, x1..x1, x1..x1, x1..x1];
        let mut at = x0;
        for (k, r) in self.as_slice().iter().enumerate() {
            gaps[k] = at..r.a.max(at);
            at = at.max(r.b);
        }
        gaps[self.n] = at..x1.max(at);
        gaps
    }
}

/// The runs of row `y`, within `reg`, where [`coverage`] finds `s`, drawn through `xf`, covers each pixel alike:
/// found only through a transform that only moves, and perhaps not all.
pub(crate) fn flat(s: &RRect, xf: &Xf, y: usize, reg: Region) -> Runs {
    let mut runs = Runs::default();
    let r = s.rect;
    let [_, _, _, _, ex, ey] = xf.fwd;
    let finite = [r.x, r.y, r.w, r.h, ex, ey]
        .iter()
        .chain(&s.radii)
        .all(|v| v.is_finite());
    if !xf.moves_only() || !finite || reg.x0 >= reg.x1 {
        return runs;
    }
    if s.is_rect() {
        // `coverage` multiplies how much of the pixel's width and height the rectangle spans: where the width is
        // exactly 1 ([`columns`]), the height alone, the same along the row.
        if !exact(ex) || !exact(ey) || reg.x1 as f32 > EXACT_LIMIT || y as f32 >= EXACT_LIMIT {
            return runs;
        }
        let fy = y as f32 - ey;
        let h = ((fy + 1.0).min(r.bottom()) - fy.max(r.y)).clamp(0.0, 1.0);
        if h <= 0.0 {
            // Nothing in the row, whatever the width.
            runs.push(reg.x0, reg.x1, 0.0);
            return runs;
        }
        let (a, b) = columns(r, ex, reg);
        runs.push(a, b, h);
        return runs;
    }
    if s.is_elliptical() {
        let (a, b) = interior(s, xf, y, reg);
        if a < b {
            runs.push(a, b, 1.0);
        }
        return runs;
    }
    // A rounded box: `edge`'s distance is to the top or bottom side, along the axis, wherever the pixel's center
    // is no nearer a side than the top or bottom and not in a corner's square. Across each half of the box that
    // holds for an interval of pixels, as how far a center is from the middle shrinks, then grows, with `x`.
    let (hw, hh) = (r.w / 2.0, r.h / 2.0);
    let py = (y as f32 - ey + 0.5) - (r.y + hh);
    let px = |x: usize| (x as f32 - ex + 0.5) - (r.x + hw);
    let middle = first(reg.x0, reg.x1, |x| px(x) >= 0.0);
    let halves = [(reg.x0, middle, [0, 3]), (middle, reg.x1, [1, 2])];
    for (side, (lo, hi, corners)) in halves.into_iter().enumerate() {
        if lo >= hi {
            continue;
        }
        let radius = s.radii[corners[usize::from(py >= 0.0)]].min(hw.min(hh));
        let qy = py.abs() - hh + radius;
        let along = |x: usize| {
            let qx = px(x).abs() - hw + radius;
            // `edge`'s tests, `!(qx > qy)` among them, the values being finite.
            !(qx > 0.0 && qy > 0.0) && qx <= qy
        };
        // There, `edge`'s distance is `qy - radius` and its normal straight up or down.
        let cov = edge_coverage(qy - radius, [0.0, if py < 0.0 { -1.0 } else { 1.0 }]);
        match side {
            0 => runs.push(first(lo, hi, along), hi, cov),
            _ => runs.push(lo, first(lo, hi, |x| !along(x)), cov),
        }
    }
    runs
}

/// What row `y` of `s`, drawn through `xf`, is covered by, when it's a middle row: one where [`coverage`] of each
/// pixel comes from its column alone, the same in each middle row with the same key. A plain rectangle's rows
/// covered whole down (its width's coverage times 1); a rounded box's away from the top, bottom and corners, where
/// the distance is to the left or right side (the same down the column, for the same corner radius) or covers whole.
pub(crate) fn middle(s: &RRect, xf: &Xf, y: usize) -> Option<[u32; 2]> {
    let r = s.rect;
    let [_, _, _, _, ex, ey] = xf.fwd;
    let finite = [r.x, r.y, r.w, r.h, ex, ey]
        .iter()
        .chain(&s.radii)
        .all(|v| v.is_finite());
    if !xf.moves_only() || !finite {
        return None;
    }
    let fy = y as f32 - ey;
    if s.is_rect() {
        let h = ((fy + 1.0).min(r.bottom()) - fy.max(r.y)).clamp(0.0, 1.0);
        return (h == 1.0).then_some([0; 2]);
    }
    // `edge`'s corner radius left and right of the middle, for this half; where the distance is up or down
    // (`qx <= qy`), it's `qy - radius`, which covers whole at -0.5 or less, as it does where it's to the side and
    // `qx` is less still; no corner's square reaches a row where `qy <= 0`.
    let (hw, hh) = (r.w / 2.0, r.h / 2.0);
    let py = (fy + 0.5) - (r.y + hh);
    if s.is_elliptical() {
        // Clear of every corner's box, on either side of the middle, and of the top and bottom.
        let down = corner_box(s)[1].max(0.5) as f32;
        return (py.abs() - hh + down <= 0.0).then_some([0; 2]);
    }
    let corners = if py < 0.0 { [0, 1] } else { [3, 2] };
    let mut key = [0; 2];
    for (k, corner) in corners.into_iter().enumerate() {
        let radius = s.radii[corner].min(hw.min(hh));
        let qy = py.abs() - hh + radius;
        if !(qy <= 0.0 && qy - radius <= -0.5) {
            return None;
        }
        key[k] = radius.to_bits();
    }
    Some(key)
}

/// The pixels of `reg` that `s` (drawn through `xf`) covers whole in row `y`, which [`middle`] has a key for, as
/// [`coverage`] has them; none, where that can't be told without working each out. A plain rectangle's are its
/// [`columns`]. A rounded box's, on such a row, are where `edge`'s distance, `qx.max(qy) - radius`, is far enough
/// in: across each half of the box `qx` shrinks, then grows, with `x`, so the pixels covered whole end the first
/// half and start the second.
pub(crate) fn whole(s: &RRect, xf: &Xf, y: usize, reg: Region) -> (usize, usize) {
    let r = s.rect;
    let [_, _, _, _, ex, ey] = xf.fwd;
    if s.is_rect() {
        if !exact(ex) || !exact(ey) || reg.x1 as f32 > EXACT_LIMIT || y as f32 >= EXACT_LIMIT {
            return (0, 0);
        }
        return columns(r, ex, reg);
    }
    let hw = r.w / 2.0;
    let px = |x: usize| (x as f32 - ex + 0.5) - (r.x + hw);
    let middle = first(reg.x0, reg.x1, |x| px(x) >= 0.0);
    let covered = |x: usize| coverage(s, xf, x, y) == 1.0;
    (first(reg.x0, middle, covered), first(middle, reg.x1, |x| !covered(x)))
}

/// The first of `lo..hi` that `p` holds for, or `hi`: `p` fails, then holds.
fn first(mut lo: usize, mut hi: usize, p: impl Fn(usize) -> bool) -> usize {
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if p(mid) {
            hi = mid;
        } else {
            lo = mid + 1;
        }
    }
    lo
}
