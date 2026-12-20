//! Solids drawn with depth: a 3D view's spheres, capsules and blocks, each sample of each pixel hit by a ray from the eye
//! and shaded where it meets the nearest one, so solids hide each other right in any order and where they cross.
//!
//! Both renderers draw a view's [`Solids`] the same way: into an image twice the size on each axis of the part of
//! the view they can cover ([`Solids::cover`]), one texel a sample (four a pixel, on a 2x2 grid), each texel the
//! nearest solid's lit color or nothing; the image is then drawn over that part, halved, as any image is, so each
//! pixel is its four samples' mean ([`Solids::cmd`]). Its pixels are drawn here the first time they're asked for ([`Drawn`]); a GPU renderer
//! that knows solids can draw its texture instead, with the same math (`ruin::render`'s solids.wgsl), and one that
//! doesn't uploads these.

use std::sync::Arc;

use crate::image::{Drawn, Image};

use super::Vec3;
use crate::paint::vector::Point;
use crate::paint::{Cmd, RRect, Rect, Tile};

/// Samples a pixel takes on each axis.
pub const SAMPLES: u32 = 2;

/// The longest side, in pixels, of the image a view's solids are drawn into; a bigger view's is drawn at that
/// size and stretched.
pub const MAX_SIDE: u32 = 2048;

/// What's lit by no light at all.
pub const AMBIENT: f32 = 0.3;
/// The highlight's strength and tightness.
pub const SHINE: f32 = 0.5;
pub const SHININESS: i32 = 32;

/// The steps, in pixels, the part of a view its solids cover grows by, so that its image keeps its size while
/// they move a little, and a renderer can draw them into the texture it drew the last frame's into.
pub const COVER_STEP: f32 = 32.0;

/// Where the keys of solids' textures start: a host's own textures' keys are below it.
pub const KEY_BASE: u64 = 1 << 63;

/// A view's solids, as both renderers draw them ([module docs](self)).
#[derive(Clone, Debug, PartialEq)]
pub struct Solids {
    /// Which view it is, the same from frame to frame, so a renderer can keep what it drew it into.
    pub id: u64,
    /// The view's content box, in the list's coordinates.
    pub rect: Rect,
    /// The part of it the solids can cover, grown to whole [`COVER_STEP`]s from its corner: their image's.
    pub cover: Rect,
    /// Pixels a unit at depth 1 covers: a page point `(x, y)` looks along `((x - cx) / f, -(y - cy) / f, 1)`
    /// from the eye, in the camera's coordinates (x right, y up, z ahead), `(cx, cy)` being `center`.
    pub focal: f32,
    pub center: Point,
    /// What they are, in no particular order: where two cover the same sample, the nearer is drawn (the one
    /// first here, at the same distance).
    pub items: Vec<Solid>,
}

/// A sphere (both ends the same), a capsule or a block, in the camera's coordinates, as [`Solids`] holds them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Solid {
    /// A sphere's center twice, a capsule's ends, or a block's center twice.
    pub ends: [Vec3; 2],
    /// A block's half sides, when it's one: its radius and outline are then 0.
    pub block: Option<Block>,
    pub radius: f32,
    /// Its fill: sRGB, straight alpha.
    pub color: [f32; 4],
    /// Toward the light, a unit vector in the camera's coordinates.
    pub light: Vec3,
    /// A sphere's outline: its width in scene units (at its center's depth) and its color, sRGB, straight alpha.
    /// Zero wide for none. Half of it lies outside the sphere, as a stroke's does.
    pub outline: f32,
    pub outline_color: [f32; 4],
}

/// A block's shape round its center: three half sides square to each other (across, up and deep), and how far
/// its top narrows across, from 0 (a box) to 1 (a ridge, as a gable roof's).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Block {
    pub axes: [Vec3; 3],
    pub taper: f32,
}

impl Block {
    /// Its corners round `center`: the bottom's four, then the top's (the same two where it's a ridge).
    pub fn corners(&self, center: Vec3) -> [Vec3; 8] {
        let top = 1.0 - self.taper;
        let [u, v, w] = self.axes;
        std::array::from_fn(|i| {
            let (x, y, z) = (
                [-1.0, 1.0, 1.0, -1.0][i % 4],
                if i < 4 { -1.0 } else { 1.0 },
                [-1.0, -1.0, 1.0, 1.0][i % 4],
            );
            let x = if i < 4 { x } else { x * top };
            [0, 1, 2].map(|k| center[k] + u[k] * x + v[k] * y + w[k] * z)
        })
    }
}

/// The image's pixel box: whole pixels round `rect`, and its size in texels.
fn grid(rect: Rect) -> ([f32; 4], (u32, u32)) {
    let (x0, y0) = (rect.x.floor(), rect.y.floor());
    let (x1, y1) = ((rect.x + rect.w).ceil(), (rect.y + rect.h).ceil());
    let side = |n: f32| ((n.max(1.0) as u32) * SAMPLES).min(MAX_SIDE);
    ([x0, y0, x1, y1], (side(x1 - x0), side(y1 - y0)))
}

impl Solids {
    pub fn new(id: u64, rect: Rect, focal: f32, center: Point, items: Vec<Solid>) -> Solids {
        let mut solids = Solids {
            id,
            rect,
            cover: rect,
            focal,
            center,
            items,
        };
        solids.cover = solids.covered();
        solids
    }

    /// The part of the view the solids can cover: the box round their corners as the eye sees them, grown to
    /// whole steps from the view's corner and kept inside it. Empty for none.
    fn covered(&self) -> Rect {
        let mut b = [f32::INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY];
        for s in &self.items {
            if let Some(p) = self.page_box(s) {
                b = [b[0].min(p[0]), b[1].min(p[1]), b[2].max(p[2]), b[3].max(p[3])];
            }
        }
        let r = self.rect;
        let (x0, y0) = (r.x.floor(), r.y.floor());
        let down = |v: f32, o: f32| o + ((v - o) / COVER_STEP).floor() * COVER_STEP;
        let up = |v: f32, o: f32| o + ((v - o) / COVER_STEP).ceil() * COVER_STEP;
        let l = down(b[0], x0).max(r.x);
        let t = down(b[1], y0).max(r.y);
        let right = up(b[2], x0).min(r.x + r.w);
        let bottom = up(b[3], y0).min(r.y + r.h);
        if !(right > l && bottom > t) {
            return Rect {
                x: r.x,
                y: r.y,
                w: 0.0,
                h: 0.0,
            };
        }
        Rect {
            x: l,
            y: t,
            w: right - l,
            h: bottom - t,
        }
    }

    /// The solids `image` draws, for one [`Solids::cmd`] made.
    pub fn of(image: &Image) -> Option<&Solids> {
        (image.drawer()?.as_ref() as &dyn std::any::Any).downcast_ref()
    }

    /// The same solids with the list's coordinates scaled by `s` (see [`crate::paint::DisplayList::scaled`]).
    pub fn scaled(&self, s: f32) -> Solids {
        let times = |r: Rect| Rect {
            x: r.x * s,
            y: r.y * s,
            w: r.w * s,
            h: r.h * s,
        };
        Solids {
            id: self.id,
            rect: times(self.rect),
            cover: times(self.cover),
            focal: self.focal * s,
            center: [self.center[0] * s, self.center[1] * s],
            items: self.items.clone(),
        }
    }

    /// The image's size in texels: twice the whole pixels they cover on each axis, held to [`MAX_SIDE`].
    pub fn size(&self) -> (u32, u32) {
        grid(self.cover).1
    }

    /// Where the image is drawn: its tile over the whole pixels they cover, and the part of the view it shows in.
    pub fn placement(&self) -> (Tile, RRect) {
        let ([x0, y0, x1, y1], _) = grid(self.cover);
        let tile = Tile {
            origin: [x0, y0],
            size: [x1 - x0, y1 - y0],
            repeat: [false; 2],
            gap: [0.0; 2],
        };
        (tile, RRect::new(self.cover, [0.0; 4]))
    }

    /// The image's corner in the list's coordinates, and the list pixels a texel covers on each axis.
    pub fn texels(&self) -> ([f32; 2], [f32; 2]) {
        let ([x0, y0, x1, y1], (w, h)) = grid(self.cover);
        ([x0, y0], [(x1 - x0) / w as f32, (y1 - y0) / h as f32])
    }

    /// The ray from the eye through texel `(i, j)`'s center, in the camera's coordinates, not unit length.
    pub fn ray(&self, i: u32, j: u32) -> Vec3 {
        let ([x0, y0, x1, y1], (w, h)) = grid(self.cover);
        let x = x0 + (i as f32 + 0.5) * (x1 - x0) / w as f32;
        let y = y0 + (j as f32 + 0.5) * (y1 - y0) / h as f32;
        [
            (x - self.center[0]) / self.focal,
            -(y - self.center[1]) / self.focal,
            1.0,
        ]
    }

    /// Their image's texture key: [`KEY_BASE`] and the view's id.
    pub fn key(&self) -> u64 {
        KEY_BASE | self.id
    }

    /// The command that draws them: their image, its pixels drawn the first time they're asked for, smoothly
    /// halved over the view's content box. `None` for no solids.
    pub fn cmd(self) -> Option<Cmd> {
        if self.items.is_empty() || self.cover.w <= 0.0 || self.cover.h <= 0.0 {
            return None;
        }
        let (w, h) = self.size();
        let (tile, shape) = self.placement();
        let key = self.key();
        let image = Image::drawn(w, h, key, Arc::new(self)).ok()?;
        Some(Cmd::Image {
            image: Arc::new(image),
            region: [0, 0, w, h],
            tint: [255; 4],
            tile,
            shape,
            filter: crate::paint::ImageFilter::Smooth,
            joins: [false; 4],
        })
    }

    /// Their pixels in their image: premultiplied sRGB, a texel a sample.
    pub fn pixels(&self) -> Vec<u8> {
        let (w, h) = self.size();
        let mut depth = vec![f32::INFINITY; (w * h) as usize];
        let mut px = vec![0u8; (w * h * 4) as usize];
        for s in &self.items {
            let Some([i0, j0, i1, j1]) = self.bounds(s, (w, h)) else {
                continue;
            };
            for j in j0..j1 {
                for i in i0..i1 {
                    let at = (j * w + i) as usize;
                    let Some((t, color)) = s.sample(self.ray(i, j)) else {
                        continue;
                    };
                    if t < depth[at] {
                        depth[at] = t;
                        px[at * 4..at * 4 + 4].copy_from_slice(&color);
                    }
                }
            }
        }
        px
    }

    /// The texels each solid's quad covers on the GPU, as its bounds give them: what its fragment
    /// stage shades, the ray tested at each.
    pub fn quad_texels(&self) -> u64 {
        let size = self.size();
        let area = |[i0, j0, i1, j1]: [u32; 4]| u64::from(i1 - i0) * u64::from(j1 - j0);
        self.items.iter().filter_map(|s| self.bounds(s, size)).map(area).sum()
    }

    /// The texels solid `s` can cover: its box's corners seen from the eye. `None` for one reaching behind the
    /// eye's plane (a solid is drawn whole or not at all), or covering none.
    fn bounds(&self, s: &Solid, (w, h): (u32, u32)) -> Option<[u32; 4]> {
        let p = self.page_box(s)?;
        let ([x0, y0, x1, y1], _) = grid(self.cover);
        let (sx, sy) = (w as f32 / (x1 - x0), h as f32 / (y1 - y0));
        let b = [(p[0] - x0) * sx, (p[1] - y0) * sy, (p[2] - x0) * sx, (p[3] - y0) * sy];
        let clamp = |v: f32, n: u32| v.clamp(0.0, n as f32) as u32;
        let out = [
            clamp(b[0].floor(), w),
            clamp(b[1].floor(), h),
            clamp(b[2].ceil() + 1.0, w),
            clamp(b[3].ceil() + 1.0, h),
        ];
        (out[0] < out[2] && out[1] < out[3]).then_some(out)
    }

    /// The box in the list's coordinates round solid `s`'s box's corners seen from the eye. `None` for one
    /// reaching behind the eye's plane.
    fn page_box(&self, s: &Solid) -> Option<[f32; 4]> {
        let corners = match s.block {
            Some(b) => b.corners(s.ends[0]),
            None => {
                let r = s.radius + s.outline / 2.0;
                if !r.is_finite() {
                    return None;
                }
                let lo = [0, 1, 2].map(|k| s.ends[0][k].min(s.ends[1][k]) - r);
                let hi = [0, 1, 2].map(|k| s.ends[0][k].max(s.ends[1][k]) + r);
                std::array::from_fn(|c| [0, 1, 2].map(|k| if c >> k & 1 == 0 { lo[k] } else { hi[k] }))
            }
        };
        if corners.iter().any(|q| q[2].is_nan() || q[2] <= 0.0) {
            return None;
        }
        let mut b = [f32::INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY];
        for q in corners {
            let x = self.center[0] + self.focal * q[0] / q[2];
            let y = self.center[1] - self.focal * q[1] / q[2];
            b = [b[0].min(x), b[1].min(y), b[2].max(x), b[3].max(y)];
        }
        b.iter().all(|v| v.is_finite()).then_some(b)
    }
}

impl Drawn for Solids {
    fn draw(&self, _: u32, _: u32) -> Vec<u8> {
        self.pixels()
    }
}

fn sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot(a: Vec3, b: Vec3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn scale(a: Vec3, s: f32) -> Vec3 {
    [a[0] * s, a[1] * s, a[2] * s]
}

fn unit(a: Vec3) -> Vec3 {
    let l = dot(a, a).sqrt();
    if l > 0.0 { scale(a, 1.0 / l) } else { a }
}

/// Where unit ray `d` from the eye first meets the ball round `c`, radius `r`, as its distance; `None` when it
/// misses or the eye is inside.
pub fn ball_hit(d: Vec3, c: Vec3, r: f32) -> Option<f32> {
    let b = dot(d, c);
    let k = dot(c, c) - r * r;
    let h = b * b - k;
    (k > 0.0 && h >= 0.0).then(|| b - h.sqrt())
}

/// Where unit ray `d` from the eye first meets the capsule from `a` to `b`, radius `r`.
pub fn rod_hit(d: Vec3, a: Vec3, b: Vec3, r: f32) -> Option<f32> {
    let ba = sub(b, a);
    let oa = scale(a, -1.0);
    let baba = dot(ba, ba);
    let bard = dot(ba, d);
    let baoa = dot(ba, oa);
    let k2 = baba - bard * bard;
    let k1 = baba * dot(d, oa) - baoa * bard;
    let k0 = baba * dot(oa, oa) - baoa * baoa - r * r * baba;
    let h = k1 * k1 - k2 * k0;
    if h < 0.0 {
        return None;
    }
    if k2 > 1e-6 * baba {
        let t = (-k1 - h.sqrt()) / k2;
        let y = baoa + t * bard;
        if y > 0.0 && y < baba {
            return Some(t);
        }
    }
    match [a, b].map(|e| ball_hit(d, e, r)) {
        [Some(x), Some(y)] => Some(x.min(y)),
        [x, y] => x.or(y),
    }
}

/// Where unit ray `d` from the eye first meets the block round `c` (`block`'s shape), as its distance and the
/// unit normal of the face it meets there; `None` when it misses or the eye is inside. The block is the
/// planes bounding it in its own coordinates (each half side one unit): up and deep within ±1, and across within
/// the sides that narrow toward the top. Ported in solids.wgsl `block_hit`.
pub fn block_hit(d: Vec3, c: Vec3, block: &Block) -> Option<(f32, Vec3)> {
    let axes = block.axes;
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
    let s = block.taper / 2.0;
    let planes: [(Vec3, f32); 6] = [
        ([0.0, -1.0, 0.0], 1.0),
        ([0.0, 1.0, 0.0], 1.0),
        ([0.0, 0.0, -1.0], 1.0),
        ([0.0, 0.0, 1.0], 1.0),
        ([1.0, s, 0.0], 1.0 - s),
        ([-1.0, s, 0.0], 1.0 - s),
    ];
    let (mut near, mut far, mut face) = (f32::NEG_INFINITY, f32::INFINITY, [0.0; 3]);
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
            if t > near {
                near = t;
                face = n;
            }
        } else {
            far = far.min(t);
        }
    }
    if !(near > 0.0 && near <= far) {
        return None;
    }
    let n = [0, 1, 2].map(|k| inv[0][k] * face[0] + inv[1][k] * face[1] + inv[2][k] * face[2]);
    Some((near, unit(n)))
}

impl Solid {
    /// What ray `ray` (from the eye, any length) meets of it: the distance along the unit ray, and the color
    /// there, premultiplied sRGB in 255ths. Ported in solids.wgsl `sample`.
    pub fn sample(&self, ray: Vec3) -> Option<(f32, [u8; 4])> {
        let d = unit(ray);
        if let Some(block) = &self.block {
            let (t, n) = block_hit(d, self.ends[0], block)?;
            return Some((t, premultiplied(lit(self.color, n, self.light, scale(d, -1.0)))));
        }
        let [a, b] = self.ends;
        let sphere = a == b;
        let outer = self.radius + self.outline / 2.0;
        let t = if sphere {
            ball_hit(d, a, outer)?
        } else {
            rod_hit(d, a, b, self.radius)?
        };
        // The outline: the ray passes the center within half its width of the outline.
        let ring = if sphere && self.outline > 0.0 {
            let along = dot(d, a);
            let off = dot(a, a) - along * along;
            let inner = self.radius - self.outline / 2.0;
            off > inner * inner.abs()
        } else {
            false
        };
        if ring {
            return Some((t, premultiplied(self.outline_color)));
        }
        let t = if sphere && self.outline > 0.0 {
            ball_hit(d, a, self.radius).unwrap_or(t)
        } else {
            t
        };
        let p = scale(d, t);
        let ba = sub(b, a);
        let baba = dot(ba, ba);
        let k = if baba > 0.0 {
            (dot(sub(p, a), ba) / baba).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let n = unit(sub(p, [a[0] + ba[0] * k, a[1] + ba[1] * k, a[2] + ba[2] * k]));
        Some((t, premultiplied(lit(self.color, n, self.light, scale(d, -1.0)))))
    }
}

/// `base` (straight alpha) at a surface with normal `n`, lit from `l`, seen from `v` (all unit): ambient,
/// Lambert and a Blinn highlight. Ported in solids.wgsl `lit`.
pub fn lit(base: [f32; 4], n: Vec3, l: Vec3, v: Vec3) -> [f32; 4] {
    let diffuse = dot(n, l).max(0.0);
    let half = [l[0] + v[0], l[1] + v[1], l[2] + v[2]];
    let hl = dot(half, half).sqrt();
    let spec = if diffuse > 0.0 && hl > 0.0 {
        SHINE * (dot(n, half) / hl).max(0.0).powi(SHININESS)
    } else {
        0.0
    };
    let k = AMBIENT + (1.0 - AMBIENT) * diffuse;
    let c = |x: f32| (x * k + spec).clamp(0.0, 1.0);
    [c(base[0]), c(base[1]), c(base[2]), base[3]]
}

fn premultiplied(c: [f32; 4]) -> [u8; 4] {
    let a = c[3].clamp(0.0, 1.0);
    let q = |v: f32| (v * 255.0 + 0.5).clamp(0.0, 255.0) as u8;
    [q(c[0] * a), q(c[1] * a), q(c[2] * a), q(a)]
}

#[cfg(test)]
mod tests;
