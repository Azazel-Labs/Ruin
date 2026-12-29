//! Solids whose two ends are different sizes: cones and pyramids, whole or with their tops cut off.

use std::f32::consts::TAU;
use std::sync::Arc;

use super::math::{add, along, cross, dot, length, scale, sides, sub, unit};
use super::{Added, Draw3d, Mesh, Vec3};

/// How many flat sides a cone has round it.
const ROUND: usize = 48;

/// Whether `v` can be how wide something is: 0 is a point.
fn width(v: f32) -> bool {
    v >= 0.0 && v.is_finite()
}

/// The way from `a` to `b`, and how far that is.
fn way(a: Vec3, b: Vec3) -> Option<(Vec3, f32)> {
    let to = sub(b, a);
    Some((unit(to)?, length(to)))
}

/// Whether ends `radii` round make a cone.
pub(super) fn cone(radii: [f32; 2]) -> bool {
    radii.into_iter().all(width) && radii != [0.0; 2]
}

/// The corners of a pyramid's ends, those of `b` for bit 4: the far side along `across` for bit 1, and square to that and
/// to the way from `a` to `b` for bit 2.
pub(super) fn corners(a: Vec3, b: Vec3, sizes: [[f32; 2]; 2], across: Vec3) -> Option<[Vec3; 8]> {
    let (way, _) = way(a, b)?;
    let flat = |[w, d]: [f32; 2]| w == 0.0 || d == 0.0;
    if !sizes.into_iter().flatten().all(width) || sizes.into_iter().all(flat) {
        return None;
    }
    // Along `across` as far as that's square to the way.
    let near = unit(across).map(|u| along(u, way, -dot(u, way)));
    let u = (near.filter(|u| length(*u) > 1e-3).and_then(unit)).unwrap_or_else(|| sides(way)[0]);
    let v = cross(way, u);
    Some([0, 1, 2, 3, 4, 5, 6, 7].map(|i: usize| {
        let (end, [wide, deep]) = if i & 4 == 0 { (a, sizes[0]) } else { (b, sizes[1]) };
        let half = |bit: usize, v: f32| if i & bit == 0 { -v / 2.0 } else { v / 2.0 };
        along(along(end, u, half(1, wide)), v, half(2, deep))
    }))
}

impl Mesh {
    /// A cone from `a` to `b` with its top cut off, as thick at each as `radii` says, with closed ends: a plant pot, a lamp
    /// shade. With a radius of 0 at one end it's a whole cone, and with the same at both a cylinder. It's in the fill
    /// it's drawn with. Ends in the same place, or radii that aren't sizes, make an empty mesh.
    ///
    /// ```
    /// # extern crate ruin_paint as ruin;
    /// use ruin::paint::view3d::Mesh;
    ///
    /// let pot = Mesh::cut_cone([0.0; 3], [0.0, 2.0, 0.0], [0.6, 1.0]);
    /// # assert!(!pot.triangles().is_empty());
    /// ```
    pub fn cut_cone(a: Vec3, b: Vec3, radii: [f32; 2]) -> Mesh {
        let Some((way, long)) = way(a, b).filter(|_| cone(radii)) else {
            return Mesh::default();
        };
        let [u, v] = sides(way);
        let (mut points, mut normals, mut triangles) = (Vec::new(), Vec::new(), Vec::new());
        let round = ROUND as u32;
        // Its side, then each end, with corners of their own, so that the edge between them is sharp.
        for i in 0..ROUND {
            let (s, c) = (i as f32 / ROUND as f32 * TAU).sin_cos();
            let out = add(scale(u, c), scale(v, s));
            points.extend([along(a, out, radii[0]), along(b, out, radii[1])]);
            normals.extend([add(scale(out, long), scale(way, radii[0] - radii[1])); 2]);
            let (i, k) = (i as u32 * 2, (i as u32 + 1) % round * 2);
            // At a point one of the two has no area.
            if radii[0] > 0.0 {
                triangles.push([i, k, i + 1]);
            }
            if radii[1] > 0.0 {
                triangles.push([k, k + 1, i + 1]);
            }
        }
        for end in [0, 1].into_iter().filter(|&end| radii[end] > 0.0) {
            let first = points.len() as u32;
            for i in 0..ROUND {
                points.push(points[i * 2 + end]);
                normals.push(if end == 0 { scale(way, -1.0) } else { way });
            }
            triangles.extend((1..round - 1).map(|i| match end {
                0 => [first, first + i + 1, first + i],
                _ => [first, first + i, first + i + 1],
            }));
        }
        Mesh::new(points, triangles).normals(normals).closed()
    }

    /// A pyramid from `a` to `b` with its top cut off: `sizes` is how wide and how deep each of the two ends is, with the width
    /// along `across` and the depth square to that. With a size of `[0.0, 0.0]` at one end it's a whole pyramid, and with
    /// the same at both a box. It's in the fill it's drawn with. An `across` that isn't a way across it is one of its own
    /// choosing, and ends in the same place, or sizes that aren't, make an empty mesh.
    ///
    /// ```
    /// # extern crate ruin_paint as ruin;
    /// use ruin::paint::view3d::Mesh;
    ///
    /// let plinth = Mesh::cut_pyramid([0.0; 3], [0.0, 1.0, 0.0], [[3.0, 2.0], [2.0, 1.0]], [1.0, 0.0, 0.0]);
    /// # assert_eq!(plinth.triangles().len(), 12);
    /// ```
    pub fn cut_pyramid(a: Vec3, b: Vec3, sizes: [[f32; 2]; 2], across: Vec3) -> Mesh {
        let Some(c) = corners(a, b, sizes, across) else {
            return Mesh::default();
        };
        let (mut points, mut normals, mut triangles) = (Vec::new(), Vec::new(), Vec::new());
        // Each face's corners, counterclockwise as seen from outside.
        for face in [
            [0, 2, 3, 1],
            [4, 5, 7, 6],
            [0, 1, 5, 4],
            [1, 3, 7, 5],
            [3, 2, 6, 7],
            [2, 0, 4, 6],
        ] {
            let p = face.map(|i: usize| c[i]);
            // Its diagonals crossed: right for one that's a triangle too.
            let Some(n) = unit(cross(sub(p[2], p[0]), sub(p[3], p[1]))) else {
                continue;
            };
            let first = points.len() as u32;
            points.extend(p);
            normals.extend([n; 4]);
            for t in [[0, 1, 2], [0, 2, 3]] {
                let [a, b, c] = t.map(|i: usize| p[i]);
                if a != b && b != c && c != a {
                    triangles.push(t.map(|i| first + i as u32));
                }
            }
        }
        Mesh::new(points, triangles).normals(normals).closed()
    }
}

impl Draw3d<'_> {
    /// A solid cone from `a` to `b` with its top cut off, `radii[0]` thick at `a` and `radii[1]` at `b`, in the fill, shaded
    /// by the light: a whole cone when one of them is 0, and a cylinder when they're the same. Like any mesh it has no stroke;
    /// [`Draw3d::wire_cut_cone`] draws its edges. A scene with many of the same makes one with [`Mesh::cut_cone`] and
    /// draws that.
    pub fn cut_cone(&mut self, a: Vec3, b: Vec3, radii: [f32; 2]) -> Added<'_> {
        self.made(Mesh::cut_cone(a, b, radii))
    }

    /// A solid pyramid from `a` to `b` with its top cut off, in the fill, each side shaded flat by the light. `sizes` is how wide
    /// and how deep it is at `a` and at `b`, the width along `across`: a whole pyramid when one of them is `[0.0, 0.0]`, and
    /// a box when they're the same. Like any mesh it has no stroke; [`Draw3d::wire_cut_pyramid`] draws its edges.
    pub fn cut_pyramid(&mut self, a: Vec3, b: Vec3, sizes: [[f32; 2]; 2], across: Vec3) -> Added<'_> {
        self.made(Mesh::cut_pyramid(a, b, sizes, across))
    }

    pub(super) fn made(&mut self, mesh: Mesh) -> Added<'_> {
        if mesh.triangles().is_empty() {
            return Added { shape: None };
        }
        self.mesh(&Arc::new(mesh))
    }
}
