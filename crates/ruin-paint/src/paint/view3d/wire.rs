//! Shapes drawn as their edges alone, as an editor draws a collider, a trigger's reach or a camera: with the stroke, and
//! never the fill, clicked as the pick id.

use super::math::{add, along, cross, scale, sides, sub, unit};
use super::render3d::Frame3d;
use super::scene::Transform;
use super::{Camera, Draw3d, Vec3, World, cut};

/// Points round a cone's mouth or a cylinder's end that lines run from.
const RIBS: usize = 4;

impl Draw3d<'_> {
    /// Draws what `f` does with no fill, leaving the fill as it was.
    pub(super) fn wires(&mut self, f: impl FnOnce(&mut Self)) -> &mut Self {
        let fill = self.fill.take();
        f(self);
        self.fill = fill;
        self
    }

    /// The edges of a box with corners `c`, where corner `i` is at the greater end of x, y and z for bits 1, 2 and 4.
    fn edges(&mut self, c: [Vec3; 8]) {
        // Two ends drawn as loops, so their corners join, and the four edges between them.
        self.polygon(&[c[0], c[1], c[3], c[2]]);
        self.polygon(&[c[4], c[5], c[7], c[6]]);
        for i in 0..4 {
            self.segment(c[i], c[i + 4]);
        }
    }

    /// The edges of a box round `center`, `size` across (x), high (y) and deep (z): a trigger's bounds.
    pub fn wire_block(&mut self, center: Vec3, size: Vec3) -> &mut Self {
        let half = scale(size, 0.5);
        self.wire_bounds([sub(center, half), add(center, half)], &Transform::IDENTITY)
    }

    /// The edges of the box from `bounds`' least corner to its greatest, placed by `place`: the frame round something
    /// picked, with a model's own bounds ([`Model3d::bounds`](super::Model3d::bounds)) and where it is.
    pub fn wire_bounds(&mut self, [lo, hi]: [Vec3; 2], place: &Transform) -> &mut Self {
        if !place.valid() {
            return self;
        }
        let corner = |i: usize| place.put([0, 1, 2].map(|k| if i >> k & 1 == 1 { hi[k] } else { lo[k] }));
        let corners = [0, 1, 2, 3, 4, 5, 6, 7].map(corner);
        self.wires(|d| d.edges(corners))
    }

    /// A ball round `center` as three circles, one square to each axis: a light's reach.
    pub fn wire_sphere(&mut self, center: Vec3, radius: f32) -> &mut Self {
        self.wires(|d| {
            for normal in [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]] {
                d.ring(center, World(radius)).normal(normal);
            }
        })
    }

    /// A rod from `a` to `b` with round ends, `radius` thick, as its edges: a character's collider. `a` and `b` are the
    /// middles of its ends, as [`Draw3d::capsule`] takes them.
    pub fn wire_capsule(&mut self, a: Vec3, b: Vec3, radius: f32) -> &mut Self {
        let Some(way) = unit(sub(b, a)) else {
            return self.wire_sphere(a, radius);
        };
        let [u, v] = sides(way);
        self.wires(|d| {
            for end in [a, b] {
                d.ring(end, World(radius)).normal(way);
            }
            for side in [u, v] {
                for s in [side, scale(side, -1.0)] {
                    d.segment(along(a, s, radius), along(b, s, radius));
                }
                // Round `cross(side, way)` from `side`, a half circle goes over the end `way` points at.
                let round = cross(side, way);
                d.arc(b, World(radius), 0.0, 180.0).normal(round).from(side);
                d.arc(a, World(radius), 0.0, 180.0)
                    .normal(scale(round, -1.0))
                    .from(side);
            }
        })
    }

    /// A cylinder from `a` to `b`, the middles of its flat ends, as its edges.
    pub fn wire_cylinder(&mut self, a: Vec3, b: Vec3, radius: f32) -> &mut Self {
        self.wire_cut_cone(a, b, [radius; 2])
    }

    /// A cone from its point `tip` to its open end, a circle of `radius` round `base`, as its edges: a spot light.
    pub fn wire_cone(&mut self, tip: Vec3, base: Vec3, radius: f32) -> &mut Self {
        self.wire_cut_cone(tip, base, [0.0, radius])
    }

    /// A cone from `a` to `b` with its top cut off, a circle of `radii[0]` round `a` and one of `radii[1]` round `b`, as its
    /// edges: a spot light with a wide lamp, a sound's reach. [`Draw3d::cut_cone`] draws it solid.
    pub fn wire_cut_cone(&mut self, a: Vec3, b: Vec3, radii: [f32; 2]) -> &mut Self {
        let Some(way) = unit(sub(b, a)).filter(|_| cut::cone(radii)) else {
            return self;
        };
        self.wires(|d| {
            for (end, radius) in [a, b].into_iter().zip(radii) {
                if radius > 0.0 {
                    d.ring(end, World(radius)).normal(way);
                }
            }
            for s in ribs(way) {
                d.segment(along(a, s, radii[0]), along(b, s, radii[1]));
            }
        })
    }

    /// A pyramid from `a` to `b` with its top cut off, as its edges: `sizes` is how wide and how deep it is at `a` and at `b`,
    /// the width along `across`. [`Draw3d::cut_pyramid`] draws it solid, and [`Draw3d::wire_frustum`] is the one that a
    /// camera sees.
    pub fn wire_cut_pyramid(&mut self, a: Vec3, b: Vec3, sizes: [[f32; 2]; 2], across: Vec3) -> &mut Self {
        let Some(c) = cut::corners(a, b, sizes, across) else {
            return self;
        };
        self.wires(|d| {
            // An end that's a point has no edges of its own.
            for (i, _) in sizes.iter().enumerate().filter(|(_, s)| **s != [0.0; 2]) {
                let i = i * 4;
                d.polygon(&[c[i], c[i + 1], c[i + 3], c[i + 2]]);
            }
            for i in 0..4 {
                d.segment(c[i], c[i + 4]);
            }
        })
    }

    /// What `camera` sees between `near` and `far` scene units ahead of it, in a view `aspect` times as wide as it's
    /// high, as its edges: another camera in a level, or a shadow's reach. A camera without perspective's
    /// ([`Camera::orthographic`]) is a box.
    pub fn wire_frustum(&mut self, camera: &Camera, aspect: f32, near: f32, far: f32) -> &mut Self {
        let Some(corners) = frustum(camera, aspect, near, far) else {
            return self;
        };
        self.wires(|d| d.edges(corners))
    }
}

/// Directions square to `way`, evenly round it.
fn ribs(way: Vec3) -> [Vec3; RIBS] {
    let [u, v] = sides(way);
    [u, v, scale(u, -1.0), scale(v, -1.0)]
}

/// The corners of what `camera` sees between `near` and `far` ahead of it: right for bit 1, up for 2, far for 4.
pub(super) fn frustum(camera: &Camera, aspect: f32, near: f32, far: f32) -> Option<[Vec3; 8]> {
    let [right, up, forward] = Frame3d::axes(camera)?;
    if !(aspect > 0.0 && aspect.is_finite() && near.is_finite() && far.is_finite()) {
        return None;
    }
    let corner = |i: usize| {
        let depth = if i & 4 == 0 { near } else { far };
        let half = match camera.height {
            Some(h) => h / 2.0,
            None => depth * (camera.fov_deg.to_radians() / 2.0).tan(),
        };
        let x = if i & 1 == 0 { -half } else { half } * aspect;
        let y = if i & 2 == 0 { -half } else { half };
        along(along(along(camera.eye, forward, depth), right, x), up, y)
    };
    Some([0, 1, 2, 3, 4, 5, 6, 7].map(corner))
}
