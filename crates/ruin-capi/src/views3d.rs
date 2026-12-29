//! 3D views: an element's content box with a camera of its own, where the host draws lines, rings, discs,
//! sectors, grids, arrows, and spheres, capsules and blocks shaded by one light each frame, projected exactly onto the page (a radar, a minimap, a gizmo). Set a
//! camera with `ruin_view3d_set_camera`, then record a frame's shapes between `ruin_view3d_begin` and
//! `ruin_view3d_end`, each taking the style last given to `ruin_view3d_style`. A frame recorded the same as the
//! last repaints nothing. What doesn't change from frame to frame is kept as a model instead (`ruin_model3d_begin`),
//! and terrain is a mesh (`ruin_mesh3d_new`) or voxels (`ruin_voxels_new`).

#![cfg_attr(abi, values(RuinLength3dUnit = RUIN_LENGTH3D_*, RuinRound3dKind = RUIN_ROUND3D_*))]
#![cfg_attr(abi, values(RuinOrient3d = RUIN_ORIENT3D_*, RuinFit3dKind = RUIN_FIT3D_*))]
#![cfg_attr(abi, element(no = "a 3D view has a type of its own, made from its element"))]

use crate::document::{RuinDocument, RuinNode};
use crate::effect_shapes::{RuinPolyline, color, polyline};
use crate::ffi::{
    Fail, RUIN_ERROR_STATE, RuinChange, RuinStatus, RuinStr, put, slice, utf8, with, with_change, with_status,
};
use ruin::fx::Polyline;
use ruin::view3d::scene::SceneNode;
use ruin::view3d::{
    Camera, Color, Draw3d, Fit, HIDDEN, LIGHT, Length, LineCap, LineJoin, Model3d, Stroke, Vec3, View3d,
};
use ruin::{Change, NodeId};

/// A length in pixels on screen, the same at any depth: for line widths, dots and arrowheads.
pub const RUIN_LENGTH3D_PX: u32 = 0;
/// A length in the scene's own units, shrinking with distance: for rings, ranges and radii.
pub const RUIN_LENGTH3D_WORLD: u32 = 1;
/// A length as a fraction of the view's content height.
pub const RUIN_LENGTH3D_VIEW: u32 = 2;

/// The share of its alpha a line keeps behind a solid unless `ruin_view3d_hidden_lines` says otherwise.
pub const RUIN_HIDDEN_LINES: f32 = 0.3;
const _: () = assert!(RUIN_HIDDEN_LINES == HIDDEN);

/// A whole circle.
pub const RUIN_ROUND3D_RING: u32 = 0;
/// Part of a circle, `from_deg` and `sweep_deg`.
pub const RUIN_ROUND3D_ARC: u32 = 1;
/// A filled circle.
pub const RUIN_ROUND3D_DISC: u32 = 2;
/// A filled slice of a circle, `from_deg` and `sweep_deg`.
pub const RUIN_ROUND3D_SECTOR: u32 = 3;

/// A round shape lies on the ground, normal +y.
pub const RUIN_ORIENT3D_GROUND: u32 = 0;
/// A round shape lies in the plane whose normal is `normal`.
pub const RUIN_ORIENT3D_NORMAL: u32 = 1;
/// A round shape faces the camera, as a dot does.
pub const RUIN_ORIENT3D_FACING: u32 = 2;

/// The camera stays where `ruin_view3d_set_camera` puts it.
pub const RUIN_FIT3D_NONE: u32 = 0;
/// The camera keeps everything the view draws in it.
pub const RUIN_FIT3D_SCENE: u32 = 1;
/// The camera keeps a ball in view, `radius` round `center`.
pub const RUIN_FIT3D_SPHERE: u32 = 2;
/// The camera keeps a box in view, `size` across, high and deep round `center`.
pub const RUIN_FIT3D_BLOCK: u32 = 3;
/// The camera keeps node `node` of the view's scene, and what it holds, in view.
pub const RUIN_FIT3D_NODE: u32 = 4;

/// A point or direction in a 3D view's scene.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RuinVec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

/// A length and what it's measured in (`RUIN_LENGTH3D_*`).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RuinLength3d {
    pub value: f32,
    #[cfg_attr(abi, values(RuinLength3dUnit))]
    pub unit: u32,
}

/// A camera at `eye` looking at `target`, with `up` toward the top of the view, `fov_deg` degrees of the scene from
/// the view's top edge to its bottom, and nothing nearer than `near_plane` scene units drawn. With a `height` above 0 it's
/// orthographic, as an editor's top, front and side views are: that many scene units from top to bottom at any
/// depth, and `fov_deg` isn't read.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RuinCamera {
    pub eye: RuinVec3,
    pub target: RuinVec3,
    pub up: RuinVec3,
    pub fov_deg: f32,
    pub near_plane: f32,
    pub height: f32,
}

/// What a 3D view's camera keeps in view (`RUIN_FIT3D_*`, each reading its own fields), with `margin` clear at each
/// edge of the view ({0.05, `RUIN_LENGTH3D_VIEW`} is a twentieth of its height). `steady` keeps the camera the same
/// distance off whichever way it's turned, for a view that turns. `zoom` comes that many times as near as fits; 0
/// is 1.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RuinFit3d {
    #[cfg_attr(abi, values(RuinFit3dKind))]
    pub kind: u32,
    pub center: RuinVec3,
    pub radius: f32,
    pub size: RuinVec3,
    pub node: u64,
    pub margin: RuinLength3d,
    pub steady: bool,
    pub zoom: f32,
}

/// How shapes are drawn: a fill for those with an inside (discs, sectors, closed polylines) and a stroke, each
/// used only where `fill_on` or `stroke_on` says, and the id a click on the shape picks (0 for none). Colors are
/// straight-alpha RGBA8 with red in the low byte. A dash `on` of 0 is a solid line. `cap`: 0 butt, 1 round,
/// 2 square; `join`: 0 miter, 1 round, 2 bevel.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RuinStyle3d {
    pub fill_on: bool,
    pub fill: u32,
    pub stroke_on: bool,
    pub stroke: u32,
    pub width: RuinLength3d,
    pub dash_on: RuinLength3d,
    pub dash_off: RuinLength3d,
    pub cap: u32,
    pub join: u32,
    pub pick: u64,
}

/// A ring, arc, disc or sector (`RUIN_ROUND3D_*`) round `center`, lying as `orient` says (`RUIN_ORIENT3D_*`).
/// Angles are in degrees, counterclockwise round the plane's normal from +x (seen from above, on the ground);
/// rings and discs ignore them.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RuinRound3d {
    #[cfg_attr(abi, values(RuinRound3dKind))]
    pub kind: u32,
    pub center: RuinVec3,
    pub radius: RuinLength3d,
    pub from_deg: f32,
    pub sweep_deg: f32,
    #[cfg_attr(abi, values(RuinOrient3d))]
    pub orient: u32,
    pub normal: RuinVec3,
}

impl From<RuinCamera> for Camera {
    fn from(c: RuinCamera) -> Camera {
        let mut to = Camera::look_at(vec3(c.eye), vec3(c.target))
            .up(vec3(c.up))
            .fov_deg(c.fov_deg)
            .near(c.near_plane);
        // Below 0 or not a number is a mistake that shows nothing, not a perspective camera.
        to.height = (c.height != 0.0).then_some(c.height);
        to
    }
}

impl From<Camera> for RuinCamera {
    fn from(c: Camera) -> RuinCamera {
        RuinCamera {
            eye: from_vec3(c.eye),
            target: from_vec3(c.target),
            up: from_vec3(c.up),
            fov_deg: c.fov_deg,
            near_plane: c.near,
            height: c.height.unwrap_or(0.0),
        }
    }
}

/// What's being recorded: a view's frame (`ruin_view3d_begin`), or a model (`ruin_model3d_begin`).
pub(crate) struct Drawing3d {
    node: NodeId,
    view: View3d,
    fill: Option<Color>,
    stroke: Option<Stroke>,
    pick: Option<u64>,
    light: Vec3,
    /// The share of a stroke's alpha its lines keep behind solids, once `ruin_view3d_hidden_lines` says one.
    hidden: Option<f32>,
    /// The least a stroke is drawn wide, in pixels.
    least: f32,
    /// Whether it's drawn over the whole scene (`ruin_view3d_set_on_top`).
    on_top: bool,
    /// For a model, what was being recorded when it was begun, which goes on after it.
    model: Option<Option<Box<Drawing3d>>>,
}

impl Drawing3d {
    /// Starts recording what `node` draws, in the starting style.
    fn new(node: NodeId, camera: Camera) -> Drawing3d {
        Drawing3d {
            node,
            view: View3d::new(camera),
            fill: None,
            stroke: Some(Stroke::px(1.0)),
            pick: None,
            light: LIGHT,
            hidden: None,
            least: 0.0,
            on_top: false,
            model: None,
        }
    }
}

/// Starts recording what view `node` draws this frame, dropping what was being recorded. Returns the view's element.
pub(crate) fn begin(d: &mut RuinDocument, node: RuinNode) -> Result<NodeId, Fail> {
    let n = view(d, node)?;
    let camera = d
        .doc
        .view3d(n)
        .map(|v| v.camera)
        .ok_or_else(|| Fail::new(RUIN_ERROR_STATE, format!("node {node} isn't a 3D view")))?;
    d.drawing3d = Some(Box::new(Drawing3d::new(n, camera)));
    Ok(n)
}

/// Whether what's being recorded is view `node`'s frame, not a model.
pub(crate) fn records(d: &RuinDocument, node: NodeId) -> bool {
    (d.drawing3d.as_ref()).is_some_and(|r| r.node == node && r.model.is_none())
}

/// Ends the frame being recorded, which replaces what its view drew.
pub(crate) fn end(d: &mut RuinDocument) -> Result<Change, Fail> {
    if d.drawing3d.as_ref().is_some_and(|r| r.model.is_some()) {
        return Err(Fail::new(
            RUIN_ERROR_STATE,
            "a 3D model is still being recorded: call ruin_model3d_end first",
        ));
    }
    let r = d
        .drawing3d
        .take()
        .ok_or_else(|| Fail::new(RUIN_ERROR_STATE, "no 3D view is being drawn"))?;
    Ok(d.doc.set_shapes3d(r.node, r.view.into_shapes()))
}

/// Starts recording a model, its text set in element `node`'s font, setting what's being recorded aside.
pub(crate) fn begin_model(d: &mut RuinDocument, node: RuinNode) -> Result<(), Fail> {
    let n = d.node(node)?;
    // Only its shapes are used: any camera does.
    let camera = Camera::look_at([0.0, 0.0, 1.0], [0.0; 3]);
    let outer = d.drawing3d.take();
    d.drawing3d = Some(Box::new(Drawing3d {
        model: Some(outer),
        ..Drawing3d::new(n, camera)
    }));
    Ok(())
}

/// The model being recorded, what was set aside for it going on.
pub(crate) fn end_model(d: &mut RuinDocument) -> Result<Model3d, Fail> {
    match d.drawing3d.take() {
        Some(mut r) if r.model.is_some() => {
            d.drawing3d = r.model.take().flatten();
            Ok(Model3d::from_shapes(r.view.shapes()))
        }
        other => {
            d.drawing3d = other;
            Err(Fail::new(
                RUIN_ERROR_STATE,
                "no 3D model is being recorded: call ruin_model3d_begin first",
            ))
        }
    }
}

pub(crate) fn vec3(v: RuinVec3) -> Vec3 {
    [v.x, v.y, v.z]
}

pub(crate) fn from_vec3([x, y, z]: Vec3) -> RuinVec3 {
    RuinVec3 { x, y, z }
}

pub(crate) fn length(l: RuinLength3d) -> Result<Length, Fail> {
    match l.unit {
        RUIN_LENGTH3D_PX => Ok(Length::Px(l.value)),
        RUIN_LENGTH3D_WORLD => Ok(Length::World(l.value)),
        RUIN_LENGTH3D_VIEW => Ok(Length::View(l.value)),
        u => Err(Fail::range(format!("{u} isn't a RUIN_LENGTH3D_ unit"))),
    }
}

/// Element `node`, which must be a 3D view.
pub(crate) fn view(d: &RuinDocument, node: RuinNode) -> Result<NodeId, Fail> {
    let n = d.node(node)?;
    match d.doc.view3d(n) {
        Some(_) => Ok(n),
        None => Err(Fail::new(RUIN_ERROR_STATE, format!("node {node} isn't a 3D view"))),
    }
}

/// The camera of the view being recorded.
pub(crate) fn seen_from(d: &RuinDocument) -> Result<Camera, Fail> {
    (d.drawing3d.as_ref()).map(|r| r.view.camera).ok_or_else(|| {
        Fail::new(
            RUIN_ERROR_STATE,
            "nothing 3D is being drawn: call ruin_view3d_begin first",
        )
    })
}

#[cold]
#[inline(never)]
fn not_drawing() -> Fail {
    Fail::new(
        RUIN_ERROR_STATE,
        "nothing 3D is being drawn: call ruin_view3d_begin or ruin_model3d_begin first",
    )
}

/// Adds a shape to the frame being recorded, in its style.
pub(crate) fn add(d: &mut RuinDocument, f: impl FnOnce(&mut Draw3d<'_>)) -> Result<(), Fail> {
    let r = d.drawing3d.as_mut().ok_or_else(not_drawing)?;
    let (fill, pick, light, on_top) = (r.fill, r.pick, r.light, r.on_top);
    let stroke = r.stroke.map(|s| s.hidden(r.hidden.unwrap_or(HIDDEN)).at_least(r.least));
    // Text is set in the view element's font.
    r.view.add_with(Some(d.doc.letters3d(r.node)), |draw| {
        draw.light(light);
        match fill {
            Some(c) => draw.fill(c),
            None => draw.no_fill(),
        };
        match stroke {
            Some(s) => draw.stroke(s),
            None => draw.no_stroke(),
        };
        match pick {
            Some(p) => draw.pick(p),
            None => draw.no_pick(),
        };
        if on_top {
            draw.on_top();
        } else {
            draw.in_scene();
        }
        f(draw);
    });
    Ok(())
}

/// Makes element `node`'s content box a 3D view looking through `camera`, or turns the camera of the view it is. CSS
/// sizes, clips and transforms the box as any other. Fails with `RUIN_ERROR_RANGE` for a removed node.
///
/// # Safety
/// `doc` is null or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_view3d_set_camera(
    doc: *mut RuinDocument,
    node: RuinNode,
    camera: RuinCamera,
) -> RuinChange {
    // SAFETY: the caller promises a live/null document.
    unsafe {
        with_change(doc, |d| {
            let n = d.node(node)?;
            Ok(d.doc.set_camera3d(n, camera.into()))
        })
    }
}

/// Keeps `how`'s margin, steadiness and zoom.
fn fitted(fit: Fit, how: &RuinFit3d) -> Result<Fit, Fail> {
    if !(how.zoom >= 0.0 && how.zoom.is_finite()) {
        return Err(Fail::range(format!("a zoom of {}", how.zoom)));
    }
    let fit = fit.margin(length(how.margin)?);
    let fit = if how.steady { fit.steady() } else { fit };
    Ok(if how.zoom > 0.0 { fit.zoom(how.zoom) } else { fit })
}

/// Has 3D view `node`'s camera keep `fit` in view: `ruin_view3d_set_camera` gives the way it looks (its turn, field
/// of view and up; any distance will do), and how far off it is and where it's aimed are worked out so what's kept
/// fills the view, whole, at once and whenever the view's size, what's kept or the way it looks changes.
/// `RUIN_FIT3D_NONE` leaves the camera where it is from here on. A node that isn't a 3D view fails with
/// `RUIN_ERROR_STATE`; a kind, unit, zoom or scene node that isn't one, with `RUIN_ERROR_RANGE`.
///
/// # Safety
/// `doc` is null or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_view3d_fit(doc: *mut RuinDocument, node: RuinNode, fit: RuinFit3d) -> RuinChange {
    // SAFETY: the caller promises a live/null document.
    unsafe {
        with_change(doc, |d| {
            let n = view(d, node)?;
            let what = match fit.kind {
                RUIN_FIT3D_NONE => return Ok(d.doc.unfit_camera3d(n)),
                RUIN_FIT3D_SCENE => Fit::scene(),
                RUIN_FIT3D_SPHERE => Fit::sphere(vec3(fit.center), fit.radius),
                RUIN_FIT3D_BLOCK => Fit::block(vec3(fit.center), vec3(fit.size)),
                RUIN_FIT3D_NODE => Fit::node(
                    SceneNode::from_bits(fit.node)
                        .filter(|s| d.doc.scene3d(n).is_some_and(|scene| scene.contains(*s)))
                        .ok_or_else(|| Fail::range(format!("{} isn't a node of the view's scene", fit.node)))?,
                ),
                k => return Err(Fail::range(format!("{k} isn't a RUIN_FIT3D_ kind"))),
            };
            let fit = fitted(what, &fit)?;
            Ok(d.doc.fit_camera3d(n, fit))
        })
    }
}

/// Has 3D view `node`'s camera keep `count` points in view, as `ruin_view3d_fit` does, with `fit`'s margin,
/// steadiness and zoom (its other fields aren't read).
///
/// # Safety
/// `doc` is null or live; `points` points to `count` readable points, or is null when `count` is 0.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_view3d_fit_points(
    doc: *mut RuinDocument,
    node: RuinNode,
    points: *const RuinVec3,
    count: usize,
    fit: RuinFit3d,
) -> RuinChange {
    // SAFETY: the caller promises a live/null document and `count` readable points.
    unsafe {
        with_change(doc, |d| {
            let points: Vec<Vec3> = slice(points, count)?.iter().copied().map(vec3).collect();
            let n = view(d, node)?;
            let fit = fitted(Fit::points(&points), &fit)?;
            Ok(d.doc.fit_camera3d(n, fit))
        })
    }
}

/// Writes to `out_camera` the camera 3D view `node` is seen through: the one set, or where `ruin_view3d_fit` placed
/// it. A node that isn't a 3D view returns `RUIN_ERROR_STATE`.
///
/// # Safety
/// `doc` is null or live; `out_camera` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_view3d_camera(
    doc: *mut RuinDocument,
    node: RuinNode,
    out_camera: *mut RuinCamera,
) -> RuinStatus {
    // SAFETY: the caller promises a live/null document and a null/writable output.
    unsafe {
        with_status(doc, |d| {
            let n = view(d, node)?;
            if let Some(v) = d.doc.view3d(n) {
                put(out_camera, v.camera.into());
            }
            Ok(())
        })
    }
}

/// Starts recording what 3D view `node` draws this frame, in the starting style (no fill, a white stroke one
/// pixel wide, no pick id). A recording not ended is dropped. A node that isn't a 3D view yet
/// (`ruin_view3d_set_camera` makes it one) returns `RUIN_ERROR_STATE`.
///
/// # Safety
/// `doc` is null or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_view3d_begin(doc: *mut RuinDocument, node: RuinNode) -> RuinStatus {
    // SAFETY: the caller promises a live/null document.
    unsafe { with_status(doc, |d| begin(d, node).map(drop)) }
}

/// Sets the style the shapes added after it take. A cap, join or unit out of range returns `RUIN_ERROR_RANGE`.
///
/// # Safety
/// `doc` is null or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_view3d_style(doc: *mut RuinDocument, style: RuinStyle3d) -> RuinStatus {
    // SAFETY: the caller promises a live/null document.
    unsafe {
        with_status(doc, |d| {
            let cap = match style.cap {
                0 => LineCap::Butt,
                1 => LineCap::Round,
                2 => LineCap::Square,
                c => return Err(Fail::range(format!("{c} isn't a cap"))),
            };
            let join = match style.join {
                0 => LineJoin::Miter,
                1 => LineJoin::Round,
                2 => LineJoin::Bevel,
                j => return Err(Fail::range(format!("{j} isn't a join"))),
            };
            let mut stroke = Stroke::new(length(style.width)?)
                .color(color(style.stroke))
                .cap(cap)
                .join(join);
            if style.dash_on.value > 0.0 {
                stroke = stroke.dash(length(style.dash_on)?, length(style.dash_off)?);
            }
            let r = d
                .drawing3d
                .as_mut()
                .ok_or_else(|| Fail::new(RUIN_ERROR_STATE, "no 3D view is being drawn"))?;
            r.fill = style.fill_on.then(|| color(style.fill));
            r.stroke = style.stroke_on.then_some(stroke);
            r.pick = (style.pick != 0).then_some(style.pick);
            Ok(())
        })
    }
}

/// Adds a straight line from `a` to `b`.
///
/// # Safety
/// `doc` is null or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_view3d_segment(doc: *mut RuinDocument, a: RuinVec3, b: RuinVec3) -> RuinStatus {
    // SAFETY: the caller promises a live/null document.
    unsafe {
        with_status(doc, |d| {
            add(d, |draw| {
                draw.segment(vec3(a), vec3(b));
            })
        })
    }
}

/// Adds lines through `count` points, or with [`RUIN_POLYLINE_CLOSED`](crate::effect_shapes::RUIN_POLYLINE_CLOSED) for
/// `ends`, closed back to the first and filled.
///
/// # Safety
/// `doc` is null or live; `points` points to `count` readable points, or is null when `count` is 0.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_view3d_polyline(
    doc: *mut RuinDocument,
    points: *const RuinVec3,
    count: usize,
    ends: RuinPolyline,
) -> RuinStatus {
    // SAFETY: the caller promises a live/null document and `count` readable points.
    unsafe {
        with_status(doc, |d| {
            let points: Vec<Vec3> = slice(points, count)?.iter().copied().map(vec3).collect();
            let ends = polyline(ends)?;
            add(d, |draw| {
                match ends {
                    Polyline::Closed => draw.polygon(&points),
                    Polyline::Open => draw.polyline(&points),
                };
            })
        })
    }
}

/// Adds a ring, arc, disc or sector. A kind, orientation or unit out of range returns `RUIN_ERROR_RANGE`.
///
/// # Safety
/// `doc` is null or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_view3d_round(doc: *mut RuinDocument, round: RuinRound3d) -> RuinStatus {
    // SAFETY: the caller promises a live/null document.
    unsafe {
        with_status(doc, |d| {
            let radius = length(round.radius)?;
            let c = vec3(round.center);
            if round.kind > RUIN_ROUND3D_SECTOR {
                return Err(Fail::range(format!("{} isn't a RUIN_ROUND3D_ kind", round.kind)));
            }
            if round.orient > RUIN_ORIENT3D_FACING {
                return Err(Fail::range(format!("{} isn't a RUIN_ORIENT3D_ value", round.orient)));
            }
            add(d, |draw| {
                let added = match round.kind {
                    RUIN_ROUND3D_RING => draw.ring(c, radius),
                    RUIN_ROUND3D_ARC => draw.arc(c, radius, round.from_deg, round.sweep_deg),
                    RUIN_ROUND3D_DISC => draw.disc(c, radius),
                    _ => draw.sector(c, radius, round.from_deg, round.sweep_deg),
                };
                match round.orient {
                    RUIN_ORIENT3D_NORMAL => {
                        added.normal(vec3(round.normal));
                    }
                    RUIN_ORIENT3D_FACING => {
                        added.facing_camera();
                    }
                    _ => {}
                }
            })
        })
    }
}

/// Adds a grid of `columns` by `rows` cells from `origin`, each cell `u` across and `v` along. Its lines aren't seen
/// through what stands on it, unless `ruin_view3d_hidden_lines` says so.
///
/// # Safety
/// `doc` is null or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_view3d_grid(
    doc: *mut RuinDocument,
    origin: RuinVec3,
    u: RuinVec3,
    v: RuinVec3,
    columns: u16,
    rows: u16,
) -> RuinStatus {
    // SAFETY: the caller promises a live/null document.
    unsafe {
        with_status(doc, |d| {
            let hidden = d.drawing3d.as_ref().and_then(|r| r.hidden).unwrap_or(0.0);
            add(d, |draw| {
                draw.grid(vec3(origin), vec3(u), vec3(v), [columns, rows])
                    .hidden(hidden);
            })
        })
    }
}

/// Lights the spheres and capsules added after it from direction `toward` (from them toward the light, in the
/// scene's axes): one light, far away. A view's drawing starts lit from above, a little left and in front of a
/// camera looking toward -z. A zero or non-finite direction returns `RUIN_ERROR_RANGE`.
///
/// # Safety
/// `doc` is null or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_view3d_light(doc: *mut RuinDocument, toward: RuinVec3) -> RuinStatus {
    // SAFETY: the caller promises a live/null document.
    unsafe {
        with_status(doc, |d| {
            let v = vec3(toward);
            if !(v.iter().all(|c| c.is_finite()) && v.iter().any(|c| *c != 0.0)) {
                return Err(Fail::range(format!("{v:?} isn't a direction")));
            }
            let r = d
                .drawing3d
                .as_mut()
                .ok_or_else(|| Fail::new(RUIN_ERROR_STATE, "no 3D view is being drawn"))?;
            r.light = v;
            Ok(())
        })
    }
}

/// Adds a ball round `center`, `radius` across: its fill shaded by the light, its stroke its outline. One that
/// reaches behind the camera's near plane isn't drawn.
///
/// # Safety
/// `doc` is null or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_view3d_sphere(
    doc: *mut RuinDocument,
    center: RuinVec3,
    radius: RuinLength3d,
) -> RuinStatus {
    // SAFETY: the caller promises a live/null document.
    unsafe {
        with_status(doc, |d| {
            let radius = length(radius)?;
            add(d, |draw| {
                draw.sphere(vec3(center), radius);
            })
        })
    }
}

/// Sets how the lines added after it (not spheres', capsules' or text's outlines) are drawn where a solid hides them:
/// with `share` of their stroke's alpha, held to 0 to 1, dashed behind it and unbroken inside it. 1 draws them as in
/// sight and 0 leaves them out.
/// It starts at `RUIN_HIDDEN_LINES` each frame for all but a grid's, which start at 0: a floor's lines aren't seen
/// through what stands on it. Not a number returns `RUIN_ERROR_RANGE`.
///
/// # Safety
/// `doc` is null or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_view3d_hidden_lines(doc: *mut RuinDocument, share: f32) -> RuinStatus {
    // SAFETY: the caller promises a live/null document.
    unsafe {
        with_status(doc, |d| {
            if share.is_nan() {
                return Err(Fail::range("a hidden lines share that isn't a number"));
            }
            let r = d
                .drawing3d
                .as_mut()
                .ok_or_else(|| Fail::new(RUIN_ERROR_STATE, "no 3D view is being drawn"))?;
            r.hidden = Some(share.clamp(0.0, 1.0));
            Ok(())
        })
    }
}

/// Draws the lines added after it no thinner than `px` pixels, however far off they are: a width in scene units
/// (`RUIN_LENGTH3D_WORLD`) shrinks with distance down to that, so a road is as wide as its lanes from near by and still
/// a line from high above. It starts at 0 each frame. A width that isn't finite, or is under 0, returns
/// `RUIN_ERROR_RANGE`.
///
/// # Safety
/// `doc` is null or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_view3d_least_width(doc: *mut RuinDocument, px: f32) -> RuinStatus {
    // SAFETY: the caller promises a live/null document.
    unsafe {
        with_status(doc, |d| {
            if !(px >= 0.0 && px.is_finite()) {
                return Err(Fail::range(format!("a least width of {px} pixels")));
            }
            let r = d
                .drawing3d
                .as_mut()
                .ok_or_else(|| Fail::new(RUIN_ERROR_STATE, "no 3D view is being drawn"))?;
            r.least = px;
            Ok(())
        })
    }
}

/// Adds `text` at `at`, set in the
/// view element's font with an em `size` long, filled and outlined in the style. Each line is centered on `at`,
/// the first's baseline through it. It faces the camera, unless `across` and `up` span a plane: then it lies in
/// it, its lines along `across` and its letters standing toward `up` (`{1,0,0}` and `{0,0,-1}` lay it on the
/// ground). A click anywhere in its box picks it. Text that isn't UTF-8 returns `RUIN_ERROR_UTF8`, and a unit out
/// of range `RUIN_ERROR_RANGE`.
///
/// # Safety
/// `doc` is null or live; `text` is readable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_view3d_text(
    doc: *mut RuinDocument,
    at: RuinVec3,
    text: RuinStr,
    size: RuinLength3d,
    across: RuinVec3,
    up: RuinVec3,
) -> RuinStatus {
    // SAFETY: the caller promises a live/null document and readable text.
    unsafe {
        with_status(doc, |d| {
            let size = length(size)?;
            let text = utf8(text, "text")?;
            add(d, |draw| {
                draw.text(vec3(at), text, size).along(vec3(across), vec3(up));
            })
        })
    }
}

/// Adds a rod from `a` to `b` with round ends, `radius` thick, its fill shaded across it by the light. It has no
/// stroke, and one that reaches behind the camera's near plane isn't drawn.
///
/// # Safety
/// `doc` is null or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_view3d_capsule(
    doc: *mut RuinDocument,
    a: RuinVec3,
    b: RuinVec3,
    radius: RuinLength3d,
) -> RuinStatus {
    // SAFETY: the caller promises a live/null document.
    unsafe {
        with_status(doc, |d| {
            let radius = length(radius)?;
            add(d, |draw| {
                draw.capsule(vec3(a), vec3(b), radius);
            })
        })
    }
}

/// Adds a block round `center`, `size` across, high and deep in scene units, each face filled flat and lit by the
/// light, the stroke outlining the faces in sight. It's turned so its width runs along `across` and its height
/// toward `up`, unless they don't span a plane (zeros leave it square to the axes), and its top narrows across
/// by `taper` (held to 0 to 1: 0 a box, 1 a ridge, a gable roof). One that reaches behind the camera's near plane
/// isn't drawn. A size that isn't positive and finite, or a taper that isn't a number, returns
/// `RUIN_ERROR_RANGE`.
///
/// # Safety
/// `doc` is null or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_view3d_block(
    doc: *mut RuinDocument,
    center: RuinVec3,
    size: RuinVec3,
    across: RuinVec3,
    up: RuinVec3,
    taper: f32,
) -> RuinStatus {
    // SAFETY: the caller promises a live/null document.
    unsafe {
        with_status(doc, |d| {
            let size = vec3(size);
            if !size.iter().all(|v| *v > 0.0 && v.is_finite()) || taper.is_nan() {
                return Err(Fail::range(
                    "a block size that isn't positive, or a taper that isn't a number",
                ));
            }
            add(d, |draw| {
                draw.block(vec3(center), size)
                    .along(vec3(across), vec3(up))
                    .taper(taper);
            })
        })
    }
}

/// Adds an arrow from `from` to `to`, its head `head` long.
///
/// # Safety
/// `doc` is null or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_view3d_arrow(
    doc: *mut RuinDocument,
    from: RuinVec3,
    to: RuinVec3,
    head: RuinLength3d,
) -> RuinStatus {
    // SAFETY: the caller promises a live/null document.
    unsafe {
        with_status(doc, |d| {
            let head = length(head)?;
            add(d, |draw| {
                draw.arrow(vec3(from), vec3(to), head);
            })
        })
    }
}

/// Ends the frame `ruin_view3d_begin` started: what was added replaces what the view drew. A frame recorded the same as
/// the last is `RUIN_UNCHANGED`, and repaints nothing.
///
/// # Safety
/// `doc` is null or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_view3d_end(doc: *mut RuinDocument) -> RuinChange {
    // SAFETY: the caller promises a live/null document.
    unsafe { with_change(doc, end) }
}

/// Makes `node` a plain box again, drawing nothing of a 3D view. One that wasn't a view is `RUIN_UNCHANGED`.
///
/// # Safety
/// `doc` is null or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_view3d_remove(doc: *mut RuinDocument, node: RuinNode) -> RuinChange {
    // SAFETY: the caller promises a live/null document.
    unsafe {
        with_change(doc, |d| {
            let n = d.node(node)?;
            Ok(d.doc.remove_view3d(n))
        })
    }
}

/// Writes to `out_pick` the pick id of the shape of 3D view `node` under point (`x`, `y`) (in target pixels, as
/// input is), the last drawn of those with one; 0 when there's none there.
///
/// # Safety
/// `doc` is null or live; `out_pick` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_view3d_pick(
    doc: *mut RuinDocument,
    node: RuinNode,
    x: f32,
    y: f32,
    out_pick: *mut u64,
) -> RuinStatus {
    // SAFETY: the caller promises a live/null document and a null/writable output.
    unsafe {
        with_status(doc, |d| {
            let n = d.node(node)?;
            let (x, y) = d.css(x, y);
            put(out_pick, d.doc.pick3d(n, x, y).unwrap_or(0));
            Ok(())
        })
    }
}

/// Writes to `out_from` and `out_way` the ray of 3D view `node` under point (`x`, `y`) (in target pixels, as input is):
/// the camera's eye, and the way from it through the point, a unit long, both in the scene's units. It's what a pointer
/// is over where there's no shape to pick: where on the ground a click lands (`ruin_voxels_hit`), or where a drag
/// crosses a plane. A node that isn't a 3D view, or isn't laid out yet, returns `RUIN_ERROR_STATE`.
///
/// # Safety
/// `doc` is null or live; `out_from` and `out_way` are null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_view3d_ray(
    doc: *mut RuinDocument,
    node: RuinNode,
    x: f32,
    y: f32,
    out_from: *mut RuinVec3,
    out_way: *mut RuinVec3,
) -> RuinStatus {
    // SAFETY: the caller promises a live/null document and null/writable outputs.
    unsafe {
        with_status(doc, |d| {
            let n = view(d, node)?;
            let (x, y) = d.css(x, y);
            let [from, way] = d
                .doc
                .ray3d(n, x, y)
                .ok_or_else(|| Fail::new(RUIN_ERROR_STATE, "the 3D view isn't laid out yet"))?;
            put(out_from, from_vec3(from));
            put(out_way, from_vec3(way));
            Ok(())
        })
    }
}

/// Draws 3D view `node` with `samples` samples a pixel: 1, 2, 4 or 8, others taken as the nearest below and held to
/// what the renderer has; 0 for the document's (`ruin_document_set_samples3d`). More smooth its edges, and cost
/// memory and time. Fails with `RUIN_ERROR_STATE` for a node that isn't a 3D view.
///
/// # Safety
/// `doc` is null or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_view3d_set_samples(doc: *mut RuinDocument, node: RuinNode, samples: u32) -> RuinChange {
    // SAFETY: the caller promises a live/null document.
    unsafe {
        with_change(doc, |d| {
            let n = view(d, node)?;
            Ok(d.doc
                .set_view_samples3d(n, (samples > 0).then_some(samples.min(8) as u8)))
        })
    }
}

/// Draws the document's 3D views with `samples` samples a pixel, as `ruin_view3d_set_samples` takes them, unless a view
/// says otherwise. It starts at 1.
///
/// # Safety
/// `doc` is null or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_set_samples3d(doc: *mut RuinDocument, samples: u32) -> RuinChange {
    // SAFETY: the caller promises a live/null document.
    unsafe { with_change(doc, |d| Ok(d.doc.set_samples3d(samples.min(8) as u8))) }
}

/// Pins element `label` to scene point `point` of 3D view `view`: each update moves it so that its anchor
/// (`anchor_x`, `anchor_y`, shares of its border box: 0.5, 1 is the middle of its bottom edge) is where the point
/// is seen. The label should be an absolutely positioned child of the view; a point behind the camera puts it
/// just off the view's top left corner, which `overflow: clip` on the view hides.
///
/// # Safety
/// `doc` is null or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_view3d_pin(
    doc: *mut RuinDocument,
    label: RuinNode,
    view: RuinNode,
    point: RuinVec3,
    anchor_x: f32,
    anchor_y: f32,
) -> RuinChange {
    // SAFETY: the caller promises a live/null document.
    unsafe {
        with_change(doc, |d| {
            let (l, v) = (d.node(label)?, d.node(view)?);
            Ok(d.doc.pin3d(l, v, vec3(point), (anchor_x, anchor_y)))
        })
    }
}

/// Has pinned label `label` make room for the others pinned in its view, as the names on a map do: it's
/// `:state(crowded)` while its box, with `room` CSS pixels more on every side, is over that of a label with a higher
/// `rank` that's shown, and the page's CSS says what that does (`opacity: 0`, say). Labels without a rank take no part.
///
/// # Safety
/// `doc` is null or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_view3d_rank_pin(
    doc: *mut RuinDocument,
    label: RuinNode,
    rank: i32,
    room: f32,
) -> RuinChange {
    // SAFETY: the caller promises a live/null document.
    unsafe {
        with_change(doc, |d| {
            let l = d.node(label)?;
            Ok(d.doc.rank_pin3d(l, Some(rank), room))
        })
    }
}

/// Takes `label`'s rank away (`ruin_view3d_rank_pin`): it's shown whatever is under it.
///
/// # Safety
/// `doc` is null or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_view3d_unrank_pin(doc: *mut RuinDocument, label: RuinNode) -> RuinChange {
    // SAFETY: the caller promises a live/null document.
    unsafe {
        with_change(doc, |d| {
            let l = d.node(label)?;
            Ok(d.doc.rank_pin3d(l, None, 0.0))
        })
    }
}

/// Unpins `label`, putting it back where it's laid out. One that wasn't pinned is `RUIN_UNCHANGED`.
///
/// # Safety
/// `doc` is null or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_view3d_unpin(doc: *mut RuinDocument, label: RuinNode) -> RuinChange {
    // SAFETY: the caller promises a live/null document.
    unsafe {
        with_change(doc, |d| {
            let l = d.node(label)?;
            Ok(d.doc.unpin3d(l))
        })
    }
}

/// Whether what's added after it is drawn over the whole scene, whatever is in front of it, as handles are: a skeleton in its body,
/// where two things touch. What's drawn so is in the order it was added. It starts off each frame.
///
/// # Safety
/// `doc` is null or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_view3d_set_on_top(doc: *mut RuinDocument, on_top: bool) -> RuinChange {
    // SAFETY: the caller promises a live/null document.
    unsafe {
        with_change(doc, |d| {
            let r = d
                .drawing3d
                .as_mut()
                .ok_or_else(|| Fail::new(RUIN_ERROR_STATE, "no 3D view is being drawn"))?;
            Ok(Change::when(std::mem::replace(&mut r.on_top, on_top) != on_top))
        })
    }
}

/// Writes to `out_x` and `out_y` where point `at` of the scene falls in 3D view `node`, in target pixels from its border box's top
/// left corner: where to put a label of HTML that follows it. Returns false, and writes nothing, for one behind the camera, or a
/// node that isn't a 3D view that's laid out.
///
/// # Safety
/// `doc` is null or live; `out_x` and `out_y` are null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_view3d_project(
    doc: *mut RuinDocument,
    node: RuinNode,
    at: RuinVec3,
    out_x: *mut f32,
    out_y: *mut f32,
) -> bool {
    // SAFETY: the caller promises a live/null document and null/writable outputs.
    unsafe {
        with(doc, false, |d| {
            let n = view(d, node)?;
            let Some((x, y)) = d.doc.project3d(n, vec3(at)) else {
                return Ok(false);
            };
            put(out_x, x * d.scale);
            put(out_y, y * d.scale);
            Ok(true)
        })
    }
}
