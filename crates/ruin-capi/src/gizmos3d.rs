//! Gizmos: handles that a pointer hovers and drags in a 3D view, for a level editor's move, rotate and scale, a light's
//! radius, a trigger's sides, a spline's points. They're drawn each frame: the host keeps its own values, and the call
//! that draws a handle also changes the value while it's dragged, and says how the drag stands.
//!
//! ```c
//! RuinGizmos *gizmos = ruin_gizmos_new();           // one for each viewport, kept
//! RuinTransformGizmo tool = {0};                    // all zeros is a move gizmo as Ruin draws it
//! // Each frame:
//! RuinGizmoInput input;
//! ruin_document_gizmo_input(doc, view, 1, &input);  // or one the host fills in, from an input of its own
//! ruin_gizmos_begin(gizmos, doc, view, &input);     // instead of ruin_view3d_begin
//! ruin_view3d_segment(doc, a, b);                   // the host's own shapes go among them
//! RuinEdit edit = ruin_gizmos_transforms(gizmos, 1, &crate, 1, &tool);
//! if (edit.phase == RUIN_EDIT_ENDED) { /* one undo step: from ruin_gizmos_before to what crate is now */ }
//! ruin_gizmos_end(gizmos);                          // instead of ruin_view3d_end
//! ```
//!
//! What's hovered is told from the handles drawn the frame before, so draw them each frame, whatever the pointer does: a
//! handle that isn't drawn in a frame loses its drag, its value left as it is. Points and transforms are Ruin's, right-handed
//! with y up: an engine with other axes turns its own into them, and back when one changed.

#![cfg_attr(abi, values(RuinEditPhase = RUIN_EDIT_*, RuinGizmoTool = RUIN_GIZMO_TOOL_*))]
#![cfg_attr(abi, values(RuinGizmoSpace = RUIN_GIZMO_SPACE_*, RuinGizmoPivot = RUIN_GIZMO_PIVOT_*))]
#![cfg_attr(abi, values(RuinHandleShape = RUIN_HANDLE_*, RuinStepsWhen = RUIN_STEPS_*))]
#![cfg_attr(abi, element(no = "the gizmos of a 3D view have a type of their own"))]
#![cfg_attr(abi, flags(RuinLocked = RUIN_LOCKED_*))]

use std::sync::{Arc, Weak};

use ruin::view3d::Color;
use ruin::view3d::gizmo::{
    Edit, GizmoColors, GizmoFrame, GizmoInput, Gizmos, HandleShape, HandleStyle, Locked, Marquee, OpenFrame, Phase,
    Pivot, Space, Step, Steps, StepsWhen, Tool, TransformGizmo,
};
use ruin::view3d::scene::Transform;
use ruin::{NodeId, view3d::Vec3};

use crate::document::{RuinDocument, RuinNode};
use crate::domain::user_of;
use crate::effect_shapes::color;
use crate::ffi::{
    Fail, Handle, RUIN_CHANGE_FAILED, RUIN_CHANGED, RUIN_ERROR_STATE, RUIN_UNCHANGED, RuinChange, RuinStatus, free,
    guard, handle, put, slice, with, with_change, with_status,
};
use crate::scenes3d::{RuinTransform3d, transform};
use crate::views3d::{self, RuinCamera, RuinVec3, from_vec3, vec3};

/// The pointer isn't on it. Also what a call that failed answers, with `RUIN_CHANGE_FAILED`.
pub const RUIN_EDIT_IDLE: u32 = 0;
/// The pointer is over it: a press would take it.
pub const RUIN_EDIT_HOVERED: u32 = 1;
/// It was pressed this frame.
pub const RUIN_EDIT_BEGAN: u32 = 2;
/// It's being dragged.
pub const RUIN_EDIT_DRAGGING: u32 = 3;
/// It was let go this frame, its value as the drag left it: the time to keep an undo step.
pub const RUIN_EDIT_ENDED: u32 = 4;
/// The drag was called off this frame (`ruin_gizmos_cancel`), its value put back.
pub const RUIN_EDIT_CANCELLED: u32 = 5;

/// Arrows along the axes, squares on the planes between them, and a dot that moves across the screen.
pub const RUIN_GIZMO_TOOL_MOVE: u32 = 0;
/// A ring round each axis, one round the direction looked in, and the ball between them, which turns freely.
pub const RUIN_GIZMO_TOOL_ROTATE: u32 = 1;
/// A box on each axis, squares that scale two, and a box in the middle that scales all three.
pub const RUIN_GIZMO_TOOL_SCALE: u32 = 2;
/// Moving, turning and scaling at once.
pub const RUIN_GIZMO_TOOL_ALL: u32 = 3;

/// A gizmo's axes are the scene's.
pub const RUIN_GIZMO_SPACE_WORLD: u32 = 0;
/// A gizmo's axes are those of what it moves; of several, the last one's.
pub const RUIN_GIZMO_SPACE_LOCAL: u32 = 1;
/// A gizmo's axes are turned by `turned`: a parent's, or a surface's.
pub const RUIN_GIZMO_SPACE_TURNED: u32 = 2;

/// Several things turn and scale about the middle of their places.
pub const RUIN_GIZMO_PIVOT_MIDDLE: u32 = 0;
/// Several things turn and scale about the last of them: the one picked last, as editors have it.
pub const RUIN_GIZMO_PIVOT_LAST: u32 = 1;
/// Several things each turn and scale about their own place. The gizmo is drawn in the middle.
pub const RUIN_GIZMO_PIVOT_OWN: u32 = 2;

/// Drags go in steps while the key for it is held.
pub const RUIN_STEPS_HELD: u32 = 0;
/// Drags go in steps unless the key for it is held.
pub const RUIN_STEPS_NOT_HELD: u32 = 1;

/// A handle is a disc that faces the camera.
pub const RUIN_HANDLE_DOT: u32 = 0;
/// A handle is a cube.
pub const RUIN_HANDLE_CUBE: u32 = 1;
/// A handle is a cone, pointing the way it's dragged, or out of the plane it's dragged on.
pub const RUIN_HANDLE_CONE: u32 = 2;

/// Nothing gets longer or moves toward +x.
pub const RUIN_LOCKED_X_HIGH: u32 = 1;
/// Nothing does toward -x.
pub const RUIN_LOCKED_X_LOW: u32 = 2;
/// Nothing does toward +y.
pub const RUIN_LOCKED_Y_HIGH: u32 = 4;
/// Nothing does toward -y: a box's floor stays where it is.
pub const RUIN_LOCKED_Y_LOW: u32 = 8;
/// Nothing does toward +z.
pub const RUIN_LOCKED_Z_HIGH: u32 = 16;
/// Nothing does toward -z.
pub const RUIN_LOCKED_Z_LOW: u32 = 32;
/// Nothing changes along x.
pub const RUIN_LOCKED_X: u32 = 3;
/// Nothing changes along y.
pub const RUIN_LOCKED_Y: u32 = 12;
/// Nothing changes along z.
pub const RUIN_LOCKED_Z: u32 = 48;
/// Nothing changes: it's drawn without handles.
pub const RUIN_LOCKED_ALL: u32 = 63;

/// The gizmos of one viewport, kept from frame to frame: which handle the pointer is over, and the drag under way. Make it
/// with `ruin_gizmos_new`, and free it with `ruin_gizmos_free`.
pub struct RuinGizmos {
    pub(crate) kit: Gizmos,
    frame: Option<Frame>,
    /// `kit`'s, as C has them.
    before: Vec<RuinTransform3d>,
    /// The corners of `kit`'s outline, as C has them.
    pub(crate) corners: Vec<RuinVec3>,
    /// What a call is given, kept so that a frame of many gizmos allocates once.
    items: Vec<Transform>,
    /// This frame's.
    marquee: Option<Marquee>,
    /// Whether the drag is to be called off once the frame under way is over.
    cancel: bool,
    poisoned: bool,
}

/// A frame between `ruin_gizmos_begin` and `ruin_gizmos_end`.
struct Frame {
    doc: *mut RuinDocument,
    /// Gone once `doc` is freed.
    alive: Weak<()>,
    node: NodeId,
    open: OpenFrame,
}

impl Handle for RuinGizmos {
    const NAME: &'static str = "set of gizmos";

    fn poisoned(&mut self) -> &mut bool {
        &mut self.poisoned
    }
}

/// What a handle did to its value this frame: how it stands (`RUIN_EDIT_*`), and whether this frame changed the value
/// (`RUIN_CHANGED`), left it (`RUIN_UNCHANGED`), or was given something it can't draw (`RUIN_CHANGE_FAILED`, with the reason
/// in `ruin_last_error`).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RuinEdit {
    #[cfg_attr(abi, values(RuinEditPhase))]
    pub phase: u32,
    pub change: RuinChange,
}

pub(crate) const FAILED: RuinEdit = RuinEdit {
    phase: RUIN_EDIT_IDLE,
    change: RUIN_CHANGE_FAILED,
};

impl RuinEdit {
    pub(crate) fn of(phase: Phase, changed: bool) -> RuinEdit {
        RuinEdit {
            phase: match phase {
                Phase::Idle => RUIN_EDIT_IDLE,
                Phase::Hovered => RUIN_EDIT_HOVERED,
                Phase::Began => RUIN_EDIT_BEGAN,
                Phase::Dragging => RUIN_EDIT_DRAGGING,
                Phase::Ended => RUIN_EDIT_ENDED,
                Phase::Cancelled => RUIN_EDIT_CANCELLED,
            },
            change: if changed { RUIN_CHANGED } else { RUIN_UNCHANGED },
        }
    }
}

/// What the pointer over a view does this frame. `ruin_document_gizmo_input` fills one in from a page's own input; a host
/// whose viewport isn't a page's fills it in itself. `camera` is the one the view is drawn through, and `width` and `height`
/// its content box in CSS pixels. `over` is whether the pointer is over the view with nothing else covering it there, at `x`
/// and `y` in it; a press that began in the view keeps it true past the view's edge. `down` is its button, or a finger.
/// `reach` is how many pixels off a handle still takes it, 0 for 5. `step_key` is the key that turns steps on or off (Ctrl),
/// `fine` the one that drags a tenth as far (Shift), and `from_middle` the one that moves the side across from a dragged one as
/// far the other way (Alt).
///
/// The pointer can move on before a frame reads this, or the button go down and up again. So `pressed` is whether the button
/// went down in the view since it was last drawn, and `pressed_x` and `pressed_y` are where: a handle is taken there.
/// `released` is whether it came up since then, and `released_x` and `released_y` are where: a drag ends there. Left false,
/// both are at `x` and `y`, in the first frame that `down` is another.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RuinGizmoInput {
    pub camera: RuinCamera,
    pub width: f32,
    pub height: f32,
    pub x: f32,
    pub y: f32,
    pub reach: f32,
    pub pressed_x: f32,
    pub pressed_y: f32,
    pub released_x: f32,
    pub released_y: f32,
    pub over: bool,
    pub down: bool,
    pub pressed: bool,
    pub released: bool,
    pub step_key: bool,
    pub fine: bool,
    pub from_middle: bool,
}

/// The colors gizmos are drawn in, straight-alpha RGBA8 with red in the low byte, each 0 for Ruin's own: `x`, `y` and `z` of
/// the axes and what turns round them, `plain` of handles of no axis, and `hot` of one the pointer is over or drags.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RuinGizmoColors {
    pub x: u32,
    pub y: u32,
    pub z: u32,
    pub plain: u32,
    pub hot: u32,
}

/// How a transform gizmo looks and drags. All zeros is a move gizmo along the scene's axes, as Ruin draws it, and each number
/// left at 0 is Ruin's own.
///
/// `turned` is a unit quaternion (x, y, z then w), read for `RUIN_GIZMO_SPACE_TURNED`. Steps are `move_step` in scene units
/// (0 for 0.5), `turn_step` in degrees (0 for 15) and `scale_step` in shares of the size it was (0 for 0.1), each under 0
/// for none; with `grid` moves go to multiples of the step rather than by steps from where it was. `size` is how long its
/// arms are in pixels, at any distance (0 for 90), and `readout` how high the amount dragged is written beside it (0 for 13
/// pixels, under 0 for not at all). `locked` is the gizmo's axes that nothing may change along, `RUIN_LOCKED_X`, `_Y` and `_Z`
/// or'ed together: their handles aren't drawn, nor those that would change them among others.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RuinTransformGizmo {
    #[cfg_attr(abi, values(RuinGizmoTool))]
    pub tool: u32,
    #[cfg_attr(abi, values(RuinGizmoSpace))]
    pub space: u32,
    pub turned: [f32; 4],
    #[cfg_attr(abi, values(RuinGizmoPivot))]
    pub pivot: u32,
    #[cfg_attr(abi, values(RuinStepsWhen))]
    pub steps_when: u32,
    pub move_step: f32,
    pub turn_step: f32,
    pub scale_step: f32,
    pub size: f32,
    pub readout: f32,
    pub colors: RuinGizmoColors,
    #[cfg_attr(abi, values(RuinLocked))]
    pub locked: u32,
    pub grid: bool,
}

/// How a handle of the host's own looks and steps. All zeros is a dot as Ruin draws it, with no steps, that writes the
/// amount dragged beside it.
///
/// `size` is how wide it is in pixels, however far off (0 for 10). `color` and `hot`, the color while it's hovered or
/// dragged, are straight-alpha RGBA8 with red in the low byte, 0 for Ruin's own. What moves goes by `step` scene units, and what
/// turns, as a ring does, by `turn_step` degrees, each 0 for no steps; with `grid` they go to multiples of the step.
/// `readout` is how high the amount dragged is written beside it (0 for 13 pixels, under 0 for not at all). `locked` is what
/// stays as it is, `RUIN_LOCKED_` values or'ed together, along the axes of what the handles are on (a box's own, once it's
/// turned): a side's handle isn't drawn, and a point keeps where it is along an axis whose two sides are locked.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RuinHandleStyle {
    #[cfg_attr(abi, values(RuinHandleShape))]
    pub shape: u32,
    #[cfg_attr(abi, values(RuinStepsWhen))]
    pub steps_when: u32,
    pub size: f32,
    pub step: f32,
    pub turn_step: f32,
    pub readout: f32,
    pub color: u32,
    pub hot: u32,
    #[cfg_attr(abi, values(RuinLocked))]
    pub locked: u32,
    pub grid: bool,
}

/// A rectangle dragged over the view (`ruin_gizmos_marquee`): from where it was pressed to where the pointer is, in pixels
/// from the view's top left. `click` is whether the pointer hasn't left where it was pressed: let go there, it's a click.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RuinMarquee {
    pub from_x: f32,
    pub from_y: f32,
    pub to_x: f32,
    pub to_y: f32,
    pub click: bool,
}

/// `value`, or `own` for 0.
fn or(value: f32, own: f32, what: &str) -> Result<f32, Fail> {
    match value {
        v if !v.is_finite() => Err(Fail::range(format!("{what} of {v}"))),
        0.0 => Ok(own),
        v => Ok(v),
    }
}

/// [`or`], where under 0 is none.
fn or_none(value: f32, own: f32, what: &str) -> Result<f32, Fail> {
    or(value, own, what).map(|v| v.max(0.0))
}

pub(crate) fn or_color(value: u32, own: Color) -> Color {
    if value == 0 { own } else { color(value) }
}

fn step(by: f32, grid: bool) -> Step {
    if grid { Step::Grid(by) } else { Step::By(by) }
}

fn steps_when(when: u32) -> Result<StepsWhen, Fail> {
    match when {
        RUIN_STEPS_HELD => Ok(StepsWhen::Held),
        RUIN_STEPS_NOT_HELD => Ok(StepsWhen::NotHeld),
        w => Err(Fail::range(format!("{w} isn't a RUIN_STEPS_ value"))),
    }
}

fn locked_of(bits: u32) -> Result<Locked, Fail> {
    match u8::try_from(bits) {
        Ok(b) if bits & !RUIN_LOCKED_ALL == 0 => Ok(Locked::from_bits(b)),
        _ => Err(Fail::range(format!("{bits} isn't made of RUIN_LOCKED_ values"))),
    }
}

/// The gizmo `g` describes, or for null the one all zeros do.
///
/// # Safety
/// `g` is null or readable.
unsafe fn gizmo_of(g: *const RuinTransformGizmo) -> Result<TransformGizmo, Fail> {
    let own = TransformGizmo::default();
    // SAFETY: the caller promises null or a readable gizmo.
    let Some(g) = (unsafe { g.as_ref() }) else {
        return Ok(own);
    };
    let size = or(g.size, own.size, "a gizmo's size")?;
    if size < 0.0 {
        return Err(Fail::range(format!("a gizmo's size of {size}")));
    }
    Ok(TransformGizmo {
        tool: match g.tool {
            RUIN_GIZMO_TOOL_MOVE => Tool::Move,
            RUIN_GIZMO_TOOL_ROTATE => Tool::Rotate,
            RUIN_GIZMO_TOOL_SCALE => Tool::Scale,
            RUIN_GIZMO_TOOL_ALL => Tool::All,
            t => return Err(Fail::range(format!("{t} isn't a RUIN_GIZMO_TOOL_ value"))),
        },
        space: match g.space {
            RUIN_GIZMO_SPACE_WORLD => Space::World,
            RUIN_GIZMO_SPACE_LOCAL => Space::Local,
            RUIN_GIZMO_SPACE_TURNED => Space::Turned(match g.turned {
                [0.0, 0.0, 0.0, 0.0] => [0.0, 0.0, 0.0, 1.0],
                q if q.iter().all(|v| v.is_finite()) => q,
                q => return Err(Fail::range(format!("{q:?} isn't a turn"))),
            }),
            s => return Err(Fail::range(format!("{s} isn't a RUIN_GIZMO_SPACE_ value"))),
        },
        pivot: match g.pivot {
            RUIN_GIZMO_PIVOT_MIDDLE => Pivot::Middle,
            RUIN_GIZMO_PIVOT_LAST => Pivot::Last,
            RUIN_GIZMO_PIVOT_OWN => Pivot::Own,
            p => return Err(Fail::range(format!("{p} isn't a RUIN_GIZMO_PIVOT_ value"))),
        },
        steps: Steps {
            moved: step(or_none(g.move_step, 0.5, "a step")?, g.grid),
            turned: or_none(g.turn_step, own.steps.turned, "a step")?,
            scaled: or_none(g.scale_step, own.steps.scaled, "a step")?,
            when: steps_when(g.steps_when)?,
        },
        size,
        colors: GizmoColors {
            axes: [
                or_color(g.colors.x, own.colors.axes[0]),
                or_color(g.colors.y, own.colors.axes[1]),
                or_color(g.colors.z, own.colors.axes[2]),
            ],
            plain: or_color(g.colors.plain, own.colors.plain),
            hot: or_color(g.colors.hot, own.colors.hot),
        },
        readout: or_none(g.readout, own.readout, "a readout's height")?,
        locked: locked_of(g.locked)?,
    })
}

/// The style `s` describes, or for null the one all zeros do.
///
/// # Safety
/// `s` is null or readable.
pub(crate) unsafe fn style_of(s: *const RuinHandleStyle) -> Result<HandleStyle, Fail> {
    let own = HandleStyle::default();
    // SAFETY: the caller promises null or a readable style.
    let Some(s) = (unsafe { s.as_ref() }) else {
        return Ok(own);
    };
    let size = or(s.size, own.size, "a handle's size")?;
    if size < 0.0 {
        return Err(Fail::range(format!("a handle's size of {size}")));
    }
    Ok(HandleStyle {
        shape: match s.shape {
            RUIN_HANDLE_DOT => HandleShape::Dot,
            RUIN_HANDLE_CUBE => HandleShape::Cube,
            RUIN_HANDLE_CONE => HandleShape::Cone,
            h => return Err(Fail::range(format!("{h} isn't a RUIN_HANDLE_ shape"))),
        },
        size,
        color: or_color(s.color, own.color),
        hot: or_color(s.hot, own.hot),
        step: step(or_none(s.step, 0.0, "a step")?, s.grid),
        turn_step: step(or_none(s.turn_step, 0.0, "a step")?, s.grid),
        when: steps_when(s.steps_when)?,
        readout: or_none(s.readout, own.readout, "a readout's height")?,
        locked: locked_of(s.locked)?,
    })
}

pub(crate) fn finite3(v: Vec3, what: &str) -> Result<Vec3, Fail> {
    if v.iter().all(|c| c.is_finite()) {
        Ok(v)
    } else {
        Err(Fail::range(format!("{what} of {v:?}")))
    }
}

pub(crate) fn direction(v: RuinVec3) -> Result<Vec3, Fail> {
    let v = finite3(vec3(v), "a direction")?;
    if v == [0.0; 3] {
        return Err(Fail::range("a direction of no length"));
    }
    Ok(v)
}

impl RuinGizmos {
    /// Draws in the frame under way.
    pub(crate) fn draw(&mut self, f: impl FnOnce(&mut GizmoFrame<'_, '_, '_>) -> RuinEdit) -> Result<RuinEdit, Fail> {
        let frame = (self.frame.as_ref()).ok_or_else(|| {
            Fail::new(
                RUIN_ERROR_STATE,
                "no gizmos are being drawn: call ruin_gizmos_begin first",
            )
        })?;
        // SAFETY: `document` checks that it's live, and the caller of any gizmo call promises that nothing else uses it
        // meanwhile. The borrow ends with this call.
        let d = unsafe { frame.document() }?;
        if !views3d::records(d, frame.node) {
            return Err(Fail::new(
                RUIN_ERROR_STATE,
                "the gizmos' view isn't what's being recorded: end the 3D model, or begin the gizmos again",
            ));
        }
        let mut edit = FAILED;
        // A panic in here leaves the recording half made, so the document is unusable too.
        *d.poisoned() = true;
        let added = views3d::add(d, |draw| edit = f(&mut self.kit.within(draw, &frame.open)));
        *d.poisoned() = false;
        added.map(|()| edit)
    }
}

impl Frame {
    /// The document it draws in.
    ///
    /// # Safety
    /// Nothing else uses the document while the borrow lasts.
    unsafe fn document<'a>(&self) -> Result<&'a mut RuinDocument, Fail> {
        if self.alive.strong_count() == 0 {
            return Err(Fail::new(RUIN_ERROR_STATE, "the gizmos' document was freed"));
        }
        // SAFETY: it's live, as its count says, at the address it was given at, and the caller promises the rest.
        unsafe { handle(self.doc) }
    }
}

/// Draws a handle of `value` with `f`, which is given what `given` reads, and writes what a drag made of it back.
///
/// # Safety
/// `gizmos` is null or live, and the document its frame draws in is used by nothing else; `value` is null or readable and
/// writable, and `before` null or writable.
pub(crate) unsafe fn edits<T: Copy, R, G>(
    gizmos: *mut RuinGizmos,
    value: *mut T,
    before: *mut T,
    (read, write): Kind<T, R>,
    given: impl FnOnce() -> Result<G, Fail>,
    f: impl FnOnce(&mut GizmoFrame<'_, '_, '_>, &mut R, &G) -> Edit<R>,
) -> RuinEdit {
    // SAFETY: the caller promises all of it.
    unsafe {
        with(gizmos, FAILED, |g| {
            if value.is_null() {
                return Err(Fail::null("value"));
            }
            let mut now = read(value.read())?;
            let given = given()?;
            let mut was = None;
            let edit = g.draw(|frame| {
                let edit = f(frame, &mut now, &given);
                was = Some(edit.before);
                RuinEdit::of(edit.phase, edit.changed)
            })?;
            if let Some(was) = was {
                put(before, write(was));
            }
            if edit.change == RUIN_CHANGED {
                value.write(write(now));
            }
            Ok(edit)
        })
    }
}

/// How a value a handle changes is read from C, and written back.
pub(crate) type Kind<T, R> = (fn(T) -> Result<R, Fail>, fn(R) -> T);

/// How a place is read and written.
const PLACE: Kind<RuinVec3, Vec3> = (|v| finite3(vec3(v), "a place"), from_vec3);
/// How a number is.
const NUMBER: Kind<f32, f32> = (number, |v| v);

/// How a box's two corners are.
pub(crate) const BOX: Kind<[RuinVec3; 2], [Vec3; 2]> = (corners, |b| b.map(from_vec3));

fn corners([lo, hi]: [RuinVec3; 2]) -> Result<[Vec3; 2], Fail> {
    Ok([finite3(vec3(lo), "a corner")?, finite3(vec3(hi), "a corner")?])
}

fn number(v: f32) -> Result<f32, Fail> {
    if v.is_finite() {
        Ok(v)
    } else {
        Err(Fail::range(format!("a value of {v}")))
    }
}

/// Makes a viewport's gizmos. Free them with `ruin_gizmos_free`.
#[unsafe(no_mangle)]
#[cfg_attr(abi, returns(owned))]
pub extern "C" fn ruin_gizmos_new() -> *mut RuinGizmos {
    guard(std::ptr::null_mut(), || {
        Ok(Box::into_raw(Box::new(RuinGizmos {
            kit: Gizmos::default(),
            frame: None,
            before: Vec::new(),
            corners: Vec::new(),
            items: Vec::new(),
            marquee: None,
            cancel: false,
            poisoned: false,
        })))
    })
}

/// Frees a viewport's gizmos. Null does nothing. What they drew stays until the view is drawn again.
///
/// # Safety
/// `gizmos` is null or from `ruin_gizmos_new`, and isn't used again.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_gizmos_free(gizmos: *mut RuinGizmos) {
    // SAFETY: the caller promises an owned handle that isn't used again.
    unsafe { free(gizmos) }
}

/// Writes to `out_input` what the pointer of `user` (1 to 8) does in 3D view `node`: where it is in the view, whether it's
/// pressed, where it went down and came up since the view was last drawn, and whether Ctrl or Command (steps), Shift
/// (fine movement) and Alt (from the middle) are held. The pointer is over the view while the view itself is what it's over, not a button on it, and
/// from a press on the view until it's let go. A node that isn't a 3D view that's been laid out returns
/// `RUIN_ERROR_STATE`.
///
/// # Safety
/// `doc` is null or live; `out_input` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_gizmo_input(
    doc: *mut RuinDocument,
    node: RuinNode,
    user: u32,
    out_input: *mut RuinGizmoInput,
) -> RuinStatus {
    // SAFETY: the caller promises a live/null document and a null/writable output.
    unsafe {
        with_status(doc, |d| {
            let n = d.node(node)?;
            let i = d.doc.gizmo_input(n, user_of(user)?).ok_or_else(|| {
                Fail::new(
                    RUIN_ERROR_STATE,
                    format!("node {node} isn't a 3D view that's been laid out"),
                )
            })?;
            let [x, y] = i.at.unwrap_or_default();
            let [pressed_x, pressed_y] = i.pressed_at.unwrap_or_default();
            let [released_x, released_y] = i.released_at.unwrap_or_default();
            put(
                out_input,
                RuinGizmoInput {
                    camera: i.camera.into(),
                    width: i.size[0],
                    height: i.size[1],
                    x,
                    y,
                    reach: i.reach,
                    pressed_x,
                    pressed_y,
                    released_x,
                    released_y,
                    over: i.at.is_some(),
                    down: i.down,
                    pressed: i.pressed_at.is_some(),
                    released: i.released_at.is_some(),
                    step_key: i.step_key,
                    fine: i.fine,
                    from_middle: i.from_middle,
                },
            );
            Ok(())
        })
    }
}

/// Starts drawing what 3D view `node` of `doc` shows this frame, with gizmos in it, for the pointer `input`: it begins the
/// view's recording as `ruin_view3d_begin` does, so the `ruin_view3d_` shapes go among the gizmos. Until `ruin_gizmos_end` the
/// gizmos draw in `doc`, which the host leaves live and uses from the same thread. A frame not ended is dropped. A node that
/// isn't a 3D view returns `RUIN_ERROR_STATE`.
///
/// # Safety
/// `gizmos` and `doc` are null or live; `input` is null or readable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_gizmos_begin(
    gizmos: *mut RuinGizmos,
    doc: *mut RuinDocument,
    node: RuinNode,
    input: *const RuinGizmoInput,
) -> RuinStatus {
    // SAFETY: the caller promises null or live handles, and a null or readable input.
    unsafe {
        with_status(gizmos, |g| {
            g.frame = None;
            g.marquee = None;
            let i = input.as_ref().ok_or_else(|| Fail::null("input"))?;
            let d = handle(doc)?;
            let reach = or_none(i.reach, 5.0, "a reach")?;
            let n = views3d::begin(d, node)?;
            let place = |is: bool, x: f32, y: f32| (is && x.is_finite() && y.is_finite()).then_some([x, y]);
            let open = g.kit.open(&GizmoInput {
                at: place(i.over, i.x, i.y),
                down: i.down,
                pressed_at: place(i.pressed, i.pressed_x, i.pressed_y),
                released_at: place(i.released, i.released_x, i.released_y),
                reach,
                step_key: i.step_key,
                fine: i.fine,
                from_middle: i.from_middle,
                ..GizmoInput::new(i.camera.into(), [i.width, i.height])
            });
            g.frame = Some(Frame {
                alive: Arc::downgrade(&d.alive),
                doc,
                node: n,
                open,
            });
            Ok(())
        })
    }
}

/// Ends the frame `ruin_gizmos_begin` started: what was drawn replaces what the view drew. A frame drawn the same as
/// the last is `RUIN_UNCHANGED`, and repaints nothing.
///
/// # Safety
/// `gizmos` is null or live, and nothing else uses the document it draws in.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_gizmos_end(gizmos: *mut RuinGizmos) -> RuinChange {
    // SAFETY: the caller promises a null or live handle.
    unsafe {
        with_change(gizmos, |g| {
            let frame = (g.frame.take()).ok_or_else(|| {
                Fail::new(
                    RUIN_ERROR_STATE,
                    "no gizmos are being drawn: call ruin_gizmos_begin first",
                )
            })?;
            g.kit.close(&frame.open);
            if std::mem::take(&mut g.cancel) {
                g.kit.cancel();
            }
            let d = frame.document()?;
            if !views3d::records(d, frame.node) {
                return Err(Fail::new(
                    RUIN_ERROR_STATE,
                    "the gizmos' view isn't what's being recorded: ruin_gizmos_end is called instead of ruin_view3d_end, \
                     and after ruin_model3d_end",
                ));
            }
            views3d::end(d)
        })
    }
}

/// Draws a gizmo that moves, turns or scales `count` transforms together, and changes them while it's dragged. `id` is the
/// host's own, another for each gizmo drawn in the view and the same from frame to frame. The last transform is the one
/// `RUIN_GIZMO_SPACE_LOCAL` and `RUIN_GIZMO_PIVOT_LAST` go by. A null `gizmo` is one of all zeros. When a drag ends,
/// `ruin_gizmos_before` has what they were. A transform that isn't finite, or a gizmo out of range, fails.
///
/// # Safety
/// `gizmos` is null or live, and nothing else uses the document it draws in; `values` points to `count` readable and writable
/// transforms, or is null when `count` is 0; `gizmo` is null or readable.
#[unsafe(no_mangle)]
#[cfg_attr(abi, inout(values), optional(gizmo))]
pub unsafe extern "C" fn ruin_gizmos_transforms(
    gizmos: *mut RuinGizmos,
    id: u64,
    values: *mut RuinTransform3d,
    count: usize,
    gizmo: *const RuinTransformGizmo,
) -> RuinEdit {
    // SAFETY: the caller promises null or live handles, `count` transforms, and a null or readable gizmo.
    unsafe {
        with(gizmos, FAILED, |g| {
            let gizmo = gizmo_of(gizmo)?;
            let mut items = std::mem::take(&mut g.items);
            items.clear();
            for t in slice(values, count)? {
                items.push(transform(t)?);
            }
            let edit = g.draw(|frame| {
                let edit = frame.transforms(id, &mut items, &gizmo);
                RuinEdit::of(edit.phase, edit.changed)
            })?;
            if edit.change == RUIN_CHANGED {
                for (k, t) in items.iter().enumerate() {
                    values.add(k).write((*t).into());
                }
            }
            g.items = items;
            Ok(edit)
        })
    }
}

/// The transforms as they were when the last drag of `ruin_gizmos_transforms` began, in the order they were given, their
/// number in `count` when it's non-null: what an undo step keeps once it ends. Valid until the next `ruin_gizmos_begin`, or
/// the next call of this. Null when nothing was dragged.
///
/// # Safety
/// `gizmos` is null or live; `count` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_gizmos_before(gizmos: *mut RuinGizmos, count: *mut usize) -> *const RuinTransform3d {
    // SAFETY: the caller promises a null or live handle and a null or writable output.
    unsafe {
        put(count, 0);
        with(gizmos, std::ptr::null(), |g| {
            g.before.clear();
            g.before
                .extend(g.kit.before().iter().map(|t| RuinTransform3d::from(*t)));
            put(count, g.before.len());
            Ok(if g.before.is_empty() {
                std::ptr::null()
            } else {
                g.before.as_ptr()
            })
        })
    }
}

/// Draws a handle at `value` that's dragged along the line that goes `along` through it, and changes `value` while it is. Writes
/// the value when the drag began (or, when there's none, as it is) to `out_before`, if it's non-null. A null `style` is one of
/// all zeros. A place that isn't finite, a direction of no length, or a style out of range fails.
///
/// # Safety
/// `gizmos` is null or live, and nothing else uses the document it draws in; `value` is null or readable and writable;
/// `style` is null or readable; `out_before` is null or writable.
#[unsafe(no_mangle)]
#[cfg_attr(abi, inout(value), optional(style))]
pub unsafe extern "C" fn ruin_gizmos_axis(
    gizmos: *mut RuinGizmos,
    id: u64,
    value: *mut RuinVec3,
    along: RuinVec3,
    style: *const RuinHandleStyle,
    out_before: *mut RuinVec3,
) -> RuinEdit {
    // SAFETY: passed on from the caller.
    unsafe {
        let given = || Ok((direction(along)?, style_of(style)?));
        edits(gizmos, value, out_before, PLACE, given, |f, at, (along, style)| {
            f.axis(id, at, *along, style)
        })
    }
}

/// Draws a handle at `value` that's dragged on the plane through it with normal `normal`. The rest is as for
/// `ruin_gizmos_axis`.
///
/// # Safety
/// As `ruin_gizmos_axis`.
#[unsafe(no_mangle)]
#[cfg_attr(abi, inout(value), optional(style))]
pub unsafe extern "C" fn ruin_gizmos_plane(
    gizmos: *mut RuinGizmos,
    id: u64,
    value: *mut RuinVec3,
    normal: RuinVec3,
    style: *const RuinHandleStyle,
    out_before: *mut RuinVec3,
) -> RuinEdit {
    // SAFETY: passed on from the caller.
    unsafe {
        let given = || Ok((direction(normal)?, style_of(style)?));
        edits(gizmos, value, out_before, PLACE, given, |f, at, (normal, style)| {
            f.plane(id, at, *normal, style)
        })
    }
}

/// Draws a handle at `value` that's dragged across the screen, as far from the camera as it is. The rest is as for
/// `ruin_gizmos_axis`.
///
/// # Safety
/// As `ruin_gizmos_axis`.
#[unsafe(no_mangle)]
#[cfg_attr(abi, inout(value), optional(style))]
pub unsafe extern "C" fn ruin_gizmos_point(
    gizmos: *mut RuinGizmos,
    id: u64,
    value: *mut RuinVec3,
    style: *const RuinHandleStyle,
    out_before: *mut RuinVec3,
) -> RuinEdit {
    // SAFETY: passed on from the caller.
    unsafe {
        edits(
            gizmos,
            value,
            out_before,
            PLACE,
            || style_of(style),
            |f, at, style| f.point(id, at, style),
        )
    }
}

/// Draws a ring round `center`, square to `axis` and `radius` scene units round, with a knob on it that's dragged round to turn
/// `degrees`: counterclockwise looking down the axis at it, and on past a full turn. The rest is as for `ruin_gizmos_axis`.
///
/// # Safety
/// As `ruin_gizmos_axis`, with `degrees` for the value.
#[unsafe(no_mangle)]
#[cfg_attr(abi, inout(degrees), optional(style))]
pub unsafe extern "C" fn ruin_gizmos_ring(
    gizmos: *mut RuinGizmos,
    id: u64,
    center: RuinVec3,
    axis: RuinVec3,
    radius: f32,
    degrees: *mut f32,
    style: *const RuinHandleStyle,
    out_before: *mut f32,
) -> RuinEdit {
    // SAFETY: passed on from the caller.
    unsafe {
        let given = || {
            if !(radius > 0.0 && radius.is_finite()) {
                return Err(Fail::range(format!("a ring's radius of {radius}")));
            }
            Ok((finite3(vec3(center), "a center")?, direction(axis)?, style_of(style)?))
        };
        edits(
            gizmos,
            degrees,
            out_before,
            NUMBER,
            given,
            |f, degrees, (center, axis, style)| f.ring(id, *center, *axis, radius, degrees, style),
        )
    }
}

/// Draws a ball round `center` with handles on its six sides that change its `radius`: how far a light or a sound reaches. A
/// radius under 0 fails. The rest is as for `ruin_gizmos_axis`.
///
/// # Safety
/// As `ruin_gizmos_axis`, with `radius` for the value.
#[unsafe(no_mangle)]
#[cfg_attr(abi, inout(radius), optional(style))]
pub unsafe extern "C" fn ruin_gizmos_radius(
    gizmos: *mut RuinGizmos,
    id: u64,
    center: RuinVec3,
    radius: *mut f32,
    style: *const RuinHandleStyle,
    out_before: *mut f32,
) -> RuinEdit {
    /// How a radius is read.
    fn size(r: f32) -> Result<f32, Fail> {
        if r >= 0.0 {
            number(r)
        } else {
            Err(Fail::range(format!("a radius of {r}")))
        }
    }
    // SAFETY: passed on from the caller.
    unsafe {
        let given = || Ok((finite3(vec3(center), "a center")?, style_of(style)?));
        edits(
            gizmos,
            radius,
            out_before,
            (size, NUMBER.1),
            given,
            |f, radius, (center, style)| f.radius(id, *center, radius, style),
        )
    }
}

/// Draws a box from `bounds[0]`, its least corner, to `bounds[1]`, moved, turned and scaled by `place`, with a handle on each
/// side that moves that side: a trigger, a collider, a room. A side stops at the one across from it. `out_before` takes two
/// points as well. `ruin_gizmos_bounds_by` has handles on its corners too. The rest is as for `ruin_gizmos_axis`.
///
/// # Safety
/// As `ruin_gizmos_axis`, with the two points of `bounds` for the value; `out_before` is null or two writable points.
#[unsafe(no_mangle)]
#[cfg_attr(abi, inout(bounds), optional(style), count(bounds = 2, out_before = 2))]
pub unsafe extern "C" fn ruin_gizmos_bounds(
    gizmos: *mut RuinGizmos,
    id: u64,
    place: RuinTransform3d,
    bounds: *mut RuinVec3,
    style: *const RuinHandleStyle,
    out_before: *mut RuinVec3,
) -> RuinEdit {
    // SAFETY: passed on from the caller; two points in a row are an array of two.
    unsafe {
        let (now, before) = (bounds.cast::<[RuinVec3; 2]>(), out_before.cast::<[RuinVec3; 2]>());
        let given = || Ok((transform(&place)?, style_of(style)?));
        edits(gizmos, now, before, BOX, given, |f, bounds, (place, style)| {
            f.bounds(id, place, bounds, style)
        })
    }
}

/// A rectangle dragged over the view from where no handle is, to pick what's in it, outlined in `color` (straight-alpha RGBA8,
/// red in the low byte, 0 for Ruin's own). It's idle until a press; then `out_marquee` has where it goes from and to, and
/// `ruin_gizmos_marquee_holds` and `_touches` say what's in it. Let go where it was pressed, it's a click. While there may be
/// one, the view's empty parts take the pointer, so call it only when a drag there isn't for the camera.
///
/// # Safety
/// `gizmos` is null or live, and nothing else uses the document it draws in; `out_marquee` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_gizmos_marquee(
    gizmos: *mut RuinGizmos,
    id: u64,
    color: u32,
    out_marquee: *mut RuinMarquee,
) -> RuinEdit {
    // SAFETY: the caller promises a null or live handle and a null or writable output.
    unsafe {
        with(gizmos, FAILED, |g| {
            let color = or_color(color, GizmoColors::default().plain);
            let mut marquee = None;
            let edit = g.draw(|frame| {
                marquee = frame.marquee(id, color);
                RuinEdit::of(marquee.map_or(Phase::Idle, |m| m.phase), false)
            })?;
            g.marquee = marquee;
            put(
                out_marquee,
                marquee.map_or(RuinMarquee::default(), |m| RuinMarquee {
                    from_x: m.from[0],
                    from_y: m.from[1],
                    to_x: m.to[0],
                    to_y: m.to[1],
                    click: m.click(),
                }),
            );
            Ok(edit)
        })
    }
}

/// Whether `point` of the scene is in this frame's `ruin_gizmos_marquee`. False when there's none.
///
/// # Safety
/// `gizmos` is null or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_gizmos_marquee_holds(gizmos: *mut RuinGizmos, point: RuinVec3) -> bool {
    // SAFETY: the caller promises a null or live handle.
    unsafe { with(gizmos, false, |g| Ok(g.marquee.is_some_and(|m| m.holds(vec3(point))))) }
}

/// Whether any of the box from `min` to `max`, moved, turned and scaled by `place`, is in this frame's `ruin_gizmos_marquee`.
/// A model's box is `ruin_model3d_info`'s. False when there's no marquee.
///
/// # Safety
/// `gizmos` is null or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_gizmos_marquee_touches(
    gizmos: *mut RuinGizmos,
    min: RuinVec3,
    max: RuinVec3,
    place: RuinTransform3d,
) -> bool {
    // SAFETY: the caller promises a null or live handle.
    unsafe {
        with(gizmos, false, |g| {
            let place = transform(&place)?;
            Ok((g.marquee).is_some_and(|m| m.touches([vec3(min), vec3(max)], &place)))
        })
    }
}

/// Whether a handle is being dragged: the camera and the scene's own clicks leave the pointer to it.
///
/// # Safety
/// `gizmos` is null or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_gizmos_busy(gizmos: *mut RuinGizmos) -> bool {
    // SAFETY: the caller promises a null or live handle.
    unsafe { with(gizmos, false, |g| Ok(g.kit.busy())) }
}

/// Whether the pointer is over a gizmo or drags one, and which, its id in `out_id` when it's non-null.
///
/// # Safety
/// `gizmos` is null or live; `out_id` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_gizmos_hovered(gizmos: *mut RuinGizmos, out_id: *mut u64) -> bool {
    // SAFETY: the caller promises a null or live handle and a null or writable output.
    unsafe {
        with(gizmos, false, |g| {
            let id = g.kit.hovered();
            put(out_id, id.unwrap_or(0));
            Ok(id.is_some())
        })
    }
}

/// Calls off the drag under way, for Escape or the other mouse button: next frame its values are put back as they were, and
/// it's `RUIN_EDIT_CANCELLED`. Returns whether there was one.
///
/// # Safety
/// `gizmos` is null or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_gizmos_cancel(gizmos: *mut RuinGizmos) -> bool {
    // SAFETY: the caller promises a null or live handle.
    unsafe {
        with(gizmos, false, |g| {
            if g.frame.is_some() {
                // Some of this frame's handles are drawn already, so it waits for the next.
                g.cancel = g.kit.busy();
                return Ok(g.cancel);
            }
            Ok(g.kit.cancel())
        })
    }
}
