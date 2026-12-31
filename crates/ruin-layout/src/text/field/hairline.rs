//! Finds letters with strokes too thin for a field's texels.

use glyphux_gpu::glyphux::{Segment, Shape, Vec2};
use ruin_css::sort::Sort as _;

/// How many lines a texel has, each way, that are looked along.
const LINES: f64 = 2.0;

/// How many lines in a row a stroke thinner than a texel is on before it's a hairline, four texels, and not the tip of
/// a corner (an A's apex).
const LONG: i32 = 8;

/// How many times the lines may cross a letter's edges: many times what a dense Chinese character's do. One with more is
/// taken to have none, so that a font can't make this slow.
const MOST_HITS: usize = 1 << 15;

/// Whether `shape`, whose contours don't overlap, has a stroke thinner than a texel, `em` of them to its unit: along
/// lines across it, both ways, where it goes in and comes out again.
pub(super) fn has(shape: &Shape, em: f64) -> bool {
    let mut edges = Vec::new();
    for edge in shape.contours.iter().flat_map(|c| &c.edges) {
        let (points, pieces): (&[Vec2], u32) = match &edge.segment {
            Segment::Linear(p) => (p, 1),
            Segment::Quadratic(p) => (p, 4),
            Segment::Cubic(p) => (p, 6),
        };
        let mut last = points[0];
        for i in 1..=pieces {
            let next = at(points, f64::from(i) / f64::from(pieces));
            edges.push([last.x * em, last.y * em, next.x * em, next.y * em]);
            last = next;
        }
    }
    thin(&edges) || {
        edges.iter_mut().for_each(|[ax, ay, bx, by]| {
            std::mem::swap(ax, ay);
            std::mem::swap(bx, by);
        });
        thin(&edges)
    }
}

/// The point `t` of the way along the curve of `points`.
fn at(points: &[Vec2], t: f64) -> Vec2 {
    let mut p = [Vec2::new(0.0, 0.0); 4];
    p[..points.len()].copy_from_slice(points);
    for n in (1..points.len()).rev() {
        for i in 0..n {
            p[i] = Vec2::new(p[i].x + (p[i + 1].x - p[i].x) * t, p[i].y + (p[i + 1].y - p[i].y) * t);
        }
    }
    p[0]
}

/// Where a line crosses an edge: the line, how far along it, and which way the edge goes there.
type Hit = (i32, f64, i32);

/// Adds where the lines cross `edges` to `hits`, or stops, with false, before there are more than [`MOST_HITS`].
fn cross(edges: &[[f64; 4]], hits: &mut Vec<Hit>) -> bool {
    for &[ax, ay, bx, by] in edges {
        let (low, high, way) = if ay < by { (ay, by, 1) } else { (by, ay, -1) };
        let (from, to) = ((low * LINES).ceil(), (high * LINES).ceil());
        // Counted first: one edge can be as tall as a font likes.
        let fits = to - from <= (MOST_HITS - hits.len()) as f64;
        if !fits {
            return false;
        }
        for line in from as i32..to as i32 {
            let t = (f64::from(line) / LINES - ay) / (by - ay);
            hits.push((line, ax + t * (bx - ax), way));
        }
    }
    true
}

/// Whether enough lines in a row, along x, cross less than a unit of the shape that `edges` go around.
fn thin(edges: &[[f64; 4]]) -> bool {
    let mut hits = Vec::new();
    if !cross(edges, &mut hits) {
        return false;
    }
    hits.order_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
    let (mut winding, mut from, mut last, mut row) = (0, 0.0, i32::MIN, 0);
    for (line, x, way) in hits {
        if winding == 0 {
            from = x;
        }
        winding += way;
        // Two edges that touch enclose nothing.
        if winding == 0 && line != last && (0.05..1.0).contains(&(x - from)) {
            row = if last.checked_add(1) == Some(line) { row + 1 } else { 1 };
            last = line;
            if row >= LONG {
                return true;
            }
        }
    }
    false
}

#[cfg(test)]
mod tests;
