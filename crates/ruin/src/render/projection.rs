//! 3D transforms seen in perspective ([`Cmd::PushProjection`]). Most are drawn directly: the projection is a
//! transform record like a `PushTransform`'s, holding its inverse whole ([`PROJECTIVE`]); the vertex stage draws
//! each instance's quad through it in homogeneous coordinates (clipped where it passes behind the eye), and each
//! pixel is taken back through the inverse, its antialiasing measured by the inverse's Jacobian there.
//!
//! One [`ruin::paint::projection_layers`] puts in a pass is drawn as passes: what's inside draws into a pass of its
//! own, as it would without the projection, under the transforms around it and unclipped by the clips around (they
//! cut what it comes to); the pass composites into the one it's in through the projection ([`LAYER_PROJECT`]),
//! each page pixel reading it bilinearly where the projection takes it from, transparent outside it, through the
//! clips and fades around. paint's CPU renderer does the same (`cpu/projection.rs`).

use super::*;
use crate::paint::vector::{self, Projective};
use filter::rect_of;

/// A projection open while building: where page pixels read what's inside from (`None` for one that shows
/// nothing), and the clip it opened in (what its result composites through).
pub(crate) struct ProjectionOpen {
    pub(crate) from_page: Option<Projective>,
    pub(crate) clip: u32,
    /// Whether it's drawn directly, through its transform record, rather than as a pass.
    pub(crate) direct: bool,
}

/// A projection as the cold record a [`LAYER_PROJECT`] composite names: its map's rows `(a c e)`, `(b d f)`,
/// `(g h i)` in `radii`, `aux0` and `aux1.x`, and the page rectangle its pass covers (x, y, width, height) in
/// `aux1.yzw` and `param` (f32 bits where they're words).
pub(crate) fn projection_cold(m: &Projective, pass: [i32; 4]) -> Cold {
    let r = rect_of(pass);
    Cold {
        radii: [m[0], m[1], m[2], m[3]],
        aux0: [m[4], m[5], m[6], m[7]],
        aux1: [m[8].to_bits(), r[0].to_bits(), r[1].to_bits(), r[2].to_bits()],
        param: r[3],
        stops: 0,
        tracks: 0,
        flags: 0,
    }
}

impl Build {
    /// Opens a projection: a pass for what's inside, clipped only to the pass it's in.
    pub(crate) fn push_projection(&mut self, h: &Projective) {
        let layered = self.projection_plan.get(self.projection_next).copied().unwrap_or(true);
        self.projection_next += 1;
        if !layered {
            let xf = self.xf().project(h);
            self.xforms.push(XformRecord::of(&xf));
            self.xf_info.push(XfInfo {
                parent: self.xform,
                local: vector::IDENTITY,
                h: Some(*h),
                xf,
                relative: false,
                simple: true,
                moving: false,
            });
            self.xform = self.xf_info.len() as u32 - 1;
            self.projections.push(ProjectionOpen {
                from_page: None,
                clip: self.clip,
                direct: true,
            });
            return;
        }
        // Its pass is where it is now: a transition can't move what's inside alone.
        self.pin_motions();
        self.bounds_through_transforms();
        let xf = self.xf();
        let from_page = (xf.scale > 0.0)
            .then(|| vector::projection_from_page(&xf.fwd, &xf.inv, h))
            .flatten();
        let parent = self.passes[self.open.last().expect("the root pass is open").0].bounds;
        let e = parent.map(|v| v as f32);
        let outer = self.clip;
        self.clips.push(ClipRecord {
            rect: [e[0], e[1], (e[2] - e[0]).max(0.0), (e[3] - e[1]).max(0.0)],
            radii: [0.0; 4],
            bounds: e,
            parent: 0,
            xform: 0,
            alpha: 0,
            flags: 0,
        });
        self.clip = self.clips.len() as u32 - 1;
        let index = self.passes.len();
        let items = self.item_pool.pop().unwrap_or_default();
        self.passes.push(Pass {
            bounds: parent,
            items,
            composited: false,
            target: 0,
            offset: [0; 2],
            late: false,
            kind: PassKind::Projection,
        });
        self.open.push((index, 1.0, [0.0; 4], self.records.len()));
        self.projections.push(ProjectionOpen {
            from_page,
            clip: outer,
            direct: false,
        });
    }

    /// Closes the innermost projection: composites its pass through it.
    pub(crate) fn pop_projection(&mut self) {
        let Some(p) = self.projections.pop() else { return };
        if p.direct {
            self.xform = self.xf_info[self.xform as usize].parent;
            return;
        }
        let (index, _, drawn, _) = self.open.pop().expect("a projection's pass is open");
        self.clip = p.clip;
        if is_empty(drawn) {
            return;
        }
        let Some(m) = p.from_page else { return };
        let Some(to_page) = vector::invert_projective(&m) else {
            return;
        };
        let Some(view) = self.clip_pass_bounds() else { return };
        let content = intersect_px(
            [
                drawn[0].floor() as i32,
                drawn[1].floor() as i32,
                drawn[2].ceil() as i32,
                drawn[3].ceil() as i32,
            ],
            self.passes[index].bounds,
        );
        if empty_px(content) {
            return;
        }
        let Some(out) = vector::projective_bounds(&to_page, content.map(|v| v as f32)) else {
            return;
        };
        let out = intersect_px(
            [
                out[0].floor() as i32,
                out[1].floor() as i32,
                out[2].ceil() as i32,
                out[3].ceil() as i32,
            ],
            view,
        );
        if empty_px(out) {
            return;
        }
        self.passes[index].bounds = content;
        self.passes[index].composited = true;
        self.layer_texels += texels(content);
        self.colds.push(projection_cold(&m, content));
        let stops = self.colds.len() as u32 - 1;
        let rect = rect_of(out);
        let instance = self.hot.len() as u32;
        self.push(
            Instance {
                kind: LAYER,
                rect,
                param: 1.0,
                flags: LAYER_PROJECT,
                stops,
                ..Instance::default()
            },
            [rect[0], rect[1], rect[0] + rect[2], rect[1] + rect[3]],
        );
        self.composite(PassItem::Layer(index, instance), instance);
    }
}
