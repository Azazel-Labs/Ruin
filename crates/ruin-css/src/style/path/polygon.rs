//! `polygon(round ...)`: a polygon with its corners rounded, as path data.

use super::PathNumbers;

type Point = [f32; 2];

/// Shorter radii, and sides, than this are none.
const NONE: f32 = 1.0e-3;

fn toward(a: Point, b: Point) -> (Point, f32) {
    let (x, y) = (b[0] - a[0], b[1] - a[1]);
    let l = x.hypot(y);
    ([x / l, y / l], l)
}

impl PathNumbers {
    /// The polygon through `points` with each corner an arc of radius `round` against both its sides, or of the longest
    /// radius that leaves half of each side to the corner at its other end.
    pub fn polygon(points: &[[f32; 2]], round: f32) -> PathNumbers {
        // A point on the one before it makes no corner.
        let mut corners: Vec<Point> = Vec::with_capacity(points.len());
        for &p in points {
            if corners.last().is_none_or(|&q| toward(q, p).1 > NONE) {
                corners.push(p);
            }
        }
        while corners.len() > 1 && toward(corners[corners.len() - 1], corners[0]).1 <= NONE {
            corners.pop();
        }
        let n = corners.len();
        let mut out = PathNumbers {
            commands: Vec::with_capacity(2 * n + 1),
            numbers: Vec::with_capacity(9 * n),
        };
        let to = |out: &mut PathNumbers, p: Point| {
            out.commands.push(if out.commands.is_empty() { b'M' } else { b'L' });
            out.numbers.extend(p);
        };
        for (k, &p) in corners.iter().enumerate() {
            if n < 3 {
                to(&mut out, p);
                continue;
            }
            let (back, before) = toward(p, corners[(k + n - 1) % n]);
            let (on, after) = toward(p, corners[(k + 1) % n]);
            let cos = back[0] * on[0] + back[1] * on[1];
            // The tangent of half the angle between its sides: 0 where they fold back, without end where they're in line.
            let tan = ((1.0 - cos).max(0.0) / (1.0 + cos).max(1.0e-9)).sqrt();
            let radius = round.min(tan * before.min(after) / 2.0);
            let along = radius / tan;
            if radius.is_nan() || radius <= NONE || along.is_nan() || along <= NONE {
                to(&mut out, p);
                continue;
            }
            to(&mut out, [p[0] + back[0] * along, p[1] + back[1] * along]);
            let clockwise = back[1] * on[0] - back[0] * on[1] > 0.0;
            out.commands.push(b'A');
            out.numbers
                .extend([radius, radius, 0.0, 0.0, f32::from(u8::from(clockwise))]);
            out.numbers.extend([p[0] + on[0] * along, p[1] + on[1] * along]);
        }
        if n > 0 {
            out.commands.push(b'Z');
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SQUARE: [[f32; 2]; 4] = [[0.0, 0.0], [100.0, 0.0], [100.0, 100.0], [0.0, 100.0]];

    #[test]
    fn a_squares_corners_are_arcs_as_long_as_there_is_room() {
        let text = |round: f32| {
            let p = PathNumbers::polygon(&SQUARE, round);
            PathNumbers::text(&p.commands, &p.numbers)
        };
        let same = PathNumbers::parse(
            "M0 20A20 20 0 0 1 20 0L80 0A20 20 0 0 1 100 20L100 80A20 20 0 0 1 80 100L20 100A20 20 0 0 1 0 80Z",
        );
        let near = |a: &PathNumbers, b: &PathNumbers| {
            assert_eq!(a.commands, b.commands);
            for (x, y) in a.numbers.iter().zip(&b.numbers) {
                assert!((x - y).abs() < 1.0e-3, "{a:?} {b:?}");
            }
        };
        near(&PathNumbers::polygon(&SQUARE, 20.0), &same.unwrap());
        // Past half a side, the circle that fits.
        near(
            &PathNumbers::polygon(&SQUARE, 9999.0),
            &PathNumbers::polygon(&SQUARE, 50.0),
        );
        // Turned the other way, its arcs turn too.
        let turned: Vec<_> = SQUARE.into_iter().rev().collect();
        let arcs = PathNumbers::polygon(&turned, 20.0);
        assert_eq!(arcs.numbers[6], 0.0, "{}", text(20.0));
    }

    #[test]
    fn points_that_make_no_corner_are_only_points() {
        let numbers = |points: &[[f32; 2]]| {
            let p = PathNumbers::polygon(points, 5.0);
            assert!(p.numbers.iter().all(|v| v.is_finite()), "{p:?}");
            String::from_utf8(p.commands).unwrap()
        };
        assert_eq!(numbers(&[]), "");
        assert_eq!(numbers(&[[3.0, 4.0]; 5]), "MZ");
        assert_eq!(numbers(&[[0.0, 0.0], [9.0, 0.0]]), "MLZ");
        // The second is on a side, the last folds back on itself.
        assert_eq!(
            numbers(&[[0.0, 0.0], [20.0, 0.0], [40.0, 0.0], [40.0, 40.0]]),
            "MALLALAZ"
        );
        assert_eq!(numbers(&[[0.0, 0.0], [40.0, 0.0], [20.0, 0.0]]), "MLLZ");
    }
}
