//! Flat runs: the pixels of a row that a box covers alike, its straight top or bottom edge passing through them
//! (or none, or all of each), so their coverage is worked out once. [`coverage`]'s own arithmetic finds where they
//! are and what they're covered, so they draw what each pixel would on its own.

use super::span::{EXACT_LIMIT, columns};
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
        let mut gaps = [x1..x1, x1..x1, x1..x1, x1..x1, x1..x1];
        let mut at = x0;
        for (k, r) in self.as_slice().iter().enumerate() {
            gaps[k] = at..r.a.max(at);
            at = at.max(r.b);
        }
        gaps[self.n] = at..x1.max(at);
        gaps.into_iter().flatten()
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
        let exact = |e: f32| e.abs() < EXACT_LIMIT && (e * 256.0).fract() == 0.0;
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
