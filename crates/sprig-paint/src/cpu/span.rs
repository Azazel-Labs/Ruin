//! Spans: the runs of a row that a shape and the clips around it cover whole, drawn without working out each
//! pixel's coverage. Every pixel outside them is drawn as before, one by one, so the pixels are the same.

use super::*;

/// How far inside a rounded box's edges a pixel's center must be for [`coverage`] to find it covered whole, in
/// pixels: half a pixel for the edge's antialiasing, and as much again for rounding, which is far less.
const MARGIN: f64 = 1.0;

/// Coordinates below this keep a whole pixel's fraction to well under a hundredth through [`edge`]'s arithmetic.
const ROUNDED_LIMIT: f64 = 65_536.0;

/// Coordinates below this, moved by a multiple of 1/256, take a whole pixel exactly: `x - e` and `x - e + 1` keep
/// every bit (15 whole bits and 8 fractional fit in an `f32`'s 24).
const EXACT_LIMIT: f32 = 16_384.0;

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
        let exact = |e: f32| e.abs() < EXACT_LIMIT && (e * 256.0).fract() == 0.0;
        if !exact(ex) || !exact(ey) || reg.x1 as f32 > EXACT_LIMIT || y as f32 >= EXACT_LIMIT {
            return NONE;
        }
        let fy = y as f32 - ey;
        if !(fy >= r.y && fy + 1.0 <= r.bottom()) {
            return NONE;
        }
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
            return NONE;
        };
        a = a.max(reg.x0);
        b = (b + 1).min(reg.x1);
        while a < b && !whole(a) {
            a += 1;
        }
        while a < b && !whole(b - 1) {
            b -= 1;
        }
        return (a, b);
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
    let half = (f64::from(r.w) / 2.0).min(f64::from(r.h) / 2.0);
    let corner = s
        .radii
        .iter()
        .fold(f64::NEG_INFINITY, |m, &v| m.max(f64::from(v)))
        .min(half);
    // The pixel's center, in the box's coordinates.
    let cy = y as f64 + 0.5 - f64::from(ey);
    if !(cy >= top + MARGIN && cy <= bottom - MARGIN) {
        return NONE;
    }
    let corners = cy < top + corner || cy > bottom - corner;
    let inset = if corners { corner.max(MARGIN) } else { MARGIN };
    // Centers `x + 0.5 - ex` from `left + inset` to `right - inset`.
    let (Some(a), Some(b)) = (
        whole_pixel(left + inset + f64::from(ex) - 0.5, true),
        whole_pixel(right - inset + f64::from(ex) - 0.5, false),
    ) else {
        return NONE;
    };
    (a.max(reg.x0), (b + 1).min(reg.x1))
}

/// The first whole pixel at or past `v` (`up`), or the last at or before it, if it's on the page's side of 0.
fn whole_pixel(v: f64, up: bool) -> Option<usize> {
    let p = if up { v.ceil() } else { v.floor() };
    if !p.is_finite() {
        return None;
    }
    if p < 0.0 {
        return if up { Some(0) } else { None };
    }
    Some(p.min(f64::from(u32::MAX)) as usize)
}

/// The pixels `a..b` of a row that a shape and the clips open cover whole ([`Raster::whole`]).
#[derive(Clone, Copy)]
pub(crate) struct Whole {
    pub(crate) a: usize,
    pub(crate) b: usize,
}

impl Whole {
    /// The row's pixels outside it, from `x0` to `x1`.
    pub(crate) fn outside(self, x0: usize, x1: usize) -> std::iter::Chain<Range<usize>, Range<usize>> {
        if self.a >= self.b {
            return (x0..x1).chain(x1..x1);
        }
        (x0..self.a).chain(self.b..x1)
    }
}

impl Raster {
    /// The pixels of row `y`, within `reg`, that every clip open covers exactly whole.
    pub(crate) fn clip_interior(&self, y: usize, reg: Region) -> (usize, usize) {
        let (mut a, mut b) = (reg.x0, reg.x1);
        for clip in &self.clips {
            let ClipShape::Rect(shape) = &clip.shape else {
                return (0, 0);
            };
            let (ca, cb) = interior(shape, &clip.xf, y, reg);
            (a, b) = (a.max(ca), b.min(cb));
            if a >= b {
                return (0, 0);
            }
        }
        (a, b)
    }

    /// The pixels of row `y`, within `reg`, that `shape` (drawn through `xf`) and every clip open cover whole,
    /// where nothing seen in perspective limits what's drawn.
    pub(crate) fn whole(&self, shape: &RRect, xf: &Xf, y: usize, reg: Region) -> Whole {
        if self.reach.get().is_some() {
            return Whole { a: 0, b: 0 };
        }
        let (a, b) = interior(shape, xf, y, reg);
        if a >= b {
            return Whole { a: 0, b: 0 };
        }
        let (ca, cb) = self.clip_interior(y, reg);
        Whole {
            a: a.max(ca),
            b: b.min(cb),
        }
    }

    /// Blends `c` over pixels `a..b` of row `y`, each covered whole: as [`Raster::put`] would with coverage 1
    /// where the clips cover them whole.
    pub(crate) fn put_run(&mut self, y: usize, a: usize, b: usize, c: [f32; 4]) {
        if a >= b {
            return;
        }
        // `put`'s coverage: 1 times the opacity, times the clips' 1.
        let cov = self.alpha;
        if cov <= 0.0 {
            return;
        }
        let i = self.at(a, y);
        let row = &mut self.layers.last_mut().expect("layer").px[i..i + b - a];
        if cov == 1.0 && c[3] == 1.0 {
            // What `blend` leaves: `c * 1 + d * 0`.
            row.fill(c);
        } else {
            for d in row {
                blend(d, c, cov);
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
        for (d, &v) in row.iter_mut().zip(&cov[a - x0..b - x0]) {
            if v > 0.0 {
                // `put`'s coverage, the clips' being 1.
                let v = v * alpha;
                if v > 0.0 {
                    blend(d, c, v);
                }
            }
        }
    }
}
