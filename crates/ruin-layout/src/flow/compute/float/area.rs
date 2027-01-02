//! The part of a float's margin box that lines keep clear of, where CSS's `shape-outside` makes it another than the
//! whole box.
//!
//! Lines ask how far across it reaches between two heights ([`FloatArea::reach`]), which each kind of shape answers
//! exactly, its margin included, so that a line is as narrow as the shape beside it and no narrower.

use crate::flow::util::sys::Vec;

/// A point, or a pair of radii: across, then down
type Pair = [f32; 2];

/// The most points outlines are kept with: more than that are kept as rows, a pixel tall where there aren't too many of
/// them, so that asking how far a shape reaches never takes long, whatever its path.
const MOST_POINTS: usize = 32;

/// How many points one counts as where its shape has a margin, which is round about it.
const ROUND_POINT: usize = 8;

/// The most rows a shape is kept in.
const MOST_ROWS: f32 = 1024.0;

/// How many rows, or groups of them, are kept together as one, so that however many are beside a line, few are looked at.
const GROUP: usize = 8;

/// About the most rows, all together, that are looked at to add a margin to a shape kept in them: with a margin that
/// reaches across so many, those it's kept in with its margin are taller.
const MOST_GROWN: f32 = 128.0 * MOST_ROWS;

/// About the most rows that all of such an outline's lines cross: those of one that goes up and down more often than
/// this many times its height are taller.
const MOST_CROSSED: f32 = 64.0 * MOST_ROWS;

/// A float's shape, with its margin, in pixels from the top left of the float's margin box
#[derive(Debug, Clone, PartialEq)]
pub struct FloatArea {
    /// The width of the float's margin box, which cuts the shape
    width: f32,
    /// The height of the float's margin box, which cuts the shape
    height: f32,
    /// What the shape is
    shape: AreaShape,
    /// Where it starts and ends, down from the top of the margin box: it ends before it starts where there's nothing of it
    extent: Pair,
    /// How far across it reaches at its widest, all the way down
    whole: Option<(f32, f32)>,
    /// How far across each [`GROUP`] of its rows reaches, then each as many groups, and so on: nothing for a shape that
    /// isn't in rows
    groups: Vec<Vec<Option<Pair>>>,
}

#[cfg(test)]
thread_local! {
    /// How many times a shape was asked how far across it reaches, on this thread.
    pub(crate) static REACHES: core::cell::Cell<usize> = const { core::cell::Cell::new(0) };
}

/// The kinds of shape lines can go around
#[derive(Debug, Clone, PartialEq)]
pub enum AreaShape {
    /// A box from its top left corner to its bottom right one, with the radii of its corners from the top left on: a
    /// circle or an ellipse is one too
    Rounded {
        /// The left, top, right and bottom edges
        edges: [f32; 4],
        /// The radii of the top left, top right, bottom right and bottom left corners
        radii: [Pair; 4],
    },
    /// Everything within `margin` of the outlines, each of whose last points joins its first, and in them
    Outlines {
        /// The points of each outline
        outlines: Vec<Vec<Pair>>,
        /// How far the shape reaches past them
        margin: f32,
    },
    /// Everything within `margin` of rows, down from `top`, each with the left and right ends of what's in it
    Rows {
        /// Where the first row starts
        top: f32,
        /// How tall each row is
        tall: f32,
        /// The rows
        rows: Vec<Option<Pair>>,
        /// How far in from a row's top and bottom its margin starts: half a pixel for an image's, whose pixels are
        /// looked at in their middles
        inset: f32,
        /// How far the shape reaches past them
        margin: f32,
    },
}

impl AreaShape {
    /// `edges` and `radii` with the shape grown by `margin` all around
    pub fn rounded([x0, y0, x1, y1]: [f32; 4], radii: [Pair; 4], margin: f32) -> AreaShape {
        AreaShape::Rounded {
            edges: [x0 - margin, y0 - margin, x1 + margin, y1 + margin],
            radii: radii.map(|r| r.map(|r| r + margin)),
        }
    }
}

/// The stretch that holds both `a` and `b`
fn join(a: Pair, b: Pair) -> Pair {
    [a[0].min(b[0]), a[1].max(b[1])]
}

/// How far a corner of `radii` leaves its box's side `down` from the box's top or bottom
fn corner([rx, ry]: Pair, down: f32) -> f32 {
    if down >= ry {
        return 0.0;
    }
    let up = (ry - down.max(0.0)) / ry;
    rx * (1.0 - (1.0 - up * up).max(0.0).sqrt())
}

/// How far across the line from `p` to `q` reaches between `top` and `bottom`, not counting where it only touches them
fn segment(p: Pair, q: Pair, top: f32, bottom: f32) -> Option<Pair> {
    let (p, q) = if p[1] <= q[1] { (p, q) } else { (q, p) };
    if p[1] == q[1] {
        return (top < p[1] && p[1] < bottom).then(|| [p[0].min(q[0]), p[0].max(q[0])]);
    }
    let (from, to) = (p[1].max(top), q[1].min(bottom));
    if from >= to {
        return None;
    }
    let at = |y: f32| p[0] + (q[0] - p[0]) * ((y - p[1]) / (q[1] - p[1]));
    let (a, b) = (at(from), at(to));
    Some([a.min(b), a.max(b)])
}

/// How far across everything within `r` of `c` reaches between `top` and `bottom`
fn disc(c: Pair, r: f32, top: f32, bottom: f32) -> Option<Pair> {
    if c[1] + r <= top || c[1] - r >= bottom {
        return None;
    }
    let off = c[1] - c[1].clamp(top, bottom);
    let across = (r * r - off * off).max(0.0).sqrt();
    Some([c[0] - across, c[0] + across])
}

/// How far across `outline` and everything within `margin` of it reaches between `top` and `bottom`
fn outline_reach(outline: &[Pair], margin: f32, top: f32, bottom: f32) -> Option<Pair> {
    let mut reach: Option<Pair> = None;
    let mut add = |more: Option<Pair>| reach = reach.map_or(more, |r| Some(more.map_or(r, |m| join(r, m))));
    for (i, &p) in outline.iter().enumerate() {
        let q = outline[(i + 1) % outline.len()];
        // Neither the line nor its margin is beside these heights
        if p[1].max(q[1]) + margin <= top || p[1].min(q[1]) - margin >= bottom {
            continue;
        }
        if margin <= 0.0 {
            add(segment(p, q, top, bottom));
            continue;
        }
        add(disc(p, margin, top, bottom));
        add(disc(q, margin, top, bottom));
        let (dx, dy) = (q[0] - p[0], q[1] - p[1]);
        let length = dx.hypot(dy);
        if length > 0.0 {
            let (nx, ny) = (dy / length * margin, -dx / length * margin);
            for side in [1.0, -1.0] {
                let moved = |p: Pair| [p[0] + nx * side, p[1] + ny * side];
                add(segment(moved(p), moved(q), top, bottom));
            }
        }
    }
    reach
}

/// `outlines` as rows a pixel tall, or taller where that's too many of them, each as wide as the widest part of the
/// outlines in it: those that are beside a margin box `height` tall, or whose `margin` is
fn outline_rows(outlines: &[Vec<Pair>], margin: f32, height: f32) -> AreaShape {
    let down = || outlines.iter().flatten().map(|p| p[1]);
    // From a whole pixel, as most lines are.
    let top = down().fold(f32::INFINITY, f32::min).max(-margin).floor();
    let bottom = down().fold(f32::NEG_INFINITY, f32::max).min(height + margin);
    let long = bottom - top;
    let count = if long > 0.0 && long.is_finite() {
        long.ceil().min(MOST_ROWS)
    } else {
        0.0
    };
    let crossed: f32 = outlines
        .iter()
        .flat_map(|o| o.iter().zip(o.iter().cycle().skip(1)))
        .map(|(p, q)| (p[1].clamp(top, bottom.max(top)) - q[1].clamp(top, bottom.max(top))).abs() / long * count)
        .sum();
    let count = if crossed > MOST_CROSSED {
        (count * MOST_CROSSED / crossed).ceil()
    } else {
        count
    };
    let tall = if count > 0.0 { (long / count).max(1.0) } else { 1.0 };
    let mut rows: Vec<Option<Pair>> = core::iter::repeat_n(None, count as usize).collect();
    for outline in outlines {
        for (i, &p) in outline.iter().enumerate() {
            let q = outline[(i + 1) % outline.len()];
            let first = ((p[1].min(q[1]) - top) / tall).floor().max(0.0) as usize;
            let past = ((p[1].max(q[1]) - top) / tall).ceil().max(0.0) as usize;
            for (k, row) in rows.iter_mut().enumerate().take(past).skip(first) {
                let y = top + k as f32 * tall;
                if let Some(more) = segment(p, q, y, y + tall) {
                    *row = Some(row.map_or(more, |r| join(r, more)));
                }
            }
        }
    }
    AreaShape::Rows {
        top,
        tall,
        rows,
        inset: 0.0,
        margin,
    }
}

/// How far across `rows` (see [`AreaShape::Rows`]) and their margin reach between `top` and `bottom`
fn rows_reach(
    rows: &[Option<Pair>],
    first: f32,
    tall: f32,
    inset: f32,
    margin: f32,
    top: f32,
    bottom: f32,
) -> Option<Pair> {
    // Rounded down, and up, as numbers from 0 are when they're made whole: `floor` and `ceil` are calls on some computers.
    let from = ((top - first - margin) / tall).max(0.0) as usize;
    let to = ((bottom - first + margin) / tall).max(0.0);
    let to = (to as usize)
        .saturating_add(usize::from(to.fract() > 0.0))
        .min(rows.len());
    (rows.get(from..to)?.iter().zip(from..))
        .filter_map(|(row, k)| {
            let [left, right] = (*row)?;
            let y = first + k as f32 * tall;
            if y < bottom && top < y + tall {
                return Some([left - margin, right + margin]);
            }
            // How far these heights are from the row
            let away = (y - bottom).max(top - (y + tall)).max(0.0) + inset;
            if away >= margin {
                return None;
            }
            let across = (margin * margin - away * away).max(0.0).sqrt();
            Some([left - across, right + across])
        })
        .reduce(join)
}

/// How far across each group of `rows` reaches, then each group of those, until there's one group
fn grouped(rows: &[Option<Pair>]) -> Vec<Vec<Option<Pair>>> {
    let group = |rows: &[Option<Pair>]| rows.iter().copied().flatten().reduce(join);
    let mut groups: Vec<Vec<Option<Pair>>> = Vec::new();
    loop {
        let last = groups.last().map_or(rows, |g| &g[..]);
        if last.len() <= GROUP {
            return groups;
        }
        let next = last.chunks(GROUP).map(group).collect();
        groups.push(next);
    }
}

/// How far across the rows from `from` up to `to` reach, all of whose `groups` are [`grouped`]
fn grouped_reach(rows: &[Option<Pair>], groups: &[Vec<Option<Pair>>], mut from: usize, mut to: usize) -> Option<Pair> {
    let mut reach: Option<Pair> = None;
    let mut add = |row: Option<Pair>| {
        if let Some(row) = row {
            reach = Some(reach.map_or(row, |r| join(r, row)));
        }
    };
    let mut rows = rows;
    let mut groups = groups.iter();
    while from < to {
        // What's at the ends of whole groups.
        while from < to && !from.is_multiple_of(GROUP) {
            add(rows[from]);
            from += 1;
        }
        while from < to && !to.is_multiple_of(GROUP) {
            to -= 1;
            add(rows[to]);
        }
        match groups.next() {
            Some(next) => {
                (from, to) = (from / GROUP, to / GROUP);
                rows = next;
            }
            None => {
                rows[from..to].iter().for_each(|&row| add(row));
                break;
            }
        }
    }
    reach
}

/// `shape` with its margin in its rows, if it's in rows with one, down a margin box `height` tall: so many rows may be
/// within a margin of a line that they're looked at once, not for each line
fn grown(shape: AreaShape, height: f32) -> AreaShape {
    let AreaShape::Rows {
        top,
        tall,
        ref rows,
        inset,
        margin,
    } = shape
    else {
        return shape;
    };
    if margin <= 0.0 {
        return shape;
    }
    let from = (top - margin).max(0.0).floor();
    // However tall a style has it.
    let long = (top + rows.len() as f32 * tall + margin).min(height).min(1e30) - from;
    let within = (2.0 * margin / tall + 1.0).min(rows.len() as f32);
    let count = if long > 0.0 && rows.iter().any(Option::is_some) {
        (MOST_GROWN / within).min(MOST_ROWS).min(long).ceil()
    } else {
        0.0
    };
    let row = if count > 0.0 { (long / count).max(1.0) } else { 1.0 };
    let reach = |k: usize| {
        let y = from + k as f32 * row;
        rows_reach(rows, top, tall, inset, margin, y, y + row)
    };
    AreaShape::Rows {
        top: from,
        tall: row,
        rows: (0..count as usize).map(reach).collect(),
        inset: 0.0,
        margin: 0.0,
    }
}

impl FloatArea {
    /// `shape` in a margin box `width` by `height`, which cuts it
    pub fn new(width: f32, height: f32, shape: AreaShape) -> FloatArea {
        let many = |outlines: &[Vec<Pair>], margin: f32| {
            let points = outlines.iter().map(Vec::len).sum::<usize>();
            points
                > if margin > 0.0 {
                    MOST_POINTS / ROUND_POINT
                } else {
                    MOST_POINTS
                }
        };
        let shape = match shape {
            AreaShape::Outlines { outlines, margin } if many(&outlines, margin) => {
                outline_rows(&outlines, margin, height)
            }
            shape => shape,
        };
        let shape = grown(shape, height);
        let [top, bottom] = match &shape {
            AreaShape::Rounded {
                edges: [_, top, _, bottom],
                ..
            } => [*top, *bottom],
            AreaShape::Outlines { outlines, margin } => {
                let down = || outlines.iter().flatten().map(|p| p[1]);
                let (top, bottom) = (
                    down().fold(f32::INFINITY, f32::min),
                    down().fold(f32::NEG_INFINITY, f32::max),
                );
                [top - margin, bottom + margin]
            }
            AreaShape::Rows { top, tall, rows, .. } => {
                let at = |k: usize| top + k as f32 * tall;
                let (first, last) = (
                    rows.iter().position(Option::is_some),
                    rows.iter().rposition(Option::is_some),
                );
                match (first, last) {
                    (Some(first), Some(last)) => [at(first), at(last + 1)],
                    _ => [f32::INFINITY, f32::NEG_INFINITY],
                }
            }
        };
        let groups = match &shape {
            AreaShape::Rows { rows, .. } => grouped(rows),
            _ => Vec::new(),
        };
        let mut area = FloatArea {
            width,
            height,
            shape,
            extent: [top.max(0.0), bottom.min(height)],
            whole: None,
            groups,
        };
        area.whole = area.reach(area.extent[0], area.extent[1]);
        area
    }

    /// How far across the shape reaches at its widest
    pub(super) fn whole(&self) -> Option<(f32, f32)> {
        self.whole
    }

    /// Where the shape starts and ends, down from the top of the margin box
    pub(super) fn extent(&self) -> (f32, f32) {
        (self.extent[0], self.extent[1])
    }

    /// How far across the shape reaches between `top` and `bottom` down the margin box, from its left edge: `None`
    /// where the shape isn't
    pub fn reach(&self, top: f32, bottom: f32) -> Option<(f32, f32)> {
        #[cfg(test)]
        REACHES.set(REACHES.get() + 1);
        let (top, bottom) = (top.max(0.0), bottom.min(self.height));
        if top >= bottom {
            return None;
        }
        let [left, right] = match &self.shape {
            AreaShape::Rounded {
                edges: [x0, y0, x1, y1],
                radii: [top_left, top_right, bottom_right, bottom_left],
            } => {
                let (from, to) = (top.max(*y0), bottom.min(*y1));
                if from >= to || x0 >= x1 {
                    return None;
                }
                // Each side is furthest out at the height nearest the straight part between its corners, so of what
                // the corners at its two ends cut off there, at most one counts.
                let cut = |above: &Pair, below: &Pair| corner(*above, to - y0).max(corner(*below, y1 - from));
                [x0 + cut(top_left, bottom_left), x1 - cut(top_right, bottom_right)]
            }
            AreaShape::Outlines { outlines, margin } => outlines
                .iter()
                .filter_map(|o| outline_reach(o, *margin, top, bottom))
                .reduce(join)?,
            AreaShape::Rows {
                top: first, tall, rows, ..
            } => {
                // Their margin is in them (see [`grown`]), so it's the rows from the first beside these heights to the
                // last: which those are may be one off, for rounding.
                let mut from = ((top - first) / tall).max(0.0) as usize;
                let mut to = (((bottom - first) / tall).max(0.0) as usize)
                    .saturating_add(1)
                    .min(rows.len());
                let beside = |k: usize| {
                    let y = first + k as f32 * tall;
                    y < bottom && top < y + tall
                };
                while from < to && !beside(from) {
                    from += 1;
                }
                while from < to && !beside(to - 1) {
                    to -= 1;
                }
                grouped_reach(rows, &self.groups, from, to)?
            }
        };
        let (left, right) = (left.max(0.0), right.min(self.width));
        (left < right).then_some((left, right))
    }
}

#[cfg(test)]
mod tests;
