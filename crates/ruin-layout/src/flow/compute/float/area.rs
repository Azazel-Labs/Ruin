//! The part of a float's margin box that lines keep clear of, where CSS's `shape-outside` makes it another than the
//! whole box.
//!
//! Lines ask how far across it reaches between two heights ([`FloatArea::reach`]), which each kind of shape answers
//! exactly, its margin included, so that a line is as narrow as the shape beside it and no narrower.

/// A point, or a pair of radii: across, then down
type Pair = [f32; 2];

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
    /// Rows a pixel tall, down from `top`, each with the left and right ends of what's in it
    Rows {
        /// Where the first row starts
        top: f32,
        /// The rows
        rows: Vec<Option<Pair>>,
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

    /// `rows` with everything within `margin` of them
    pub fn rows(top: f32, rows: Vec<Option<Pair>>, margin: f32) -> AreaShape {
        if margin <= 0.0 {
            return AreaShape::Rows { top, rows };
        }
        let past = margin.ceil() as usize;
        // How far across the margin reaches in a row that many rows away
        let across: Vec<f32> = (0..=past)
            .map(|d| (margin * margin - (d * d) as f32).max(0.0).sqrt())
            .collect();
        let grown = (0..rows.len() + 2 * past).map(|i| {
            let near = i.saturating_sub(2 * past)..(i + 1).min(rows.len());
            near.filter_map(|k| {
                let away = across[(k + past).abs_diff(i)];
                rows[k]
                    .filter(|_| away > 0.0)
                    .map(|[left, right]| [left - away, right + away])
            })
            .reduce(join)
        });
        AreaShape::Rows {
            top: top - past as f32,
            rows: grown.collect(),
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

impl FloatArea {
    /// `shape` in a margin box `width` by `height`, which cuts it
    pub fn new(width: f32, height: f32, shape: AreaShape) -> FloatArea {
        FloatArea { width, height, shape }
    }

    /// How far across the shape reaches between `top` and `bottom` down the margin box, from its left edge: `None`
    /// where the shape isn't
    pub fn reach(&self, top: f32, bottom: f32) -> Option<(f32, f32)> {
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
            AreaShape::Rows { top: first, rows } => {
                let from = (top - first).floor().max(0.0) as usize;
                let to = ((bottom - first).ceil().max(0.0) as usize).min(rows.len());
                rows.get(from..to)?.iter().flatten().copied().reduce(join)?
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
        let area = |margin| FloatArea::new(100.0, 100.0, AreaShape::rows(20.0, rows.clone(), margin));
        assert_eq!(area(0.0).reach(20.0, 25.0), None);
        close(area(0.0).reach(24.5, 25.5), (4.0, 6.0));
        close(area(3.0).reach(25.0, 26.0), (1.0, 9.0));
        close(area(3.0).reach(22.0, 23.5), (4.0 - 5f32.sqrt(), 6.0 + 5f32.sqrt()));
        assert_eq!(area(3.0).reach(20.0, 22.0), None);
        assert_eq!(area(3.0).reach(29.0, 40.0), None);
    }
}
