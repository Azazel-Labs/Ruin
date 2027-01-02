//! Amounts all over a surface and all through a space.

use std::collections::HashMap;
use std::sync::Arc;

use super::super::math::{self, add, along, cross, dot, mix, sub, unit};
use super::super::{Color, Draw3d, Mesh, Vec3};
use super::{ColorScale, LETTERS};

/// Where a ray meets a [`Mesh`] ([`Mesh::hit`]).
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct MeshHit {
    pub at: Vec3,
    /// How far from where the ray starts, in lengths of the way it goes.
    pub far: f32,
    /// The points of the triangle it's on, by their place in the mesh's list.
    pub corners: [u32; 3],
    /// How much of it is each corner's: they add up to 1.
    pub weights: [f32; 3],
}

impl MeshHit {
    /// What the mesh's points have in `values`, one each, blended where it was hit: the temperature under the pointer.
    pub fn value(&self, values: &[f32]) -> Option<f32> {
        let mut sum = 0.0;
        for (i, w) in self.corners.iter().zip(self.weights) {
            sum += values.get(*i as usize)? * w;
        }
        Some(sum)
    }
}

impl Mesh {
    /// A surface through `at(u, v)` for `u` and `v` from 0 to 1, `cells` squares each way, with normals: a hill, a sheet, a
    /// graph of two variables. [`Mesh::points`] has row by row of them, so what's at each is a `map` over it.
    ///
    /// ```
    /// # extern crate ruin_paint as ruin;
    /// use ruin::paint::view3d::{Mesh, show::ColorScale};
    ///
    /// let hill = Mesh::sheet([40, 40], |u, v| {
    ///     let (x, z) = (u * 8.0 - 4.0, v * 8.0 - 4.0);
    ///     [x, 2.0 * (-(x * x + z * z) / 6.0).exp(), z]
    /// });
    /// let height: Vec<f32> = hill.points().iter().map(|p| p[1]).collect();
    /// let scale = ColorScale::over(&height);
    /// let hill = hill.by_value(&height, &scale);
    /// // Lines on it where it's as high, for the same labels as the key's.
    /// let lines = hill.contours(&height, &scale.ticks(6));
    /// # assert!(!lines.is_empty());
    /// ```
    pub fn sheet(cells: [usize; 2], at: impl Fn(f32, f32) -> Vec3) -> Mesh {
        let [nu, nv] = cells.map(|n| n.clamp(1, 4096));
        let mut points = Vec::with_capacity((nu + 1) * (nv + 1));
        for j in 0..=nv {
            for i in 0..=nu {
                points.push(at(i as f32 / nu as f32, j as f32 / nv as f32));
            }
        }
        let place = |i: usize, j: usize| j * (nu + 1) + i;
        let mut normals = Vec::with_capacity(points.len());
        for j in 0..=nv {
            for i in 0..=nu {
                let across = sub(points[place((i + 1).min(nu), j)], points[place(i.saturating_sub(1), j)]);
                let down = sub(points[place(i, (j + 1).min(nv))], points[place(i, j.saturating_sub(1))]);
                normals.push(cross(down, across));
            }
        }
        let mut triangles = Vec::with_capacity(nu * nv * 2);
        for j in 0..nv {
            for i in 0..nu {
                let [a, b, c, d] = [(i, j), (i + 1, j), (i, j + 1), (i + 1, j + 1)].map(|(i, j)| place(i, j) as u32);
                triangles.extend([[a, c, b], [b, c, d]]);
            }
        }
        Mesh::new(points, triangles).normals(normals).matte()
    }

    /// Colors its points by `values`, one each, as `scale` has them: a heat map on any surface. A point past the end of the
    /// list, or whose value isn't a number, is gray.
    pub fn by_value(self, values: &[f32], scale: &ColorScale) -> Mesh {
        let color = |i: usize| scale.color(values.get(i).copied().unwrap_or(f32::NAN));
        let colors = (0..self.points().len()).map(color).collect();
        self.colors(colors)
    }

    /// The lines on it where `values`, one for each point, are each of `levels`: as many as it takes, each through points in
    /// turn, and one that closes ends where it starts.
    pub fn contours(&self, values: &[f32], levels: &[f32]) -> Vec<Vec<Vec3>> {
        let mut out = Vec::new();
        for &level in levels {
            // Where the level crosses each triangle, from one of its sides to another. A side is shared by the triangles
            // either side of it, so its two ends name where a line goes on.
            let mut joins: HashMap<[u32; 2], (Vec3, Vec<[u32; 2]>)> = HashMap::new();
            for t in self.triangles() {
                let mut cut = t.iter().zip(t.iter().cycle().skip(1)).filter_map(|(&i, &j)| {
                    let [i, j] = [i.min(j), i.max(j)];
                    let (a, b) = (*values.get(i as usize)?, *values.get(j as usize)?);
                    ((a < level) != (b < level) && a.is_finite() && b.is_finite()).then(|| {
                        let (p, q) = (self.points()[i as usize], self.points()[j as usize]);
                        ([i, j], mix(p, q, (level - a) / (b - a)))
                    })
                });
                if let (Some((s, p)), Some((e, q))) = (cut.next(), cut.next()) {
                    joins.entry(s).or_insert((p, Vec::new())).1.push(e);
                    joins.entry(e).or_insert((q, Vec::new())).1.push(s);
                }
            }
            // Lines with ends from their ends first, then those that close.
            let (mut ends, mut others) = (Vec::new(), Vec::new());
            for (&[i, j], (_, to)) in &joins {
                let list = if to.len() == 1 { &mut ends } else { &mut others };
                list.push((u64::from(i) << 32) | u64::from(j));
            }
            // As numbers they're quick to sort, and the sort is one that's in the library already.
            ends.sort_unstable();
            others.sort_unstable();
            for start in ends.into_iter().chain(others) {
                let start = [(start >> 32) as u32, start as u32];
                let mut line = Vec::new();
                let mut at = start;
                while let Some((p, to)) = joins.get_mut(&at) {
                    line.push(*p);
                    let Some(next) = to.pop() else { break };
                    if let Some((_, back)) = joins.get_mut(&next)
                        && let Some(i) = back.iter().position(|b| *b == at)
                    {
                        back.swap_remove(i);
                    }
                    at = next;
                }
                if line.len() > 1 {
                    out.push(line);
                }
            }
        }
        out
    }

    /// Where the ray from `from` the way `way` first meets it, from either side: what a pointer is over, with
    /// [`View3d::ray`](super::super::View3d::ray). It looks at every triangle.
    pub fn hit(&self, [from, way]: [Vec3; 2]) -> Option<MeshHit> {
        let mut best: Option<MeshHit> = None;
        for &corners in self.triangles() {
            let [a, b, c] = corners.map(|i| self.points()[i as usize]);
            let (ab, ac) = (sub(b, a), sub(c, a));
            let p = cross(way, ac);
            let det = dot(ab, p);
            if det == 0.0 {
                continue;
            }
            let s = sub(from, a);
            let u = dot(s, p) / det;
            let q = cross(s, ab);
            let v = dot(way, q) / det;
            let far = dot(ac, q) / det;
            // One that isn't a number fails these too.
            let inside = u >= 0.0 && v >= 0.0 && u + v <= 1.0 && far >= 0.0;
            if inside && best.is_none_or(|b| far < b.far) {
                best = Some(MeshHit {
                    at: along(from, way, far),
                    far,
                    corners,
                    weights: [1.0 - u - v, u, v],
                });
            }
        }
        best
    }
}

/// A flat cut through a box of space ([`Draw3d::slice`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Slice {
    /// The box's least corner and its greatest.
    pub bounds: [Vec3; 2],
    /// Which axis it's square to: 0 for x, 1 for y, 2 for z.
    pub axis: usize,
    /// Where on that axis it is, in the scene.
    pub at: f32,
}

/// Squares along a slice's longer side.
const CELLS: f32 = 48.0;

impl Slice {
    /// The cut square to `axis` (0 for x, 1 for y, 2 for z) in the middle of the box from `bounds`' least corner to its
    /// greatest.
    pub fn new(bounds: [Vec3; 2], axis: usize) -> Slice {
        let axis = axis.min(2);
        Slice {
            bounds,
            axis,
            at: (bounds[0][axis] + bounds[1][axis]) / 2.0,
        }
    }

    /// The slice moved to `at` on its axis.
    pub fn at(self, at: f32) -> Slice {
        Slice { at, ..self }
    }

    /// Its corner and its two sides.
    pub(in super::super) fn sheet(&self) -> [Vec3; 3] {
        let [lo, hi] = self.bounds;
        let axis = self.axis.min(2);
        let [i, j] = [(axis + 1) % 3, (axis + 2) % 3];
        let mut corner = lo;
        let (least, most) = (lo[axis].min(hi[axis]), lo[axis].max(hi[axis]));
        // Two that aren't numbers are nowhere, and `clamp` would panic.
        corner[axis] = if least <= most {
            self.at.clamp(least, most)
        } else {
            f32::NAN
        };
        let side = |k: usize| {
            let mut s = [0.0; 3];
            s[k] = hi[k] - lo[k];
            s
        };
        [corner, side(i), side(j)]
    }
}

impl Draw3d<'_> {
    /// What `value` is all over `slice`, in `scale`'s colors, its edge in the stroke: the inside of a scan, a cloud, a
    /// room's heat. `value` is asked about 2,000 times each time it's drawn; draw one that changes seldom in a
    /// [`Model3d`](super::super::Model3d). A ramp whose least is see-through ([`Ramp::clearing`](super::Ramp::clearing)) lets
    /// what's behind it show, and slices that cross.
    pub fn slice(&mut self, slice: &Slice, scale: &ColorScale, value: impl Fn(Vec3) -> f32) -> &mut Self {
        let [corner, u, v] = slice.sheet();
        let long = [u, v].map(math::length);
        let most = long[0].max(long[1]);
        let there = (slice.bounds.iter().flatten()).chain(&corner).all(|c| c.is_finite());
        if !(there && most > 0.0 && most.is_finite()) {
            return self;
        }
        let cells = long.map(|l| (CELLS * l / most).ceil() as usize);
        let sheet = Mesh::sheet(cells, |s, t| add(corner, add(math::scale(u, s), math::scale(v, t))));
        let values: Vec<f32> = sheet.points().iter().map(|p| value(*p)).collect();
        let mesh = Arc::new(sheet.normals(Vec::new()).by_value(&values, scale));
        self.apart(|d| {
            d.mesh(&mesh);
            if let Some(line) = d.stroke {
                d.stroke(line);
                d.outline(&[corner, add(corner, u), add(add(corner, u), v), add(corner, v)]);
            }
        })
    }

    /// Lines on `mesh`, in the stroke, where `values`, one for each of its points, are each of `levels`
    /// ([`ColorScale::ticks`] has round ones). They're worked out each time: draw them and the mesh in a
    /// [`Model3d`](super::super::Model3d) when neither changes.
    pub fn contours(&mut self, mesh: &Mesh, values: &[f32], levels: &[f32]) -> &mut Self {
        let line = self.line();
        self.apart(|d| {
            d.stroke(line);
            for points in mesh.contours(values, levels) {
                d.polyline(&points);
            }
        })
    }

    /// A pin in a surface at `at`, standing `high` scene units off it along `normal`, with `text` at its head: what's there.
    pub fn probe(&mut self, at: Vec3, normal: Vec3, high: f32, text: &str) -> &mut Self {
        let way = unit(normal).unwrap_or([0.0, 1.0, 0.0]);
        let line = self.line();
        self.apart(|d| {
            let head = along(at, way, high);
            d.stroke(line).segment(at, head);
            d.dot(at, 4.0, line.color);
            d.fill(d.fill.unwrap_or(Color::WHITE));
            d.label_at(head, text, LETTERS, [0.0, 0.45]);
        })
    }
}
