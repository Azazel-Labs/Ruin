//! The kinds of curve that become a spline's knots: `ruin_spline3d_fit` and the others. Each returns how many knots its curve
//! has, of which it writes the first `capacity`, for `ruin_view3d_spline` and all else that takes knots.
#![cfg_attr(abi, values(RuinSplineFit = RUIN_SPLINE_FIT_*))]

use ruin::view3d::show::{Spline, SplineFit};

use crate::effect_shapes::{RuinPolyline, polyline};
use crate::ffi::{Fail, guard, slice};
use crate::show3d::RuinKnot3d;
use crate::views3d::{RuinVec3, vec3};

/// Through each point: the usual Catmull-Rom curve.
pub const RUIN_SPLINE_FIT_THROUGH: u32 = 0;
/// Through each point, without overshooting or looping where some are close together: the centripetal Catmull-Rom curve.
pub const RUIN_SPLINE_FIT_CENTRIPETAL: u32 = 1;
/// Past the points rather than through them, but for an open curve's ends, and the smoothest, so a camera on it doesn't jerk: the
/// uniform cubic B-spline.
pub const RUIN_SPLINE_FIT_B_SPLINE: u32 = 2;
/// Through each point, with the tension, continuity and bias of animation tools (Kochanek-Bartels).
pub const RUIN_SPLINE_FIT_TCB: u32 = 3;

/// How a curve is fitted to points (`ruin_spline3d_fit`). All zeros are the usual curve through them. The last three are for
/// `RUIN_SPLINE_FIT_TCB`, each from -1 to 1: a `tension` of 1 is straight lines, a `continuity` other than 0 makes corners, and a `bias`
/// above 0 swings past a point before it turns.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RuinSplineFit3d {
    /// A `RUIN_SPLINE_FIT_` value.
    #[cfg_attr(abi, values(RuinSplineFit))]
    pub kind: u32,
    pub tension: f32,
    pub continuity: f32,
    pub bias: f32,
}

/// Writes the first `capacity` knots of `spline`, and returns how many it has.
///
/// # Safety
/// `out_knots` is null or writable for `capacity` knots.
unsafe fn write(spline: &Spline, out_knots: *mut RuinKnot3d, capacity: usize) -> usize {
    if !out_knots.is_null() {
        for (i, k) in spline.knots.iter().enumerate().take(capacity) {
            // SAFETY: the caller promises room for `capacity` knots.
            unsafe { out_knots.add(i).write(RuinKnot3d::from(*k)) };
        }
    }
    spline.knots.len()
}

/// Writes to `out_knots` the curve that `fit` makes of `count` points, one knot for each, and returns how many: a camera's path
/// through places somebody clicked. It writes the first `capacity`. With `RUIN_POLYLINE_CLOSED` for `ends` it goes on to the first
/// point again; give the same `ends` to what draws it. An `ends` or a kind of fit
/// that there isn't returns 0, with `RUIN_ERROR_RANGE` for `ruin_last_status`.
///
/// # Safety
/// `points` points to `count` readable points, or is null when `count` is 0; `out_knots` is null or writable for `capacity` knots.
#[unsafe(no_mangle)]
#[cfg_attr(abi, count(points = count, out_knots = capacity))]
pub unsafe extern "C" fn ruin_spline3d_fit(
    points: *const RuinVec3,
    count: usize,
    ends: RuinPolyline,
    fit: RuinSplineFit3d,
    out_knots: *mut RuinKnot3d,
    capacity: usize,
) -> usize {
    guard(0, || {
        let fit = match fit.kind {
            RUIN_SPLINE_FIT_THROUGH => SplineFit::Through,
            RUIN_SPLINE_FIT_CENTRIPETAL => SplineFit::Centripetal,
            RUIN_SPLINE_FIT_B_SPLINE => SplineFit::BSpline,
            RUIN_SPLINE_FIT_TCB => SplineFit::Tcb {
                tension: fit.tension,
                continuity: fit.continuity,
                bias: fit.bias,
            },
            k => return Err(Fail::range(format!("{k} isn't a RUIN_SPLINE_FIT_ value"))),
        };
        // SAFETY: the caller promises `count` points.
        let points: Vec<_> = unsafe { slice(points, count) }?.iter().map(|p| vec3(*p)).collect();
        // SAFETY: the caller promises room for `capacity` knots.
        Ok(unsafe { write(&Spline::fit(&points, fit, polyline(ends)?), out_knots, capacity) })
    })
}

/// Writes to `out_knots` the curve through `count` points that goes past each at its place in `speeds`, in scene units a span: a
/// Hermite curve, as game engines and animation tools keep them. Returns how many knots that is, one for each point, of which it
/// writes the first `capacity`.
///
/// # Safety
/// `points` and `speeds` each point to `count` readable values, or are null when `count` is 0; `out_knots` is null or writable for
/// `capacity` knots.
#[unsafe(no_mangle)]
#[cfg_attr(abi, count(points = count, speeds = count, out_knots = capacity))]
pub unsafe extern "C" fn ruin_spline3d_hermite(
    points: *const RuinVec3,
    speeds: *const RuinVec3,
    count: usize,
    out_knots: *mut RuinKnot3d,
    capacity: usize,
) -> usize {
    guard(0, || {
        // SAFETY: the caller promises `count` of each.
        let (points, speeds) = unsafe { (slice(points, count)?, slice(speeds, count)?) };
        let both: Vec<_> = points.iter().zip(speeds).map(|(p, s)| [vec3(*p), vec3(*s)]).collect();
        let spline = Spline::hermite(&both, ruin::fx::Polyline::Open);
        // SAFETY: the caller promises room for `capacity` knots.
        Ok(unsafe { write(&spline, out_knots, capacity) })
    })
}

/// Writes to `out_knots` quadratic Bezier curves end to end, as fonts and SVG's `Q` have them: `points` are a point on the curve,
/// the one that pulls it, the next on the curve and so on, `count` in all. Returns how many knots that is, one for each point on the
/// curve, of which it writes the first `capacity`.
///
/// # Safety
/// `points` points to `count` readable points, or is null when `count` is 0; `out_knots` is null or writable for `capacity` knots.
#[unsafe(no_mangle)]
#[cfg_attr(abi, count(points = count, out_knots = capacity))]
pub unsafe extern "C" fn ruin_spline3d_quadratic(
    points: *const RuinVec3,
    count: usize,
    out_knots: *mut RuinKnot3d,
    capacity: usize,
) -> usize {
    guard(0, || {
        // SAFETY: the caller promises `count` points.
        let points: Vec<_> = unsafe { slice(points, count) }?.iter().map(|p| vec3(*p)).collect();
        // SAFETY: the caller promises room for `capacity` knots.
        Ok(unsafe { write(&Spline::quadratic(&points), out_knots, capacity) })
    })
}

/// Writes to `out_knots` the way of something thrown from `from` at `speed`, for `seconds`, with `gravity` pulling it and no air: a
/// grenade's, a jump's. Place `t` of it (`ruin_spline3d_at`) is where it is after `t * seconds`. Returns how many knots that is, 2,
/// of which it writes the first `capacity`.
///
/// # Safety
/// `out_knots` is null or writable for `capacity` knots.
#[unsafe(no_mangle)]
#[cfg_attr(abi, count(out_knots = capacity))]
pub unsafe extern "C" fn ruin_spline3d_thrown(
    from: RuinVec3,
    speed: RuinVec3,
    gravity: RuinVec3,
    seconds: f32,
    out_knots: *mut RuinKnot3d,
    capacity: usize,
) -> usize {
    guard(0, || {
        let spline = Spline::thrown(vec3(from), vec3(speed), vec3(gravity), seconds);
        // SAFETY: the caller promises room for `capacity` knots.
        Ok(unsafe { write(&spline, out_knots, capacity) })
    })
}

/// Writes to `out_knots` a curve `radius` from the line between `from` and `to` that winds round it `turns` times on its way,
/// counterclockwise looking down it from `to`, or the other way for less than 0: a spring, a spiral stair. It starts on the side
/// that `across` is, or on any for zeros. Returns how many knots that is, about 8 a turn, of which it writes the first `capacity`:
/// none when `from` and `to` are one place.
///
/// # Safety
/// `out_knots` is null or writable for `capacity` knots.
#[unsafe(no_mangle)]
#[cfg_attr(abi, count(out_knots = capacity))]
pub unsafe extern "C" fn ruin_spline3d_helix(
    from: RuinVec3,
    to: RuinVec3,
    across: RuinVec3,
    radius: f32,
    turns: f32,
    out_knots: *mut RuinKnot3d,
    capacity: usize,
) -> usize {
    guard(0, || {
        let spline = Spline::helix([vec3(from), vec3(to)], vec3(across), radius, turns);
        // SAFETY: the caller promises room for `capacity` knots.
        Ok(unsafe { write(&spline, out_knots, capacity) })
    })
}
