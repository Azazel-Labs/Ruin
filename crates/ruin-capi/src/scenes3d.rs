//! Scenes in 3D views: what a view shows kept as a tree of nodes from frame to frame, rather than recorded again
//! each frame between `ruin_view3d_begin` and `ruin_view3d_end`. Each node is a group or a shape
//! (`RuinShape3d`), placed by its transform in its parent's space, with a name, classes and properties written
//! as CSS writes them (`ruin_scene_set_property(doc, view, node, RUIN_SCENE_OWN, "stroke-width", RUIN_NUL,
//! "2px", RUIN_NUL)`). A `var(--name)` reads the view element's custom property. The scene is drawn into the view
//! at each update it changed; what `ruin_view3d_begin` records in a view with a scene is drawn over it.
//!
//! The view's pointer events go to the node under the pointer, as `RUIN_EVENT_SCENE` events in the event log:
//! a press, a drag, a release, a click (a press let go without a drag), a context menu and the wheel. A node has
//! values of its own while a pointer is on it or presses it (`RUIN_SCENE_HOVER`, `RUIN_SCENE_ACTIVE`).
//!
//! Nodes are numbers, never 0, that never name another node after theirs is removed; 0 as a parent is the top of
//! the scene. A node that isn't in the view's scene returns `RUIN_ERROR_RANGE`.
//!
//! Meshes and models (`ruin_scene_add_mesh`, `ruin_scene_add_model`) are nodes as shapes are.

#![cfg_attr(abi, values(RuinShape3dKind = RUIN_SHAPE3D_*))]
#![cfg_attr(abi, values(RuinSceneLayer = RUIN_SCENE_OWN RUIN_SCENE_OVERRIDES RUIN_SCENE_HOVER RUIN_SCENE_ACTIVE))]
#![cfg_attr(abi, flags(RuinSceneStates = RUIN_SCENE_HOVERED RUIN_SCENE_PRESSED))]

use crate::document::{RuinDocument, RuinNode};
use crate::ffi::{Fail, RuinStatus, put, utf8, with_status};
use crate::immediate_widgets::slice;
use crate::views3d::{
    RUIN_ORIENT3D_FACING, RUIN_ORIENT3D_GROUND, RUIN_ORIENT3D_NORMAL, RuinLength3d, RuinVec3, length, vec3,
};
use ruin::NodeId;
use ruin::view3d::scene::{NodeState, Scene, SceneNode, Shape, Transform};
use std::ffi::c_char;

/// A group: nothing of its own, a place and a look for what it holds.
pub const RUIN_SHAPE3D_GROUP: u32 = 0;
/// For `ruin_scene_set_property`: the node's own values.
pub const RUIN_SCENE_OWN: u32 = 0;
/// For `ruin_scene_set_property`: the node's overrides, over all its other values.
pub const RUIN_SCENE_OVERRIDES: u32 = 1;
/// For `ruin_scene_set_property`: the node's values while a pointer is on it or on a node in it (`:hover`).
pub const RUIN_SCENE_HOVER: u32 = 2;
/// For `ruin_scene_set_property`: the node's values while it, or a node in it, is pressed (`:active`).
pub const RUIN_SCENE_ACTIVE: u32 = 3;
/// From `ruin_scene_states`: a pointer is on the node or on a node in it.
pub const RUIN_SCENE_HOVERED: u32 = 1;
/// From `ruin_scene_states`: the node, or a node in it, is pressed.
pub const RUIN_SCENE_PRESSED: u32 = 2;
/// A line from `a` to `b`.
pub const RUIN_SHAPE3D_SEGMENT: u32 = 1;
/// A line through `points`.
pub const RUIN_SHAPE3D_POLYLINE: u32 = 2;
/// A polygon through `points`, closed and filled.
pub const RUIN_SHAPE3D_POLYGON: u32 = 3;
/// A circle round `a`, `size` its radius.
pub const RUIN_SHAPE3D_RING: u32 = 4;
/// An arc round `a`, `size` its radius, from `from_deg` `sweep_deg` round.
pub const RUIN_SHAPE3D_ARC: u32 = 5;
/// A filled circle round `a`, `size` its radius.
pub const RUIN_SHAPE3D_DISC: u32 = 6;
/// A filled slice of a circle round `a`, as an arc.
pub const RUIN_SHAPE3D_SECTOR: u32 = 7;
/// Grid lines from `a`, `cells_u` steps of `b` across and `cells_v` steps of `c`.
pub const RUIN_SHAPE3D_GRID: u32 = 8;
/// A line from `a` to `b` with a head `size` long at `b`.
pub const RUIN_SHAPE3D_ARROW: u32 = 9;
/// A ball round `a`, `size` its radius, lit by the scene's light.
pub const RUIN_SHAPE3D_SPHERE: u32 = 10;
/// A rod from `a` to `b` with round ends, `size` its radius.
pub const RUIN_SHAPE3D_CAPSULE: u32 = 11;
/// A block round `a`, `b` across, high and deep, turned to `across` and `up` when they span a plane and
/// its top narrowed by `taper`.
pub const RUIN_SHAPE3D_BLOCK: u32 = 12;
/// `text` at `a`, an em `size` long, facing the camera unless `across` and `up` span a plane.
pub const RUIN_SHAPE3D_TEXT: u32 = 13;

/// A scene node's shape (`RUIN_SHAPE3D_*`): each kind reads the fields its constant names and ignores the
/// rest. Round shapes lie as `orient` says (`RUIN_ORIENT3D_*`, with `normal`); arcs and sectors start at
/// `from_deg` degrees and sweep `sweep_deg`. `points` holds `count` points; `text` `text_len` bytes of UTF-8
/// (`RUIN_NUL` up to its NUL). Zeroed, it's a group.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RuinShape3d {
    #[cfg_attr(abi, values(RuinShape3dKind))]
    pub kind: u32,
    pub a: RuinVec3,
    pub b: RuinVec3,
    pub c: RuinVec3,
    pub size: RuinLength3d,
    pub from_deg: f32,
    pub sweep_deg: f32,
    #[cfg_attr(abi, values(RuinOrient3d))]
    pub orient: u32,
    pub normal: RuinVec3,
    pub across: RuinVec3,
    pub up: RuinVec3,
    pub taper: f32,
    pub cells_u: u16,
    pub cells_v: u16,
    pub points: *const RuinVec3,
    pub count: usize,
    pub text: *const c_char,
    pub text_len: usize,
}

impl Default for RuinShape3d {
    /// A group, every field zero.
    fn default() -> RuinShape3d {
        RuinShape3d {
            kind: RUIN_SHAPE3D_GROUP,
            a: RuinVec3::default(),
            b: RuinVec3::default(),
            c: RuinVec3::default(),
            size: RuinLength3d::default(),
            from_deg: 0.0,
            sweep_deg: 0.0,
            orient: RUIN_ORIENT3D_GROUND,
            normal: RuinVec3::default(),
            across: RuinVec3::default(),
            up: RuinVec3::default(),
            taper: 0.0,
            cells_u: 0,
            cells_v: 0,
            points: std::ptr::null(),
            count: 0,
            text: std::ptr::null(),
            text_len: 0,
        }
    }
}

/// Where a node is in its parent's space: scaled by `scale`, turned by the unit quaternion `rotate` (x, y, z,
/// then w; all zero is no turn), then moved by `translate`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RuinTransform3d {
    pub translate: RuinVec3,
    pub rotate: [f32; 4],
    pub scale: RuinVec3,
}

/// The shape `s` describes.
///
/// # Safety
/// `s.points` holds `s.count` points and `s.text` `s.text_len` bytes, as [`RuinShape3d`] says.
unsafe fn shape(s: &RuinShape3d) -> Result<Shape, Fail> {
    let (a, b) = (vec3(s.a), vec3(s.b));
    let round = |shape: Shape| match s.orient {
        RUIN_ORIENT3D_GROUND => Ok(shape),
        RUIN_ORIENT3D_NORMAL => Ok(shape.normal(vec3(s.normal))),
        RUIN_ORIENT3D_FACING => Ok(shape.facing_camera()),
        o => Err(Fail::range(format!("{o} isn't a RUIN_ORIENT3D_ value"))),
    };
    let points = || -> Result<Vec<[f32; 3]>, Fail> {
        // SAFETY: the caller promises `count` readable points.
        Ok(unsafe { slice(s.points, s.count) }?.iter().map(|p| vec3(*p)).collect())
    };
    Ok(match s.kind {
        RUIN_SHAPE3D_GROUP => Shape::group(),
        RUIN_SHAPE3D_SEGMENT => Shape::segment(a, b),
        RUIN_SHAPE3D_POLYLINE => Shape::polyline(&points()?),
        RUIN_SHAPE3D_POLYGON => Shape::polygon(&points()?),
        RUIN_SHAPE3D_RING => round(Shape::ring(a, length(s.size)?))?,
        RUIN_SHAPE3D_ARC => round(Shape::arc(a, length(s.size)?, s.from_deg, s.sweep_deg))?,
        RUIN_SHAPE3D_DISC => round(Shape::disc(a, length(s.size)?))?,
        RUIN_SHAPE3D_SECTOR => round(Shape::sector(a, length(s.size)?, s.from_deg, s.sweep_deg))?,
        RUIN_SHAPE3D_GRID => Shape::grid(a, b, vec3(s.c), [s.cells_u, s.cells_v]),
        RUIN_SHAPE3D_ARROW => Shape::arrow(a, b, length(s.size)?),
        RUIN_SHAPE3D_SPHERE => Shape::sphere(a, length(s.size)?),
        RUIN_SHAPE3D_CAPSULE => Shape::capsule(a, b, length(s.size)?),
        RUIN_SHAPE3D_BLOCK => Shape::block(a, b).along(vec3(s.across), vec3(s.up)).taper(s.taper),
        RUIN_SHAPE3D_TEXT => {
            // SAFETY: the caller promises `text_len` readable bytes.
            let text = unsafe { utf8(s.text, s.text_len, "text") }?;
            Shape::text(a, text, length(s.size)?).along(vec3(s.across), vec3(s.up))
        }
        k => return Err(Fail::range(format!("{k} isn't a RUIN_SHAPE3D_ kind"))),
    })
}

/// The transform `t` says, all zeros no turn.
pub(crate) fn transform(t: &RuinTransform3d) -> Result<Transform, Fail> {
    let rotate = match t.rotate {
        [0.0, 0.0, 0.0, 0.0] => [0.0, 0.0, 0.0, 1.0],
        q => q,
    };
    let t = Transform {
        translate: vec3(t.translate),
        rotate,
        scale: vec3(t.scale),
    };
    if t.valid() {
        Ok(t)
    } else {
        Err(Fail::range("a transform that isn't finite"))
    }
}

/// View `view`'s scene, made empty the first time it's asked for.
fn scene(d: &mut RuinDocument, view: RuinNode) -> Result<&mut Scene, Fail> {
    let v = d.node(view)?;
    d.doc
        .scene3d_mut(v)
        .ok_or_else(|| Fail::range("the view isn't an element"))
}

/// Node `n` of `scene`.
fn node(scene: &Scene, n: u64) -> Result<SceneNode, Fail> {
    SceneNode::from_bits(n)
        .filter(|n| scene.contains(*n))
        .ok_or_else(|| Fail::range(format!("{n} isn't a node of the view's scene")))
}

/// Node `n` of `scene`, or the top of it for 0.
fn parent(scene: &Scene, n: u64) -> Result<Option<SceneNode>, Fail> {
    if n == 0 { Ok(None) } else { node(scene, n).map(Some) }
}

/// Adds a node with shape `s` to `view`'s scene, in `parent`.
pub(crate) fn add(d: &mut RuinDocument, view: RuinNode, parent: u64, s: Shape) -> Result<u64, Fail> {
    let scene = scene(d, view)?;
    let n = match self::parent(scene, parent)? {
        Some(p) => scene.add_to(p, s).expect("the parent is in the scene"),
        None => scene.add(s),
    };
    Ok(n.to_bits())
}

/// Makes node `n` of `view`'s scene shape `s`.
pub(crate) fn set(d: &mut RuinDocument, view: RuinNode, n: u64, s: Shape) -> Result<(), Fail> {
    let scene = scene(d, view)?;
    let n = node(scene, n)?;
    scene.set_shape(n, s);
    Ok(())
}

/// Text from the host, or `None` for an empty string.
///
/// # Safety
/// `ptr` holds `len` bytes, or a NUL-terminated string for `RUIN_NUL`, or is null.
unsafe fn text<'a>(ptr: *const c_char, len: usize, what: &str) -> Result<Option<&'a str>, Fail> {
    // SAFETY: as the caller promises.
    Ok(Some(unsafe { utf8(ptr, len, what) }?).filter(|t| !t.is_empty()))
}

/// Makes `markup`, a scene file, the scene element `view` shows as a 3D view, in place of the one it had, and moves its
/// camera where the file's `<camera>` is, if it has one:
///
/// ```xml
/// <scene>
///   <camera eye="0 0 6" />
///   <text name="score" at="0 1 0" size="0.6" fill="white">3 : 1</text>
///   <arc name="clock" center="0 0 0" radius="1" from="90" sweep="270" normal="0 0 1" stroke="gold" />
/// </scene>
/// ```
///
/// Its nodes are found by their names (`ruin_scene_find`). What's wrong in it is in `ruin_document_diagnostics` under
/// `name`, and the rest is shown. A node that isn't an element returns `RUIN_ERROR_RANGE`.
///
/// # Safety
/// `doc` is null or live; `name` and `markup` hold as many bytes as their lengths say, or are NUL-terminated strings for
/// `RUIN_NUL`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_scene_load(
    doc: *mut RuinDocument,
    view: RuinNode,
    name: *const c_char,
    name_len: usize,
    markup: *const c_char,
    markup_len: usize,
) -> RuinStatus {
    // SAFETY: the caller promises a live/null document and readable strings.
    unsafe {
        with_status(doc, |d| {
            let (name, markup) = (utf8(name, name_len, "name")?, utf8(markup, markup_len, "markup")?);
            let loaded = NodeId::from_bits(view).is_some_and(|n| d.doc.load_scene3d(n, name, markup));
            loaded
                .then_some(())
                .ok_or_else(|| Fail::range("the view isn't an element"))
        })
    }
}

/// Adds a node with shape `shape` to 3D view `view`'s scene, in `parent` (0 for the top of the scene) after
/// what's there, and writes it to `out_node`. Kinds, orientations and units out of range, and parents not in the
/// scene, return `RUIN_ERROR_RANGE`.
///
/// # Safety
/// `doc` is null or live; `shape` points to a shape whose points and text are readable as it says; `out_node` is
/// null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_scene_add(
    doc: *mut RuinDocument,
    view: RuinNode,
    parent: u64,
    shape: *const RuinShape3d,
    out_node: *mut u64,
) -> RuinStatus {
    // SAFETY: the caller promises a live/null document, a readable shape and a null/writable output.
    unsafe {
        with_status(doc, |d| {
            let s = shape.as_ref().ok_or_else(|| Fail::null("shape"))?;
            let s = self::shape(s)?;
            put(out_node, add(d, view, parent, s)?);
            Ok(())
        })
    }
}

/// Makes node `node` of 3D view `view`'s scene shape `shape`, keeping what it holds, where it is and how it
/// looks.
///
/// # Safety
/// `doc` is null or live; `shape` points to a shape whose points and text are readable as it says.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_scene_set_shape(
    doc: *mut RuinDocument,
    view: RuinNode,
    node: u64,
    shape: *const RuinShape3d,
) -> RuinStatus {
    // SAFETY: the caller promises a live/null document and a readable shape.
    unsafe {
        with_status(doc, |d| {
            let s = shape.as_ref().ok_or_else(|| Fail::null("shape"))?;
            let s = self::shape(s)?;
            set(d, view, node, s)
        })
    }
}

/// Removes node `node`, and everything in it, from 3D view `view`'s scene.
///
/// # Safety
/// `doc` is null or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_scene_remove(doc: *mut RuinDocument, view: RuinNode, node: u64) -> RuinStatus {
    // SAFETY: the caller promises a live/null document.
    unsafe {
        with_status(doc, |d| {
            let scene = scene(d, view)?;
            let n = self::node(scene, node)?;
            scene.remove(n);
            Ok(())
        })
    }
}

/// Moves node `node` of 3D view `view`'s scene into `parent` (0 for the top), after what's there, so it's drawn
/// over it. A parent that is the node or in it returns `RUIN_ERROR_RANGE`.
///
/// # Safety
/// `doc` is null or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_scene_move(doc: *mut RuinDocument, view: RuinNode, node: u64, parent: u64) -> RuinStatus {
    // SAFETY: the caller promises a live/null document.
    unsafe {
        with_status(doc, |d| {
            let scene = scene(d, view)?;
            let (n, p) = (self::node(scene, node)?, self::parent(scene, parent)?);
            if !scene.move_to(n, p) {
                return Err(Fail::range("a node can't go inside itself"));
            }
            Ok(())
        })
    }
}

/// Places node `node` of 3D view `view`'s scene in its parent's space. A transform with a value that isn't finite,
/// or a zero quaternion other than all zeros, returns `RUIN_ERROR_RANGE`.
///
/// # Safety
/// `doc` is null or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_scene_set_transform(
    doc: *mut RuinDocument,
    view: RuinNode,
    node: u64,
    transform: RuinTransform3d,
) -> RuinStatus {
    // SAFETY: the caller promises a live/null document.
    unsafe {
        with_status(doc, |d| {
            let t = self::transform(&transform)?;
            let scene = scene(d, view)?;
            let n = self::node(scene, node)?;
            scene.set_transform(n, t);
            Ok(())
        })
    }
}

/// Sets property `name` of node `node` of 3D view `view`'s scene to `value`, both as CSS writes them: `fill`,
/// `stroke`, `stroke-width`, `stroke-dasharray`, `stroke-linecap`, `stroke-linejoin`, `hidden-line-opacity`,
/// `opacity`, `visibility` and `pointer-events` (`unset` clears one, and `all: unset` all). `layer` says which
/// of the node's values: its own ([`RUIN_SCENE_OWN`]), its overrides, over all its other values, as a
/// selection's are ([`RUIN_SCENE_OVERRIDES`]), or those it has while a pointer is on it or on a node in it
/// ([`RUIN_SCENE_HOVER`]) or presses it ([`RUIN_SCENE_ACTIVE`]). An unknown property or layer, or a value the
/// property doesn't take, returns `RUIN_ERROR_RANGE`, with the reason in the last error.
///
/// # Safety
/// `doc` is null or live; `name` and `value` hold `name_len` and `value_len` bytes (or are NUL-terminated for
/// `RUIN_NUL`).
#[unsafe(no_mangle)]
#[cfg_attr(abi, values(layer = RuinSceneLayer))]
pub unsafe extern "C" fn ruin_scene_set_property(
    doc: *mut RuinDocument,
    view: RuinNode,
    node: u64,
    layer: u32,
    name: *const c_char,
    name_len: usize,
    value: *const c_char,
    value_len: usize,
) -> RuinStatus {
    // SAFETY: the caller promises a live/null document and readable strings.
    unsafe {
        with_status(doc, |d| {
            let (name, value) = (utf8(name, name_len, "name")?, utf8(value, value_len, "value")?);
            let scene = scene(d, view)?;
            let n = self::node(scene, node)?;
            let set = match layer {
                RUIN_SCENE_OWN => scene.set_property(n, name, value),
                RUIN_SCENE_OVERRIDES => scene.set_override_property(n, name, value),
                RUIN_SCENE_HOVER => scene.set_state_property(n, NodeState::Hover, name, value),
                RUIN_SCENE_ACTIVE => scene.set_state_property(n, NodeState::Active, name, value),
                _ => return Err(Fail::range(format!("{layer} isn't a layer of a scene node's values"))),
            };
            set.map_err(|e| Fail::range(e.to_string()))
        })
    }
}

/// Sets property `name` of material `material` of 3D view `view`'s scene to `value`, as
/// `ruin_scene_set_property` takes them, making the material if it's new: every node using it changes with it.
///
/// # Safety
/// `doc` is null or live; the strings hold their lengths' bytes (or are NUL-terminated for `RUIN_NUL`).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_scene_set_material(
    doc: *mut RuinDocument,
    view: RuinNode,
    material: *const c_char,
    material_len: usize,
    name: *const c_char,
    name_len: usize,
    value: *const c_char,
    value_len: usize,
) -> RuinStatus {
    // SAFETY: the caller promises a live/null document and readable strings.
    unsafe {
        with_status(doc, |d| {
            let material =
                text(material, material_len, "material")?.ok_or_else(|| Fail::range("an empty material name"))?;
            let (name, value) = (utf8(name, name_len, "name")?, utf8(value, value_len, "value")?);
            scene(d, view)?
                .set_material_property(material, name, value)
                .map_err(|e| Fail::range(e.to_string()))
        })
    }
}

/// Makes node `node` of 3D view `view`'s scene use material `material` (an empty string for none).
///
/// # Safety
/// `doc` is null or live; `material` holds `len` bytes (or is NUL-terminated for `RUIN_NUL`, or null).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_scene_use_material(
    doc: *mut RuinDocument,
    view: RuinNode,
    node: u64,
    material: *const c_char,
    len: usize,
) -> RuinStatus {
    // SAFETY: the caller promises a live/null document and a readable string.
    unsafe {
        with_status(doc, |d| {
            let material = text(material, len, "material")?;
            let scene = scene(d, view)?;
            let n = self::node(scene, node)?;
            scene.use_material(n, material);
            Ok(())
        })
    }
}

/// Names node `node` of 3D view `view`'s scene `name` (an empty string takes its name away).
///
/// # Safety
/// `doc` is null or live; `name` holds `len` bytes (or is NUL-terminated for `RUIN_NUL`, or null).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_scene_set_name(
    doc: *mut RuinDocument,
    view: RuinNode,
    node: u64,
    name: *const c_char,
    len: usize,
) -> RuinStatus {
    // SAFETY: the caller promises a live/null document and a readable string.
    unsafe {
        with_status(doc, |d| {
            let name = text(name, len, "name")?;
            let scene = scene(d, view)?;
            let n = self::node(scene, node)?;
            scene.set_name(n, name);
            Ok(())
        })
    }
}

/// Writes the first node of 3D view `view`'s scene named `name`, in the order they're drawn, to `out_node`: 0
/// when none is.
///
/// # Safety
/// `doc` is null or live; `name` holds `len` bytes (or is NUL-terminated for `RUIN_NUL`); `out_node` is null or
/// writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_scene_find(
    doc: *mut RuinDocument,
    view: RuinNode,
    name: *const c_char,
    len: usize,
    out_node: *mut u64,
) -> RuinStatus {
    // SAFETY: the caller promises a live/null document, a readable string and a null/writable output.
    unsafe {
        with_status(doc, |d| {
            let name = utf8(name, len, "name")?;
            let v = d.node(view)?;
            let found = d.doc.scene3d(v).and_then(|s| s.find(name));
            put(out_node, found.map_or(0, SceneNode::to_bits));
            Ok(())
        })
    }
}

/// Gives node `node` of 3D view `view`'s scene class `name`, or takes it away.
///
/// # Safety
/// `doc` is null or live; `name` holds `len` bytes (or is NUL-terminated for `RUIN_NUL`).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_scene_set_class(
    doc: *mut RuinDocument,
    view: RuinNode,
    node: u64,
    name: *const c_char,
    len: usize,
    on: bool,
) -> RuinStatus {
    // SAFETY: the caller promises a live/null document and a readable string.
    unsafe {
        with_status(doc, |d| {
            let class = text(name, len, "class")?.ok_or_else(|| Fail::range("an empty class"))?;
            let scene = scene(d, view)?;
            let n = self::node(scene, node)?;
            scene.set_class(n, class, on);
            Ok(())
        })
    }
}

/// Lights 3D view `view`'s scene's spheres, capsules and blocks from direction `toward`. A zero direction leaves
/// the light as it was.
///
/// # Safety
/// `doc` is null or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_scene_set_light(doc: *mut RuinDocument, view: RuinNode, toward: RuinVec3) -> RuinStatus {
    // SAFETY: the caller promises a live/null document.
    unsafe {
        with_status(doc, |d| {
            scene(d, view)?.set_light(vec3(toward));
            Ok(())
        })
    }
}

/// Writes the node of 3D view `view`'s scene under page point (`x`, `y`) to `out_node`, as `ruin_view3d_pick`
/// finds a shape: 0 when there's none, or what's there is a shape the host drew over the scene.
///
/// # Safety
/// `doc` is null or live; `out_node` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_scene_pick(
    doc: *mut RuinDocument,
    view: RuinNode,
    x: f32,
    y: f32,
    out_node: *mut u64,
) -> RuinStatus {
    // SAFETY: the caller promises a live/null document and a null/writable output.
    unsafe {
        with_status(doc, |d| {
            let v = d.node(view)?;
            let (x, y) = d.css(x, y);
            put(out_node, d.doc.pick_scene3d(v, x, y).map_or(0, SceneNode::to_bits));
            Ok(())
        })
    }
}

/// Writes the states node `node` of 3D view `view`'s scene is in to `out_states`: [`RUIN_SCENE_HOVERED`] while a
/// pointer is on it or on a node in it, and [`RUIN_SCENE_PRESSED`] while it, or a node in it, is pressed, as
/// they were at the last update.
///
/// # Safety
/// `doc` is null or live; `out_states` is null or writable.
#[unsafe(no_mangle)]
#[cfg_attr(abi, values(out_states = RuinSceneStates))]
pub unsafe extern "C" fn ruin_scene_states(
    doc: *mut RuinDocument,
    view: RuinNode,
    node: u64,
    out_states: *mut u32,
) -> RuinStatus {
    // SAFETY: the caller promises a live/null document and a null/writable output.
    unsafe {
        with_status(doc, |d| {
            let v = d.node(view)?;
            let scene = d.doc.scene3d(v).ok_or_else(|| Fail::range("the view has no scene"))?;
            let n = self::node(scene, node)?;
            let mut states = 0;
            if scene.is(n, NodeState::Hover) {
                states |= RUIN_SCENE_HOVERED;
            }
            if scene.is(n, NodeState::Active) {
                states |= RUIN_SCENE_PRESSED;
            }
            put(out_states, states);
            Ok(())
        })
    }
}

/// Pins element `label` to `point`, in node `node`'s own space, of 3D view `view`'s scene, as `ruin_view3d_pin`
/// pins one to a point of the view: it follows the node as the node and its groups move.
///
/// # Safety
/// `doc` is null or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_scene_pin(
    doc: *mut RuinDocument,
    label: RuinNode,
    view: RuinNode,
    node: u64,
    point: RuinVec3,
    anchor_x: f32,
    anchor_y: f32,
) -> RuinStatus {
    // SAFETY: the caller promises a live/null document.
    unsafe {
        with_status(doc, |d| {
            let l = d.node(label)?;
            let n = self::node(scene(d, view)?, node)?;
            let v: NodeId = d.node(view)?;
            d.doc.pin3d_to(l, v, n, vec3(point), (anchor_x, anchor_y));
            Ok(())
        })
    }
}

/// Takes the scene away from 3D view `view`: it draws only what's recorded between `ruin_view3d_begin` and
/// `ruin_view3d_end` again.
///
/// # Safety
/// `doc` is null or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_scene_clear(doc: *mut RuinDocument, view: RuinNode) -> RuinStatus {
    // SAFETY: the caller promises a live/null document.
    unsafe {
        with_status(doc, |d| {
            let v = d.node(view)?;
            d.doc.remove_scene3d(v);
            Ok(())
        })
    }
}
