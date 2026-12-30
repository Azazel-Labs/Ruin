//! Pictures of many points, of amounts and of land, in a 3D view: where most shots land, a flow's way, a graph with rulers in
//! space, a relief map, how much there is on each square of a level.
//!
//! ```c
//! float shares[] = {0.5f, 0.8f, 0.95f};
//! RuinModel3d *where = ruin_shells3d_model(hits, HIT_COUNT, shares, 3, 0.0f, NULL);   // once
//! // Each frame, in ruin_view3d_begin:
//! ruin_view3d_model(doc, where, place, 1.0f);
//! ```
//!
//! What takes long to work out is a mesh or a model, made once and drawn each frame (`ruin_view3d_mesh`, `ruin_view3d_model`). The
//! rest is drawn like the other `ruin_view3d_` shapes.

use std::ffi::c_void;

use ruin::paint::ramp::ColorScale;
use ruin::view3d::show::{Cover, Rulers, Shells, Spread, Stream, Terrain, Towers};
use ruin::view3d::{Color, Mesh, Model3d, Vec3};

use crate::document::RuinDocument;
use crate::effect_shapes::color;
use crate::ffi::{Fail, RuinStatus, RuinStr, guard, put, slice, status, utf8, with_status};
use crate::models3d::{RuinMesh3d, RuinModel3d};
use crate::show3d::{RuinAmountAt3d, RuinColorScale, scale_of};
use crate::views3d::{RuinVec3, add, from_vec3, seen_from, vec3};

/// Which way a flow goes at a place, and how fast (`ruin_stream3d_mesh`). `data` is the host's own pointer, passed unchanged.
#[cfg_attr(abi, called(during))]
pub type RuinFlowAt3d = Option<unsafe extern "C" fn(at: RuinVec3, data: *mut c_void) -> RuinVec3>;

/// How far a cloud of points spreads from its `middle`, and which way (`ruin_spread3d_of`): three directions, each as long as a
/// standard deviation that way and square to the others, the `longest` first.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RuinSpread3d {
    pub middle: RuinVec3,
    pub longest: RuinVec3,
    pub second: RuinVec3,
    pub shortest: RuinVec3,
}

/// A box to measure by, from `min` to `max` in the scene, for amounts from `least` to `most` along x, y and z. `x_name` and the others
/// say what the amounts are, and may be empty. `ticks` is about how many numbers there are along each, 0 for 5.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RuinRulers3d {
    pub min: RuinVec3,
    pub max: RuinVec3,
    pub least: RuinVec3,
    pub most: RuinVec3,
    pub x_name: RuinStr,
    pub y_name: RuinStr,
    pub z_name: RuinStr,
    pub ticks: u32,
}

/// Land from a height map (`ruin_terrain3d_model`), read during the call. It goes from `min_x` and `min_z` to `max_x` and `max_z`, and
/// `heights` has `points_x` heights along x, then as many for the next row, `points_z` rows along z: 2 to 2048 each way.
///
/// `sun` is the way to the sun, or all zeros for a low one. With `wet`, water stands `water` high in it. Its lines are `lines` apart in
/// height, each fourth of them stronger: 0 is a round step that makes some 14, and a negative one draws none.
///
/// With no `colors` it's sand up to `sand`, grass over that, rock where it's steep and snow from `snow` up; the same for both goes by
/// its heights. One color is all of it, and one for each height is a map of its own (straight-alpha RGBA8, red in the low byte).
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RuinTerrain3d {
    pub min_x: f32,
    pub min_z: f32,
    pub max_x: f32,
    pub max_z: f32,
    pub heights: *const f32,
    pub points_x: u32,
    pub points_z: u32,
    pub sun: RuinVec3,
    pub water: f32,
    pub lines: f32,
    pub sand: f32,
    pub snow: f32,
    #[cfg_attr(abi, optional)]
    pub colors: *const u32,
    pub color_count: usize,
    pub wet: bool,
}

impl Default for RuinTerrain3d {
    /// No land.
    fn default() -> RuinTerrain3d {
        RuinTerrain3d {
            min_x: 0.0,
            min_z: 0.0,
            max_x: 0.0,
            max_z: 0.0,
            heights: std::ptr::null(),
            points_x: 0,
            points_z: 0,
            sun: RuinVec3::default(),
            water: 0.0,
            lines: 0.0,
            sand: 0.0,
            snow: 0.0,
            colors: std::ptr::null(),
            color_count: 0,
            wet: false,
        }
    }
}

/// How much there is on each square of the ground: `squares_x` by `squares_z` of them (up to 512 each way) in the box from `min` to
/// `max`, their `amounts` row by row along x (`ruin_towers3d_count` counts points into them). The most reaches the box's top.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RuinTowers3d {
    pub min: RuinVec3,
    pub max: RuinVec3,
    pub amounts: *const f32,
    pub squares_x: u32,
    pub squares_z: u32,
}

impl Default for RuinTowers3d {
    /// None.
    fn default() -> RuinTowers3d {
        RuinTowers3d {
            min: RuinVec3::default(),
            max: RuinVec3::default(),
            amounts: std::ptr::null(),
            squares_x: 0,
            squares_z: 0,
        }
    }
}

/// `count` points.
///
/// # Safety
/// `points` points to `count` readable points, or is null when `count` is 0.
unsafe fn points_of(points: *const RuinVec3, count: usize) -> Result<Vec<Vec3>, Fail> {
    // SAFETY: passed on from the caller.
    Ok(unsafe { slice(points, count) }?.iter().copied().map(vec3).collect())
}

/// The scale `s` describes, or `own` for null.
///
/// # Safety
/// `s` is null or readable, its colors as it says.
unsafe fn scale_or(s: *const RuinColorScale, own: impl FnOnce() -> ColorScale) -> Result<ColorScale, Fail> {
    // SAFETY: passed on from the caller.
    if s.is_null() { Ok(own()) } else { unsafe { scale_of(s) } }
}

/// The spread `s` describes.
fn spread_of(s: RuinSpread3d) -> Spread {
    Spread {
        middle: vec3(s.middle),
        axes: [s.longest, s.second, s.shortest].map(vec3),
    }
}

/// The rulers `r` describes.
///
/// # Safety
/// `r` is null or readable, and its names are readable for `'a`.
unsafe fn rulers_of<'a>(r: *const RuinRulers3d) -> Result<Rulers<'a>, Fail> {
    // SAFETY: the caller promises null or readable rulers with readable names.
    unsafe {
        let r = r.as_ref().ok_or_else(|| Fail::null("rulers"))?;
        let names = [
            utf8(r.x_name, "x_name")?,
            utf8(r.y_name, "y_name")?,
            utf8(r.z_name, "z_name")?,
        ];
        let mut rulers = Rulers::new([vec3(r.least), vec3(r.most)], [vec3(r.min), vec3(r.max)]).names(names);
        if r.ticks > 0 {
            rulers.ticks = r.ticks.min(100) as usize;
        }
        Ok(rulers)
    }
}

/// How many squares `x` by `z` are, or why they can't be.
fn squares(x: u32, z: u32) -> Result<[usize; 2], Fail> {
    if !(1..=512).contains(&x) || !(1..=512).contains(&z) {
        return Err(Fail::range(format!(
            "{x} by {z} squares: there can be 1 to 512 each way"
        )));
    }
    Ok([x as usize, z as usize])
}

/// The towers `t` describes.
///
/// # Safety
/// `t` is null or readable, its amounts as it says.
unsafe fn towers_of(t: *const RuinTowers3d) -> Result<Towers, Fail> {
    // SAFETY: the caller promises null or readable towers and their amounts.
    unsafe {
        let t = t.as_ref().ok_or_else(|| Fail::null("towers"))?;
        let [x, z] = squares(t.squares_x, t.squares_z)?;
        Ok(Towers::new(
            [vec3(t.min), vec3(t.max)],
            [x, z],
            slice(t.amounts, x * z)?,
        ))
    }
}

/// Makes a model of where most of `count` `points` are: a shell for each of `share_count` `shares`, from 0 to 1, that holds so many of
/// them, the innermost nearly solid and each round it easier to see through. Where shots land, players die, loot drops.
///
/// `reach` is how far each point reaches in scene units: less follows them closer, more runs them together, and 0 goes by how many
/// there are and how far apart. `scale` has a color for how many points there are in a cubic unit; null goes from the outermost to the
/// innermost. Draw it with `ruin_view3d_model`, and free it with `ruin_model3d_free`. Null on a failure.
///
/// # Safety
/// `points` and `shares` point to as many as their counts say, or are null when that's 0; `scale` is null or readable, its colors as it says.
#[unsafe(no_mangle)]
#[cfg_attr(abi, returns(owned), optional(scale))]
pub unsafe extern "C" fn ruin_shells3d_model(
    points: *const RuinVec3,
    count: usize,
    shares: *const f32,
    share_count: usize,
    reach: f32,
    scale: *const RuinColorScale,
) -> *mut RuinModel3d {
    guard(std::ptr::null_mut(), || {
        // SAFETY: the caller promises as many points and shares as it says, and a null/readable scale.
        let (shells, scale) = unsafe {
            let shells = Shells::with_reach(&points_of(points, count)?, slice(shares, share_count)?, reach);
            let scale = scale_or(scale, || ColorScale::lines(shells.between()))?;
            (shells, scale)
        };
        let model = Model3d::record(|d| {
            d.shells(&shells, &scale);
        });
        Ok(RuinModel3d::boxed(model))
    })
}

/// Makes a mesh of the surface in the box from `min` to `max` where `amount` is `level`: a cloud's edge, a magnet's field, the reach of
/// a sound. The box is cut into `cells_x`, `cells_y` and `cells_z` cells (1 to 256 each), and `amount` asked at each of their corners during the
/// call, with `data`; what's thinner than a cell is lost. It has normals, so it's lit. Free it with `ruin_mesh3d_free`. Null on a
/// failure.
///
/// # Safety
/// `amount` is null or a function that may be called with `data`.
#[unsafe(no_mangle)]
#[cfg_attr(abi, returns(owned))]
pub unsafe extern "C" fn ruin_mesh3d_shell(
    min: RuinVec3,
    max: RuinVec3,
    cells_x: u32,
    cells_y: u32,
    cells_z: u32,
    level: f32,
    amount: RuinAmountAt3d,
    data: *mut c_void,
) -> *mut RuinMesh3d {
    guard(std::ptr::null_mut(), || {
        let amount = amount.ok_or_else(|| Fail::null("amount"))?;
        let cells = [cells_x, cells_y, cells_z];
        if cells.iter().any(|n| !(1..=256).contains(n)) {
            return Err(Fail::range(format!("{cells:?} cells: there can be 1 to 256 each way")));
        }
        // SAFETY: the caller promises that it may be called with `data`.
        let ask = |at: Vec3| unsafe { amount(from_vec3(at), data) };
        let mesh = Mesh::shell([vec3(min), vec3(max)], cells.map(|n| n as usize), level, ask);
        Ok(RuinMesh3d::boxed(mesh))
    })
}

/// Writes to `out_spread` how far `count` `points` spread from their middle, and which way. Returns false, and writes nothing, for fewer
/// than two.
///
/// # Safety
/// `points` points to `count` readable points, or is null when `count` is 0; `out_spread` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_spread3d_of(
    points: *const RuinVec3,
    count: usize,
    out_spread: *mut RuinSpread3d,
) -> bool {
    guard(false, || {
        // SAFETY: the caller promises `count` points.
        let Some(spread) = Spread::of(&unsafe { points_of(points, count) }?) else {
            return Ok(false);
        };
        let [longest, second, shortest] = spread.axes.map(from_vec3);
        let spread = RuinSpread3d {
            middle: from_vec3(spread.middle),
            longest,
            second,
            shortest,
        };
        // SAFETY: the caller promises a null/writable output.
        unsafe { put(out_spread, spread) };
        Ok(true)
    })
}

/// Whether `point` is in the ball that holds `share` of a cloud that spreads like `spread`, from 0 to 1: one of the 5 in 100 that aren't in
/// the ball of 0.95 may be worth a look.
#[unsafe(no_mangle)]
pub extern "C" fn ruin_spread3d_holds(spread: RuinSpread3d, point: RuinVec3, share: f32) -> bool {
    guard(false, || Ok(spread_of(spread).holds(vec3(point), share)))
}

/// Adds the ball that holds `share` of a cloud that spreads like `spread`, 0.95 for 95 in 100: a see-through one in the fill, with three
/// rings and its axes in the stroke. How a gun's shots scatter, how sure a tracker is.
///
/// # Safety
/// `doc` is null or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_view3d_spread(doc: *mut RuinDocument, spread: RuinSpread3d, share: f32) -> RuinStatus {
    // SAFETY: the caller promises a live/null document.
    unsafe {
        with_status(doc, |d| {
            let spread = spread_of(spread);
            add(d, |draw| {
                draw.spread(&spread, share);
            })
        })
    }
}

/// Makes a mesh of a tube through `count` `points`, with round normals and closed ends: a pipe, a cable, a path. Each point has a radius
/// and a color of its own, or, past the end of either list, its last: one of each is the same all the way. With no colors it's in the
/// fill it's drawn with. Free it with `ruin_mesh3d_free`. Null on a failure.
///
/// # Safety
/// `points`, `radii` and `colors` point to as many as their counts say, or are null when that's 0.
#[unsafe(no_mangle)]
#[cfg_attr(abi, returns(owned))]
pub unsafe extern "C" fn ruin_mesh3d_tube(
    points: *const RuinVec3,
    count: usize,
    radii: *const f32,
    radius_count: usize,
    colors: *const u32,
    color_count: usize,
) -> *mut RuinMesh3d {
    guard(std::ptr::null_mut(), || {
        // SAFETY: the caller promises as many as it says.
        let (points, radii, colors) = unsafe {
            (
                points_of(points, count)?,
                slice(radii, radius_count)?,
                slice(colors, color_count)?,
            )
        };
        let colors: Vec<Color> = colors.iter().copied().map(color).collect();
        Ok(RuinMesh3d::boxed(Mesh::tube(&points, radii, &colors)))
    })
}

/// Makes a mesh of the way that something goes when `flow` carries it from `from`, until it leaves the box from `min` to `max` or is still: a tube
/// in the colors `scale` has for its speed. It's `radius` thick where it starts, thicker where it slows and thinner where it's faster.
/// `flow` is asked some 2 times a step during the call, with `data`, up to 2,400 steps. Free it with `ruin_mesh3d_free`. Null on a
/// failure.
///
/// # Safety
/// `scale` is null or readable, its colors as it says; `flow` is null or a function that may be called with `data`.
#[unsafe(no_mangle)]
#[cfg_attr(abi, returns(owned))]
pub unsafe extern "C" fn ruin_stream3d_mesh(
    from: RuinVec3,
    min: RuinVec3,
    max: RuinVec3,
    radius: f32,
    scale: *const RuinColorScale,
    flow: RuinFlowAt3d,
    data: *mut c_void,
) -> *mut RuinMesh3d {
    guard(std::ptr::null_mut(), || {
        // SAFETY: the caller promises a null/readable scale.
        let scale = unsafe { scale_of(scale) }?;
        let flow = flow.ok_or_else(|| Fail::null("flow"))?;
        // SAFETY: the caller promises that it may be called with `data`.
        let ask = |at: Vec3| vec3(unsafe { flow(from_vec3(at), data) });
        let stream = Stream::follow(ask, vec3(from), [vec3(min), vec3(max)]);
        Ok(RuinMesh3d::boxed(stream.tube(radius, &scale)))
    })
}

/// Sets the `least` and `most` of `rulers` to round amounts around `count` `points`, each of them three amounts, and leaves the rest of
/// it as it is.
///
/// # Safety
/// `points` points to `count` readable points, or is null when `count` is 0; `rulers` points to a readable and writable struct.
#[unsafe(no_mangle)]
#[cfg_attr(abi, inout(rulers))]
pub unsafe extern "C" fn ruin_rulers3d_fit(
    points: *const RuinVec3,
    count: usize,
    rulers: *mut RuinRulers3d,
) -> RuinStatus {
    status(|| {
        // SAFETY: the caller promises null or a readable and writable struct.
        let rulers = unsafe { rulers.as_mut() }.ok_or_else(|| Fail::null("rulers"))?;
        // SAFETY: the caller promises `count` points.
        let fit = Rulers::over(
            &unsafe { points_of(points, count) }?,
            [vec3(rulers.min), vec3(rulers.max)],
        );
        (rulers.least, rulers.most) = (from_vec3(fit.amounts[0]), from_vec3(fit.amounts[1]));
        Ok(())
    })
}

/// Where three `amounts` are in the scene: the place to draw what they're of. Zeros for null rulers.
///
/// # Safety
/// `rulers` is null or readable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_rulers3d_at(rulers: *const RuinRulers3d, amounts: RuinVec3) -> RuinVec3 {
    guard(RuinVec3::default(), || {
        // SAFETY: the caller promises null or readable rulers.
        Ok(from_vec3(unsafe { rulers_of(rulers) }?.at(vec3(amounts))))
    })
}

/// Adds the box of `rulers` as the camera of the view that's being drawn sees it: its three far walls, with a line across them at each
/// number, and the numbers and names along its near edges, so that nothing's in front of what is in it. The lines are in the stroke, and
/// the letters in the fill. Names that aren't UTF-8 return `RUIN_ERROR_UTF8`.
///
/// # Safety
/// `doc` is null or live; `rulers` is null or readable, and so are its names.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_view3d_rulers(doc: *mut RuinDocument, rulers: *const RuinRulers3d) -> RuinStatus {
    // SAFETY: the caller promises a live/null document and null/readable rulers.
    unsafe {
        with_status(doc, |d| {
            let rulers = rulers_of(rulers)?;
            let camera = seen_from(d)?;
            add(d, |draw| {
                draw.rulers(&rulers, &camera);
            })
        })
    }
}

/// Adds where `count` `points`, each of them three amounts, are along two of `rulers` at a time: a dot for each on the three far walls,
/// `radius` scene units round, in the fill. They tell which of two is behind the other.
///
/// # Safety
/// `doc` is null or live; `rulers` is null or readable; `points` points to `count` readable points, or is null when `count` is 0.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_view3d_shadows(
    doc: *mut RuinDocument,
    rulers: *const RuinRulers3d,
    points: *const RuinVec3,
    count: usize,
    radius: f32,
) -> RuinStatus {
    // SAFETY: the caller promises a live/null document, null/readable rulers and `count` points.
    unsafe {
        with_status(doc, |d| {
            let (rulers, points) = (rulers_of(rulers)?, points_of(points, count)?);
            let camera = seen_from(d)?;
            add(d, |draw| {
                draw.shadows(&rulers, &points, radius, &camera);
            })
        })
    }
}

/// Makes a model of land from its heights, as a relief map: in the sun with the shadows its hills throw, dim in its hollows, with lines where
/// it's as high, and water. It takes tens of milliseconds for a few hundred heights each way, so make it when the land changes, on a
/// loading thread if you like. Draw it with `ruin_view3d_model`, and free it with `ruin_model3d_free`. Null on a failure.
///
/// # Safety
/// `terrain` is null or readable, its heights and colors as it says.
#[unsafe(no_mangle)]
#[cfg_attr(abi, returns(owned))]
pub unsafe extern "C" fn ruin_terrain3d_model(terrain: *const RuinTerrain3d) -> *mut RuinModel3d {
    guard(std::ptr::null_mut(), || {
        // SAFETY: the caller promises null or a readable struct.
        let t = unsafe { terrain.as_ref() }.ok_or_else(|| Fail::null("terrain"))?;
        let (x, z) = (t.points_x as usize, t.points_z as usize);
        let area = [[t.min_x, t.min_z], [t.max_x, t.max_z]];
        // SAFETY: the caller promises so many heights and colors.
        let (heights, colors) = unsafe { (slice(t.heights, x.saturating_mul(z))?, slice(t.colors, t.color_count)?) };
        let mut land = Terrain::from_heights(area, x, heights)
            .ok_or_else(|| Fail::range(format!("{x} by {z} heights: there can be 2 to 2048 each way")))?;
        if t.sun != RuinVec3::default() {
            land.sun = vec3(t.sun);
        }
        land.water = t.wet.then_some(t.water);
        if t.lines != 0.0 {
            land.lines = t.lines.max(0.0);
        }
        land.cover = match colors {
            [] if t.sand == t.snow => land.cover,
            [] => Cover::Land {
                sand: t.sand,
                snow: t.snow,
            },
            [one] => Cover::Plain(color(*one)),
            all if all.len() == x * z => Cover::Colors(all.iter().copied().map(color).collect()),
            all => {
                let (have, want) = (all.len(), x * z);
                return Err(Fail::range(format!(
                    "{have} colors: there can be none, 1, or {want}, one for each height"
                )));
            }
        };
        Ok(RuinModel3d::boxed(land.model()))
    })
}

/// Counts how many of `count` `points` are over each of `squares_x` by `squares_z` squares of the box from `min` to `max`, whatever their height,
/// and writes that many numbers to `out_amounts`, row by row along x: a `RuinTowers3d`'s. More than 512 squares each way return
/// `RUIN_ERROR_RANGE`.
///
/// # Safety
/// `points` points to `count` readable points, or is null when `count` is 0; `out_amounts` is null or has room for `squares_x * squares_z` numbers.
#[unsafe(no_mangle)]
#[cfg_attr(abi, count(out_amounts = squares_x * squares_z))]
pub unsafe extern "C" fn ruin_towers3d_count(
    points: *const RuinVec3,
    count: usize,
    min: RuinVec3,
    max: RuinVec3,
    squares_x: u32,
    squares_z: u32,
    out_amounts: *mut f32,
) -> RuinStatus {
    status(|| {
        // SAFETY: the caller promises `count` points.
        let points = unsafe { points_of(points, count) }?;
        let towers = Towers::count(&points, [vec3(min), vec3(max)], squares(squares_x, squares_z)?);
        if !out_amounts.is_null() {
            for (i, amount) in towers.amounts().iter().enumerate() {
                // SAFETY: the caller promises room for them all.
                unsafe { out_amounts.add(i).write(*amount) };
            }
        }
        Ok(())
    })
}

/// Adds a tower on each square of `towers`, as high as how much there is on it, in the colors of `scale`, or, with null, from none to the
/// most: where players go, where frames are slow, what a level's parts cost.
///
/// # Safety
/// `doc` is null or live; `towers` is null or readable, its amounts as it says; `scale` is null or readable, its colors as it says.
#[unsafe(no_mangle)]
#[cfg_attr(abi, optional(scale))]
pub unsafe extern "C" fn ruin_view3d_towers(
    doc: *mut RuinDocument,
    towers: *const RuinTowers3d,
    scale: *const RuinColorScale,
) -> RuinStatus {
    // SAFETY: the caller promises a live/null document, and null/readable towers and scale.
    unsafe {
        with_status(doc, |d| {
            let towers = towers_of(towers)?;
            let scale = scale_or(scale, || towers.scale())?;
            add(d, |draw| {
                draw.towers(&towers, &scale);
            })
        })
    }
}

/// The middle of the top of the tower on the square `x` along x and `z` along z: where its label goes. Zeros on a failure.
///
/// # Safety
/// `towers` is null or readable, its amounts as it says.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_towers3d_top(towers: *const RuinTowers3d, x: u32, z: u32) -> RuinVec3 {
    guard(RuinVec3::default(), || {
        // SAFETY: the caller promises null/readable towers.
        Ok(from_vec3(unsafe { towers_of(towers) }?.top([x as usize, z as usize])))
    })
}

/// Writes to `out_x` and `out_z` the square whose tower the ray from `from` the way `way` meets first: the one under the pointer, with
/// `ruin_view3d_ray`. Returns false, and writes nothing, when it meets none.
///
/// # Safety
/// `towers` is null or readable, its amounts as it says; `out_x` and `out_z` are null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_towers3d_hit(
    towers: *const RuinTowers3d,
    from: RuinVec3,
    way: RuinVec3,
    out_x: *mut u32,
    out_z: *mut u32,
) -> bool {
    guard(false, || {
        // SAFETY: the caller promises null/readable towers.
        let Some([x, z]) = unsafe { towers_of(towers) }?.hit([vec3(from), vec3(way)]) else {
            return Ok(false);
        };
        // SAFETY: the caller promises null/writable outputs.
        unsafe {
            put(out_x, x as u32);
            put(out_z, z as u32);
        }
        Ok(true)
    })
}
