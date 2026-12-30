//! Gizmos: handles drawn in a 3D view each frame that a pointer hovers and drags, for a level editor's move, rotate and
//! scale, a light's radius, a spline's points.
//!
//! They're immediate, as [`Draw3d`] is: the app keeps its own values and one [`Gizmos`], and each frame hands over the
//! value beside the call that draws its handle. The call changes the value while the handle is dragged and says how the
//! drag stands ([`Edit`]), so there's nothing to create, keep in step or take away:
//!
//! ```
//! # extern crate ruin_paint as ruin;
//! use ruin::paint::view3d::gizmo::{GizmoInput, Gizmos, TransformGizmo};
//! use ruin::paint::view3d::scene::Transform;
//! use ruin::paint::view3d::{Camera, View3d};
//!
//! let (mut gizmos, mut crate_at) = (Gizmos::default(), Transform::IDENTITY);
//! let camera = Camera::orbit([0.0; 3], 30.0, 25.0, 12.0);
//! let mut view = View3d::new(camera);
//! // Each frame: `Document::gizmo_input` makes this from the pointer over a view.
//! let input = GizmoInput::new(camera, [800.0, 600.0]).at([400.0, 300.0]);
//! view.record(|d| {
//!     let mut g = gizmos.frame(d, &input);
//!     let edit = g.transform(1, &mut crate_at, &TransformGizmo::default());
//!     if let Some(before) = edit.finished(crate_at) {
//!         // One undo step: from `before` to `crate_at`.
//!     }
//! });
//! ```
//!
//! What's hovered is told from the handles drawn the frame before, as they were on the screen when the person aimed, so
//! a press takes the handle that was lit. Of several under the pointer it's the smallest kind, then the nearest to it.
//! Handles are drawn over the scene ([`Draw3d::on_top`]).

mod boxes;
mod handles;
mod locked;
mod math;
mod prism;
mod rare;
mod shapes;
mod transform;

#[cfg(test)]
mod tests;

pub use boxes::BoxHandles;
pub use handles::{HandleShape, HandleStyle, Marquee};
pub use locked::Locked;
pub use prism::{Prism, PrismGizmo};
pub use shapes::Rod;
pub use transform::{Pivot, Space, Step, Steps, StepsWhen, Tool, TransformGizmo};

use std::ops::Range;

use super::model::Model3d;
use super::render3d::Frame3d;
use super::scene::Transform;
use super::{Camera, Color, Draw3d, Mesh, Px, Stroke, Vec3, World};
use crate::paint::Rect;
use math::{along, distance, facing, inside};

/// What the pointer over a view is doing this frame, for the gizmos drawn in it ([`Gizmos::frame`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GizmoInput {
    /// The camera the view is drawn through.
    pub camera: Camera,
    /// The view's content box, in pixels.
    pub size: [f32; 2],
    /// Where the pointer is in it, or `None` while it isn't over the view, or something else covers it there. A press
    /// that began in the view keeps it past the view's edge.
    pub at: Option<[f32; 2]>,
    /// Whether its button is down, or a finger.
    pub down: bool,
    /// Where in the view the button last went down, if it did since the view was last drawn. The pointer may have moved
    /// on by the frame, or the button come up again, and it's here that a handle is taken. Without it that's `at`, in the
    /// first frame with the button `down`.
    pub pressed_at: Option<[f32; 2]>,
    /// Where the button last came up, if it did since the view was last drawn: where a drag ends. Without it that's `at`,
    /// in the first frame with the button up.
    pub released_at: Option<[f32; 2]>,
    /// How many pixels off a handle still takes it.
    pub reach: f32,
    /// Whether the key that turns steps on (or off: [`StepsWhen`]) is held: Ctrl.
    pub step_key: bool,
    /// Whether the key for fine movement is held, which drags a tenth as far: Shift.
    pub fine: bool,
    /// Whether the key that resizes from the middle is held: Alt. The side across from the one dragged then goes as far the
    /// other way.
    pub from_middle: bool,
}

impl GizmoInput {
    /// Through `camera` in a content box of `size` pixels, with no pointer over it.
    pub fn new(camera: Camera, size: [f32; 2]) -> GizmoInput {
        GizmoInput {
            camera,
            size,
            at: None,
            down: false,
            pressed_at: None,
            released_at: None,
            reach: 5.0,
            step_key: false,
            fine: false,
            from_middle: false,
        }
    }

    /// With the pointer at `at`.
    pub fn at(self, at: [f32; 2]) -> GizmoInput {
        GizmoInput { at: Some(at), ..self }
    }

    /// With the pointer's button `down` or not.
    pub fn down(self, down: bool) -> GizmoInput {
        GizmoInput { down, ..self }
    }

    /// With the button having gone down at `at` since the last frame.
    pub fn pressed_at(self, at: [f32; 2]) -> GizmoInput {
        GizmoInput {
            pressed_at: Some(at),
            ..self
        }
    }

    /// With the button having come up at `at` since the last frame.
    pub fn released_at(self, at: [f32; 2]) -> GizmoInput {
        GizmoInput {
            released_at: Some(at),
            ..self
        }
    }
}

/// How a handle stands this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Phase {
    #[default]
    Idle,
    /// The pointer is over it: a press would take it.
    Hovered,
    /// It was pressed this frame.
    Began,
    Dragging,
    /// It was let go this frame, its value as the drag left it.
    Ended,
    /// The drag was called off this frame ([`Gizmos::cancel`]), its value put back.
    Cancelled,
}

/// What a handle did to its value this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[must_use]
pub struct Edit<T> {
    pub phase: Phase,
    /// Whether this frame moved the value. An undo step takes [`Edit::finished`] instead: that's once a drag, not each
    /// frame of it.
    pub changed: bool,
    /// The value when the drag began, or, when there's none, as it is.
    pub before: T,
}

impl<T: PartialEq> Edit<T> {
    /// The value to go back to, when a drag that changed it to `now` ended this frame: what an undo step keeps.
    pub fn finished(self, now: T) -> Option<T> {
        (self.phase == Phase::Ended && self.before != now).then_some(self.before)
    }
}

impl<T> Edit<T> {
    /// Whether it's being dragged.
    pub fn dragging(&self) -> bool {
        matches!(self.phase, Phase::Began | Phase::Dragging)
    }
}

impl Phase {
    /// Whether nothing is dragged.
    fn idle(self) -> bool {
        matches!(self, Phase::Idle | Phase::Hovered)
    }
}

/// The colors gizmos are drawn in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GizmoColors {
    /// The x, y and z axes, and what turns round them.
    pub axes: [Color; 3],
    /// Handles of no axis: the middle, the ring facing the camera, and handles of the app's own.
    pub plain: Color,
    /// A handle the pointer is over or drags.
    pub hot: Color,
}

impl Default for GizmoColors {
    fn default() -> GizmoColors {
        GizmoColors {
            axes: [0xf2495c, 0x74c947, 0x4a90ff].map(Color::from_hex),
            plain: Color::from_hex(0xe8ebf0),
            hot: Color::from_hex(0xffd23f),
        }
    }
}

/// Which handle of an app's gizmo: the app's id for the gizmo and the gizmo's own for the handle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Handle {
    id: u64,
    part: u32,
}

/// What of a handle takes the pointer, as it was drawn on the screen.
#[derive(Clone, Debug)]
struct Target {
    handle: Handle,
    /// Handles of a lower rank are taken over those of a higher one: a small dot in the middle of a big disc.
    rank: u8,
    /// How deep in the view it is.
    depth: f32,
    /// Its points, in [`Gizmos::points`].
    points: Range<usize>,
    kind: TargetKind,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum TargetKind {
    /// Within some pixels of the line through its points.
    Line(f32),
    /// Inside the polygon of its points.
    Fill,
}

/// A drag under way.
#[derive(Clone, Debug)]
struct Grab {
    handle: Handle,
    /// Where it's dragged from and to: the pointer's place, but for what fine movement held back.
    from: [f32; 2],
    at: [f32; 2],
    /// Where the pointer was last.
    last: [f32; 2],
    /// Whether it went far enough to be a drag, not a press.
    moved: bool,
    /// Set by the handle the first time it's drawn after the press.
    start: Option<Start>,
    /// Whether it's drawn this frame: a drag whose handle is gone is over.
    seen: bool,
}

/// What a handle was when its drag began.
#[derive(Clone, Debug, Default)]
struct Start {
    /// What a handle of the app's own held.
    was: [Vec3; 2],
    pivot: Vec3,
    axes: [Vec3; 3],
    /// The axes of what's dragged.
    own: [Vec3; 3],
    /// What a turn goes round, or the way a move across the screen faces.
    axis: Vec3,
    /// How far along (in the first), or where on its plane, the press was; for a turn, the unit direction to it.
    grip: Vec3,
    /// How far it was dragged: kept where the pointer points at nothing.
    amount: Vec3,
    /// The gizmo's size in scene units.
    size: f32,
    /// How the pointer pulls a ring that's near edge on: a radian's way on the screen.
    pull: Option<[f32; 2]>,
}

impl Grab {
    fn new(handle: Handle, at: [f32; 2]) -> Grab {
        Grab {
            handle,
            from: at,
            at,
            last: at,
            moved: false,
            start: None,
            seen: false,
        }
    }

    /// Goes on to where the pointer is, `at`, `k` of the way.
    fn drag(&mut self, at: [f32; 2], k: f32) {
        self.at = [0, 1].map(|i| self.at[i] + (at[i] - self.last[i]) * k);
        self.last = at;
        self.moved |= distance(self.at, self.from) > SLACK;
    }
}

/// The button going down or coming up, and where in the view, if it's known and in it.
#[derive(Clone, Copy, Debug)]
enum Turn {
    Down(Option<[f32; 2]>),
    Up(Option<[f32; 2]>),
}

/// Pixels a press moves before its handle does.
const SLACK: f32 = 2.0;
/// What fine movement drags by.
const FINE: f32 = 0.1;

/// The gizmos of a view, kept by the app from frame to frame: which handle the pointer is over, and the drag under way
/// ([module docs](self)).
#[derive(Clone, Debug, Default)]
pub struct Gizmos {
    targets: Vec<Target>,
    points: Vec<[f32; 2]>,
    /// Those drawn so far this frame.
    next: Vec<Target>,
    next_points: Vec<[f32; 2]>,
    grab: Option<Grab>,
    hot: Option<Handle>,
    was_down: bool,
    /// What the button did that no frame has shown yet: a drag begins in one frame and ends in another, however quick.
    turns: Vec<Turn>,
    called_off: bool,
    /// What was dragged last, as it was when the drag began.
    before: Vec<Transform>,
    /// The same for a perimeter volume.
    outline: Option<Prism>,
    /// The gizmo and the corner of it that was pressed last.
    picked: Option<(u64, usize)>,
    /// The solids drawn so far, a model for each color, as a model's colors are its own.
    solids: Vec<(Solid, Color, Model3d)>,
}

impl Gizmos {
    /// Draws gizmos in `d`, for the pointer `input`. Call it once a frame, whatever the pointer does, and draw the
    /// frame's gizmos with what it returns. A handle that isn't drawn in a frame loses its drag, its value left as it is.
    pub fn frame<'g, 'd, 'a>(&'g mut self, d: &'d mut Draw3d<'a>, input: &GizmoInput) -> GizmoFrame<'g, 'd, 'a> {
        let open = self.open(input);
        let mut frame = self.within(d, &open);
        frame.closes = true;
        frame
    }

    /// Starts a frame whose handles are drawn over several borrows of its recorder, each with [`Gizmos::within`], until
    /// [`Gizmos::close`]: the C API's, where every handle is a call of its own. A frame not closed is dropped.
    #[doc(hidden)]
    pub fn open(&mut self, input: &GizmoInput) -> OpenFrame {
        self.next.clear();
        self.next_points.clear();
        let [w, h] = input.size;
        let content = Rect::new(0.0, 0.0, w, h);
        let view = (w > 0.0 && h > 0.0)
            .then(|| Frame3d::over(&input.camera, content, [0.0, 0.0, w, h], 1.0, 1.0))
            .flatten();
        self.turned(input);
        let mut ended = false;
        if let Some(g) = &mut self.grab {
            g.seen = false;
            // A drag ends where it was let go, not where the pointer went from there.
            let at = match self.turns.first() {
                Some(&Turn::Up(at)) => {
                    self.turns.remove(0);
                    ended = true;
                    at
                }
                _ => input.at,
            };
            if let Some(at) = at {
                g.drag(at, if input.fine { FINE } else { 1.0 });
            }
            self.hot = Some(g.handle);
        } else {
            self.called_off = false;
            self.hot = (input.at)
                .filter(|_| !input.down)
                .and_then(|at| self.under(at, input.reach));
            while self.grab.is_none() && !self.turns.is_empty() {
                if let Turn::Down(Some(at)) = self.turns.remove(0) {
                    // A press on a corner picks it, once it's known to be one.
                    self.picked = None;
                    if let Some(handle) = self.under(at, input.reach) {
                        self.hot = Some(handle);
                        self.grab = Some(Grab::new(handle, at));
                    }
                }
            }
        }
        OpenFrame {
            ended,
            input: *input,
            view,
        }
    }

    /// Adds what the button did since the last frame to `turns`, in the order it did it.
    fn turned(&mut self, input: &GizmoInput) {
        let down_at = input.pressed_at.or(input.at);
        let up_at = input.released_at.or(input.at);
        let again = input.pressed_at.is_some();
        if self.was_down && (!input.down || again || input.released_at.is_some()) {
            // Let go, pressed and let go again: only the last place is known, and it's not this one's.
            let last = input.down || !again;
            self.turns.push(Turn::Up(up_at.filter(|_| last)));
            if input.down || again {
                self.turns.push(Turn::Down(down_at));
            }
        } else if !self.was_down && (input.down || again) {
            self.turns.push(Turn::Down(down_at));
        }
        if again && !input.down {
            self.turns.push(Turn::Up(up_at));
        }
        self.was_down = input.down;
    }

    /// Goes on with frame `open`.
    #[doc(hidden)]
    pub fn within<'g, 'd, 'a>(&'g mut self, d: &'d mut Draw3d<'a>, open: &OpenFrame) -> GizmoFrame<'g, 'd, 'a> {
        let OpenFrame { input, view, ended } = *open;
        GizmoFrame {
            kit: self,
            d,
            input,
            view,
            ended,
            closes: false,
        }
    }

    /// Ends frame `open`: its handles are those the next one's pointer finds.
    #[doc(hidden)]
    pub fn close(&mut self, open: &OpenFrame) {
        std::mem::swap(&mut self.targets, &mut self.next);
        std::mem::swap(&mut self.points, &mut self.next_points);
        if open.ended || self.called_off || self.grab.as_ref().is_some_and(|g| !g.seen) {
            self.grab = None;
        }
    }

    /// Whether a handle is being dragged: the camera and the scene's own clicks leave the pointer to it.
    pub fn busy(&self) -> bool {
        self.grab.is_some()
    }

    /// The gizmo the pointer is over or drags.
    pub fn hovered(&self) -> Option<u64> {
        self.hot.map(|h| h.id)
    }

    /// Calls off the drag under way, for Escape or the other mouse button: next frame its values are put back as they
    /// were, and it's [`Phase::Cancelled`]. Returns whether there was one.
    pub fn cancel(&mut self) -> bool {
        self.called_off = self.grab.is_some();
        self.called_off
    }

    /// The transforms as they were when the last drag of [`GizmoFrame::transforms`] began, in the order it was given
    /// them: what an undo step keeps when it ends.
    pub fn before(&self) -> &[Transform] {
        &self.before
    }

    /// The perimeter volume as it was when the last drag of [`GizmoFrame::prism`] began.
    pub fn before_prism(&self) -> Option<&Prism> {
        self.outline.as_ref()
    }

    /// The corner of perimeter volume `id` ([`GizmoFrame::prism`]) that was pressed last, for the app's Delete key to remove
    /// ([`Prism::remove`]). A press anywhere else in the view lets it go.
    pub fn picked_corner(&self, id: u64) -> Option<usize> {
        self.picked.filter(|p| p.0 == id).map(|p| p.1)
    }

    /// Picks corner `corner` of perimeter volume `id`, or none of its corners. Once one is removed, the next has its number.
    pub fn pick_corner(&mut self, id: u64, corner: Option<usize>) {
        match corner {
            Some(corner) => self.picked = Some((id, corner)),
            None => self.picked = self.picked.filter(|p| p.0 != id),
        }
    }

    /// The handle at `at`, as they were last drawn.
    fn under(&self, at: [f32; 2], reach: f32) -> Option<Handle> {
        let mut best: Option<(u8, f32, f32, Handle)> = None;
        for t in &self.targets {
            let points = &self.points[t.points.clone()];
            let off = match t.kind {
                TargetKind::Line(half) => (along(points, at) - half).max(0.0),
                TargetKind::Fill if inside(points, at) => 0.0,
                TargetKind::Fill => f32::INFINITY,
            };
            if off > reach {
                continue;
            }
            let nearer = |b: &(u8, f32, f32, Handle)| (t.rank, off, t.depth) < (b.0, b.1, b.2);
            if best.as_ref().is_none_or(nearer) {
                best = Some((t.rank, off, t.depth, t.handle));
            }
        }
        best.map(|b| b.3)
    }

    /// `solid` in opaque `color`.
    fn solid(&mut self, solid: Solid, color: Color) -> Model3d {
        if let Some((_, _, m)) = self.solids.iter().find(|(s, c, _)| (*s, *c) == (solid, color)) {
            return m.clone();
        }
        // An app that runs its handles through many colors keeps the last few.
        if self.solids.len() >= 32 {
            self.solids.remove(0);
        }
        let mesh = std::sync::Arc::new(solid.mesh());
        let model = Model3d::record(|d| {
            d.no_stroke().fill(color).mesh(&mesh);
        });
        self.solids.push((solid, color, model.clone()));
        model
    }
}

/// A handle's solid. Its shades are its own, not a light's: an arrow is as bright from every side of the scene.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Solid {
    /// A unit high, its base a unit round the origin, its tip up.
    Cone,
    /// A unit wide, round the origin.
    Cube,
}

impl Solid {
    fn mesh(self) -> Mesh {
        let (mut points, mut shades, mut triangles) = (Vec::new(), Vec::new(), Vec::new());
        match self {
            Solid::Cone => {
                const SIDES: u32 = 24;
                for i in 0..SIDES {
                    let (s, c) = (i as f32 / SIDES as f32 * std::f32::consts::TAU).sin_cos();
                    // The side at its base and its tip, then the base.
                    let side = 0.9 + 0.1 * c;
                    points.extend([[c, 0.0, s], [0.0, 1.0, 0.0], [c, 0.0, s]]);
                    shades.extend([side, side, 0.62]);
                    let next = (i + 1) % SIDES;
                    triangles.push([i * 3, i * 3 + 1, next * 3]);
                    if i > 0 && next > 0 {
                        triangles.push([2, i * 3 + 2, next * 3 + 2]);
                    }
                }
            }
            Solid::Cube => {
                for (axis, shade) in [(0, 0.86), (1, 1.0), (2, 0.74)] {
                    for side in [-0.5, 0.5] {
                        let at = points.len() as u32;
                        for (u, v) in [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)] {
                            let mut p = [side; 3];
                            (p[(axis + 1) % 3], p[(axis + 2) % 3]) = (u, v);
                            points.push(p);
                            shades.push(shade);
                        }
                        triangles.extend([[at, at + 1, at + 2], [at, at + 2, at + 3]]);
                    }
                }
            }
        }
        Mesh::new(points, triangles).colors(shades.into_iter().map(|s| Color::rgba(s, s, s, 1.0)).collect())
    }
}

/// A frame of gizmos between the borrows it's drawn in ([`Gizmos::open`]).
#[doc(hidden)]
#[derive(Clone, Copy, Debug)]
pub struct OpenFrame {
    input: GizmoInput,
    /// `None` when the view can't draw.
    view: Option<Frame3d>,
    /// Whether the drag under way was let go this frame.
    ended: bool,
}

/// One frame's gizmos ([`Gizmos::frame`]).
pub struct GizmoFrame<'g, 'd, 'a> {
    kit: &'g mut Gizmos,
    d: &'d mut Draw3d<'a>,
    input: GizmoInput,
    /// `None` when the view can't draw.
    view: Option<Frame3d>,
    /// Whether the drag under way was let go this frame.
    ended: bool,
    /// Whether the frame is over with it.
    closes: bool,
}

/// How a handle is drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Look {
    Idle,
    /// Hovered or dragged.
    Hot,
    /// Left out: another handle is being dragged.
    Gone,
}

impl<'a> GizmoFrame<'_, '_, 'a> {
    /// What it draws in, for the app's own shapes among its gizmos.
    pub fn draw(&mut self) -> &mut Draw3d<'a> {
        self.d
    }

    fn look(&self, handle: Handle) -> Look {
        match (&self.kit.grab, self.kit.hot) {
            (Some(g), _) if g.handle == handle => Look::Hot,
            (Some(_), _) => Look::Gone,
            (None, Some(h)) if h == handle => Look::Hot,
            _ => Look::Idle,
        }
    }

    /// Draws with `f` over the scene, leaving the recorder's fill, stroke and pick id as they were.
    fn on_top(&mut self, f: impl FnOnce(&mut Draw3d<'a>)) {
        let was = (self.d.fill, self.d.stroke, self.d.pick, self.d.on_top);
        self.d.pick = None;
        self.d.on_top = true;
        f(self.d);
        (self.d.fill, self.d.stroke, self.d.pick, self.d.on_top) = was;
    }

    /// Has `points` of the scene take the pointer for `handle`; a part of it behind the camera takes nothing.
    fn target(&mut self, handle: Handle, rank: u8, kind: TargetKind, points: impl IntoIterator<Item = Vec3>) {
        let Some(view) = &self.view else { return };
        let start = self.kit.next_points.len();
        let mut depth = f32::INFINITY;
        for p in points {
            let q = view.view(p);
            if q[2] <= view.near {
                self.kit.next_points.truncate(start);
                return;
            }
            depth = depth.min(q[2]);
            self.kit.next_points.push(view.screen(q));
        }
        let points = start..self.kit.next_points.len();
        self.kit.next.push(Target {
            handle,
            rank,
            depth,
            points,
            kind,
        });
    }

    /// Draws `solid` over the scene at `place`, as opaque as `color`.
    fn solid(&mut self, solid: Solid, place: Transform, color: Color) {
        let model = self.kit.solid(solid, color.with_alpha(1.0));
        self.on_top(|d| {
            d.model(&model).placed(place).fade(color.a);
        });
    }

    /// Draws a cone from the middle of its base to its tip, `radius` round.
    fn cone(&mut self, base: Vec3, tip: Vec3, radius: f32, color: Color) {
        let d = super::piece::sub(tip, base);
        let place = Transform {
            translate: base,
            rotate: facing(d),
            scale: [radius, super::len(d), radius],
        };
        self.solid(Solid::Cone, place, color);
    }

    /// Writes `text` over the scene, centered at `at`: white with a dark edge, `px` pixels high.
    fn label(&mut self, at: Vec3, text: &str, px: f32) {
        self.on_top(|d| {
            let edge = Stroke::px(px * 0.28).color(Color::rgba(0.04, 0.05, 0.07, 0.9));
            d.no_fill().stroke(edge).text(at, text, Px(px));
            d.no_stroke().fill(Color::WHITE).text(at, text, Px(px));
        });
    }
}

impl Drop for GizmoFrame<'_, '_, '_> {
    fn drop(&mut self) {
        if self.closes {
            let open = OpenFrame {
                input: self.input,
                view: self.view,
                ended: self.ended,
            };
            self.kit.close(&open);
        }
    }
}
