//! Occlusion: the pixels a box paints over whole in one opaque color, whatever's under them. What's drawn there
//! before it is painted over, pixel for pixel, so a band ([`super::band`]) needn't draw it: what's all under such
//! boxes isn't drawn, and runs under them are left out.

use super::span::{MARGIN, interior};
use super::*;

impl Region {
    /// The pixels both have, if any.
    pub(crate) fn meet(self, o: Region) -> Option<Region> {
        let r = Region {
            x0: self.x0.max(o.x0),
            y0: self.y0.max(o.y0),
            x1: self.x1.min(o.x1),
            y1: self.y1.min(o.y1),
        };
        (r.x0 < r.x1 && r.y0 < r.y1).then_some(r)
    }

    /// Whether every pixel of `o` is one of these.
    pub(crate) fn holds(self, o: Region) -> bool {
        self.x0 <= o.x0 && self.y0 <= o.y0 && o.x1 <= self.x1 && o.y1 <= self.y1
    }
}

/// The fewest pixels a box draws in for what it covers to be worked out: smaller ones hide little.
const LEAST_COVER: usize = 256;

/// The most boxes a piece of a band keeps to leave out what's under them.
const MOST_HIDING: usize = 16;

impl Raster {
    /// The pixels `cmd`, just drawn, paints over whole in one opaque color, whatever's under them, of those it
    /// drew in (`bounds`): a box of one opaque color, nothing fading it or drawing it into a layer, covering each
    /// of them whole ([`whole_rect`]) inside every clip's pixels covered whole ([`Whole`]). [`Raster::fill`] puts
    /// such a box's color in each of those pixels, at coverage 1.
    pub(crate) fn cover(&self, cmd: &Cmd, bounds: Option<Region>) -> Option<Region> {
        let Cmd::Fill {
            shape,
            paint: Paint::Solid(c),
            joins,
        } = cmd
        else {
            return None;
        };
        let reg = bounds?;
        if c.a != 1.0
            || *joins != [false; 4]
            || self.alpha != 1.0
            || self.per_pixel
            || self.layers.len() > 1
            || self.reach.get().is_some()
            || reg.area() < LEAST_COVER
        {
            return None;
        }
        let mut cover = whole_rect(shape, &self.xf(), reg)?;
        for clip in &self.clips {
            let Whole::Rect(w) = clip.whole else { return None };
            cover = cover.meet(w)?;
        }
        Some(cover)
    }

    /// The pixels of those `cmd`, just drawn, drew in (`bounds`) that it leaves as they were: a border's, covered
    /// whole by its inner box ([`whole_rect`]). Its coverage there is the outer box's less the inner's, none, and
    /// [`Raster::border`] puts nothing where it has none.
    pub(crate) fn hole(&self, cmd: &Cmd, bounds: Option<Region>) -> Option<Region> {
        let Cmd::Border { outer, widths, .. } = cmd else {
            return None;
        };
        let reg = bounds?;
        if self.per_pixel || self.layers.len() > 1 || self.reach.get().is_some() || reg.area() < LEAST_COVER {
            return None;
        }
        whole_rect(&outer.inset(*widths), &self.xf(), reg)
    }

    /// Blends `c` over pixels `a..b` of row `y`, each covered `cov`, as [`Raster::put_run`] does, but for those
    /// later commands paint over whole ([`Raster::hidden`]).
    pub(crate) fn put_shown(&mut self, y: usize, a: usize, b: usize, c: [f32; 4], cov: f32) {
        let hidden = std::mem::take(&mut self.hidden);
        shown(&hidden, y, (a, b), &mut |a, b| self.put_run(y, a, b, c, cov));
        self.hidden = hidden;
    }
}

/// Calls `f` with the runs of pixels `a..b` of row `y` that none of `hidden` has.
fn shown(hidden: &[Region], y: usize, (a, b): (usize, usize), f: &mut impl FnMut(usize, usize)) {
    if a >= b {
        return;
    }
    let Some((h, rest)) = hidden.split_first() else {
        return f(a, b);
    };
    if h.y0 <= y && y < h.y1 && h.x0 < b && a < h.x1 {
        shown(rest, y, (a, h.x0.max(a)), f);
        shown(rest, y, (h.x1.min(b), b), f);
    } else {
        shown(rest, y, (a, b), f);
    }
}

/// A rectangle of `reg` that `s`, drawn through `xf`, covers whole: rows that [`interior`] finds the same columns
/// in, around the box's middle row, and those columns; perhaps not all it covers whole. A plain rectangle's rows
/// with any interior have the same columns; a rounded box's away from its corners do, and the rows of its corners
/// the same as one another, fewer or as many: either way, those with the middle row's columns are an interval,
/// whose ends are found and checked.
pub(crate) fn whole_rect(s: &RRect, xf: &Xf, reg: Region) -> Option<Region> {
    if !xf.moves_only() || reg.x0 >= reg.x1 || reg.y0 >= reg.y1 {
        return None;
    }
    let r = s.rect;
    let ey = f64::from(xf.fwd[5]);
    let (top, bottom) = (f64::from(r.y), f64::from(r.bottom()));
    let middle = (top + bottom) / 2.0 + ey;
    if !middle.is_finite() {
        return None;
    }
    let mid = (middle.max(0.0) as usize).clamp(reg.y0, reg.y1 - 1);
    let cols = interior(s, xf, mid, reg);
    if cols.0 >= cols.1 {
        return None;
    }
    // The rows away from the corners (all a plain rectangle's), worked out, then checked row by row from there:
    // a center `y + 0.5 - ey` at least the corner (or the margin) inside, as `interior` takes them.
    let inset = match s.is_rect() {
        true => 0.0,
        false => {
            let half = (f64::from(r.w) / 2.0).min(f64::from(r.h) / 2.0);
            let corner = s.radii.iter().fold(0.0f64, |m, &v| m.max(f64::from(v))).min(half);
            corner.max(MARGIN) - 0.5
        }
    };
    let row = |v: f64| v.clamp(0.0, reg.y1 as f64) as usize;
    let mut y0 = row((top + inset + ey).ceil()).clamp(reg.y0, mid);
    let mut y1 = row((bottom - inset + ey).floor()).clamp(mid + 1, reg.y1);
    let same = |y: usize| interior(s, xf, y, reg) == cols;
    while y0 < mid && !same(y0) {
        y0 += 1;
    }
    while y0 > reg.y0 && same(y0 - 1) {
        y0 -= 1;
    }
    while y1 > mid + 1 && !same(y1 - 1) {
        y1 -= 1;
    }
    while y1 < reg.y1 && same(y1) {
        y1 += 1;
    }
    Some(Region {
        x0: cols.0,
        y0,
        x1: cols.1,
        y1,
    })
}

/// The boxes that paint over pixels of a band whole ([`Raster::cover`]), for the commands before them: what's
/// all under them isn't drawn, and runs under them are left out.
#[derive(Default)]
pub(super) struct Hiding {
    /// The boxes, from the last command back, each cut to the band's pieces.
    boxes: Vec<Region>,
    /// For each of the commands drawn in the band, how many of `boxes` are after it.
    after: Vec<u32>,
}

impl Hiding {
    /// Finds the boxes of `cmds` (those drawn in the band, in order), `covers` being what each paints over whole,
    /// that are in `area` (all the band's pieces): from the last back, as many as are kept, and none that one after
    /// it has.
    pub(super) fn find(&mut self, cmds: &[u32], covers: &[Option<Region>], area: Region) {
        let Hiding { boxes, after } = self;
        boxes.clear();
        after.clear();
        after.resize(cmds.len(), 0);
        for (k, &i) in cmds.iter().enumerate().rev() {
            after[k] = boxes.len() as u32;
            if boxes.len() < MOST_HIDING
                && let Some(c) = covers[i as usize].and_then(|c| c.meet(area))
                && !boxes.iter().any(|b| b.holds(c))
            {
                boxes.push(c);
            }
        }
    }

    /// The boxes after the command `k`th of those drawn in the band.
    pub(super) fn after(&self, k: usize) -> &[Region] {
        &self.boxes[..self.after[k] as usize]
    }
}
