//! Pictures of what can't be seen, in a 3D view: a light's reach, a camera's view, a joint's limits, a wind, a trail, the heat
//! in a wall. Each is a call like the other `ruin_view3d_` shapes, between `ruin_view3d_begin` and `ruin_view3d_end` (or in a
//! model), drawn in the style and clicked as its pick id. Those that stand for amounts take a `RuinColorScale`:
//!
//! ```c
//! RuinColorScale heat = {.from = 20.0f, .to = 90.0f};             // black at 20, through red and yellow, to white at 90
//! uint32_t colors[COUNT];
//! ruin_color_scale_colors(&heat, degrees, COUNT, colors);         // a mesh's, one a point
//! RuinColorScale speed = {.from = 0.0f, .to = 12.0f, .lines = true};  // no black, which doesn't show on a dark background
//! ruin_view3d_field(doc, wind, WIND_COUNT, &speed, 0.5f);
//! ```
//!
//! Many have handles too, that change what they show as they're dragged (`ruin_gizmos_light_cone` and the others).

#![cfg_attr(abi, values(RuinTangents = RUIN_TANGENTS_*))]

use std::ffi::c_void;

use ruin::paint::ramp::{ColorScale, Ramp};
use ruin::view3d::show::{
    CubeSide, Dial, Frustum, Ground, JointLimits, Knot, LightCone, Plot, Slice, Spline, Tangents, Trail, ViewCube,
};
use ruin::view3d::{Color, Vec3};

use crate::document::RuinDocument;
use crate::effect_shapes::{RuinPolyline, color, pack, polyline};
use crate::ffi::{Fail, RuinStatus, RuinStr, free, guard, put, slice, status, utf8, with_status};
use crate::models3d::{RuinMesh3d, mesh_of};
use crate::scenes3d::{RuinTransform3d, transform};
use crate::views3d::{RuinCamera, RuinVec3, add, from_vec3, seen_from, vec3};

/// Both of a knot's tangents point opposite ways and are as long: the curve goes on as it came.
pub const RUIN_TANGENTS_MIRRORED: u32 = 0;
/// They point opposite ways, each as long as it is.
pub const RUIN_TANGENTS_ALIGNED: u32 = 1;
/// Each its own way: a corner.
pub const RUIN_TANGENTS_FREE: u32 = 2;

/// Which colors stand for which amounts: `from` or less is the first color, and `to` or more the last. The colors are those
/// of metal getting hotter, from black through deep red, orange and yellow to white, each step as much brighter as the last.
/// With `lines` they start at a dull red, for lines, arrows and dots on a dark background. An app's own are `colors`, at
/// even steps from the least to the most (straight-alpha RGBA8, red in the low byte), `color_count` of them, or null with 0.
/// `fade` is how much of its alpha the least loses, from 0 (none) to 1 (all of it), and what's between loses less the
/// further up: for slices that cross, and clouds. What isn't a number is gray.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RuinColorScale {
    pub from: f32,
    pub to: f32,
    #[cfg_attr(abi, optional)]
    pub colors: *const u32,
    pub color_count: usize,
    pub fade: f32,
    pub lines: bool,
}

impl Default for RuinColorScale {
    /// Black at 0 to white past it.
    fn default() -> RuinColorScale {
        RuinColorScale {
            from: 0.0,
            to: 0.0,
            colors: std::ptr::null(),
            color_count: 0,
            fade: 0.0,
            lines: false,
        }
    }
}

/// A place, and which way something goes there and how strongly (`ruin_view3d_field`), or which way a surface faces
/// (`ruin_view3d_cast`).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RuinSample3d {
    pub at: RuinVec3,
    pub way: RuinVec3,
}

/// A light at `at` that shines the way `way`: a spot light, a sensor, what a guard sees. It reaches `range` scene units, is
/// `angle_deg` degrees from one edge to the other, and at its brightest in the middle `inner_deg` of them (0 for no such part).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RuinLightCone3d {
    pub at: RuinVec3,
    pub way: RuinVec3,
    pub range: f32,
    pub angle_deg: f32,
    pub inner_deg: f32,
}

/// What a camera in the scene sees, from its `near_plane` to `far_plane` ahead of it, in a picture `aspect` times as wide as
/// it's high. `focus` is how far off what's sharp is, 0 for everything.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RuinFrustum3d {
    pub camera: RuinCamera,
    pub aspect: f32,
    pub far_plane: f32,
    pub focus: f32,
}

/// How far something is turned round `axis`, counterclockwise as seen from its tip: `turn_deg` degrees from `start_deg`, which
/// is counted from the way `zero`. It's drawn `radius` scene units round `center`. More than a whole turn goes round again.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RuinDial3d {
    pub center: RuinVec3,
    pub axis: RuinVec3,
    pub zero: RuinVec3,
    pub radius: f32,
    pub start_deg: f32,
    pub turn_deg: f32,
}

/// How far a joint at `at` may turn. Its bone, `length` long, points `way` at rest and swings up to `swing_deg[0]` degrees from
/// there toward `side` (and as far the other way), and `swing_deg[1]` square to that. It twists round itself between
/// `twist_deg[0]` and `twist_deg[1]`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RuinJoint3d {
    pub at: RuinVec3,
    pub way: RuinVec3,
    pub side: RuinVec3,
    pub length: f32,
    pub swing_deg: [f32; 2],
    pub twist_deg: [f32; 2],
}

/// Where a joint's bone is now: the way it points, and how many degrees it's twisted.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RuinJointPose3d {
    pub way: RuinVec3,
    pub twist_deg: f32,
}

/// A flat cut through the box from `min` to `max`, square to `axis` (0 for x, 1 for y, 2 for z), at `at` on that axis.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RuinSlice3d {
    pub min: RuinVec3,
    pub max: RuinVec3,
    pub axis: u32,
    pub at: f32,
}

/// A point that a spline goes through. The curve comes to it from `before` and goes on to `after`, both as seen from `at`; two
/// of all zeros make a sharp corner. `tangents` is how the two keep to each other when a handle drags one.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RuinKnot3d {
    pub at: RuinVec3,
    pub before: RuinVec3,
    pub after: RuinVec3,
    #[cfg_attr(abi, values(RuinTangents))]
    pub tangents: u32,
}

/// Where a ray meets a mesh (`ruin_mesh3d_hit`): the place, how far that is in lengths of the way the ray goes, the three points
/// of the triangle there, by their place in the mesh's list, and how much of it is each one's. The value there is
/// `weights[0] * values[corners[0]]` and so on, added up.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RuinMeshHit3d {
    pub at: RuinVec3,
    pub distance: f32,
    pub corners: [u32; 3],
    pub weights: [f32; 3],
}

/// The amount at a place in a space (`ruin_view3d_slice`). `data` is the host's own pointer, passed unchanged.
#[cfg_attr(abi, called(during))]
pub type RuinAmountAt3d = Option<unsafe extern "C" fn(at: RuinVec3, data: *mut c_void) -> f32>;

/// Where something has been, for the last seconds of it. Any thread may use it, one at a time.
pub struct RuinTrail3d {
    trail: Trail,
}

/// The scale `s` describes.
///
/// # Safety
/// `s` is null or readable, its colors as it says.
pub(crate) unsafe fn scale_of(s: *const RuinColorScale) -> Result<ColorScale, Fail> {
    // SAFETY: the caller promises null or a readable scale.
    let s = unsafe { s.as_ref() }.ok_or_else(|| Fail::null("scale"))?;
    if !(s.from.is_finite() && s.to.is_finite() && s.fade.is_finite()) {
        return Err(Fail::range("a color scale whose numbers aren't finite"));
    }
    // SAFETY: the caller promises `color_count` colors.
    let own = unsafe { slice(s.colors, s.color_count) }?;
    let ramp = Ramp::new(own.iter().copied().map(color).collect::<Vec<Color>>());
    let between = [s.from, s.to];
    let mut scale = match (own.is_empty(), s.lines) {
        (true, true) => ColorScale::lines(between),
        _ => ColorScale::new(between).ramp(ramp),
    };
    if s.fade > 0.0 {
        scale.ramp = scale.ramp.clearing(1.0 - s.fade.min(1.0));
    }
    Ok(scale)
}

impl From<RuinLightCone3d> for LightCone {
    fn from(l: RuinLightCone3d) -> LightCone {
        LightCone::new(vec3(l.at), vec3(l.way), l.range, l.angle_deg).inner(l.inner_deg)
    }
}

impl From<LightCone> for RuinLightCone3d {
    fn from(l: LightCone) -> RuinLightCone3d {
        RuinLightCone3d {
            at: from_vec3(l.at),
            way: from_vec3(l.way),
            range: l.range,
            angle_deg: l.angle_deg,
            inner_deg: l.inner_deg,
        }
    }
}

impl From<RuinFrustum3d> for Frustum {
    fn from(f: RuinFrustum3d) -> Frustum {
        Frustum {
            focus: (f.focus != 0.0).then_some(f.focus),
            ..Frustum::new(f.camera.into(), f.aspect, f.far_plane)
        }
    }
}

impl From<Frustum> for RuinFrustum3d {
    fn from(f: Frustum) -> RuinFrustum3d {
        RuinFrustum3d {
            camera: f.camera.into(),
            aspect: f.aspect,
            far_plane: f.far,
            focus: f.focus.unwrap_or(0.0),
        }
    }
}

impl From<RuinDial3d> for Dial {
    fn from(d: RuinDial3d) -> Dial {
        Dial::new(vec3(d.center), vec3(d.axis), vec3(d.zero), d.radius, d.turn_deg).start(d.start_deg)
    }
}

impl From<Dial> for RuinDial3d {
    fn from(d: Dial) -> RuinDial3d {
        RuinDial3d {
            center: from_vec3(d.center),
            axis: from_vec3(d.axis),
            zero: from_vec3(d.zero),
            radius: d.radius,
            start_deg: d.start_deg,
            turn_deg: d.turn_deg,
        }
    }
}

impl From<RuinJoint3d> for JointLimits {
    fn from(j: RuinJoint3d) -> JointLimits {
        JointLimits {
            at: vec3(j.at),
            way: vec3(j.way),
            side: vec3(j.side),
            length: j.length,
            swing_deg: j.swing_deg,
            twist_deg: j.twist_deg,
        }
    }
}

impl From<JointLimits> for RuinJoint3d {
    fn from(j: JointLimits) -> RuinJoint3d {
        RuinJoint3d {
            at: from_vec3(j.at),
            way: from_vec3(j.way),
            side: from_vec3(j.side),
            length: j.length,
            swing_deg: j.swing_deg,
            twist_deg: j.twist_deg,
        }
    }
}

/// The slice `s` describes.
pub(crate) fn slice_of(s: RuinSlice3d) -> Result<Slice, Fail> {
    if s.axis > 2 {
        return Err(Fail::range(format!("axis {} isn't 0, 1 or 2", s.axis)));
    }
    Ok(Slice::new([vec3(s.min), vec3(s.max)], s.axis as usize).at(s.at))
}

impl From<Slice> for RuinSlice3d {
    fn from(s: Slice) -> RuinSlice3d {
        RuinSlice3d {
            min: from_vec3(s.bounds[0]),
            max: from_vec3(s.bounds[1]),
            axis: s.axis as u32,
            at: s.at,
        }
    }
}

/// The curve through `count` of `knots`.
///
/// # Safety
/// `knots` points to `count` readable knots, or is null when `count` is 0.
pub(crate) unsafe fn spline_of(knots: *const RuinKnot3d, count: usize, ends: RuinPolyline) -> Result<Spline, Fail> {
    let knot = |k: &RuinKnot3d| {
        Ok(Knot {
            at: vec3(k.at),
            before: vec3(k.before),
            after: vec3(k.after),
            tangents: match k.tangents {
                RUIN_TANGENTS_MIRRORED => Tangents::Mirrored,
                RUIN_TANGENTS_ALIGNED => Tangents::Aligned,
                RUIN_TANGENTS_FREE => Tangents::Free,
                t => return Err(Fail::range(format!("{t} isn't a RUIN_TANGENTS_ value"))),
            },
        })
    };
    // SAFETY: passed on from the caller.
    let knots = unsafe { slice(knots, count) }?
        .iter()
        .map(knot)
        .collect::<Result<_, _>>()?;
    Ok(Spline {
        knots,
        closed: polyline(ends)? == ruin::fx::Polyline::Closed,
    })
}

impl From<Knot> for RuinKnot3d {
    fn from(k: Knot) -> RuinKnot3d {
        RuinKnot3d {
            at: from_vec3(k.at),
            before: from_vec3(k.before),
            after: from_vec3(k.after),
            tangents: match k.tangents {
                Tangents::Mirrored => RUIN_TANGENTS_MIRRORED,
                Tangents::Aligned => RUIN_TANGENTS_ALIGNED,
                Tangents::Free => RUIN_TANGENTS_FREE,
            },
        }
    }
}

/// Writes to `out_colors` the color of each of `count` `values` on `scale`, as straight-alpha RGBA8 with red in the low byte: the
/// `colors` of a mesh (`RuinMeshData3d`), whose heat map that makes, or a key's.
///
/// # Safety
/// `scale` is null or readable, its colors as it says; `values` points to `count` readable numbers and `out_colors` to `count`
/// writable ones, or both are null when `count` is 0.
#[unsafe(no_mangle)]
#[cfg_attr(abi, count(values = count, out_colors = count), required(out_colors))]
pub unsafe extern "C" fn ruin_color_scale_colors(
    scale: *const RuinColorScale,
    values: *const f32,
    count: usize,
    out_colors: *mut u32,
) -> RuinStatus {
    status(|| {
        // SAFETY: the caller promises a null/readable scale and `count` numbers.
        let (scale, values) = unsafe { (scale_of(scale)?, slice(values, count)?) };
        if out_colors.is_null() && count > 0 {
            return Err(Fail::null("out_colors"));
        }
        for (i, v) in values.iter().enumerate() {
            // SAFETY: the caller promises room for `count` colors.
            unsafe { out_colors.add(i).write(pack(scale.color(*v))) };
        }
        Ok(())
    })
}

/// Writes to `out_ticks` round amounts on `scale`, about `count` of them and never more than twice that and 2, in steps of 1, 2
/// or 5 times a power of ten: where its key has labels, and what a map has contours at (`ruin_view3d_contours`). Returns how
/// many there are, of which it writes the first `capacity`.
///
/// # Safety
/// `scale` is null or readable, its colors as it says; `out_ticks` is null or writable for `capacity` numbers.
#[unsafe(no_mangle)]
#[cfg_attr(abi, count(out_ticks = capacity))]
pub unsafe extern "C" fn ruin_color_scale_ticks(
    scale: *const RuinColorScale,
    count: usize,
    out_ticks: *mut f32,
    capacity: usize,
) -> usize {
    guard(0, || {
        // SAFETY: the caller promises a null/readable scale.
        let ticks = unsafe { scale_of(scale) }?.ticks(count);
        if !out_ticks.is_null() {
            for (i, t) in ticks.iter().enumerate().take(capacity) {
                // SAFETY: the caller promises room for `capacity` numbers.
                unsafe { out_ticks.add(i).write(*t) };
            }
        }
        Ok(ticks.len())
    })
}

/// Adds the edges of a box `size` across (x), high (y) and deep (z) in the stroke, placed by `place`: a trigger, a
/// collider, the frame round something picked. A transform that isn't finite returns `RUIN_ERROR_RANGE`.
///
/// # Safety
/// `doc` is null or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_view3d_wire_block(
    doc: *mut RuinDocument,
    place: RuinTransform3d,
    size: RuinVec3,
) -> RuinStatus {
    // SAFETY: the caller promises a live/null document.
    unsafe {
        with_status(doc, |d| {
            let (place, half) = (transform(&place)?, vec3(size).map(|v| v / 2.0));
            add(d, |draw| {
                draw.wire_bounds([half.map(|v| -v), half], &place);
            })
        })
    }
}

/// Adds a ball round `center` as three circles in the stroke, one square to each axis: how far a light or a sound reaches.
///
/// # Safety
/// `doc` is null or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_view3d_wire_sphere(doc: *mut RuinDocument, center: RuinVec3, radius: f32) -> RuinStatus {
    // SAFETY: the caller promises a live/null document.
    unsafe {
        with_status(doc, |d| {
            add(d, |draw| {
                draw.wire_sphere(vec3(center), radius);
            })
        })
    }
}

/// Adds the edges of a rod with round ends, in the stroke: a character's collider. `a` and `b` are the middles of its ends, as
/// `ruin_view3d_capsule` takes them.
///
/// # Safety
/// `doc` is null or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_view3d_wire_capsule(
    doc: *mut RuinDocument,
    a: RuinVec3,
    b: RuinVec3,
    radius: f32,
) -> RuinStatus {
    // SAFETY: the caller promises a live/null document.
    unsafe {
        with_status(doc, |d| {
            add(d, |draw| {
                draw.wire_capsule(vec3(a), vec3(b), radius);
            })
        })
    }
}

/// Adds the edges of a cylinder in the stroke. `a` and `b` are the middles of its flat ends.
///
/// # Safety
/// `doc` is null or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_view3d_wire_cylinder(
    doc: *mut RuinDocument,
    a: RuinVec3,
    b: RuinVec3,
    radius: f32,
) -> RuinStatus {
    // SAFETY: the caller promises a live/null document.
    unsafe {
        with_status(doc, |d| {
            add(d, |draw| {
                draw.wire_cylinder(vec3(a), vec3(b), radius);
            })
        })
    }
}

/// Adds the edges of a cone in the stroke, from its point `tip` to its open end, a circle of `radius` round `base`.
///
/// # Safety
/// `doc` is null or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_view3d_wire_cone(
    doc: *mut RuinDocument,
    tip: RuinVec3,
    base: RuinVec3,
    radius: f32,
) -> RuinStatus {
    // SAFETY: the caller promises a live/null document.
    unsafe {
        with_status(doc, |d| {
            add(d, |draw| {
                draw.wire_cone(vec3(tip), vec3(base), radius);
            })
        })
    }
}

/// Writes `text` over the scene in letters `px` pixels high, the same at any distance, its first line's middle at `at`: in the
/// fill's color, or white with none, with a dark edge that keeps it readable over anything. Text that isn't UTF-8 returns
/// `RUIN_ERROR_UTF8`.
///
/// # Safety
/// `doc` is null or live; `text` is readable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_view3d_label(doc: *mut RuinDocument, at: RuinVec3, text: RuinStr, px: f32) -> RuinStatus {
    // SAFETY: the caller promises a live/null document and readable text.
    unsafe {
        with_status(doc, |d| {
            let text = utf8(text, "text")?;
            add(d, |draw| {
                draw.label(vec3(at), text, px);
            })
        })
    }
}

/// Adds what `light` reaches: its edges in the stroke, and its sides in the fill, fading as the light does.
///
/// # Safety
/// `doc` is null or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_view3d_light_cone(doc: *mut RuinDocument, light: RuinLightCone3d) -> RuinStatus {
    // SAFETY: the caller promises a live/null document.
    unsafe {
        with_status(doc, |d| {
            add(d, |draw| {
                draw.light_cone(&light.into());
            })
        })
    }
}

/// Adds what the camera of `seen` sees: its nearest and farthest pictures and the edges between them in the stroke, its sides
/// in the fill, its focus dashed, and a mark over the top of its farthest one.
///
/// # Safety
/// `doc` is null or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_view3d_frustum(doc: *mut RuinDocument, seen: RuinFrustum3d) -> RuinStatus {
    // SAFETY: the caller promises a live/null document.
    unsafe {
        with_status(doc, |d| {
            add(d, |draw| {
                draw.frustum(&seen.into());
            })
        })
    }
}

/// Adds how far something is turned: a ring with a mark each 10 degrees, the turn as a slice in the fill and an arc in the
/// stroke, and how many degrees it is.
///
/// # Safety
/// `doc` is null or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_view3d_dial(doc: *mut RuinDocument, dial: RuinDial3d) -> RuinStatus {
    // SAFETY: the caller promises a live/null document.
    unsafe {
        with_status(doc, |d| {
            add(d, |draw| {
                draw.dial(&dial.into());
            })
        })
    }
}

/// Adds how far a joint may turn: the cone it swings in, filled and stroked, and a slice across the bone for its twist. With
/// where its bone is now, `pose`, that's drawn in it; null leaves it out.
///
/// # Safety
/// `doc` is null or live; `pose` is null or readable.
#[unsafe(no_mangle)]
#[cfg_attr(abi, optional(pose))]
pub unsafe extern "C" fn ruin_view3d_joint(
    doc: *mut RuinDocument,
    joint: RuinJoint3d,
    pose: *const RuinJointPose3d,
) -> RuinStatus {
    // SAFETY: the caller promises a live/null document and a null/readable pose.
    unsafe {
        with_status(doc, |d| {
            let pose = pose_of(pose);
            add(d, |draw| {
                draw.joint(&joint.into(), pose);
            })
        })
    }
}

/// Adds a bone from joint `a` to its end `b`: thickest near the joint, so which end is which can be seen, filled with the fill and
/// lit, its edges in the stroke. Its size goes with its length.
///
/// # Safety
/// `doc` is null or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_view3d_bone(doc: *mut RuinDocument, a: RuinVec3, b: RuinVec3) -> RuinStatus {
    // SAFETY: the caller promises a live/null document.
    unsafe {
        with_status(doc, |d| {
            add(d, |draw| {
                draw.bone(vec3(a), vec3(b));
            })
        })
    }
}

/// Adds a rig of `count` joints: a bone to each of `joints` from its parent, which `parents` has the place of in the list (under 0
/// for a root), and a dot at each joint. It's one shape to click: draw its bones one by one (`ruin_view3d_bone`) with a pick id
/// each where they're to be told apart.
///
/// # Safety
/// `doc` is null or live; `joints` and `parents` point to `count` readable items each, or are null when `count` is 0.
#[unsafe(no_mangle)]
#[cfg_attr(abi, count(joints = count, parents = count))]
pub unsafe extern "C" fn ruin_view3d_skeleton(
    doc: *mut RuinDocument,
    joints: *const RuinVec3,
    parents: *const i32,
    count: usize,
) -> RuinStatus {
    // SAFETY: the caller promises a live/null document and `count` of each.
    unsafe {
        with_status(doc, |d| {
            let joints: Vec<Vec3> = slice(joints, count)?.iter().copied().map(vec3).collect();
            let parents: Vec<Option<usize>> = slice(parents, count)?
                .iter()
                .map(|p| usize::try_from(*p).ok())
                .collect();
            add(d, |draw| {
                draw.skeleton(&joints, &parents);
            })
        })
    }
}

/// Adds which way what `place` places faces: its x, y and z as arrows `size` long in red, green and blue, whatever its scale. A
/// transform that isn't finite returns `RUIN_ERROR_RANGE`.
///
/// # Safety
/// `doc` is null or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_view3d_axes(doc: *mut RuinDocument, place: RuinTransform3d, size: f32) -> RuinStatus {
    // SAFETY: the caller promises a live/null document.
    unsafe {
        with_status(doc, |d| {
            let place = transform(&place)?;
            add(d, |draw| {
                draw.axes(&place, size);
            })
        })
    }
}

/// Adds an arrow at each of `count` `samples` the way its vector goes, centered on it, in the color `scale` has for how long that
/// is: a wind, a current, a magnet's pull. The most is `longest` scene units long, and the least a third of it, so that it
/// still shows its way.
///
/// # Safety
/// `doc` is null or live; `samples` points to `count` readable samples, or is null when `count` is 0; `scale` is null or readable, its colors as it says.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_view3d_field(
    doc: *mut RuinDocument,
    samples: *const RuinSample3d,
    count: usize,
    scale: *const RuinColorScale,
    longest: f32,
) -> RuinStatus {
    // SAFETY: the caller promises a live/null document, `count` samples and a null/readable scale.
    unsafe {
        with_status(doc, |d| {
            let samples = slice(samples, count)?.iter().map(|s| (vec3(s.at), vec3(s.way)));
            let scale = scale_of(scale)?;
            add(d, |draw| {
                draw.field(samples, &scale, longest);
            })
        })
    }
}

/// Adds `force` on what's at `at`, as an arrow from there `per` scene units long for each unit of it, in the color `scale` has for
/// how strong it is.
///
/// # Safety
/// `doc` is null or live; `scale` is null or readable, its colors as it says.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_view3d_force(
    doc: *mut RuinDocument,
    at: RuinVec3,
    force: RuinVec3,
    scale: *const RuinColorScale,
    per: f32,
) -> RuinStatus {
    // SAFETY: the caller promises a live/null document and a null/readable scale.
    unsafe {
        with_status(doc, |d| {
            let scale = scale_of(scale)?;
            add(d, |draw| {
                draw.force(vec3(at), vec3(force), &scale, per);
            })
        })
    }
}

/// Adds where two things touch: a ring at `at` round `normal`, and the push of `strength` along it, as `ruin_view3d_force` draws one.
/// They're often inside what touches: draw them on top (`ruin_view3d_set_on_top`).
///
/// # Safety
/// `doc` is null or live; `scale` is null or readable, its colors as it says.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_view3d_contact(
    doc: *mut RuinDocument,
    at: RuinVec3,
    normal: RuinVec3,
    strength: f32,
    scale: *const RuinColorScale,
    per: f32,
) -> RuinStatus {
    // SAFETY: the caller promises a live/null document and a null/readable scale.
    unsafe {
        with_status(doc, |d| {
            let scale = scale_of(scale)?;
            add(d, |draw| {
                draw.contact(vec3(at), vec3(normal), strength, &scale, per);
            })
        })
    }
}

/// Adds a ray cast from `from` toward `to`, in the stroke. With what it hit, `hit` (where, and which way the surface there faces),
/// it stops there with a mark on the surface and an arrow off it, and the rest is dashed. One that hit nothing, with a null
/// `hit`, is dashed all the way.
///
/// # Safety
/// `doc` is null or live; `hit` is null or readable.
#[unsafe(no_mangle)]
#[cfg_attr(abi, optional(hit))]
pub unsafe extern "C" fn ruin_view3d_cast(
    doc: *mut RuinDocument,
    from: RuinVec3,
    to: RuinVec3,
    hit: *const RuinSample3d,
) -> RuinStatus {
    // SAFETY: the caller promises a live/null document and a null/readable hit.
    unsafe {
        with_status(doc, |d| {
            let hit = hit.as_ref().map(|h| (vec3(h.at), vec3(h.way)));
            add(d, |draw| {
                draw.cast(vec3(from), vec3(to), hit);
            })
        })
    }
}

/// Adds a ball of `radius` swept from `from` toward `to`: the way it went in the stroke, and the ball where it stopped, in the fill.
/// `stopped` is how far of the way it got, from 0 to 1: 1 when nothing was in its way.
///
/// # Safety
/// `doc` is null or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_view3d_sweep(
    doc: *mut RuinDocument,
    from: RuinVec3,
    to: RuinVec3,
    radius: f32,
    stopped: f32,
) -> RuinStatus {
    // SAFETY: the caller promises a live/null document.
    unsafe {
        with_status(doc, |d| {
            add(d, |draw| {
                draw.sweep(vec3(from), vec3(to), radius, stopped);
            })
        })
    }
}

/// Adds how far it is from `a` to `b`, as a builder's plan has it: a line between them moved `off` out of the way (all zeros for not
/// at all), with an arrow at each end, a line from each point to it, and `text` on it. Text that isn't UTF-8 returns
/// `RUIN_ERROR_UTF8`.
///
/// # Safety
/// `doc` is null or live; `text` is readable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_view3d_measure(
    doc: *mut RuinDocument,
    a: RuinVec3,
    b: RuinVec3,
    off: RuinVec3,
    text: RuinStr,
) -> RuinStatus {
    // SAFETY: the caller promises a live/null document and readable text.
    unsafe {
        with_status(doc, |d| {
            let text = utf8(text, "text")?;
            add(d, |draw| {
                draw.measure(vec3(a), vec3(b), vec3(off), text);
            })
        })
    }
}

/// Adds the angle at `corner` between the ways to `a` and to `b`: both lines, an arc between them `radius` scene units out, and its
/// degrees.
///
/// # Safety
/// `doc` is null or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_view3d_measure_angle(
    doc: *mut RuinDocument,
    a: RuinVec3,
    corner: RuinVec3,
    b: RuinVec3,
    radius: f32,
) -> RuinStatus {
    // SAFETY: the caller promises a live/null document.
    unsafe {
        with_status(doc, |d| {
            add(d, |draw| {
                draw.measure_angle(vec3(a), vec3(corner), vec3(b), radius);
            })
        })
    }
}

/// Adds a pin in a surface at `at`, standing `high` scene units off it along `normal`, with `text` at its head: what's there. Text that
/// isn't UTF-8 returns `RUIN_ERROR_UTF8`.
///
/// # Safety
/// `doc` is null or live; `text` is readable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_view3d_probe(
    doc: *mut RuinDocument,
    at: RuinVec3,
    normal: RuinVec3,
    high: f32,
    text: RuinStr,
) -> RuinStatus {
    // SAFETY: the caller promises a live/null document and readable text.
    unsafe {
        with_status(doc, |d| {
            let text = utf8(text, "text")?;
            add(d, |draw| {
                draw.probe(vec3(at), vec3(normal), high, text);
            })
        })
    }
}

/// Adds a small graph of `count` `values`, oldest first, with the middle of its bottom at `at`, facing the camera of the view that's
/// being drawn: the line in the stroke on a dark panel (or one in the fill), with a dot at the last value. It's `width` by
/// `height` scene units, and `least` is at its bottom and `most` at its top; the same for both goes by the values. One that isn't
/// a number leaves a gap.
///
/// # Safety
/// `doc` is null or live; `values` points to `count` readable numbers, or is null when `count` is 0.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_view3d_plot(
    doc: *mut RuinDocument,
    at: RuinVec3,
    values: *const f32,
    count: usize,
    width: f32,
    height: f32,
    least: f32,
    most: f32,
) -> RuinStatus {
    // SAFETY: the caller promises a live/null document and `count` numbers.
    unsafe {
        with_status(doc, |d| {
            let mut plot = Plot::new(slice(values, count)?, [width, height]);
            if least != most {
                plot = plot.between(least, most);
            }
            let camera = seen_from(d)?;
            add(d, |draw| {
                draw.plot(vec3(at), &plot, &camera);
            })
        })
    }
}

/// Adds the ground: lines in the stroke that fade out with distance from `around` and lie at its height, `step` apart, with every
/// tenth stronger and those through the scene's middle in the colors of their axes. They stay where they are as `around`
/// moves, so give it the camera's target. A `step` of 0 has them 1, 10 or 100 apart (or any power of ten), whichever is best seen
/// from `distance` away, the closer ones fading as that grows; `distance` isn't used otherwise.
///
/// # Safety
/// `doc` is null or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_view3d_ground(
    doc: *mut RuinDocument,
    around: RuinVec3,
    step: f32,
    distance: f32,
) -> RuinStatus {
    // SAFETY: the caller promises a live/null document.
    unsafe {
        with_status(doc, |d| {
            let around = vec3(around);
            let ground = if step == 0.0 {
                Ground::seen_from(around, distance)
            } else {
                Ground::new(around, step)
            };
            add(d, |draw| {
                draw.ground(&ground);
            })
        })
    }
}

/// Adds what `amount` is all over `slice`, in the colors of `scale`, its edge in the stroke: the inside of a scan, a cloud, a room's
/// heat. `amount` is asked about 2,000 times during the call, with `data`; draw a slice that changes seldom in a model
/// (`ruin_model3d_begin`). An axis over 2 returns `RUIN_ERROR_RANGE`.
///
/// # Safety
/// `doc` is null or live; `scale` is null or readable, its colors as it says; `amount` is null or a function that may be called with `data`, and doesn't use `doc`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_view3d_slice(
    doc: *mut RuinDocument,
    slice: RuinSlice3d,
    scale: *const RuinColorScale,
    amount: RuinAmountAt3d,
    data: *mut c_void,
) -> RuinStatus {
    // SAFETY: the caller promises a live/null document, a null/readable scale, and a function to call.
    unsafe {
        with_status(doc, |d| {
            let (cut, scale) = (slice_of(slice)?, scale_of(scale)?);
            let amount = amount.ok_or_else(|| Fail::null("amount"))?;
            add(d, |draw| {
                draw.slice(&cut, &scale, |at| amount(from_vec3(at), data));
            })
        })
    }
}

/// Adds lines on `mesh`, in the stroke, where `values`, one for each of its `value_count` points, are each of `levels`
/// (`ruin_color_scale_ticks` has round ones). They're worked out each time: draw them and the mesh in a model
/// (`ruin_model3d_begin`) when neither changes.
///
/// # Safety
/// `doc` is null or live; `mesh` is null or live; `values` and `levels` point to as many readable numbers as their counts say, or are
/// null when that's 0.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_view3d_contours(
    doc: *mut RuinDocument,
    mesh: *const RuinMesh3d,
    values: *const f32,
    value_count: usize,
    levels: *const f32,
    level_count: usize,
) -> RuinStatus {
    // SAFETY: the caller promises a live/null document and mesh, and as many numbers as it says.
    unsafe {
        with_status(doc, |d| {
            let mesh = mesh_of(mesh)?;
            let (values, levels) = (slice(values, value_count)?, slice(levels, level_count)?);
            add(d, |draw| {
                draw.contours(mesh, values, levels);
            })
        })
    }
}

/// Adds the curve through `count` `knots`, in the stroke, or with `RUIN_POLYLINE_CLOSED` for `ends`, on to the first again: a road, a
/// rail, a camera's way.
///
/// # Safety
/// `doc` is null or live; `knots` points to `count` readable knots, or is null when `count` is 0.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_view3d_spline(
    doc: *mut RuinDocument,
    knots: *const RuinKnot3d,
    count: usize,
    ends: RuinPolyline,
) -> RuinStatus {
    // SAFETY: the caller promises a live/null document and `count` knots.
    unsafe {
        with_status(doc, |d| {
            let spline = spline_of(knots, count, ends)?;
            add(d, |draw| {
                draw.spline(&spline);
            })
        })
    }
}

/// Adds lines across the curve that `ruin_view3d_spline` draws, `width` scene units long and about `every` apart, level with the
/// ground: how wide a road on it is, and how fast it bends.
///
/// # Safety
/// `doc` is null or live; `knots` points to `count` readable knots, or is null when `count` is 0.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_view3d_ribs(
    doc: *mut RuinDocument,
    knots: *const RuinKnot3d,
    count: usize,
    ends: RuinPolyline,
    width: f32,
    every: f32,
) -> RuinStatus {
    // SAFETY: the caller promises a live/null document and `count` knots.
    unsafe {
        with_status(doc, |d| {
            let spline = spline_of(knots, count, ends)?;
            add(d, |draw| {
                draw.ribs(&spline, width, every);
            })
        })
    }
}

/// Adds where something has been, `width` pixels wide, in the color `scale` has for how fast it went, in scene units a second, and
/// fading out toward the oldest.
///
/// # Safety
/// `doc` is null or live; `trail` is null or live; `scale` is null or readable, its colors as it says.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_view3d_trail(
    doc: *mut RuinDocument,
    trail: *const RuinTrail3d,
    width: f32,
    scale: *const RuinColorScale,
) -> RuinStatus {
    // SAFETY: the caller promises a live/null document and trail and a null/readable scale.
    unsafe {
        with_status(doc, |d| {
            let trail = trail.as_ref().ok_or_else(|| Fail::null("trail"))?;
            let scale = scale_of(scale)?;
            add(d, |draw| {
                draw.trail(&trail.trail, width, &scale);
            })
        })
    }
}

/// Adds the cube that shows which way a camera looks, in a small view of its own whose camera is `ruin_view_cube_camera`'s: its
/// faces in the fill (a dark gray with none), its edges and its sides' names in the stroke's color, and the side the way `hot`
/// lit, which is all zeros for none and otherwise what `ruin_view_cube_side` wrote.
///
/// # Safety
/// `doc` is null or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_view3d_view_cube(doc: *mut RuinDocument, hot: RuinVec3) -> RuinStatus {
    // SAFETY: the caller promises a live/null document.
    unsafe {
        with_status(doc, |d| {
            add(d, |draw| {
                draw.view_cube(CubeSide::new(vec3(hot)));
            })
        })
    }
}

/// Where a joint's bone is, as `pose` has it.
///
/// # Safety
/// `pose` is null or readable.
pub(crate) unsafe fn pose_of(pose: *const RuinJointPose3d) -> Option<(Vec3, f32)> {
    // SAFETY: passed on from the caller.
    unsafe { pose.as_ref() }.map(|p| (vec3(p.way), p.twist_deg))
}

/// Makes a trail that keeps the last `seconds` of where something has been. Free it with `ruin_trail3d_free`. Null for a
/// number that isn't over 0.
#[unsafe(no_mangle)]
#[cfg_attr(abi, returns(owned))]
pub extern "C" fn ruin_trail3d_new(seconds: f32) -> *mut RuinTrail3d {
    guard(std::ptr::null_mut(), || {
        if seconds.is_nan() || seconds <= 0.0 {
            return Err(Fail::range(format!("a trail of {seconds} seconds")));
        }
        Ok(Box::into_raw(Box::new(RuinTrail3d {
            trail: Trail::new(seconds),
        })))
    })
}

/// Frees a trail. Null does nothing.
///
/// # Safety
/// `trail` is null or a trail from this library that isn't used again.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_trail3d_free(trail: *mut RuinTrail3d) {
    // SAFETY: the caller promises `trail` is null or a trail made by `Box::into_raw` and not used again.
    unsafe { free(trail) }
}

/// Adds that it was at `place` at `time`, in seconds, and forgets what's older than the trail keeps. A time before the last
/// one, as when a replay is wound back, forgets all that came after it. A time or a transform that isn't finite returns
/// `RUIN_ERROR_RANGE`.
///
/// # Safety
/// `trail` is null or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_trail3d_add(trail: *mut RuinTrail3d, time: f32, place: RuinTransform3d) -> RuinStatus {
    status(|| {
        // SAFETY: the caller promises null or a live trail that nothing else uses meanwhile.
        let t = unsafe { trail.as_mut() }.ok_or_else(|| Fail::null("trail"))?;
        if !time.is_finite() {
            return Err(Fail::range(format!("a time of {time}")));
        }
        t.trail.add(time, transform(&place)?);
        Ok(())
    })
}

/// Forgets where it has been, as when it's put somewhere else.
///
/// # Safety
/// `trail` is null or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_trail3d_clear(trail: *mut RuinTrail3d) -> RuinStatus {
    status(|| {
        // SAFETY: the caller promises null or a live trail that nothing else uses meanwhile.
        let t = unsafe { trail.as_mut() }.ok_or_else(|| Fail::null("trail"))?;
        t.trail.clear();
        Ok(())
    })
}

/// Writes to `out_place` where it was at `time`, between the two places it was seen at nearest to that: where to draw it again,
/// faint, as it was. A time before or after all of the trail gives its first or last place. Returns false for an empty trail.
///
/// # Safety
/// `trail` is null or live; `out_place` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_trail3d_at(
    trail: *const RuinTrail3d,
    time: f32,
    out_place: *mut RuinTransform3d,
) -> bool {
    guard(false, || {
        // SAFETY: the caller promises null or a live trail.
        let t = unsafe { trail.as_ref() }.ok_or_else(|| Fail::null("trail"))?;
        let Some(at) = t.trail.at(time) else {
            return Ok(false);
        };
        // SAFETY: the caller promises a null/writable output.
        unsafe { put(out_place, RuinTransform3d::from(at)) };
        Ok(true)
    })
}

/// Writes to `out_at` and `out_way` the place `t` of the way along the curve that `ruin_view3d_spline` draws, and the way it goes
/// there, a unit long: a train on a rail. A whole number of `t` is a knot. No knots return `RUIN_ERROR_RANGE`.
///
/// # Safety
/// `knots` points to `count` readable knots, or is null when `count` is 0; `out_at` and `out_way` are null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_spline3d_at(
    knots: *const RuinKnot3d,
    count: usize,
    ends: RuinPolyline,
    t: f32,
    out_at: *mut RuinVec3,
    out_way: *mut RuinVec3,
) -> RuinStatus {
    status(|| {
        // SAFETY: the caller promises `count` knots.
        let spline = unsafe { spline_of(knots, count, ends) }?;
        if spline.knots.is_empty() || !t.is_finite() {
            return Err(Fail::range("a place on a curve with no knots, or that isn't a number"));
        }
        // SAFETY: the caller promises null/writable outputs.
        unsafe {
            put(out_at, from_vec3(spline.at(t)));
            put(out_way, from_vec3(spline.way(t)));
        }
        Ok(())
    })
}

/// Writes to `out_hit` where the ray from `from` the way `way` first meets `mesh` (`ruin_view3d_ray` has the pointer's), for what
/// the heat is under it. Returns false, and leaves `out_hit` as it is, when it doesn't.
///
/// # Safety
/// `mesh` is null or live; `out_hit` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_mesh3d_hit(
    mesh: *const RuinMesh3d,
    from: RuinVec3,
    way: RuinVec3,
    out_hit: *mut RuinMeshHit3d,
) -> bool {
    guard(false, || {
        // SAFETY: the caller promises null or a live mesh.
        let mesh = unsafe { mesh_of(mesh) }?;
        let Some(hit) = mesh.hit([vec3(from), vec3(way)]) else {
            return Ok(false);
        };
        let hit = RuinMeshHit3d {
            at: from_vec3(hit.at),
            distance: hit.far,
            corners: hit.corners,
            weights: hit.weights,
        };
        // SAFETY: the caller promises a null/writable output.
        unsafe { put(out_hit, hit) };
        Ok(true)
    })
}

/// The camera of a small view with a cube in it (`ruin_view3d_view_cube`) that shows which way `camera` looks.
#[unsafe(no_mangle)]
pub extern "C" fn ruin_view_cube_camera(camera: RuinCamera) -> RuinCamera {
    ViewCube::new(&camera.into()).camera().into()
}

/// Writes to `out_way` the way from the cube's middle to its side under a point `x` right of and `y` below the top left of its
/// view, `width` by `height` (`ruin_document_gizmo_input` has all four): 1, 0 or -1 along each axis, for one of its 6 faces, 12 edges
/// and 8 corners. `camera` is the one the cube shows, or its own. Returns false, and writes zeros, when the point isn't on the
/// cube. A click there turns the view to it (`ruin_orbit3d_look_from`).
///
/// # Safety
/// `out_way` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_view_cube_side(
    camera: RuinCamera,
    width: f32,
    height: f32,
    x: f32,
    y: f32,
    out_way: *mut RuinVec3,
) -> bool {
    guard(false, || {
        let side = ViewCube::new(&camera.into()).side(ruin::layout::Rect::new(0.0, 0.0, width, height), [x, y]);
        // SAFETY: the caller promises a null/writable output.
        unsafe { put(out_way, side.map(|s| from_vec3(s.way())).unwrap_or_default()) };
        Ok(side.is_some())
    })
}
