//! Outlines pushed out, for a bold a family has no face of.

use super::OutlineSegment;

/// How sharp a corner's point goes, in times the distance pushed.
const MITER: f32 = 4.0;

/// Pushes the edges of `outline` out by `by` em, holes in: its points move along the line that halves the corner
/// there, as FreeType's emboldening moves them.
pub(crate) fn push_out(outline: &mut [Vec<OutlineSegment>], by: f32) {
    // Which way round its outer contours go: the way most of its area does.
    let area: f32 = outline.iter().map(|c| area(c)).sum();
    let by = if area > 0.0 { by } else { -by };
    let mut points: Vec<[f32; 2]> = Vec::new();
    for contour in outline {
        points.clear();
        for s in contour.iter() {
            points.extend(match s {
                OutlineSegment::Line(p) => &p[..1],
                OutlineSegment::Quad(p) => &p[..2],
                OutlineSegment::Cubic(p) => &p[..3],
            });
        }
        let n = points.len();
        if n < 3 {
            continue;
        }
        // The direction from each point to the next that isn't in its place.
        let towards = |i: usize, step: usize| -> Option<[f32; 2]> {
            let p = points[i];
            (1..n).find_map(|k| {
                let q = points[(i + k * step) % n];
                let d = [q[0] - p[0], q[1] - p[1]];
                let len = d[0].hypot(d[1]);
                (len > 1e-6).then(|| [d[0] / len, d[1] / len])
            })
        };
        let moved: Vec<[f32; 2]> = (0..n)
            .map(|i| {
                let p = points[i];
                let (Some(back), Some(on)) = (towards(i, n - 1), towards(i, 1)) else {
                    return p;
                };
                // Out of an edge going that way, for contours counterclockwise with y up.
                let (a, b) = ([-back[1], back[0]], [on[1], -on[0]]);
                let sum = [a[0] + b[0], a[1] + b[1]];
                // The corner's point is along the sum of the two, further the sharper it is.
                let square = sum[0] * sum[0] + sum[1] * sum[1];
                let along = if square < 1e-6 {
                    return [p[0] + b[0] * by, p[1] + b[1] * by];
                } else {
                    (2.0 / square).min(MITER / square.sqrt())
                };
                [p[0] + sum[0] * along * by, p[1] + sum[1] * along * by]
            })
            .collect();
        let mut i = 0;
        for s in contour.iter_mut() {
            let p: &mut [[f32; 2]] = match s {
                OutlineSegment::Line(p) => p,
                OutlineSegment::Quad(p) => p,
                OutlineSegment::Cubic(p) => p,
            };
            let last = p.len() - 1;
            for (k, p) in p.iter_mut().enumerate() {
                *p = moved[(i + k) % n];
            }
            i += last;
        }
    }
}

/// Twice the area inside a contour's points, negative clockwise (y up).
fn area(contour: &[OutlineSegment]) -> f32 {
    contour
        .iter()
        .map(|s| {
            let p: &[[f32; 2]] = match s {
                OutlineSegment::Line(p) => p,
                OutlineSegment::Quad(p) => p,
                OutlineSegment::Cubic(p) => p,
            };
            p.windows(2).map(|w| w[0][0] * w[1][1] - w[1][0] * w[0][1]).sum::<f32>()
        })
        .sum()
}
