//! Handles that shape volumes: a box by its corners, a cylinder, a capsule, a cone, and a perimeter volume, which is an outline on
//! the floor and how high it stands. They're called as the other handles are, between `ruin_gizmos_begin` and `ruin_gizmos_end`:
//!
//! ```c
//! RuinVec3 points[64] = {{0, 0, 0}, {4, 0, 0}, {4, 0, 3}, {0, 0, 3}};  // room for the corners that are added
//! size_t count = 4;
//! float height = 2;
//! RuinVec3 up = {0, 1, 0};
//! // Each frame, a null style having every handle:
//! RuinEdit edit = ruin_gizmos_prism(gizmos, 9, place, points, &count, 64, up, &height, NULL);
//! if (edit.phase == RUIN_EDIT_ENDED) { /* one undo step: from ruin_gizmos_prism_before to what it is now */ }
//! // When Delete is pressed:
//! size_t corner;
//! if (ruin_gizmos_picked_corner(gizmos, 9, &corner)) { /* take points[corner] out, if more than three are left */ }
//! ```

#![cfg_attr(abi, values(RuinBoxHandles = RUIN_BOX_HANDLES_*))]
#![cfg_attr(abi, flags(RuinPrismOff = RUIN_PRISM_NO_*))]

use ruin::view3d::gizmo::{BoxHandles, Edit, GizmoFrame, HandleStyle, Prism, PrismGizmo, Rod};

use crate::ffi::{Fail, RUIN_CHANGED, RuinStatus, guard, put, slice, with, with_status};
use crate::gizmos3d::{
    BOX, FAILED, Kind, RuinEdit, RuinGizmos, RuinHandleStyle, direction, edits, finite3, or_color, style_of,
};
use crate::scenes3d::{RuinTransform3d, transform};
use crate::views3d::{RuinVec3, from_vec3, vec3};

/// A box has a handle on each side.
pub const RUIN_BOX_HANDLES_SIDES: u32 = 0;
/// A box has a handle on each corner, which moves two of the sides that meet there: those that face the camera least.
pub const RUIN_BOX_HANDLES_CORNERS: u32 = 1;
/// A box has a handle on each side and each corner.
pub const RUIN_BOX_HANDLES_ALL: u32 = 2;

/// A perimeter volume's corners can't be dragged.
pub const RUIN_PRISM_NO_CORNERS: u32 = 1;
/// Its walls can't be.
pub const RUIN_PRISM_NO_WALLS: u32 = 2;
/// A drag from an edge of its floor doesn't add a corner.
pub const RUIN_PRISM_NO_ADDING: u32 = 4;
/// A corner dragged onto the one beside it isn't taken out.
pub const RUIN_PRISM_NO_REMOVING: u32 = 8;
/// Its top can't be dragged up and down.
pub const RUIN_PRISM_NO_TOP: u32 = 16;
/// Its bottom can't be.
pub const RUIN_PRISM_NO_BOTTOM: u32 = 32;

/// No corner of a perimeter volume, for `ruin_gizmos_pick_corner`.
pub const RUIN_NO_CORNER: usize = usize::MAX;

/// A shape round the line from `a` to `b`, `radius_a` round it at `a` and `radius_b` at `b`: a cylinder, a cone, a capsule.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RuinRod3d {
    pub a: RuinVec3,
    pub b: RuinVec3,
    pub radius_a: f32,
    pub radius_b: f32,
}

/// Which handles a perimeter volume has, and how they look. All zeros is every one, as Ruin draws them. `crossed` is its
/// outline's color while that crosses itself, straight-alpha RGBA8 with red in the low byte, 0 for Ruin's own. `off` turns
/// kinds of handles off, `RUIN_PRISM_NO_` values or'ed together: they aren't drawn, and can't be dragged. What `style` has
/// locked is of the volume's own axes.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RuinPrismGizmo {
    pub style: RuinHandleStyle,
    pub crossed: u32,
    #[cfg_attr(abi, values(RuinPrismOff))]
    pub off: u32,
}

const ROD: Kind<RuinRod3d, Rod> = (rod_of, |r| RuinRod3d {
    a: from_vec3(r.a),
    b: from_vec3(r.b),
    radius_a: r.radii[0],
    radius_b: r.radii[1],
});

fn rod_of(r: RuinRod3d) -> Result<Rod, Fail> {
    let radii = [r.radius_a, r.radius_b];
    if !radii.iter().all(|r| *r >= 0.0 && r.is_finite()) {
        return Err(Fail::range(format!("radii of {radii:?}")));
    }
    Ok(Rod {
        a: finite3(vec3(r.a), "an end")?,
        b: finite3(vec3(r.b), "an end")?,
        radii,
    })
}

/// The gizmo `g` describes, or for null the one all zeros do.
///
/// # Safety
/// `g` is null or readable.
unsafe fn prism_gizmo_of(g: *const RuinPrismGizmo) -> Result<PrismGizmo, Fail> {
    let own = PrismGizmo::default();
    // SAFETY: the caller promises null or a readable gizmo.
    let Some(g) = (unsafe { g.as_ref() }) else {
        return Ok(own);
    };
    let known = RUIN_PRISM_NO_CORNERS
        | RUIN_PRISM_NO_WALLS
        | RUIN_PRISM_NO_ADDING
        | RUIN_PRISM_NO_REMOVING
        | RUIN_PRISM_NO_TOP
        | RUIN_PRISM_NO_BOTTOM;
    if g.off & !known != 0 {
        return Err(Fail::range(format!("{} isn't made of RUIN_PRISM_NO_ values", g.off)));
    }
    let on = |no: u32| g.off & no == 0;
    Ok(PrismGizmo {
        // SAFETY: it's a field of what's readable.
        style: unsafe { style_of(&g.style) }?,
        crossed: or_color(g.crossed, own.crossed),
        corners: on(RUIN_PRISM_NO_CORNERS),
        walls: on(RUIN_PRISM_NO_WALLS),
        adds: on(RUIN_PRISM_NO_ADDING),
        removes: on(RUIN_PRISM_NO_REMOVING),
        top: on(RUIN_PRISM_NO_TOP),
        bottom: on(RUIN_PRISM_NO_BOTTOM),
    })
}

/// Draws a box as `ruin_gizmos_bounds` does, with the handles `handles` says (`RUIN_BOX_HANDLES_`): on its sides, its corners or
/// both. With `from_middle` in the frame's input, the sides across from the ones dragged go as far the other way. The rest is
/// as for `ruin_gizmos_bounds`.
///
/// # Safety
/// As `ruin_gizmos_bounds`.
#[unsafe(no_mangle)]
#[cfg_attr(abi, inout(bounds), optional(style), count(bounds = 2, out_before = 2), values(handles = RuinBoxHandles))]
pub unsafe extern "C" fn ruin_gizmos_bounds_by(
    gizmos: *mut RuinGizmos,
    id: u64,
    place: RuinTransform3d,
    bounds: *mut RuinVec3,
    handles: u32,
    style: *const RuinHandleStyle,
    out_before: *mut RuinVec3,
) -> RuinEdit {
    // SAFETY: passed on from the caller; two points in a row are an array of two.
    unsafe {
        let (now, before) = (bounds.cast::<[RuinVec3; 2]>(), out_before.cast::<[RuinVec3; 2]>());
        let given = || {
            let handles = match handles {
                RUIN_BOX_HANDLES_SIDES => BoxHandles::Sides,
                RUIN_BOX_HANDLES_CORNERS => BoxHandles::Corners,
                RUIN_BOX_HANDLES_ALL => BoxHandles::All,
                h => return Err(Fail::range(format!("{h} isn't a RUIN_BOX_HANDLES_ value"))),
            };
            Ok((transform(&place)?, handles, style_of(style)?))
        };
        edits(gizmos, now, before, BOX, given, |f, bounds, (place, handles, style)| {
            f.bounds_by(id, place, bounds, *handles, style)
        })
    }
}

/// The three calls for a rod.
///
/// # Safety
/// As `ruin_gizmos_axis`, with `rod` for the value.
unsafe fn rod(
    gizmos: *mut RuinGizmos,
    rod: *mut RuinRod3d,
    style: *const RuinHandleStyle,
    out_before: *mut RuinRod3d,
    f: impl FnOnce(&mut GizmoFrame<'_, '_, '_>, &mut Rod, &HandleStyle) -> Edit<Rod>,
) -> RuinEdit {
    // SAFETY: passed on from the caller.
    unsafe { edits(gizmos, rod, out_before, ROD, || style_of(style), f) }
}

/// Draws handles on a cylinder: one at each end that moves it, and four round its middle for how far round it is. It goes by
/// `radius_a`, and a drag makes `radius_b` the same. Of its own axes, which `style` can lock, y goes along it, `a` low and `b`
/// high, and each of the four has a side of x or z. With `from_middle` in the frame's input, the other end goes as far the
/// other way. The rest is as for `ruin_gizmos_axis`.
///
/// # Safety
/// As `ruin_gizmos_axis`, with `cylinder` for the value.
#[unsafe(no_mangle)]
#[cfg_attr(abi, inout(cylinder), optional(style))]
pub unsafe extern "C" fn ruin_gizmos_cylinder(
    gizmos: *mut RuinGizmos,
    id: u64,
    cylinder: *mut RuinRod3d,
    style: *const RuinHandleStyle,
    out_before: *mut RuinRod3d,
) -> RuinEdit {
    // SAFETY: passed on from the caller.
    unsafe {
        rod(gizmos, cylinder, style, out_before, |f, r, style| {
            f.cylinder(id, r, style)
        })
    }
}

/// Draws handles on a capsule, as `ruin_gizmos_cylinder` does on a cylinder. Those at its ends are on its round caps, which go past
/// `a` and `b`.
///
/// # Safety
/// As `ruin_gizmos_axis`, with `capsule` for the value.
#[unsafe(no_mangle)]
#[cfg_attr(abi, inout(capsule), optional(style))]
pub unsafe extern "C" fn ruin_gizmos_capsule(
    gizmos: *mut RuinGizmos,
    id: u64,
    capsule: *mut RuinRod3d,
    style: *const RuinHandleStyle,
    out_before: *mut RuinRod3d,
) -> RuinEdit {
    // SAFETY: passed on from the caller.
    unsafe {
        rod(gizmos, capsule, style, out_before, |f, r, style| {
            f.capsule(id, r, style)
        })
    }
}

/// Draws handles on a cone, whole or with its top cut off (`ruin_view3d_cut_cone`): as `ruin_gizmos_cylinder` does, with four
/// round each end that isn't a tip.
///
/// # Safety
/// As `ruin_gizmos_axis`, with `cone` for the value.
#[unsafe(no_mangle)]
#[cfg_attr(abi, inout(cone), optional(style))]
pub unsafe extern "C" fn ruin_gizmos_cut_cone(
    gizmos: *mut RuinGizmos,
    id: u64,
    cone: *mut RuinRod3d,
    style: *const RuinHandleStyle,
    out_before: *mut RuinRod3d,
) -> RuinEdit {
    // SAFETY: passed on from the caller.
    unsafe { rod(gizmos, cone, style, out_before, |f, r, style| f.cut_cone(id, r, style)) }
}

/// Draws handles on a perimeter volume: an outline of `count` `points` on its floor, standing `height` high along `up`, moved,
/// turned and scaled by `place`. Its corners go along the floor, and one dragged onto the corner beside it is taken out; its
/// walls go in and out; a drag from anywhere on an edge of its floor puts a new corner there; and its top and its bottom go up
/// and down. `gizmo` turns each of those off.
///
/// A drag writes the outline to `points` and `count`, and `height`. `points` has room for `capacity`: with that many, no more
/// are added. Its outline is red while it crosses itself. Each frame of a drag makes it anew from how it was, so a host that
/// won't have that puts back the last one that didn't (`ruin_outline_crosses`), and the drag goes on. When a drag ends,
/// `ruin_gizmos_prism_before` has what it was. Fewer than three points, or a height under 0, fails. The rest is as for
/// `ruin_gizmos_axis`.
///
/// # Safety
/// `gizmos` is null or live, and nothing else uses the document it draws in; `count` and `height` are null or readable and
/// writable; `points` is null or has room for `capacity` readable and writable points, the first `count` of them set; `gizmo`
/// is null or readable.
#[unsafe(no_mangle)]
#[cfg_attr(abi, inout(points, count, height), optional(gizmo), count(points = capacity))]
pub unsafe extern "C" fn ruin_gizmos_prism(
    gizmos: *mut RuinGizmos,
    id: u64,
    place: RuinTransform3d,
    points: *mut RuinVec3,
    count: *mut usize,
    capacity: usize,
    up: RuinVec3,
    height: *mut f32,
    gizmo: *const RuinPrismGizmo,
) -> RuinEdit {
    // SAFETY: the caller promises null or live handles, room for `capacity` points with `count` set, and the rest null or
    // readable and writable.
    unsafe {
        with(gizmos, FAILED, |g| {
            let n = *count.as_ref().ok_or_else(|| Fail::null("count"))?;
            let high = *height.as_ref().ok_or_else(|| Fail::null("height"))?;
            if n > capacity {
                return Err(Fail::range(format!("{n} points in room for {capacity}")));
            }
            if n < 3 {
                return Err(Fail::range(format!("an outline of {n} points")));
            }
            if !(high >= 0.0 && high.is_finite()) {
                return Err(Fail::range(format!("a height of {high}")));
            }
            let mut prism = Prism {
                points: outline(slice(points, n)?)?,
                up: direction(up)?,
                height: high,
            };
            let place = transform(&place)?;
            let mut gizmo = prism_gizmo_of(gizmo)?;
            // One that a drag has added is among them already, and goes on.
            let adding = g.kit.busy() && g.kit.before_prism().is_some_and(|was| was.points.len() < capacity);
            gizmo.adds &= n < capacity || adding;
            let edit = g.draw(|frame| {
                let edit = frame.prism(id, &place, &mut prism, &gizmo);
                RuinEdit::of(edit.phase, edit.changed)
            })?;
            if edit.change == RUIN_CHANGED {
                if prism.points.len() > capacity {
                    return Err(Fail::range(format!(
                        "{} points in room for {capacity}",
                        prism.points.len()
                    )));
                }
                for (i, p) in prism.points.iter().enumerate() {
                    points.add(i).write(from_vec3(*p));
                }
                count.write(prism.points.len());
                height.write(prism.height);
            }
            Ok(edit)
        })
    }
}

/// The outline of the perimeter volume that `ruin_gizmos_prism` dragged last as it was when the drag began, its number of points
/// in `count` and its height in `out_height` when they're non-null: what an undo step keeps once it ends. Valid until the next
/// `ruin_gizmos_begin`, or the next call of this. Null when none was dragged.
///
/// # Safety
/// `gizmos` is null or live; `count` and `out_height` are null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_gizmos_prism_before(
    gizmos: *mut RuinGizmos,
    count: *mut usize,
    out_height: *mut f32,
) -> *const RuinVec3 {
    // SAFETY: the caller promises a null or live handle and null or writable outputs.
    unsafe {
        put(count, 0);
        put(out_height, 0.0);
        with(gizmos, std::ptr::null(), |g| {
            let Some(was) = g.kit.before_prism() else {
                return Ok(std::ptr::null());
            };
            g.corners.clear();
            g.corners.extend(was.points.iter().map(|p| from_vec3(*p)));
            put(count, g.corners.len());
            put(out_height, was.height);
            Ok(g.corners.as_ptr())
        })
    }
}

/// Whether a corner of perimeter volume `id` is picked, for an editor's Delete key, and which, in `out_corner` when it's
/// non-null. A press on a corner picks it, and one anywhere else in the view lets go of it.
///
/// # Safety
/// `gizmos` is null or live; `out_corner` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_gizmos_picked_corner(gizmos: *mut RuinGizmos, id: u64, out_corner: *mut usize) -> bool {
    // SAFETY: the caller promises a null or live handle and a null or writable output.
    unsafe {
        with(gizmos, false, |g| {
            let corner = g.kit.picked_corner(id);
            put(out_corner, corner.unwrap_or(0));
            Ok(corner.is_some())
        })
    }
}

/// Picks corner `corner` of perimeter volume `id`, or with `RUIN_NO_CORNER` none of its corners. Once one is removed, the next
/// has its number.
///
/// # Safety
/// `gizmos` is null or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_gizmos_pick_corner(gizmos: *mut RuinGizmos, id: u64, corner: usize) -> RuinStatus {
    // SAFETY: the caller promises a null or live handle.
    unsafe {
        with_status(gizmos, |g| {
            g.kit.pick_corner(id, (corner != RUIN_NO_CORNER).then_some(corner));
            Ok(())
        })
    }
}

/// Whether the outline through `count` `points` crosses itself, seen along `up`, so that it has no inside to speak of. One that
/// only touches itself doesn't.
///
/// # Safety
/// `points` points to `count` readable points, or is null when `count` is 0.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_outline_crosses(points: *const RuinVec3, count: usize, up: RuinVec3) -> bool {
    guard(false, || {
        // SAFETY: the caller promises `count` points.
        let points = outline(unsafe { slice(points, count) }?)?;
        Ok(Prism {
            points,
            up: direction(up)?,
            height: 0.0,
        }
        .crosses())
    })
}

fn outline(points: &[RuinVec3]) -> Result<Vec<ruin::view3d::Vec3>, Fail> {
    points.iter().map(|p| finite3(vec3(*p), "a point")).collect()
}
