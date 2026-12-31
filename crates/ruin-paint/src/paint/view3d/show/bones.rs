//! Rigs: bones between joints, and which way each thing faces.

use std::sync::Arc;

use super::super::gizmo::GizmoColors;
use super::super::math::{along, cross, distance, scale, sides, sub, unit};
use super::super::{Color, Draw3d, Length, Mesh, Px, Stroke, Transform, Vec3};

/// How far along a bone it's thickest, and how thick it is there, as shares of its length.
const WAIST: [f32; 2] = [0.18, 0.1];

/// A bone's corners: its joint, its end and the four round its waist.
fn corners(a: Vec3, b: Vec3) -> Option<[Vec3; 6]> {
    let way = unit(sub(b, a))?;
    let l = distance(a, b);
    let mid = along(a, way, l * WAIST[0]);
    let [u, v] = sides(way).map(|s| scale(s, l * WAIST[1]));
    let at = |s: Vec3, k: f32| along(mid, s, k);
    Some([a, b, at(u, 1.0), at(v, 1.0), at(u, -1.0), at(v, -1.0)])
}

/// The bones between pairs of points as one mesh, each face lit flat.
fn mesh(bones: impl Iterator<Item = [Vec3; 6]>) -> Mesh {
    let (mut points, mut normals) = (Vec::new(), Vec::new());
    for [a, b, ring @ ..] in bones {
        for i in 0..4 {
            let (p, q) = (ring[i], ring[(i + 1) % 4]);
            for face in [[p, q, b], [q, p, a]] {
                let n = cross(sub(face[1], face[0]), sub(face[2], face[0]));
                points.extend(face);
                normals.extend([n; 3]);
            }
        }
    }
    let triangles = (0..points.len() as u32 / 3).map(|i| [i * 3, i * 3 + 1, i * 3 + 2]);
    Mesh::new(points, triangles.collect()).normals(normals).matte()
}

impl Draw3d<'_> {
    /// A bone from joint `a` to its end `b`: thickest near the joint, so which end is which can be seen, filled with the
    /// fill and lit, its edges in the stroke. Its size goes with its length.
    pub fn bone(&mut self, a: Vec3, b: Vec3) -> &mut Self {
        let Some(c) = corners(a, b) else { return self };
        let line = self.stroke;
        self.apart(|d| {
            if d.fill.is_some() {
                d.mesh(&Arc::new(mesh([c].into_iter())));
            }
            if let Some(line) = line {
                d.stroke(line.hidden(0.0)).bone_edges(c);
            }
        })
    }

    /// A bone's twelve edges as one line.
    fn bone_edges(&mut self, [a, b, p, q, r, s]: [Vec3; 6]) {
        self.outline(&[p, q, r, s, p, b, r, a, q, b, s, a]);
    }

    /// A rig: a bone to each of `joints` from its parent, which `parents` has the place of in the list (`None` for a root),
    /// and a dot at each joint. The bones are one shape, drawn as [`Draw3d::bone`] draws each; draw them one by one with a
    /// pick id each where they're to be clicked.
    ///
    /// ```
    /// # extern crate ruin_paint as ruin;
    /// # use ruin::paint::view3d::{Camera, Color, View3d};
    /// # let mut view = View3d::new(Camera::orbit([0.0, 1.0, 0.0], 30.0, 10.0, 5.0));
    /// let joints = [[0.0, 1.0, 0.0], [0.0, 1.5, 0.0], [0.4, 1.5, 0.0], [-0.4, 1.5, 0.0]];
    /// let parents = [None, Some(0), Some(1), Some(1)];
    /// view.record(|d| {
    ///     d.no_stroke().fill(Color::from_hex(0xc8d2e0));
    ///     d.skeleton(&joints, &parents);
    /// });
    /// # assert_eq!(view.shapes().len(), 5);
    /// ```
    pub fn skeleton(&mut self, joints: &[Vec3], parents: &[Option<usize>]) -> &mut Self {
        let bones: Vec<[Vec3; 6]> = (joints.iter().zip(parents))
            .filter_map(|(&b, parent)| corners(*joints.get((*parent)?)?, b))
            .collect();
        let line = self.stroke;
        let color = self.fill.or(line.map(|l| l.color)).unwrap_or(Color::WHITE);
        self.apart(|d| {
            if d.fill.is_some() && !bones.is_empty() {
                d.mesh(&Arc::new(mesh(bones.iter().copied())));
            }
            if let Some(line) = line {
                d.stroke(line.hidden(0.0));
                bones.iter().for_each(|c| d.bone_edges(*c));
            }
            for &at in joints.iter().filter(|p| p.iter().all(|v| v.is_finite())) {
                d.dot(at, 3.5, color.with_alpha(1.0));
            }
        })
    }

    /// Which way what `place` places faces: its x, y and z as arrows `size` long in red, green and blue, whatever its scale.
    /// A joint's, a socket's, a sensor's.
    pub fn axes(&mut self, place: &Transform, size: f32) -> &mut Self {
        if !place.valid() {
            return self;
        }
        let turned = Transform {
            scale: [1.0; 3],
            ..*place
        };
        let head: Length = Px(7.0);
        self.apart(|d| {
            let ways = [[size, 0.0, 0.0], [0.0, size, 0.0], [0.0, 0.0, size]];
            for (way, color) in ways.into_iter().zip(GizmoColors::default().axes) {
                d.fill(color).stroke(Stroke::px(2.0).color(color));
                d.arrow(place.translate, turned.put(way), head);
            }
        })
    }
}
