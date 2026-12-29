//! Round solids, outlines pulled up and meshes as wires: `ruin_view3d_wedge` and the others.

use ruin::view3d::{Torus, Vec3, Wedge, WedgeHeight};

use crate::document::RuinDocument;
use crate::ffi::{Fail, RuinStatus, slice, with_status};
use crate::models3d::{RuinMesh3d, mesh_of};
use crate::scenes3d::{RuinTransform3d, transform};
use crate::views3d::{RuinVec3, add, vec3};

/// A slice of a ball or of a cylinder round `at`, facing `way`: what a guard sees, a turret's reach. It goes from `from` to `to`
/// scene units out, and `across_deg` degrees from its left edge to its right, up to 360. With `high_deg` it's a slice of a ball,
/// that many degrees from its lowest edge to its highest, up to 180. With 0 there it's a slice of a cylinder, `height` scene units
/// high, half above `at` and half below. `up` is which side is its top, made square to `way`: zeros are up the scene.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RuinWedge3d {
    pub at: RuinVec3,
    pub way: RuinVec3,
    pub up: RuinVec3,
    pub from: f32,
    pub to: f32,
    pub across_deg: f32,
    pub high_deg: f32,
    pub height: f32,
}

/// A donut round `center`, or part of one. `axis` is the way through its hole, `radius` how far the middle of its tube is from
/// `center`, and `thick` how far its skin is from there, in scene units. Part of one starts at direction `from`, made square to
/// `axis`, and goes `sweep_deg` degrees round, counterclockwise looking down `axis` toward it, or the other way for less than 0:
/// its ends are closed. A `sweep_deg` of 0 or 360 is all of it.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RuinTorus3d {
    pub center: RuinVec3,
    pub axis: RuinVec3,
    pub from: RuinVec3,
    pub radius: f32,
    pub thick: f32,
    pub sweep_deg: f32,
}

fn wedge(w: RuinWedge3d) -> Wedge {
    let up = match vec3(w.up) {
        [0.0, 0.0, 0.0] => [0.0, 1.0, 0.0],
        up => up,
    };
    Wedge {
        at: vec3(w.at),
        way: vec3(w.way),
        up,
        reach: [w.from, w.to],
        across_deg: w.across_deg,
        height: match w.high_deg {
            0.0 => WedgeHeight::Units(w.height),
            deg => WedgeHeight::Degrees(deg),
        },
    }
}

fn torus(t: RuinTorus3d) -> Torus {
    let whole = Torus::new(vec3(t.center), vec3(t.axis), t.radius, t.thick);
    match t.sweep_deg {
        0.0 => whole,
        sweep => whole.part(vec3(t.from), sweep),
    }
}

/// The outline at `points`.
///
/// # Safety
/// `points` points to `count` readable points, or is null when `count` is 0.
unsafe fn outline(points: *const RuinVec3, count: usize) -> Result<Vec<Vec3>, Fail> {
    // SAFETY: passed on from the caller.
    Ok(unsafe { slice(points, count) }?.iter().copied().map(vec3).collect())
}

/// Adds a solid wedge, in the fill, shaded by the light: with a see-through fill, what a guard sees. It has no stroke, and one
/// with nothing in it draws nothing.
///
/// # Safety
/// `doc` is null or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_view3d_wedge(doc: *mut RuinDocument, wedge: RuinWedge3d) -> RuinStatus {
    let w = self::wedge(wedge);
    // SAFETY: the caller promises a live/null document.
    unsafe {
        with_status(doc, |d| {
            add(d, |draw| {
                draw.wedge(&w);
            })
        })
    }
}

/// Adds a wedge's edges, in the stroke, with the middle of a ball's far side.
///
/// # Safety
/// `doc` is null or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_view3d_wire_wedge(doc: *mut RuinDocument, wedge: RuinWedge3d) -> RuinStatus {
    let w = self::wedge(wedge);
    // SAFETY: the caller promises a live/null document.
    unsafe {
        with_status(doc, |d| {
            add(d, |draw| {
                draw.wire_wedge(&w);
            })
        })
    }
}

/// Whether `point` is in `wedge`: whether the guard sees it. One with nothing in it holds nothing.
#[unsafe(no_mangle)]
pub extern "C" fn ruin_wedge3d_holds(wedge: RuinWedge3d, point: RuinVec3) -> bool {
    self::wedge(wedge).holds(vec3(point))
}

/// Adds a solid donut, or part of one, in the fill, shaded by the light. It has no stroke, and one with no size draws nothing.
///
/// # Safety
/// `doc` is null or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_view3d_torus(doc: *mut RuinDocument, torus: RuinTorus3d) -> RuinStatus {
    let t = self::torus(torus);
    // SAFETY: the caller promises a live/null document.
    unsafe {
        with_status(doc, |d| {
            add(d, |draw| {
                draw.torus(&t);
            })
        })
    }
}

/// Adds a donut, or part of one, as lines along its tube and across it, in the stroke.
///
/// # Safety
/// `doc` is null or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_view3d_wire_torus(doc: *mut RuinDocument, torus: RuinTorus3d) -> RuinStatus {
    let t = self::torus(torus);
    // SAFETY: the caller promises a live/null document.
    unsafe {
        with_status(doc, |d| {
            add(d, |draw| {
                draw.wire_torus(&t);
            })
        })
    }
}

/// Adds a ball of radius 1 as `place` puts it, in the fill, shaded by the light: `place.scale` is how far it reaches along each
/// of its own axes, so three different ones stretch it. It has no stroke, and one with no size draws nothing.
///
/// # Safety
/// `doc` is null or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_view3d_ellipsoid(doc: *mut RuinDocument, place: RuinTransform3d) -> RuinStatus {
    // SAFETY: the caller promises a live/null document.
    unsafe {
        with_status(doc, |d| {
            let place = transform(&place)?;
            add(d, |draw| {
                draw.ellipsoid(&place);
            })
        })
    }
}

/// Adds a ball of radius 1 as `place` puts it as three rings, one square to each of its axes, in the stroke.
///
/// # Safety
/// `doc` is null or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_view3d_wire_ellipsoid(doc: *mut RuinDocument, place: RuinTransform3d) -> RuinStatus {
    // SAFETY: the caller promises a live/null document.
    unsafe {
        with_status(doc, |d| {
            let place = transform(&place)?;
            add(d, |draw| {
                draw.wire_ellipsoid(&place);
            })
        })
    }
}

/// Adds half a ball of `radius` round `center`, the half that `way` points at, with a flat bottom, in the fill, shaded by the
/// light: a dome. It has no stroke, and one with no size draws nothing.
///
/// # Safety
/// `doc` is null or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_view3d_half_sphere(
    doc: *mut RuinDocument,
    center: RuinVec3,
    way: RuinVec3,
    radius: f32,
) -> RuinStatus {
    // SAFETY: the caller promises a live/null document.
    unsafe {
        with_status(doc, |d| {
            add(d, |draw| {
                draw.half_sphere(vec3(center), vec3(way), radius);
            })
        })
    }
}

/// Adds half a ball as its edge and two lines over it, in the stroke.
///
/// # Safety
/// `doc` is null or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_view3d_wire_half_sphere(
    doc: *mut RuinDocument,
    center: RuinVec3,
    way: RuinVec3,
    radius: f32,
) -> RuinStatus {
    // SAFETY: the caller promises a live/null document.
    unsafe {
        with_status(doc, |d| {
            add(d, |draw| {
                draw.wire_half_sphere(vec3(center), vec3(way), radius);
            })
        })
    }
}

/// Adds a solid arrow from `from` to its point at `to`, its shaft `radius` thick, in the fill, shaded by the light. It has no
/// stroke, and is as big as it is in the scene from any distance: `ruin_view3d_arrow` adds a flat one whose head keeps its size.
///
/// # Safety
/// `doc` is null or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_view3d_solid_arrow(
    doc: *mut RuinDocument,
    from: RuinVec3,
    to: RuinVec3,
    radius: f32,
) -> RuinStatus {
    // SAFETY: the caller promises a live/null document.
    unsafe {
        with_status(doc, |d| {
            add(d, |draw| {
                draw.solid_arrow(vec3(from), vec3(to), radius);
            })
        })
    }
}

/// Adds a solid arrow's edges, in the stroke.
///
/// # Safety
/// `doc` is null or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_view3d_wire_arrow(
    doc: *mut RuinDocument,
    from: RuinVec3,
    to: RuinVec3,
    radius: f32,
) -> RuinStatus {
    // SAFETY: the caller promises a live/null document.
    unsafe {
        with_status(doc, |d| {
            add(d, |draw| {
                draw.wire_arrow(vec3(from), vec3(to), radius);
            })
        })
    }
}

/// Adds the solid between an outline, `count` corners of a floor in turn, and the same moved by `up`, in the fill, each side
/// shaded flat by the light: a room, a trigger. The corners can go round either way and be at different heights, and the outline can
/// have dents but not cross itself. It has no stroke, and fewer than 3 corners draw nothing.
///
/// # Safety
/// `doc` is null or live; `points` points to `count` readable points, or is null when `count` is 0.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_view3d_prism(
    doc: *mut RuinDocument,
    points: *const RuinVec3,
    count: usize,
    up: RuinVec3,
) -> RuinStatus {
    // SAFETY: the caller promises a live/null document and `count` readable points.
    unsafe {
        with_status(doc, |d| {
            let points = outline(points, count)?;
            add(d, |draw| {
                draw.prism(&points, vec3(up));
            })
        })
    }
}

/// Adds the edges of the solid between an outline and the same moved by `up`, in the stroke.
///
/// # Safety
/// `doc` is null or live; `points` points to `count` readable points, or is null when `count` is 0.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_view3d_wire_prism(
    doc: *mut RuinDocument,
    points: *const RuinVec3,
    count: usize,
    up: RuinVec3,
) -> RuinStatus {
    // SAFETY: the caller promises a live/null document and `count` readable points.
    unsafe {
        with_status(doc, |d| {
            let points = outline(points, count)?;
            add(d, |draw| {
                draw.wire_prism(&points, vec3(up));
            })
        })
    }
}

/// Adds a mesh as its edges, in the stroke, placed by `place`: a collider made of triangles. Only those where it bends by
/// `least_deg` degrees or more are added, with the ones at its border: 0 is every one, and 20 leaves out those inside a flat side or
/// round a smooth one. It finds them each time, so what's drawn every frame goes in a model (`ruin_model3d_begin`) once.
///
/// # Safety
/// `doc` and `mesh` are null or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_view3d_wire_mesh(
    doc: *mut RuinDocument,
    mesh: *const RuinMesh3d,
    place: RuinTransform3d,
    least_deg: f32,
) -> RuinStatus {
    // SAFETY: the caller promises a live/null document and mesh.
    unsafe {
        with_status(doc, |d| {
            let mesh = mesh_of(mesh)?;
            let place = transform(&place)?;
            add(d, |draw| {
                draw.wire_mesh(mesh, &place, least_deg);
            })
        })
    }
}
