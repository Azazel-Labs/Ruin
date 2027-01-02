//! A 3D view drawn as an image: its shapes' pieces ([`super::piece`]) through its camera, over the part of its content box
//! it can cover. The view paints one [`Cmd::Image`] whose pixels are drawn the first time they're asked for
//! ([`Drawn`]): by the CPU rasterizer (`raster`), or by a GPU renderer that knows [`Render3d`] and draws
//! its texture itself, with depth and MSAA (the render module's `view3d.wgsl`). A camera move paints that command again
//! with the same pieces: nothing is projected or rebuilt on the CPU.

use std::sync::Arc;

use crate::image::{Drawn, Image};

use super::piece::{Pieces, cross, dot, sub, unit};
use super::{Camera, Placement, Vec3};
use crate::paint::{Cmd, RRect, Rect, Tile};

/// The longest side, in pixels, of a view's image; a bigger view's is drawn at that size and stretched.
pub const MAX_SIDE: u32 = 4096;

/// Where the keys of 3D views' textures start: a host's own textures' keys are below it.
pub const KEY_BASE: u64 = 1 << 63;
/// The grid, in CSS pixels, an image's cover is grown out to ([`Render3d`]).
pub const COVER_STEP: f32 = 128.0;

/// What's lit by no light at all.
pub const AMBIENT: f32 = 0.3;
/// The highlight's strength and tightness.
pub const SHINE: f32 = 0.5;
pub const SHININESS: i32 = 32;

/// A 3D view's pieces through its camera, as both renderers draw it ([module docs](self)).
#[derive(Clone, Debug)]
pub struct Render3d {
    /// Which view it is, the same from frame to frame.
    pub id: u64,
    pub pieces: Arc<Pieces>,
    pub camera: Camera,
    /// The view's content box, in the list's coordinates.
    pub rect: Rect,
    /// The whole pixels drawn: left, top, right, bottom, in the list's coordinates.
    pub cover: [f32; 4],
    /// The list's pixels a CSS pixel: what lengths in pixels are multiplied by.
    pub scale: f32,
    /// Samples a pixel: 1, 2, 4 or 8 (see [`super::View3d::set_samples`]).
    pub samples: u8,
}

/// Equal when they draw the same: their pieces compared by hash.
impl PartialEq for Render3d {
    fn eq(&self, o: &Render3d) -> bool {
        self.id == o.id
            && self.camera == o.camera
            && self.rect == o.rect
            && self.cover == o.cover
            && self.scale == o.scale
            && self.samples == o.samples
            && (Arc::ptr_eq(&self.pieces, &o.pieces) || self.pieces.list == o.pieces.list)
    }
}

/// The camera through which a view is drawn into its image: the eye and its axes in the scene, and how the
/// camera's coordinates fall on the image's pixels. What the vertex stage of both renderers takes.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Frame3d {
    pub eye: Vec3,
    pub right: Vec3,
    pub up: Vec3,
    pub forward: Vec3,
    /// Image pixels a scene unit at depth 1 covers, or for an orthographic camera at any.
    pub focal: f32,
    pub near: f32,
    /// How deep past the near plane an orthographic camera sees, in scene units; 0 for a perspective one.
    pub range: f32,
    /// The view's content height in image pixels, for lengths that are a share of it.
    pub height: f32,
    /// Image pixels a CSS pixel.
    pub px: f32,
    /// Where the camera's axis meets the image, in its pixels.
    pub center: [f32; 2],
    /// The image's size in pixels.
    pub size: (u32, u32),
    /// Where what's drawn through it is placed: a model's ([`super::Model3d`]), or as it was recorded.
    pub place: Placement,
}

/// The floats of [`Frame3d::uniforms`].
pub const UNIFORM_FLOATS: usize = 40;

/// Which of them is [`Frame3d::range`].
pub const RANGE: usize = 31;

/// An orthographic camera's depths go evenly from 1 at its near plane to 0 a [`Frame3d::range`] past it: how much of that
/// is a hair, as [`super::flat::DEPTH_BIAS`] of a distance is in perspective. Eight steps of a 32-bit depth near 1.
pub const EVEN_BIAS: f32 = 5e-7;

/// How many times its height an orthographic camera sees past its target, at least.
const SEES: f32 = 1000.0;

impl Frame3d {
    /// The camera's axes: `None` for one that can't draw.
    pub fn axes(camera: &Camera) -> Option<[Vec3; 3]> {
        if !camera.valid() {
            return None;
        }
        let forward = unit(sub(camera.target, camera.eye))?;
        let right = unit(cross(forward, camera.up))
            .or_else(|| unit(cross(forward, [0.0, 0.0, -1.0])))
            .or_else(|| unit(cross(forward, [1.0, 0.0, 0.0])))?;
        Some([right, cross(right, forward), forward])
    }

    /// `camera` seen in content box `rect` on an image over `cover` (both in the list's coordinates), `k` of
    /// its pixels a list pixel and `px` a CSS pixel; `None` for a camera that can't draw.
    pub fn over(camera: &Camera, rect: Rect, cover: [f32; 4], px: f32, k: f32) -> Option<Frame3d> {
        let [right, up, forward] = Frame3d::axes(camera)?;
        let r = rect;
        let (focal, range) = match camera.height {
            Some(h) => (r.h / h * k, SEES * h + 2.0 * super::len(sub(camera.target, camera.eye))),
            None => (r.h / 2.0 / (camera.fov_deg.to_radians() / 2.0).tan() * k, 0.0),
        };
        Some(Frame3d {
            eye: camera.eye,
            right,
            up,
            forward,
            focal,
            near: camera.near,
            range,
            height: r.h * k,
            px,
            center: [(r.x + r.w / 2.0 - cover[0]) * k, (r.y + r.h / 2.0 - cover[1]) * k],
            size: (
                ((cover[2] - cover[0]) * k).round().max(1.0) as u32,
                ((cover[3] - cover[1]) * k).round().max(1.0) as u32,
            ),
            place: Placement::HERE,
        })
    }

    /// Seen through it, what's placed by `place`.
    pub fn placed(&self, place: Placement) -> Frame3d {
        Frame3d { place, ..*self }
    }

    /// Scene point `p` in the camera's coordinates: x right, y up, z its depth ahead.
    pub fn view(&self, p: Vec3) -> Vec3 {
        let d = sub(p, self.eye);
        [dot(d, self.right), dot(d, self.up), dot(d, self.forward)]
    }

    /// Whether the camera is orthographic.
    pub fn even(&self) -> bool {
        self.range > 0.0
    }

    /// What a point at depth `z` is divided by to fall on the image: its depth, or nothing in an orthographic view.
    pub fn divisor(&self, z: f32) -> f32 {
        if self.even() { 1.0 } else { z }
    }

    /// What tells which of two points is in front, for one at depth `z`: greater nearer, and even over a flat triangle's
    /// place on the image. 1 / `z`, or in an orthographic view 1 at the near plane and 0 a [`Frame3d::range`] past it.
    pub fn nearness(&self, z: f32) -> f32 {
        if self.even() {
            1.0 - (z - self.near) / self.range
        } else {
            1.0 / z
        }
    }

    /// The depth whose [`Frame3d::nearness`] is `n`.
    pub fn depth(&self, n: f32) -> f32 {
        if self.even() {
            self.near + (1.0 - n) * self.range
        } else {
            1.0 / n
        }
    }

    /// Nearness `n` a hair nearer, or with `by` -1 a hair farther: so that what lies on a surface isn't hidden by it.
    pub fn nudged(&self, n: f32, by: f32) -> f32 {
        if self.even() {
            n + by * EVEN_BIAS
        } else {
            n * (1.0 + by * super::flat::DEPTH_BIAS)
        }
    }

    /// The way from scene point `p` to the eye, or in an orthographic view to where it's seen from. Not a unit long.
    pub fn toward_eye(&self, p: Vec3) -> Vec3 {
        if self.even() {
            self.forward.map(|v| -v)
        } else {
            sub(self.eye, p)
        }
    }

    /// The ray through point `at` of the image: where it leaves from, at the eye or in an orthographic view beside it, and
    /// its way, a unit long.
    pub fn ray(&self, at: [f32; 2]) -> [Vec3; 2] {
        let x = (at[0] - self.center[0]) / self.focal;
        let y = (self.center[1] - at[1]) / self.focal;
        let across = |v: Vec3| [0, 1, 2].map(|k| v[k] + self.right[k] * x + self.up[k] * y);
        if self.even() {
            return [across(self.eye), self.forward];
        }
        let d = across(self.forward);
        let l = dot(d, d).sqrt();
        [self.eye, d.map(|v| v / l)]
    }

    /// Whether any of the box `bounds` (least and greatest corners), grown by `px` CSS pixels, may be on the image:
    /// false only for one wholly off one side of it or behind the eye.
    pub fn sees(&self, [lo, hi]: [Vec3; 2], px: f32) -> bool {
        if lo[0] > hi[0] {
            return false;
        }
        let reach = px * self.px + 1.0;
        let (w, h) = (self.size.0 as f32, self.size.1 as f32);
        // How far inside each side a point at depth `z` is, in pixels times what divides them, so it's right behind the eye.
        let (mut left, mut right, mut top, mut bottom, mut ahead) = (false, false, false, false, false);
        for c in 0..8 {
            let q = self.view([0, 1, 2].map(|k| if c >> k & 1 == 0 { lo[k] } else { hi[k] }));
            let (x, y) = (self.focal * q[0], self.focal * q[1]);
            let d = self.divisor(q[2]);
            let grow = reach * self.divisor(q[2].max(self.near));
            left |= self.center[0] * d + x + grow >= 0.0;
            right |= (w - self.center[0]) * d - x + grow >= 0.0;
            top |= self.center[1] * d - y + grow >= 0.0;
            bottom |= (h - self.center[1]) * d + y + grow >= 0.0;
            ahead |= q[2] >= self.near;
        }
        left && right && top && bottom && ahead
    }

    /// A point in the camera's coordinates on the image, in its pixels (y down).
    pub fn screen(&self, q: Vec3) -> [f32; 2] {
        let d = self.divisor(q[2]);
        [
            self.center[0] + self.focal * q[0] / d,
            self.center[1] - self.focal * q[1] / d,
        ]
    }

    /// Image pixels a scene unit covers at depth `z`.
    pub fn px_per_unit(&self, z: f32) -> f32 {
        self.focal / self.divisor(z.max(self.near))
    }

    /// A length given as a value and a unit (0 scene units, 1 pixels, 2 a share of the view's height) in scene
    /// units at depth `z`.
    pub fn units(&self, value: f32, unit: f32, z: f32) -> f32 {
        let px = if unit == 1.0 {
            value * self.px
        } else if unit == 2.0 {
            value * self.height
        } else {
            return value;
        };
        px / self.px_per_unit(z)
    }

    /// What the shaders take as uniforms: `eye, near, right, focal, up, height, forward, px, center, size`, and
    /// where it's placed ([`Placement`]'s floats, with `range` in one that's spare).
    pub fn uniforms(&self) -> [f32; UNIFORM_FLOATS] {
        let [e, r, u, f] = [self.eye, self.right, self.up, self.forward];
        let camera = [
            e[0],
            e[1],
            e[2],
            self.near,
            r[0],
            r[1],
            r[2],
            self.focal,
            u[0],
            u[1],
            u[2],
            self.height,
            f[0],
            f[1],
            f[2],
            self.px,
            self.center[0],
            self.center[1],
            self.size.0 as f32,
            self.size.1 as f32,
        ];
        let mut out = [0.0; UNIFORM_FLOATS];
        out[..20].copy_from_slice(&camera);
        out[20..].copy_from_slice(&self.place.floats());
        out[RANGE] = self.range;
        out
    }
}

/// `base` (sRGB, straight alpha) at a surface with unit normal `n`, lit from unit direction `l`, seen from unit
/// direction `v`: ambient, Lambert and a Blinn highlight. Ported in view3d.wgsl `lit`.
pub fn lit(base: [f32; 4], n: Vec3, l: Vec3, v: Vec3) -> [f32; 4] {
    shone(base, n, l, v, SHINE)
}

/// [`lit`] with a highlight `shine` strong: 0 for a matte surface.
pub(crate) fn shone(base: [f32; 4], n: Vec3, l: Vec3, v: Vec3, shine: f32) -> [f32; 4] {
    let diffuse = dot(n, l).max(0.0);
    let half = [l[0] + v[0], l[1] + v[1], l[2] + v[2]];
    let hl = dot(half, half).sqrt();
    let spec = if diffuse > 0.0 && hl > 0.0 {
        shine * (dot(n, half) / hl).max(0.0).powi(SHININESS)
    } else {
        0.0
    };
    let k = AMBIENT + (1.0 - AMBIENT) * diffuse;
    let c = |x: f32| (x * k + spec).clamp(0.0, 1.0);
    [c(base[0]), c(base[1]), c(base[2]), base[3]]
}

impl Render3d {
    /// A view's pieces drawn through `camera` into content box `rect` (in the list's coordinates, a CSS pixel
    /// `scale` of them) with `samples` a pixel, over the part of it they can cover. `None` when nothing would be
    /// drawn.
    pub fn new(id: u64, pieces: Arc<Pieces>, camera: Camera, rect: Rect, scale: f32, samples: u8) -> Option<Render3d> {
        if pieces.is_empty() || !(rect.w > 0.0 && rect.h > 0.0) {
            return None;
        }
        let mut r = Render3d {
            id,
            pieces,
            camera,
            rect,
            cover: [rect.x, rect.y, rect.x + rect.w, rect.y + rect.h],
            scale,
            samples,
        };
        r.cover = r.covered()?;
        Some(r)
    }

    /// The whole pixels the image covers: the box round the pieces' corners as the eye sees them, grown by what
    /// lengths in pixels reach past it and out to a [`COVER_STEP`] grid from the content box's corner, or the
    /// whole content box when that can't be told; inside the content box. On the grid, its size stays the same
    /// over most camera moves, so a GPU keeps its targets. `None` for none.
    fn covered(&self) -> Option<[f32; 4]> {
        let r = self.rect;
        let whole = [r.x, r.y, r.x + r.w, r.y + r.h];
        let frame = self.frame_over(whole, 1.0)?;
        let [lo, hi] = self.pieces.bounds;
        let reach = self.pieces.px * self.scale + 2.0;
        let mut b = whole;
        if lo[0] <= hi[0] && reach.is_finite() {
            let mut p = [f32::INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY];
            let mut seen = true;
            for c in 0..8 {
                let corner = [0, 1, 2].map(|k| if c >> k & 1 == 0 { lo[k] } else { hi[k] });
                let q = frame.view(corner);
                if q[2] <= frame.near {
                    seen = false;
                    break;
                }
                let s = frame.screen(q);
                p = [p[0].min(s[0]), p[1].min(s[1]), p[2].max(s[0]), p[3].max(s[1])];
            }
            if seen && p.iter().all(|v| v.is_finite()) {
                let step = COVER_STEP * self.scale.max(1.0);
                let down = |v: f32| (v / step).floor() * step;
                let up = |v: f32| (v / step).ceil() * step;
                b = [
                    (whole[0] + down(p[0] - reach)).max(whole[0]),
                    (whole[1] + down(p[1] - reach)).max(whole[1]),
                    (whole[0] + up(p[2] + reach)).min(whole[2]),
                    (whole[1] + up(p[3] + reach)).min(whole[3]),
                ];
            }
        }
        let b = [b[0].floor(), b[1].floor(), b[2].ceil(), b[3].ceil()];
        (b[2] > b[0] && b[3] > b[1]).then_some(b)
    }

    /// Image pixels a list pixel: 1, or less where the cover is longer than [`MAX_SIDE`].
    fn density(&self) -> f32 {
        let [x0, y0, x1, y1] = self.cover;
        (MAX_SIDE as f32 / (x1 - x0).max(y1 - y0)).min(1.0)
    }

    /// The image's size in pixels.
    pub fn size(&self) -> (u32, u32) {
        let [x0, y0, x1, y1] = self.cover;
        let k = self.density();
        let side = |n: f32| ((n * k).round().max(1.0) as u32).min(MAX_SIDE);
        (side(x1 - x0), side(y1 - y0))
    }

    /// The camera as it falls on the image's pixels. `None` for a camera that can't draw.
    pub fn frame(&self) -> Option<Frame3d> {
        let mut f = self.frame_over(self.cover, self.density())?;
        f.size = self.size();
        Some(f)
    }

    /// The camera as it falls on an image over `cover` (in the list's coordinates), `k` of its pixels a list
    /// pixel.
    fn frame_over(&self, cover: [f32; 4], k: f32) -> Option<Frame3d> {
        Frame3d::over(&self.camera, self.rect, cover, self.scale * k, k)
    }

    /// Its texture's key: [`KEY_BASE`] and the view's id.
    pub fn key(&self) -> u64 {
        KEY_BASE | self.id
    }

    /// What `image` draws, for one [`Render3d::cmd`] made.
    pub fn of(image: &Image) -> Option<&Render3d> {
        (image.drawer()?.as_ref() as &dyn std::any::Any).downcast_ref()
    }

    /// The same with the list's coordinates scaled by `s` (see [`crate::paint::DisplayList::scaled`]).
    pub fn scaled(&self, s: f32) -> Option<Render3d> {
        let rect = Rect {
            x: self.rect.x * s,
            y: self.rect.y * s,
            w: self.rect.w * s,
            h: self.rect.h * s,
        };
        Render3d::new(
            self.id,
            self.pieces.clone(),
            self.camera,
            rect,
            self.scale * s,
            self.samples,
        )
    }

    /// The command that draws it: its image, its pixels drawn the first time they're asked for, over the pixels
    /// it covers.
    pub fn cmd(self) -> Option<Cmd> {
        let (w, h) = self.size();
        let [x0, y0, x1, y1] = self.cover;
        let tile = Tile {
            origin: [x0, y0],
            size: [x1 - x0, y1 - y0],
            repeat: [false; 2],
            gap: [0.0; 2],
        };
        let shape = RRect::new(
            Rect {
                x: x0,
                y: y0,
                w: x1 - x0,
                h: y1 - y0,
            },
            [0.0; 4],
        );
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
}

impl Drawn for Render3d {
    fn draw(&self, _: u32, _: u32) -> Vec<u8> {
        super::raster::draw(self)
    }
}
