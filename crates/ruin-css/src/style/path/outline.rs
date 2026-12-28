//! Path data as straight lines, for layout, which measures outlines rather than draws them.

use super::{PathNumbers, takes};

type Point = [f32; 2];

fn lerp(a: Point, b: Point, t: f32) -> Point {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
}

/// The most lines a curve becomes.
const MOST_STEPS: usize = 256;

/// About the most lines a path's curves become, all together: those of a path with very many are followed less closely.
const MOST_LINES: usize = 1 << 14;

/// The length of `a - 2b + c`.
fn bend(a: Point, b: Point, c: Point) -> f32 {
    (a[0] - 2.0 * b[0] + c[0]).hypot(a[1] - 2.0 * b[1] + c[1])
}

/// Outlines being collected: each subpath's points.
#[derive(Default)]
struct Outlines {
    /// How near lines are to their curves.
    tolerance: f32,
    /// The most lines each curve becomes.
    most: usize,
    done: Vec<Vec<Point>>,
    open: Vec<Point>,
}

impl Outlines {
    /// How many lines keep a curve whose second differences are at most `bend` long within the tolerance of it.
    fn steps(&self, bend: f32) -> usize {
        ((bend / (8.0 * self.tolerance)).sqrt().ceil() as usize).clamp(1, self.most)
    }

    fn at(&self) -> Point {
        self.open.last().copied().unwrap_or_default()
    }

    fn start(&mut self, p: Point) {
        let open = std::mem::replace(&mut self.open, vec![p]);
        if open.len() > 1 {
            self.done.push(open);
        }
    }

    fn cubic(&mut self, b: Point, c: Point, d: Point) {
        let a = self.at();
        let n = self.steps(6.0 * bend(a, b, c).max(bend(b, c, d)));
        self.open.extend((1..=n).map(|i| {
            let t = i as f32 / n as f32;
            let (ab, bc, cd) = (lerp(a, b, t), lerp(b, c, t), lerp(c, d, t));
            lerp(lerp(ab, bc, t), lerp(bc, cd, t), t)
        }));
    }

    fn quadratic(&mut self, b: Point, c: Point) {
        let a = self.at();
        let n = self.steps(2.0 * bend(a, b, c));
        self.open.extend((1..=n).map(|i| {
            let t = i as f32 / n as f32;
            lerp(lerp(a, b, t), lerp(b, c, t), t)
        }));
    }

    /// An arc as SVG has it (F.6.5): its radii grown when they don't reach, a line when one is 0.
    fn arc(&mut self, [rx, ry]: Point, rotation: f32, large: bool, clockwise: bool, to: Point) {
        let from = self.at();
        let (mut rx, mut ry) = (rx.abs(), ry.abs());
        if from == to {
            return;
        }
        if rx == 0.0 || ry == 0.0 {
            self.open.push(to);
            return;
        }
        let (sin, cos) = rotation.to_radians().sin_cos();
        let half = [(from[0] - to[0]) / 2.0, (from[1] - to[1]) / 2.0];
        let p = [cos * half[0] + sin * half[1], cos * half[1] - sin * half[0]];
        let short = (p[0] / rx).powi(2) + (p[1] / ry).powi(2);
        if short > 1.0 {
            rx *= short.sqrt();
            ry *= short.sqrt();
        }
        let across = (rx * p[1]).powi(2) + (ry * p[0]).powi(2);
        let k = (((rx * ry).powi(2) - across).max(0.0) / across).sqrt() * if large == clockwise { -1.0 } else { 1.0 };
        let c = [k * rx * p[1] / ry, -k * ry * p[0] / rx];
        let middle = [(from[0] + to[0]) / 2.0, (from[1] + to[1]) / 2.0];
        let center = [cos * c[0] - sin * c[1] + middle[0], sin * c[0] + cos * c[1] + middle[1]];
        let angle = |x: f32, y: f32| ((y - c[1]) / ry).atan2((x - c[0]) / rx);
        let first = angle(p[0], p[1]);
        let mut sweep = angle(-p[0], -p[1]) - first;
        let turn = std::f32::consts::TAU;
        if clockwise && sweep < 0.0 {
            sweep += turn;
        } else if !clockwise && sweep > 0.0 {
            sweep -= turn;
        }
        // The second derivative of an ellipse is as long as its radius, for each radian squared.
        let n = self.steps(rx.max(ry) * sweep * sweep);
        self.open.extend((1..n).map(|i| {
            let (s, c) = (first + sweep * i as f32 / n as f32).sin_cos();
            let (x, y) = (rx * c, ry * s);
            [center[0] + cos * x - sin * y, center[1] + sin * x + cos * y]
        }));
        self.open.push(to);
    }
}

impl PathNumbers {
    /// Its subpaths as lines within `tolerance` of its curves: each one's points, which close back to the first.
    pub fn outlines(&self, tolerance: f32) -> Vec<Vec<[f32; 2]>> {
        let mut out = Outlines {
            tolerance,
            most: (MOST_LINES / self.commands.len().max(1)).clamp(1, MOST_STEPS),
            ..Outlines::default()
        };
        let mut rest = self.numbers.as_slice();
        // The last curve's last control point, which a smooth one mirrors, and that curve's command.
        let (mut control, mut last) = ([0.0; 2], 0u8);
        for &c in &self.commands {
            let Some((v, after)) = rest.split_at_checked(takes(c)) else {
                break;
            };
            rest = after;
            let at = out.at();
            let point = |k: usize| [v[k], v[k + 1]];
            let mirrored = |of: &[u8]| {
                if of.contains(&last) {
                    [2.0 * at[0] - control[0], 2.0 * at[1] - control[1]]
                } else {
                    at
                }
            };
            match c {
                b'M' => out.start(point(0)),
                b'L' => out.open.push(point(0)),
                b'H' => out.open.push([v[0], at[1]]),
                b'V' => out.open.push([at[0], v[0]]),
                b'C' => {
                    control = point(2);
                    out.cubic(point(0), control, point(4));
                }
                b'S' => {
                    let first = mirrored(b"CS");
                    control = point(0);
                    out.cubic(first, control, point(2));
                }
                b'Q' => {
                    control = point(0);
                    out.quadratic(control, point(2));
                }
                b'T' => {
                    control = mirrored(b"QT");
                    out.quadratic(control, point(0));
                }
                b'A' => out.arc(point(0), v[2], v[3] >= 0.5, v[4] >= 0.5, point(5)),
                _ => {
                    let first = out.open.first().copied().unwrap_or_default();
                    out.start(first);
                }
            }
            last = c;
        }
        out.start([0.0; 2]);
        out.done
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn outlines_follow_their_curves() {
        let of = |d: &str| PathNumbers::parse(d).unwrap().outlines(0.05);
        assert_eq!(
            of("M0 0H10V10Z L5 5"),
            [
                vec![[0.0, 0.0], [10.0, 0.0], [10.0, 10.0]],
                vec![[0.0, 0.0], [5.0, 5.0]]
            ]
        );
        // Both halves of a circle, whichever way they're drawn, stay on it.
        for d in [
            "M0 50A50 50 0 0 1 100 50A50 50 0 0 1 0 50Z",
            "M0 50A9 9 0 1 0 100 50A9 9 0 1 0 0 50Z",
        ] {
            let points = &of(d)[0];
            assert!(points.len() > 20, "{} points", points.len());
            for w in points.windows(2) {
                let middle = lerp(w[0], w[1], 0.5);
                let r = (middle[0] - 50.0).hypot(middle[1] - 50.0);
                assert!((49.94..50.01).contains(&r), "{r}");
            }
            assert!(points.iter().any(|p| p[1] < 1.0) && points.iter().any(|p| p[1] > 99.0));
        }
        // Very many curves are fewer lines each.
        let many = of(&format!("M0 0{}", "A9 9 0 0 1 900 0A9 9 0 0 1 0 0".repeat(10_000)));
        assert!(many.iter().map(Vec::len).sum::<usize>() <= 2 * MOST_LINES);
        // A smooth curve mirrors the last one's control point: this is a symmetric wave.
        for d in ["M0 0C10 20 20 20 30 0S50 -20 60 0", "M0 0Q15 20 30 0T60 0"] {
            let points = &of(d)[0];
            let (low, high) = points
                .iter()
                .fold((0.0f32, 0.0f32), |(l, h), p| (l.min(p[1]), h.max(p[1])));
            assert!(high > 9.0 && (low + high).abs() < 0.1, "{low} {high}");
        }
    }
}
