//! A path's mask as runs: most of a big shape's box is all inside it or all outside, so a row of its mask is kept as
//! stretches of one coverage, and texels of their own only near its edges. What it covers is what a mask of a texel for
//! every pixel has, bit for bit, at a cost that grows with its edges rather than with its area.

use super::*;

/// How many texels are summed together, or passed over together where no edge is.
const BLOCK: usize = 16;

/// How many texels the sums keep room for from mask to mask, 4 MB of them: a bigger mask's are let go of.
const MOST_KEPT: usize = 1 << 20;

/// A mask, its top-left texel at (`x`, `y`) from the path's snapped origin ([`snap_path`]).
#[derive(Clone, Debug, Default)]
pub(crate) struct MaskRuns {
    pub(crate) x: i32,
    pub(crate) y: i32,
    pub(crate) w: usize,
    pub(crate) h: usize,
    /// Where each row's runs start in `runs`, and where the last's end.
    rows: Vec<u32>,
    runs: Vec<Run>,
    cov: Vec<f32>,
}

/// A row's texels from where the run before ended up to `to`.
#[derive(Clone, Copy, Debug)]
struct Run {
    to: u32,
    has: Has,
}

#[derive(Clone, Copy, Debug)]
enum Has {
    /// One coverage.
    Flat(f32),
    /// Coverage of their own, from here in `cov`.
    Each(u32),
}

/// A stretch of a row, all covered alike or each texel as it says.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Stretch<'a> {
    Flat(f32),
    Each(&'a [f32]),
}

impl MaskRuns {
    /// Row `y`'s stretches, in order, with the texels each has.
    pub(crate) fn row(&self, y: usize) -> impl Iterator<Item = (Range<usize>, Stretch<'_>)> {
        let mut from = 0;
        self.runs[self.rows[y] as usize..self.rows[y + 1] as usize]
            .iter()
            .map(move |run| {
                let texels = from..run.to as usize;
                from = texels.end;
                let has = match run.has {
                    Has::Flat(v) => Stretch::Flat(v),
                    Has::Each(at) => Stretch::Each(&self.cov[at as usize..][..texels.len()]),
                };
                (texels, has)
            })
    }

    /// The mask with a texel for every pixel, in `mask`'s memory.
    fn texels(&self, mask: &mut GlyphMask) {
        (mask.x, mask.y, mask.w, mask.h) = (self.x, self.y, self.w, self.h);
        mask.cov.clear();
        mask.cov.reserve(self.w * self.h);
        for y in 0..self.h {
            for (texels, has) in self.row(y) {
                match has {
                    Stretch::Flat(v) => mask.cov.resize(mask.cov.len() + texels.len(), v),
                    Stretch::Each(cov) => mask.cov.extend_from_slice(cov),
                }
            }
        }
    }

    fn clear(&mut self) {
        (self.x, self.y, self.w, self.h) = (0, 0, 0, 0);
        self.rows.clear();
        self.runs.clear();
        self.cov.clear();
    }
}

/// Where the area of a mask's lines is added up: a number for every texel, all of them 0 from mask to mask, and which
/// blocks of them any line added to.
#[derive(Debug, Default)]
pub(crate) struct Sums {
    acc: Vec<f32>,
    marks: Vec<u64>,
    /// How many texels a row has, and words of `marks`.
    stride: usize,
    words: usize,
}

impl Sums {
    /// Room for `h` rows of `w` texels and two to spare, so what's cut off at the right still ends each row's sum
    /// within the row.
    fn start(&mut self, w: usize, h: usize) {
        self.stride = (w + 2).next_multiple_of(BLOCK);
        self.words = (self.stride / BLOCK).div_ceil(64);
        // All 0 already: a new one has no page of memory until a line reaches it.
        if self.acc.len() < self.stride * h {
            self.acc = vec![0.0; self.stride * h];
        }
        self.marks.clear();
        self.marks.resize(self.words * h, 0);
    }

    /// Adds the line from `a` to `b`, in texels.
    fn line(&mut self, h: usize, a: [f32; 2], b: [f32; 2]) {
        let Sums {
            acc,
            marks,
            stride,
            words,
        } = self;
        accumulate_line(&mut acc[..*stride * h], *stride, h, a, b, |y, from, to| {
            let row = &mut marks[y * *words..][..*words];
            let last = *stride / BLOCK - 1;
            for block in (from.max(0) as usize / BLOCK).min(last)..=(to.max(0) as usize / BLOCK).min(last) {
                row[block / 64] |= 1 << (block % 64);
            }
        });
    }

    /// Sums the lines up into `out`'s runs, as `rule` takes what they come to.
    fn finish(&mut self, rule: FillRule, out: &mut MaskRuns) {
        let covered = |sum: f32| match rule {
            FillRule::NonZero => sum.abs().min(1.0),
            FillRule::EvenOdd => {
                let s = sum.abs() % 2.0;
                if s > 1.0 { 2.0 - s } else { s }
            }
        };
        let w = out.w;
        // Never begun again at a row, as what rounding leaves of one's sum is in the next one's.
        let mut sum = 0.0;
        out.rows.push(0);
        for y in 0..out.h {
            let row = &mut self.acc[y * self.stride..][..self.stride];
            let first = out.runs.len();
            let mut at = 0;
            let mut flat = |to: usize, sum: f32, runs: &mut Vec<Run>| {
                if at < to {
                    runs.push(Run {
                        to: to as u32,
                        has: Has::Flat(covered(sum)),
                    });
                }
                at = to + BLOCK;
            };
            for (k, mark) in self.marks[y * self.words..][..self.words].iter_mut().enumerate() {
                let mut left = std::mem::take(mark);
                while left != 0 {
                    let from = (k * 64 + left.trailing_zeros() as usize) * BLOCK;
                    left &= left - 1;
                    flat(from.min(w), sum, &mut out.runs);
                    let start = out.cov.len() as u32;
                    out.cov.extend(row[from..][..BLOCK].iter_mut().map(|d| {
                        sum += std::mem::take(d);
                        covered(sum)
                    }));
                    if from < w {
                        let to = (from + BLOCK).min(w) as u32;
                        match out.runs[first..].last_mut() {
                            // On from the block before.
                            Some(Run {
                                to: end,
                                has: Has::Each(_),
                            }) => *end = to,
                            _ => out.runs.push(Run {
                                to,
                                has: Has::Each(start),
                            }),
                        }
                    }
                }
            }
            flat(w, sum, &mut out.runs);
            out.rows.push(out.runs.len() as u32);
        }
        if self.acc.len() > MOST_KEPT {
            self.acc = Vec::new();
        }
    }
}

/// [`path_mask_with`] as runs, in `scratch`, which holds them until the next.
pub(crate) fn path_runs_with<'a>(
    path: &Path,
    t: &Transform,
    style: &PathStyle,
    sub: [u8; 2],
    scratch: &'a mut MaskScratch,
) -> &'a mut MaskRuns {
    let rule = polygons(path, t, style, sub, scratch);
    let MaskScratch { polys, sums, runs, .. } = scratch;
    runs.clear();
    let (mut x0, mut y0, mut x1, mut y1) = (f32::INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY);
    for p in polys.points() {
        x0 = x0.min(p[0]);
        y0 = y0.min(p[1]);
        x1 = x1.max(p[0]);
        y1 = y1.max(p[1]);
    }
    if !(x0 < x1 && y0 < y1) {
        return runs;
    }
    let Some([mx, my]) = corner(x0, y0) else {
        return runs;
    };
    let (w, h) = (side(mx, x1, 2), side(my, y1, 1));
    (runs.x, runs.y, runs.w, runs.h) = (mx, my, w, h);
    sums.start(w, h);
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
            sums.line(h, a, b);
        }
    }
    sums.finish(rule, runs);
    runs
}

/// Fills or strokes `path` drawn through `t`'s linear part, shifted by `sub` quarter pixels, into a mask
/// positioned relative to the origin [`snap_path`] gives.
pub fn path_mask(path: &Path, t: &Transform, style: &PathStyle, sub: [u8; 2]) -> GlyphMask {
    let mut scratch = MaskScratch::default();
    path_mask_with(path, t, style, sub, &mut scratch);
    scratch.mask
}

/// [`path_mask`] in `scratch`, which holds the mask until the next.
pub fn path_mask_with<'a>(
    path: &Path,
    t: &Transform,
    style: &PathStyle,
    sub: [u8; 2],
    scratch: &'a mut MaskScratch,
) -> &'a mut GlyphMask {
    path_runs_with(path, t, style, sub, scratch);
    scratch.runs.texels(&mut scratch.mask);
    &mut scratch.mask
}

/// The polygons to fill, into `scratch`, and by which rule: every subpath of a fill (fills close them), the outlines of
/// a stroke.
fn polygons(path: &Path, t: &Transform, style: &PathStyle, sub: [u8; 2], scratch: &mut MaskScratch) -> FillRule {
    let MaskScratch {
        polys, lines, dashes, ..
    } = scratch;
    let t = [t[0], t[1], t[2], t[3], f32::from(sub[0]) / 4.0, f32::from(sub[1]) / 4.0];
    polys.clear();
    match style {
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
    }
}

#[cfg(test)]
mod tests;
