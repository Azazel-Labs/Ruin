//! The rarer handles: those of a spot light's cone, a camera's view, a curve, a turn, a joint's limits and a slice, each on what the
//! `ruin_view3d_` call of the same name draws (`show3d`). They're called as the others are, between `ruin_gizmos_begin` and
//! `ruin_gizmos_end`:
//!
//! ```c
//! RuinEdit edit = ruin_gizmos_light_cone(gizmos, 7, &lamp, NULL, &before);  // its handles, which change lamp
//! ruin_view3d_light_cone(doc, lamp);                                        // the light itself
//! if (edit.phase == RUIN_EDIT_ENDED) { /* one undo step: from before to lamp */ }
//! ```

use ruin::view3d::Vec3;
use ruin::view3d::show::{Dial, Frustum, JointLimits, LightCone, Slice, Spline};

use crate::effect_shapes::RuinPolyline;
use crate::ffi::{Fail, RUIN_CHANGED, put, with};
use crate::gizmos3d::{FAILED, Kind, RuinEdit, RuinGizmos, RuinHandleStyle, direction, edits, style_of};
use crate::show3d::{
    RuinDial3d, RuinFrustum3d, RuinJoint3d, RuinJointPose3d, RuinKnot3d, RuinLightCone3d, RuinSlice3d, pose_of,
    slice_of, spline_of,
};
use crate::views3d::{RuinVec3, vec3};

const LIGHT_CONE: Kind<RuinLightCone3d, LightCone> = (|v| Ok(v.into()), |v| v.into());
const FRUSTUM: Kind<RuinFrustum3d, Frustum> = (|v| Ok(v.into()), |v| v.into());
const DIAL: Kind<RuinDial3d, Dial> = (|v| Ok(v.into()), |v| v.into());
const JOINT: Kind<RuinJoint3d, JointLimits> = (|v| Ok(v.into()), |v| v.into());
const SLICE: Kind<RuinSlice3d, Slice> = (slice_of, |v| v.into());

/// Draws handles on `light`: on its edge for how wide it is, on its bright part's when it has one, at the far end of its middle for
/// how far it reaches, and where it is, to move it. They change `light` while they're dragged. The rest is as for
/// `ruin_gizmos_axis`.
///
/// # Safety
/// As `ruin_gizmos_axis`, with `light` for the value.
#[unsafe(no_mangle)]
#[cfg_attr(abi, inout(light), optional(style))]
pub unsafe extern "C" fn ruin_gizmos_light_cone(
    gizmos: *mut RuinGizmos,
    id: u64,
    light: *mut RuinLightCone3d,
    style: *const RuinHandleStyle,
    out_before: *mut RuinLightCone3d,
) -> RuinEdit {
    // SAFETY: passed on from the caller.
    unsafe {
        edits(
            gizmos,
            light,
            out_before,
            LIGHT_CONE,
            || style_of(style),
            |f, light, style| f.light_cone(id, light, style),
        )
    }
}

/// Draws handles on what a camera sees: in the middle of its nearest and farthest pictures and of its focus when it has one, which
/// slide to and fro, and on the four sides of the farthest, which change how high it sees and how wide its picture is. The rest is
/// as for `ruin_gizmos_axis`.
///
/// # Safety
/// As `ruin_gizmos_axis`, with `seen` for the value.
#[unsafe(no_mangle)]
#[cfg_attr(abi, inout(seen), optional(style))]
pub unsafe extern "C" fn ruin_gizmos_frustum(
    gizmos: *mut RuinGizmos,
    id: u64,
    seen: *mut RuinFrustum3d,
    style: *const RuinHandleStyle,
    out_before: *mut RuinFrustum3d,
) -> RuinEdit {
    // SAFETY: passed on from the caller.
    unsafe {
        edits(
            gizmos,
            seen,
            out_before,
            FRUSTUM,
            || style_of(style),
            |f, seen, style| f.frustum(id, seen, style),
        )
    }
}

/// Draws a handle at each end of a turn: the far one goes on past a whole turn, and the near one leaves the far end where it is.
/// The rest is as for `ruin_gizmos_axis`.
///
/// # Safety
/// As `ruin_gizmos_axis`, with `dial` for the value.
#[unsafe(no_mangle)]
#[cfg_attr(abi, inout(dial), optional(style))]
pub unsafe extern "C" fn ruin_gizmos_dial(
    gizmos: *mut RuinGizmos,
    id: u64,
    dial: *mut RuinDial3d,
    style: *const RuinHandleStyle,
    out_before: *mut RuinDial3d,
) -> RuinEdit {
    // SAFETY: passed on from the caller.
    unsafe {
        edits(
            gizmos,
            dial,
            out_before,
            DIAL,
            || style_of(style),
            |f, dial, style| f.dial(id, dial, style),
        )
    }
}

/// Draws handles on how far a joint may turn: four round the cone it swings in, and two on the slice of its twist. `pose` is where
/// its bone is, as `ruin_view3d_joint` was given it. The rest is as for `ruin_gizmos_axis`.
///
/// # Safety
/// As `ruin_gizmos_axis`, with `joint` for the value; `pose` is null or readable.
#[unsafe(no_mangle)]
#[cfg_attr(abi, inout(joint), optional(style, pose))]
pub unsafe extern "C" fn ruin_gizmos_joint(
    gizmos: *mut RuinGizmos,
    id: u64,
    joint: *mut RuinJoint3d,
    pose: *const RuinJointPose3d,
    style: *const RuinHandleStyle,
    out_before: *mut RuinJoint3d,
) -> RuinEdit {
    // SAFETY: passed on from the caller.
    unsafe {
        edits(
            gizmos,
            joint,
            out_before,
            JOINT,
            || Ok((pose_of(pose), style_of(style)?)),
            |f, joint, (pose, style)| f.joint(id, joint, *pose, style),
        )
    }
}

/// Draws a cut through a box that's dragged along its axis by any of its edge, from one side of the box to the other. An axis over 2
/// fails. The rest is as for `ruin_gizmos_axis`.
///
/// # Safety
/// As `ruin_gizmos_axis`, with `slice` for the value.
#[unsafe(no_mangle)]
#[cfg_attr(abi, inout(slice), optional(style))]
pub unsafe extern "C" fn ruin_gizmos_slice(
    gizmos: *mut RuinGizmos,
    id: u64,
    slice: *mut RuinSlice3d,
    style: *const RuinHandleStyle,
    out_before: *mut RuinSlice3d,
) -> RuinEdit {
    // SAFETY: passed on from the caller.
    unsafe {
        edits(
            gizmos,
            slice,
            out_before,
            SLICE,
            || style_of(style),
            |f, slice, style| f.slice(id, slice, style),
        )
    }
}

/// Draws handles on the curve through `count` `knots`: one on each, and smaller ones on its tangents, which keep to each other as its
/// `tangents` says. They're dragged on the plane square to `on` (the ground's, for a road), or across the screen when that's all
/// zeros. A corner's tangents, of no length, have none. `out_before` takes `count` knots as well. The rest is as for
/// `ruin_gizmos_axis`.
///
/// # Safety
/// `gizmos` is null or live, and nothing else uses the document it draws in; `knots` points to `count` readable and writable knots, or
/// is null when `count` is 0; `style` is null or readable; `out_before` is null or writable for `count` knots.
#[unsafe(no_mangle)]
#[cfg_attr(abi, inout(knots), optional(style), count(knots = count, out_before = count))]
pub unsafe extern "C" fn ruin_gizmos_spline(
    gizmos: *mut RuinGizmos,
    id: u64,
    knots: *mut RuinKnot3d,
    count: usize,
    ends: RuinPolyline,
    on: RuinVec3,
    style: *const RuinHandleStyle,
    out_before: *mut RuinKnot3d,
) -> RuinEdit {
    /// Writes `spline`'s knots to `to`, which is null or has room for them.
    unsafe fn write(to: *mut RuinKnot3d, spline: &Spline) {
        if !to.is_null() {
            for (i, k) in spline.knots.iter().enumerate() {
                // SAFETY: the caller promises room for them all, and a drag adds none.
                unsafe { put(to.add(i), (*k).into()) };
            }
        }
    }
    // SAFETY: the caller promises null or live handles, `count` knots and a null or readable style.
    unsafe {
        with(gizmos, FAILED, |g| {
            let mut spline = spline_of(knots, count, ends)?;
            let on: Option<Vec3> = (vec3(on) != [0.0; 3]).then(|| direction(on)).transpose()?;
            let style = style_of(style)?;
            let mut was = None;
            let edit = g.draw(|frame| {
                let edit = frame.spline(id, &mut spline, on, &style);
                was = Some(edit.before);
                RuinEdit::of(edit.phase, edit.changed)
            })?;
            if let Some(was) = &was {
                write(out_before, was);
            }
            if edit.change == RUIN_CHANGED {
                write(knots, &spline);
            }
            Ok::<_, Fail>(edit)
        })
    }
}
