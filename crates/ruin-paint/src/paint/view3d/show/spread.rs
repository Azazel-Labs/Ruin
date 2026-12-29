//! How far a cloud of points spreads, and which way.

use ruin_css::sort::Sort as _;

use super::super::math::{add, along, cross, dot, length, scale, sub, unit};
use super::super::{Draw3d, Px, Vec3};
use super::{faint, thin};

/// The middle of a cloud of points and how far it spreads each way ([`Draw3d::spread`]): a gun's spread, a sensor's error, a
/// crowd.
///
/// ```
/// # extern crate ruin_paint as ruin;
/// # use ruin::paint::view3d::{Camera, View3d};
/// use ruin::paint::view3d::show::Spread;
///
/// # let hits: Vec<[f32; 3]> = (0..400).map(|i| i as f32).map(|i| [3.0 * i.sin(), (i * 1.7).cos(), (i * 0.7).sin()]).collect();
/// let spread = Spread::of(&hits).unwrap();
/// // The way it spreads most is the first.
/// assert!(spread.axes[0][0].abs() > 2.0);
/// # let mut view = View3d::new(Camera::orbit([0.0; 3], 30.0, 40.0, 8.0));
/// view.record(|d| {
///     d.spread(&spread, 0.95);
/// });
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spread {
    pub middle: Vec3,
    /// The ways it spreads, square to each other, the most first, each as long as one standard deviation.
    pub axes: [Vec3; 3],
}

impl Spread {
    /// The spread of `points`: `None` with fewer than two that are numbers.
    pub fn of(points: &[Vec3]) -> Option<Spread> {
        let fine = || points.iter().filter(|p| p.iter().all(|v| v.is_finite()));
        let many = fine().count();
        if many < 2 {
            return None;
        }
        let middle = scale(fine().fold([0.0; 3], |a, p| add(a, scale(*p, 1.0 / many as f32))), 1.0);
        let mut m = [[0.0f32; 3]; 3];
        for p in fine() {
            let off = sub(*p, middle);
            for (row, a) in m.iter_mut().zip(off) {
                for (v, b) in row.iter_mut().zip(off) {
                    *v += a * b / (many - 1) as f32;
                }
            }
        }
        // Turned until it's square to its axes (Jacobi's way): a few rounds of three do it.
        let mut ways = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        for (p, q) in [(0, 1), (0, 2), (1, 2)].into_iter().cycle().take(24) {
            if m[p][q] == 0.0 {
                continue;
            }
            let t = (m[q][q] - m[p][p]) / (2.0 * m[p][q]);
            let t = if t.is_finite() {
                t.signum() / (t.abs() + t.hypot(1.0))
            } else {
                0.0
            };
            let c = 1.0 / t.hypot(1.0);
            let s = t * c;
            for row in &mut m {
                (row[p], row[q]) = (c * row[p] - s * row[q], s * row[p] + c * row[q]);
            }
            let (a, b) = (m[p], m[q]);
            m[p] = [0, 1, 2].map(|k| c * a[k] - s * b[k]);
            m[q] = [0, 1, 2].map(|k| s * a[k] + c * b[k]);
            let (a, b) = (ways[p], ways[q]);
            ways[p] = sub(scale(a, c), scale(b, s));
            ways[q] = add(scale(a, s), scale(b, c));
        }
        let mut axes = [0, 1, 2].map(|k| scale(ways[k], m[k][k].max(0.0).sqrt()));
        axes.order_by(|a, b| length(*b).total_cmp(&length(*a)));
        // One it hardly spreads along is what's left of rounding.
        let most = length(axes[0]);
        let axes = axes.map(|a| if length(a) < most * 1e-3 { [0.0; 3] } else { a });
        Some(Spread { middle, axes })
    }

    /// How many standard deviations out from the middle `share` of the points are, from 0 to 1, when they fall off as a bell
    /// does: 2.8 for 95 in 100.
    pub fn out(&self, share: f32) -> f32 {
        let ways = self.axes.iter().filter(|a| length(**a) > 0.0).count() as i32;
        // The bell's weight at each distance out, summed until it's that much. Past 6 there's nothing.
        let (steps, most) = (3000, 6.0f64);
        let weight = |i: i32| {
            let r = (f64::from(i) + 0.5) * most / f64::from(steps);
            r.powi(ways - 1) * (-r * r / 2.0).exp()
        };
        let share = f64::from(if share.is_nan() { 0.0 } else { share.clamp(0.0, 1.0) });
        if ways == 0 || share == 0.0 {
            return 0.0;
        }
        let want = share * (0..steps).map(weight).sum::<f64>();
        let mut sum = 0.0;
        for i in 0..steps {
            let next = sum + weight(i);
            if next >= want {
                return ((f64::from(i) + (want - sum) / weight(i)) * most / f64::from(steps)) as f32;
            }
            sum = next;
        }
        most as f32
    }

    /// Whether `point` is among the nearest `share` of them: in the ball that [`Draw3d::spread`] draws.
    pub fn holds(&self, point: Vec3, share: f32) -> bool {
        let off = sub(point, self.middle);
        let most = self.out(share);
        let mut far = 0.0;
        let mut left = off;
        for axis in self.axes {
            let Some(way) = unit(axis) else { continue };
            let on = dot(off, way);
            far += (on / length(axis)).powi(2);
            left = along(left, way, -on);
        }
        far <= most * most && length(left) <= length(self.axes[0]) * 0.01
    }
}

/// How many points a ring round the ball has.
const ROUND: usize = 64;

impl Draw3d<'_> {
    /// The ball that `share` of a cloud is in, from 0 to 1, stretched and turned as the cloud is: see-through in the fill, with
    /// a ring round it each way and its axes dashed, in the stroke.
    pub fn spread(&mut self, spread: &Spread, share: f32) -> &mut Self {
        let out = spread.out(share);
        let [a, b, c] = spread.axes.map(|a| scale(a, out));
        let at = |x: f32, y: f32, z: f32| add(add(spread.middle, scale(a, x)), add(scale(b, y), scale(c, z)));
        if out == 0.0 || !at(1.0, 1.0, 1.0).iter().all(|v| v.is_finite()) {
            return self;
        }
        let line = self.line();
        self.apart(|d| {
            if let Some(fill) = d.fill
                && length(b) > 0.0
            {
                // A ball of its own, lit as one, as `sphere` has no stretch.
                let (across, down) = (32, 16);
                let mut mesh = super::super::Mesh::sheet([across, down], |u, v| {
                    let ((sx, cx), (sy, cy)) = (
                        (u * std::f32::consts::TAU).sin_cos(),
                        (v * std::f32::consts::PI).sin_cos(),
                    );
                    at(cx * sy, cy, sx * sy)
                });
                let normals = (mesh.points().iter())
                    .map(|p| {
                        // The slope of how far out it is, which a stretched ball's middle doesn't point along.
                        let off = sub(*p, spread.middle);
                        [a, b, c].iter().fold([0.0; 3], |n, axis| {
                            let l = dot(*axis, *axis);
                            if l > 0.0 {
                                along(n, *axis, dot(off, *axis) / (l * l))
                            } else {
                                n
                            }
                        })
                    })
                    .collect();
                mesh = mesh.normals(normals);
                d.no_stroke().fill(thin(fill, 0.2)).mesh(&std::sync::Arc::new(mesh));
            }
            d.no_fill().stroke(faint(line, 0.9));
            for (u, v) in [(a, b), (b, c), (a, c)] {
                if length(cross(u, v)) == 0.0 {
                    continue;
                }
                let ring: Vec<Vec3> = (0..ROUND)
                    .map(|i| {
                        let (s, c) = (i as f32 / ROUND as f32 * std::f32::consts::TAU).sin_cos();
                        add(spread.middle, add(scale(u, c), scale(v, s)))
                    })
                    .collect();
                d.outline(&ring);
            }
            d.stroke(faint(line, 0.7).dash(Px(4.0), Px(3.0)));
            for axis in [a, b, c] {
                if length(axis) > 0.0 {
                    d.segment(add(spread.middle, axis), sub(spread.middle, axis));
                }
            }
        })
    }
}
