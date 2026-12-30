//! Stars and polygons (`sr`): their points, rounded or sharp, and the part point of a count that isn't whole.

use super::*;

/// How far a rounded star point's tangents reach, over its radius and roundness and per point.
const STAR_ROUND: f32 = 0.47829 / 0.28;
/// The same for a polygon's corners, over its radius, roundness and the angle between corners.
const POLYGON_ROUND: f32 = 0.25;

/// Most points a star or polygon draws.
const MAX_POINTS: f32 = 1000.0;

/// A star's or polygon's outline about its center, before its turn: vertex `k` and its in and out tangents.
pub(crate) struct Star {
    star: bool,
    /// Points, as given (a star's last may be part of one).
    n: f32,
    /// Outer and inner radius, and their roundness (0 to 1).
    radius: (f32, f32),
    round: (f32, f32),
    /// The part point: how much of one there is, 0 when the count is whole, and how far out it reaches.
    part: f32,
    part_radius: f32,
    /// How many vertices it has.
    pub(crate) count: usize,
}

impl Star {
    pub(crate) fn new(star: bool, n: f32, radius: (f32, f32), round: (f32, f32)) -> Star {
        let n = if n.is_finite() { n.min(MAX_POINTS) } else { 0.0 };
        if star {
            let part = if n >= 1.0 { n - n.floor() } else { 0.0 };
            Star {
                star,
                n,
                radius,
                round,
                part,
                part_radius: radius.1 + part * (radius.0 - radius.1),
                count: if n >= 1.0 { 2 * n.ceil() as usize } else { 0 },
            }
        } else {
            let n = n.floor();
            Star {
                star,
                n,
                radius,
                round,
                part: 0.0,
                part_radius: 0.0,
                count: if n >= 1.0 { n as usize } else { 0 },
            }
        }
    }

    /// Vertex `k`'s position (from the top, clockwise) and radius.
    fn point(&self, k: usize) -> (Point, f32) {
        let top = -std::f32::consts::FRAC_PI_2;
        let (angle, r) = if !self.star {
            (top + std::f32::consts::TAU / self.n * k as f32, self.radius.0)
        } else if k == 0 && self.part > 0.0 {
            // The part point first, turned back by the part that's missing.
            (
                top + std::f32::consts::PI / self.n * (1.0 - self.part),
                self.part_radius,
            )
        } else {
            let r = if k % 2 == 1 { self.radius.1 } else { self.radius.0 };
            (top + std::f32::consts::PI / self.n * k as f32, r)
        };
        let (s, c) = angle.sin_cos();
        ([r * c, r * s], r)
    }

    /// The tangent a rounded point at `p` leaves along (going clockwise), `reach` long.
    fn tangent(p: Point, reach: f32) -> Point {
        let a = p[1].atan2(p[0]) - std::f32::consts::FRAC_PI_2;
        let (s, c) = a.sin_cos();
        [reach * c, reach * s]
    }

    /// The tangents of segment `s` (from vertex `s` to the next), as control points from each end.
    fn controls(&self, s: usize) -> (Point, Point) {
        let ((p, _), (q, _)) = (self.point(s), self.point((s + 1) % self.count));
        if !self.star {
            let reach = std::f32::consts::TAU / self.n * self.radius.0 * self.round.0 * POLYGON_ROUND;
            let (a, b) = (Star::tangent(p, reach), Star::tangent(q, reach));
            return ([-a[0], -a[1]], b);
        }
        // Segments alternate outer to inner and inner to outer.
        let (outer, inner) = (self.radius.0 * self.round.0, self.radius.1 * self.round.1);
        let (from, to) = if s % 2 == 1 { (inner, outer) } else { (outer, inner) };
        let mut k = STAR_ROUND / self.n;
        if self.part > 0.0 && (s == 0 || s == self.count - 1) {
            k *= self.part;
        }
        let (a, b) = (Star::tangent(p, from * k), Star::tangent(q, to * k));
        ([-a[0], -a[1]], b)
    }

    /// Vertex `k` and its in and out tangents.
    pub(crate) fn vertex(&self, k: usize) -> (Point, Point, Point) {
        let rounded = self.round.0 != 0.0 || (self.star && self.round.1 != 0.0);
        if !rounded {
            return (self.point(k).0, [0.0; 2], [0.0; 2]);
        }
        let (_, i) = self.controls((k + self.count - 1) % self.count);
        let (o, _) = self.controls(k);
        (self.point(k).0, i, o)
    }
}
