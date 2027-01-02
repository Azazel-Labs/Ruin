//! Spans: the runs of a row that a shape and the clips around it cover whole, drawn without working out each
//! pixel's coverage. Every pixel outside them is drawn as before, one by one, so the pixels are the same.

use super::*;

/// How far inside a rounded box's edges a pixel's center must be for [`coverage`] to find it covered whole, in
/// pixels: half a pixel for the edge's antialiasing, and as much again for rounding, which is far less.
pub(super) const MARGIN: f64 = 1.0;

/// Coordinates below this keep a whole pixel's fraction to well under a hundredth through [`edge`]'s arithmetic.
pub(super) const ROUNDED_LIMIT: f64 = 65_536.0;

/// Coordinates below this, moved by a multiple of 1/256, take a whole pixel exactly: `x - e` and `x - e + 1` keep
/// every bit (15 whole bits and 8 fractional fit in an `f32`'s 24).
pub(super) const EXACT_LIMIT: f32 = 16_384.0;

/// How far in from the sides `s`'s corners reach, across and down, as `coverage`'s `edge` takes them.
pub(super) fn corner_box(s: &RRect) -> [f64; 2] {
    let most = s.radii.map(corner::radii).into_iter();
    let most = most.fold([f64::NEG_INFINITY; 2], |a, b| {
        [a[0].max(f64::from(b[0])), a[1].max(f64::from(b[1]))]
    });
    if s.is_elliptical() {
        return most;
    }
    let half = (f64::from(s.rect.w) / 2.0).min(f64::from(s.rect.h) / 2.0);
    most.map(|r| r.min(half))
}

/// The pixels `a..b` of row `y`, within `reg`, that [`coverage`] finds `s` covers exactly whole, drawn through
/// `xf`. It finds them only through a transform that only moves, and may leave out pixels that are covered
/// whole; `a >= b` when it finds none.
pub(crate) fn interior(s: &RRect, xf: &Xf, y: usize, reg: Region) -> (usize, usize) {
    const NONE: (usize, usize) = (0, 0);
    if !xf.moves_only() {
        return NONE;
    }
    let r = s.rect;
    let [_, _, _, _, ex, ey] = xf.fwd;
    if s.is_rect() {
        // `coverage` multiplies how much of the pixel's width and height the rectangle spans, each
        // `(f + 1).min(far) - f.max(near)`: exactly 1 where `f >= near` and `f + 1 <= far`, when `f` and `f + 1`
        // are exact.
        if !exact(ex) || !exact(ey) || reg.x1 as f32 > EXACT_LIMIT || y as f32 >= EXACT_LIMIT {
            return NONE;
        }
        let fy = y as f32 - ey;
        if !(fy >= r.y && fy + 1.0 <= r.bottom()) {
            return NONE;
        }
        return columns(r, ex, reg);
    }
    // A rounded box: `coverage` takes the distance to the nearest edge, `edge`'s, which is the distance to the
    // straight sides wherever a pixel's center isn't in a corner's square. A center at least `MARGIN` inside the
    // sides, and outside the corners' squares, is at least that far inside, which `edge_coverage` takes as whole
    // (exactly 1, along an axis) past half a pixel.
    let values = [r.x, r.y, r.w, r.h, ex, ey];
    if values
        .iter()
        .any(|v| !v.is_finite() || f64::from(v.abs()) >= ROUNDED_LIMIT)
        || s.radii.iter().any(|v| !v.is_finite())
    {
        return NONE;
    }
    let (left, top) = (f64::from(r.x), f64::from(r.y));
    let (right, bottom) = (f64::from(r.right()), f64::from(r.bottom()));
    let [across, down] = corner_box(s);
    // The pixel's center, in the box's coordinates.
    let cy = y as f64 + 0.5 - f64::from(ey);
    if !(cy >= top + MARGIN && cy <= bottom - MARGIN) {
        return NONE;
    }
    let corners = cy < top + down || cy > bottom - down;
    let inset = if corners { across.max(MARGIN) } else { MARGIN };
    // Centers `x + 0.5 - ex` from `left + inset` to `right - inset`.
    let (Some(a), Some(b)) = (
        whole_pixel(left + inset + f64::from(ex) - 0.5, true),
        whole_pixel(right - inset + f64::from(ex) - 0.5, false),
    ) else {
        return NONE;
    };
    (a.max(reg.x0), (b + 1).min(reg.x1))
}

/// The pixels `a..b`, within `reg`, whose whole width a rectangle spans, moved across by `ex`, which
/// [`interior`] has checked takes a whole pixel exactly.
pub(super) fn columns(r: crate::paint::Rect, ex: f32, reg: Region) -> (usize, usize) {
    let whole = |x: usize| {
        let fx = x as f32 - ex;
        fx >= r.x && fx + 1.0 <= r.right()
    };
    // Whole for an interval of pixels (`f` grows with `x`): its ends from the arithmetic, then checked as
    // `coverage` compares them.
    let (Some(mut a), Some(mut b)) = (
        whole_pixel(f64::from(r.x) + f64::from(ex), true),
        whole_pixel(f64::from(r.right()) + f64::from(ex) - 1.0, false),
    ) else {
        return (0, 0);
    };
    a = a.max(reg.x0);
    b = (b + 1).min(reg.x1);
    while a < b && !whole(a) {
        a += 1;
    }
    while a < b && !whole(b - 1) {
        b -= 1;
    }
    (a, b)
}

/// Whether `e` is a multiple of 1/256, small enough that adding it to page coordinates is exact. (`fract` would be
/// a call into libm where the CPU has no rounding instruction; a whole `e * 256` this small converts to `i32` and
/// back as itself.)
#[inline]
pub(super) fn exact(e: f32) -> bool {
    e.abs() < EXACT_LIMIT && (e * 256.0) as i32 as f32 == e * 256.0
}

/// `v.floor()` and `v.ceil()` (but for the sign of a zero), without a call into libm where the CPU has no rounding
/// instruction: a truncating conversion, a step down or up where it went the other way.
#[inline]
fn floor_ceil(v: f64, up: bool) -> f64 {
    if v.is_nan() || v.abs() >= 4.0e15 {
        return if up { v.ceil() } else { v.floor() };
    }
    let t = v as i64 as f64;
    match up {
        true if t < v => t + 1.0,
        false if t > v => t - 1.0,
        _ => t,
    }
}

/// The first whole pixel at or past `v` (`up`), or the last at or before it, if it's on the page's side of 0.
fn whole_pixel(v: f64, up: bool) -> Option<usize> {
    let p = floor_ceil(v, up);
    if !p.is_finite() {
        return None;
    }
    if p < 0.0 {
        return if up { Some(0) } else { None };
    }
    // One less than what 32 bits hold, as the caller asks for the pixel after it.
    Some(p.min(f64::from(u32::MAX - 1)) as usize)
}

/// A row of coverage, kept for the rows covered as it is ([`flat::middle`]), and its run of pixels covered whole
/// (in a box) or not at all (in a border), in page pixels.
pub(crate) struct Row {
    key: Option<[u32; 4]>,
    cov: Vec<f32>,
    run: (usize, usize),
}

impl Row {
    /// A row worked out in `cov`'s memory.
    pub(crate) fn new(cov: Vec<f32>) -> Row {
        Row {
            key: None,
            cov,
            run: (0, 0),
        }
    }

    /// Its memory, for the next.
    pub(crate) fn into_memory(self) -> Vec<f32> {
        self.cov
    }

    /// The row covered `f` of each pixel of `reg`, kept until the key changes, with a run of pixels `run` (worked
    /// out then too) that `f` covers `inside` each, known without working each out.
    pub(crate) fn work_out(
        &mut self,
        key: [u32; 4],
        reg: Region,
        f: impl Fn(usize) -> f32,
        (run, inside): (impl FnOnce() -> (usize, usize), f32),
    ) {
        if self.key == Some(key) {
            return;
        }
        self.key = Some(key);
        let run = run();
        let (a, b) = (run.0.clamp(reg.x0, reg.x1), run.1.clamp(reg.x0, reg.x1));
        let (a, b) = if a < b { (a, b) } else { (reg.x1, reg.x1) };
        self.cov.clear();
        self.cov.extend((reg.x0..a).map(&f));
        self.cov.resize(b - reg.x0, inside);
        self.cov.extend((b..reg.x1).map(&f));
        self.run = (a, b);
    }
}

/// What of a page a clip covers whole, as [`interior`] finds it row by row: worked out once, as it's opened, but
/// for a rounded box's.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Whole {
    /// A plain rectangle's (or none, of a clip of another shape): the rows and columns of the region.
    Rect(Region),
    /// A rounded box's, worked out row by row.
    Rows,
}

impl Whole {
    /// What `shape`, drawn through `xf`, covers whole of a `w` by `h` page. A plain rectangle's is the columns
    /// [`interior`] finds in the rows it finds any in, which are an interval: its arithmetic down is its arithmetic
    /// across. Within a command's region it's the same as [`interior`] finds there, as those are an interval too.
    pub(crate) fn of(shape: &ClipShape, xf: &Xf, w: usize, h: usize) -> Whole {
        let ClipShape::Rect(s) = shape else {
            return Whole::Rect(Region::NONE);
        };
        if !s.is_rect() {
            return Whole::Rows;
        }
        let r = s.rect;
        let [_, _, _, _, ex, ey] = xf.fwd;
        if !xf.moves_only() || !exact(ex) || !exact(ey) || w as f32 > EXACT_LIMIT {
            return Whole::Rect(Region::NONE);
        }
        let down = crate::paint::Rect::new(r.y, r.x, r.h, r.w);
        let tall = h.min(EXACT_LIMIT as usize);
        let (y0, y1) = columns(down, ey, Region::all(tall, 1));
        let (x0, x1) = columns(r, ex, Region::all(w, 1));
        match y0 < y1 && x0 < x1 {
            true => Whole::Rect(Region { x0, y0, x1, y1 }),
            false => Whole::Rect(Region::NONE),
        }
    }
}

/// [`blend`]s `c`, covering `cov`, into each of `row`: what's alike for all of them worked out once, and four of them at a
/// time, which the compiler does side by side.
fn blend_all(row: &mut [[f32; 4]], c: [f32; 4], cov: f32) {
    let (c, k) = (c.map(|v| v * cov), 1.0 - c[3] * cov);
    let (row4, rest) = row.as_chunks_mut::<4>();
    for d in row4 {
        for (i, d) in d.as_flattened_mut().iter_mut().enumerate() {
            *d = c[i % 4] + *d * k;
        }
    }
    for (d, c) in rest.as_flattened_mut().iter_mut().zip(c.iter().cycle()) {
        *d = c + *d * k;
    }
}

impl Raster {
    /// The pixels of row `y`, within `reg`, that every clip open covers exactly whole.
    pub(crate) fn clip_interior(&self, y: usize, reg: Region) -> (usize, usize) {
        let (mut a, mut b) = (reg.x0, reg.x1);
        for clip in &self.clips {
            let (ca, cb) = match (clip.whole, &clip.shape) {
                (Whole::Rect(w), _) if w.y0 <= y && y < w.y1 => (w.x0, w.x1),
                (Whole::Rows, ClipShape::Rect(shape)) => interior(shape, &clip.xf, y, reg),
                (_, ClipShape::Exact(parts)) => exact_interior(parts, &clip.xf, y, reg),
                _ => return (0, 0),
            };
            (a, b) = (a.max(ca), b.min(cb));
            if a >= b {
                return (0, 0);
            }
        }
        (a, b)
    }

    /// The runs of row `y`, within `reg`, where `shape` (drawn through `xf`) covers each pixel alike
    /// ([`flat::flat`]): those that cover something cut to where every clip open covers whole, where nothing seen
    /// in perspective limits what's drawn.
    pub(crate) fn runs(&self, shape: &RRect, xf: &Xf, y: usize, reg: Region) -> flat::Runs {
        if self.reach.get().is_some() {
            return flat::Runs::default();
        }
        let runs = flat::flat(shape, xf, y, reg);
        if runs.is_empty() {
            return runs;
        }
        runs.clipped(self.clip_interior(y, reg))
    }

    /// The pixels of row `y`, within `reg`, that [`Raster::put_within`] blends without working out the clips'
    /// coverage: [`Raster::clip_interior`], or none where something seen in perspective limits what's drawn or
    /// every pixel is drawn one by one.
    pub(crate) fn inside(&self, y: usize, reg: Region) -> (usize, usize) {
        match self.per_pixel || self.reach.get().is_some() {
            true => (0, 0),
            false => self.clip_interior(y, reg),
        }
    }

    /// Blends `c` over pixel (`x`, `y`), covered `cov`, as [`Raster::put`] does: without working out the clips'
    /// coverage where `x` is in `inside`, a row's [`Raster::inside`], as they cover it whole.
    #[inline]
    pub(crate) fn put_within(&mut self, x: usize, y: usize, c: [f32; 4], cov: f32, inside: (usize, usize)) {
        match inside.0 <= x && x < inside.1 {
            true => self.put_inside(x, y, c, cov),
            false => self.put(x, y, c, cov),
        }
    }

    /// Blends `c` over pixel (`x`, `y`), covered `cov`, as [`Raster::put`] would where the clips cover it whole
    /// ([`Raster::clip_interior`]) and nothing seen in perspective limits what's drawn.
    pub(crate) fn put_inside(&mut self, x: usize, y: usize, c: [f32; 4], cov: f32) {
        let cov = cov * self.alpha;
        if cov > 0.0 {
            let i = self.at(x, y);
            blend(&mut self.layers.last_mut().expect("layer").px[i], c, cov);
        }
    }

    /// Blends `c` over pixels `a..b` of row `y`, each covered `cov`: as [`Raster::put`] would where the clips
    /// cover them whole.
    pub(crate) fn put_run(&mut self, y: usize, a: usize, b: usize, c: [f32; 4], cov: f32) {
        if a >= b {
            return;
        }
        if !self.hidden.is_empty() {
            return self.put_shown(y, a, b, c, cov);
        }
        // `put`'s coverage: times the opacity, times the clips' 1.
        let cov = cov * self.alpha;
        if cov <= 0.0 {
            return;
        }
        let i = self.at(a, y);
        let row = &mut self.layers.last_mut().expect("layer").px[i..i + b - a];
        if cov == 1.0 && c[3] == 1.0 {
            // What `blend` leaves: `c * 1 + d * 0`.
            row.fill(c);
        } else {
            blend_all(row, c, cov);
        }
    }

    /// Blends `c` over row `y` of `reg`, each pixel covered as `row` has it, as [`Raster::put`] would each: its run
    /// filled where the clips cover whole, when it's of pixels covered whole (`whole`), or passed over, when of
    /// pixels covered not at all.
    pub(crate) fn put_row(&mut self, y: usize, reg: Region, row: &Row, c: [f32; 4], whole: bool) {
        let clip = self.clip_interior(y, reg);
        let (mut a, mut b) = row.run;
        if whole {
            (a, b) = (a.max(clip.0), b.min(clip.1));
            self.put_run(y, a, b, c, 1.0);
        }
        if a >= b {
            (a, b) = (reg.x1, reg.x1);
        }
        self.put_mask_row(y, reg.x0, &row.cov[..a - reg.x0], c, clip);
        self.put_mask_row(y, b, &row.cov[b - reg.x0..], c, clip);
    }

    /// Blends `c` over the pixels of row `y`, within `reg`, outside `runs`, each covered as [`Raster::put`] would
    /// have it: `shape` covers it, less what `inner` does (of a border), through `xf`, which only moves. Their
    /// coverage is worked out a row at a time ([`coverage_row`]), and blended as a mask's where the clips cover
    /// whole ([`Raster::put_mask_row`]); with nothing seen in perspective limiting what's drawn.
    pub(crate) fn put_gaps(
        &mut self,
        (y, reg): (usize, Region),
        runs: &flat::Runs,
        (shape, inner): (&RRect, Option<&RRect>),
        xf: &Xf,
        c: [f32; 4],
    ) {
        debug_assert!(self.reach.get().is_none());
        const CHUNK: usize = 64;
        let (mut cov, mut less) = ([0.0; CHUNK], [0.0; CHUNK]);
        let mut whole = None;
        for gap in runs.gap_ranges(reg.x0, reg.x1) {
            let mut x0 = gap.start;
            while x0 < gap.end {
                let n = (gap.end - x0).min(CHUNK);
                let cov = &mut cov[..n];
                coverage_row(shape, xf, y, x0, cov);
                if let Some(inner) = inner {
                    coverage_row(inner, xf, y, x0, &mut less[..n]);
                    for (v, l) in cov.iter_mut().zip(&less) {
                        *v -= l;
                    }
                }
                let whole = *whole.get_or_insert_with(|| self.clip_interior(y, reg));
                self.put_mask_row(y, x0, cov, c, whole);
                x0 += n;
            }
        }
    }

    /// Blends `c` through row `y` of a mask, `cov` being its coverage of pixels `x0..`, as [`Raster::put`]
    /// would each, where the clips cover pixels `whole.0..whole.1` whole.
    pub(crate) fn put_mask_row(&mut self, y: usize, x0: usize, cov: &[f32], c: [f32; 4], whole: (usize, usize)) {
        let alpha = self.alpha;
        let x1 = x0 + cov.len();
        let (a, b) = (whole.0.clamp(x0, x1), whole.1.clamp(x0, x1));
        let (a, b) = if a < b { (a, b) } else { (x1, x1) };
        for x in (x0..a).chain(b..x1) {
            let v = cov[x - x0];
            if v > 0.0 {
                self.put(x, y, c, v);
            }
        }
        let i = self.at(a, y);
        let row = &mut self.layers.last_mut().expect("layer").px[i..i + b - a];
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
        let (cov4, cov_rest) = cov[a - x0..b - x0].as_chunks::<4>();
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
}

#[cfg(test)]
mod tests;
