//! Solids whose two ends are different sizes, and their edges: `ruin_view3d_cut_cone` and the others.

use crate::document::RuinDocument;
use crate::ffi::{RuinStatus, with_status};
use crate::views3d::{RuinVec3, add, vec3};

/// A pyramid from `a` to `b` with its top cut off. `size_a` is how wide and how deep it is at `a`, and `size_b` at `b`, in scene
/// units: a whole pyramid when one of them is zeros, and a box when they're the same. Its width runs along `across`, made square to
/// the way from `a` to `b` (one that's zeros, or along that way, leaves it to Ruin), and its depth square to both.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RuinCutPyramid3d {
    pub a: RuinVec3,
    pub b: RuinVec3,
    pub across: RuinVec3,
    pub size_a: [f32; 2],
    pub size_b: [f32; 2],
}

/// Adds a solid cone from `a` to `b` with its top cut off, `radius_a` thick at `a` and `radius_b` at `b`, in the fill, shaded by
/// the light: a whole cone when one of them is 0, and a cylinder when they're the same. It has no stroke, and radii that
/// aren't sizes draw nothing.
///
/// # Safety
/// `doc` is null or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_view3d_cut_cone(
    doc: *mut RuinDocument,
    a: RuinVec3,
    b: RuinVec3,
    radius_a: f32,
    radius_b: f32,
) -> RuinStatus {
    // SAFETY: the caller promises a live/null document.
    unsafe {
        with_status(doc, |d| {
            add(d, |draw| {
                draw.cut_cone(vec3(a), vec3(b), [radius_a, radius_b]);
            })
        })
    }
}

/// Adds a solid pyramid with its top cut off, in the fill, each side shaded flat by the light. It has no stroke, and sizes that
/// aren't ones draw nothing.
///
/// # Safety
/// `doc` is null or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_view3d_cut_pyramid(doc: *mut RuinDocument, pyramid: RuinCutPyramid3d) -> RuinStatus {
    // SAFETY: the caller promises a live/null document.
    unsafe {
        with_status(doc, |d| {
            add(d, |draw| {
                let p = pyramid;
                draw.cut_pyramid(vec3(p.a), vec3(p.b), [p.size_a, p.size_b], vec3(p.across));
            })
        })
    }
}

/// Adds the edges of a cone with its top cut off, in the stroke: circles of `radius_a` round `a` and `radius_b` round `b`, and
/// lines between them.
///
/// # Safety
/// `doc` is null or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_view3d_wire_cut_cone(
    doc: *mut RuinDocument,
    a: RuinVec3,
    b: RuinVec3,
    radius_a: f32,
    radius_b: f32,
) -> RuinStatus {
    // SAFETY: the caller promises a live/null document.
    unsafe {
        with_status(doc, |d| {
            add(d, |draw| {
                draw.wire_cut_cone(vec3(a), vec3(b), [radius_a, radius_b]);
            })
        })
    }
}

/// Adds the edges of a pyramid with its top cut off, in the stroke. `ruin_view3d_frustum` draws the one that a camera sees.
///
/// # Safety
/// `doc` is null or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_view3d_wire_cut_pyramid(doc: *mut RuinDocument, pyramid: RuinCutPyramid3d) -> RuinStatus {
    // SAFETY: the caller promises a live/null document.
    unsafe {
        with_status(doc, |d| {
            add(d, |draw| {
                let p = pyramid;
                draw.wire_cut_pyramid(vec3(p.a), vec3(p.b), [p.size_a, p.size_b], vec3(p.across));
            })
        })
    }
}
