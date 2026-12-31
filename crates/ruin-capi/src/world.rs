//! ## Pages in a 3D world
//!
//! A page can be drawn straight into a scene's frame, as a panel with its place in the world, with no texture of it
//! between: sharp at any distance, what its `translateZ` lifts standing off it, and hidden by what's in front. Say so with
//! [`ruin_document_set_in_world`]. Then the core's passes are drawn as ever, but for pass 0, which goes into the scene:
//!
//! - after the scene's own passes and before bloom and the tonemapper, into linear light, blending premultiplied, with no
//!   depth test and no culling;
//! - with [`ruin_world_shader_hlsl`] after [`ruin_shader_hlsl`](crate::shaders::ruin_shader_hlsl), and bindings that
//!   define `ruin_world`, whose rows [`ruin_world_record`] writes, and `ruin_world_depths`, how far away the scene is;
//! - with [`RUIN_WORLD_VERTICES`] vertices of a triangle strip for each instance, and best with a pipeline of each kind of
//!   run ([`ruin_core_world_runs`]);
//! - and for a [`RUIN_ITEM_BACKDROP`](crate::records::RUIN_ITEM_BACKDROP) of pass 0, with the scene drawn into its copy
//!   pass as [`ruin_core_backdrop_in_world`] says.
//!
//! Moving the camera or the panel changes the record alone: nothing of the page is uploaded again. docs/world.md has the
//! whole of it.

use std::sync::LazyLock;

use ruin::packed::joined;
use ruin::render::{Bend, SceneDepth, WORLD_ROWS, WORLD_VERTICES, WorldPanel, WorldPointer, WorldView};

use crate::document::RuinDocument;
use crate::ffi::{Fail, RuinChange, RuinStr, guard, put, with, with_change};
use crate::records::RuinRun;
use crate::render::{RuinCore, runs_of};
use crate::shaders::END;

/// The floats [`ruin_world_record`] writes: 14 rows of four.
pub const RUIN_WORLD_FLOATS: u32 = 56;
/// The vertices of an instance in a world: a triangle strip around what it draws and the hollow it leaves.
pub const RUIN_WORLD_VERTICES: u32 = 10;

/// A panel bends side to side, about its upright axis.
pub const RUIN_BEND_Y: u32 = 0;
/// It bends top to bottom, about the axis that goes across.
pub const RUIN_BEND_X: u32 = 1;
/// It bends both ways, as part of a ball.
pub const RUIN_BEND_DOME: u32 = 2;

/// The bend that `degrees` one of the `RUIN_BEND_` ways is.
fn bend_of(way: u32, degrees: f32) -> Result<Bend, Fail> {
    Ok(match way {
        RUIN_BEND_Y => Bend::Y(degrees),
        RUIN_BEND_X => Bend::X(degrees),
        RUIN_BEND_DOME => Bend::Dome(degrees),
        _ => return Err(Fail::range(format!("{way} is no RUIN_BEND_ constant"))),
    })
}

const _: () = assert!(RUIN_WORLD_FLOATS as usize == WORLD_ROWS * 4 && RUIN_WORLD_VERTICES == WORLD_VERTICES);

static SHADER_HLSL: LazyLock<String> = LazyLock::new(|| joined(&[ruin::__packed!("../shaders/ruin_world.hlsl"), END]));

/// A page's panel as a camera sees it, for [`ruin_world_record`]. The panel's own space is the page's pixels from its
/// middle: x right, y down, and z out of the page toward its reader. Zeros mean none of a thing, so start from
/// [`ruin_world_view`].
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RuinWorldView {
    /// The matrix from the panel's space to the camera's clip space, column by column. Its w is the distance along the
    /// view, and clip space's y goes up. Take the camera's place off both matrices before multiplying them when it's far
    /// from the world's origin, so that text keeps still.
    pub panel_to_clip: [f32; 16],
    /// The rectangle of the target the camera draws in, in pixels: x, y, width, height.
    pub view: [f32; 4],
    /// The page's size, in its pixels.
    pub page: [f32; 2],
    /// Its pixels to a CSS pixel.
    pub scale: f32,
    /// How far around its reader the panel goes, in degrees ([`ruin_document_curve`]): 0 is flat.
    pub curve: f32,
    /// Which way it goes around: a `RUIN_BEND_` constant.
    pub bend: u32,
    /// Where the view is in the depth texture, in its texels: x, y, width, height.
    pub depth_view: [f32; 4],
    /// What makes a depth `d` of the texture's a distance along the view: `1 / (d * depth_decode[0] + depth_decode[1])`.
    pub depth_decode: [f32; 2],
    /// The distance to the camera's near plane.
    pub near_plane: f32,
    /// How bright the page's white is in the scene's light.
    pub brightness: f32,
    /// How much of the page shows, from 0 to 1.
    pub opacity: f32,
    /// How much of its text still shows when something stands in front of it, from 0 to 1.
    pub ghost: f32,
    /// The distance over which the page fades where it meets what's behind it.
    pub fade: f32,
    /// How dark scan lines are drawn over it, from 0 to 1.
    pub scan_lines: f32,
    /// The time in seconds that a band goes down it by, with scan lines.
    pub time: f32,
    /// How much of the page shows from behind, where it's mirrored.
    pub behind: f32,
    /// Where the pointer is on the page, in CSS pixels.
    pub pointer: [f32; 2],
    /// Its mark's color in linear light, not premultiplied: transparent for no mark.
    pub pointer_color: [f32; 4],
    /// 1 while it's pressed, which closes the mark's ring.
    pub pointer_pressed: u32,
}

/// Tells the document whether it's drawn straight into a 3D scene, before its next update. Everything 3D on it then
/// stands as far off the panel as it says, seen by the scene's camera and not by the page's own `perspective`.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_set_in_world(doc: *mut RuinDocument, in_world: bool) -> RuinChange {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe { with_change(doc, |d| Ok(d.doc.set_in_world(in_world))) }
}

/// Whether the document is drawn into a 3D scene ([`ruin_document_set_in_world`]); false for a null or unusable
/// document.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_in_world(doc: *mut RuinDocument) -> bool {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe { with(doc, false, |d| Ok(d.doc.in_world())) }
}

/// Writes how far around its reader the page wants its panel to go to `degrees`, and which way to `bend` (a `RUIN_BEND_`
/// constant), as its `:root`'s `-ruin-host-bend` has it now, transitions included: false, writing nothing, when it leaves
/// that to the app.
///
/// # Safety
///
/// `doc` is null or a live document; `degrees` and `bend` are null or writable.
#[unsafe(no_mangle)]
#[cfg_attr(abi, out(degrees, bend), required(degrees, bend))]
pub unsafe extern "C" fn ruin_document_curve(doc: *mut RuinDocument, degrees: *mut f32, bend: *mut u32) -> bool {
    // SAFETY: the caller promises a live handle and writable output where non-null.
    unsafe {
        with(doc, false, |d| {
            let degrees = degrees.as_mut().ok_or_else(|| Fail::null("degrees"))?;
            let way = bend.as_mut().ok_or_else(|| Fail::null("bend"))?;
            let bend = d.doc.host_bend();
            if let Some(bend) = bend {
                *degrees = bend.degrees();
                *way = match bend {
                    Bend::X(_) => RUIN_BEND_X,
                    Bend::Dome(_) => RUIN_BEND_DOME,
                    _ => RUIN_BEND_Y,
                };
            }
            Ok(bend.is_some())
        })
    }
}

/// A flat page of `width` by `height` pixels, as bright as the scene's white and hidden by what stands in front of it. The
/// rest of it says where it is: `panel_to_clip`, `view`, and the depth's three.
#[unsafe(no_mangle)]
#[cfg_attr(abi, fails(never))]
pub extern "C" fn ruin_world_view(width: f32, height: f32) -> RuinWorldView {
    let depth = SceneDepth {
        view: [0.0; 4],
        decode: [0.0; 2],
    };
    let v = WorldView::new([[0.0; 4]; 4], [0.0; 4], [width, height], depth);
    RuinWorldView {
        page: v.page,
        scale: v.scale,
        near_plane: v.near,
        brightness: v.brightness,
        opacity: v.opacity,
        fade: v.fade,
        ..RuinWorldView::default()
    }
}

/// Writes the [`RUIN_WORLD_FLOATS`] floats that `ruin_world` gives the shaders for this view of a page to `out`: false,
/// writing nothing, when there's nothing of the panel to see (the camera is behind one that shows nothing there, or has no
/// perspective).
///
/// # Safety
///
/// `view` is null or points to a view; `out` is null or points to [`RUIN_WORLD_FLOATS`] writable floats.
#[unsafe(no_mangle)]
#[cfg_attr(abi, out(out), required(view, out), count(out = 56))]
pub unsafe extern "C" fn ruin_world_record(view: *const RuinWorldView, out: *mut f32) -> bool {
    guard(false, || {
        // SAFETY: the caller promises a readable view where it isn't null.
        let v = unsafe { view.as_ref() }.ok_or_else(|| Fail::null("view"))?;
        if out.is_null() {
            return Err(Fail::null("out"));
        }
        let column = |c: usize| std::array::from_fn(|r| v.panel_to_clip[c * 4 + r]);
        let view = WorldView {
            panel_to_clip: std::array::from_fn(column),
            view: v.view,
            page: v.page,
            scale: v.scale,
            bend: bend_of(v.bend, v.curve)?,
            near: v.near_plane,
            depth: SceneDepth {
                view: v.depth_view,
                decode: v.depth_decode,
            },
            brightness: v.brightness,
            opacity: v.opacity,
            ghost: v.ghost,
            fade: v.fade,
            scan_lines: v.scan_lines,
            time: v.time,
            behind: v.behind,
            pointer: (v.pointer_color[3] > 0.0).then_some(WorldPointer {
                at: v.pointer,
                pressed: v.pointer_pressed != 0,
                color: v.pointer_color,
            }),
        };
        let Some(rows) = view.record() else {
            return Ok(false);
        };
        let floats = rows.as_flattened();
        // SAFETY: the caller promises room for them at a non-null `out`.
        unsafe { std::ptr::copy_nonoverlapping(floats.as_ptr(), out, floats.len()) };
        Ok(true)
    })
}

/// What backdrop `backdrop` of pass 0 (a [`RUIN_ITEM_BACKDROP`](crate::records::RUIN_ITEM_BACKDROP) item's `index`) reads
/// of the scene a page is in, in place of `ruin_core_backdrop_copy`: true, with the pass to draw the scene into at `pass`
/// and the transform that it's seen through at `transform`, for `ruin_world_backdrop_pixel`. False when it sees nothing of
/// the scene: clear the pass then.
///
/// # Safety
///
/// `core` is null or a live core; `pass` and `transform` are null or writable.
#[unsafe(no_mangle)]
#[cfg_attr(abi, out(pass, transform))]
pub unsafe extern "C" fn ruin_core_backdrop_in_world(
    core: *mut RuinCore,
    backdrop: u32,
    pass: *mut u32,
    transform: *mut u32,
) -> bool {
    // SAFETY: the caller promises `core` is null or live, and the others null or writable.
    unsafe {
        with(core, false, |c| {
            let Some((copy, through)) = c.core.backdrop_in_world(backdrop as usize) else {
                return Ok(false);
            };
            put(pass, copy as u32);
            put(transform, through);
            Ok(true)
        })
    }
}

/// Whether the core's page is drawn into a 3D scene: as its document said ([`ruin_document_set_in_world`]) by the last
/// update.
///
/// # Safety
///
/// `core` is null or a live core.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_core_in_world(core: *mut RuinCore) -> bool {
    // SAFETY: the caller promises `core` is null or live.
    unsafe { with(core, false, |c| Ok(c.core.in_world())) }
}

/// `ruin_core_runs` for pass 0 of a page drawn into a 3D scene: each run with the smallest of the world's fragment functions
/// that draws it, as a panel may fill the view. [`RUIN_SHADING_PLAIN`](crate::records::RUIN_SHADING_PLAIN) is
/// `ruin_world_plain_fragment` here,
/// [`RUIN_SHADING_PLAIN_GRADIENTS`](crate::records::RUIN_SHADING_PLAIN_GRADIENTS)
/// `ruin_world_plain_gradients_fragment`, [`RUIN_SHADING_BOXES`](crate::records::RUIN_SHADING_BOXES)
/// `ruin_world_boxes_fragment`, [`RUIN_SHADING_GRADIENTS`](crate::records::RUIN_SHADING_GRADIENTS)
/// `ruin_world_gradients_fragment`, [`RUIN_SHADING_PICTURES`](crate::records::RUIN_SHADING_PICTURES)
/// `ruin_world_pictures_fragment` and [`RUIN_SHADING_PATH`](crate::records::RUIN_SHADING_PATH) `ruin_world_path_fragment`.
/// [`RUIN_SHADING_CLIPPED`](crate::records::RUIN_SHADING_CLIPPED), what's in a `clip-path` that curves, is
/// `ruin_world_fragment`, which draws all the others too. A driver compiles that one as long as the rest together, and few
/// pages need it: compile it when a run first asks for it. No others come.
///
/// # Safety
///
/// `core` is null or a live core; `count` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_core_world_runs(
    core: *mut RuinCore,
    first: u32,
    end: u32,
    count: *mut usize,
) -> *const RuinRun {
    // SAFETY: the caller promises `core` is null or live, and `count` null or writable.
    unsafe { runs_of(core, first..end, count, true) }
}

/// What the paint shader's math has more to draw a page into a 3D scene, in HLSL (`ruin_world.hlsl`): compile it after
/// `ruin_shader_hlsl`, with `RUIN_LINEAR_BLEND` defined as 1, and enter it through `ruin_world_vertex` and the fragment
/// functions that `ruin_core_world_runs` names.
#[unsafe(no_mangle)]
#[cfg_attr(abi, returns(forever), fails(never))]
pub extern "C" fn ruin_world_shader_hlsl() -> RuinStr {
    guard(RuinStr::EMPTY, || Ok(RuinStr::of_terminated(SHADER_HLSL.as_str())))
}

/// Where a page's panel is in a scene, for [`ruin_world_trace`]: in the space of what it's attached to, whose origin is
/// the page's middle, with x to the page's right, y up and z toward its reader.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RuinWorldPanel {
    /// The page's size, in CSS pixels.
    pub page: [f32; 2],
    /// How wide it is along its curve, in the scene's units. Its height follows from the page's size.
    pub width: f32,
    /// How far around its reader it goes, in degrees, as in [`RuinWorldView`]: 0 is flat.
    pub curve: f32,
    /// Which way it goes around: a `RUIN_BEND_` constant.
    pub bend: u32,
}

impl RuinWorldPanel {
    fn panel(&self) -> Result<WorldPanel, Fail> {
        Ok(WorldPanel {
            page: self.page,
            width: self.width,
            bend: bend_of(self.bend, self.curve)?,
        })
    }
}

/// Finds where a point of a page, in CSS pixels, is on its panel, for something of the scene's that goes there: writes its
/// place to `at` and the way the page faces there, a unit long, to `faces`, if that isn't null. False, writing nothing, for a
/// null `panel`, `point` or `at`.
///
/// # Safety
///
/// `panel` is null or points to a panel, `point` is null or points to two floats, and `at` and `faces` are null or point to
/// three writable floats each.
#[unsafe(no_mangle)]
#[cfg_attr(abi, out(at, faces), required(panel, point, at), count(point = 2, at = 3, faces = 3))]
pub unsafe extern "C" fn ruin_world_place(
    panel: *const RuinWorldPanel,
    point: *const f32,
    at: *mut f32,
    faces: *mut f32,
) -> bool {
    guard(false, || {
        // SAFETY: the caller promises a readable panel and two floats where they aren't null.
        let (panel, point) = unsafe {
            (
                panel.as_ref().ok_or_else(|| Fail::null("panel"))?,
                point.cast::<[f32; 2]>().as_ref().ok_or_else(|| Fail::null("point"))?,
            )
        };
        // SAFETY: the caller promises room for three floats at each, where they aren't null.
        let (at, faces) = unsafe { (at.cast::<[f32; 3]>().as_mut(), faces.cast::<[f32; 3]>().as_mut()) };
        let at = at.ok_or_else(|| Fail::null("at"))?;
        let (there, facing) = panel.panel()?.place(*point);
        *at = there;
        if let Some(faces) = faces {
            *faces = facing;
        }
        Ok(true)
    })
}

/// Finds the point of a page that a ray meets, from a mouse, a crosshair or a hand: writes it to `point` in CSS pixels,
/// for [`ruin_document_pointer_move`](crate::input::ruin_document_pointer_move) and
/// [`RuinWorldView::pointer`], and to `distance`, if that isn't null, how many times `along` it is from `from`. False,
/// writing nothing, when the ray misses the page or meets its back.
///
/// # Safety
///
/// `panel` is null or points to a panel, `from` and `along` are null or point to three floats each, `point` is null or
/// points to two writable floats, and `distance` is null or writable.
#[unsafe(no_mangle)]
#[cfg_attr(
    abi,
    out(point, distance),
    required(panel, from, along, point),
    count(from = 3, along = 3, point = 2)
)]
pub unsafe extern "C" fn ruin_world_trace(
    panel: *const RuinWorldPanel,
    from: *const f32,
    along: *const f32,
    point: *mut f32,
    distance: *mut f32,
) -> bool {
    guard(false, || {
        // SAFETY: the caller promises a readable panel, and three floats at each of the ray's, where they aren't null.
        let (p, from, along) = unsafe {
            (
                panel.as_ref().ok_or_else(|| Fail::null("panel"))?,
                from.cast::<[f32; 3]>().as_ref().ok_or_else(|| Fail::null("from"))?,
                along.cast::<[f32; 3]>().as_ref().ok_or_else(|| Fail::null("along"))?,
            )
        };
        // SAFETY: the caller promises room for two floats and for one, where they aren't null.
        let (point, distance) = unsafe { (point.cast::<[f32; 2]>().as_mut(), distance.as_mut()) };
        let point = point.ok_or_else(|| Fail::null("point"))?;
        let Some((at, far)) = p.panel()?.trace(*from, *along) else {
            return Ok(false);
        };
        *point = at;
        if let Some(distance) = distance {
            *distance = far;
        }
        Ok(true)
    })
}
