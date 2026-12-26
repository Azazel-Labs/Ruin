//! Voxel terrain: ground with caves and overhangs that can be dug into and built on. A `RuinVoxels` is a box of cells
//! with, at each of their corners, how deep inside the solid that point is (over 0 inside, under 0 in the air) and what
//! color it is there. Ruin finds the surface between them by marching cubes, smooth however coarse the cells are, and
//! keeps it in chunks, so an edit makes and sends only the part it touched.
//!
//! ```c
//! RuinVoxelBox3d all = {{0, 0, 0}, {97, 33, 97}};          // a corner more than cells each way
//! RuinVoxels *ground = ruin_voxels_new(&grid);             // 96 by 32 by 96 cells
//! ruin_voxels_write(ground, all, depths, colors, 97 * 33 * 97); // x fastest, then y, then z
//! // Each frame, between ruin_view3d_begin and _end:
//! ruin_view3d_voxels(doc, ground, where, 1.0f);
//! // A click digs where it lands:
//! ruin_view3d_ray(doc, view, x, y, &eye, &way);
//! ruin_voxels_hit(ground, eye, way, &hit);
//! if (hit.hit) ruin_voxels_dig(ground, hit.at, 4.0f);
//! ```
//!
//! Voxels aren't a document's: any thread may work on them, one at a time, and any document's views draw them.

use ruin::view3d::{Voxel, Voxels};

use crate::document::RuinDocument;
use crate::effect_shapes::{color, pack};
use crate::ffi::{Fail, Handle, RuinStatus, free, guard, handle, put, with, with_status};
use crate::immediate_widgets::slice;
use crate::models3d::{RuinModel3d, place};
use crate::scenes3d::RuinTransform3d;
use crate::views3d::{RuinVec3, add, from_vec3, vec3};

/// The most corners a box of voxels may have, each 8 bytes: 2 GB of them.
const MOST_CORNERS: u64 = 1 << 28;

/// Terrain made of voxels.
pub struct RuinVoxels {
    voxels: Voxels,
    poisoned: bool,
}

impl Handle for RuinVoxels {
    const NAME: &'static str = "voxels";

    fn poisoned(&mut self) -> &mut bool {
        &mut self.poisoned
    }
}

/// The cells a `RuinVoxels` has (`ruin_voxels_new`): `cells` across (x), high (y) and deep (z), each `cell` scene units
/// wide, the least corner of them all at `origin`. With `walls`, it's closed where its box cuts through the solid, as a
/// block of ground shows its layers; without, it's open there, for boxes set side by side, which meet with no gap where
/// they hold the same.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RuinVoxelGrid3d {
    pub cells: [u32; 3],
    pub cell: f32,
    pub origin: RuinVec3,
    pub walls: bool,
}

/// Some of a `RuinVoxels`' corners: `size` of them along x, y and z from corner `first`. There's a corner more along each
/// axis than there are cells.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RuinVoxelBox3d {
    pub first: [u32; 3],
    pub size: [u32; 3],
}

/// Where a ray meets voxels (`ruin_voxels_hit`): whether it does, and then the point, the way the surface faces there, a
/// unit long, and how far along the ray it is, in lengths of its direction.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RuinVoxelHit3d {
    pub hit: bool,
    pub at: RuinVec3,
    pub normal: RuinVec3,
    pub far: f32,
}

/// Makes voxels with the cells `grid` says, all air. No cells along an axis, a cell that isn't wider than 0, an origin
/// that isn't finite, or more than 2^28 corners fail with `RUIN_ERROR_RANGE`. Each corner takes 8 bytes. Free them with
/// `ruin_voxels_free`. Null on a failure.
///
/// # Safety
/// `grid` is null or points to a readable struct.
#[unsafe(no_mangle)]
#[cfg_attr(abi, returns(owned))]
pub unsafe extern "C" fn ruin_voxels_new(grid: *const RuinVoxelGrid3d) -> *mut RuinVoxels {
    guard(std::ptr::null_mut(), || {
        // SAFETY: the caller promises null or a readable struct.
        let g = unsafe { grid.as_ref() }.ok_or_else(|| Fail::null("grid"))?;
        let corners = (g.cells.iter()).try_fold(1u64, |n, &c| n.checked_mul(u64::from(c) + 1));
        if g.cells.contains(&0) || corners.is_none_or(|n| n > MOST_CORNERS) {
            return Err(Fail::range(format!(
                "{:?} cells: at least 1 along each axis, and at most {MOST_CORNERS} corners",
                g.cells
            )));
        }
        let origin = vec3(g.origin);
        if !(g.cell > 0.0 && g.cell.is_finite() && origin.iter().all(|v| v.is_finite())) {
            return Err(Fail::range(format!("cells {} wide from {origin:?}", g.cell)));
        }
        let voxels = Voxels::new(g.cells.map(|c| c as usize), g.cell)
            .at(origin)
            .walls(g.walls);
        Ok(Box::into_raw(Box::new(RuinVoxels {
            voxels,
            poisoned: false,
        })))
    })
}

/// Frees voxels. Null does nothing. A view goes on drawing them as they were.
///
/// # Safety
/// `voxels` is null or voxels from this library that aren't used again.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_voxels_free(voxels: *mut RuinVoxels) {
    // SAFETY: the caller promises `voxels` is null or was made by `Box::into_raw`, and isn't used again.
    unsafe { free(voxels) }
}

/// The scene's box round the corners `b` names, half a cell wider so rounding leaves none out. There are to be `count`.
fn corners(v: &Voxels, b: RuinVoxelBox3d, count: usize) -> Result<[[f32; 3]; 2], Fail> {
    let cells = v.cells();
    let within = |k: usize| {
        // As u64, which holds the sum where a usize is 32 bits.
        let end = u64::from(b.first[k]) + u64::from(b.size[k]);
        b.size[k] > 0 && end <= cells[k] as u64 + 1
    };
    if !(0..3).all(within) {
        return Err(Fail::range(format!(
            "corners {:?} from {:?}: voxels of {cells:?} cells have one more along each axis",
            b.size, b.first
        )));
    }
    let n: usize = b.size.iter().map(|&n| n as usize).product();
    if n != count {
        return Err(Fail::range(format!("{count} values for {n} corners")));
    }
    let origin = v.bounds()[0];
    let at = |k: usize, corner: f32| origin[k] + corner * v.cell();
    let lo = [0, 1, 2].map(|k| at(k, b.first[k] as f32 - 0.5));
    let hi = [0, 1, 2].map(|k| at(k, (b.first[k] + b.size[k]) as f32 - 0.5));
    Ok([lo, hi])
}

/// Sets the corners in `corners`: `depths` has how deep inside the solid each is, in scene units, over 0 inside and under
/// 0 in the air, and `colors` its color there (RGBA8, red in the low byte; it's drawn opaque), or is null to leave them
/// as they are. Both are in order along x first, then y, then z. The depths needn't be exact: what counts is where they
/// pass 0, and that they change evenly there, so give what's just outside the surface one too. Only the chunks round the
/// corners that changed are made again. Corners there aren't, or a `count` that isn't how many `corners` has, return
/// `RUIN_ERROR_RANGE`.
///
/// # Safety
/// `voxels` is null or live; `depths` holds `count` numbers, and `colors` is null or holds as many.
#[unsafe(no_mangle)]
#[cfg_attr(abi, optional(colors), count(depths = count, colors = count))]
pub unsafe extern "C" fn ruin_voxels_write(
    voxels: *mut RuinVoxels,
    corners: RuinVoxelBox3d,
    depths: *const f32,
    colors: *const u32,
    count: usize,
) -> RuinStatus {
    // SAFETY: the caller promises live/null voxels and arrays as long as the box has corners.
    unsafe {
        with_status(voxels, |v| {
            let [lo, hi] = self::corners(&v.voxels, corners, count)?;
            let depths = slice(depths, count)?;
            let colors = if colors.is_null() {
                None
            } else {
                Some(slice(colors, count)?)
            };
            let mut i = 0;
            v.voxels.edit(lo, hi, |_, v| {
                v.depth = depths[i];
                if let Some(c) = colors {
                    v.color = color(c[i]);
                }
                i += 1;
            });
            debug_assert_eq!(i, count);
            Ok(())
        })
    }
}

/// Reads the corners in `corners` into `out_depths` and `out_colors`, in the order `ruin_voxels_write` takes them: to
/// save them, or to change them and write them back. Either may be null. Corners there aren't, or a `count` that isn't how
/// many `corners` has, return `RUIN_ERROR_RANGE`.
///
/// # Safety
/// `voxels` is null or live; `out_depths` and `out_colors` are null or have room for `count` numbers.
#[unsafe(no_mangle)]
#[cfg_attr(abi, count(out_depths = count, out_colors = count))]
pub unsafe extern "C" fn ruin_voxels_read(
    voxels: *mut RuinVoxels,
    corners: RuinVoxelBox3d,
    out_depths: *mut f32,
    out_colors: *mut u32,
    count: usize,
) -> RuinStatus {
    // SAFETY: the caller promises live/null voxels.
    unsafe {
        with_status(voxels, |v| {
            let [lo, hi] = self::corners(&v.voxels, corners, count)?;
            let mut i = 0;
            v.voxels.edit(lo, hi, |_, v| {
                // SAFETY: `i` counts the box's corners, for each of which the caller promises room in the arrays that
                // aren't null.
                if !out_depths.is_null() {
                    out_depths.add(i).write(v.depth);
                }
                if !out_colors.is_null() {
                    out_colors.add(i).write(pack(v.color));
                }
                i += 1;
            });
            debug_assert_eq!(i, count);
            Ok(())
        })
    }
}

/// `radius` and `center`, which must be a ball.
fn ball(center: RuinVec3, radius: f32) -> Result<[f32; 3], Fail> {
    let c = vec3(center);
    if radius > 0.0 && radius.is_finite() && c.iter().all(|v| v.is_finite()) {
        Ok(c)
    } else {
        Err(Fail::range(format!("a ball {radius} in radius round {c:?}")))
    }
}

/// Takes the ball `radius` round `center` away. A ball that isn't finite, or has no size, returns `RUIN_ERROR_RANGE`.
///
/// # Safety
/// `voxels` is null or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_voxels_dig(voxels: *mut RuinVoxels, center: RuinVec3, radius: f32) -> RuinStatus {
    // SAFETY: the caller promises live/null voxels.
    unsafe {
        with_status(voxels, |v| {
            v.voxels.dig(ball(center, radius)?, radius);
            Ok(())
        })
    }
}

/// Adds the ball `radius` round `center`, in `color` (RGBA8, red in the low byte). What's solid already keeps its color.
/// A ball that isn't finite, or has no size, returns `RUIN_ERROR_RANGE`.
///
/// # Safety
/// `voxels` is null or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_voxels_build(
    voxels: *mut RuinVoxels,
    center: RuinVec3,
    radius: f32,
    color: u32,
) -> RuinStatus {
    // SAFETY: the caller promises live/null voxels.
    unsafe {
        with_status(voxels, |v| {
            v.voxels
                .build(ball(center, radius)?, radius, crate::effect_shapes::color(color));
            Ok(())
        })
    }
}

/// Wears down the bumps in the ball `radius` round `center` by `share`, held to 0 to 1, the most in its middle. A ball
/// that isn't finite, or has no size, or a share that isn't a number, returns `RUIN_ERROR_RANGE`.
///
/// # Safety
/// `voxels` is null or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_voxels_smooth(
    voxels: *mut RuinVoxels,
    center: RuinVec3,
    radius: f32,
    share: f32,
) -> RuinStatus {
    // SAFETY: the caller promises live/null voxels.
    unsafe {
        with_status(voxels, |v| {
            if share.is_nan() {
                return Err(Fail::range("a share that isn't a number"));
            }
            v.voxels.smooth(ball(center, radius)?, radius, share);
            Ok(())
        })
    }
}

/// Writes to `out_depth` how deep inside the solid `point` is, blended between the corners round it (under 0 in the air),
/// and to `out_color` the color of the nearest solid one: for what mustn't walk into a wall. A point outside the cells
/// returns `RUIN_ERROR_RANGE`.
///
/// # Safety
/// `voxels` is null or live; `out_depth` and `out_color` are null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_voxels_at(
    voxels: *mut RuinVoxels,
    point: RuinVec3,
    out_depth: *mut f32,
    out_color: *mut u32,
) -> RuinStatus {
    // SAFETY: the caller promises live/null voxels and null/writable outputs.
    unsafe {
        with_status(voxels, |v| {
            let p = vec3(point);
            let Some(Voxel { depth, color }) = v.voxels.voxel(p) else {
                return Err(Fail::range(format!("{p:?} is outside the voxels")));
            };
            put(out_depth, depth);
            put(out_color, pack(color));
            Ok(())
        })
    }
}

/// Writes to `out` where a ray from `from` toward `way` first meets the surface or the walls: what a click is on
/// (`ruin_view3d_ray` gives its ray), how high the ground is under something, what a shot hits. The ray is in the
/// voxels' own space: when they're drawn moved, turned or scaled, it's to be taken back through that first.
///
/// # Safety
/// `voxels` is null or live; `out` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_voxels_hit(
    voxels: *mut RuinVoxels,
    from: RuinVec3,
    way: RuinVec3,
    out: *mut RuinVoxelHit3d,
) -> RuinStatus {
    // SAFETY: the caller promises live/null voxels and a null/writable output.
    unsafe {
        with_status(voxels, |v| {
            let hit = v.voxels.hit(vec3(from), vec3(way));
            put(
                out,
                hit.map_or_else(RuinVoxelHit3d::default, |h| RuinVoxelHit3d {
                    hit: true,
                    at: from_vec3(h.at),
                    normal: from_vec3(h.normal),
                    far: h.far,
                }),
            );
            Ok(())
        })
    }
}

/// Adds `voxels` as they are now to what's being recorded, in their own colors, placed and faded as `ruin_view3d_model`
/// does a model and picked by the style's pick id. They're lit by `ruin_view3d_light`: keep it still, as a new one makes
/// every chunk again.
///
/// # Safety
/// `doc` and `voxels` are null or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_view3d_voxels(
    doc: *mut RuinDocument,
    voxels: *mut RuinVoxels,
    transform: RuinTransform3d,
    opacity: f32,
) -> RuinStatus {
    // SAFETY: the caller promises a live/null document and voxels, which are two handles.
    unsafe {
        with_status(doc, |d| {
            let v = &handle(voxels)?.voxels;
            let (at, opacity) = place(&transform, opacity)?;
            add(d, |draw| {
                draw.voxels(v).placed(at).fade(opacity);
            })
        })
    }
}

/// `voxels` as a model, lit by the light views start with: for a scene (`ruin_scene_add_model`), or for another thread to
/// draw. It stays as they are now when they change; ask again after, and only the chunks that changed are made again.
/// Free it with `ruin_model3d_free`. Null on a failure.
///
/// # Safety
/// `voxels` is null or live.
#[unsafe(no_mangle)]
#[cfg_attr(abi, returns(owned))]
pub unsafe extern "C" fn ruin_voxels_model(voxels: *mut RuinVoxels) -> *mut RuinModel3d {
    // SAFETY: the caller promises live/null voxels.
    unsafe {
        with(voxels, std::ptr::null_mut(), |v| {
            Ok(RuinModel3d::boxed(v.voxels.model()))
        })
    }
}
