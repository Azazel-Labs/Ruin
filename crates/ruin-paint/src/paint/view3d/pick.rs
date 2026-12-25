//! What a point on a 3D view picks: its solids by rays from the eye, and the rest ([`super::flat`]'s chunks) by
//! their triangles as the CPU draws them, grown by a few pixels for lines.

use super::model::MeshPiece;
use super::piece::{BLOCK_FLOATS, Piece, ROUND_FLOATS, Shaped, dot, scale, sub};
use super::raster::hits_chunk;
use super::render3d::Frame3d;
use super::{Geometry, Vec3};

/// Whether point `at` (in `frame`'s image pixels) is on shape `s` as drawn, or within `slop` pixels of its lines.
pub(super) fn hits(frame: &Frame3d, s: &Shaped, geometry: &Geometry, at: [f32; 2], slop: f32) -> bool {
    let ray = || {
        let x = (at[0] - frame.center[0]) / frame.focal;
        let y = (frame.center[1] - at[1]) / frame.focal;
        let d = [0, 1, 2].map(|k| frame.forward[k] + frame.right[k] * x + frame.up[k] * y);
        scale(d, 1.0 / dot(d, d).sqrt())
    };
    let solid = match &s.piece {
        Piece::Round(i) => round_hit(frame, i, ray()),
        Piece::Block(i) => block_hit(frame, i, ray()),
        Piece::Mesh(m) => mesh_hit(frame, m, at),
        // What's in a model isn't picked.
        Piece::Model(_) | Piece::None => false,
    };
    solid
        || s.chunk.as_ref().is_some_and(|c| {
            hits_chunk(frame, c, at, slop, false)
                || (matches!(geometry, Geometry::Flat { .. }) && hits_chunk(frame, c, at, slop, true))
        })
}

/// Whether point `at` of the image is on one of mesh `m`'s triangles in front of the near plane.
fn mesh_hit(frame: &Frame3d, m: &MeshPiece, at: [f32; 2]) -> bool {
    let point = |i: u32| {
        let v = &m.verts[i as usize];
        let q = frame.view([0, 1, 2].map(|k| f32::from_bits(v[k])));
        (q[2] >= frame.near).then(|| frame.screen(q))
    };
    m.index.as_chunks::<3>().0.iter().any(|t| {
        let [Some(a), Some(b), Some(c)] = t.map(point) else {
            return false;
        };
        let side = |p: [f32; 2], q: [f32; 2]| (q[0] - p[0]) * (at[1] - p[1]) - (q[1] - p[1]) * (at[0] - p[0]);
        let s = [side(a, b), side(b, c), side(c, a)];
        s.iter().all(|&v| v >= 0.0) || s.iter().all(|&v| v <= 0.0)
    })
}

/// Whether unit ray `d` from the eye meets the sphere or capsule `i` ([`ROUND_FLOATS`]).
fn round_hit(frame: &Frame3d, i: &[f32; ROUND_FLOATS], d: Vec3) -> bool {
    let (a, b) = (sub([i[0], i[1], i[2]], frame.eye), sub([i[4], i[5], i[6]], frame.eye));
    let z = (dot(a, frame.forward) + dot(b, frame.forward)) / 2.0;
    let r = frame.units(i[3], i[7], z);
    r > 0.0 && rod_hit(d, a, b, r)
}

/// Whether unit ray `d` from the eye meets the ball round `c` (from the eye), radius `r`, ahead of it.
fn ball_hit(d: Vec3, c: Vec3, r: f32) -> bool {
    let b = dot(d, c);
    let k = dot(c, c) - r * r;
    k > 0.0 && b > 0.0 && b * b >= k
}

/// Whether unit ray `d` from the eye meets the capsule from `a` to `b` (from the eye), radius `r`, ahead of it.
fn rod_hit(d: Vec3, a: Vec3, b: Vec3, r: f32) -> bool {
    let ba = sub(b, a);
    let oa = scale(a, -1.0);
    let baba = dot(ba, ba);
    if baba > 0.0 {
        let bard = dot(ba, d);
        let baoa = dot(ba, oa);
        let k2 = baba - bard * bard;
        let k1 = baba * dot(d, oa) - baoa * bard;
        let k0 = baba * dot(oa, oa) - baoa * baoa - r * r * baba;
        let h = k1 * k1 - k2 * k0;
        if h >= 0.0 && k2 > 1e-6 * baba {
            let t = (-k1 - h.sqrt()) / k2;
            let y = baoa + t * bard;
            if t > 0.0 && y > 0.0 && y < baba {
                return true;
            }
        }
    }
    ball_hit(d, a, r) || ball_hit(d, b, r)
}

/// Whether unit ray `d` from the eye meets the block `i` ([`BLOCK_FLOATS`]): the planes bounding it in its own
/// coordinates (each half side one unit), up and deep within ±1 and across within the sides that narrow toward
/// the top.
fn block_hit(frame: &Frame3d, i: &[f32; BLOCK_FLOATS], d: Vec3) -> bool {
    let c = sub([i[0], i[1], i[2]], frame.eye);
    let axes = [4, 8, 12].map(|k| [i[k], i[k + 1], i[k + 2]]);
    let mut inv = [[0.0; 3]; 3];
    for (k, a) in axes.iter().enumerate() {
        let l = dot(*a, *a);
        if !(l > 0.0 && l.is_finite()) {
            return false;
        }
        inv[k] = scale(*a, 1.0 / l);
    }
    // The eye and the ray in its coordinates.
    let o = inv.map(|e| -dot(c, e));
    let dl = inv.map(|e| dot(d, e));
    let s = i[3] / 2.0;
    let planes: [(Vec3, f32); 6] = [
        ([0.0, -1.0, 0.0], 1.0),
        ([0.0, 1.0, 0.0], 1.0),
        ([0.0, 0.0, -1.0], 1.0),
        ([0.0, 0.0, 1.0], 1.0),
        ([1.0, s, 0.0], 1.0 - s),
        ([-1.0, s, 0.0], 1.0 - s),
    ];
    let (mut near, mut far) = (f32::NEG_INFINITY, f32::INFINITY);
    for (n, h) in planes {
        let along = dot(n, dl);
        let room = h - dot(n, o);
        if along == 0.0 {
            if room < 0.0 {
                return false;
            }
            continue;
        }
        let t = room / along;
        if along < 0.0 {
            near = near.max(t);
        } else {
            far = far.min(t);
        }
    }
    near > 0.0 && near <= far
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ray_meets_a_ball_and_a_rod_where_their_surfaces_are() {
        let d = [0.0, 0.0, 1.0];
        assert!(ball_hit(d, [0.0, 0.0, 5.0], 1.0));
        assert!(ball_hit(d, [0.9, 0.0, 5.0], 1.0));
        assert!(!ball_hit(d, [1.1, 0.0, 5.0], 1.0));
        assert!(!ball_hit(d, [0.0, 0.0, -5.0], 1.0), "behind the eye");
        assert!(rod_hit(d, [-3.0, 0.0, 5.0], [3.0, 0.0, 5.0], 0.5));
        assert!(rod_hit(d, [0.3, 0.0, 5.0], [3.0, 0.0, 5.0], 0.5), "its rounded end");
        assert!(!rod_hit(d, [0.6, 0.0, 5.0], [3.0, 0.0, 5.0], 0.5));
    }
}
