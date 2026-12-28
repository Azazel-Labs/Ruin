//! The part of a float's margin box that lines keep clear of, where CSS's `shape-outside` makes it another than the
//! whole box.
//!
//! Lines ask how far across it reaches between two heights ([`FloatArea::reach`]), which each kind of shape answers
//! exactly, its margin included, so that a line is as narrow as the shape beside it and no narrower.

use crate::flow::util::sys::Vec;

/// A point, or a pair of radii: across, then down
type Pair = [f32; 2];

/// The most points outlines are kept with: more than that are kept as rows, so that no float's shape takes more than a
/// few kilobytes, whatever its path.
const MOST_POINTS: usize = 1024;

/// The most rows such an outline is kept in.
const MOST_ROWS: f32 = 1024.0;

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
    let top = down().fold(f32::INFINITY, f32::min).max(-margin);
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
    let tall = if count > 0.0 { long / count } else { 1.0 };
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

impl FloatArea {
    /// `shape` in a margin box `width` by `height`, which cuts it
    pub fn new(width: f32, height: f32, shape: AreaShape) -> FloatArea {
        let shape = match shape {
            AreaShape::Outlines { outlines, margin } if outlines.iter().map(Vec::len).sum::<usize>() > MOST_POINTS => {
                outline_rows(&outlines, margin, height)
            }
            shape => shape,
        };
        FloatArea { width, height, shape }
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
                top: first,
                tall,
                rows,
                inset,
                margin,
            } => {
                let from = ((top - first - margin) / tall).floor().max(0.0) as usize;
                let to = (((bottom - first + margin) / tall).ceil().max(0.0) as usize).min(rows.len());
                (rows.get(from..to)?.iter().zip(from..))
                    .filter_map(|(row, k)| {
                        let [left, right] = (*row)?;
                        let y = first + k as f32 * tall;
                        if y < bottom && top < y + tall {
                            return Some([left - margin, right + margin]);
                        }
                        // How far these heights are from the row
                        let away = (y - bottom).max(top - (y + tall)).max(0.0) + inset;
                        if away >= *margin {
                            return None;
                        }
                        let across = (margin * margin - away * away).max(0.0).sqrt();
                        Some([left - across, right + across])
                    })
                    .reduce(join)?
            }
        };
        let (left, right) = (left.max(0.0), right.min(self.width));
        (left < right).then_some((left, right))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: Option<(f32, f32)>, b: (f32, f32)) {
        let a = a.unwrap();
        assert!(
            (a.0 - b.0).abs() < 0.01 && (a.1 - b.1).abs() < 0.01,
            "{a:?} is not {b:?}"
        );
    }

    #[test]
    fn a_circle_is_as_wide_as_it_is_at_its_widest_between_two_heights() {
        let circle = FloatArea::new(
            100.0,
            100.0,
            AreaShape::rounded([0.0, 0.0, 100.0, 100.0], [[50.0; 2]; 4], 0.0),
        );
        close(circle.reach(0.0, 20.0), (10.0, 90.0));
        close(circle.reach(40.0, 60.0), (0.0, 100.0));
        close(circle.reach(80.0, 100.0), (10.0, 90.0));
        assert_eq!(circle.reach(100.0, 120.0), None);
        assert_eq!(circle.reach(-20.0, 0.0), None);
        // A margin past the margin box is cut by it.
        let grown = AreaShape::rounded([25.0, 25.0, 75.0, 75.0], [[25.0; 2]; 4], 30.0);
        close(FloatArea::new(100.0, 100.0, grown).reach(45.0, 55.0), (0.0, 100.0));
    }

    #[test]
    fn an_outline_s_margin_is_round_at_its_points() {
        let triangle = vec![vec![[50.0, 20.0], [80.0, 80.0], [20.0, 80.0]]];
        let area = |margin| {
            let outlines = triangle.clone();
            FloatArea::new(100.0, 100.0, AreaShape::Outlines { outlines, margin })
        };
        assert_eq!(area(0.0).reach(0.0, 20.0), None);
        close(area(0.0).reach(20.0, 40.0), (40.0, 60.0));
        assert_eq!(area(0.0).reach(80.0, 100.0), None);
        close(area(10.0).reach(0.0, 14.0), (42.0, 58.0));
        close(area(10.0).reach(80.0, 90.0), (10.0, 90.0));
        close(area(10.0).reach(86.0, 90.0), (12.0, 88.0));
    }

    #[test]
    fn rows_grow_by_their_margin_all_around() {
        let mut rows = vec![None; 10];
        rows[5] = Some([4.0, 6.0]);
        let area = |tall, margin| {
            let rows = rows.clone();
            FloatArea::new(
                100.0,
                100.0,
                AreaShape::Rows {
                    top: 20.0,
                    tall,
                    rows,
                    inset: 0.5,
                    margin,
                },
            )
        };
        assert_eq!(area(1.0, 0.0).reach(20.0, 25.0), None);
        close(area(1.0, 0.0).reach(24.5, 25.5), (4.0, 6.0));
        assert_eq!(area(1.0, 0.0).reach(26.0, 27.0), None);
        close(area(1.0, 3.0).reach(25.0, 26.0), (1.0, 9.0));
        // Two pixels and a half from the row's middle.
        let across = (9f32 - 6.25).sqrt();
        close(area(1.0, 3.0).reach(22.0, 23.0), (4.0 - across, 6.0 + across));
        assert_eq!(area(1.0, 3.0).reach(20.0, 22.0), None);
        assert_eq!(area(1.0, 3.0).reach(29.0, 40.0), None);
        // Rows four pixels tall, the sixth from 40 to 44.
        assert_eq!(area(4.0, 0.0).reach(30.0, 40.0), None);
        close(area(4.0, 0.0).reach(43.0, 50.0), (4.0, 6.0));
        close(area(4.0, 3.0).reach(46.0, 50.0), (4.0 - across, 6.0 + across));
        // However far a margin goes, it's worked out as it's asked for.
        for margin in [1e9, f32::INFINITY] {
            close(area(1.0, margin).reach(0.0, 1.0), (0.0, 100.0));
        }
    }

    #[test]
    fn an_outline_of_many_points_is_kept_in_rows() {
        // A circle of 20,000 points, and one of few.
        let circle = |n: usize| {
            let at = |k: usize| (k as f32 / n as f32 * std::f32::consts::TAU).sin_cos();
            let outline = (0..n).map(at).map(|(s, c)| [50.0 + 40.0 * c, 50.0 + 40.0 * s]);
            AreaShape::Outlines {
                outlines: vec![outline.collect()],
                margin: 5.0,
            }
        };
        let (many, few) = (
            FloatArea::new(100.0, 100.0, circle(20_000)),
            FloatArea::new(100.0, 100.0, circle(500)),
        );
        assert!(matches!(&many.shape, AreaShape::Rows { rows, .. } if rows.len() == 80));
        assert!(matches!(&few.shape, AreaShape::Outlines { .. }));
        // No narrower than it is, and no wider than it is up to a row away.
        let holds = |a: Option<(f32, f32)>, b: Option<(f32, f32)>| {
            b.is_none_or(|b| a.is_some_and(|a| a.0 <= b.0 + 0.01 && a.1 >= b.1 - 0.01))
        };
        for y in 0..100 {
            let y = y as f32;
            let kept = many.reach(y, y + 1.0);
            assert!(holds(kept, few.reach(y, y + 1.0)), "{y}: {kept:?}");
            assert!(holds(few.reach(y - 1.0, y + 2.0), kept), "{y}: {kept:?}");
        }
        // As tall as a style likes, it's no more rows.
        for scale in [1e9, f32::INFINITY, 0.0] {
            let AreaShape::Outlines { mut outlines, margin } = circle(20_000) else {
                unreachable!()
            };
            for p in outlines.iter_mut().flatten() {
                p[1] *= scale;
            }
            let tall = FloatArea::new(100.0, 100.0 * scale, AreaShape::Outlines { outlines, margin });
            assert!(matches!(&tall.shape, AreaShape::Rows { rows, .. } if rows.len() <= 1024));
            tall.reach(0.0, 20.0);
        }
    }

    #[test]
    fn an_outline_that_goes_up_and_down_is_kept_in_fewer_rows() {
        let zigzag = |points: usize| {
            let at = |k: usize| [k as f32 / points as f32 * 100.0, (k % 2) as f32 * 900.0];
            let shape = AreaShape::Outlines {
                outlines: vec![(0..points).map(at).collect()],
                margin: 0.0,
            };
            FloatArea::new(100.0, 900.0, shape)
        };
        let area = zigzag(10_000);
        assert!(matches!(&area.shape, AreaShape::Rows { rows, .. } if rows.len() == 7));
        close(area.reach(400.0, 420.0), (0.0, 99.99));
        // One that goes around as a drawing does is in rows of a pixel, however many points it has.
        let around = |k: usize| match k < 5000 {
            true => [80.0 + (k % 2) as f32, k as f32 * 0.18],
            false => [20.0 - (k % 2) as f32, (10_000 - k) as f32 * 0.18],
        };
        let outlines = vec![(0..10_000).map(around).collect()];
        let area = FloatArea::new(100.0, 900.0, AreaShape::Outlines { outlines, margin: 0.0 });
        assert!(matches!(&area.shape, AreaShape::Rows { rows, .. } if rows.len() == 900));
    }

    #[test]
    fn stretches_kept_as_floats_are_placed_are_those_asked_for_anew() {
        use crate::flow::{Clear, FloatContext, FloatDirection, FloatInsets, KeptBands, Size};
        let mut context = FloatContext::default();
        context.set_width(400.0);
        let (mut kept, mut out, mut anew) = (KeptBands::default(), Vec::new(), Vec::new());
        let [mut with, mut without] = [0; 2];
        for id in 0..200u64 {
            let size = Size {
                width: 10.0 + (id % 7) as f32,
                height: 30.0 + (id % 11) as f32 * 40.0,
            };
            let slope = AreaShape::Outlines {
                outlines: vec![vec![[0.0, 0.0], [size.width, 0.0], [0.0, size.height]]],
                margin: 0.0,
            };
            let direction = match id % 3 {
                0 => FloatDirection::Right,
                _ => FloatDirection::Left,
            };
            // Some have no shape, and lines are another height once.
            let area = (id % 5 > 0).then(|| std::sync::Arc::new(FloatArea::new(size.width, size.height, slope)));
            let none = FloatInsets::new(0.0, 0.0);
            context.place_floated_box(id, size, 0.0, none, direction, Clear::None, area);
            let line = if id < 150 { 20.0 } else { 23.5 };
            let before = REACHES.get();
            context.bands(15.0, none, line, Some(&mut kept), &mut out);
            let between = REACHES.get();
            context.bands(15.0, none, line, None, &mut anew);
            assert_eq!(out, anew, "{id}");
            with += between - before;
            without += REACHES.get() - between;
        }
        assert!(with * 5 < without, "{with} {without}");
    }

    #[test]
    fn a_block_s_lines_have_only_so_many_stretches_beside_shapes() {
        use crate::flow::{Clear, FloatBand, FloatContext, FloatDirection, FloatInsets, Size};
        // As many floats as `floats`, each `height` tall with a slope down it, and the stretches beside 20 pixel lines.
        let bands = |floats: usize, height: f32| -> Vec<FloatBand> {
            let mut context = FloatContext::default();
            context.set_width(1e6);
            for id in 0..floats {
                let slope = AreaShape::Outlines {
                    outlines: vec![vec![[0.0, 0.0], [10.0, 0.0], [0.0, height]]],
                    margin: 0.0,
                };
                context.place_floated_box(
                    id as u64,
                    Size { width: 10.0, height },
                    0.0,
                    FloatInsets::new(0.0, 0.0),
                    FloatDirection::Left,
                    Clear::None,
                    Some(std::sync::Arc::new(FloatArea::new(10.0, height, slope))),
                );
            }
            let mut out = Vec::new();
            context.bands(0.0, FloatInsets::new(0.0, 0.0), 20.0, None, &mut out);
            out
        };
        let height = |b: &FloatBand| (b.bottom - b.top).round();
        // A pixel each for one that isn't too tall, a line each for one that is, and more past that.
        let short = bands(1, 900.0);
        assert!(
            short.len() == 900 && short.iter().all(|b| height(b) == 1.0),
            "{}",
            short.len()
        );
        let tall = bands(1, 10_000.0);
        assert!(
            tall.len() == 500 && tall.iter().all(|b| height(b) == 20.0),
            "{}",
            tall.len()
        );
        for (floats, height) in [(1, 1e6), (1, 1e12), (30, 5000.0), (3000, 5000.0)] {
            let n = bands(floats, height).len();
            assert!((floats..=1024 + floats).contains(&n), "{floats} of {height}: {n}");
        }
    }
}
