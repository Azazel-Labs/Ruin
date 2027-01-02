//! How many things are on each square of the ground.

use super::super::math::{along, sub};
use super::super::{Draw3d, Stroke, Vec3};
use super::{ColorScale, EDGE};

/// A tower on each square of the ground, as high as how much there is on it ([`Draw3d::towers`]): where players go, where frames
/// are slow, what a level's parts cost.
///
/// ```
/// # extern crate ruin_paint as ruin;
/// # use ruin::paint::view3d::{Camera, View3d};
/// use ruin::paint::view3d::show::Towers;
///
/// # let visits: Vec<[f32; 3]> = (0..400).map(|i| i as f32).map(|i| [6.0 * i.sin(), 0.0, 4.0 * (i * 1.7).cos()]).collect();
/// // How many visits there were to each square meter or so, up to 3 units high.
/// let towers = Towers::count(&visits, [[-6.0, 0.0, -4.0], [6.0, 3.0, 4.0]], [12, 8]);
/// let scale = towers.scale();
/// # let mut view = View3d::new(Camera::orbit([0.0; 3], 30.0, 40.0, 18.0));
/// view.record(|d| {
///     d.towers(&towers, &scale);
///     if let Some((square, most)) = towers.most() {
///         d.label(towers.top(square), &format!("{most} visits"), 13.0);
///     }
/// });
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct Towers {
    /// The box they stand in, its least corner and its greatest: what's most reaches its top.
    pub bounds: [Vec3; 2],
    /// How many squares there are along x and along z.
    squares: [usize; 2],
    /// How much is on each, row by row along x.
    amounts: Vec<f32>,
}

/// The most squares along a side.
const MOST: usize = 512;

/// How much of its square a tower stands on.
const WIDE: f32 = 0.86;

impl Towers {
    /// How many of `points` are over each of `squares` along x and z of the box `bounds`, whatever their height. Those outside it
    /// aren't counted.
    pub fn count(points: &[Vec3], bounds: [Vec3; 2], squares: [usize; 2]) -> Towers {
        let mut towers = Towers::new(bounds, squares, &[]);
        for p in points {
            if let Some([i, j]) = towers.square(*p) {
                towers.amounts[j * towers.squares[0] + i] += 1.0;
            }
        }
        towers
    }

    /// Towers for `amounts`, `squares[0]` of them along x in each row, row after row along z. Those that are missing are 0.
    pub fn new(bounds: [Vec3; 2], squares: [usize; 2], amounts: &[f32]) -> Towers {
        let squares = squares.map(|n| n.clamp(1, MOST));
        let mut amounts = amounts.to_vec();
        amounts.resize(squares[0] * squares[1], 0.0);
        Towers {
            bounds,
            squares,
            amounts,
        }
    }

    /// How much is on each square, row by row along x.
    pub fn amounts(&self) -> &[f32] {
        &self.amounts
    }

    /// How much is on the square `i` along x and `j` along z; 0 for one that isn't there.
    pub fn amount(&self, [i, j]: [usize; 2]) -> f32 {
        let there = i < self.squares[0] && j < self.squares[1];
        if there {
            self.amounts[j * self.squares[0] + i]
        } else {
            0.0
        }
    }

    /// The square with the most, and how much that is: `None` when there's nothing on any.
    pub fn most(&self) -> Option<([usize; 2], f32)> {
        let some = self
            .amounts
            .iter()
            .enumerate()
            .filter(|(_, v)| **v > 0.0 && v.is_finite());
        let (at, most) = some.max_by(|a, b| a.1.total_cmp(b.1))?;
        Some(([at % self.squares[0], at / self.squares[0]], *most))
    }

    /// Colors for them, from none to the most.
    pub fn scale(&self) -> ColorScale {
        ColorScale::lines([0.0, self.most().map_or(1.0, |(_, most)| most)])
    }

    /// The square under `place`.
    pub fn square(&self, place: Vec3) -> Option<[usize; 2]> {
        let [lo, hi] = self.bounds;
        let on = |k: usize, n: usize| {
            let t = (place[k] - lo[k]) / (hi[k] - lo[k]);
            (0.0..1.0).contains(&t).then(|| ((t * n as f32) as usize).min(n - 1))
        };
        Some([on(0, self.squares[0])?, on(2, self.squares[1])?])
    }

    /// The middle of the top of the tower on a square.
    pub fn top(&self, square: [usize; 2]) -> Vec3 {
        self.top_of(square, self.highest())
    }

    /// How much reaches the box's top.
    fn highest(&self) -> f32 {
        self.most().map_or(1.0, |(_, most)| most)
    }

    fn top_of(&self, square: [usize; 2], most: f32) -> Vec3 {
        let [lo, hi] = self.bounds;
        let on = |k: usize, i: usize, n: usize| lo[k] + (hi[k] - lo[k]) * (i as f32 + 0.5) / n as f32;
        let share = (self.amount(square) / most).max(0.0);
        [
            on(0, square[0], self.squares[0]),
            lo[1] + (hi[1] - lo[1]) * if share.is_finite() { share } else { 0.0 },
            on(2, square[1], self.squares[1]),
        ]
    }

    /// The tower on a square, its least corner and its greatest: `None` for one with nothing on it. `most` is [`Self::highest`].
    fn tower(&self, square: [usize; 2], most: f32) -> Option<[Vec3; 2]> {
        let foot = self.bounds[0][1];
        let top = self.top_of(square, most);
        let half =
            [0, 2].map(|k| (self.bounds[1][k] - self.bounds[0][k]).abs() / self.squares[k / 2] as f32 * WIDE / 2.0);
        let fine = half[0] > 0.0 && half[1] > 0.0 && top.iter().chain([&foot]).all(|v| v.is_finite());
        (fine && top[1] != foot).then(|| {
            let (a, b) = (foot.min(top[1]), foot.max(top[1]));
            [
                [top[0] - half[0], a, top[2] - half[1]],
                [top[0] + half[0], b, top[2] + half[1]],
            ]
        })
    }

    fn each(&self) -> impl Iterator<Item = [usize; 2]> + use<> {
        let [nx, nz] = self.squares;
        (0..nx * nz).map(move |i| [i % nx, i / nx])
    }

    /// The square whose tower the ray from `from` the way `way` meets first: the one under the pointer, with
    /// [`View3d::ray`](super::super::View3d::ray).
    pub fn hit(&self, [from, way]: [Vec3; 2]) -> Option<[usize; 2]> {
        let most = self.highest();
        let far = |square: [usize; 2]| {
            let [lo, hi] = self.tower(square, most)?;
            let (mut enter, mut leave) = (0.0f32, f32::INFINITY);
            for k in 0..3 {
                if way[k] == 0.0 {
                    if from[k] < lo[k] || from[k] > hi[k] {
                        return None;
                    }
                    continue;
                }
                let (a, b) = ((lo[k] - from[k]) / way[k], (hi[k] - from[k]) / way[k]);
                enter = enter.max(a.min(b));
                leave = leave.min(a.max(b));
            }
            (enter <= leave).then_some((square, enter))
        };
        let near = self.each().filter_map(far).min_by(|a, b| a.1.total_cmp(&b.1));
        near.map(|(square, _)| square)
    }
}

impl Draw3d<'_> {
    /// `towers` in the colors `scale` has for how much there is on each ([`Towers::scale`]), with thin dark edges.
    pub fn towers(&mut self, towers: &Towers, scale: &ColorScale) -> &mut Self {
        let most = towers.highest();
        self.apart(|d| {
            d.stroke(Stroke::px(0.8).color(EDGE.with_alpha(0.5)).hidden(0.0));
            for square in towers.each() {
                if let Some([lo, hi]) = towers.tower(square, most) {
                    d.fill(scale.color(towers.amount(square)));
                    d.block(along(lo, sub(hi, lo), 0.5), sub(hi, lo));
                }
            }
        })
    }
}
