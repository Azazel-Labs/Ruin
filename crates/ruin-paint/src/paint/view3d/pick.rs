//! What a point on a 3D view picks: its solids by rays from the eye, and the rest ([`super::flat`]'s chunks) by
//! their triangles as the CPU draws them, grown by a few pixels for lines.

use super::Vec3;
use super::flat::Chunk;
use super::model::{MeshPiece, ModelPieces, Placement};
use super::piece::{BLOCK_FLOATS, Piece, ROUND_FLOATS, Shaped, dot, scale, sub};
use super::raster::hits_chunk;
use super::render3d::Frame3d;

/// What a point is on: a solid, how far ahead of the eye, or something drawn over them.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Hit {
    Solid(f32),
    Over,
}

/// The way from `frame`'s eye through point `at` of its image, a unit long.
pub(super) fn way(frame: &Frame3d, at: [f32; 2]) -> Vec3 {
    let x = (at[0] - frame.center[0]) / frame.focal;
    let y = (frame.center[1] - at[1]) / frame.focal;
    let d = [0, 1, 2].map(|k| frame.forward[k] + frame.right[k] * x + frame.up[k] * y);
    scale(d, 1.0 / dot(d, d).sqrt())
}

/// The shape picked so far at a point, looking through a view's shapes in recorded order.
pub(super) struct Found {
    /// The point in the frame's image pixels, and how near a line it need be.
    at: [f32; 2],
    slop: f32,
    /// The way from the eye through the point, a unit long.
    ray: Vec3,
    /// The nearest solid and the last thing over them: its pick id, how many were looked at before it, and how far the
    /// solid is.
    solid: Option<(u64, usize, f32)>,
    over: Option<(u64, usize)>,
    looked: usize,
}

impl Found {
    /// Nothing yet, at point `at` (in `frame`'s image pixels) or within `slop` pixels of it for lines.
    pub(super) fn new(frame: Frame3d, at: [f32; 2], slop: f32) -> Found {
        Found {
            at,
            slop,
            ray: way(&frame, at),
            solid: None,
            over: None,
            looked: 0,
        }
    }

    /// Looks at shape `s`, picked as `id`; for a model without one, at what in it is picked. `text` is picked in the box
    /// round its letters.
    pub(super) fn look(&mut self, frame: &Frame3d, id: Option<u64>, s: &Shaped, text: bool) {
        let Some(id) = id else {
            if let Piece::Model(p) = &s.piece
                && !p.model.picks.is_empty()
                && let Some(frame) = into(frame, s)
            {
                for p in &p.model.picks {
                    self.look(&frame, p.id, &p.shape, p.text);
                }
            }
            return;
        };
        self.looked += 1;
        match self.hit(frame, s, text) {
            Some(Hit::Solid(far)) if self.solid.is_none_or(|(.., had)| far <= had) => {
                self.solid = Some((id, self.looked, far));
            }
            Some(Hit::Over) => self.over = Some((id, self.looked)),
            _ => {}
        }
    }

    /// What's picked: what's over the solids unless the nearest of them was recorded after it.
    pub(super) fn pick(&self) -> Option<u64> {
        match (self.solid, self.over) {
            (Some((_, solid, _)), Some((id, over))) if over > solid => Some(id),
            (Some((id, ..)), _) | (None, Some((id, _))) => Some(id),
            (None, None) => None,
        }
    }

    /// Whether the point is on `s` as `frame` draws it.
    fn hit(&self, frame: &Frame3d, s: &Shaped, text: bool) -> Option<Hit> {
        let solid = match &s.piece {
            Piece::Round(i) => self.round(frame, i),
            Piece::Block(i) => self.block(frame, i),
            Piece::Mesh(m) => mesh_hit(frame, m, self.at),
            Piece::Model(p) => return self.model(&into(frame, s)?, &p.model),
            Piece::None => None,
        };
        let over = || s.chunk.as_ref().is_some_and(|c| self.chunk(frame, c, text));
        solid.map(Hit::Solid).or_else(|| over().then_some(Hit::Over))
    }

    /// Whether the point is on anything of model `m`, placed as `frame` is.
    fn model(&self, frame: &Frame3d, m: &ModelPieces) -> Option<Hit> {
        let nested = (m.models.iter())
            .filter_map(|p| self.model(&placed(frame, &p.model, &p.place)?, &p.model))
            .fold((None, false), |(near, over), hit| match hit {
                Hit::Solid(z) => (nearer(near, Some(z)), over),
                Hit::Over => (near, true),
            });
        let rounds = m.rounds.iter().map(|i| self.round(frame, i)).fold(None, nearer);
        let blocks = m.blocks.iter().map(|i| self.block(frame, i)).fold(None, nearer);
        let solid = [rounds, blocks, mesh_hit(frame, &m.mesh, self.at)]
            .into_iter()
            .fold(nested.0, nearer);
        let over = || nested.1 || self.chunk(frame, &m.flat, false);
        solid.map(Hit::Solid).or_else(|| over().then_some(Hit::Over))
    }

    fn chunk(&self, frame: &Frame3d, c: &Chunk, text: bool) -> bool {
        hits_chunk(frame, c, self.at, self.slop, false) || (text && hits_chunk(frame, c, self.at, self.slop, true))
    }

    /// How deep in the view the point `t` along the ray is.
    fn deep(&self, frame: &Frame3d, t: f32) -> f32 {
        t * dot(self.ray, frame.forward)
    }

    /// How deep the ray meets the sphere or capsule `i` ([`ROUND_FLOATS`]).
    fn round(&self, frame: &Frame3d, i: &[f32; ROUND_FLOATS]) -> Option<f32> {
        let (a, b) = ([i[0], i[1], i[2]], [i[4], i[5], i[6]]);
        if i[7] == 0.0 {
            // In the model's own space, where it's round however it's stretched.
            let [eye, d] = frame.place.unplaced(frame.eye, self.ray)?;
            let l = dot(d, d).sqrt();
            let t = rod_hit(scale(d, 1.0 / l), sub(a, eye), sub(b, eye), i[3])?;
            return (i[3] > 0.0).then(|| self.deep(frame, t / l));
        }
        let (a, b) = (sub(frame.place.put(a), frame.eye), sub(frame.place.put(b), frame.eye));
        let z = (dot(a, frame.forward) + dot(b, frame.forward)) / 2.0;
        let r = frame.units(i[3], i[7], z);
        let t = rod_hit(self.ray, a, b, r).filter(|_| r > 0.0)?;
        Some(self.deep(frame, t))
    }

    /// How deep the ray meets the block `i` ([`BLOCK_FLOATS`]).
    fn block(&self, frame: &Frame3d, i: &[f32; BLOCK_FLOATS]) -> Option<f32> {
        let [eye, d] = frame.place.unplaced(frame.eye, self.ray)?;
        Some(self.deep(frame, block_hit(eye, i, d)?))
    }
}

/// The nearer of two depths.
fn nearer(a: Option<f32>, b: Option<f32>) -> Option<f32> {
    match (a, b) {
        (Some(a), Some(b)) => Some(a.min(b)),
        _ => a.or(b),
    }
}

/// `frame` drawing what's in model `m` placed by `place`: `None` where it can't be seen.
fn placed(frame: &Frame3d, m: &ModelPieces, place: &Placement) -> Option<Frame3d> {
    let place = frame.place.then(place);
    (place.valid() && frame.sees(place.bounds(m.bounds), m.px)).then(|| frame.placed(place))
}

/// [`placed`] for shape `s`, a model.
fn into(frame: &Frame3d, s: &Shaped) -> Option<Frame3d> {
    match &s.piece {
        Piece::Model(p) => placed(frame, &p.model, &p.place),
        _ => None,
    }
}

/// How deep point `at` of the image is on the nearest of mesh `m`'s triangles wholly in front of the near plane.
fn mesh_hit(frame: &Frame3d, m: &MeshPiece, at: [f32; 2]) -> Option<f32> {
    let point = |i: u32| {
        let v = &m.verts[i as usize];
        let q = frame.view(frame.place.put([0, 1, 2].map(|k| f32::from_bits(v[k]))));
        (q[2] >= frame.near).then(|| (frame.screen(q), q[2]))
    };
    let hit = |t: &[u32; 3]| {
        let [Some(a), Some(b), Some(c)] = t.map(point) else {
            return None;
        };
        let side = |p: [f32; 2], q: [f32; 2]| (q[0] - p[0]) * (at[1] - p[1]) - (q[1] - p[1]) * (at[0] - p[0]);
        // How near each corner the point is.
        let s = [side(b.0, c.0), side(c.0, a.0), side(a.0, b.0)];
        let sum: f32 = s.iter().sum();
        let within = s.iter().all(|&v| v >= 0.0) || s.iter().all(|&v| v <= 0.0);
        (within && sum != 0.0).then(|| sum / (s[0] / a.1 + s[1] / b.1 + s[2] / c.1))
    };
    m.index.as_chunks::<3>().0.iter().map(hit).fold(None, nearer)
}

/// How far along unit ray `d` from the origin the ball round `c`, radius `r`, is ahead of it.
fn ball_hit(d: Vec3, c: Vec3, r: f32) -> Option<f32> {
    let b = dot(d, c);
    let k = dot(c, c) - r * r;
    (k > 0.0 && b > 0.0 && b * b >= k).then(|| b - (b * b - k).sqrt())
}

/// How far along unit ray `d` from the origin the capsule from `a` to `b`, radius `r`, is ahead of it.
fn rod_hit(d: Vec3, a: Vec3, b: Vec3, r: f32) -> Option<f32> {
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
                return Some(t);
            }
        }
    }
    nearer(ball_hit(d, a, r), ball_hit(d, b, r))
}

/// How many times `d` from `eye` the block `i` ([`BLOCK_FLOATS`]) is ahead of it: by the planes bounding it in its own
/// coordinates (each half side one unit), up and deep within ±1 and across within the sides that narrow toward the top.
fn block_hit(eye: Vec3, i: &[f32; BLOCK_FLOATS], d: Vec3) -> Option<f32> {
    let c = sub([i[0], i[1], i[2]], eye);
    let axes = [4, 8, 12].map(|k| [i[k], i[k + 1], i[k + 2]]);
    let mut inv = [[0.0; 3]; 3];
    for (k, a) in axes.iter().enumerate() {
        let l = dot(*a, *a);
        if !(l > 0.0 && l.is_finite()) {
            return None;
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
                return None;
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
    (near > 0.0 && near <= far).then_some(near)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ray_meets_a_ball_and_a_rod_where_their_surfaces_are() {
        let d = [0.0, 0.0, 1.0];
        assert!(ball_hit(d, [0.0, 0.0, 5.0], 1.0).is_some());
        assert!(ball_hit(d, [0.9, 0.0, 5.0], 1.0).is_some());
        assert!(ball_hit(d, [1.1, 0.0, 5.0], 1.0).is_none());
        assert!(ball_hit(d, [0.0, 0.0, -5.0], 1.0).is_none(), "behind the eye");
        assert!(rod_hit(d, [-3.0, 0.0, 5.0], [3.0, 0.0, 5.0], 0.5).is_some());
        assert!(
            rod_hit(d, [0.3, 0.0, 5.0], [3.0, 0.0, 5.0], 0.5).is_some(),
            "its rounded end"
        );
        assert!(rod_hit(d, [0.6, 0.0, 5.0], [3.0, 0.0, 5.0], 0.5).is_none());
    }
}
