//! Where a page stands in a 3D scene, for the shaders that draw it straight into one ([`WORLD_CORE`],
//! `Document::set_in_world`).

use std::ops::Range;

pub use crate::style::Bend;

use super::records::{ClipRecord, Hot};
use super::stats::{part_of, push_run};
use super::{
    BORDER, CONIC, FADES, FIELD, FILL, KIND, LAYER, LINEAR, MASKED, ONE_COLOR, PROJECTIVE, RADIAL, REPEATING,
    RenderCore, Shading, TILE_GAPS, TILED,
};

/// The rows of four floats in the world shaders' uniform ([`WorldView::record`]).
pub const WORLD_ROWS: usize = 14;

/// The vertices of an instance in a world: a triangle strip around what it draws and the hollow it leaves.
pub const WORLD_VERTICES: u32 = 10;

/// How far away the scene is, for what stands in front of a page to hide it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SceneDepth {
    /// Where the view is in the depth texture, in its texels: x, y, width, height.
    pub view: [f32; 4],
    /// What makes a depth `d` of the texture's a distance along the view: `1 / (d * decode[0] + decode[1])`. See
    /// [`SceneDepth::reversed`], [`SceneDepth::reversed_far`] and [`SceneDepth::forward`]. An orthographic camera's
    /// depths go evenly, and it's `d * decode[0] + decode[1]` ([`SceneDepth::orthographic`]).
    pub decode: [f32; 2],
}

impl SceneDepth {
    /// A depth that's 1 at the near plane and goes to 0 far away, with no far plane, as Bevy, Unreal and Godot have it.
    pub fn reversed(view: [f32; 4], near: f32) -> SceneDepth {
        let decode = [1.0 / near, 0.0];
        SceneDepth { view, decode }
    }

    /// One that's 1 at the near plane and 0 at the far one, as Unity has it anywhere but on OpenGL.
    pub fn reversed_far(view: [f32; 4], near: f32, far: f32) -> SceneDepth {
        let decode = [1.0 / near - 1.0 / far, 1.0 / far];
        SceneDepth { view, decode }
    }

    /// One that's 0 at the near plane and 1 at the far one.
    pub fn forward(view: [f32; 4], near: f32, far: f32) -> SceneDepth {
        let decode = [1.0 / far - 1.0 / near, 1.0 / near];
        SceneDepth { view, decode }
    }

    /// An orthographic camera's, whose depth of 0 is `at_0` scene units away and of 1 `at_1`: the far plane and the near
    /// one where depth is reversed, and the other way round where it isn't. It's for a 3D view whose own camera is
    /// orthographic too ([`Camera::orthographic`](crate::view3d::Camera::orthographic)), and not for a page in the world.
    pub fn orthographic(view: [f32; 4], at_0: f32, at_1: f32) -> SceneDepth {
        let decode = [at_1 - at_0, at_0];
        SceneDepth { view, decode }
    }
}

/// The mark of a pointer on a page: a dot in a ring, for a user who points with something that isn't in the scene.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WorldPointer {
    /// Where on the page it is, in CSS pixels.
    pub at: [f32; 2],
    /// Whether it's pressed: the ring closes on the dot.
    pub pressed: bool,
    /// Straight alpha, in linear light, where 1 is as bright as the page's white.
    pub color: [f32; 4],
}

/// A page's panel as a camera sees it. A panel's own space is the page's pixels from its middle: x right, y down, and z
/// out of the page toward its reader.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WorldView {
    /// The matrix from the panel's space to the camera's clip space, by columns. Its w is the distance along the view, as
    /// a perspective projection's is; clip space's y goes up. A camera that's far from where the world's numbers start
    /// takes itself off both matrices before they're multiplied, so that text keeps still.
    pub panel_to_clip: [[f32; 4]; 4],
    /// The rectangle of the target that the camera draws in, in pixels: x, y, width, height.
    pub view: [f32; 4],
    /// The page's size in its pixels, and how many of them a CSS pixel is.
    pub page: [f32; 2],
    pub scale: f32,
    /// How the panel goes around its reader (`Document::host_bend`).
    pub bend: Bend,
    /// The distance to the camera's near plane.
    pub near: f32,
    pub depth: SceneDepth,
    /// How bright the page's white is in the scene's light, and how much of the page shows.
    pub brightness: f32,
    pub opacity: f32,
    /// How much of its text still shows when something stands in front of it, from 0 to 1.
    pub ghost: f32,
    /// The distance over which the page fades where it meets what's behind it.
    pub fade: f32,
    /// How dark scan lines are drawn over it, from 0 to 1, and the time in seconds that a band goes down it by.
    pub scan_lines: f32,
    pub time: f32,
    /// How much of the page shows from behind, where it's mirrored: 0 for none of it.
    pub behind: f32,
    pub pointer: Option<WorldPointer>,
}

impl WorldView {
    /// A flat page of `page` pixels, as bright as the scene's white, hidden by what stands in front of it.
    pub fn new(panel_to_clip: [[f32; 4]; 4], view: [f32; 4], page: [f32; 2], depth: SceneDepth) -> WorldView {
        WorldView {
            panel_to_clip,
            view,
            page,
            scale: 1.0,
            bend: Bend::FLAT,
            near: 0.01,
            depth,
            brightness: 1.0,
            opacity: 1.0,
            ghost: 0.0,
            fade: 0.01,
            scan_lines: 0.0,
            time: 0.0,
            behind: 0.0,
            pointer: None,
        }
    }

    /// What the shaders read (`World` in world.wgsl), or `None` when there's nothing of the panel to see: the camera is behind
    /// one that shows nothing there, its projection has no perspective, or the panel is squashed flat.
    pub fn record(&self) -> Option<[[f32; 4]; WORLD_ROWS]> {
        let m = self.panel_to_clip.map(|c| c.map(f64::from));
        let row = |r: usize| [m[0][r], m[1][r], m[2][r]];
        // A point p of the panel's is at (x, y, w) = A p + t in clip space, whose third row says nothing more.
        let (a, t) = ([row(0), row(1), row(3)], [m[3][0], m[3][1], m[3][3]]);
        let back = inverse(a)?;
        let apply = |v: [f64; 3]| back.map(|r| r[0] * v[0] + r[1] * v[1] + r[2] * v[2]);
        let [_, _, width, height] = self.view.map(f64::from);
        // The camera is where all three are 0, and what's w away along the ray at (x, y) of its picture is where they're
        // (x w, y w, w).
        let eye = apply(t.map(|v| -v));
        let ray = apply([-1.0, 1.0, 1.0]);
        let ray_x = apply([2.0 / width, 0.0, 0.0]);
        let ray_y = apply([0.0, -2.0 / height, 0.0]);
        let with = |v: [f64; 3], w: f32| [v[0] as f32, v[1] as f32, v[2] as f32, w];
        let clip = |r: usize| self.panel_to_clip.map(|c| c[r]);
        let radius = self.bend.radius(self.page).unwrap_or(0.0);
        // The shader bends about y alone: for one about x, the space it bends in has x and y in each other's places.
        let (way, about_x) = match self.bend {
            _ if radius == 0.0 => (0.0, false),
            Bend::Y(_) => (0.0, false),
            Bend::X(_) => (1.0, true),
            _ => (2.0, false),
        };
        let turned = |[x, y, z, w]: [f32; 4]| if about_x { [y, x, z, w] } else { [x, y, z, w] };
        if radius == 0.0 && eye[2] <= 0.0 && self.behind <= 0.0 {
            return None;
        }
        let depth = self.depth.view;
        let (mark, mark_color) = self.pointer.map_or(([0.0, 0.0, 0.0, way], [0.0; 4]), |p| {
            let ring = if p.pressed { 7.0 } else { 11.0 };
            let [r, g, b, a] = p.color;
            let at = p.at.map(|v| v * self.scale);
            ([at[0], at[1], ring * self.scale, way], [r * a, g * a, b * a, a])
        });
        let rows = [
            turned(clip(0)),
            turned(clip(1)),
            turned(clip(3)),
            turned(with(eye, radius)),
            turned(with(ray, crate::paint::WORLD_PERSPECTIVE * self.scale)),
            turned(with(ray_x, self.near)),
            turned(with(ray_y, 1.0 / self.scale)),
            [self.page[0], self.page[1], self.view[2], self.view[3]],
            [self.view[0], self.view[1], self.depth.decode[0], self.depth.decode[1]],
            [depth[2] / self.view[2], depth[3] / self.view[3], depth[0], depth[1]],
            [self.brightness, self.opacity, self.ghost, self.fade.max(1e-6)],
            [self.scan_lines, 1.0, self.time, self.behind],
            mark,
            mark_color,
        ];
        rows.iter().flatten().all(|v| v.is_finite()).then_some(rows)
    }
}

impl RenderCore {
    /// [`RenderCore::runs`] for the root pass of a page drawn into a 3D scene, with the world's shaders: each item with the
    /// smallest that draws it, as a panel may fill the view. [`Shading::Plain`] is `ruin_world_plain_fragment`,
    /// [`Shading::PlainGradients`] `ruin_world_plain_gradients_fragment`, [`Shading::Boxes`] `ruin_world_boxes_fragment`
    /// and so on. What none of them draws is [`Shading::Clipped`]: boxes, text,
    /// gradients and images in a clip path covered from its edges, which take `ruin_world_fragment`. It draws anything, and
    /// takes a driver longest to compile, so a renderer does well to make it once a page has some.
    pub fn world_runs(&self, range: Range<u32>, out: &mut Vec<(Range<u32>, Shading)>) {
        out.clear();
        for k in range {
            let part = part_of(self.cpu_hot.get(k as usize).map_or(0, |hot| hot.kind & KIND));
            let shading = match self.shading(k as usize) {
                _ if self.plain_in_world(k as usize) => match part {
                    Shading::Gradients => Shading::PlainGradients,
                    _ => Shading::Plain,
                },
                Shading::Path => Shading::Path,
                // A layer's is in every clip.
                Shading::Clipped if !self.is_layer(k as usize) => Shading::Clipped,
                _ => part,
            };
            push_run(out, k..k + 1, shading);
        }
    }

    /// Whether instance `k` shows a layer's texture.
    fn is_layer(&self, k: usize) -> bool {
        let kind = self.cpu_hot.get(k).map(|hot| hot.kind & KIND);
        matches!(kind, Some(LAYER | MASKED))
    }

    /// Whether instance `k` of the root pass is one that `ruin_world_plain_fragment` in world.wgsl draws, or
    /// `ruin_world_plain_gradients_fragment`: a fill, a border of one color, a letter from its field, or a gradient that isn't
    /// tiled or repeated, that no transition changes, in clips that all hold it whole.
    pub fn plain_in_world(&self, k: usize) -> bool {
        let Some(hot) = self.cpu_hot.get(k) else {
            return false;
        };
        let cold = self.cold_of(hot);
        // A kind with a transition has it in its high bits, and is none of these.
        let plain = match hot.kind {
            FILL | FIELD => true,
            BORDER => cold.flags == ONE_COLOR,
            LINEAR | RADIAL | CONIC => cold.aux1[0] & (REPEATING | TILED | TILE_GAPS) == 0,
            _ => false,
        };
        plain && self.world_clips_hold(hot)
    }

    /// Whether every clip `hot` is in passes all of it whole.
    fn world_clips_hold(&self, hot: &Hot) -> bool {
        let mut bounds = None;
        let mut i = hot.clip;
        while i != 0 {
            let Some(clip) = self.cpu_clips.get(i as usize) else {
                break;
            };
            let holds = if clip.flags & FADES != 0 {
                true
            } else if hot.transform != 0 && clip.xform == hot.transform {
                // In one plane, so in that plane's own coordinates.
                let [x, y, w, h] = hot.rect;
                let flat = ClipRecord { xform: 0, ..*clip };
                self.clip_holds(&flat, [x - 1.25, y - 1.25, x + w + 1.25, y + h + 1.25])
            } else {
                let b = *bounds.get_or_insert_with(|| self.world_page_bounds(hot));
                b.is_some_and(|b| self.clip_holds(clip, b))
            };
            if !holds {
                return false;
            }
            i = clip.parent;
        }
        true
    }

    /// The page's pixels that `hot`'s rectangle reaches or stands in front of (`world_page_bounds` in world.wgsl), or `None`
    /// when it's partly behind the page's own eye.
    fn world_page_bounds(&self, hot: &Hot) -> Option<[f32; 4]> {
        let [x, y, w, h] = hot.rect;
        let corners = [[x, y], [x + w, y], [x, y + h], [x + w, y + h]];
        if hot.transform == 0 {
            return Some([x, y, x + w, y + h]);
        }
        let f = self.xform_record(hot.transform);
        // A projective one's record is its inverse, by columns.
        let back = [
            [f.m[0], f.m[2], f.t[0]],
            [f.m[1], f.m[3], f.t[1]],
            [f.im[0], f.im[1], f.im[2]],
        ]
        .map(|r| r.map(f64::from));
        let forth = match f.t[3] == PROJECTIVE {
            true => Some(inverse(back)?),
            false => None,
        };
        let at = |[px, py]: [f32; 2]| {
            let Some(forth) = forth else {
                // One that only moves has the identity's matrix.
                let m = f.m;
                return Some([m[0] * px + m[2] * py + f.t[0], m[1] * px + m[3] * py + f.t[1]]);
            };
            let to = |row: [f64; 3], [x, y]: [f64; 2]| row[0] * x + row[1] * y + row[2];
            // The point it takes the corner to, as the page's own eye sees it, and then where that stands.
            let corner = [f64::from(px), f64::from(py)];
            let w = to(forth[2], corner);
            if w.is_nan() || w <= 1e-6 {
                return None;
            }
            let seen = [to(forth[0], corner) / w, to(forth[1], corner) / w];
            let lifted = f64::from(f.im[3]) / to(back[2], seen);
            Some(seen.map(|v| (v * lifted) as f32))
        };
        let mut out = [f32::INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY];
        for corner in corners {
            let [px, py] = at(corner)?;
            out = [out[0].min(px), out[1].min(py), out[2].max(px), out[3].max(py)];
        }
        // As far out as the shader takes them, and a little more: it finds them in fewer digits.
        out.iter()
            .all(|v| v.is_finite())
            .then_some([out[0] - 1.25, out[1] - 1.25, out[2] + 1.25, out[3] + 1.25])
    }
}

/// The inverse of `a`, by rows, unless it has none.
fn inverse(a: [[f64; 3]; 3]) -> Option<[[f64; 3]; 3]> {
    let cross = |p: [f64; 3], q: [f64; 3]| {
        [
            p[1] * q[2] - p[2] * q[1],
            p[2] * q[0] - p[0] * q[2],
            p[0] * q[1] - p[1] * q[0],
        ]
    };
    let columns = [cross(a[1], a[2]), cross(a[2], a[0]), cross(a[0], a[1])];
    let det = a[0][0] * columns[0][0] + a[0][1] * columns[0][1] + a[0][2] * columns[0][2];
    let size: f64 = a.iter().map(|r| r.iter().map(|v| v * v).sum::<f64>().sqrt()).product();
    // Next to nothing of what the rows' lengths could make.
    if !det.is_finite() || det.abs() <= size * 1e-9 {
        return None;
    }
    Some([0, 1, 2].map(|r| columns.map(|c| c[r] / det)))
}

#[cfg(test)]
mod tests;
