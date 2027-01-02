//! Paths covered exactly, per pixel, from their edges: a path's lines and quadratic curves, binned into tiles, that
//! both renderers read the same way. paint.wgsl's paths.wgsl covers a pixel with a program in its stops buffer; the
//! CPU renderer covers it with the same program, with the same math ([`coverage`]), so the two agree.
//!
//! A pixel's coverage comes from its center: whether it's inside (the winding number there, counted exactly over
//! lines and curves), and how far the nearest edge that bounds the fill is, in device pixels, carried through the
//! transform's Jacobian at the pixel. That edge, taken as straight across the pixel, covers it as
//! `cpu::edge_coverage` has it. So a path stays sharp at any zoom, through any transform and perspective,
//! with nothing rasterized ahead.
//!
//! A program is made for a path once, at a scale (a device pixel's size in the path's units, [`unit_of`]): its
//! tiles are a few device pixels square there, each listing the edges near it, so a pixel reads only those. Edges
//! to one side of a tile that cross all of its rows add to its winding number once, ahead; those that cross some
//! are listed as winding only. A pixel counts along a ray toward whichever side of its tile lists fewer. A closed
//! contour wholly to one side of a tile winds none of its pixels, so its edges are left out there: the gaps between
//! a fill's scattered shapes list nothing and cover nothing, as do the tiles around them. A tile that would list
//! more than [`MAX_TILE_ENTRIES`], at the finest tiles allowed, makes no program: the path is drawn from a mask
//! instead.

pub mod curve;
mod cut;
mod stroke;

#[cfg(test)]
mod tests;

use crate::paint::cpu::{Xf, edge_coverage};
use crate::paint::vector::{self, FillRule, LineCap, LineJoin, Path, PathStyle, Point, Seg, Transform};
use curve::*;
#[cfg(test)]
pub(crate) use cut::CUT;
pub use cut::Cut;
use ruin_css::sort::Sort as _;

/// A program's stops: two floats each, as the GPU renderer's stops buffer holds them. Integers (offsets, counts,
/// flags) are whole floats, exact below 2^24.
pub type Stops = Vec<[f32; 2]>;

/// The most entries a tile lists (paths.wgsl `MAX_TILE_ENTRIES`): a pixel reads at most this many edges.
pub const MAX_TILE_ENTRIES: usize = 64;

/// A tile's side, in device pixels, to begin with, and the least it's halved to when a tile lists too many edges.
const TILE_PX: f32 = 8.0;
const MIN_TILE_PX: f32 = 4.0;

/// The most tiles along a side to begin with, and when halving them.
const MAX_GRID: f32 = 96.0;
const MAX_FINE_GRID: f32 = 192.0;

/// How far past a tile, in device pixels, edges are listed for its pixels' distances: past
/// [`CULL`], so a pixel finds every edge that changes its coverage.
const MARGIN_PX: f32 = 1.0;

/// How near, in device pixels, an edge must be to a pixel's center to change its coverage: past the half
/// diagonal, an edge covers a pixel wholly or not at all (paths.wgsl `CULL`).
pub const CULL: f32 = 0.75;

/// How much the transform around a path's program may scale it from the scale it was made for, at least and at
/// most, for it to cover the path as one made for the new scale does, within rounding: zoomed out, its margin
/// still reaches [`CULL`]; zoomed in, its tolerance stays under a twentieth of a pixel.
#[doc(hidden)]
pub const PROGRAM_SCALES: [f32; 2] = [CULL / MARGIN_PX, 2.0];

/// The largest a program may be, in stops: offsets in entries stay whole floats.
const MAX_STOPS: usize = 1 << 20;

/// How far a cubic curve's quadratic pieces may stray from it, in device pixels.
const CUBIC_TOLERANCE_PX: f32 = 0.02;

/// How far, in pixels, the points of a fill's subpath may stray from one line for it to be taken as covering
/// nothing ([`flat`]): no pixel's coverage reaches it, well under a level of 8-bit color.
const FLAT_PX: f32 = 1.0 / 1024.0;

/// The shortest line, in device pixels, a dash starts or ends with ([`dashed`]).
const SHORTEST_PX: f32 = 1.0 / 64.0;

// The header's stops (paths.wgsl reads them by these indices).
/// Mode word and the program's length.
const H_MODE: usize = 0;
/// Columns and rows of tiles.
const H_GRID: usize = 1;
/// The tiles' top-left corner, in the path's units.
const H_ORIGIN: usize = 2;
/// One over a tile's side, along x and y.
const H_INV_TILE: usize = 3;
/// The transform from the command's coordinates to the path's, in three stops: (a, b), (c, d), (e, f).
const H_MATRIX: usize = 4;
/// A stroke's half width and miter limit.
const H_STROKE: usize = 7;
/// Where the tiles and the entries start.
const H_AT: usize = 8;
const HEADER: usize = 9;

// The mode word: how a path is covered; a stroke's cap and join after it.
pub const MODE_NONZERO: u32 = 0;
pub const MODE_EVEN_ODD: u32 = 1;
pub const MODE_STROKE: u32 = 2;
const CAP_SHIFT: u32 = 2;
const JOIN_SHIFT: u32 = 4;

// An entry: the stop of an edge's first point, times ENTRY, and what it is.
const ENTRY: u32 = 16;
/// A quadratic curve (its control point next, then its end); a line otherwise (its end next).
pub const ENTRY_QUAD: u32 = 1;
/// A fill's edge that only winds, for a pixel in a tile it's to one side of.
pub const ENTRY_WINDING: u32 = 2;
/// A stroke's piece whose start, or end, is an end of an open subpath, capped.
pub const ENTRY_START_CAP: u32 = 2;
pub const ENTRY_END_CAP: u32 = 4;
/// A stroke's miter join at the point: its tangents from the points before and after.
pub const ENTRY_MITER: u32 = 8;
/// A stroke's dot: a subpath of no length, capped round or square.
pub const ENTRY_DOT: u32 = 9;
/// A stroke's piece that joins the next one less than half the stroke's width from a flat end, which its round end
/// there would stand out past: a copy of its points, with the points of its neighbors before and after as any
/// piece's, and then the subpath's start and the point it comes from, and the subpath's end and the point before it.
/// Each two are the same where the end isn't near; a piece that is the first, or the last, starts or ends there. A
/// curve's is one more.
pub const ENTRY_NEAR_END: u32 = 10;

// A tile's second float: its entry count, whether it counts along a ray toward -x, and its winding number ahead.
const TILE_LEFT: u32 = 1024;
const TILE_BACKDROP: u32 = 2048;
const BACKDROP_BIAS: i32 = 4096;

/// A path made into a program, and the rectangle it covers anything in, in the command's coordinates. A path that
/// draws nothing makes one with no stops ([`PathProgram::is_empty`]).
#[derive(Clone, Debug, PartialEq)]
pub struct PathProgram {
    pub stops: Stops,
    pub bounds: [f32; 4],
}

impl PathProgram {
    const EMPTY: PathProgram = PathProgram {
        stops: Vec::new(),
        bounds: [0.0; 4],
    };

    /// Whether it draws nothing.
    pub fn is_empty(&self) -> bool {
        self.stops.is_empty()
    }
}

/// What a pixel whose center is in a tile of a program is covered by: nothing, everything, or what the edges
/// listed for the tile make of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TileCover {
    Outside,
    Inside,
    Edges,
}

/// A program's tiles in the command's coordinates: where their columns and rows begin and end (`cols + 1` and
/// `rows + 1` of them, in order) and what each covers, row by row. [`coverage`] is 0 at every pixel center in an
/// [`TileCover::Outside`] tile and 1 in an [`TileCover::Inside`] one, whatever transform it's drawn through, so a
/// renderer may skip the first and fill the second plainly.
#[derive(Clone, Debug, PartialEq)]
pub struct TileGrid {
    pub cols: usize,
    pub rows: usize,
    pub xs: Vec<f32>,
    pub ys: Vec<f32>,
    pub covers: Vec<TileCover>,
    /// The edges each tile lists, row by row: what a pixel in it reads.
    pub entries: Vec<u32>,
}

impl PathProgram {
    /// Its tiles, when its matrix only scales and moves them (so they're rectangles in the command's
    /// coordinates); `None` for any other, or one that draws nothing.
    pub fn tiles(&self) -> Option<TileGrid> {
        let prog = &self.stops;
        if prog.len() < HEADER {
            return None;
        }
        let [a, b] = prog[H_MATRIX];
        let [c, d] = prog[H_MATRIX + 1];
        let [e, f] = prog[H_MATRIX + 2];
        if b != 0.0 || c != 0.0 || !(a > 0.0 && d > 0.0) {
            return None;
        }
        let (cols, rows) = (prog[H_GRID][0] as usize, prog[H_GRID][1] as usize);
        let [ox, oy] = prog[H_ORIGIN];
        let [ix, iy] = prog[H_INV_TILE];
        let at = prog[H_AT][0] as usize;
        if cols == 0 || rows == 0 || prog.len() < at + cols * rows {
            return None;
        }
        let xs = (0..=cols).map(|i| (ox + i as f32 / ix - e) / a).collect();
        let ys = (0..=rows).map(|i| (oy + i as f32 / iy - f) / d).collect();
        let stroke = prog[H_MODE][0] as u32 & 3 == MODE_STROKE;
        let even_odd = prog[H_MODE][0] as u32 & 3 == MODE_EVEN_ODD;
        let covers = prog[at..at + cols * rows]
            .iter()
            .map(|tile| {
                let word = tile[1] as u32;
                if !word.is_multiple_of(TILE_LEFT) {
                    return TileCover::Edges;
                }
                // As `coverage` takes a tile no edge reaches.
                let w = (word / TILE_BACKDROP) as i32 - BACKDROP_BIAS;
                let inside = !stroke && if even_odd { w % 2 != 0 } else { w != 0 };
                if inside { TileCover::Inside } else { TileCover::Outside }
            })
            .collect();
        let entries = prog[at..at + cols * rows]
            .iter()
            .map(|tile| (tile[1] as u32 % TILE_LEFT).min(MAX_TILE_ENTRIES as u32))
            .collect();
        Some(TileGrid {
            cols,
            rows,
            xs,
            ys,
            covers,
            entries,
        })
    }

    /// For a stroke made for pixels `unit` of its units across ([`program`]), where in each of `g`'s tiles (its
    /// [`PathProgram::tiles`]) it may cover anything, in the command's coordinates: the boxes of the pieces the
    /// tile lists, grown by as far as each reaches past its points and the margin the tiles list them within,
    /// within the tile, as rectangles that don't overlap ([`StrokeInk`]). A thin line across a row of tiles covers
    /// a sliver of each; where two cross, the tile holds a band across it and slivers above and below. `None` for a
    /// fill, whose tiles' insides it covers whole.
    pub fn stroke_ink(&self, g: &TileGrid, unit: f32) -> Option<StrokeInk> {
        let prog = &self.stops;
        if prog.len() < HEADER || prog[H_MODE][0] as u32 & 3 != MODE_STROKE {
            return None;
        }
        let (a, d) = (prog[H_MATRIX][0], prog[H_MATRIX + 1][1]);
        let [e, f] = prog[H_MATRIX + 2];
        let [hw, limit] = prog[H_STROKE];
        // As the tiles list the pieces within it of the pixels they hold (`walk`), and no other piece covers them.
        let margin = MARGIN_PX * unit;
        // A square cap reaches past an end by its half width across its diagonal; a miter, its limit.
        let body = hw * std::f32::consts::SQRT_2 + margin;
        let miter = hw * limit.max(1.0) + margin;
        let (tiles_at, entries_at) = (prog[H_AT][0] as usize, prog[H_AT][1] as usize);
        let entry = |j: usize| prog.get(entries_at + j / 2).map(|s| s[j % 2] as u32);
        let mut ink = StrokeInk {
            rects: Vec::new(),
            starts: Vec::with_capacity(g.cols * g.rows + 1),
        };
        let mut boxes: Vec<[f32; 4]> = Vec::new();
        let mut levels: Vec<f32> = Vec::new();
        let mut spans: Vec<[f32; 2]> = Vec::new();
        for k in 0..g.cols * g.rows {
            ink.starts.push(ink.rects.len());
            let tile = prog.get(tiles_at + k)?;
            let start = tile[0] as usize;
            let count = (tile[1] as u32 % TILE_LEFT) as usize;
            let (col, row) = (k % g.cols, k / g.cols);
            let cell = [g.xs[col], g.ys[row], g.xs[col + 1], g.ys[row + 1]];
            boxes.clear();
            for j in start..start + count {
                let e_ = entry(j)?;
                let at = (e_ / ENTRY) as usize;
                let (points, grow) = match e_ % ENTRY {
                    ENTRY_DOT => (at..at + 1, body),
                    ENTRY_MITER => (at..at + 1, miter),
                    flags => (at..at + 2 + (flags & ENTRY_QUAD) as usize, body),
                };
                let mut r = [f32::INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY];
                for p in prog.get(points)? {
                    r = [
                        r[0].min(p[0] - grow),
                        r[1].min(p[1] - grow),
                        r[2].max(p[0] + grow),
                        r[3].max(p[1] + grow),
                    ];
                }
                // From the program's coordinates to the command's, within the tile.
                let b = [
                    ((r[0] - e) / a).max(cell[0]),
                    ((r[1] - f) / d).max(cell[1]),
                    ((r[2] - e) / a).min(cell[2]),
                    ((r[3] - f) / d).min(cell[3]),
                ];
                if b[0] < b[2] && b[1] < b[3] {
                    boxes.push(b);
                }
            }
            if let [b] = boxes[..] {
                ink.rects.push(b);
                continue;
            }
            // Bands between the levels the boxes start and end at, each across the spans the boxes there cover.
            levels.clear();
            levels.extend(boxes.iter().flat_map(|b| [b[1], b[3]]));
            levels.order_by(f32::total_cmp);
            levels.dedup();
            for w in levels.windows(2) {
                let (y0, y1) = (w[0], w[1]);
                spans.clear();
                spans.extend(boxes.iter().filter(|b| b[1] <= y0 && b[3] >= y1).map(|b| [b[0], b[2]]));
                spans.order_by(|p, q| p[0].total_cmp(&q[0]));
                let mut run: Option<[f32; 2]> = None;
                for &s in &spans {
                    run = match run {
                        Some(r) if s[0] <= r[1] => Some([r[0], r[1].max(s[1])]),
                        Some(r) => {
                            ink.rects.push([r[0], y0, r[1], y1]);
                            Some(s)
                        }
                        None => Some(s),
                    };
                }
                if let Some(r) = run {
                    ink.rects.push([r[0], y0, r[1], y1]);
                }
            }
        }
        ink.starts.push(ink.rects.len());
        Some(ink)
    }
}

impl PathProgram {
    /// For a stroke made for pixels `unit` of its units across ([`program`]), what it covers in `rect` (in the
    /// command's coordinates, over `g`'s tiles, its [`PathProgram::tiles`]) when there its tiles list one piece
    /// that reaches it, the same straight line level or upright, and none of the others reaches it (as
    /// [`PathProgram::stroke_ink`] grows them): the rectangle of the line's body in the command's coordinates, from
    /// end to end and its half width either side, a square cap's half width past an end it caps; and a device
    /// pixel's width and height there. In `rect` the stroke covers just that, as a plain fill of it would
    /// (paths.wgsl `stroke_segment`): an end it joins another piece at is where that piece reaches too. `None` for
    /// any other, or a round cap.
    pub fn lone_line(&self, g: &TileGrid, rect: [f32; 4], unit: f32) -> Option<([f32; 4], [f32; 2])> {
        let prog = &self.stops;
        if prog.len() < HEADER || prog[H_MODE][0] as u32 & 3 != MODE_STROKE {
            return None;
        }
        let mode = prog[H_MODE][0] as u32;
        let (a, d) = (prog[H_MATRIX][0], prog[H_MATRIX + 1][1]);
        let [ex, fy] = prog[H_MATRIX + 2];
        let [hw, limit] = prog[H_STROKE];
        let margin = MARGIN_PX * unit;
        let body = hw * std::f32::consts::SQRT_2 + margin;
        let miter = hw * limit.max(1.0) + margin;
        let (tiles_at, entries_at) = (prog[H_AT][0] as usize, prog[H_AT][1] as usize);
        // The tiles it overlaps: from the one its top left corner is in to the last that starts before its far sides.
        let cols = g.xs.partition_point(|&x| x <= rect[0]).saturating_sub(1)
            ..g.xs.partition_point(|&x| x < rect[2]).min(g.cols);
        let rows = g.ys.partition_point(|&y| y <= rect[1]).saturating_sub(1)
            ..g.ys.partition_point(|&y| y < rect[3]).min(g.rows);
        let mut lone = None;
        for row in rows {
            for col in cols.clone() {
                let tile = prog.get(tiles_at + row * g.cols + col)?;
                let start = tile[0] as usize;
                let cell = [
                    g.xs[col].max(rect[0]),
                    g.ys[row].max(rect[1]),
                    g.xs[col + 1].min(rect[2]),
                    g.ys[row + 1].min(rect[3]),
                ];
                for j in start..start + (tile[1] as u32 % TILE_LEFT) as usize {
                    let e = prog.get(entries_at + j / 2)?[j % 2] as u32;
                    let at = (e / ENTRY) as usize;
                    let (points, grow) = match e % ENTRY {
                        ENTRY_DOT => (at..at + 1, body),
                        ENTRY_MITER => (at..at + 1, miter),
                        flags => (at..at + 2 + (flags & ENTRY_QUAD) as usize, body),
                    };
                    let mut r = [f32::INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY];
                    for p in prog.get(points)? {
                        r = [r[0].min(p[0]), r[1].min(p[1]), r[2].max(p[0]), r[3].max(p[1])];
                    }
                    let reaches = (r[0] - grow - ex) / a < cell[2]
                        && (r[2] + grow - ex) / a > cell[0]
                        && (r[1] - grow - fy) / d < cell[3]
                        && (r[3] + grow - fy) / d > cell[1];
                    if !reaches {
                        continue;
                    }
                    if lone.is_some_and(|l| l != e) {
                        return None;
                    }
                    lone = Some(e);
                }
            }
        }
        let e = lone?;
        let flags = e % ENTRY;
        if flags & (ENTRY_QUAD | ENTRY_MITER) != 0 {
            return None;
        }
        let at = (e / ENTRY) as usize;
        let (p, q) = (*prog.get(at)?, *prog.get(at + 1)?);
        let level = p[1] == q[1];
        if (!level && p[0] != q[0]) || p == q {
            return None;
        }
        let capped = |end: u32| flags & end != 0;
        let round = (mode >> CAP_SHIFT) & 3 == 1;
        if round && (capped(ENTRY_START_CAP) || capped(ENTRY_END_CAP)) {
            return None;
        }
        let reach = if (mode >> CAP_SHIFT) & 3 == 2 { hw } else { 0.0 };
        let ext = |end: u32| if capped(end) { reach } else { 0.0 };
        // Along the line, from its start to its end, each grown by its cap.
        let (along, at_) = if level { (0, 1) } else { (1, 0) };
        let (s, t) = (p[along], q[along]);
        let (lo, hi) = if s < t {
            (s - ext(ENTRY_START_CAP), t + ext(ENTRY_END_CAP))
        } else {
            (t - ext(ENTRY_END_CAP), s + ext(ENTRY_START_CAP))
        };
        let mut r = [0.0; 4];
        r[along] = lo;
        r[along + 2] = hi;
        r[at_] = p[at_] - hw;
        r[at_ + 2] = p[at_] + hw;
        // From the program's coordinates to the command's.
        let rect = [(r[0] - ex) / a, (r[1] - fy) / d, (r[2] - ex) / a, (r[3] - fy) / d];
        Some((rect, [unit / a, unit / d]))
    }
}

/// Where a stroke may cover anything in each of its program's tiles ([`PathProgram::stroke_ink`]): rectangles in
/// the command's coordinates that don't overlap, tile `k`'s `rects[starts[k]..starts[k + 1]]`.
pub struct StrokeInk {
    pub rects: Vec<[f32; 4]>,
    pub starts: Vec<usize>,
}

impl StrokeInk {
    /// Tile `k`'s rectangles.
    pub fn of(&self, k: usize) -> &[[f32; 4]] {
        &self.rects[self.starts[k]..self.starts[k + 1]]
    }
}

/// A device pixel's size in the path's units, at most, drawn through `t` inside `xf` (`cmd_bounds` is where it
/// is, in the command's coordinates): the scale its program is made for. `None` for a path flattened to nothing.
pub fn unit_of(xf: &Xf, t: &Transform, cmd_bounds: [f32; 4]) -> Option<f32> {
    let u = match &xf.persp {
        Some(p) => vector::projective_reach(&p.fwd, &p.inv, cmd_bounds) / min_scale(t),
        None => 1.0 / min_scale(&vector::concat(&xf.fwd, t)),
    };
    (u.is_finite() && u > 0.0).then_some(u)
}

/// `unit` ([`unit_of`]) made coarser to the power of two at or above it, and how many times coarser: a program
/// made for it is made the same at any scale from that power of two's to twice it.
pub(crate) fn snap_unit(unit: f32) -> (f32, f32) {
    let snapped = unit.log2().ceil().exp2();
    if snapped.is_finite() && snapped > 0.0 {
        (snapped, snapped / unit)
    } else {
        (unit, 1.0)
    }
}

/// What the programs of the paths inside a transform are made for.
#[derive(Clone, Copy, Debug)]
#[doc(hidden)]
pub enum Units {
    /// The scale they're drawn at ([`unit_of`]).
    Drawn,
    /// The power of two at or below it ([`snap_unit`]): the same program from there to twice it.
    PowerOfTwo,
    /// The scale a zoomed transform that scales evenly was cut for, in device pixels to its unit, and the transform
    /// from its coordinates to those of the commands drawn through the open one: the same program at any scale a
    /// patch gives it, as long as [`keeps_cut`] says so.
    Cut(f32, Transform),
    /// The scale picked for a transition's or an animation's whole range of them ([`motion_cut`]), in device pixels
    /// to a unit of the commands drawn through the open transform: the same program at any time.
    Motion(f32),
}

impl Units {
    /// The unit a program for a path drawn through `t` inside `xf` is made for (`cmd_bounds` as [`unit_of`] has
    /// them), and how many times coarser than [`unit_of`]'s it is.
    #[doc(hidden)]
    pub fn unit(&self, xf: &Xf, t: &Transform, cmd_bounds: [f32; 4]) -> Option<(f32, f32)> {
        // Whatever it's drawn at now, which may be nothing at all (it grows from a point).
        if let Units::Motion(scale) = *self {
            let unit = 1.0 / (scale * min_scale(t));
            return (unit.is_finite() && unit > 0.0).then_some((unit, 1.0));
        }
        let drawn = unit_of(xf, t, cmd_bounds)?;
        match *self {
            Units::Drawn => Some((drawn, 1.0)),
            Units::PowerOfTwo => Some(snap_unit(drawn)),
            Units::Cut(scale, rel) => {
                let unit = 1.0 / (scale * min_scale(&vector::concat(&rel, t)));
                (unit.is_finite() && unit > 0.0).then_some((unit, unit / drawn))
            }
            Units::Motion(_) => unreachable!("returned above"),
        }
    }
}

/// The scale to cut a zoomed transform's programs for ([`Units::Cut`]) when it's drawn at `scale`: one that leaves
/// it in the middle of [`PROGRAM_SCALES`], so a zoom patches 1.6 times in or out from there before it's cut again
/// whichever way it goes on (an ease that overshoots, a flight out and in again).
#[doc(hidden)]
pub fn cut_for(scale: f32) -> f32 {
    let [lo, hi] = PROGRAM_SCALES;
    scale / (lo * hi).sqrt()
}

/// The most a transform may scale a mask, which is as sharp as the edges it was made from up to there.
#[doc(hidden)]
pub const MASK_SCALE: f32 = 1.0 + 1e-4;

/// The scale to make programs for ([`Units::Motion`]) inside a transform the clock scales from `least` to `most`:
/// the finest whose margin reaches far enough at the least ([`PROGRAM_SCALES`]), but no coarser than a quarter of
/// the most. (One that grows from a point then lists edges a little short while it's under a fifth of its size,
/// and strays from its curves by under a tenth of a pixel at its most.)
#[doc(hidden)]
pub fn motion_cut([least, most]: [f32; 2]) -> f32 {
    (least / PROGRAM_SCALES[0]).max(most / 4.0).min(most)
}

/// How much farther than the end of a zoom [`cut_toward`] puts the end of a cut's [`PROGRAM_SCALES`], for an end
/// guessed a little short.
const PAST_END: f32 = 1.04;

/// The scale to cut a zoomed transform's programs for ([`Units::Cut`]) when it's drawn at `scale` and was at
/// `trail` the two times it changed before (0 for not known): where it's going, as an ease toward a scale (an
/// app's each frame, a game's map flying to a place) goes there, each step a part of the last, so one cut lasts
/// the flight. One that ends within a cut is cut with its end near one end of the cut's range, the rest of it
/// for the way back; one speeding up, or going on farther than a cut reaches, with the range ahead of it; one that
/// turned back, or a first change, in the middle ([`cut_for`]).
#[doc(hidden)]
pub fn cut_toward(trail: [f32; 2], scale: f32) -> f32 {
    let [lo, hi] = PROGRAM_SCALES;
    let [was, then] = trail;
    let (last, step) = (then - was, scale - then);
    if was <= 0.0 || then <= 0.0 || scale <= 0.0 || last * step <= 0.0 {
        return cut_for(scale);
    }
    let zooming_in = step > 0.0;
    let ahead = if zooming_in {
        scale / (lo * PAST_END)
    } else {
        scale * PAST_END / hi
    };
    // Each step `part` of the one before, it ends that much again past each.
    let part = step / last;
    if part >= 1.0 {
        return ahead;
    }
    let end = scale + step * part / (1.0 - part);
    let cut = if zooming_in {
        end * PAST_END / hi
    } else {
        end / (lo * PAST_END)
    };
    let r = scale / cut;
    if end > 0.0 && cut.is_finite() && r >= lo && r <= hi {
        cut
    } else {
        ahead
    }
}

/// Whether a transform cut for `cut` ([`Units::Cut`]) keeps its programs drawn at `scale`: within
/// [`PROGRAM_SCALES`] of it, and a little past, so a build keeps the cut that a patch kept, whatever the rounding.
#[doc(hidden)]
pub fn keeps_cut(scale: f32, cut: f32) -> bool {
    let [lo, hi] = PROGRAM_SCALES;
    let r = scale / cut;
    r >= lo * (1.0 - 1e-4) && r <= hi * (1.0 + 1e-4)
}

/// How much a transform that scales evenly (turned or not) scales lengths; `None` for one that scales some ways
/// more than others, or not at all. ([`min_scale`] rounds a little away from [`max_scale`] for one that does.)
#[doc(hidden)]
pub fn even_scale(t: &Transform) -> Option<f32> {
    let (most, least) = (max_scale(t), min_scale(t));
    (least > 0.0 && most.is_finite() && most - least <= most * 1e-3).then_some(most)
}

/// `path`'s dashes, open lines (and closed ones where the first and last meet), in its own coordinates: flattened
/// through `t` as a mask's stroke is, so it's dashed where the mask's is. A dash that ends right after one of the
/// curve's points, or starts right before one, leaves that point out: rounding alone would say which way the flat end
/// of so short a line faces.
fn dashed(path: &Path, t: &Transform, d: &vector::Dash) -> Path {
    let (mut lines, mut dashes) = (vector::Polylines::default(), vector::Polylines::default());
    vector::flatten(path, t, &vector::IDENTITY, &mut lines);
    vector::dash(&lines, d, &mut dashes);
    let mut segs = Vec::new();
    let least = SHORTEST_PX / max_scale(t);
    let mut points = Vec::new();
    for (line, closed) in dashes.iter() {
        points.clear();
        points.extend_from_slice(line);
        let short = |p: Point, q: Point| (p[0] - q[0]).hypot(p[1] - q[1]) < least;
        while !closed && points.len() > 2 && short(points[0], points[1]) {
            points.remove(1);
        }
        while !closed && points.len() > 2 && short(points[points.len() - 2], points[points.len() - 1]) {
            points.remove(points.len() - 2);
        }
        let Some((&first, rest)) = points.split_first() else {
            continue;
        };
        segs.push(Seg::Move(first));
        segs.extend(rest.iter().map(|&p| Seg::Line(p)));
        if closed {
            segs.push(Seg::Close);
        }
    }
    Path::from_segs(segs)
}

/// Whether a path drawn inside `xf` is covered from its edges rather than from a mask. A mask is rasterized in the
/// command's coordinates and drawn through `xf`, filtered bilinearly: while `xf` doesn't stretch it (it moves,
/// turns or shrinks it), a texel covers a pixel at most, and reading it costs a third of covering the pixel from
/// the edges. Through a transform that magnifies it, or in perspective, its texels would show; such a path is
/// covered from its edges, sharp at any zoom.
pub fn from_edges(xf: &Xf) -> bool {
    xf.persp.is_some() || max_scale(&xf.fwd) > MASK_SCALE
}

/// The most texels a path's mask may have: a bigger one (a continent filling a map at a high pixel ratio) would
/// crowd the GPU renderer's atlas, which one frame's big masks can fill, and takes long to rasterize. Such a path is
/// covered from its edges instead, which needs no room at any size.
pub const MOST_MASK_TEXELS: f32 = 1024.0 * 1024.0;

/// The longest a path's bounds may be for a mask, which is cut off past [`MAX_PATH_MASK`] texels: that, less room for
/// a stroke around them ([`too_long`]).
///
/// [`MAX_PATH_MASK`]: crate::paint::cpu::MAX_PATH_MASK
const LONGEST_MASK: f32 = crate::paint::cpu::MAX_PATH_MASK as f32 - 128.0;

/// Whether a mask of what's in `bounds`, and `around` them at each side, would be cut off.
pub(crate) fn too_long(bounds: [f32; 4], around: f32) -> bool {
    let long = (bounds[2] - bounds[0]).max(bounds[3] - bounds[1]);
    long + 2.0 * (around - 64.0).max(0.0) > LONGEST_MASK
}

/// How far `style`, drawn through `t`, reaches past its path's bounds at most: a stroke's corners and square ends.
fn reach(style: &PathStyle, t: &Transform) -> f32 {
    let PathStyle::Stroke(s) = style else {
        return 0.0;
    };
    let corner = match s.join {
        LineJoin::Miter => s.miter_limit.max(std::f32::consts::SQRT_2),
        _ => std::f32::consts::SQRT_2,
    };
    0.5 * s.width * max_scale(t) * corner
}

/// Whether `path`, drawn through `t` as `style` says inside `xf`, is covered from its edges: where [`path_from_edges`]
/// says so, where its stroke would be cut off in a mask, or where it's [`Path::live`], made again for every frame, whose
/// mask would be rasterized for one frame alone. A big thin stroke is too ([`sparse`]).
pub fn covers(path: &Path, t: &Transform, style: &PathStyle, xf: &Xf, bounds: [f32; 4]) -> bool {
    path.is_live() || path_from_edges(xf, bounds) || too_long(bounds, reach(style, t))
}

/// The fewest texels a mask of a stroke that's nearly all empty has for the stroke to be covered from its edges
/// ([`sparse`]): two pages of the GPU renderer's atlas.
const SPARSE_TEXELS: f32 = 2.0 * 256.0 * 256.0;

/// The most of its mask such a stroke may cover.
const SPARSE_INK: f32 = 1.0 / 8.0;

/// Whether `path`, drawn through `t`, is a stroke whose mask would be big and nearly all empty: a chart's line, or its
/// grid. Both renderers cover it from its edges, whatever [`covers`] says: its pieces shade slivers around its lines,
/// and a line that changes needs no texture, where its mask would be rasterized over the whole chart again, and take
/// that much of the atlas for each frame's line. `bounds` is where it is in the command's coordinates, as
/// [`bounds_through`] has it.
#[doc(hidden)]
pub fn sparse(path: &Path, t: &Transform, style: &PathStyle, bounds: [f32; 4]) -> bool {
    let PathStyle::Stroke(stroke) = style else {
        return false;
    };
    let texels = (bounds[2] - bounds[0]) * (bounds[3] - bounds[1]);
    if texels < SPARSE_TEXELS {
        return false;
    }
    let width = (stroke.width * max_scale(t)).max(1.0);
    // The longest its lines may be to cover no more than that; each step of a curve is at most as long as the lines
    // between its points.
    let mut left = texels * SPARSE_INK / width;
    if !left.is_finite() {
        return false;
    }
    let (mut start, mut at) = ([0.0; 2], [0.0; 2]);
    for s in path.segs() {
        let (points, n) = match *s {
            Seg::Move(p) => {
                start = vector::apply(t, p);
                at = start;
                continue;
            }
            Seg::Line(p) => ([p; 3], 1),
            Seg::Quad(c, p) => ([c, p, p], 2),
            Seg::Cubic(c1, c2, p) => ([c1, c2, p], 3),
            Seg::Close => {
                left -= (start[0] - at[0]).hypot(start[1] - at[1]);
                at = start;
                continue;
            }
        };
        for p in &points[..n] {
            let p = vector::apply(t, *p);
            left -= (p[0] - at[0]).hypot(p[1] - at[1]);
            at = p;
        }
        if left < 0.0 {
            return false;
        }
    }
    left >= 0.0
}

/// Whether a path drawn inside `xf` is covered from its edges: where [`from_edges`] says so, or where its mask
/// would be bigger than [`MOST_MASK_TEXELS`], or longer than a mask can be. `bounds` is where it is in the command's
/// coordinates, as [`bounds_through`] has it, which a mask's texels are.
pub fn path_from_edges(xf: &Xf, bounds: [f32; 4]) -> bool {
    let (w, h) = (bounds[2] - bounds[0], bounds[3] - bounds[1]);
    from_edges(xf) || w * h > MOST_MASK_TEXELS || too_long(bounds, 0.0)
}

/// How much `t` scales lengths at most (its largest singular value).
#[doc(hidden)]
pub fn max_scale(t: &Transform) -> f32 {
    let [a, b, c, d, ..] = *t;
    let s = a * a + b * b + c * c + d * d;
    let det = a * d - b * c;
    let disc = (s * s - 4.0 * det * det).max(0.0).sqrt();
    ((s + disc) / 2.0).sqrt()
}

/// How much `t` scales lengths at least (its smallest singular value).
#[doc(hidden)]
pub fn min_scale(t: &Transform) -> f32 {
    let [a, b, c, d, ..] = *t;
    let s = a * a + b * b + c * c + d * d;
    let det = a * d - b * c;
    let disc = (s * s - 4.0 * det * det).max(0.0).sqrt();
    ((s - disc) / 2.0).max(0.0).sqrt()
}

/// The bounds of the path's points (its curves' control points too), in its own units.
pub fn path_bounds(path: &Path) -> Option<[f32; 4]> {
    let mut b = Around::NOTHING;
    for s in path.segs() {
        // Curves first, in a branch of their own: most of a path's segments are.
        if let Seg::Cubic(c1, c2, p) = s {
            b = b.add(c1).add(c2).add(p);
            continue;
        }
        b = match s {
            Seg::Move(p) | Seg::Line(p) => b.add(p),
            Seg::Quad(c, p) => b.add(c).add(p),
            Seg::Cubic(..) | Seg::Close => b,
        };
    }
    let [x0, y0, x1, y1] = b.bounds();
    (x0 <= x1 && y0 <= y1).then_some([x0, y0, x1, y1])
}

/// The bounds of the path's points through `t`, in the command's coordinates: where [`unit_of`] measures it.
pub fn bounds_through(path: &Path, t: &Transform) -> Option<[f32; 4]> {
    let [x0, y0, x1, y1] = path_bounds(path)?;
    let mut b = Around::NOTHING;
    for p in [[x0, y0], [x1, y0], [x0, y1], [x1, y1]] {
        b = b.add(&vector::apply(t, p));
    }
    Some(b.bounds())
}

/// The bounds of some points: the least of their x and y, and of those negated. An animation asks for its paths' every
/// frame, and a point is one comparison of four numbers, which doesn't look for a NaN as `f32::min` does: a coordinate
/// that is one is left out by it too.
#[derive(Clone, Copy)]
struct Around([f32; 4]);

impl Around {
    const NOTHING: Around = Around([f32::INFINITY; 4]);

    #[inline(always)]
    fn add(self, &[x, y]: &Point) -> Around {
        let (point, mut least) = ([x, y, -x, -y], self.0);
        for (least, v) in least.iter_mut().zip(point) {
            *least = if v < *least { v } else { *least };
        }
        Around(least)
    }

    fn bounds(self) -> [f32; 4] {
        let [x0, y0, x1, y1] = self.0;
        [x0, y0, -x1, -y1]
    }
}

/// A subpath's points as a program stores them: its start, then a line's end or a curve's control and end for
/// each piece, with whether each piece is a curve.
#[derive(Default)]
pub(crate) struct Contour {
    pub(crate) points: Vec<Point>,
    pub(crate) quads: Vec<bool>,
    pub(crate) closed: bool,
    /// Whether anything was drawn in it, of no length or more (a lone move draws nothing; a stroke caps a
    /// subpath of no length that something drew).
    pub(crate) drawn: bool,
}

impl Contour {
    fn last(&self) -> Point {
        *self.points.last().expect("a contour has its start")
    }

    fn line(&mut self, p: Point) {
        self.drawn = true;
        if p != self.last() {
            self.points.push(p);
            self.quads.push(false);
        }
    }

    fn quad(&mut self, c: Point, p: Point) {
        self.drawn = true;
        let a = self.last();
        // Straight, or nowhere: a line.
        let bend = (c[0] - a[0]) * (p[1] - a[1]) - (c[1] - a[1]) * (p[0] - a[0]);
        if bend == 0.0 && dot2(sub2(c, a), sub2(p, c)) >= 0.0 {
            self.line(p);
            return;
        }
        self.points.extend([c, p]);
        self.quads.push(true);
    }
}

/// The path's subpaths as lines and quadratic curves, cubics turned into quadratics within `tolerance`. Fills
/// close every subpath.
pub(crate) fn contours(path: &Path, tolerance: f32, close_all: bool) -> Vec<Contour> {
    let mut out: Vec<Contour> = Vec::new();
    let mut cur = Contour::default();
    let mut quads = Vec::new();
    let finish = |c: &mut Contour, closed: bool, out: &mut Vec<Contour>| {
        if c.points.is_empty() || !(c.drawn || closed) {
            c.points.clear();
            return;
        }
        if closed || close_all {
            let start = c.points[0];
            c.line(start);
            c.closed = true;
        }
        out.push(std::mem::take(c));
    };
    for s in path.segs() {
        match *s {
            Seg::Move(p) => {
                finish(&mut cur, false, &mut out);
                cur.points.push(p);
            }
            Seg::Line(p) => cur.line(p),
            Seg::Quad(c, p) => cur.quad(c, p),
            Seg::Cubic(c1, c2, p) => {
                quads.clear();
                cubic_to_quads([cur.last(), c1, c2, p], tolerance, &mut quads);
                for &(c, p) in &quads {
                    cur.quad(c, p);
                }
            }
            Seg::Close => {
                let start = cur.points.first().copied();
                finish(&mut cur, true, &mut out);
                // Drawing after a close starts from the subpath's start.
                if let Some(p) = start {
                    cur.points.push(p);
                }
            }
        }
    }
    finish(&mut cur, false, &mut out);
    out
}

/// A piece to list in tiles: its entry, the rectangle it reaches (`x0, y0, x1, y1`, in the path's units) and, for
/// a fill's edge, which way it goes along y (1 down, -1 up, 0 across).
pub(crate) struct Piece {
    pub(crate) entry: u32,
    pub(crate) reach: [f32; 4],
    pub(crate) dir: i32,
}

/// What a program is made from: its mode, stroke numbers, points and pieces, and a fill's closed contours, each
/// the run of its pieces that are its edges (every piece in one, in order; a stroke has none).
pub(crate) struct Layout {
    pub(crate) mode: u32,
    pub(crate) stroke: [f32; 2],
    pub(crate) points: Vec<Point>,
    pub(crate) pieces: Vec<Piece>,
    pub(crate) contours: Vec<std::ops::Range<usize>>,
}

/// `path` drawn with `style` through `t` (from its coordinates to the command's) made into a program for pixels
/// `unit` of its units across ([`unit_of`]): an empty one when it draws nothing. `None` when it can't be covered
/// from its edges (a tile would list too many): it's drawn from a mask then. A dashed stroke is its dashes'
/// solid stroke: the path flattened as a mask's is, then cut as [`vector::dash`] cuts it.
pub fn program(path: &Path, t: &Transform, style: &PathStyle, unit: f32) -> Option<PathProgram> {
    Some(cut(path, t, style, unit)?.through(t))
}

/// [`program`], for any transform to draw it through: a fill's is alike for each, and a dashed stroke's is for those that
/// scale it as `t` does.
pub(crate) fn cut(path: &Path, t: &Transform, style: &PathStyle, unit: f32) -> Option<Cut> {
    const EMPTY: Cut = Cut {
        stops: Vec::new(),
        grid: [0.0; 4],
    };
    #[cfg(test)]
    CUT.set(CUT.get() + 1);
    if !(unit.is_finite() && unit > 0.0) {
        return None;
    }
    if vector::invert(t).is_none() {
        return Some(EMPTY);
    }
    let layout = match style {
        PathStyle::Fill(rule) => fill_layout(path, *rule, unit),
        PathStyle::Stroke(s) => match &s.dash {
            None => stroke::layout(path, s, unit)?,
            Some(d) => stroke::layout(
                &dashed(path, t, d),
                &vector::Stroke {
                    dash: None,
                    ..s.clone()
                },
                unit,
            )?,
        },
    };
    if layout.pieces.is_empty() {
        return Some(EMPTY);
    }
    let mut bounds = [f32::INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY];
    for p in &layout.pieces {
        let r = p.reach;
        bounds = [
            bounds[0].min(r[0]),
            bounds[1].min(r[1]),
            bounds[2].max(r[2]),
            bounds[3].max(r[3]),
        ];
    }
    let margin = MARGIN_PX * unit;
    let grid = [
        bounds[0] - margin,
        bounds[1] - margin,
        bounds[2] + margin,
        bounds[3] + margin,
    ];
    let (w, h) = (grid[2] - grid[0], grid[3] - grid[1]);
    if !(w.is_finite() && h.is_finite()) {
        return None;
    }
    let mut side = (TILE_PX * unit).max(w.max(h) / MAX_GRID);
    loop {
        if let Some(stops) = lay_out(&layout, grid, side, margin) {
            return Some(Cut { stops, grid });
        }
        side *= 0.5;
        if side < MIN_TILE_PX * unit || w.max(h) / side > MAX_FINE_GRID {
            return None;
        }
    }
}

/// A fill's edges, each monotone in y: curves are split where they turn.
fn fill_layout(path: &Path, rule: FillRule, unit: f32) -> Layout {
    let mut points = Vec::new();
    let mut pieces = Vec::new();
    let mut closed = Vec::new();
    for c in contours(path, CUBIC_TOLERANCE_PX * unit, true) {
        // A subpath along one line, as a path of lines meant only to be stroked gives its fill, covers nothing:
        // its edges would have every tile they cross shaded for none.
        if c.quads.is_empty() || flat(&c.points, FLAT_PX * unit) {
            continue;
        }
        let first = pieces.len();
        let mut at = HEADER + points.len();
        points.push(c.points[0]);
        let mut i = 1;
        for &quad in &c.quads {
            let a = *points.last().expect("a start");
            if !quad {
                let b = c.points[i];
                points.push(b);
                pieces.push(edge_piece(at, a, a, b, false));
                at += 1;
                i += 1;
                continue;
            }
            let (ctrl, b) = (c.points[i], c.points[i + 1]);
            i += 2;
            let halves = match quad_y_extremum(a, ctrl, b) {
                // Its controls level with the turn, so each half is monotone in y.
                Some(t) => {
                    let (c0, m, c1) = split_quad(a, ctrl, b, t);
                    [Some(([c0[0], m[1]], m)), Some(([c1[0], m[1]], b))]
                }
                None => [Some((ctrl, b)), None],
            };
            for (cc, end) in halves.into_iter().flatten() {
                let a = *points.last().expect("a start");
                points.extend([cc, end]);
                pieces.push(edge_piece(at, a, cc, end, true));
                at += 2;
            }
        }
        closed.push(first..pieces.len());
    }
    let mode = match rule {
        FillRule::NonZero => MODE_NONZERO,
        FillRule::EvenOdd => MODE_EVEN_ODD,
    };
    Layout {
        mode,
        stroke: [0.0; 2],
        points,
        pieces,
        contours: closed,
    }
}

/// Whether `points` (a subpath's ends and controls) all lie within `within` of one line: a curve stays inside its
/// controls' hull, so the subpath, closed, encloses no more than a sliver that thin.
fn flat(points: &[Point], within: f32) -> bool {
    let Some(&a) = points.first() else {
        return true;
    };
    let far = points.iter().copied().max_by(|p, q| {
        let d = |r: Point| (r[0] - a[0]).hypot(r[1] - a[1]);
        d(*p).total_cmp(&d(*q))
    });
    let Some(b) = far else {
        return true;
    };
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let len = dx.hypot(dy);
    if len <= within {
        return true;
    }
    points
        .iter()
        .all(|p| ((p[0] - a[0]) * dy - (p[1] - a[1]) * dx).abs() <= within * len)
}

fn edge_piece(at: usize, a: Point, c: Point, b: Point, quad: bool) -> Piece {
    let reach = [
        a[0].min(b[0]).min(c[0]),
        a[1].min(b[1]).min(c[1]),
        a[0].max(b[0]).max(c[0]),
        a[1].max(b[1]).max(c[1]),
    ];
    let dir = if a[1] < b[1] {
        1
    } else if a[1] > b[1] {
        -1
    } else {
        0
    };
    Piece {
        entry: at as u32 * ENTRY + u32::from(quad) * ENTRY_QUAD,
        reach,
        dir,
    }
}

/// The program for `layout` over `grid` in tiles `side` across, or `None` when a tile lists too many.
fn lay_out(layout: &Layout, grid: [f32; 4], side: f32, margin: f32) -> Option<Stops> {
    let cols = (((grid[2] - grid[0]) / side).ceil() as usize).max(1);
    let rows = (((grid[3] - grid[1]) / side).ceil() as usize).max(1);
    let fill = layout.mode & 3 != MODE_STROKE;
    let n = cols * rows;
    // Each tile's entries, and for a fill, its winding-only entries toward each side: counted, then listed, each
    // list in the pieces' order. Where the winding numbers ahead toward each side change along each row, for the
    // edges across it.
    let mut lists = Lists::new(n);
    let mut steps = vec![[0i32; 2]; if fill { rows * (cols + 1) } else { 0 }];
    walk(
        layout,
        grid,
        side,
        margin,
        cols,
        rows,
        &mut |list, k, _| lists.count(list, k),
        &mut steps,
    );
    lists.start();
    walk(
        layout,
        grid,
        side,
        margin,
        cols,
        rows,
        &mut |list, k, e| lists.put(list, k, e),
        &mut [],
    );
    // Each tile counts toward the side that lists fewer.
    let mut tiles = Vec::with_capacity(n);
    let mut entries: Vec<f32> = Vec::new();
    let mut run = [0; 2];
    for k in 0..n {
        if fill {
            if k % cols == 0 {
                run = [0; 2];
            }
            let step = steps[k / cols * (cols + 1) + k % cols];
            run = [run[0] + step[0], run[1] + step[1]];
        }
        let winds = [lists.of(1, k), lists.of(2, k)];
        let side_of = usize::from(fill && winds[1].len() < winds[0].len());
        let full = lists.of(0, k);
        let wound = if fill { winds[side_of] } else { &[] };
        let count = full.len() + wound.len();
        let backdrop = run[side_of];
        if count > MAX_TILE_ENTRIES || backdrop.abs() >= BACKDROP_BIAS {
            return None;
        }
        let start = entries.len();
        // In the pieces' order, the winding-only ones among the others.
        let (mut x, mut y) = (0, 0);
        while x < full.len() || y < wound.len() {
            if y == wound.len() || (x < full.len() && full[x] < wound[y]) {
                entries.push(full[x] as f32);
                x += 1;
            } else {
                entries.push(wound[y] as f32);
                y += 1;
            }
        }
        let word = count as u32 + TILE_LEFT * side_of as u32 + TILE_BACKDROP * (backdrop + BACKDROP_BIAS) as u32;
        tiles.push([start as f32, word as f32]);
    }
    let tiles_at = HEADER + layout.points.len();
    let entries_at = tiles_at + tiles.len();
    let len = entries_at + entries.len().div_ceil(2);
    if len > MAX_STOPS {
        return None;
    }
    let mut stops = Vec::with_capacity(len);
    stops.extend([
        [layout.mode as f32, len as f32],
        [cols as f32, rows as f32],
        [grid[0], grid[1]],
        [1.0 / side, 1.0 / side],
        // The transform's, which `Cut::through` puts in.
        [0.0; 2],
        [0.0; 2],
        [0.0; 2],
        layout.stroke,
        [tiles_at as f32, entries_at as f32],
    ]);
    stops.extend_from_slice(&layout.points);
    stops.extend_from_slice(&tiles);
    stops.extend(entries.chunks(2).map(|c| [c[0], c.get(1).copied().unwrap_or(0.0)]));
    Some(stops)
}

/// Three lists for each of `n` tiles in one buffer: each tile's are counted first, then put in order.
struct Lists {
    n: usize,
    at: Vec<u32>,
    items: Vec<u32>,
}

impl Lists {
    fn new(n: usize) -> Self {
        Lists {
            n,
            at: vec![0; 3 * n + 1],
            items: Vec::new(),
        }
    }

    fn count(&mut self, list: usize, k: usize) {
        self.at[list * self.n + k + 1] += 1;
    }

    /// Where each list starts, once they're counted; `put` then moves a list's start to its end.
    fn start(&mut self) {
        for i in 1..self.at.len() {
            self.at[i] += self.at[i - 1];
        }
        self.items = vec![0; self.at[3 * self.n] as usize];
        self.at.rotate_right(1);
        self.at[0] = 0;
    }

    fn put(&mut self, list: usize, k: usize, item: u32) {
        let at = &mut self.at[list * self.n + k + 1];
        self.items[*at as usize] = item;
        *at += 1;
    }

    /// A list, once every item is put.
    fn of(&self, list: usize, k: usize) -> &[u32] {
        let i = list * self.n + k;
        &self.items[self.at[i] as usize..self.at[i + 1] as usize]
    }
}

/// Calls `put` with each entry a tile of `layout`'s lists, in the pieces' order: list 0 for the edges near it, 1
/// and 2 for a fill's edges it's left and right of, which only change its winding number. Into `steps`, when it
/// has a row's worth for each, the runs of tiles an edge across a row is to one side of. A tile past every tile a
/// closed contour's edges are near, on either side, takes none of them: along a ray from a pixel there, away from
/// the contour or through all of it, they cross as often one way as the other (its winding number around a point
/// outside it), so they'd add nothing however they're counted.
#[allow(clippy::too_many_arguments)]
fn walk(
    layout: &Layout,
    grid: [f32; 4],
    side: f32,
    margin: f32,
    cols: usize,
    rows: usize,
    put: &mut impl FnMut(usize, usize, u32),
    steps: &mut [[i32; 2]],
) {
    let fill = layout.mode & 3 != MODE_STROKE;
    let eps = side * 1e-3;
    let tile_y = |j: usize| grid[1] + j as f32 * side;
    let span = |lo: f32, hi: f32, start: f32, count: usize| {
        let a = (((lo - start) / side).floor().max(0.0) as usize).min(count);
        let b = ((((hi - start) / side).floor() + 1.0).max(0.0) as usize).min(count);
        a..b
    };
    let all = 0..layout.pieces.len();
    let groups = if fill {
        &layout.contours[..]
    } else {
        std::slice::from_ref(&all)
    };
    debug_assert!(
        !fill || groups.iter().map(|g| g.len()).sum::<usize>() == layout.pieces.len(),
        "a fill's contours hold every piece"
    );
    for group in groups {
        let pieces = &layout.pieces[group.clone()];
        let near = |p: &Piece| span(p.reach[0] - margin, p.reach[2] + margin, grid[0], cols);
        // The columns a contour's edges are near: the tiles past them on either side take none of its edges.
        let (lo, hi) = match fill {
            true => pieces.iter().fold((cols, 0), |(lo, hi), p| {
                let cs = near(p);
                (lo.min(cs.start), hi.max(cs.end))
            }),
            false => (0, cols),
        };
        for p in pieces {
            let r = p.reach;
            // Tiles whose pixels it may be near.
            let cs = near(p);
            let rs = span(r[1] - margin, r[3] + margin, grid[1], rows);
            for j in rs.clone() {
                for i in cs.clone() {
                    put(0, j * cols + i, p.entry);
                }
            }
            if !fill || p.dir == 0 {
                continue;
            }
            // Rows whose pixels it may cross the level of, and the tiles there it's to one side of: toward +x those
            // left of the ones it's near, toward -x those right of them, as far as its contour's reach. Every other
            // tile up to there is one of those: a tile whose side is just a margin from it is to one side, not left
            // out.
            for j in span(r[1] - eps, r[3] + eps, grid[1], rows) {
                let (y0, y1) = (tile_y(j), tile_y(j + 1));
                let spans = r[1] <= y0 - eps && r[3] > y1 + eps;
                for (side_of, a, b) in [(0, lo, cs.start), (1, cs.end, hi)] {
                    if a >= b {
                        continue;
                    }
                    if !spans {
                        for k in j * cols + a..j * cols + b {
                            put(1 + side_of, k, p.entry + ENTRY_WINDING);
                        }
                    } else if !steps.is_empty() {
                        // Across the whole row: the winding number ahead of each of them, counted in a run.
                        let d = if side_of == 0 { p.dir } else { -p.dir };
                        steps[j * (cols + 1) + a][side_of] += d;
                        steps[j * (cols + 1) + b][side_of] -= d;
                    }
                }
            }
        }
    }
}

#[inline]
pub(crate) fn sub2(a: Point, b: Point) -> Point {
    [a[0] - b[0], a[1] - b[1]]
}

#[inline]
pub(crate) fn dot2(a: Point, b: Point) -> f32 {
    a[0] * b[0] + a[1] * b[1]
}

/// The nearest edge found so far: its distance in device pixels, its direction there, and how many local units a
/// device pixel spans along it.
#[derive(Clone, Copy)]
pub(crate) struct Nearest {
    pub(crate) d: f32,
    pub(crate) n: Point,
    pub(crate) w: f32,
}

impl Nearest {
    pub(crate) const NONE: Nearest = Nearest {
        d: CULL,
        n: [1.0, 0.0],
        w: 1.0,
    };
}

/// A pixel's frame in a program's path: its center, and how the path's coordinates change across the device (the
/// Jacobian's columns, as [`crate::paint::cpu::Xf::axes`]) with how little and how much they do.
#[derive(Clone, Copy)]
pub(crate) struct Frame {
    pub(crate) p: Point,
    pub(crate) j: [f32; 4],
    pub(crate) smin: f32,
    pub(crate) smax: f32,
}

impl Frame {
    /// `v` (local units, from the edge to the pixel's center, `len` long) in device pixels along the steepest
    /// direction there: the distance and that direction, the footprint clamped to the Jacobian's extents
    /// (paths.wgsl `device_distance`).
    #[inline]
    pub(crate) fn device(&self, len: f32, n: Point) -> Nearest {
        let j = self.j;
        let g = [j[0] * n[0] + j[1] * n[1], j[2] * n[0] + j[3] * n[1]];
        let gl = dot2(g, g).sqrt();
        // None where the Jacobian flattens the normal to nothing (or isn't a number).
        if gl.is_nan() || gl <= 0.0 {
            return Nearest::NONE;
        }
        let w = gl.clamp(self.smin, self.smax).max(1e-20);
        Nearest {
            d: len / w,
            n: [g[0] / gl, g[1] / gl],
            w,
        }
    }
}

/// How much of the pixel centered at `l` (in the command's coordinates, whose Jacobian there is `j`, as
/// [`crate::paint::cpu::Xf::axes`]) the program `prog` covers (paths.wgsl `path_coverage`).
pub fn coverage(prog: &[[f32; 2]], l: Point, j: [f32; 4]) -> f32 {
    let m = [
        prog[H_MATRIX][0],
        prog[H_MATRIX][1],
        prog[H_MATRIX + 1][0],
        prog[H_MATRIX + 1][1],
        prog[H_MATRIX + 2][0],
        prog[H_MATRIX + 2][1],
    ];
    let p = [m[0] * l[0] + m[2] * l[1] + m[4], m[1] * l[0] + m[3] * l[1] + m[5]];
    let tx = ((p[0] - prog[H_ORIGIN][0]) * prog[H_INV_TILE][0]).floor();
    let ty = ((p[1] - prog[H_ORIGIN][1]) * prog[H_INV_TILE][1]).floor();
    let (cols, rows) = (prog[H_GRID][0], prog[H_GRID][1]);
    if !(tx >= 0.0 && ty >= 0.0 && tx < cols && ty < rows) {
        return 0.0;
    }
    let tile = prog[prog[H_AT][0] as usize + (ty * cols + tx) as usize];
    let entries = prog[H_AT][1] as usize;
    let start = tile[0] as usize;
    let word = tile[1] as u32;
    let count = (word % TILE_LEFT) as usize;
    let mode = prog[H_MODE][0] as u32 & 3;
    if count == 0 {
        // A tile no edge reaches: a stroke covers none of it, a fill all of it or none, by its winding number
        // (what the rest makes of no entries, without the pixel's frame).
        let w = (word / TILE_BACKDROP) as i32 - BACKDROP_BIAS;
        let inside = match mode {
            MODE_STROKE => false,
            MODE_EVEN_ODD => w % 2 != 0,
            _ => w != 0,
        };
        return if inside { 1.0 } else { 0.0 };
    }
    let jp = [
        m[0] * j[0] + m[2] * j[1],
        m[1] * j[0] + m[3] * j[1],
        m[0] * j[2] + m[2] * j[3],
        m[1] * j[2] + m[3] * j[3],
    ];
    let (smin, smax) = jacobian_extents(jp);
    let f = Frame { p, j: jp, smin, smax };
    let entry = |k: usize| {
        let i = start + k;
        prog[entries + i / 2][i % 2] as u32
    };
    if mode == MODE_STROKE {
        return stroke::coverage(prog, &f, count, entry);
    }
    let ray = Ray::when(word / TILE_LEFT % 2 == 1);
    let mut w = (word / TILE_BACKDROP) as i32 - BACKDROP_BIAS;
    // The nearest edges that bound the fill if the winding number is 0 or 1 (the pixel on their left), or 0 or -1.
    let (mut pos, mut neg) = (Nearest::NONE, Nearest::NONE);
    let reach = CULL * smax;
    for k in 0..count.min(MAX_TILE_ENTRIES) {
        let e = entry(k);
        let at = (e / ENTRY) as usize;
        let quad = e & ENTRY_QUAD != 0;
        let a = prog[at];
        let (c, b) = match quad {
            true => (prog[at + 1], prog[at + 2]),
            false => (a, prog[at + 1]),
        };
        let (dir, right) = edge_crossing(p, a, quad.then_some(c), b);
        w += winding((dir, right), ray);
        if e & ENTRY_WINDING != 0 {
            continue;
        }
        let lo = [a[0].min(b[0]).min(c[0]), a[1].min(b[1]).min(c[1])];
        let hi = [a[0].max(b[0]).max(c[0]), a[1].max(b[1]).max(c[1])];
        let q = [
            (lo[0] - p[0]).max(p[0] - hi[0]).max(0.0),
            (lo[1] - p[1]).max(p[1] - hi[1]).max(0.0),
        ];
        if dot2(q, q) >= reach * reach {
            continue;
        }
        let (on, tangent) = match quad {
            true => {
                let t = quad_closest(p, a, c, b);
                (quad_point(a, c, b, t), quad_deriv(a, c, b, t))
            }
            false => {
                let t = line_closest(p, a, b);
                let d = sub2(b, a);
                ([a[0] + d[0] * t, a[1] + d[1] * t], d)
            }
        };
        let v = sub2(p, on);
        let len = dot2(v, v).sqrt();
        let n = match len > 0.0 {
            true => [v[0] / len, v[1] / len],
            false => {
                let tl = dot2(tangent, tangent).sqrt().max(1e-30);
                [-tangent[1] / tl, tangent[0] / tl]
            }
        };
        let near = f.device(len, n);
        // Whether the pixel's center is on its left: as the winding number has it, when it crosses the center's
        // row, so the two agree however near the center it passes.
        let on_left = match dir {
            0 => tangent[0] * v[1] - tangent[1] * v[0] > 0.0,
            _ => right == (dir > 0),
        };
        let best = if on_left { &mut pos } else { &mut neg };
        if near.d < best.d {
            *best = near;
        }
    }
    let inside = match mode {
        MODE_EVEN_ODD => w % 2 != 0,
        _ => w != 0,
    };
    let near = match (mode, w) {
        (MODE_EVEN_ODD, _) | (_, 0) => {
            if neg.d < pos.d {
                neg
            } else {
                pos
            }
        }
        (_, 1) => pos,
        (_, -1) => neg,
        _ => Nearest::NONE,
    };
    if near.d >= CULL {
        return if inside { 1.0 } else { 0.0 };
    }
    edge_coverage(if inside { -near.d } else { near.d }, near.n)
}

/// What a stroke's style makes of its numbers: its mode word, with its cap and join.
pub(crate) fn stroke_mode(cap: LineCap, join: LineJoin) -> u32 {
    let cap = match cap {
        LineCap::Butt => 0,
        LineCap::Round => 1,
        LineCap::Square => 2,
    };
    let join = match join {
        LineJoin::Miter => 0,
        LineJoin::Round => 1,
        LineJoin::Bevel => 2,
    };
    MODE_STROKE | cap << CAP_SHIFT | join << JOIN_SHIFT
}
