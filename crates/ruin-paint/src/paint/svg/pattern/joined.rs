//! A pattern's tiles joined into one path for each shape in them. Drawn one by one, two tiles that share an edge each
//! cover part of the pixels along it, and what's behind shows through: half of a half isn't a whole. Here a shape is cut
//! to its tile, and where a copy goes on in the next tile the edge between them is left out, so there's none to see.

use super::*;
use crate::paint::vector::{Dash, PathStyle, Point, Polylines, Seg, apply, concat, invert, max_scale, signed_area};
use ruin_css::sort::Sort as _;
use std::ops::Range;

/// How many steps a tile's side is divided into. Corners are kept in whole steps, so that the same place reached from two
/// tiles is the same.
const SIDE: i64 = 1 << 18;

/// How much finer than a mask's the lines are that stand for a curve cut by its tile's edge, as the page may be zoomed.
const FINER: f32 = 16.0;

/// A place in the grid, in steps.
type Place = [i64; 2];

/// An edge of a shape, from a place to a place.
type Edge = [Place; 2];

/// The tiles to draw: those of row `first + i` are `rows[i]`.
pub(super) struct Tiles {
    first: i32,
    rows: Vec<Range<i32>>,
}

impl Tiles {
    /// The tiles in `columns` and `rows`, each as big as `tile`, that meet the box `bbox`, which `inverse` takes to them.
    pub(super) fn new(
        columns: &Range<i32>,
        rows: &Range<i32>,
        tile: Rect,
        inverse: &Transform,
        bbox: [f32; 4],
    ) -> Tiles {
        let [x0, y0, x1, y1] = bbox;
        let corners = [[x0, y0], [x1, y0], [x1, y1], [x0, y1]].map(|p| apply(inverse, p));
        // A little more, so that rounding leaves none out.
        let (near_x, near_y) = (tile.w / 64.0, tile.h / 64.0);
        let meets = |row: i32| {
            let y = tile.y + row as f32 * tile.h;
            let strip = cut(&cut(&corners, 1, y - near_y, 1.0), 1, y + tile.h + near_y, -1.0);
            let (mut from, mut to) = (f32::INFINITY, f32::NEG_INFINITY);
            for p in &strip {
                (from, to) = (from.min(p[0]), to.max(p[0]));
            }
            cells(from - near_x, to + near_x, tile.x, tile.w)
                .map(|c| c.start.max(columns.start)..c.end.min(columns.end))
                .filter(|c| c.start < c.end)
                .unwrap_or(0..0)
        };
        Tiles {
            first: rows.start,
            rows: rows.clone().map(meets).collect(),
        }
    }

    fn has(&self, [column, row]: [i32; 2]) -> bool {
        let row = usize::try_from(row - self.first).ok().and_then(|i| self.rows.get(i));
        row.is_some_and(|r| r.contains(&column))
    }

    fn iter(&self) -> impl Iterator<Item = [i32; 2]> + '_ {
        let rows = self.rows.iter().zip(self.first..);
        rows.flat_map(|(columns, row)| columns.clone().map(move |column| [column, row]))
    }

    fn len(&self) -> usize {
        self.rows.iter().map(|r| r.len()).sum()
    }
}

/// What a grid's tiles are copies of: where the first was drawn, and how the grid lies.
pub(super) struct Source {
    pub(super) tile: Rect,
    /// From the grid to the page.
    pub(super) map: Transform,
    /// From the first tile's corner to the page.
    pub(super) drawn: Transform,
    /// Which tile that is.
    pub(super) at: [i32; 2],
}

/// The commands `cmds`, which drew one tile, as ones that draw every one of `tiles`; `None` when they're of another kind
/// than shapes in one color, or the paths would be too long.
pub(super) fn join(cmds: &[Cmd], source: &Source, tiles: &Tiles) -> Option<Vec<Cmd>> {
    let back = invert(&source.drawn)?;
    let mut left = MOST_USED as usize;
    let mut out = Vec::new();
    let mut cmds = cmds.iter().peekable();
    while let Some(cmd) = cmds.next() {
        let Cmd::Path {
            path,
            transform,
            style,
            brush: brush @ Brush::Solid(color),
        } = cmd
        else {
            return None;
        };
        let in_tile = concat(&back, transform);
        let (path, transform, style) = if inside(path, &in_tile, style, source.tile) {
            (
                copies(path, &in_tile, source, tiles, &mut left)?,
                *transform,
                style.clone(),
            )
        } else {
            let mut shape = Shape::new(path, transform, &in_tile, style, source.tile);
            // A dot at a tile's corner is a circle at each of its corners: one shape once they're side by side.
            while let Some(Cmd::Path {
                path,
                transform,
                style,
                brush: next,
            }) = cmds.peek()
                && next == brush
                && let in_tile = concat(&back, transform)
                && !inside(path, &in_tile, style, source.tile)
                && shape.add(
                    Shape::new(path, transform, &in_tile, style, source.tile),
                    color.a >= 1.0,
                )
            {
                cmds.next();
            }
            let path = outline(shape.edges, source.tile, tiles, &mut left)?;
            (path, source.map, PathStyle::Fill(shape.rule))
        };
        out.push(Cmd::Path {
            path: Arc::new(path),
            transform,
            style,
            brush: brush.clone(),
        });
    }
    Some(out)
}

/// Whether all that's drawn of `path` stays clear of its tile's edges, so nothing of it is cut.
fn inside(path: &Path, in_tile: &Transform, style: &PathStyle, tile: Rect) -> bool {
    let Some(b) = crate::paint::edges::bounds_through(path, in_tile) else {
        return false;
    };
    let around = match style {
        PathStyle::Fill(_) => 0.0,
        PathStyle::Stroke(s) => s.width * max_scale(in_tile) * 0.5 * s.miter_limit.max(std::f32::consts::SQRT_2),
    };
    b[0] - around > 0.0 && b[1] - around > 0.0 && b[2] + around < tile.w && b[3] + around < tile.h
}

/// `path` once for every tile, in its own coordinates, its curves as they are.
fn copies(path: &Path, in_tile: &Transform, source: &Source, tiles: &Tiles, left: &mut usize) -> Option<Path> {
    let n = path.segs().len().checked_mul(tiles.len())?;
    *left = left.checked_sub(n)?;
    let own = invert(in_tile)?;
    let mut segs = Vec::with_capacity(n);
    for [column, row] in tiles.iter() {
        let (x, y) = (
            (column - source.at[0]) as f32 * source.tile.w,
            (row - source.at[1]) as f32 * source.tile.h,
        );
        let by = [own[0] * x + own[2] * y, own[1] * x + own[3] * y];
        let p = |p: Point| [p[0] + by[0], p[1] + by[1]];
        segs.extend(path.segs().iter().map(|s| match *s {
            Seg::Move(a) => Seg::Move(p(a)),
            Seg::Line(a) => Seg::Line(p(a)),
            Seg::Quad(a, b) => Seg::Quad(p(a), p(b)),
            Seg::Cubic(a, b, c) => Seg::Cubic(p(a), p(b), p(c)),
            Seg::Close => Seg::Close,
        }));
    }
    Some(Path::from_segs(segs))
}

/// What a tile shows of a shape, or of a few in one color.
struct Shape {
    edges: Vec<Edge>,
    /// What fills the edges.
    rule: FillRule,
    /// Whether nothing in it winds the other way, so that another like it can be added and none of either is lost.
    plain: bool,
    /// What's around each of the shapes, as two corners.
    around: Vec<Edge>,
}

impl Shape {
    /// Adds `other`, when that draws as the two after each other do: of two that are see-through, where both are is darker.
    fn add(&mut self, other: Shape, opaque: bool) -> bool {
        let apart = |a: &Edge, b: &Edge| (0..2).any(|i| a[1][i] <= b[0][i] || b[1][i] <= a[0][i]);
        let alone = |b: &Edge| self.around.iter().all(|a| apart(a, b));
        let can = self.plain && other.plain && (opaque || other.around.iter().all(alone));
        if can {
            self.edges.extend(other.edges);
            self.around.extend(other.around);
        }
        can
    }

    /// What's drawn of `path` in its tile, cut to it.
    fn new(path: &Path, drawn: &Transform, in_tile: &Transform, style: &PathStyle, tile: Rect) -> Shape {
        let fine = drawn.map(|v| v * FINER);
        let mut polys = Polylines::default();
        let rule = match style {
            PathStyle::Fill(rule) => {
                vector::flatten(path, &fine, in_tile, &mut polys);
                *rule
            }
            PathStyle::Stroke(s) => {
                let mut lines = Polylines::default();
                vector::flatten(path, &fine, &IDENTITY, &mut lines);
                if let Some(d) = s.dash.as_deref() {
                    lines = dashes(&lines, d);
                }
                vector::stroke(&lines, s, max_scale(&fine), &mut polys);
                FillRule::NonZero
            }
        };
        let mut out = Vec::new();
        let mut plain = matches!(style, PathStyle::Stroke(_)) || (rule == FillRule::NonZero && polys.len() == 1);
        for (poly, _) in polys.iter() {
            let mut poly = poly.to_vec();
            if let PathStyle::Stroke(_) = style {
                // A line's ends have a corner where it meets the next, as the joins between them do.
                if let [a, b, c, d] = poly[..] {
                    let half = |a: Point, b: Point| [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0];
                    poly = vec![a, b, half(b, c), c, d, half(d, a)];
                }
                for p in &mut poly {
                    *p = apply(in_tile, *p);
                }
            } else {
                plain &= convex(&poly);
            }
            // Turned the same way, so where the pieces overlap they add instead of cancelling.
            if plain && signed_area(&poly) < 0.0 {
                poly.reverse();
            }
            for (axis, size) in [(0, tile.w), (1, tile.h)] {
                poly = cut(&poly, axis, 0.0, 1.0);
                poly = cut(&poly, axis, size, -1.0);
            }
            let step = |v: f32, size: f32| (f64::from(v / size) * SIDE as f64).round().clamp(0.0, SIDE as f64) as i64;
            let places: Vec<Place> = poly.iter().map(|p| [step(p[0], tile.w), step(p[1], tile.h)]).collect();
            for (i, &from) in places.iter().enumerate() {
                let to = places[(i + 1) % places.len()];
                if from != to {
                    out.push([from, to]);
                }
            }
        }
        let (mut least, mut most) = ([SIDE; 2], [0; 2]);
        for p in out.iter().map(|e| e[0]) {
            for i in 0..2 {
                (least[i], most[i]) = (least[i].min(p[i]), most[i].max(p[i]));
            }
        }
        Shape {
            edges: out,
            rule,
            plain,
            around: vec![[least, most]],
        }
    }
}

/// Whether the closed polygon `poly` turns one way all around, once.
fn convex(poly: &[Point]) -> bool {
    let n = poly.len();
    let along = |i: usize| {
        let (a, b) = (poly[i % n], poly[(i + 1) % n]);
        [b[0] - a[0], b[1] - a[1]]
    };
    let (mut left, mut right, mut turned) = (false, false, 0.0);
    for i in 0..n {
        let (u, v) = (along(i), along(i + 1));
        let (cross, dot) = (u[0] * v[1] - u[1] * v[0], u[0] * v[0] + u[1] * v[1]);
        // Less than rounding makes of a straight line.
        let slack = (u[0].abs() + u[1].abs()) * (v[0].abs() + v[1].abs()) * 1e-4;
        (left, right) = (left || cross > slack, right || cross < -slack);
        turned += cross.atan2(dot);
    }
    left != right && turned.abs() < 7.0
}

fn dashes(lines: &Polylines, d: &Dash) -> Polylines {
    let mut out = Polylines::default();
    vector::dash(lines, d, &mut out);
    out
}

/// The part of the closed polygon `poly` whose coordinate `axis` is past `at`, toward `side` (1 or -1). What's beyond
/// is brought to the edge, so windings inside stay as they were.
fn cut(poly: &[Point], axis: usize, at: f32, side: f32) -> Vec<Point> {
    let past = |p: Point| (p[axis] - at) * side;
    let mut out = Vec::with_capacity(poly.len() + 2);
    for (i, &a) in poly.iter().enumerate() {
        let b = poly[(i + 1) % poly.len()];
        let (da, db) = (past(a), past(b));
        if da >= 0.0 {
            out.push(a);
        }
        if (da > 0.0 && db < 0.0) || (da < 0.0 && db > 0.0) {
            let other = 1 - axis;
            let mut p = [at; 2];
            p[other] = a[other] + (b[other] - a[other]) * (da / (da - db));
            out.push(p);
        }
    }
    out
}

/// What an edge meets on its other side: nothing, itself in its own tile, or a copy in the tile this far off.
#[derive(Clone, Copy, PartialEq)]
enum Meets {
    Nothing,
    Own,
    Next([i32; 2]),
}

/// The outline of the shape with these `edges` in every tile, as if it were drawn in one go.
fn outline(edges: Vec<Edge>, tile: Rect, tiles: &Tiles, left: &mut usize) -> Option<Path> {
    let edges = met(split(edges));
    let n = edges.len().checked_mul(tiles.len())?;
    *left = left.checked_sub(n)?;
    let mut segs = Vec::new();
    let mut add = |places: &[Place], [column, row]: [i32; 2]| {
        let at = |[x, y]: Place| {
            let along = |v: i64, cell: i32| (i64::from(cell) * SIDE + v) as f64 / SIDE as f64;
            [
                tile.x + (along(x, column) * f64::from(tile.w)) as f32,
                tile.y + (along(y, row) * f64::from(tile.h)) as f32,
            ]
        };
        let (&first, rest) = places.split_first().expect("a loop has places");
        segs.push(Seg::Move(at(first)));
        segs.extend(rest.iter().map(|&p| Seg::Line(at(p))));
        segs.push(Seg::Close);
    };
    if !edges.iter().any(|(_, m)| matches!(m, Meets::Next(_))) {
        // Every tile's outline is its own.
        let own = loops(
            edges
                .into_iter()
                .filter(|(_, m)| *m == Meets::Nothing)
                .map(|(e, _)| e)
                .collect(),
        );
        for cell in tiles.iter() {
            own.iter().for_each(|places| add(places, cell));
        }
        return Some(Path::from_segs(segs));
    }
    let mut all = Vec::with_capacity(n);
    for [column, row] in tiles.iter() {
        let by = [i64::from(column) * SIDE, i64::from(row) * SIDE];
        for (edge, meets) in &edges {
            let gone = match meets {
                Meets::Nothing => false,
                Meets::Own => true,
                Meets::Next([x, y]) => tiles.has([column + x, row + y]),
            };
            if !gone {
                all.push(edge.map(|p| [p[0] + by[0], p[1] + by[1]]));
            }
        }
    }
    loops(all).iter().for_each(|places| add(places, [0, 0]));
    Some(Path::from_segs(segs))
}

/// `edges` with those that lie on the tile's edge cut wherever another comes to that edge or the one opposite.
fn split(edges: Vec<Edge>) -> Vec<Edge> {
    let on_edge = |v: i64| v == 0 || v == SIDE;
    // Where they come to the left and right edges, and to the top and bottom.
    let stops = [0, 1].map(|axis| {
        let places = edges.iter().map(|e| e[0]).filter(|p| on_edge(p[axis]));
        let mut stops: Vec<i64> = places.map(|p| p[1 - axis]).collect();
        stops.order_by(|a, b| a.cmp(b));
        stops.dedup();
        stops
    });
    let mut out = Vec::with_capacity(edges.len());
    for [from, to] in edges {
        let Some(axis) = [0, 1].into_iter().find(|&a| from[a] == to[a] && on_edge(from[a])) else {
            out.push([from, to]);
            continue;
        };
        let (a, b) = (from[1 - axis], to[1 - axis]);
        let stops = &stops[axis];
        let between = stops.partition_point(|&s| s <= a.min(b))..stops.partition_point(|&s| s < a.max(b));
        let mut at = from;
        let mut go = |stop: i64| {
            let mut next = from;
            next[1 - axis] = stop;
            out.push([at, next]);
            at = next;
        };
        match a < b {
            true => stops[between].iter().for_each(|&s| go(s)),
            false => stops[between].iter().rev().for_each(|&s| go(s)),
        }
        go(b);
    }
    out
}

/// Each of `edges` with what it meets: another that goes the other way between the same places, in its own tile or, on
/// the tile's edge, in the next. Nothing ends there, so neither is part of the outline.
fn met(edges: Vec<Edge>) -> Vec<(Edge, Meets)> {
    // Both sides of an edge between two tiles under the left or upper one's place, and whether it's the other's.
    let mut keyed: Vec<(Edge, bool, [i32; 2], usize)> = (edges.iter().enumerate())
        .map(|(i, &[mut a, mut b])| {
            let mut beyond = [0; 2];
            for axis in [0, 1] {
                if a[axis] == SIDE && b[axis] == SIDE {
                    (a[axis], b[axis], beyond[axis]) = (0, 0, 1);
                }
            }
            (if a < b { [a, b] } else { [b, a] }, a < b, beyond, i)
        })
        .collect();
    keyed.order_by(|a, b| a.cmp(b));
    let mut out: Vec<(Edge, Meets)> = edges.into_iter().map(|e| (e, Meets::Nothing)).collect();
    let mut rest = &keyed[..];
    while let Some(first) = rest.first() {
        let (same, others) = rest.split_at(rest.partition_point(|k| k.0 <= first.0));
        rest = others;
        let (back, forth) = same.split_at(same.partition_point(|k| !k.1));
        // In its own tile first: those don't depend on which tiles there are.
        for own in [true, false] {
            for a in back {
                let b = forth
                    .iter()
                    .find(|b| (a.2 == b.2) == own && out[b.3].1 == Meets::Nothing);
                if let Some(b) = b.filter(|_| out[a.3].1 == Meets::Nothing) {
                    let to = |from: [i32; 2], to: [i32; 2]| match own {
                        true => Meets::Own,
                        false => Meets::Next([from[0] - to[0], from[1] - to[1]]),
                    };
                    (out[a.3].1, out[b.3].1) = (to(a.2, b.2), to(b.2, a.2));
                }
            }
        }
    }
    out
}

/// `edges` one after another, in closed loops: as many end at each place as start there. Places on a straight line are
/// left out.
fn loops(mut edges: Vec<Edge>) -> Vec<Vec<Place>> {
    edges.order_by(|a, b| a.cmp(b));
    let mut used = vec![false; edges.len()];
    let mut out = Vec::new();
    for i in 0..edges.len() {
        if used[i] {
            continue;
        }
        let start = edges[i][0];
        let mut places: Vec<Place> = Vec::new();
        let mut next = Some(i);
        while let Some(i) = next {
            used[i] = true;
            let [from, to] = edges[i];
            if let [.., a, b] = places[..]
                && straight(a, b, from)
            {
                places.pop();
            }
            places.push(from);
            if to == start {
                break;
            }
            let at = edges.partition_point(|e| e[0] < to);
            next = (at..edges.len()).take_while(|&k| edges[k][0] == to).find(|&k| !used[k]);
        }
        // The last place may be on the line back to the start.
        if let [.., a, b] = places[..]
            && straight(a, b, start)
        {
            places.pop();
        }
        if places.len() > 2 {
            out.push(places);
        }
    }
    out
}

/// Whether `b` is on the way from `a` to `c`.
fn straight(a: Place, b: Place, c: Place) -> bool {
    let d = |p: Place, q: Place| [i128::from(q[0] - p[0]), i128::from(q[1] - p[1])];
    let (u, v) = (d(a, b), d(b, c));
    u[0] * v[1] == u[1] * v[0] && u[0] * v[0] + u[1] * v[1] >= 0
}
