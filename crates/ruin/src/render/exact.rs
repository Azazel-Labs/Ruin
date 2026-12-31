//! Clip paths covered exactly ([`exact_clip`]): their parts as a short program in the stops buffer, which
//! paint.wgsl's `exact_clip` walks for each pixel. They take no room in the atlas, and a patch that changes one
//! writes its records again rather than drawing a mask.

use super::*;
use crate::paint::ClipOp;
use crate::paint::cpu::{
    ExactClip, ExactGeom, ExactPart, MAX_PART_STOPS, exact_clip_snapped, inscribed_box, lone_polygon,
};
use crate::paint::vector::FillRule;

/// `radii[3]` of a clip path's record drawn from its mask in the atlas (`clip_mask` in paint.wgsl).
pub(crate) const MASK_CLIP: f32 = -1.0;
/// `radii[3]` of a clip path's record covered exactly: its program starts at stop `radii[0]`, has `radii[1]`
/// parts and is `radii[2]` stops long (`exact_clip` in paint.wgsl).
pub(crate) const EXACT_CLIP: f32 = -2.0;

impl ClipRecord {
    /// Whether it's a clip path's, whose radii aren't corners (an ellipse's corner is negative too, but neither of the
    /// two that mark one).
    #[inline]
    pub(crate) fn is_path(&self) -> bool {
        self.radii[3] == MASK_CLIP || self.radii[3] == EXACT_CLIP
    }
}

/// A program part's kinds, in bits 0 and 1 of its first stop's word (paint.wgsl `PART_POLYGON`, ...).
const PART_EMPTY: u32 = 0;
const PART_POLYGON: u32 = 1;
const PART_ELLIPSE: u32 = 2;
const PART_ROUNDED: u32 = 3;
/// After the kind: the fill rule (bit 2), whether a polygon is a cut, covered edge by edge (bit 3, paint.wgsl
/// `PART_WHOLE`; a stop with its edges word in its color then comes before its points), the op (bits 5 and 6),
/// whether it's inverted (bit 7), whether a transform from the page's coordinates to the shape's follows its shape
/// (bit 8, paint.wgsl `PART_MATRIX`), and whether it's a path covered from its edges, its program after it (bit 9,
/// paint.wgsl `PART_PROGRAM`); a polygon's point count, or the stops its program takes, from bit 16.
const PART_RULE: u32 = 4;
const PART_WHOLE: u32 = 8;
const PART_OP: u32 = 5;
const PART_INVERTED: u32 = 128;
const PART_MATRIX: u32 = 256;
const PART_PROGRAM: u32 = 512;
const PART_COUNT: u32 = 16;

/// The stops a part's program of `len` takes: rounded up to an eighth of its size's power of two, so a path that
/// changes a little (an animated mask) most often keeps its program's length, and is written over its old one
/// ([`reuse_program`]).
fn program_room(len: usize) -> usize {
    let step = (len.next_power_of_two() / 8).max(1);
    len.div_ceil(step) * step
}

/// Two floats as a stop holds them: one in its offset, the other's bits in its color.
fn pair(a: f32, b: f32) -> StopRecord {
    StopRecord {
        offset: a,
        color: b.to_bits(),
    }
}

/// Appends part `p`'s program to `out`: a first stop with its alpha and its word (kind, rule, op, whether it's
/// inverted and has a transform, and a polygon's point count), then its shape's numbers, two to a stop: a
/// polygon's points (a cut's after a stop holding its edges); an ellipse's center and radii; a rounded rectangle's corner, size and radii; and the transform
/// to the shape's coordinates, a b, c d, e f, when it has one.
pub(crate) fn encode_part(p: &ExactPart, out: &mut Vec<StopRecord>) {
    let rule = match p.rule {
        FillRule::NonZero => 0,
        FillRule::EvenOdd => PART_RULE,
    };
    let mut word = rule
        | (p.op as u32) << PART_OP
        | if p.inverted { PART_INVERTED } else { 0 }
        | if p.whole { PART_WHOLE } else { 0 };
    let head = out.len();
    out.push(pair(p.alpha, 0.0));
    let to_shape = match &p.geom {
        ExactGeom::Empty => {
            word |= PART_EMPTY;
            None
        }
        ExactGeom::Polygon { points, len } => {
            word |= PART_POLYGON | (*len as u32) << PART_COUNT;
            if p.whole {
                out.push(StopRecord {
                    offset: 0.0,
                    color: p.edges,
                });
            }
            out.extend(points[..*len].iter().map(|q| pair(q[0], q[1])));
            None
        }
        ExactGeom::Ellipse {
            center,
            radii,
            to_shape,
        } => {
            word |= PART_ELLIPSE;
            out.extend([pair(center[0], center[1]), pair(radii[0], radii[1])]);
            to_shape.as_ref()
        }
        ExactGeom::Rounded { shape, to_shape } => {
            word |= PART_ROUNDED;
            let (r, k) = (shape.rect, shape.radii);
            out.extend([pair(r.x, r.y), pair(r.w, r.h), pair(k[0], k[1]), pair(k[2], k[3])]);
            to_shape.as_ref()
        }
        ExactGeom::Program(prog) => {
            // At most MAX_PART_STOPS, so its room fits in 16 bits.
            let room = program_room(prog.stops.len()).min(MAX_PART_STOPS);
            word |= PART_EMPTY | PART_PROGRAM | (room as u32) << PART_COUNT;
            out.extend(prog.stops.iter().map(|&[a, b]| pair(a, b)));
            out.resize(head + 1 + room, pair(0.0, 0.0));
            None
        }
    };
    if let Some(s) = to_shape {
        word |= PART_MATRIX;
        out.extend([pair(s[0], s[1]), pair(s[2], s[3]), pair(s[4], s[5])]);
    }
    out[head].color = word;
}

impl Build {
    /// The record of a clip path inside the current clip and transform: covered exactly when it can be
    /// ([`Build::exact_clip`]), from its mask otherwise ([`Build::mask_clip`]).
    pub(crate) fn clip_path(&mut self, c: &ClipPath, atlas: &mut Atlas) -> ClipRecord {
        let xf = self.xf();
        let units = self.units();
        match exact_clip_snapped(c, &xf, &units, &mut self.programs.cuts) {
            Some(e) => {
                // Its programs are made for some scales (see `Build::keep_edge_scales`).
                if e.has_programs() {
                    let [least, most] = e.coarser();
                    self.keep_edge_scales(&units, most);
                    self.keep_edge_scales(&units, least.min(most));
                }
                match rounded_part(&e) {
                    Some(shape) => self.rounded_clip(&shape),
                    None => self.exact_clip(&e),
                }
            }
            None => {
                // From its mask, made for the scale it's drawn at.
                self.keep_same_scale();
                self.mask_clip(c, atlas)
            }
        }
    }

    /// The record of a clip path that is one rectangle, rounded or not, in the page's coordinates: a clip's, as
    /// `overflow` makes, which the shader covers as its program's one part would (`coverage_x`) and passes over
    /// where it holds what's drawn whole (`clip_holds`), as it can't a program.
    fn rounded_clip(&mut self, shape: &RRect) -> ClipRecord {
        let rect = rect4(shape);
        let device = self
            .xf()
            .device_bounds([rect[0], rect[1], rect[0] + rect[2], rect[1] + rect[3]]);
        ClipRecord {
            rect,
            radii: shape.radii,
            bounds: self.path_clip_bounds(device),
            parent: self.clip,
            xform: self.xform,
            alpha: self.clips[self.clip as usize].alpha,
            flags: 0,
        }
    }

    /// The record of a clip path covered exactly: its program appended to the stops, its rect where it reaches in
    /// its transform's coordinates. One that reaches nowhere has no parts, and covers nothing.
    pub(crate) fn exact_clip(&mut self, e: &ExactClip<'_>) -> ClipRecord {
        let start = self.stops.len();
        let b = e.bounds();
        let mut parts = 0;
        let mut flags = 0;
        if !is_empty(b) {
            let all: Vec<ExactPart> = e.parts().collect();
            for p in &all {
                if matches!(p.geom, ExactGeom::Program(_)) {
                    flags = PATH_CLIP;
                }
                encode_part(p, &mut self.stops);
                parts += 1;
            }
            // A lone polygon's box inside it, after its program, where its pixels needn't be covered edge by edge.
            if let Some(r) = lone_polygon(&all).and_then(|(points, rule, _)| inscribed_box(points, rule)) {
                self.stops.extend([pair(r[0], r[1]), pair(r[2], r[3])]);
                flags |= INSCRIBED;
            }
        }
        // Bounded from its rect, as a patch that moves its transform bounds it again (`move_clips`).
        let rect = [b[0], b[1], b[2] - b[0], b[3] - b[1]];
        let device = self
            .xf()
            .device_bounds([rect[0], rect[1], rect[0] + rect[2], rect[1] + rect[3]]);
        ClipRecord {
            rect,
            radii: [
                start as f32,
                parts as f32,
                (self.stops.len() - start) as f32,
                EXACT_CLIP,
            ],
            bounds: self.path_clip_bounds(device),
            parent: self.clip,
            xform: self.xform,
            alpha: self.clips[self.clip as usize].alpha,
            flags,
        }
    }
}

/// The rectangle, rounded or not, that clip path `e` is, when it's one part that covers it plainly (added, not
/// inverted, at full strength) in the page's coordinates.
fn rounded_part(e: &ExactClip<'_>) -> Option<RRect> {
    let mut parts = e.parts();
    let p = parts.next()?;
    if parts.next().is_some() || p.op != ClipOp::Union || p.inverted || p.alpha != 1.0 || p.whole {
        return None;
    }
    match p.geom {
        ExactGeom::Rounded { shape, to_shape: None } => Some(shape),
        _ => None,
    }
}

/// Moves a patched clip's program, just appended at `from`, back over its old one when it's as long (a shape that
/// changed, such as a clip path animated by script), so the stops don't grow: returns the stops rewritten.
pub(crate) fn reuse_program(
    old: &ClipRecord,
    new: &mut ClipRecord,
    from: usize,
    stops: &mut Vec<StopRecord>,
) -> Option<Range<usize>> {
    let exact = |c: &ClipRecord| c.flags & FADES == 0 && c.radii[3] == EXACT_CLIP;
    if !exact(old) || !exact(new) || old.radii[2] != new.radii[2] {
        return None;
    }
    let (at, len) = (old.radii[0] as usize, old.radii[2] as usize);
    if at + len > from || from + len != stops.len() {
        return None;
    }
    let same = bytemuck::cast_slice::<_, u32>(&stops[at..at + len]) == bytemuck::cast_slice::<_, u32>(&stops[from..]);
    stops.copy_within(from.., at);
    stops.truncate(from);
    new.radii[0] = old.radii[0];
    Some(if same { at..at } else { at..at + len })
}
