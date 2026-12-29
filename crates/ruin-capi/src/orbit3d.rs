//! A camera that turns round what it looks at, as the mouse, a finger and the keys move it over a 3D view.
//!
//! ```c
//! RuinOrbit3d look = {.target = {0, 0, 0}, .yaw_deg = 30, .pitch_deg = 25, .distance = 12};
//! // Each frame, after the input:
//! if (ruin_gizmos_busy(gizmos)) {
//!     ruin_document_leave_orbit3d(doc, view, 1);   // the drag is a gizmo's
//! } else {
//!     RuinOrbited3d did = ruin_document_orbit3d(doc, view, 1, &look);
//!     if (did.clicked) ruin_view3d_pick(doc, view, did.x, did.y, &picked);
//! }
//! ```

#![cfg_attr(abi, element(no = "a 3D view has a type of its own, made from its element"))]

use ruin::Change;
use ruin::view3d::Orbit;
use ruin::view3d::show::CubeSide;

use crate::document::{RuinDocument, RuinNode};
use crate::domain::user_of;
use crate::ffi::{Fail, RUIN_CHANGE_FAILED, RUIN_CHANGED, RUIN_UNCHANGED, RuinChange, guard, with, with_change};
use crate::views3d::{RuinCamera, RuinVec3, from_vec3, vec3, view};

/// A camera `distance` from `target`, `yaw_deg` degrees round it (0 looks along -z, 90 from +x) and `pitch_deg` above it (90 looks
/// straight down). `fov_deg` is what it sees from top to bottom, 0 for 45, and with `flat` it has no perspective, what's at
/// `target` as big as it was. Turning keeps the pitch from `least_pitch` to `most_pitch`, and zooming the distance from
/// `least_distance` to `most_distance`; both 0 is any. `speed` is how many degrees it turns for each pixel dragged, 0 for 0.3. The
/// host may change any of it at any time, to go somewhere else.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RuinOrbit3d {
    pub target: RuinVec3,
    pub yaw_deg: f32,
    pub pitch_deg: f32,
    pub distance: f32,
    pub fov_deg: f32,
    pub least_pitch: f32,
    pub most_pitch: f32,
    pub least_distance: f32,
    pub most_distance: f32,
    pub speed: f32,
    pub flat: bool,
}

/// What `ruin_document_orbit3d` did: whether the camera moved, and whether the user clicked the view (pressed and let go without
/// dragging), at `x` and `y` in target pixels, as `ruin_view3d_pick` takes them.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RuinOrbited3d {
    pub change: RuinChange,
    pub clicked: bool,
    pub x: f32,
    pub y: f32,
}

impl From<RuinOrbit3d> for Orbit {
    fn from(o: RuinOrbit3d) -> Orbit {
        let mut to = Orbit::new(vec3(o.target), o.yaw_deg, o.pitch_deg, o.distance);
        if o.fov_deg != 0.0 {
            to.fov_deg = o.fov_deg;
        }
        if [o.least_pitch, o.most_pitch] != [0.0; 2] {
            to.pitches = [o.least_pitch, o.most_pitch];
        }
        if [o.least_distance, o.most_distance] != [0.0; 2] {
            to.distances = [o.least_distance, o.most_distance];
        }
        if o.speed != 0.0 {
            to.speed = o.speed;
        }
        to.flat = o.flat;
        to
    }
}

/// Changes `orbit` with `f`, where it looks from alone: what the host left at 0 stays so.
///
/// # Safety
/// `orbit` is null or readable and writable.
unsafe fn moved<T>(orbit: *mut RuinOrbit3d, f: impl FnOnce(&mut Orbit) -> Result<T, Fail>) -> Result<T, Fail> {
    // SAFETY: passed on from the caller.
    let o = unsafe { orbit.as_mut() }.ok_or_else(|| Fail::null("orbit"))?;
    let mut to = Orbit::from(*o);
    let did = f(&mut to)?;
    o.target = from_vec3(to.target);
    (o.yaw_deg, o.pitch_deg, o.distance) = (to.yaw_deg, to.pitch_deg, to.distance);
    Ok(did)
}

/// As [`moved`], for a call that says whether it changed anything.
///
/// # Safety
/// As [`moved`].
unsafe fn moving(orbit: *mut RuinOrbit3d, f: impl FnOnce(&mut Orbit) -> Change) -> RuinChange {
    guard(RUIN_CHANGE_FAILED, || {
        // SAFETY: passed on from the caller.
        let did = unsafe { moved(orbit, |o| Ok(f(o))) }?;
        Ok(if did.changed() { RUIN_CHANGED } else { RUIN_UNCHANGED })
    })
}

/// Moves `orbit` as `user` (1 to 8) drags, scrolls, pinches and types in 3D view `node`, and points the view's camera from there,
/// making `node` a 3D view if it isn't one. Call it each frame, between the input and the update. A drag turns it, and with Shift
/// moves it across; the wheel goes nearer to what's under the pointer, and farther; two fingers do all three; the arrow keys turn
/// it and Page Up and Page Down go nearer and farther while the view has the focus (give it `tabindex="0"` and
/// `navkeys="app"`). `touch-action: none` on it keeps a finger there from scrolling the page. Where gizmos are drawn in the view,
/// draw them first, and while they're busy (`ruin_gizmos_busy`) call `ruin_document_leave_orbit3d` instead.
///
/// # Safety
/// `doc` is null or live; `orbit` is null or readable and writable.
#[unsafe(no_mangle)]
#[cfg_attr(abi, inout(orbit))]
pub unsafe extern "C" fn ruin_document_orbit3d(
    doc: *mut RuinDocument,
    node: RuinNode,
    user: u32,
    orbit: *mut RuinOrbit3d,
) -> RuinOrbited3d {
    const NONE: RuinOrbited3d = RuinOrbited3d {
        change: RUIN_CHANGE_FAILED,
        clicked: false,
        x: 0.0,
        y: 0.0,
    };
    // SAFETY: the caller promises a live/null document and a null or readable and writable orbit.
    unsafe {
        with(doc, NONE, |d| {
            let (n, user) = (d.node(node)?, user_of(user)?);
            let did = moved(orbit, |o| Ok(d.doc.orbit3d(n, user, o)))?;
            let (x, y) = did.click.unwrap_or_default();
            Ok(RuinOrbited3d {
                change: if did.moved { RUIN_CHANGED } else { RUIN_UNCHANGED },
                clicked: did.click.is_some(),
                x: x * d.scale,
                y: y * d.scale,
            })
        })
    }
}

/// Leaves `user`'s input so far to something else drawn in 3D view `node`, such as a gizmo that's being dragged:
/// `ruin_document_orbit3d` doesn't act on it, and until they press again a drag doesn't turn the camera and letting go isn't a
/// click. Answers whether they had a press to let go of.
///
/// # Safety
/// `doc` is null or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_leave_orbit3d(doc: *mut RuinDocument, node: RuinNode, user: u32) -> RuinChange {
    // SAFETY: the caller promises a live/null document.
    unsafe {
        with_change(doc, |d| {
            let n = view(d, node)?;
            Ok(d.doc.leave_orbit3d(n, user_of(user)?))
        })
    }
}

/// What `orbit` sees now, for a view the host turns itself (`ruin_view3d_set_camera`).
#[unsafe(no_mangle)]
pub extern "C" fn ruin_orbit3d_camera(orbit: RuinOrbit3d) -> RuinCamera {
    Orbit::from(orbit).camera().into()
}

/// Turns `orbit` as a drag `x` pixels right and `y` down does: what's under the pointer goes with it.
///
/// # Safety
/// `orbit` is null or readable and writable.
#[unsafe(no_mangle)]
#[cfg_attr(abi, inout(orbit))]
pub unsafe extern "C" fn ruin_orbit3d_turn(orbit: *mut RuinOrbit3d, x: f32, y: f32) -> RuinChange {
    // SAFETY: passed on from the caller.
    unsafe { moving(orbit, |o| o.turn([x, y])) }
}

/// Moves `orbit` across what it looks at as a drag `x` pixels right and `y` down does, in a view `height` pixels high.
///
/// # Safety
/// `orbit` is null or readable and writable.
#[unsafe(no_mangle)]
#[cfg_attr(abi, inout(orbit))]
pub unsafe extern "C" fn ruin_orbit3d_pan(orbit: *mut RuinOrbit3d, x: f32, y: f32, height: f32) -> RuinChange {
    // SAFETY: passed on from the caller.
    unsafe { moving(orbit, |o| o.pan([x, y], height)) }
}

/// Takes `orbit` `times` nearer (less than 1 goes farther), toward what's `x` pixels right of the middle of a view `height` pixels
/// high and `y` below it, which stays where it is on the screen. Zeros for both go straight on.
///
/// # Safety
/// `orbit` is null or readable and writable.
#[unsafe(no_mangle)]
#[cfg_attr(abi, inout(orbit))]
pub unsafe extern "C" fn ruin_orbit3d_zoom(
    orbit: *mut RuinOrbit3d,
    times: f32,
    x: f32,
    y: f32,
    height: f32,
) -> RuinChange {
    // SAFETY: passed on from the caller.
    unsafe { moving(orbit, |o| o.zoom(times, [x, y], height)) }
}

/// Turns `orbit` toward looking from `side`, a view cube's (`ruin_view_cube_side`), as far as it gets in `seconds`: quickly at first and
/// slower as it comes there, in about a third of a second. Call it each frame after a click on the cube until it answers
/// `RUIN_UNCHANGED`. An infinite `seconds` goes at once. A side of all zeros fails.
///
/// # Safety
/// `orbit` is null or readable and writable.
#[unsafe(no_mangle)]
#[cfg_attr(abi, inout(orbit))]
pub unsafe extern "C" fn ruin_orbit3d_look_from(orbit: *mut RuinOrbit3d, side: RuinVec3, seconds: f32) -> RuinChange {
    guard(RUIN_CHANGE_FAILED, || {
        let side = CubeSide::new(vec3(side)).ok_or_else(|| Fail::range("a side of no direction"))?;
        // SAFETY: passed on from the caller.
        let did = unsafe { moved(orbit, |o| Ok(o.look_from(side, seconds))) }?;
        Ok(if did.changed() { RUIN_CHANGED } else { RUIN_UNCHANGED })
    })
}
