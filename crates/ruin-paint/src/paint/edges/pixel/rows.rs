//! A fill's rows, covered from its edges: each edge that passes near a row is worked out once for it, and visits the pixels
//! within its reach. A pixel is covered as [`coverage`] has it, to the bit, as an edge further from it than that changes
//! nothing of it.

use super::*;
use std::ops::Range;

/// How much of each pixel a fill covers, a row of them at a time, where rows are level in its path's coordinates too: only
/// pixels that an edge is near are worked out one by one, and between those a row is covered alike. Its cost grows with a
/// shape's edges, not with its area.
pub(crate) struct FillRows<'a> {
    prog: &'a [[f32; 2]],
    m: Transform,
    frame: Frame,
    even_odd: bool,
    /// The row of tiles `edges` are of.
    row: Option<usize>,
    /// Those the row's tiles list as near their pixels, each once, in the pieces' order.
    edges: Vec<Edge>,
    /// Room for what the tiles list.
    listed: Vec<u32>,
    /// The edges near the row: each one's place in `edges`, its pixels, and how it crosses the row.
    hits: Vec<Hit>,
    /// Where the row's edges cross it: from which of its pixels on, and how much they add to those's winding number.
    turns: Vec<(usize, i32)>,
    /// Where each of the row's pixels is centered, across, for those near an edge.
    xs: Vec<f32>,
    /// The nearest edges of each that bound the fill with it on their left, and on their right.
    near: Vec<[Nearest; 2]>,
    covered: Vec<f32>,
    stretches: Vec<Stretch>,
}

struct Hit {
    edge: usize,
    pixels: Range<usize>,
    crosses: Option<(i32, f32)>,
}

/// Pixels of a row near edges, by how many right of the row's first they are.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Stretch {
    pub(crate) pixels: Range<usize>,
    /// How much of each before them is covered, from the stretch before on.
    pub(crate) before: f32,
}

/// A row as [`FillRows::row`] has it.
pub(crate) struct Row<'a> {
    /// The pixels near edges, in order.
    pub(crate) stretches: &'a [Stretch],
    /// How much of each of the row's pixels is covered, where a stretch has it.
    pub(crate) covered: &'a [f32],
    /// How much is of each past the last stretch.
    pub(crate) after: f32,
}

impl<'a> FillRows<'a> {
    /// The rows of a fill's program; `None` for a stroke's, whose edges aren't what its pieces' points are near, or where
    /// rows aren't level, or go the other way.
    pub(crate) fn new(flat: Flat<'a>) -> Result<FillRows<'a>, Flat<'a>> {
        let Flat { prog, m, frame } = flat;
        let level = m[1] == 0.0 && frame.j[1] == 0.0 && frame.j[0] > 0.0;
        let mode = prog[H_MODE][0] as u32 & 3;
        if !level || mode == MODE_STROKE {
            return Err(flat);
        }
        Ok(FillRows {
            prog,
            m,
            frame,
            even_odd: mode == MODE_EVEN_ODD,
            row: None,
            edges: Vec::new(),
            listed: Vec::new(),
            hits: Vec::new(),
            turns: Vec::new(),
            xs: Vec::new(),
            near: Vec::new(),
            covered: Vec::new(),
            stretches: Vec::new(),
        })
    }

    /// How much of each of a row's `count` pixels is covered, `at` being where the center of each is. Those between two
    /// stretches, like those before the first and after the last, are to one side of every edge, so all covered alike.
    pub(crate) fn row(&mut self, at: impl Fn(usize) -> Point, count: usize) -> Row<'_> {
        self.stretches.clear();
        let mut after = 0.0;
        let p = vector::apply(&self.m, at(0));
        let down = (p[1] - self.prog[H_ORIGIN][1]) * self.prog[H_INV_TILE][1];
        // Above or below every tile, nothing is covered.
        if count > 0 && down >= 0.0 && down < self.prog[H_GRID][1] {
            if self.row != Some(down as usize) {
                self.list(down as usize);
            }
            let center = |i: usize| vector::apply(&self.m, at(i))[0];
            let winding = find(
                (&self.edges, &mut self.hits, &mut self.turns, &mut self.stretches),
                (p, self.frame.j[0], count),
                &center,
            );
            if self.near.len() < count {
                self.xs.resize(count, 0.0);
                self.near.resize(count, [Nearest::NONE; 2]);
                self.covered.resize(count, 0.0);
            }
            for s in &self.stretches {
                for i in s.pixels.clone() {
                    self.xs[i] = center(i);
                }
                self.near[s.pixels.clone()].fill([Nearest::NONE; 2]);
            }
            for hit in &self.hits {
                let pixels = hit.pixels.clone();
                self.edges[hit.edge].visit(
                    (&self.xs[pixels.clone()], p[1]),
                    &self.frame,
                    hit.crosses,
                    &mut self.near[pixels],
                );
            }
            after = self.cover(winding);
        }
        Row {
            stretches: &self.stretches,
            covered: &self.covered,
            after,
        }
    }

    /// Covers the stretches' pixels, and what's before each, by their nearest edges and winding numbers, which is `w` at the
    /// row's start; and gives what's after the last.
    fn cover(&mut self, mut w: i32) -> f32 {
        let even_odd = self.even_odd;
        let whole = |w: i32| bounded(w, even_odd, &Nearest::NONE, &Nearest::NONE);
        let mut turns = self.turns.iter().peekable();
        for s in &mut self.stretches {
            s.before = whole(w);
            let mut i = s.pixels.start;
            while i < s.pixels.end {
                while let Some((_, by)) = turns.next_if(|t| t.0 <= i) {
                    w += by;
                }
                let to = turns.peek().map_or(s.pixels.end, |t| t.0.min(s.pixels.end));
                for (v, [pos, neg]) in self.covered[i..to].iter_mut().zip(&self.near[i..to]) {
                    *v = bounded(w, even_odd, pos, neg);
                }
                i = to;
            }
            while let Some((_, by)) = turns.next_if(|t| t.0 <= s.pixels.end) {
                w += by;
            }
        }
        whole(w)
    }

    /// Lists the edges near row `row` of tiles.
    fn list(&mut self, row: usize) {
        let prog = self.prog;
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
        let edge = |&e: &u32| Edge::new(prog, e, self.frame.smax);
        self.edges.extend(self.listed.iter().map(edge));
    }
}

/// Finds which of `edges` are near a row, where they cross it, and the stretches of pixels near any, into the three others.
/// The row's first pixel is centered at `p`, each of its `count` is `step` from the next, and `center` has where each is
/// across. Gives the winding number before all of them.
fn find(
    (edges, hits, turns, stretches): (&[Edge], &mut Vec<Hit>, &mut Vec<(usize, i32)>, &mut Vec<Stretch>),
    (p, step, count): (Point, f32, usize),
    center: impl Fn(usize) -> f32,
) -> i32 {
    hits.clear();
    turns.clear();
    let mut winding = 0;
    let per_step = 1.0 / step;
    // For rounding, of the pixels' centers.
    let most = p[0].abs().max((p[0] + count as f32 * step).abs()) * 1e-6;
    // The first pixel at or past `x`.
    let pixel = |x: f32| ((x - p[0]) * per_step).ceil().clamp(0.0, count as f32) as usize;
    for (k, edge) in edges.iter().enumerate() {
        let Some([left, right]) = edge.beside(p[1], step) else {
            continue;
        };
        let crosses = edge.crosses(p[1]);
        if let Some((dir, at)) = crosses {
            // Just where a pixel's center is no longer left of it.
            let mut i = pixel(at);
            while i > 0 && center(i - 1) >= at {
                i -= 1;
            }
            while i < count && center(i) < at {
                i += 1;
            }
            match i {
                0 => winding -= dir,
                i => turns.push((i, -dir)),
            }
        }
        let pixels = pixel(left - most)..pixel(right + most);
        if !pixels.is_empty() {
            stretches.push(Stretch {
                pixels: pixels.clone(),
                before: 0.0,
            });
            hits.push(Hit {
                edge: k,
                pixels,
                crosses,
            });
        }
    }
    turns.order_by_key(|t| t.0);
    stretches.order_by_key(|s| s.pixels.start);
    // Those that meet are one.
    stretches.dedup_by(|next, last| {
        let meets = next.pixels.start <= last.pixels.end;
        if meets {
            last.pixels.end = last.pixels.end.max(next.pixels.end);
        }
        meets
    });
    winding
}

/// An edge of a fill, a line or a curve monotone in y, as a row of pixels looks for it.
struct Edge {
    a: Point,
    c: Point,
    b: Point,
    /// A curve, as its nearest points are found.
    quad: Option<QuadClosest>,
    /// The box it's in.
    lo: Point,
    hi: Point,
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
            quad: quad.then(|| QuadClosest::new(a, c, b)),
            lo: [a[0].min(b[0]).min(c[0]), a[1].min(b[1]).min(c[1])],
            hi: [a[0].max(b[0]).max(c[0]), a[1].max(b[1]).max(c[1])],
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
        let (x, at, lean) = match self.quad.is_some() {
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

impl Edge {
    /// Where it crosses height `y`: which way, as [`edge_crossing`] has it, and before which x a point is left of there.
    fn crosses(&self, y: f32) -> Option<(i32, f32)> {
        let Edge { a, c, b, .. } = *self;
        let dir = if a[1] <= y && b[1] > y {
            1
        } else if a[1] > y && b[1] <= y {
            -1
        } else {
            return None;
        };
        let x = match &self.quad {
            Some(_) => {
                let t = mono_root(a[1], c[1], b[1], y);
                let u = 1.0 - t;
                a[0] * (u * u) + c[0] * (2.0 * u * t) + b[0] * (t * t)
            }
            None => a[0] + (y - a[1]) / (b[1] - a[1]) * (b[0] - a[0]),
        };
        Some((dir, x.max(self.lo[0]).min(self.hi[0])))
    }

    /// Goes through the pixels `near` has the nearest edges of so far, centered at `xs` and at height `y`, and is the
    /// nearest of each that it's nearer, as [`Tile::coverage`] takes it. It crosses there as `crosses` has it.
    #[inline(always)]
    fn visit(&self, (xs, y): (&[f32], f32), frame: &Frame, crosses: Option<(i32, f32)>, near: &mut [[Nearest; 2]]) {
        let Edge { a, c, b, .. } = *self;
        let d = sub2(b, a);
        let long = dot2(d, d);
        for (&x, near) in xs.iter().zip(near) {
            let p = [x, y];
            let (on, tangent) = match &self.quad {
                Some(q) => {
                    let t = q.closest(p);
                    (quad_point(a, c, b, t), quad_deriv(a, c, b, t))
                }
                None => {
                    // As `line_closest` has it.
                    let t = if long > 0.0 {
                        (dot2(sub2(p, a), d) / long).clamp(0.0, 1.0)
                    } else {
                        0.0
                    };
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
            let on_left = match crosses {
                None => tangent[0] * v[1] - tangent[1] * v[0] > 0.0,
                Some((dir, at)) => (x < at) == (dir > 0),
            };
            let best = &mut near[usize::from(!on_left)];
            let this = frame.device(len, n);
            if this.d < best.d {
                *best = this;
            }
        }
    }
}

/// From `reach` left of the leftmost of `x` to as far right of the rightmost.
fn between(x: [f32; 3], reach: f32) -> [f32; 2] {
    [x[0].min(x[1]).min(x[2]) - reach, x[0].max(x[1]).max(x[2]) + reach]
}
