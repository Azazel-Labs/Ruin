//! Blocks as paths: the faces of a block that face the eye, each a polygon, for a block that isn't drawn with
//! depth (a translucent one), for its stroke, and for clicks on it.

use super::super::solids::Block;
use super::super::{Color, Vec3};
use super::solid::lit;
use super::{Pen, Projection, add, cross, dot, scale, sub, unit};
use crate::paint::vector::{self, FillRule, PathStyle};
use crate::paint::{Brush, Cmd};
use std::sync::Arc;

/// Each face's corners (as [`Block::corners`] numbers them) and its plane's normal in the block's own
/// coordinates, its top narrowing by `s`, half the taper.
fn faces(s: f32) -> [([usize; 4], Vec3); 6] {
    [
        ([0, 1, 2, 3], [0.0, -1.0, 0.0]),
        ([4, 5, 6, 7], [0.0, 1.0, 0.0]),
        ([0, 1, 5, 4], [0.0, 0.0, -1.0]),
        ([3, 2, 6, 7], [0.0, 0.0, 1.0]),
        ([1, 2, 6, 5], [1.0, s, 0.0]),
        ([0, 3, 7, 4], [-1.0, s, 0.0]),
    ]
}

impl Projection {
    /// The block round scene point `center` with half sides `axes`, in the camera's coordinates: its center and
    /// shape. `None` when any of it is behind the near plane (it's drawn whole or not at all) or it has no size.
    pub(super) fn block(&self, center: Vec3, axes: [Vec3; 3], taper: f32) -> Option<(Vec3, Block)> {
        let c = self.view(center);
        let block = Block {
            axes: axes.map(|a| self.turn(a)),
            taper: taper.clamp(0.0, 1.0),
        };
        let fine = block
            .axes
            .iter()
            .all(|a| dot(*a, *a) > 0.0 && a.iter().all(|v| v.is_finite()));
        (fine && block.corners(c).iter().all(|q| q[2] >= self.near)).then_some((c, block))
    }

    /// The faces of the block that face the eye: each one's corners in the camera's coordinates, wound alike
    /// seen from the eye, and its unit normal.
    pub(super) fn block_faces(&self, center: Vec3, axes: [Vec3; 3], taper: f32) -> Vec<([Vec3; 4], Vec3)> {
        let Some((c, block)) = self.block(center, axes, taper) else {
            return Vec::new();
        };
        let corners = block.corners(c);
        let inv = block.axes.map(|a| scale(a, 1.0 / dot(a, a)));
        let mut out = Vec::new();
        for (k, (ids, n)) in faces(block.taper / 2.0).into_iter().enumerate() {
            // A ridge has no top.
            if k == 1 && block.taper >= 1.0 {
                continue;
            }
            let Some(n) = unit(add(add(scale(inv[0], n[0]), scale(inv[1], n[1])), scale(inv[2], n[2]))) else {
                continue;
            };
            let mut q = ids.map(|i| corners[i]);
            if dot(n, q[0]) >= 0.0 {
                continue;
            }
            // Wound one way round its outward normal, so faces in sight wind alike on the page.
            let turn = cross(sub(q[1], q[0]), sub(q[2], q[0]));
            let turn = if dot(turn, turn) > 0.0 {
                turn
            } else {
                cross(sub(q[2], q[0]), sub(q[3], q[0]))
            };
            if dot(turn, n) < 0.0 {
                q.reverse();
            }
            out.push((q, n));
        }
        out
    }

    /// Draws the faces of a block in sight with `pen`.
    pub(super) fn block_outline(&self, center: Vec3, axes: [Vec3; 3], taper: f32, pen: &mut Pen) {
        for (q, _) in self.block_faces(center, axes, taper) {
            self.polygon(q.into_iter(), pen);
        }
    }

    /// Fills the faces of a block in sight with `base`, each lit flat from scene direction `light`.
    pub(super) fn block_fill(
        &self,
        (center, axes, taper, light): (Vec3, [Vec3; 3], f32, Vec3),
        base: Color,
        cmds: &mut Vec<Cmd>,
    ) {
        let l = unit(self.turn(light)).unwrap_or([0.0, 0.0, -1.0]);
        for (q, n) in self.block_faces(center, axes, taper) {
            let mid = scale(add(add(q[0], q[1]), add(q[2], q[3])), 0.25);
            let v = unit(scale(mid, -1.0)).unwrap_or([0.0, 0.0, -1.0]);
            let mut pen = Pen::new(true, self.window);
            self.polygon(q.into_iter(), &mut pen);
            if let Some(path) = pen.finish() {
                cmds.push(Cmd::Path {
                    path: Arc::new(path.live()),
                    transform: vector::IDENTITY,
                    style: PathStyle::Fill(FillRule::NonZero),
                    brush: Brush::Solid(lit(base, n, l, v)),
                });
            }
        }
    }
}
