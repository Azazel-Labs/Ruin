//! Meshes and models: triangles, and drawings kept to draw again. A 3D view records its shapes afresh each frame, which
//! is cheap for a gizmo and dear for a town. A mesh (`ruin_mesh3d_new`) is triangles handed over once, and a model
//! (`ruin_model3d_begin`) is any shapes recorded once, drawn from then on for the cost of a line, wherever it's put, in
//! as many views and documents as want it.
//!
//! ```c
//! RuinMesh3d *hills = ruin_mesh3d_new(&data);
//! ruin_model3d_begin(doc, view);              // the ruin_view3d_ shapes go to the model until it's ended
//! ruin_view3d_style(doc, white);
//! ruin_view3d_mesh(doc, hills);
//! RuinModel3d *tile = ruin_model3d_end(doc);
//! ruin_mesh3d_free(hills);                    // the model keeps what it draws
//! // Each frame:
//! ruin_view3d_begin(doc, view);
//! ruin_view3d_model(doc, tile, where, 1.0f);
//! ruin_view3d_end(doc);
//! ```
//!
//! Neither changes once it's made, so any thread may draw or free one, and freeing one doesn't take it out of what
//! already draws it. To make them on a loading thread, use a document of that thread's own: what it records draws in any.
//!
//! The scene's axes are right-handed, y up. A left-handed, y-up engine (Unity) gives (x, y, -z) for its points, normals
//! and places, and (-x, -y, z, w) for its quaternions. A left-handed, z-up one (Unreal) gives (y, z, -x) and
//! (-y, -z, x, w), and its scales in that order too: (y, z, x). Both sides of a triangle are drawn, so its winding needs
//! no change.

#![cfg_attr(
    abi,
    element(no = "a scene in a 3D view has a type of its own, made from the view's element")
)]

use std::sync::Arc;

use ruin::view3d::scene::Shape;
use ruin::view3d::{Mesh, Model3d};

use crate::document::{RuinDocument, RuinNode};
use crate::effect_shapes::color;
use crate::ffi::{Fail, RuinChange, RuinStatus, free, guard, put, slice, status, with, with_change, with_status};
use crate::scenes3d::{self, RuinTransform3d, transform};
use crate::views3d::{RuinVec3, add, begin_model, end_model, from_vec3, vec3};

/// Triangles, kept to draw. Any thread may use it, and several at once.
#[cfg_attr(abi, thread(any))]
pub struct RuinMesh3d {
    mesh: Arc<Mesh>,
}

impl RuinMesh3d {
    /// `mesh` as a handle the caller frees.
    pub(crate) fn boxed(mesh: Mesh) -> *mut RuinMesh3d {
        Box::into_raw(Box::new(RuinMesh3d { mesh: Arc::new(mesh) }))
    }
}

/// A drawing, kept to draw again. Any thread may use it, and several at once.
#[cfg_attr(abi, thread(any))]
pub struct RuinModel3d {
    model: Model3d,
}

impl RuinModel3d {
    /// `model` as a handle the caller frees.
    pub(crate) fn boxed(model: Model3d) -> *mut RuinModel3d {
        Box::into_raw(Box::new(RuinModel3d { model }))
    }
}

/// What a mesh is made of (`ruin_mesh3d_new`), read during the call. `points` holds `point_count` points, and `indices`
/// `index_count` numbers of them, three a triangle. `colors`, one a point (straight-alpha RGBA8, red in the low byte),
/// are blended between them and tinted by the fill it's drawn with; null is white. `normals`, one a point, have it lit
/// by the light; with null it's drawn in its plain colors. `matte` leaves the light's highlight out, as earth, cloth and
/// plaster have none.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RuinMeshData3d {
    pub points: *const RuinVec3,
    pub point_count: usize,
    pub indices: *const u32,
    pub index_count: usize,
    #[cfg_attr(abi, optional)]
    pub colors: *const u32,
    #[cfg_attr(abi, optional)]
    pub normals: *const RuinVec3,
    pub matte: bool,
}

impl Default for RuinMeshData3d {
    /// No triangles.
    fn default() -> RuinMeshData3d {
        RuinMeshData3d {
            points: std::ptr::null(),
            point_count: 0,
            indices: std::ptr::null(),
            index_count: 0,
            colors: std::ptr::null(),
            normals: std::ptr::null(),
            matte: false,
        }
    }
}

/// What's in a model: the box round it, from `min` to `max` (`min` over `max` when it draws nothing), and how many
/// bytes its geometry takes, in memory and again on a GPU that draws it.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RuinModelInfo3d {
    pub min: RuinVec3,
    pub max: RuinVec3,
    pub bytes: u64,
}

/// The mesh `mesh` points to.
///
/// # Safety
/// `mesh` is null or live for as long as the borrow lasts.
pub(crate) unsafe fn mesh_of<'a>(mesh: *const RuinMesh3d) -> Result<&'a Arc<Mesh>, Fail> {
    // SAFETY: passed on from the caller; a mesh never changes, so a shared borrow is sound on any thread.
    unsafe { mesh.as_ref() }
        .map(|m| &m.mesh)
        .ok_or_else(|| Fail::null("mesh"))
}

/// The model `model` points to.
///
/// # Safety
/// `model` is null or live for as long as the borrow lasts.
unsafe fn model_of<'a>(model: *const RuinModel3d) -> Result<&'a Model3d, Fail> {
    // SAFETY: passed on from the caller; a model never changes, so a shared borrow is sound on any thread.
    unsafe { model.as_ref() }
        .map(|m| &m.model)
        .ok_or_else(|| Fail::null("model"))
}

/// Makes a mesh of the triangles in `data`, copying them. An `index_count` that isn't three a triangle, or an index past
/// the last point, fails with `RUIN_ERROR_RANGE`; a triangle with a point that isn't finite is left out. Free it with
/// `ruin_mesh3d_free`. Null on a failure.
///
/// # Safety
/// `data` is null or points to a mesh's data whose arrays are readable as it says.
#[unsafe(no_mangle)]
#[cfg_attr(abi, returns(owned))]
pub unsafe extern "C" fn ruin_mesh3d_new(data: *const RuinMeshData3d) -> *mut RuinMesh3d {
    guard(std::ptr::null_mut(), || {
        // SAFETY: the caller promises null or a readable struct.
        let d = unsafe { data.as_ref() }.ok_or_else(|| Fail::null("data"))?;
        // SAFETY: the caller promises `point_count` points and `index_count` indices.
        let (points, indices) = unsafe { (slice(d.points, d.point_count)?, slice(d.indices, d.index_count)?) };
        let (triangles, rest) = indices.as_chunks::<3>();
        if !rest.is_empty() {
            return Err(Fail::range(format!(
                "{} indices aren't three a triangle",
                indices.len()
            )));
        }
        if let Some(i) = indices.iter().find(|i| **i as usize >= points.len()) {
            return Err(Fail::range(format!(
                "index {i} is past the last of {} points",
                points.len()
            )));
        }
        let mut mesh = Mesh::new(points.iter().copied().map(vec3).collect(), triangles.to_vec());
        if !d.colors.is_null() {
            // SAFETY: the caller promises a color a point.
            let colors = unsafe { slice(d.colors, d.point_count) }?;
            mesh = mesh.colors(colors.iter().copied().map(color).collect());
        }
        if !d.normals.is_null() {
            // SAFETY: the caller promises a normal a point.
            let normals = unsafe { slice(d.normals, d.point_count) }?;
            mesh = mesh.normals(normals.iter().copied().map(vec3).collect());
        }
        if d.matte {
            mesh = mesh.matte();
        }
        Ok(RuinMesh3d::boxed(mesh))
    })
}

/// Frees a mesh. Null does nothing. What draws it goes on drawing it.
///
/// # Safety
/// `mesh` is null or a mesh from this library that isn't used again.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_mesh3d_free(mesh: *mut RuinMesh3d) {
    // SAFETY: the caller promises `mesh` is null or a mesh made by `Box::into_raw` and not used again.
    unsafe { free(mesh) }
}

/// Adds a mesh to what's being recorded, its colors tinted by the style's fill (white leaves them as they are; without
/// a fill it draws nothing) and lit by `ruin_view3d_light` where it has normals. An opaque one hides what's behind it,
/// as a block does. It has no stroke.
///
/// # Safety
/// `doc` is null or live; `mesh` is null or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_view3d_mesh(doc: *mut RuinDocument, mesh: *const RuinMesh3d) -> RuinStatus {
    // SAFETY: the caller promises a live/null document and mesh.
    unsafe {
        with_status(doc, |d| {
            let mesh = mesh_of(mesh)?;
            add(d, |draw| {
                draw.mesh(mesh);
            })
        })
    }
}

/// Starts recording a model: the shapes the `ruin_view3d_` functions add go to it, in the starting style, until
/// `ruin_model3d_end`, and what was being recorded goes on after that where it was. Its text is set in the font of
/// element `node`, which needn't be a 3D view. Models may hold others.
///
/// # Safety
/// `doc` is null or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_model3d_begin(doc: *mut RuinDocument, node: RuinNode) -> RuinStatus {
    // SAFETY: the caller promises a live/null document.
    unsafe { with_status(doc, |d| begin_model(d, node)) }
}

/// Ends the model `ruin_model3d_begin` started, and returns it: free it with `ruin_model3d_free`. Null on a failure,
/// with `RUIN_ERROR_STATE` when none is being recorded.
///
/// # Safety
/// `doc` is null or live.
#[unsafe(no_mangle)]
#[cfg_attr(abi, returns(owned))]
pub unsafe extern "C" fn ruin_model3d_end(doc: *mut RuinDocument) -> *mut RuinModel3d {
    // SAFETY: the caller promises a live/null document.
    unsafe { with(doc, std::ptr::null_mut(), |d| Ok(RuinModel3d::boxed(end_model(d)?))) }
}

/// Frees a model. Null does nothing. What draws it goes on drawing it, and its memory goes when nothing does.
///
/// # Safety
/// `model` is null or a model from this library that isn't used again.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_model3d_free(model: *mut RuinModel3d) {
    // SAFETY: the caller promises `model` is null or a model made by `Box::into_raw` and not used again.
    unsafe { free(model) }
}

/// Writes what's in `model` to `out`.
///
/// # Safety
/// `model` is null or live; `out` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_model3d_info(model: *const RuinModel3d, out: *mut RuinModelInfo3d) -> RuinStatus {
    status(|| {
        // SAFETY: the caller promises a live/null model.
        let m = unsafe { model_of(model) }?;
        let [min, max] = m.bounds().map(from_vec3);
        let info = RuinModelInfo3d {
            min,
            max,
            bytes: m.bytes() as u64,
        };
        // SAFETY: the caller promises a null/writable output.
        unsafe { put(out, info) };
        Ok(())
    })
}

/// Adds `model` to what's being recorded, in the colors it was recorded in, placed by `transform` (scaled, turned, then
/// moved) and faded to `opacity`, from 0 to 1. The light stays where it is as the model turns. With the style's pick id
/// it's picked whole; with 0, its shapes are picked by the ids they were recorded with. A scale that mirrors leaves it
/// unmirrored, and one of 0 on an axis flattens it. A transform or an opacity that isn't finite returns
/// `RUIN_ERROR_RANGE`.
///
/// # Safety
/// `doc` is null or live; `model` is null or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_view3d_model(
    doc: *mut RuinDocument,
    model: *const RuinModel3d,
    transform: RuinTransform3d,
    opacity: f32,
) -> RuinStatus {
    // SAFETY: the caller promises a live/null document and model.
    unsafe {
        with_status(doc, |d| {
            let model = model_of(model)?;
            let (at, opacity) = place(&transform, opacity)?;
            add(d, |draw| {
                draw.model(model).placed(at).fade(opacity);
            })
        })
    }
}

/// Where `t` and `opacity` draw a model.
pub(crate) fn place(t: &RuinTransform3d, opacity: f32) -> Result<(ruin::view3d::scene::Transform, f32), Fail> {
    if !opacity.is_finite() {
        return Err(Fail::range("an opacity that isn't finite"));
    }
    Ok((transform(t)?, opacity))
}

/// Adds a node that draws `mesh` to 3D view `view`'s scene, as `ruin_scene_add` adds a shape: its material's `fill`
/// tints it, and the scene's light lights it.
///
/// # Safety
/// `doc` is null or live; `mesh` is null or live; `out_node` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_scene_add_mesh(
    doc: *mut RuinDocument,
    view: RuinNode,
    parent: u64,
    mesh: *const RuinMesh3d,
    out_node: *mut u64,
) -> RuinStatus {
    // SAFETY: the caller promises a live/null document and mesh, and a null/writable output.
    unsafe {
        with_status(doc, |d| {
            let s = Shape::mesh(mesh_of(mesh)?);
            put(out_node, scenes3d::add(d, view, parent, s)?);
            Ok(())
        })
    }
}

/// Adds a node that draws `model` to 3D view `view`'s scene, as `ruin_scene_add` adds a shape. It's in its own colors
/// and light, `opacity` fades it, and it's picked whole, as its node.
///
/// # Safety
/// `doc` is null or live; `model` is null or live; `out_node` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_scene_add_model(
    doc: *mut RuinDocument,
    view: RuinNode,
    parent: u64,
    model: *const RuinModel3d,
    out_node: *mut u64,
) -> RuinStatus {
    // SAFETY: the caller promises a live/null document and model, and a null/writable output.
    unsafe {
        with_status(doc, |d| {
            let s = Shape::model(model_of(model)?);
            put(out_node, scenes3d::add(d, view, parent, s)?);
            Ok(())
        })
    }
}

/// Makes node `node` of 3D view `view`'s scene draw `mesh`, as `ruin_scene_set_shape` gives it a shape: terrain made again.
///
/// # Safety
/// `doc` is null or live; `mesh` is null or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_scene_set_mesh(
    doc: *mut RuinDocument,
    view: RuinNode,
    node: u64,
    mesh: *const RuinMesh3d,
) -> RuinChange {
    // SAFETY: the caller promises a live/null document and mesh.
    unsafe { with_change(doc, |d| scenes3d::set(d, view, node, Shape::mesh(mesh_of(mesh)?))) }
}

/// Makes node `node` of 3D view `view`'s scene draw `model`, as `ruin_scene_set_shape` gives it a shape: another level of detail, or voxels that were dug.
///
/// # Safety
/// `doc` is null or live; `model` is null or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_scene_set_model(
    doc: *mut RuinDocument,
    view: RuinNode,
    node: u64,
    model: *const RuinModel3d,
) -> RuinChange {
    // SAFETY: the caller promises a live/null document and model.
    unsafe { with_change(doc, |d| scenes3d::set(d, view, node, Shape::model(model_of(model)?))) }
}
