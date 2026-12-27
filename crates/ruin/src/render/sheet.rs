//! Passes of a page drawn straight into a 3D scene (`Document::set_in_world`). What a layer, a filter, a mask, a canvas or
//! an effect holds is drawn into a texture first, as pixels, and those can't be the view's: the camera goes anywhere. So each
//! that opens in the page's own pass gets a sheet: a flat page of its own, as near as one is to what its transform shows
//! seen straight on, with everything inside drawn as on any page. The sheet's composite then stands in the scene through
//! what's left of the transform, its perspective and its height, under the clips and fades around it.

use super::*;
use crate::paint::vector::{self, Transform};

/// How far from the page's middle a sheet reaches at most, in its pixels: a transform nearly on edge would have it reach
/// anywhere.
const SHEET_REACH: f32 = 8192.0;

/// An open sheet: the clip and transform around it, which close it, the transform its composite is drawn through, and the
/// pixels of it that a pass may have.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Sheet {
    pub(crate) clip: u32,
    pub(crate) xform: u32,
    pub(crate) composite: u32,
    pub(crate) bounds: [i32; 4],
}

/// The affine map that takes local coordinates to the page as `xf` does right around page point `at`: `xf` itself, for one
/// that isn't in perspective.
fn flat_around(xf: &Xf, at: [f32; 2]) -> Transform {
    let Some(p) = &xf.persp else { return xf.fwd };
    let Some((l, [a, b, c, d])) = vector::projective_frame(&p.inv, at) else {
        return vector::IDENTITY;
    };
    let det = a * d - b * c;
    if det == 0.0 || !det.is_finite() {
        return vector::IDENTITY;
    }
    let m = [d / det, -b / det, -c / det, a / det];
    [
        m[0],
        m[1],
        m[2],
        m[3],
        at[0] - (m[0] * l[0] + m[2] * l[1]),
        at[1] - (m[1] * l[0] + m[3] * l[1]),
    ]
}

impl Build {
    /// Opens a sheet for a pass about to open in the page's own, of a page drawn into a 3D scene. Any other pass needs none:
    /// it's a page's, or inside a sheet's.
    pub(crate) fn open_sheet(&mut self) {
        if !self.in_world || self.open.len() != 1 || self.sheet.is_some() || self.patch.is_some() {
            return;
        }
        // What's inside is where the transforms have it now.
        self.pin_motions();
        self.bounds_through_transforms();
        let xf = self.xf();
        let view = self.clip_pass_bounds().unwrap_or([0; 4]).map(|v| v as f32);
        let middle = [(view[0] + view[2]) * 0.5, (view[1] + view[3]) * 0.5];
        let flat = flat_around(&xf, middle);
        let through = vector::invert(&flat).map_or(xf, |back| xf.then(&back));
        let composite = self.xforms.len() as u32;
        self.xforms.push(XformRecord::of(&through));
        self.xf_info.push(XfInfo {
            simple: false,
            sheet: true,
            ..XfInfo::new(self.xform, vector::IDENTITY, None, through)
        });
        let reach = [
            middle[0] - SHEET_REACH,
            middle[1] - SHEET_REACH,
            middle[0] + SHEET_REACH,
            middle[1] + SHEET_REACH,
        ];
        let shown = through.persp.and_then(|p| vector::projective_bounds(&p.inv, view));
        let b = intersect(shown.unwrap_or(view), reach);
        let e = [b[0].floor(), b[1].floor(), b[2].ceil(), b[3].ceil()];
        self.sheet = Some(Sheet {
            clip: self.clip,
            xform: self.xform,
            composite,
            // Past the clip: a blur reads what's around what it shows.
            bounds: reach.map(|v| v.round() as i32),
        });
        // The clips and fades around cut and fade the composite.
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
        // Inside no other transform: a patch that changes one around it builds the page again.
        let own = Xf::new(flat);
        self.xforms.push(XformRecord::of(&own));
        self.xf_info.push(XfInfo {
            simple: false,
            sheet: true,
            ..XfInfo::new(0, flat, None, own)
        });
        self.xform = self.xf_info.len() as u32 - 1;
    }

    /// Closes the sheet when the pass it was opened for has closed.
    pub(crate) fn close_sheet(&mut self) {
        if self.open.len() == 1
            && let Some(s) = self.sheet.take()
        {
            (self.clip, self.xform) = (s.clip, s.xform);
        }
    }

    /// The sheet the pass being drawn into stands for, when it's the page's own.
    pub(crate) fn sheet_here(&self) -> Option<Sheet> {
        self.sheet.filter(|_| self.open.len() == 1)
    }

    /// The pixels the pass being drawn into covers, or the open sheet that stands for the page's own.
    pub(crate) fn pass_bounds(&self) -> [i32; 4] {
        match self.sheet_here() {
            Some(s) => s.bounds,
            None => self.passes[self.open.last().expect("the root pass is open").0].bounds,
        }
    }

    /// An effect of a page in a 3D scene: into a pass of its own, as its shapes are drawn in a texture's pixels.
    pub(crate) fn effect_on_sheet(
        &mut self,
        node: NodeId,
        shape: &RRect,
        scale: f32,
        call: &Arc<crate::fx::effect::Call>,
    ) {
        self.open_pass(Some(self.pass_bounds()), PassKind::Layer);
        self.blends.push(BlendMode::Normal);
        self.effect(node, shape, scale, call);
        self.pop_layer();
    }
}
