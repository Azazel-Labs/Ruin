//! The ways a flow goes, as tubes.

use std::f32::consts::TAU;

use super::super::math::{add, along, cross, distance, length, scale, sides, sub, unit};
use super::super::{Color, Mesh, Vec3};
use super::ColorScale;

/// How many flat sides a tube has round it.
const ROUND: usize = 10;

/// How many steps the way through a box is cut into, and the most a way takes: one that goes round and round ends there.
const FINE: f32 = 160.0;
const MOST: usize = 2400;

/// The way something carried by a flow goes ([`Stream::follow`]), and how fast it is along it.
///
/// ```
/// # extern crate ruin_paint as ruin;
/// # use ruin::paint::view3d::{Camera, View3d};
/// use std::sync::Arc;
/// use ruin::paint::view3d::show::{ColorScale, Stream};
///
/// // Water that speeds up as it falls.
/// let water = |[x, _, _]: [f32; 3]| [1.0 + x, -0.4 * x, 0.0];
/// let space = [[0.0, -4.0, -1.0], [4.0, 1.0, 1.0]];
/// let scale = ColorScale::lines([0.0, 5.0]);
/// let streams = [-0.5, 0.0, 0.5].map(|z| Stream::follow(water, [0.0, 0.0, z], space));
/// // Make these once, and draw them each frame.
/// let tubes = streams.map(|s| Arc::new(s.tube(0.05, &scale)));
/// # let mut view = View3d::new(Camera::orbit([0.0; 3], 30.0, 40.0, 8.0));
/// view.record(|d| {
///     for tube in &tubes {
///         d.mesh(tube);
///     }
/// });
/// # assert_eq!(view.shapes().len(), 3);
/// ```
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Stream {
    /// The places it passes, from where it starts.
    pub points: Vec<Vec3>,
    /// How fast it is at each.
    pub speeds: Vec<f32>,
}

impl Stream {
    /// Follows `flow`, which says which way it goes at a place and how fast, from `from` until it leaves the box from `within`'s
    /// least corner to its greatest, or is still.
    pub fn follow(flow: impl Fn(Vec3) -> Vec3, from: Vec3, within: [Vec3; 2]) -> Stream {
        let step = distance(within[0], within[1]) / FINE;
        let inside = |p: Vec3| (0..3).all(|k| (within[0][k]..=within[1][k]).contains(&p[k]));
        let mut stream = Stream::default();
        let mut at = from;
        while stream.points.len() < MOST && step > 0.0 && inside(at) {
            let v = flow(at);
            // Half way there, and from here the way it goes there: it stays on a circle where a straight step leaves it.
            let Some(half) = unit(v).map(|way| along(at, way, step / 2.0)) else {
                break;
            };
            stream.points.push(at);
            stream.speeds.push(length(v));
            let Some(way) = unit(flow(half)) else { break };
            at = along(at, way, step);
        }
        stream
    }

    /// It as a tube in the colors `scale` has for its speed. It's `radius` thick where it starts, thicker where it slows and thinner
    /// where it's faster, as a stream is that loses nothing on the way.
    pub fn tube(&self, radius: f32, scale: &ColorScale) -> Mesh {
        let first = self.speeds.first().copied().unwrap_or(1.0);
        let thick = |v: &f32| radius * (first / v).sqrt().clamp(0.4, 2.5);
        let radii: Vec<f32> = self.speeds.iter().map(thick).collect();
        let colors: Vec<Color> = self.speeds.iter().map(|v| scale.color(*v)).collect();
        Mesh::tube(&self.points, &radii, &colors)
    }
}

impl Mesh {
    /// A tube through `points`, with round normals and closed ends: a pipe, a cable, a path. Each point has a radius and a color of
    /// its own, or, past the end of either list, its last: one of each is the same all the way. With no colors it's in the
    /// fill it's drawn with.
    ///
    /// ```
    /// # extern crate ruin_paint as ruin;
    /// use ruin::paint::view3d::Mesh;
    ///
    /// let pipe = Mesh::tube(&[[0.0; 3], [2.0, 0.0, 0.0], [2.0, 2.0, 0.0]], &[0.1], &[]);
    /// # assert!(!pipe.triangles().is_empty());
    /// ```
    pub fn tube(points: &[Vec3], radii: &[f32], colors: &[Color]) -> Mesh {
        // One that's where the last was has no way of its own.
        let mut path: Vec<(usize, Vec3)> = Vec::with_capacity(points.len());
        for (i, p) in points.iter().enumerate() {
            if p.iter().all(|v| v.is_finite()) && path.last().is_none_or(|(_, q)| q != p) {
                path.push((i, *p));
            }
        }
        let (Some(last), Some(_)) = (path.len().checked_sub(1).filter(|l| *l > 0), radii.last()) else {
            return Mesh::default();
        };
        let of = |i: usize| radii[i.min(radii.len() - 1)];
        let tint = |i: usize| (!colors.is_empty()).then(|| colors[i.min(colors.len() - 1)]);
        let (mut places, mut normals, mut tints, mut triangles) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        // The way across, turned as little as the tube turns from one point to the next, so that it never twists.
        let mut across = [0.0; 3];
        for (k, &(i, p)) in path.iter().enumerate() {
            let before = (k > 0).then(|| unit(sub(p, path[k - 1].1))).flatten();
            let after = (k < last).then(|| unit(sub(path[k + 1].1, p))).flatten();
            let way = match (before, after) {
                (Some(a), Some(b)) => unit(add(a, b)).unwrap_or(b),
                (a, b) => a.or(b).unwrap_or([0.0, 1.0, 0.0]),
            };
            let on = super::super::math::dot(across, way);
            across = unit(along(across, way, -on))
                .filter(|_| on.abs() < 0.999)
                .unwrap_or_else(|| sides(way)[0]);
            let up = cross(way, across);
            // At a corner it's as thick across as along its sides.
            let wide = before
                .map_or(1.0, |b| super::super::math::dot(b, way).max(0.35))
                .recip();
            let bend = before.zip(after).and_then(|(a, b)| unit(sub(b, a)));
            let radius = of(i);
            let first = places.len() as u32;
            for j in 0..ROUND {
                let (s, c) = (j as f32 / ROUND as f32 * TAU).sin_cos();
                let out = add(scale(across, c), scale(up, s));
                let mut off = scale(out, radius);
                if let Some(bend) = bend {
                    let share = super::super::math::dot(off, bend);
                    off = along(off, bend, share * (wide - 1.0));
                }
                places.push(add(p, off));
                normals.push(out);
                tints.extend(tint(i));
            }
            let round = ROUND as u32;
            if k > 0 {
                for j in 0..round {
                    let (a, b) = (first - round + j, first - round + (j + 1) % round);
                    triangles.extend([[a, b, a + round], [b, b + round, a + round]]);
                }
            }
            // A flat end, with points of its own for its own normal.
            if k == 0 || k == last {
                let out = if k == 0 { scale(way, -1.0) } else { way };
                let start = places.len() as u32;
                for j in 0..ROUND {
                    places.push(places[first as usize + j]);
                    normals.push(out);
                    tints.extend(tint(i));
                }
                triangles.extend((1..round - 1).map(|j| [start, start + j, start + j + 1]));
                // What goes on from here starts at the round's own points.
                if k == 0 {
                    places.extend_from_within(first as usize..first as usize + ROUND);
                    normals.extend_from_within(first as usize..first as usize + ROUND);
                    tints.extend_from_within(..if tints.is_empty() { 0 } else { ROUND });
                }
            }
        }
        let mesh = Mesh::new(places, triangles).normals(normals);
        if tints.is_empty() { mesh } else { mesh.colors(tints) }
    }
}
