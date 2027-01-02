//! How much of a pixel a program covers: what the CPU reads of it, as paths.wgsl does on the GPU.

use super::*;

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

/// [`coverage`] of pixels side by side, at most 64, into `out`: `l` gives each one's center, and `j` is the same for all.
/// Those that no edge is near are covered as the one before, and aren't worked out.
pub(crate) fn coverage_row(prog: &[[f32; 2]], l: impl Fn(usize) -> Point, j: [f32; 4], out: &mut [f32]) {
    let (m, n) = (matrix(prog), out.len());
    let at = |i: usize| vector::apply(&m, l(i));
    let mut frame = Frame::new(&m, at(0), j);
    // From one pixel's center to the next, where they're level in the path's coordinates too, and a stroke's edges aren't
    // what its pieces' points are near.
    let level = m[1] == 0.0 && j[1] == 0.0;
    let step = match frame.j {
        [x, ..] if level && x > 0.0 && prog[H_MODE][0] as u32 & 3 != MODE_STROKE => x,
        _ => 0.0,
    };
    let mut i = 0;
    while i < n {
        let first = i;
        let p = at(i);
        let tile = Tile::at(prog, p);
        i += 1;
        if level && frame.j[0] > 0.0 && tile.is_some() {
            i = (i + Tile::more(prog, p, frame.j[0])).min(n);
        }
        while i < n && Tile::at(prog, at(i)) == tile {
            i += 1;
        }
        let out = &mut out[first..i];
        let Some(tile) = tile else {
            out.fill(0.0);
            continue;
        };
        if let Some(all) = tile.alike(prog) {
            out.fill(all);
            continue;
        }
        let near = match step > 0.0 {
            true => tile.near(prog, &frame, at(first), step),
            false => u64::MAX,
        };
        // Those worked out: the first, each that an edge is near, and the one after it.
        let mut left = near | near << 1 | 1;
        while left != 0 {
            let k = left.trailing_zeros() as usize;
            if k >= out.len() {
                break;
            }
            left &= left - 1;
            let next = (left.trailing_zeros() as usize).min(out.len());
            frame.p = at(first + k);
            let covered = tile.coverage(prog, &frame);
            out[k..next].fill(covered);
        }
    }
}

/// The transform from the command's coordinates to the program's path's.
fn matrix(prog: &[[f32; 2]]) -> Transform {
    let [[a, b], [c, d], [e, f]] = [prog[H_MATRIX], prog[H_MATRIX + 1], prog[H_MATRIX + 2]];
    [a, b, c, d, e, f]
}

/// A tile as a program has it: where its entries start, and its second float.
#[derive(Clone, Copy, PartialEq)]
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

    /// How many pixels right of the one at `p`, each `step` from the next, are in its tile for sure: all but one or two.
    fn more(prog: &[[f32; 2]], p: Point, step: f32) -> usize {
        let inv = prog[H_INV_TILE][0];
        let tx = (p[0] - prog[H_ORIGIN][0]) * inv;
        let left = (tx as usize + 1) as f32 - tx;
        ((left / (inv * step)) as usize).saturating_sub(1)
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

    /// Which of 64 pixels side by side a fill's edges may be near enough to cover in part, or pass between it and the next:
    /// bit `i` for the one whose center is `i` times `step` right of `p`, level with it. The rest are to one side of every
    /// edge the tile lists.
    fn near(self, prog: &[[f32; 2]], f: &Frame, p: Point, step: f32) -> u64 {
        let entries = prog[H_AT][1] as usize;
        let mut near = 0;
        for i in self.start..self.start + ((self.word % TILE_LEFT) as usize).min(MAX_TILE_ENTRIES) {
            let e = prog[entries + i / 2][i % 2] as u32;
            if e & ENTRY_WINDING != 0 {
                continue;
            }
            let at = (e / ENTRY) as usize;
            let quad = e & ENTRY_QUAD != 0;
            let (a, b) = (prog[at], prog[at + 1 + usize::from(quad)]);
            let c = if quad { prog[at + 1] } else { a };
            // As far as an edge changes coverage, and a little for rounding.
            let most = [a, b, c].iter().flatten().fold(0.0f32, |m, v| m.max(v.abs()));
            let reach = (CULL + 0.1) * f.smax + most * 1e-6;
            let (top, bottom) = (a[1].min(b[1]), a[1].max(b[1]));
            let (y0, y1) = ((p[1] - reach).max(top), (p[1] + reach).min(bottom));
            // Nowhere near the row.
            if y0 > y1 {
                continue;
            }
            // Between those heights it stays between its ends there, and for a curve the control of that piece of it.
            let x = match quad {
                // Hardly wider than what it reaches anyway.
                true if (a[0] - b[0]).abs() <= step => [a[0], c[0], b[0]],
                true => {
                    let [s, t] = [y0, y1].map(|y| mono_root(a[1], c[1], b[1], y));
                    let on = |s: f32, t: f32| {
                        a[0] * ((1.0 - s) * (1.0 - t)) + c[0] * (s * (1.0 - t) + t * (1.0 - s)) + b[0] * (s * t)
                    };
                    [on(s, s), on(s, t), on(t, t)]
                }
                false if a[1] == b[1] => [a[0], b[0], b[0]],
                false => {
                    let on = |y: f32| a[0] + (y - a[1]) / (b[1] - a[1]) * (b[0] - a[0]);
                    [on(y0), on(y1), on(y1)]
                }
            };
            let pixel = |x: f32| (x - p[0]) / step;
            let from = pixel(x[0].min(x[1]).min(x[2]) - reach).clamp(0.0, 64.0) as u32;
            let to = (pixel(x[0].max(x[1]).max(x[2]) + reach) + 1.0).clamp(0.0, 64.0) as u32;
            let bits = |n: u32| u64::MAX.checked_shl(n).unwrap_or(0);
            near |= bits(from) & !bits(to);
        }
        near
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
