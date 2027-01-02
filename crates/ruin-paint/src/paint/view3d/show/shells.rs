//! Where most of a cloud of points is, and any surface where an amount in a space is as much.

use ruin_css::sort::Sort as _;
use std::sync::Arc;

use super::super::math::{add, scale, sub};
use super::super::{Draw3d, Mesh, Vec3};
use super::ColorScale;

/// The most cells along an axis of a [`Mesh::shell`].
const MOST: usize = 256;

/// Amounts at the corners of a box's cells.
struct Volume {
    lo: Vec3,
    cell: Vec3,
    cells: [usize; 3],
    amounts: Vec<f32>,
}

impl Volume {
    /// How far apart its amounts are in the list, along each axis.
    fn strides(&self) -> [usize; 3] {
        let [nx, ny, _] = self.cells;
        [1, nx + 1, (nx + 1) * (ny + 1)]
    }

    fn count([x, y, z]: [usize; 3]) -> usize {
        (x + 1) * (y + 1) * (z + 1)
    }

    fn place(&self, at: [usize; 3]) -> usize {
        let s = self.strides();
        at[0] * s[0] + at[1] * s[1] + at[2] * s[2]
    }

    fn corner(&self, at: [usize; 3]) -> Vec3 {
        [0, 1, 2].map(|k| self.lo[k] + self.cell[k] * at[k] as f32)
    }

    /// The cell that holds `p`, held to its box, and how far across it that is.
    fn within(&self, p: Vec3) -> ([usize; 3], Vec3) {
        let on = [0, 1, 2].map(|k| ((p[k] - self.lo[k]) / self.cell[k]).clamp(0.0, self.cells[k] as f32));
        let at = [0, 1, 2].map(|k| (on[k] as usize).min(self.cells[k] - 1));
        (at, [0, 1, 2].map(|k| on[k] - at[k] as f32))
    }

    /// Its eight corners round a point, and how much of it each is.
    fn round(&self, p: Vec3) -> [(usize, f32); 8] {
        let (at, t) = self.within(p);
        [0, 1, 2, 3, 4, 5, 6, 7].map(|i| {
            let far = [i & 1, i >> 1 & 1, i >> 2 & 1];
            let share = |k: usize| if far[k] == 1 { t[k] } else { 1.0 - t[k] };
            let corner = [0, 1, 2].map(|k| at[k] + far[k]);
            (self.place(corner), share(0) * share(1) * share(2))
        })
    }

    fn amount(&self, p: Vec3) -> f32 {
        self.round(p).iter().map(|&(i, w)| self.amounts[i] * w).sum()
    }

    /// The way it grows most at `p`.
    fn slope(&self, p: Vec3) -> Vec3 {
        [0, 1, 2].map(|k| {
            let mut off = [0.0; 3];
            off[k] = self.cell[k];
            (self.amount(add(p, off)) - self.amount(sub(p, off))) / self.cell[k]
        })
    }

    /// Each amount spread out along each axis as a bell `reach` wide.
    fn blur(&mut self, reach: f32) {
        let strides = self.strides();
        for k in 0..3 {
            let out = (reach * 3.0 / self.cell[k]).ceil().max(1.0) as usize;
            let bell = |i: usize| (-0.5 * (i as f32 * self.cell[k] / reach).powi(2)).exp();
            let sum: f32 = bell(0) + 2.0 * (1..=out).map(bell).sum::<f32>();
            let bell: Vec<f32> = (0..=out).map(|i| bell(i) / sum).collect();
            let (n, stride) = (self.cells[k] + 1, strides[k]);
            let mut line = vec![0.0; n];
            for start in (0..self.amounts.len()).filter(|i| i / stride % n == 0) {
                for (i, v) in line.iter_mut().enumerate() {
                    *v = self.amounts[start + i * stride];
                }
                for i in 0..n {
                    let near = (i.saturating_sub(out)..=(i + out).min(n - 1)).map(|j| line[j] * bell[i.abs_diff(j)]);
                    self.amounts[start + i * stride] = near.sum();
                }
            }
        }
    }

    /// The surface where its amounts are `level`, a point in each cell it passes through.
    fn surface(&self, level: f32) -> Mesh {
        const NONE: u32 = u32::MAX;
        let strides = self.strides();
        let over = |i: usize| self.amounts[i] > level;
        // How far along the side from one corner to another the level is.
        let cut = |i: usize, j: usize| {
            let t = (level - self.amounts[i]) / (self.amounts[j] - self.amounts[i]);
            if t.is_finite() { t.clamp(0.0, 1.0) } else { 0.5 }
        };
        let [nx, ny, nz] = self.cells;
        let mut points: Vec<Vec3> = Vec::new();
        let mut on = vec![NONE; self.amounts.len()];
        for at in (0..nx * ny * nz).map(|i| [i % nx, i / nx % ny, i / nx / ny]) {
            let first = self.place(at);
            let corner = |c: usize| first + (0..3).map(|k| (c >> k & 1) * strides[k]).sum::<usize>();
            let (mut sum, mut many) = ([0.0; 3], 0.0);
            for c in 0..8 {
                for k in (0..3).filter(|k| c >> k & 1 == 0) {
                    let (i, j) = (corner(c), corner(c | 1 << k));
                    if over(i) != over(j) {
                        let mut p = [0, 1, 2].map(|k| (c >> k & 1) as f32);
                        p[k] = cut(i, j);
                        sum = add(sum, p);
                        many += 1.0;
                    }
                }
            }
            if many > 0.0 {
                on[first] = points.len() as u32;
                let [x, y, z] = scale(sum, 1.0 / many);
                points.push(add(
                    self.corner(at),
                    [x * self.cell[0], y * self.cell[1], z * self.cell[2]],
                ));
            }
        }
        // Four cells meet along each side the level crosses.
        let mut triangles = Vec::new();
        for k in 0..3 {
            let (a, b) = (strides[(k + 1) % 3], strides[(k + 2) % 3]);
            for i in 0..self.amounts.len() {
                let at = [0, 1, 2].map(|k| i / strides[k] % (self.cells[k] + 1));
                let inside = |k: usize| at[k] > 0 && at[k] < self.cells[k];
                if at[k] == self.cells[k]
                    || !inside((k + 1) % 3)
                    || !inside((k + 2) % 3)
                    || over(i) == over(i + strides[k])
                {
                    continue;
                }
                let [p, q, r, s] = [i - a - b, i - b, i, i - a].map(|c| on[c]);
                triangles.extend([[p, q, r], [p, r, s]]);
            }
        }
        let normals = points.iter().map(|p| scale(self.slope(*p), -1.0)).collect();
        Mesh::new(points, triangles).normals(normals)
    }
}

impl Mesh {
    /// The surface in the box from `bounds`' least corner to its greatest where `amount` is `level`, with normals: a cloud's
    /// edge, a magnet's field, the reach of a sound. The box is cut into `cells` along each axis, up to 256, and `amount`
    /// asked at each of their corners; what's thinner than a cell is lost. Where it passes out of the box it's open.
    ///
    /// ```
    /// # extern crate ruin_paint as ruin;
    /// use ruin::paint::view3d::{Mesh, math::length};
    ///
    /// let ball = Mesh::shell([[-2.0; 3], [2.0; 3]], [24; 3], 1.5, |p| 3.0 - length(p));
    /// assert!(ball.points().iter().all(|p| (length(*p) - 1.5).abs() < 0.02));
    /// ```
    pub fn shell([lo, hi]: [Vec3; 2], cells: [usize; 3], level: f32, amount: impl Fn(Vec3) -> f32) -> Mesh {
        let cells = cells.map(|n| n.clamp(1, MOST));
        let cell = [0, 1, 2].map(|k| (hi[k] - lo[k]) / cells[k] as f32);
        if !lo.iter().all(|v| v.is_finite()) || !cell.iter().all(|c| c.is_finite() && *c != 0.0) {
            return Mesh::default();
        }
        let mut volume = Volume {
            lo,
            cell,
            cells,
            amounts: Vec::new(),
        };
        let [nx, ny, _] = cells;
        volume.amounts = (0..Volume::count(cells))
            .map(|i| amount(volume.corner([i % (nx + 1), i / (nx + 1) % (ny + 1), i / (nx + 1) / (ny + 1)])))
            .collect();
        volume.surface(level)
    }
}

/// One of a cloud's [`Shells`].
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Shell {
    /// How much of the cloud is in it, from 0 to 1.
    pub share: f32,
    /// How many points there are in a cubic unit of the scene, on it.
    pub density: f32,
    pub mesh: Arc<Mesh>,
}

/// Where most of a cloud of points is, as shells one in another ([`Draw3d::shells`]): where shots land, players die, loot
/// drops. Work them out once, or when the points change, and draw them each frame.
///
/// ```
/// # extern crate ruin_paint as ruin;
/// # use ruin::paint::view3d::{Camera, View3d};
/// use ruin::paint::view3d::show::{ColorScale, Shells};
///
/// # let hits: Vec<[f32; 3]> = (0..400).map(|i| i as f32).map(|i| [i.sin(), (i * 1.7).cos(), (i * 0.7).sin()]).collect();
/// // Half of the hits are in the first, and 95 in 100 of them in the last.
/// let shells = Shells::new(&hits, &[0.5, 0.8, 0.95]);
/// let scale = ColorScale::lines(shells.between());
/// # let mut view = View3d::new(Camera::orbit([0.0; 3], 30.0, 40.0, 8.0));
/// view.record(|d| {
///     d.shells(&shells, &scale);
/// });
/// # assert_eq!(view.shapes().len(), 3);
/// ```
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Shells {
    shells: Vec<Shell>,
    reach: f32,
}

/// The most cells along a cloud's longest side.
const FINE: f32 = 72.0;

impl Shells {
    /// The shells of `points` that hold each of `shares` of them, from 0 to 1. How smooth they are goes by how many points
    /// there are and how far apart (Silverman's rule).
    pub fn new(points: &[Vec3], shares: &[f32]) -> Shells {
        Shells::with_reach(points, shares, f32::NAN)
    }

    /// [`Shells::new`], as smooth as if each point were a ball of about `reach` scene units: less follows the points closer,
    /// down to a shell for each, and more runs them together.
    pub fn with_reach(points: &[Vec3], shares: &[f32], reach: f32) -> Shells {
        let points: Vec<Vec3> = (points.iter().copied())
            .filter(|p| p.iter().all(|v| v.is_finite()))
            .collect();
        let Some(first) = points.first() else {
            return Shells::default();
        };
        let many = points.len() as f32;
        let (mut lo, mut hi) = (*first, *first);
        for p in &points {
            lo = [0, 1, 2].map(|k| lo[k].min(p[k]));
            hi = [0, 1, 2].map(|k| hi[k].max(p[k]));
        }
        let reach = if reach > 0.0 && reach.is_finite() {
            reach
        } else {
            let off = [0, 1, 2].map(|k| {
                let mean = points.iter().map(|p| p[k]).sum::<f32>() / many;
                (points.iter().map(|p| (p[k] - mean).powi(2)).sum::<f32>() / many).sqrt()
            });
            // A flat cloud is spread a little that way too.
            let most = off[0].max(off[1]).max(off[2]);
            let each = off.map(|o| o.max(most * 0.1));
            let typical = (each[0] * each[1] * each[2]).cbrt();
            let rule = typical * (4.0 / (5.0 * many)).powf(1.0 / 7.0);
            if rule > 0.0 { rule } else { 1.0 }
        };
        let pad = [reach * 3.2; 3];
        let (lo, hi) = (sub(lo, pad), add(hi, pad));
        let wide = sub(hi, lo);
        let cell = (reach * 0.5).max(wide[0].max(wide[1]).max(wide[2]) / FINE);
        let cells = wide.map(|w| (w / cell).ceil().max(1.0) as usize);
        let mut volume = Volume {
            lo,
            cell: [cell; 3],
            cells,
            amounts: vec![0.0; Volume::count(cells)],
        };
        let each = 1.0 / cell.powi(3);
        for p in &points {
            for (i, w) in volume.round(*p) {
                volume.amounts[i] += w * each;
            }
        }
        volume.blur(reach);
        // The density that so many of the points have at least.
        let mut found: Vec<f32> = points.iter().map(|p| volume.amount(*p)).collect();
        found.order_by(f32::total_cmp);
        let mut shares: Vec<f32> = shares
            .iter()
            .copied()
            .filter(|s| *s > 0.0)
            .map(|s| s.min(1.0))
            .collect();
        shares.order_by(f32::total_cmp);
        let shell = |share: f32| {
            let last = (share * many).ceil() as usize;
            // A hair less than the last one's, which is then in it.
            let density = found[found.len() - last.clamp(1, found.len())] * 0.999;
            Shell {
                share,
                density,
                mesh: Arc::new(volume.surface(density)),
            }
        };
        Shells {
            shells: shares.into_iter().map(shell).collect(),
            reach,
        }
    }

    /// The shells, the innermost first.
    pub fn shells(&self) -> &[Shell] {
        &self.shells
    }

    /// How far each point reaches: what [`Shells::new`] settled on, or was given.
    pub fn reach(&self) -> f32 {
        self.reach
    }

    /// The densities of the outermost and the innermost, for a [`ColorScale`] of them.
    pub fn between(&self) -> [f32; 2] {
        let ends = self.shells.last().zip(self.shells.first());
        ends.map_or([0.0, 1.0], |(a, b)| [a.density, b.density])
    }
}

impl Draw3d<'_> {
    /// `shells` in the colors `scale` has for their densities, the innermost nearly solid and each round it easier to see
    /// through.
    pub fn shells(&mut self, shells: &Shells, scale: &ColorScale) -> &mut Self {
        let last = shells.shells.len().saturating_sub(1) as f32;
        self.apart(|d| {
            for (i, shell) in shells.shells.iter().enumerate() {
                let share = if last > 0.0 { i as f32 / last } else { 0.5 };
                let color = scale.color(shell.density);
                let alpha = 0.9 * (0.24f32 / 0.9).powf(share);
                d.no_stroke().fill(color.with_alpha(color.a * alpha));
                d.mesh(&shell.mesh);
            }
        })
    }
}
