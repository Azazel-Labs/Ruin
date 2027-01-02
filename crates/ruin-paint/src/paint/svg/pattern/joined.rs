//! A pattern's tiles joined into one path for each shape in them. Drawn one by one, two tiles that share an edge each
//! cover part of the pixels along it, and what's behind shows through: half of a half isn't a whole. Here a shape is cut
//! to its tile, and where a copy goes on in the next tile the edge between them is left out, so there's none to see.

use super::rings::{self, Ring, Room};
use super::*;
use crate::paint::vector::{LineCap, LineJoin, PathStyle, Point, Polylines, Seg, apply, concat, invert, max_scale};
use ruin_css::sort::Sort as _;
use std::ops::Range;

/// How many steps a tile's side is divided into. Corners are kept in whole steps, so that the same place reached from two
/// tiles is the same.
const SIDE: i64 = 1 << 18;

/// How near a cubic curve the quadratic ones are that stand for it, on the page, as that may be zoomed.
const NEAR: f32 = 0.01;

/// How much finer than a mask's the lines are that stand for a curve of a stroke that has no outline of its own.
const FINER: f32 = 4.0;

/// How many edges the paths of a pattern have at most, and how many are made of its shapes to get there.
const MOST_EDGES: usize = 200_000;

/// How many edges all the patterns in an svg have and are made of.
const MOST_IN_ALL: usize = 1_000_000;

/// How many shapes in one color are joined into one. Each is compared with those before it.
const MOST_SHAPES: usize = 4096;

/// A place in the grid, in steps.
type Place = [i64; 2];

/// An edge of a shape: from a place to a place, and a curve's control between them.
type Edge = (Place, Place, Option<Place>);

/// How many edges a dash or a gap comes to, at least: a dash has six.
const DASH_EDGES: f32 = 3.0;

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
        let corners = [[x0, y0], [x1, y0], [x1, y1], [x0, y1]].map(|p| (apply(inverse, p), None));
        // A little more, so that rounding leaves none out.
        let (near_x, near_y) = (tile.w / 64.0, tile.h / 64.0);
        let meets = |row: i32| {
            let y = tile.y + row as f32 * tile.h;
            let strip = rings::cut(&rings::cut(&corners, 1, y - near_y, 1.0), 1, y + tile.h + near_y, -1.0);
            let (mut from, mut to) = (f32::INFINITY, f32::NEG_INFINITY);
            for (p, _) in &strip {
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

    /// How many columns and rows they're in.
    fn size(&self) -> [usize; 2] {
        let used = || self.rows.iter().filter(|r| !r.is_empty());
        let (from, to) = (used().map(|r| r.start).min(), used().map(|r| r.end).max());
        [
            from.zip(to).map_or(0, |(from, to)| (to - from) as usize),
            self.rows.len(),
        ]
    }

    /// The tiles in blocks of at most `most` columns and rows. With `over`, one more of each, so that the next block starts
    /// where this one still draws.
    fn blocks(&self, most: [usize; 2], over: bool) -> Vec<Tiles> {
        let used = self.rows.iter().filter(|r| !r.is_empty());
        let from = used.clone().map(|r| r.start).min().unwrap_or(0);
        let to = used.map(|r| r.end).max().unwrap_or(0);
        let more = usize::from(over);
        let mut out = Vec::new();
        for i in (0..self.rows.len()).step_by(most[1]) {
            let rows = &self.rows[i..(i + most[1] + more).min(self.rows.len())];
            for column in (from..to).step_by(most[0]) {
                let end = column + (most[0] + more) as i32;
                out.push(Tiles {
                    first: self.first + i as i32,
                    rows: rows.iter().map(|r| r.start.max(column)..r.end.min(end)).collect(),
                });
            }
        }
        out.retain(|t| t.len() > 0);
        out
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
        self.rows.iter().map(ExactSizeIterator::len).sum()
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
/// than shapes in one color, or the paths would be too long. `spent` is how many edges the svg has made for this so far.
pub(super) fn join(cmds: &[Cmd], source: &Source, tiles: &Tiles, spent: &mut usize) -> Option<Vec<Cmd>> {
    let most = MOST_EDGES.min(MOST_IN_ALL.saturating_sub(*spent));
    let (mut made, mut drawn) = (Room(most), Room(most));
    let out = join_in(cmds, source, tiles, &mut made, &mut drawn);
    *spent += 2 * most - made.0 - drawn.0;
    out
}

/// [`join`], with room for the edges `made` of the shapes and those `drawn`.
fn join_in(cmds: &[Cmd], source: &Source, tiles: &Tiles, made: &mut Room, drawn: &mut Room) -> Option<Vec<Cmd>> {
    let back = invert(&source.drawn)?;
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
        let mut push = |paths: Vec<Path>, transform: Transform, style: &PathStyle| {
            out.extend(paths.into_iter().map(|path| Cmd::Path {
                path: Arc::new(path),
                transform,
                style: style.clone(),
                brush: brush.clone(),
            }));
        };
        if inside(path, &in_tile, style, source.tile) {
            let as_is = (transform, style);
            let paths = in_blocks(source, tiles, as_is, Over::Nothing, &mut |tiles| {
                copies(path, &in_tile, source, tiles, drawn)
            })?;
            push(paths, *transform, style);
            continue;
        }
        let opaque = color.a >= 1.0;
        let mut shape = Shape::new(path, transform, &in_tile, style, source.tile, made)?;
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
            && shape.add(Shape::new(path, transform, &in_tile, style, source.tile, made)?, opaque)
        {
            cmds.next();
        }
        let edges = met(split(shape.edges, made)?);
        // Tiles whose shapes don't go on in the next one have loops of their own.
        let over = match edges.iter().any(|(_, m)| matches!(m, Meets::Next(_))) {
            false => Over::Nothing,
            true if opaque => Over::Paths,
            true => Over::Loops,
        };
        let style = PathStyle::Fill(shape.rule);
        let paths = in_blocks(source, tiles, (&source.map, &style), over, &mut |tiles| {
            outline(&edges, source.tile, tiles, drawn)
        })?;
        push(paths, source.map, &style);
    }
    Some(out)
}

/// A path no longer than this on the page is drawn whole from a mask where it can't be from its edges, however sharp the
/// screen is. A longer one wouldn't be drawn to its end.
const SHORT: f32 = 512.0;

/// How many tiles are joined in a block, at most, where all of them in one have too many edges beside each other.
const BLOCKS: [usize; 2] = [16, 4];

/// What `path` makes of all of `tiles`: one path, or several where one can't be drawn to its end.
///
/// A long path is drawn from its edges, and can't be where too many of them are level with a pixel in one loop. Then the
/// loops are of blocks of tiles that each start where the one before still draws, when it's all right that a place is
/// covered twice (`over`). Paths of their own are the last resort.
fn in_blocks(
    source: &Source,
    tiles: &Tiles,
    (transform, style): (&Transform, &PathStyle),
    over: Over,
    path: &mut dyn FnMut(&Tiles) -> Option<Path>,
) -> Option<Vec<Path>> {
    let whole = path(tiles)?;
    let m = &source.map;
    let sides = [source.tile.w * m[0].hypot(m[1]), source.tile.h * m[2].hypot(m[3])];
    let most = sides.map(|side| ((SHORT / side) as usize).max(1));
    let [columns, rows] = tiles.size();
    let fits = |path: &Path| {
        // As on a screen with three pixels to one of the page's: a path that long has as many edges beside a pixel on any.
        let unit = 1.0 / (3.0 * max_scale(transform));
        path.segs().len() <= crate::paint::edges::MAX_TILE_ENTRIES
            || crate::paint::edges::program(path, transform, style, unit).is_some()
    };
    if (columns <= most[0] && rows <= most[1]) || fits(&whole) {
        return Some(vec![whole]);
    }
    if over != Over::Nothing && *style == PathStyle::Fill(FillRule::NonZero) {
        for most in BLOCKS {
            let mut segs = Vec::new();
            for block in tiles.blocks([most; 2], true) {
                segs.extend_from_slice(path(&block)?.segs());
            }
            let path = Path::from_segs(segs);
            if fits(&path) {
                return Some(vec![path]);
            }
        }
    }
    tiles.blocks(most, over == Over::Paths).iter().map(path).collect()
}

/// What may cover a place twice: shapes that stay in their tiles have no need to, and those that are see-through may only
/// within a path.
#[derive(Clone, Copy, PartialEq)]
enum Over {
    Nothing,
    Loops,
    Paths,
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
fn copies(path: &Path, in_tile: &Transform, source: &Source, tiles: &Tiles, room: &mut Room) -> Option<Path> {
    let n = path.segs().len().checked_mul(tiles.len())?;
    room.take(n)?;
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
    around: Vec<[Place; 2]>,
}

impl Shape {
    /// Adds `other`, when that draws as the two after each other do: of two that are see-through, where both are is darker.
    fn add(&mut self, other: Shape, opaque: bool) -> bool {
        let apart = |a: &[Place; 2], b: &[Place; 2]| (0..2).any(|i| a[1][i] <= b[0][i] || b[1][i] <= a[0][i]);
        let alone = |b: &[Place; 2]| self.around.iter().all(|a| apart(a, b));
        let can =
            self.plain && other.plain && self.around.len() < MOST_SHAPES && (opaque || other.around.iter().all(alone));
        if can {
            self.edges.extend(other.edges);
            self.around.extend(other.around);
        }
        can
    }

    /// What's drawn of `path` in its tile, cut to it. `None` when there's no `room` for the edges it takes, outside the
    /// tile too.
    fn new(
        path: &Path,
        drawn: &Transform,
        in_tile: &Transform,
        style: &PathStyle,
        tile: Rect,
        room: &mut Room,
    ) -> Option<Shape> {
        let near = NEAR / max_scale(drawn).max(1e-6);
        let (rings, rule) = match style {
            PathStyle::Fill(rule) => {
                let rings = rings::subpaths(path, near, room)?;
                (rings.into_iter().map(|(ring, _)| ring).collect(), *rule)
            }
            PathStyle::Stroke(s) => {
                let rings = match rings::stroked(path, s, near, room) {
                    Some(rings) => rings,
                    None if room.is_used_up() => return None,
                    None => lines(path, drawn, s, room)?,
                };
                (rings, FillRule::NonZero)
            }
        };
        let stroke = matches!(style, PathStyle::Stroke(_));
        let mut plain = stroke || (rule == FillRule::NonZero && rings.len() == 1);
        let mut edges = Vec::new();
        let (mut least, mut most) = ([SIDE; 2], [0; 2]);
        for mut ring in rings {
            for (p, c) in &mut ring {
                *p = apply(in_tile, *p);
                *c = c.map(|c| apply(in_tile, c));
            }
            plain &= stroke || convex(&rings::corners(&ring));
            // Turned the same way, so where the pieces overlap they add instead of cancelling.
            if plain && rings::area(&ring) < 0.0 {
                ring = rings::turned(&ring);
            }
            for (axis, size) in [(0, tile.w), (1, tile.h)] {
                ring = rings::cut(&ring, axis, 0.0, 1.0);
                ring = rings::cut(&ring, axis, size, -1.0);
            }
            let step = |v: f32, size: f32| (f64::from(v / size) * SIDE as f64).round() as i64;
            let place = |p: Point| [step(p[0], tile.w), step(p[1], tile.h)];
            let inside = |p: Place| p.map(|v| v.clamp(0, SIDE));
            for (i, &(from, control)) in ring.iter().enumerate() {
                let (from, to) = (inside(place(from)), inside(place(ring[(i + 1) % ring.len()].0)));
                // A curve along the tile's edge is a line.
                let flat = |c: &Place| (0..2).any(|i| from[i] == to[i] && c[i] == from[i]);
                let control = control.map(place).filter(|c| !flat(c));
                if from != to || control.is_some() {
                    edges.push((from, to, control));
                }
                for p in [Some(from), control.map(inside)].into_iter().flatten() {
                    for i in 0..2 {
                        (least[i], most[i]) = (least[i].min(p[i]), most[i].max(p[i]));
                    }
                }
            }
        }
        Some(Shape {
            edges,
            rule,
            plain,
            around: vec![[least, most]],
        })
    }
}

/// What a stroke covers, in lines, where [`rings::stroked`] has no outline for it. `None` when there's no `room`
/// for them.
fn lines(path: &Path, drawn: &Transform, s: &Stroke, room: &mut Room) -> Option<Vec<Ring>> {
    let fine = drawn.map(|v| v * FINER);
    let (mut line, mut polys) = (Polylines::default(), Polylines::default());
    vector::flatten(path, &fine, &IDENTITY, &mut line);
    if let Some(d) = s.dash.as_deref() {
        // Before they're there, as a short path can have very many.
        let periods = vector::periods(&line, d);
        let edges = periods * d.lengths().len() as f32 * DASH_EDGES;
        if periods <= vector::MOST_PERIODS && edges > room.0 as f32 {
            room.0 = 0;
            return None;
        }
        let mut dashes = Polylines::default();
        vector::dash(&line, d, &mut dashes);
        line = dashes;
    }
    let round = s.join == LineJoin::Round || s.cap == LineCap::Round;
    let each = if round {
        vector::round_sides(s.width / 2.0 * max_scale(&fine))
    } else {
        6
    };
    room.take(line.points().len().saturating_mul(each))?;
    vector::stroke(&line, s, max_scale(&fine), &mut polys);
    let half = |a: Point, b: Point| [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0];
    let ring = |poly: &[Point]| match *poly {
        // A line's ends have a corner where it meets the next, as the joins between them do.
        [a, b, c, d] => [a, b, half(b, c), c, d, half(d, a)].map(|p| (p, None)).to_vec(),
        _ => poly.iter().map(|&p| (p, None)).collect(),
    };
    Some(polys.iter().map(|(poly, _)| ring(poly)).collect())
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

/// What an edge meets on its other side: nothing, itself in its own tile, or a copy in the tile this far off.
#[derive(Clone, Copy, PartialEq)]
enum Meets {
    Nothing,
    Own,
    Next([i32; 2]),
}

/// The outline of the shape with these `edges` in every tile, as if it were drawn in one go.
fn outline(edges: &[(Edge, Meets)], tile: Rect, tiles: &Tiles, room: &mut Room) -> Option<Path> {
    let n = edges.len().checked_mul(tiles.len())?;
    room.take(n)?;
    let mut segs = Vec::new();
    let mut add = |places: &Loop, [column, row]: [i32; 2]| {
        let at = |[x, y]: Place| {
            let along = |v: i64, cell: i32| (i64::from(cell) * SIDE + v) as f64 / SIDE as f64;
            [
                tile.x + (along(x, column) * f64::from(tile.w)) as f32,
                tile.y + (along(y, row) * f64::from(tile.h)) as f32,
            ]
        };
        segs.push(Seg::Move(at(places[0].0)));
        for (i, &(_, control)) in places.iter().enumerate() {
            let to = at(places[(i + 1) % places.len()].0);
            match control {
                Some(c) => segs.push(Seg::Quad(at(c), to)),
                None if i + 1 == places.len() => {}
                None => segs.push(Seg::Line(to)),
            }
        }
        segs.push(Seg::Close);
    };
    if !edges.iter().any(|(_, m)| matches!(m, Meets::Next(_))) {
        // Every tile's outline is its own.
        let own = loops(edges.iter().map(|(e, _)| *e).collect());
        for cell in tiles.iter() {
            own.iter().for_each(|places| add(places, cell));
        }
        return Some(Path::from_segs(segs));
    }
    let mut all = Vec::with_capacity(n);
    for [column, row] in tiles.iter() {
        let by = [i64::from(column) * SIDE, i64::from(row) * SIDE];
        for (edge, meets) in edges {
            let gone = match meets {
                Meets::Nothing | Meets::Own => false,
                Meets::Next([x, y]) => tiles.has([column + x, row + y]),
            };
            if !gone {
                let p = |p: Place| [p[0] + by[0], p[1] + by[1]];
                all.push((p(edge.0), p(edge.1), edge.2.map(p)));
            }
        }
    }
    loops(all).iter().for_each(|places| add(places, [0, 0]));
    Some(Path::from_segs(segs))
}

/// `edges` with those that lie on the tile's edge cut wherever another comes to that edge or the one opposite. `None` when
/// there's no `room` for the parts.
fn split(edges: Vec<Edge>, room: &mut Room) -> Option<Vec<Edge>> {
    let on_edge = |v: i64| v == 0 || v == SIDE;
    // Where they come to the left and right edges, and to the top and bottom.
    let stops = [0, 1].map(|axis| {
        let places = edges.iter().map(|e| e.0).filter(|p| on_edge(p[axis]));
        let mut stops: Vec<i64> = places.map(|p| p[1 - axis]).collect();
        stops.order_by(|a, b| a.cmp(b));
        stops.dedup();
        stops
    });
    let mut out = Vec::with_capacity(edges.len());
    for (from, to, control) in edges {
        let along = |a: &usize| control.is_none() && from[*a] == to[*a] && on_edge(from[*a]);
        let Some(axis) = [0, 1].into_iter().find(along) else {
            out.push((from, to, control));
            continue;
        };
        let (a, b) = (from[1 - axis], to[1 - axis]);
        let stops = &stops[axis];
        let between = stops.partition_point(|&s| s <= a.min(b))..stops.partition_point(|&s| s < a.max(b));
        room.take(between.len())?;
        let mut at = from;
        let mut go = |stop: i64| {
            let mut next = from;
            next[1 - axis] = stop;
            out.push((at, next, None));
            at = next;
        };
        match a < b {
            true => stops[between].iter().for_each(|&s| go(s)),
            false => stops[between].iter().rev().for_each(|&s| go(s)),
        }
        go(b);
    }
    Some(out)
}

/// Each of `edges` with what it meets: another that goes the other way between the same places, in its own tile or, on
/// the tile's edge, in the next. Nothing ends there, so neither is part of the outline: those of its own are left out.
fn met(edges: Vec<Edge>) -> Vec<(Edge, Meets)> {
    // Both sides of an edge between two tiles under the left or upper one's place, and whether it's the other's.
    let mut keyed: Vec<(Edge, bool, [i32; 2], usize)> = (edges.iter().enumerate())
        .map(|(i, &(mut a, mut b, c))| {
            let mut beyond = [0; 2];
            for axis in [0, 1] {
                if c.is_none() && a[axis] == SIDE && b[axis] == SIDE {
                    (a[axis], b[axis], beyond[axis]) = (0, 0, 1);
                }
            }
            (if a < b { (a, b, c) } else { (b, a, c) }, a < b, beyond, i)
        })
        .collect();
    keyed.order_by(|a, b| a.cmp(b));
    let mut out: Vec<(Edge, Meets)> = edges.into_iter().map(|e| (e, Meets::Nothing)).collect();
    let mut rest = &keyed[..];
    while let Some(first) = rest.first() {
        let (same, others) = rest.split_at(rest.partition_point(|k| k.0 <= first.0));
        rest = others;
        let (back, forth) = same.split_at(same.partition_point(|k| !k.1));
        // By which tile each is under, and of those the ones that haven't met another.
        let mut forth: Vec<_> = forth.chunk_by(|a, b| a.2 == b.2).collect();
        // In its own tile first: those don't depend on which tiles there are.
        for own in [true, false] {
            for a in back {
                if out[a.3].1 != Meets::Nothing {
                    continue;
                }
                let free = forth
                    .iter_mut()
                    .find(|f| f.first().is_some_and(|b| (a.2 == b.2) == own));
                if let Some(b) = free.and_then(|f| f.split_off_first()) {
                    let to = |from: [i32; 2], to: [i32; 2]| match own {
                        true => Meets::Own,
                        false => Meets::Next([from[0] - to[0], from[1] - to[1]]),
                    };
                    (out[a.3].1, out[b.3].1) = (to(a.2, b.2), to(b.2, a.2));
                }
            }
        }
    }
    out.retain(|(_, m)| *m != Meets::Own);
    out
}

/// A closed loop: its places, each with the control of the curve to the next.
type Loop = Vec<(Place, Option<Place>)>;

/// `edges` one after another, in closed loops: as many end at each place as start there. Places on a straight line are
/// left out.
fn loops(mut edges: Vec<Edge>) -> Vec<Loop> {
    edges.order_by(|a, b| a.cmp(b));
    let mut used = vec![false; edges.len()];
    // How many of those that start at a place are used, kept where the first of them is. They're used in order.
    let mut gone = vec![0; edges.len()];
    let first_from = |p: Place| edges.partition_point(|e| e.0 < p);
    let mut out = Vec::new();
    for i in 0..edges.len() {
        if used[i] {
            continue;
        }
        let start = edges[i].0;
        let mut places = Loop::new();
        let mut next = Some(i);
        while let Some(i) = next {
            used[i] = true;
            let (from, to, control) = edges[i];
            gone[first_from(from)] += 1;
            drop_straight(&mut places, from);
            places.push((from, control));
            if to == start {
                break;
            }
            let at = first_from(to);
            next = (at < edges.len())
                .then(|| at + gone[at])
                .filter(|&k| edges.get(k).is_some_and(|e| e.0 == to));
        }
        // The last place may be on the line back to the start.
        drop_straight(&mut places, start);
        if places.len() > 2 || places.iter().any(|p| p.1.is_some()) {
            out.push(places);
        }
    }
    out
}

/// Takes the last of `places` away when it's on a line from the one before to `next`.
fn drop_straight(places: &mut Loop, next: Place) {
    if let [.., (a, None), (b, None)] = places[..]
        && straight(a, b, next)
    {
        places.pop();
    }
}

/// Whether `b` is on the way from `a` to `c`.
fn straight(a: Place, b: Place, c: Place) -> bool {
    let d = |p: Place, q: Place| [i128::from(q[0] - p[0]), i128::from(q[1] - p[1])];
    let (u, v) = (d(a, b), d(b, c));
    u[0] * v[1] == u[1] * v[0] && u[0] * v[0] + u[1] * v[1] >= 0
}

#[cfg(test)]
mod tests;
