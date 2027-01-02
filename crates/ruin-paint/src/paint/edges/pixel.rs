//! How much of a pixel a program covers: what the CPU reads of it, as paths.wgsl does on the GPU.

use super::*;
use std::ops::Range;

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
    /// The frame at `p`, of a path whose coordinates `m` takes the command's to, where the command's change as `j` has it.
    fn new(m: &Transform, p: Point, j: [f32; 4]) -> Frame {
        let j = [
            m[0] * j[0] + m[2] * j[1],
            m[1] * j[0] + m[3] * j[1],
            m[0] * j[2] + m[2] * j[3],
            m[1] * j[2] + m[3] * j[3],
        ];
        let (smin, smax) = jacobian_extents(j);
        Frame { p, j, smin, smax }
    }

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
    let m = matrix(prog);
    let p = vector::apply(&m, l);
    let Some(tile) = Tile::at(prog, p) else {
        return 0.0;
    };
    match tile.alike(prog) {
        Some(all) => all,
        None => tile.coverage(prog, &Frame::new(&m, p, j)),
    }
}

/// A program through a transform whose Jacobian is the same everywhere, as it is but in perspective.
pub(crate) struct Flat<'a> {
    prog: &'a [[f32; 2]],
    m: Transform,
    /// Each pixel's frame, but for its center.
    frame: Frame,
}

impl<'a> Flat<'a> {
    pub(crate) fn new(prog: &'a [[f32; 2]], j: [f32; 4]) -> Flat<'a> {
        let m = matrix(prog);
        let frame = Frame::new(&m, [0.0; 2], j);
        Flat { prog, m, frame }
    }

    /// [`coverage`] of the pixel centered at `l`.
    #[inline]
    pub(crate) fn coverage(&self, l: Point) -> f32 {
        let p = vector::apply(&self.m, l);
        let Some(tile) = Tile::at(self.prog, p) else {
            return 0.0;
        };
        match tile.alike(self.prog) {
            Some(all) => all,
            None => tile.coverage(self.prog, &Frame { p, ..self.frame }),
        }
    }
}

/// How much of each pixel a fill covers, a row of them at a time, where rows are level in its path's coordinates too: only
/// pixels that an edge is near are worked out one by one, and between those a row is covered alike ([`FillRows::near`]).
/// What it covers is what [`coverage`] has for each pixel, at a cost that grows with a shape's edges, not with its area.
pub(crate) struct FillRows<'a> {
    pub(crate) flat: Flat<'a>,
    /// The row of tiles `edges` are of.
    row: Option<usize>,
    /// Those the row's tiles list as near their pixels, each once.
    edges: Vec<Edge>,
    /// Room for what the tiles list.
    listed: Vec<u32>,
    near: Vec<Range<usize>>,
}

impl<'a> FillRows<'a> {
    /// The rows of a fill's program; `None` for a stroke's, whose edges aren't what its pieces' points are near, or where
    /// rows aren't level, or go the other way.
    pub(crate) fn new(flat: Flat<'a>) -> Result<FillRows<'a>, Flat<'a>> {
        let Flat { prog, m, frame } = &flat;
        let level = m[1] == 0.0 && frame.j[1] == 0.0 && frame.j[0] > 0.0;
        if !level || prog[H_MODE][0] as u32 & 3 == MODE_STROKE {
            return Err(flat);
        }
        Ok(FillRows {
            flat,
            row: None,
            edges: Vec::new(),
            listed: Vec::new(),
            near: Vec::new(),
        })
    }

    /// Which pixels of a row an edge may be near enough to cover in part, or pass between it and the next, in order, by how
    /// many pixels right of the row's first they are: that one is centered at `l`, and the row has `count`. Those between
    /// two of these, like those before the first and after the last, are to one side of every edge, so all covered alike.
    pub(crate) fn near(&mut self, l: Point, count: usize) -> &[Range<usize>] {
        self.near.clear();
        let Flat { prog, m, .. } = &self.flat;
        let p = vector::apply(m, l);
        let down = (p[1] - prog[H_ORIGIN][1]) * prog[H_INV_TILE][1];
        // Above or below every tile, where nothing is covered.
        if !(down >= 0.0 && down < prog[H_GRID][1]) {
            return &self.near;
        }
        if self.row != Some(down as usize) {
            self.list(down as usize);
        }
        let step = self.flat.frame.j[0];
        let per_step = 1.0 / step;
        // For rounding, of the pixels' centers.
        let most = p[0].abs().max((p[0] + count as f32 * step).abs()) * 1e-6;
        // The first pixel at or past `x`.
        let pixel = |x: f32| ((x - p[0]) * per_step).ceil().clamp(0.0, count as f32) as usize;
        for edge in &self.edges {
            let Some([left, right]) = edge.beside(p[1], step) else {
                continue;
            };
            let (from, to) = (pixel(left - most), pixel(right + most));
            if from < to {
                self.near.push(from..to);
            }
        }
        self.near.order_by_key(|near| near.start);
        // Those that meet are one.
        self.near.dedup_by(|next, last| {
            let meets = next.start <= last.end;
            if meets {
                last.end = last.end.max(next.end);
            }
            meets
        });
        &self.near
    }

    /// Lists the edges near row `row` of tiles.
    fn list(&mut self, row: usize) {
        let Flat { prog, frame, .. } = self.flat;
        self.row = Some(row);
        self.listed.clear();
        self.edges.clear();
        let (cols, entries) = (prog[H_GRID][0] as usize, prog[H_AT][1] as usize);
        for &[start, word] in &prog[prog[H_AT][0] as usize + row * cols..][..cols] {
            let (start, count) = (start as usize, (word as u32 % TILE_LEFT) as usize);
            let listed = (start..start + count.min(MAX_TILE_ENTRIES)).map(|i| prog[entries + i / 2][i % 2] as u32);
            self.listed.extend(listed.filter(|e| e & ENTRY_WINDING == 0));
        }
        self.listed.sort_unstable();
        self.listed.dedup();
        let edge = |&e: &u32| Edge::new(prog, e, frame.smax);
        self.edges.extend(self.listed.iter().map(edge));
    }
}

/// An edge of a fill, a line or a curve monotone in y, as a row of pixels looks for it.
struct Edge {
    a: Point,
    c: Point,
    b: Point,
    quad: bool,
    top: f32,
    bottom: f32,
    /// How far across a line goes for each unit down.
    slope: f32,
    /// As far as it changes coverage, and a little for rounding.
    reach: f32,
}

impl Edge {
    /// The one that entry `e` of a program lists, where a pixel is at most `smax` of the path's units.
    fn new(prog: &[[f32; 2]], e: u32, smax: f32) -> Edge {
        let at = (e / ENTRY) as usize;
        let quad = e & ENTRY_QUAD != 0;
        let (a, b) = (prog[at], prog[at + 1 + usize::from(quad)]);
        let c = if quad { prog[at + 1] } else { a };
        let most = [a, b, c].iter().flatten().fold(0.0f32, |m, v| m.max(v.abs()));
        Edge {
            a,
            c,
            b,
            quad,
            top: a[1].min(b[1]),
            bottom: a[1].max(b[1]),
            slope: (b[0] - a[0]) / (b[1] - a[1]),
            reach: (CULL + 0.01) * smax + most * 1e-6,
        }
    }

    /// How far left and right the points at height `y` are that it may be near enough to reach: `None` when it reaches none.
    /// A curve that goes no further across than `step`, a pixel, is taken whole.
    fn beside(&self, y: f32, step: f32) -> Option<[f32; 2]> {
        let Edge { a, c, b, reach, .. } = *self;
        let (y0, y1) = ((y - reach).max(self.top), (y + reach).min(self.bottom));
        if y0 > y1 {
            return None;
        }
        // Where it is at `y`, or at its end nearest there.
        let level = y.clamp(self.top, self.bottom);
        // Between those heights it stays between its ends there, and for a curve the control of that piece of it. It goes no
        // further across for each unit down than `lean`.
        let (x, at, lean) = match self.quad {
            true if (a[0] - b[0]).abs() <= step => return Some(between([a[0], c[0], b[0]], reach)),
            true => {
                let root = |y: f32| match y {
                    _ if y == a[1] => 0.0,
                    _ if y == b[1] => 1.0,
                    _ => mono_root(a[1], c[1], b[1], y),
                };
                let on = |s: f32, t: f32| {
                    a[0] * ((1.0 - s) * (1.0 - t)) + c[0] * (s * (1.0 - t) + t * (1.0 - s)) + b[0] * (s * t)
                };
                let (s, t, m) = (root(y0), root(y1), root(level));
                // It turns one way all along, so it leans most at one of the two.
                let lean = [s, t].map(|t| {
                    let [x, y] = quad_deriv(a, c, b, t);
                    (x / y).abs()
                });
                ([on(s, s), on(s, t), on(t, t)], on(m, m), lean[0].max(lean[1]))
            }
            false if a[1] == b[1] => return Some(between([a[0], b[0], b[0]], reach)),
            false => {
                let on = |y: f32| a[0] + (y - a[1]) * self.slope;
                ([on(y0), on(y1), on(y1)], on(level), self.slope.abs())
            }
        };
        let [left, right] = between(x, reach);
        // A point that far to the side of it at `y` is as far from a line that leans as much, so at least that far from it.
        let aside = reach * (1.0 + lean * lean).sqrt();
        match aside.is_finite() {
            true => Some([left.max(at - aside), right.min(at + aside)]),
            false => Some([left, right]),
        }
    }
}

/// From `reach` left of the leftmost of `x` to as far right of the rightmost.
fn between(x: [f32; 3], reach: f32) -> [f32; 2] {
    [x[0].min(x[1]).min(x[2]) - reach, x[0].max(x[1]).max(x[2]) + reach]
}

/// The transform from the command's coordinates to the program's path's.
fn matrix(prog: &[[f32; 2]]) -> Transform {
    let [[a, b], [c, d], [e, f]] = [prog[H_MATRIX], prog[H_MATRIX + 1], prog[H_MATRIX + 2]];
    [a, b, c, d, e, f]
}

/// A tile as a program has it: where its entries start, and its second float.
#[derive(Clone, Copy)]
struct Tile {
    start: usize,
    word: u32,
}

impl Tile {
    /// The one that `p`, in the path's coordinates, is in.
    fn at(prog: &[[f32; 2]], p: Point) -> Option<Tile> {
        let tx = (p[0] - prog[H_ORIGIN][0]) * prog[H_INV_TILE][0];
        let ty = (p[1] - prog[H_ORIGIN][1]) * prog[H_INV_TILE][1];
        let [cols, rows] = prog[H_GRID];
        if !(tx >= 0.0 && ty >= 0.0 && tx < cols && ty < rows) {
            return None;
        }
        let [start, word] = prog[prog[H_AT][0] as usize + ty as usize * cols as usize + tx as usize];
        Some(Tile {
            start: start as usize,
            word: word as u32,
        })
    }

    /// What all of it is covered, when no edge reaches it: nothing by a stroke, and by a fill all or nothing, by its
    /// winding number (what [`Tile::coverage`] makes of no entries).
    fn alike(self, prog: &[[f32; 2]]) -> Option<f32> {
        if !self.word.is_multiple_of(TILE_LEFT) {
            return None;
        }
        let w = (self.word / TILE_BACKDROP) as i32 - BACKDROP_BIAS;
        let inside = match prog[H_MODE][0] as u32 & 3 {
            MODE_STROKE => false,
            MODE_EVEN_ODD => w % 2 != 0,
            _ => w != 0,
        };
        Some(if inside { 1.0 } else { 0.0 })
    }

    /// How much of the pixel `f` is the frame of it covers, when it lists any edges.
    fn coverage(self, prog: &[[f32; 2]], f: &Frame) -> f32 {
        let Tile { start, word } = self;
        let &Frame { p, smax, .. } = f;
        let count = (word % TILE_LEFT) as usize;
        let mode = prog[H_MODE][0] as u32 & 3;
        let entries = prog[H_AT][1] as usize;
        let entry = |k: usize| {
            let i = start + k;
            prog[entries + i / 2][i % 2] as u32
        };
        if mode == MODE_STROKE {
            return stroke::coverage(prog, f, count, entry);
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
}

#[cfg(test)]
mod tests;
