//! 3D views: a box with a camera of its own, and the lines, rings, discs, sectors and grids a game or tool
//! draws in it from code (a transform gizmo, a radar, an orbit, a chart's floor).
//!
//! What's drawn is recorded each frame ([`Draw3d`]), as shapes in the scene's own units ([`Shape3d`]). Each shape
//! is kept as triangles in the scene (or an instance of a shared sphere, capsule or cube mesh: [`piece`]) that
//! change only when it does, and painting a view draws them all through its [`Camera`] as one image
//! ([`Render3d`]) with depth and one to eight samples a pixel: on the GPU projected in its vertex shader, so turning the
//! camera writes a few floats, and on the CPU by a triangle rasterizer that matches it within a tolerance. A
//! click is tested by rays from the eye against the solids and against the rest's triangles
//! ([`View3d::pick`]).
//!
//! Lengths come in three kinds ([`Length`]): pixels on screen at any depth, the scene's own units (which
//! shrink with distance), or a fraction of the view's height. Shapes are drawn in the order they were recorded,
//! each over those before it.

mod cut;
pub mod fit;
pub mod flat;
pub mod gizmo;
pub mod math;
pub mod model;
pub mod orbit;
mod outline;
mod pick;
pub mod piece;
mod raster;
pub mod render3d;
pub mod scene;
pub mod show;
mod solid;
mod text;
pub mod voxels;
mod wire;

#[cfg(test)]
mod tests;

use ruin_css::Change;
use std::sync::Arc;

use crate::paint::vector::Point;
pub use crate::paint::vector::{LineCap, LineJoin};
use crate::paint::{Cmd, NodeId, Rect};
/// The colors, caps and joins a stroke takes, here with the rest of what a 3D view is drawn with.
pub use crate::style::values::Color;
pub use fit::Fit;
use math::length as len;
use model::Placement;
pub use model::{Mesh, Model3d};
pub use orbit::Orbit;
use render3d::Frame3d;
pub use render3d::Render3d;
pub use scene::Transform;
pub use solid::{Torus, Wedge, WedgeHeight};
// The CSS readers, as scene/style.rs names them (ruin-macros compiles it too).
use crate::style as css;
pub use text::Letters;
pub use voxels::{Voxel, VoxelHit, Voxels};

/// A point or a direction in a 3D view's scene: x to the right, y up, z toward the viewer of an unturned
/// camera.
pub type Vec3 = [f32; 3];

/// A length in a 3D view.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Length {
    /// Pixels on screen, the same at any depth: for strokes, dots and handles.
    Px(f32),
    /// The scene's own units, so it shrinks with distance: for rings, ranges and radii.
    World(f32),
    /// A fraction of the view's content height: for marks that grow with the panel.
    View(f32),
}

pub use Length::{Px, View, World};

impl Length {
    fn finite(self) -> bool {
        let (Px(v) | World(v) | View(v)) = self;
        v.is_finite()
    }
}

/// Where a 3D view looks from, and how wide: a perspective camera at `eye` looking at `target`, with `up`
/// toward the top of the view, `fov_deg` degrees of the scene from its top edge to its bottom, and nothing
/// nearer than `near` (in scene units) drawn. With [`Camera::orthographic`] it has no perspective.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera {
    pub eye: Vec3,
    pub target: Vec3,
    pub up: Vec3,
    pub fov_deg: f32,
    pub near: f32,
    /// How many scene units high the view is, for an orthographic camera, which reads no `fov_deg`; `None` for a
    /// perspective one ([`Camera::orthographic`]).
    pub height: Option<f32>,
}

impl Camera {
    /// A camera at `eye` looking at `target`, y up, 45 degrees from top to bottom, with a near plane a hundredth
    /// of the way to the target.
    pub fn look_at(eye: Vec3, target: Vec3) -> Camera {
        let d = piece::sub(target, eye);
        Camera {
            eye,
            target,
            up: [0.0, 1.0, 0.0],
            fov_deg: 45.0,
            near: (len(d) * 0.01).max(1e-4),
            height: None,
        }
    }

    /// A camera `distance` from `target`, turned `yaw_deg` degrees round it (0 looks along -z, from +z; 90
    /// from +x) and raised `pitch_deg` degrees above it (90 looks straight down).
    pub fn orbit(target: Vec3, yaw_deg: f32, pitch_deg: f32, distance: f32) -> Camera {
        let (sy, cy) = yaw_deg.to_radians().sin_cos();
        let (sp, cp) = pitch_deg.clamp(-89.9, 89.9).to_radians().sin_cos();
        let eye = [
            target[0] + distance * cp * sy,
            target[1] + distance * sp,
            target[2] + distance * cp * cy,
        ];
        Camera::look_at(eye, target)
    }

    /// The camera with `fov_deg` degrees from the top of the view to its bottom.
    pub fn fov_deg(self, fov_deg: f32) -> Camera {
        Camera { fov_deg, ..self }
    }

    /// The camera without perspective: what's far off is drawn as big as what's near, `height` scene units from the
    /// view's top to its bottom, as a level editor's top, front and side views are. How far off the eye is changes only
    /// what's in front of it: it zooms by `height`. Nothing farther past the near plane than a thousand times `height` and
    /// twice the way to the target is drawn.
    ///
    /// ```
    /// # extern crate ruin_paint as ruin;
    /// use ruin::paint::view3d::Camera;
    ///
    /// // From straight above, -z toward the top of the view, 20 units of the ground from its top to its bottom.
    /// let top = Camera::look_at([0.0, 100.0, 0.0], [0.0; 3]).orthographic(20.0);
    /// let front = Camera::look_at([0.0, 0.0, 100.0], [0.0; 3]).orthographic(20.0);
    /// # assert!(top.valid() && front.valid());
    /// ```
    pub fn orthographic(self, height: f32) -> Camera {
        Camera {
            height: Some(height),
            ..self
        }
    }

    /// The camera drawing nothing nearer than `near` scene units.
    pub fn near(self, near: f32) -> Camera {
        Camera { near, ..self }
    }

    /// The camera with `up` toward the top of the view.
    pub fn up(self, up: Vec3) -> Camera {
        Camera { up, ..self }
    }

    /// Whether it can draw: finite, its eye apart from its target, a field of view between 0 and 180 degrees (or a
    /// height more than 0), and a near plane in front of it.
    pub fn valid(&self) -> bool {
        let finite = |v: Vec3| v.iter().all(|c| c.is_finite());
        finite(self.eye)
            && finite(self.target)
            && finite(self.up)
            && len(piece::sub(self.target, self.eye)) > 0.0
            && match self.height {
                Some(h) => h > 0.0 && h.is_finite(),
                None => self.fov_deg > 0.0 && self.fov_deg < 180.0,
            }
            && self.near > 0.0
            && self.near.is_finite()
    }
}

/// How a 3D shape's lines are drawn: their width, color, dashes, ends and corners.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stroke {
    pub width: Length,
    pub color: Color,
    /// Dash and gap lengths, or `None` for a solid line. A closed loop's dashes are fitted to come out whole.
    pub dash: Option<[Length; 2]>,
    pub cap: LineCap,
    pub join: LineJoin,
    /// The share of its alpha it keeps where it passes behind a solid: [`HIDDEN`] unless told
    /// otherwise, 1 to draw it there as in sight and 0 to leave it out.
    pub hidden: f32,
    /// The least it's drawn wide, in pixels: a width in scene units shrinks with distance down to this
    /// ([`Stroke::at_least`]). 0 unless told otherwise.
    pub least_px: f32,
}

/// How faded the parts of lines that solids hide are drawn unless a stroke says otherwise ([`Stroke::hidden`]).
pub const HIDDEN: f32 = 0.3;

impl Stroke {
    /// A white line `width`, round-capped and round-joined.
    pub fn new(width: Length) -> Stroke {
        Stroke {
            width,
            color: Color::WHITE,
            dash: None,
            cap: LineCap::Round,
            join: LineJoin::Round,
            hidden: HIDDEN,
            least_px: 0.0,
        }
    }

    /// A line `width` pixels wide at any depth.
    pub fn px(width: f32) -> Stroke {
        Stroke::new(Px(width))
    }

    /// A line `width` scene units wide, thinner with distance.
    pub fn world(width: f32) -> Stroke {
        Stroke::new(World(width))
    }

    pub fn color(self, color: Color) -> Stroke {
        Stroke { color, ..self }
    }

    /// Dashes `on` long with gaps `off` long.
    pub fn dash(self, on: Length, off: Length) -> Stroke {
        Stroke {
            dash: Some([on, off]),
            ..self
        }
    }

    pub fn cap(self, cap: LineCap) -> Stroke {
        Stroke { cap, ..self }
    }

    pub fn join(self, join: LineJoin) -> Stroke {
        Stroke { join, ..self }
    }

    /// Draws it no thinner than `px` pixels, however far off it is: a road that's as wide as its lanes from near by
    /// and still a line from high above.
    pub fn at_least(self, px: f32) -> Stroke {
        Stroke {
            least_px: if px.is_finite() { px.max(0.0) } else { 0.0 },
            ..self
        }
    }

    /// Draws the parts of its lines that a solid hides with `share` of its alpha (held to 0 to 1; not a number leaves it
    /// as it was): dashed behind it and unbroken inside it. 1 draws them as those in sight, 0 leaves them out.
    pub fn hidden(self, share: f32) -> Stroke {
        Stroke {
            hidden: if share.is_nan() {
                self.hidden
            } else {
                share.clamp(0.0, 1.0)
            },
            ..self
        }
    }
}

/// A circle, or an arc of one, in a 3D view: round `center` with `radius`, in the plane through it whose
/// normal is `normal` (or, for `None`, facing the camera), from `from` (a direction in that plane) `sweep`
/// radians round the normal, counterclockwise as seen from its tip.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Round {
    pub center: Vec3,
    pub normal: Option<Vec3>,
    pub radius: Length,
    pub from: Vec3,
    pub sweep: f32,
}

/// What a 3D shape is.
#[derive(Clone, Debug, PartialEq)]
pub enum Geometry {
    /// A straight line between two points.
    Segment([Vec3; 2]),
    /// A line through points in turn, closed back to the first when `closed` (and then filled).
    Polyline { points: Arc<[Vec3]>, closed: bool },
    /// A circle's outline, or an arc of one.
    Ring(Round),
    /// A filled circle, or a sector of one: the region between its arc and its center.
    Disc(Round),
    /// Lines `cells[0]` steps of `u` by `cells[1]` steps of `v` from `origin`: a floor's grid.
    Grid {
        origin: Vec3,
        u: Vec3,
        v: Vec3,
        cells: [u16; 2],
    },
    /// A line from the first point to the second with a head at the second, `head` long, facing the camera.
    Arrow { ends: [Vec3; 2], head: Length },
    /// A ball round `center`, its fill shaded as lit from direction `light` (toward the light), its stroke its
    /// outline.
    Sphere { center: Vec3, radius: Length, light: Vec3 },
    /// A rod between two points with round ends, `radius` thick, its fill shaded as lit from `light`. It has
    /// no stroke.
    Capsule {
        ends: [Vec3; 2],
        radius: Length,
        light: Vec3,
    },
    /// A box round `center` whose half sides are `axes` (square to each other: across, up and deep), its top
    /// narrowed across by `taper` (0 a box, 1 a ridge), each face lit flat from `light`; its stroke outlines the
    /// faces in sight.
    Block {
        center: Vec3,
        axes: [Vec3; 3],
        taper: f32,
        light: Vec3,
    },
    /// A flat 2D shape (text's glyphs) at `at`, `path` in ems with y up, an em `size` long: facing the camera, or
    /// in the plane `plane` spans (its x along the first direction, its y along the second).
    Flat {
        path: Arc<crate::paint::vector::Path>,
        at: Vec3,
        size: Length,
        plane: Option<[Vec3; 2]>,
    },
    /// Triangles, their fill tinting their colors, lit from `light` where they have normals.
    Mesh { mesh: Arc<Mesh>, light: Vec3 },
    /// Shapes recorded once ([`Model3d`]), drawn as they were wherever `place` puts them.
    Model { model: Model3d, place: Placement },
}

impl Geometry {
    /// Whether its stroke is lines in the scene, which a solid can hide: not a sphere's or capsule's outline,
    /// or text's.
    pub fn has_lines(&self) -> bool {
        !matches!(
            self,
            Geometry::Sphere { .. }
                | Geometry::Capsule { .. }
                | Geometry::Flat { .. }
                | Geometry::Mesh { .. }
                | Geometry::Model { .. }
        )
    }

    /// Whether it encloses a region its fill covers.
    pub fn has_area(&self) -> bool {
        matches!(
            self,
            Geometry::Disc(_)
                | Geometry::Polyline { closed: true, .. }
                | Geometry::Sphere { .. }
                | Geometry::Capsule { .. }
                | Geometry::Block { .. }
                | Geometry::Flat { .. }
                | Geometry::Mesh { .. }
        )
    }
}

/// A shape recorded in a 3D view: what it is, its fill and stroke (either may be missing), and the id a click
/// on it is picked as.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Shape3d {
    pub geometry: Geometry,
    pub fill: Option<Color>,
    pub stroke: Option<Stroke>,
    pub pick: Option<u64>,
    /// Whether it's drawn over the scene, whatever is in front of it ([`Draw3d::on_top`]).
    pub on_top: bool,
}

/// What a 3D view draws: its camera and its shapes, in order ([`View3d::shapes`]), and how many samples a pixel
/// it's drawn with ([`View3d::set_samples`]).
#[derive(Clone, Debug)]
pub struct View3d {
    pub camera: Camera,
    shapes: Vec<Shape3d>,
    samples: Option<u8>,
    /// The shapes' pieces, made when first drawn after they change: the scene's, and those of what's on top of it.
    pieces: piece::PieceCache,
    top: piece::PieceCache,
    spare: Spare,
}

/// Room for shapes, empty: the list a view had before its last, for its next. A copy of a view has none.
#[derive(Debug, Default)]
struct Spare(Vec<Shape3d>);

impl Clone for Spare {
    fn clone(&self) -> Spare {
        Spare::default()
    }
}

/// Equal when they draw the same.
impl PartialEq for View3d {
    fn eq(&self, other: &View3d) -> bool {
        self.camera == other.camera && self.samples == other.samples && self.shapes == other.shapes
    }
}

/// How many samples a pixel 3D views are drawn with unless a view or its document says otherwise
/// ([`View3d::set_samples`]): one, as on high-density screens more samples cost more than they smooth.
pub const SAMPLES: u8 = 1;

/// `samples` as a view takes it ([`View3d::set_samples`]): 1, 2, 4 or 8, the nearest at or below it.
pub fn held_samples(samples: u8) -> u8 {
    match samples {
        0 | 1 => 1,
        2 | 3 => 2,
        4..=7 => 4,
        _ => 8,
    }
}

/// What the image of a view's shapes on top has in its id, besides the view's.
const ON_TOP: u64 = 1 << 62;

/// What tells the view in element `node`'s box from a page's others ([`View3d::paint`]).
pub(crate) fn id_of(node: NodeId) -> u64 {
    node.index() as u64 + 1
}

/// The key of the texture of the view in element `node`'s box ([`Render3d::key`]).
#[doc(hidden)]
pub fn key_of(node: NodeId) -> u64 {
    render3d::KEY_BASE | id_of(node)
}

/// A shape's longest sweep, a whole turn.
const TURN: f32 = std::f32::consts::TAU;

impl View3d {
    /// A view through `camera`, drawing nothing yet.
    pub fn new(camera: Camera) -> View3d {
        View3d {
            camera,
            shapes: Vec::new(),
            samples: None,
            pieces: Default::default(),
            top: Default::default(),
            spare: Spare::default(),
        }
    }

    /// Its shapes, in the order they're drawn.
    pub fn shapes(&self) -> &[Shape3d] {
        &self.shapes
    }

    /// Its shapes, to change.
    pub fn shapes_mut(&mut self) -> &mut Vec<Shape3d> {
        self.pieces.stale();
        self.top.stale();
        &mut self.shapes
    }

    /// Replaces its shapes.
    pub fn set_shapes(&mut self, shapes: Vec<Shape3d>) -> Change {
        if self.shapes() == shapes {
            self.keep_room(shapes);
            return Change::Unchanged;
        }
        let old = std::mem::replace(self.shapes_mut(), shapes);
        self.keep_room(old);
        Change::Changed
    }

    /// An empty list to record its next shapes into, for [`View3d::set_shapes`]: with the room of one it had, so that shapes
    /// drawn again each frame are in the same two lists from then on.
    #[doc(hidden)]
    pub fn room(&mut self) -> Vec<Shape3d> {
        std::mem::take(&mut self.spare.0)
    }

    /// Keeps `list`'s room for [`View3d::room`], unless it's far more than the view's shapes take.
    #[doc(hidden)]
    pub fn keep_room(&mut self, mut list: Vec<Shape3d>) {
        list.clear();
        if list.capacity() <= self.shapes.len().max(16) * 4 {
            self.spare.0 = list;
        }
    }

    /// Its shapes, taken out of it.
    pub fn into_shapes(self) -> Vec<Shape3d> {
        self.shapes
    }

    /// How many samples a pixel it's drawn with: `None` for its document's ([`SAMPLES`] unless the document
    /// says otherwise).
    pub fn samples(&self) -> Option<u8> {
        self.samples
    }

    /// Draws it with `samples` a pixel (1, 2, 4 or 8; others are taken as the nearest below, and a GPU holds it
    /// to what it supports), or with its document's for `None`. More samples smooth its edges at a cost in
    /// memory and fill: on the CPU, 1 draws one sample a pixel, 2 two and 4 or 8 four.
    pub fn set_samples(&mut self, samples: Option<u8>) -> Change {
        Change::set(&mut self.samples, samples.map(held_samples))
    }

    /// Records the view's shapes again: what `f` draws replaces what was there.
    pub fn record(&mut self, f: impl FnOnce(&mut Draw3d<'_>)) {
        self.shapes_mut().clear();
        self.add(f);
    }

    /// Records more shapes after those the view has, with a recorder in its starting state (no fill, a white
    /// stroke one pixel wide, no pick id): for a recorder kept across calls, as the C API's is.
    pub fn add(&mut self, f: impl FnOnce(&mut Draw3d<'_>)) {
        self.add_with(None, f);
    }

    /// Records more shapes as [`View3d::add`] does, with text set by `letters` ([`Draw3d::text`]); without them,
    /// text draws nothing. `Document::draw3d` sets text in the view element's font.
    pub fn add_with(&mut self, letters: Option<Letters<'_>>, f: impl FnOnce(&mut Draw3d<'_>)) {
        let mut d = Draw3d {
            shapes: self.shapes_mut(),
            fill: None,
            stroke: Some(Stroke::px(1.0)),
            pick: None,
            light: LIGHT,
            on_top: false,
            letters,
        };
        f(&mut d);
    }

    /// Draws the view's shapes into content box `content` (in the list's coordinates) as one image command
    /// ([`Render3d`]), after what `cmds` holds.
    pub fn draw(&self, content: Rect, cmds: &mut Vec<Cmd>) {
        self.draw_as(0, content, cmds);
    }

    /// Draws the view's shapes as [`View3d::draw`] does, `id` telling it from the other views drawn (the same
    /// from frame to frame: its element's), with [`SAMPLES`] a pixel unless it says otherwise.
    pub fn draw_as(&self, id: u64, content: Rect, cmds: &mut Vec<Cmd>) {
        self.paint(id, content, SAMPLES, cmds);
    }

    /// Draws the view's shapes as [`View3d::draw_as`] does, with `samples` a pixel unless it says otherwise, as
    /// one image ([`Render3d`]) drawn through the camera with depth: its opaque filled spheres, capsules and
    /// blocks first, so each sample shows the nearest whatever order they were recorded in, then everything else
    /// over them in recorded order, where the solids don't hide it (and, for a stroke with a `hidden` share,
    /// faded where they do). What's recorded [`Draw3d::on_top`] is a second image over it, drawn the same way.
    pub fn paint(&self, id: u64, content: Rect, samples: u8, cmds: &mut Vec<Cmd>) {
        let samples = self.samples.unwrap_or(samples);
        for (id, pieces) in [(id, self.pieces()), (id | ON_TOP, self.top_pieces())] {
            if let Some(cmd) = Render3d::new(id, pieces, self.camera, content, 1.0, samples).and_then(Render3d::cmd) {
                cmds.push(cmd);
            }
        }
    }

    /// The pick id of the shape at point `at` (in the coordinates `content` is in), of those with one: a point on a
    /// solid (where a ray from the eye meets it), inside its fill, or on its stroke or within `slop` pixels of it; for
    /// text, in the box round its letters. Of several it's the last recorded, but the nearest solid stands for them
    /// all. A model's is its own, or without one that of the shape in it ([`Model3d`]).
    pub fn pick(&self, content: Rect, at: Point, slop: f32) -> Option<u64> {
        let frame = self.frame(content)?;
        let at = [at[0] - content.x, at[1] - content.y];
        // What's on top is over all the rest.
        [(true, self.top_pieces()), (false, self.pieces())]
            .into_iter()
            .find_map(|(on_top, pieces)| {
                let mut found = pick::Found::new(frame, at, slop);
                let shapes = self.shapes.iter().filter(|s| s.on_top == on_top);
                for (s, p) in shapes.zip(&pieces.list) {
                    found.look(&frame, s.pick, p, matches!(s.geometry, Geometry::Flat { .. }));
                }
                found.pick()
            })
    }

    /// Where scene point `point` is drawn in content box `content`, if it's in front of the near plane.
    pub fn project(&self, content: Rect, point: Vec3) -> Option<Point> {
        let frame = self.frame(content)?;
        let q = frame.view(point);
        // Not a number fails this too.
        if q[2]
            .partial_cmp(&frame.near)
            .is_none_or(|o| o == std::cmp::Ordering::Less)
        {
            return None;
        }
        let [x, y] = frame.screen(q);
        Some([content.x + x, content.y + y]).filter(|p| p.iter().all(|v| v.is_finite()))
    }

    /// The ray through point `at` (in the coordinates `content` is in): the eye (or for an orthographic
    /// camera the point beside it that the ray leaves from), and the way from it a unit long, for what a pointer is over that isn't a shape with a pick id, as the ground a click digs ([`Voxels::hit`]).
    pub fn ray(&self, content: Rect, at: Point) -> Option<[Vec3; 2]> {
        let frame = self.frame(content)?;
        let ray = frame.ray([at[0] - content.x, at[1] - content.y]);
        ray.iter().flatten().all(|v| v.is_finite()).then_some(ray)
    }

    /// The pieces of its shapes but those on top, the same ones until its shapes change.
    #[doc(hidden)]
    pub fn pieces(&self) -> Arc<piece::Pieces> {
        self.pieces.get(&self.shapes, false)
    }

    /// The pieces of its shapes on top.
    fn top_pieces(&self) -> Arc<piece::Pieces> {
        self.top.get(&self.shapes, true)
    }

    /// The camera over content box `content`, in its pixels from its corner.
    fn frame(&self, content: Rect) -> Option<Frame3d> {
        if !(content.w > 0.0 && content.h > 0.0) {
            return None;
        }
        let cover = [content.x, content.y, content.x + content.w, content.y + content.h];
        Frame3d::over(&self.camera, content, cover, 1.0, 1.0)
    }
}

/// Records what a 3D view draws ([`View3d::record`]). Like a 2D canvas's context, it keeps a fill, a stroke
/// and a pick id that each shape it adds takes: lines are stroked, and discs, sectors and closed polylines are
/// filled and then stroked. It starts with no fill, a white stroke one pixel wide and no pick id.
pub struct Draw3d<'a> {
    shapes: &'a mut Vec<Shape3d>,
    fill: Option<Color>,
    stroke: Option<Stroke>,
    pick: Option<u64>,
    light: Vec3,
    on_top: bool,
    letters: Option<Letters<'a>>,
}

/// Where light comes from until [`Draw3d::light`] says otherwise: above, a little to the left and in front of
/// a camera looking toward -z.
pub const LIGHT: Vec3 = [-0.45, 0.8, 0.4];

/// The shape a [`Draw3d`] just added, to place: which plane a round shape lies in, and where its arc starts.
pub struct Added<'d> {
    shape: Option<&'d mut Shape3d>,
}

impl Added<'_> {
    fn round(&mut self) -> Option<&mut Round> {
        match &mut self.shape.as_mut()?.geometry {
            Geometry::Ring(r) | Geometry::Disc(r) => Some(r),
            _ => None,
        }
    }

    /// Lays a ring, an arc, a disc or a sector in the plane through its center whose normal is `normal` (it lies
    /// in the ground plane, normal +y, unless told otherwise).
    pub fn normal(mut self, normal: Vec3) -> Self {
        if let Some(r) = self.round()
            && len(normal) > 0.0
        {
            r.normal = Some(normal);
        }
        self
    }

    /// Turns a ring, an arc, a disc or a sector to face the camera wherever it is: a dot or a halo, round on
    /// screen. Text faces it unless laid along a plane.
    pub fn facing_camera(mut self) -> Self {
        if let Some(r) = self.round() {
            r.normal = None;
        }
        if let Some(Geometry::Flat { plane, .. }) = self.shape.as_mut().map(|s| &mut s.geometry) {
            *plane = None;
        }
        self
    }

    /// Lays text in the plane through its point that `across` and `up` span: its lines run along `across`, and
    /// its letters stand toward `up` (`[1, 0, 0]` and `[0, 0, -1]` lay it on the ground, read from the south).
    /// Directions that don't span a plane leave it facing the camera.
    ///
    /// A block is turned the same way: its width runs along `across`, its height toward `up` and its depth
    /// square to both.
    pub fn along(mut self, across: Vec3, up: Vec3) -> Self {
        let geometry = self.shape.as_mut().map(|s| &mut s.geometry);
        if let Some(Geometry::Block { axes, .. }) = geometry {
            if let Some([a, b]) = Self::plane(across, up) {
                let [u, v, w] = axes.map(len);
                let c = [
                    a[1] * b[2] - a[2] * b[1],
                    a[2] * b[0] - a[0] * b[2],
                    a[0] * b[1] - a[1] * b[0],
                ];
                *axes = [a.map(|x| x * u), b.map(|x| x * v), c.map(|x| x * w)];
            }
            return self;
        }
        let Some(Geometry::Flat { plane, .. }) = self.shape.as_mut().map(|s| &mut s.geometry) else {
            return self;
        };
        if let Some(p) = Self::plane(across, up) {
            *plane = Some(p);
        }
        self
    }

    /// Unit `across`, and `up` made square to it and unit: `None` when they don't span a plane.
    fn plane(across: Vec3, up: Vec3) -> Option<[Vec3; 2]> {
        let l = len(across);
        if !(l > 0.0 && l.is_finite()) {
            return None;
        }
        let a = across.map(|c| c / l);
        let d = a[0] * up[0] + a[1] * up[1] + a[2] * up[2];
        let b = [up[0] - a[0] * d, up[1] - a[1] * d, up[2] - a[2] * d];
        let lb = len(b);
        (lb > 1e-6 * len(up) && lb.is_finite()).then(|| [a, b.map(|c| c / lb)])
    }

    /// Draws the parts of the shape's lines behind solids with `share` of their alpha, as [`Stroke::hidden`] does for
    /// every shape that follows.
    pub fn hidden(mut self, share: f32) -> Self {
        if let Some(stroke) = self.shape.as_mut().and_then(|s| s.stroke.as_mut()) {
            *stroke = stroke.hidden(share);
        }
        self
    }

    /// Narrows a block's top across it by `share` of its width, held to 0 to 1: 0 leaves it a box, 1 draws its
    /// top to a ridge along its depth, a gable roof.
    pub fn taper(mut self, share: f32) -> Self {
        if let Some(Geometry::Block { taper, .. }) = self.shape.as_mut().map(|s| &mut s.geometry)
            && share.is_finite()
        {
            *taper = share.clamp(0.0, 1.0);
        }
        self
    }

    fn placement(&mut self) -> Option<&mut Placement> {
        match &mut self.shape.as_mut()?.geometry {
            Geometry::Model { place, .. } => Some(place),
            _ => None,
        }
    }

    /// Draws a model with its origin at `at`.
    pub fn at(mut self, at: Vec3) -> Self {
        if let Some(p) = self.placement() {
            *p = p.moved(at);
        }
        self
    }

    /// Turns a model `deg` degrees round `axis`, through its origin: counterclockwise looking down the axis toward the
    /// origin, so round `[0.0, 1.0, 0.0]` it turns left seen from above. The light stays where it is, and shades it as
    /// it's turned.
    pub fn turn(mut self, axis: Vec3, deg: f32) -> Self {
        if let Some(p) = self.placement() {
            *p = p.turned(axis, deg);
        }
        self
    }

    /// Stretches a model from its origin by `by` along each of its own axes: `[1.0, 0.0, 1.0]` draws a town flat on the
    /// ground, lit as it is standing up. Nothing is drawn of one stretched by less than 0.
    pub fn stretch(mut self, by: Vec3) -> Self {
        if let Some(p) = self.placement() {
            *p = p.stretched(by);
        }
        self
    }

    /// Places a model by a scene node's transform, in place of where it was: scaled, turned by a quaternion, then moved,
    /// as an engine's own objects are. One that isn't finite leaves it where it was.
    pub fn placed(mut self, by: Transform) -> Self {
        if let Some(p) = self.placement()
            && by.valid()
        {
            let opacity = p.opacity;
            *p = by.into();
            p.opacity = opacity;
        }
        self
    }

    /// Fades a model to `opacity`, from 0 to 1, over what's drawn before it and what's behind it.
    pub fn fade(mut self, opacity: f32) -> Self {
        if let Some(p) = self.placement() {
            p.opacity = opacity.clamp(0.0, 1.0);
        }
        self
    }

    /// Starts an arc or a sector at direction `from` (in its plane; +x unless told otherwise).
    pub fn from(mut self, from: Vec3) -> Self {
        if let Some(r) = self.round()
            && len(from) > 0.0
        {
            r.from = from;
        }
        self
    }
}

impl<'a> Draw3d<'a> {
    /// Fills the shapes that follow with `color`.
    pub fn fill(&mut self, color: Color) -> &mut Self {
        self.fill = Some(color);
        self
    }

    /// Fills nothing from here on.
    pub fn no_fill(&mut self) -> &mut Self {
        self.fill = None;
        self
    }

    /// Strokes the shapes that follow with `stroke`.
    pub fn stroke(&mut self, stroke: Stroke) -> &mut Self {
        self.stroke = Some(stroke);
        self
    }

    /// Strokes nothing from here on.
    pub fn no_stroke(&mut self) -> &mut Self {
        self.stroke = None;
        self
    }

    /// Picks a click on the shapes that follow as `id` ([`View3d::pick`]).
    pub fn pick(&mut self, id: u64) -> &mut Self {
        self.pick = Some(id);
        self
    }

    /// The shapes that follow can't be clicked.
    pub fn no_pick(&mut self) -> &mut Self {
        self.pick = None;
        self
    }

    /// Lights the spheres, capsules and blocks that follow from direction `toward` (from them toward the light, in the
    /// scene's axes): one light, far away, shading each as it turns from it, with a highlight where it faces
    /// both the light and the camera. A zero direction leaves the light as it was.
    pub fn light(&mut self, toward: Vec3) -> &mut Self {
        if len(toward) > 0.0 && toward.iter().all(|v| v.is_finite()) {
            self.light = toward;
        }
        self
    }

    /// Draws the shapes that follow over the scene, whatever in it is in front of them: a gizmo inside what it moves.
    /// They still hide each other by depth, and a click takes them before the scene's.
    pub fn on_top(&mut self) -> &mut Self {
        self.on_top = true;
        self
    }

    /// Draws the shapes that follow in the scene, where what's in front hides them, as they are until
    /// [`Draw3d::on_top`].
    pub fn in_scene(&mut self) -> &mut Self {
        self.on_top = false;
        self
    }

    fn add(&mut self, geometry: Geometry) -> Added<'_> {
        let filled = geometry.has_area();
        let fill = self.fill.filter(|_| filled);
        // A model has colors of its own.
        if fill.is_none() && self.stroke.is_none() && !matches!(geometry, Geometry::Model { .. }) {
            return Added { shape: None };
        }
        self.shapes.push(Shape3d {
            geometry,
            fill,
            stroke: self.stroke,
            pick: self.pick,
            on_top: self.on_top,
        });
        Added {
            shape: self.shapes.last_mut(),
        }
    }

    fn round(center: Vec3, radius: Length, from_deg: f32, sweep_deg: f32) -> Option<Round> {
        let ok =
            center.iter().all(|c| c.is_finite()) && radius.finite() && sweep_deg.is_finite() && from_deg.is_finite();
        let (s, c) = from_deg.to_radians().sin_cos();
        // From +x toward -z: counterclockwise round +y, seen from above.
        ok.then_some(Round {
            center,
            normal: Some([0.0, 1.0, 0.0]),
            radius,
            from: [c, 0.0, -s],
            sweep: sweep_deg.to_radians().clamp(-TURN, TURN),
        })
    }

    /// A straight line from `a` to `b`.
    pub fn segment(&mut self, a: Vec3, b: Vec3) -> Added<'_> {
        self.add(Geometry::Segment([a, b]))
    }

    /// A line through `points` in turn.
    pub fn polyline(&mut self, points: &[Vec3]) -> Added<'_> {
        self.add(Geometry::Polyline {
            points: points.into(),
            closed: false,
        })
    }

    /// A polygon through `points`, closed back to the first: filled, then stroked.
    pub fn polygon(&mut self, points: &[Vec3]) -> Added<'_> {
        self.add(Geometry::Polyline {
            points: points.into(),
            closed: true,
        })
    }

    /// A circle's outline round `center`, in the ground plane unless [`Added::normal`] or
    /// [`Added::facing_camera`] says otherwise.
    pub fn ring(&mut self, center: Vec3, radius: Length) -> Added<'_> {
        match Self::round(center, radius, 0.0, 360.0) {
            Some(r) => self.add(Geometry::Ring(r)),
            None => Added { shape: None },
        }
    }

    /// An arc of a circle round `center`: from `from_deg` degrees (0 along +x) `sweep_deg` degrees
    /// counterclockwise, seen from above.
    pub fn arc(&mut self, center: Vec3, radius: Length, from_deg: f32, sweep_deg: f32) -> Added<'_> {
        match Self::round(center, radius, from_deg, sweep_deg) {
            Some(r) => self.add(Geometry::Ring(r)),
            None => Added { shape: None },
        }
    }

    /// A filled circle round `center`: a dot when its radius is in pixels and it faces the camera
    /// ([`Added::facing_camera`]).
    pub fn disc(&mut self, center: Vec3, radius: Length) -> Added<'_> {
        match Self::round(center, radius, 0.0, 360.0) {
            Some(r) => self.add(Geometry::Disc(r)),
            None => Added { shape: None },
        }
    }

    /// A filled sector of a circle round `center`, from `from_deg` degrees `sweep_deg` degrees round, as
    /// [`Draw3d::arc`] measures them: a radar's sweep.
    pub fn sector(&mut self, center: Vec3, radius: Length, from_deg: f32, sweep_deg: f32) -> Added<'_> {
        match Self::round(center, radius, from_deg, sweep_deg) {
            Some(r) => self.add(Geometry::Disc(r)),
            None => Added { shape: None },
        }
    }

    /// Grid lines `cells[0]` steps of `u` across and `cells[1]` steps of `v` from `origin`. A floor's lines aren't seen
    /// through what stands on it, whatever the stroke says of other lines ([`Stroke::hidden`]): [`Added::hidden`] shows
    /// them there.
    pub fn grid(&mut self, origin: Vec3, u: Vec3, v: Vec3, cells: [u16; 2]) -> Added<'_> {
        self.add(Geometry::Grid { origin, u, v, cells }).hidden(0.0)
    }

    /// A line from `from` to `to` with a head at `to`, `head` long, facing the camera: a gizmo's axis.
    pub fn arrow(&mut self, from: Vec3, to: Vec3, head: Length) -> Added<'_> {
        self.add(Geometry::Arrow { ends: [from, to], head })
    }

    /// A ball round `center`: its fill shaded by the light ([`Draw3d::light`]), its stroke its outline. Drawn
    /// whole or not at all: nothing of one that reaches behind the near plane is drawn.
    pub fn sphere(&mut self, center: Vec3, radius: Length) -> Added<'_> {
        let light = self.light;
        self.add(Geometry::Sphere { center, radius, light })
    }

    /// A rod from `a` to `b` with round ends, `radius` thick: its fill shaded across it by the light, a pill or
    /// a bone of a rig. It's filled only, and drawn whole or not at all, as a sphere is.
    pub fn capsule(&mut self, a: Vec3, b: Vec3, radius: Length) -> Added<'_> {
        let light = self.light;
        self.add(Geometry::Capsule {
            ends: [a, b],
            radius,
            light,
        })
    }

    /// A block round `center`, `size` across (x), high (y) and deep (z) in the scene's units: a building, a
    /// crate, a slab of road. Each face is filled flat, lit by the light, and the stroke outlines the faces in
    /// sight. [`Added::along`] turns it and [`Added::taper`] narrows its top to a roof. Opaque ones are drawn
    /// with depth, as spheres are; it's drawn whole or not at all, as they are. A size that isn't positive and
    /// finite draws nothing.
    pub fn block(&mut self, center: Vec3, size: Vec3) -> Added<'_> {
        if !size.iter().all(|v| *v > 0.0 && v.is_finite()) || !center.iter().all(|v| v.is_finite()) {
            return Added { shape: None };
        }
        let light = self.light;
        let h = size.map(|v| v / 2.0);
        self.add(Geometry::Block {
            center,
            axes: [[h[0], 0.0, 0.0], [0.0, h[1], 0.0], [0.0, 0.0, h[2]]],
            taper: 0.0,
            light,
        })
    }

    /// `mesh`'s triangles, their colors tinted by the fill (as they are with no fill), lit by the light where they have
    /// normals. One with no colors of its own is the fill's color, and with no fill isn't drawn. An opaque one hides what's
    /// behind it, as a block does. It has no stroke.
    pub fn mesh(&mut self, mesh: &Arc<Mesh>) -> Added<'_> {
        let light = self.light;
        // Its colors are what's seen: with no fill to tint them, they're as they are.
        let before = self.fill;
        if before.is_none() && !mesh.colored() {
            return Added { shape: None };
        }
        self.fill = before.or(mesh.colored().then_some(Color::WHITE));
        let shape = self.shapes.len();
        self.add(Geometry::Mesh {
            mesh: mesh.clone(),
            light,
        });
        self.fill = before;
        Added {
            shape: self.shapes.get_mut(shape),
        }
    }

    /// `model`, in the colors it was recorded in: [`Added::at`], [`Added::turn`], [`Added::stretch`] and [`Added::fade`]
    /// place it. Its flat shapes are drawn over the shapes recorded before it and under those after. With a pick id it's
    /// picked whole; without one, its shapes are picked by theirs.
    pub fn model(&mut self, model: &Model3d) -> Added<'_> {
        self.shapes.push(Shape3d {
            geometry: Geometry::Model {
                model: model.clone(),
                place: Placement::HERE,
            },
            fill: None,
            stroke: None,
            pick: self.pick,
            on_top: self.on_top,
        });
        Added {
            shape: self.shapes.last_mut(),
        }
    }

    /// Terrain made of voxels, in its own colors, lit by the light: [`Added::at`], [`Added::turn`], [`Added::stretch`] and
    /// [`Added::fade`] place it as they do a model. Drawn again after an edit, only the chunks the edit touched are made
    /// again.
    pub fn voxels(&mut self, voxels: &Voxels) -> Added<'_> {
        let model = voxels.drawn(self.light);
        self.model(&model)
    }

    /// `text` at `at`, an em `size` long: filled with the fill over an outline of the stroke, half its width showing
    /// round the letters, so a dark one keeps a label readable over anything. Each line centered on
    /// `at`, the first's baseline through it. It faces the camera ([`Added::along`] lays it in a plane), so in
    /// `Px` it's a label the same size at any distance and in `World` a sign in the scene. Recorded without a
    /// text engine ([`View3d::add_with`]), it draws nothing.
    pub fn text(&mut self, at: Vec3, text: &str, size: Length) -> Added<'_> {
        self.flat_text(at, text, size, [0.0; 2])
    }

    /// [`Draw3d::text`] moved `off` ems right and up from `at`.
    fn flat_text(&mut self, at: Vec3, text: &str, size: Length, off: [f32; 2]) -> Added<'_> {
        let Some(path) = self.letters.as_mut().and_then(|l| l.set(text, off)) else {
            return Added { shape: None };
        };
        self.add(Geometry::Flat {
            path,
            at,
            size,
            plane: None,
        })
    }
}
