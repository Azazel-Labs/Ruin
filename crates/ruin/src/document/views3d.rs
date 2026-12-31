//! 3D views from code: an element's content box with a camera of its own, where a game or tool draws lines,
//! rings, discs, sectors, grids and arrows each frame (see [`ruin::paint::view3d`]).

use crate::Change;
use crate::style::computed::FontStyle;
use ruin_css::sort::Sort as _;
use std::sync::Arc;

use crate::layout::{LayoutResult, Rect};

use crate::paint::view3d::gizmo::GizmoInput;
#[cfg(doc)]
use crate::paint::view3d::gizmo::Gizmos;
use crate::paint::view3d::piece::Pieces;
use crate::paint::view3d::scene::SceneNode;
use crate::paint::view3d::{Camera, Draw3d, Fit, Letters, Shape3d, Vec3, View3d};

use crate::document::focus::ButtonTurn;
use crate::document::{Document, NodeId, PointerKind, Translate, User};

/// A label pinned to a point in a 3D view.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Pin {
    pub view: NodeId,
    /// The scene node it follows, `point` in the node's own space; `None` for a point of the view's.
    pub node: Option<SceneNode>,
    pub point: Vec3,
    /// Which point of the label's border box goes there, as shares of its width and height.
    pub anchor: (f32, f32),
}

/// How a pinned label makes room among the others: see [`Document::rank_pin3d`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct PinRank {
    pub rank: i32,
    pub room: f32,
}

/// The custom state of a label that has no room.
const CROWDED: &str = "crowded";
/// How much more room than it needs a crowded label waits for, in pixels: so one at the edge of its room doesn't
/// come and go as the camera moves.
const RETURN: f32 = 5.0;

/// What a 3D view's camera keeps in view.
#[derive(Clone, Debug)]
pub(crate) struct Fitted {
    /// The camera the app set: the way it looks.
    aim: Camera,
    fit: Fit,
    /// What the view's camera was last placed for: the content box's size and the shapes drawn. `None` when it's
    /// to be placed again whatever they are.
    placed: Option<([f32; 2], Arc<Pieces>)>,
}

impl Fitted {
    /// Has the camera placed again if it keeps a node of the view's scene, which changed.
    pub(crate) fn scene_changed(&mut self) {
        if self.fit.kept_node().is_some() {
            self.placed = None;
        }
    }
}

/// How many pixels off a line a click on it may land and still pick it.
const PICK_SLOP: f32 = 3.0;
/// How many pixels off a gizmo's handle a finger still takes it.
const TOUCH_REACH: f32 = 16.0;

impl Document {
    /// Makes element `node`'s content box a 3D view looking through `camera`, or turns the camera of the view
    /// it is. CSS sizes, clips, transforms and fades the box as any other; what's drawn in it comes from
    /// [`Document::draw3d`]. Nothing is restyled or laid out: the next update repaints the box alone. Fails
    /// for a node that isn't an element. In a view that keeps something in view
    /// ([`Document::fit_camera3d`]), `camera` is the way to look at it: the distance is worked out.
    pub fn set_camera3d(&mut self, node: NodeId, camera: Camera) -> Change {
        if self.tree.element(node).is_none() {
            return Change::Failed(self.why_not(node));
        }
        if let Some(f) = self.fits.get_mut(&node) {
            if f.aim == camera {
                return Change::Unchanged;
            }
            f.aim = camera;
            f.placed = None;
            self.fit_view(node);
            return Change::Changed;
        }
        match self.media.views.get_mut(&node) {
            Some(v) if v.camera == camera => return Change::Unchanged,
            Some(v) => Arc::make_mut(v).camera = camera,
            None => {
                self.media.views.insert(node, Arc::new(View3d::new(camera)));
            }
        }
        self.repainted.push(node);
        Change::Changed
    }

    /// Keeps what `fit` names in 3D view `node`: all it draws ([`Fit::scene`]), a node of its scene
    /// ([`Fit::node`]), a ball, a box, points or any shape. The camera set with [`Document::set_camera3d`] gives the
    /// way it looks (its turn, field of view and `up`); how far off it is and where it's aimed are worked out so
    /// what's kept fills the box, whole, inside a margin, and again whenever the box's size, what's kept or the
    /// way it looks changes. [`Document::view3d`] has the camera as it was placed: at once in a view already laid
    /// out, else at the next update. Fails when `node` isn't a 3D view.
    ///
    /// ```
    /// use ruin::document::view3d::{Camera, Color, Fit, World};
    /// use ruin::document::{Document, Viewport};
    ///
    /// let mut doc = Document::from_html("model", "<div id='stage' style='width:300px;height:200px'></div>");
    /// let stage = doc.element_by_id("stage").unwrap();
    /// // From 30° round and 20° up; any distance will do.
    /// doc.set_camera3d(stage, Camera::orbit([0.0; 3], 30.0, 20.0, 1.0));
    /// doc.fit_camera3d(stage, Fit::scene());
    /// doc.draw3d(stage, |d| {
    ///     d.no_stroke().fill(Color::WHITE);
    ///     d.sphere([-40.0, 0.0, 0.0], World(5.0));
    ///     d.sphere([40.0, 0.0, 0.0], World(5.0));
    /// });
    /// doc.update(Viewport { width: 300.0, height: 200.0, auto_height: false });
    /// let (x, _) = doc.project3d(stage, [-40.0, 0.0, 0.0]).unwrap();
    /// assert!(x > 0.0);
    /// ```
    pub fn fit_camera3d(&mut self, node: NodeId, fit: Fit) -> Change {
        let Some(camera) = self.media.views.get(&node).map(|v| v.camera) else {
            return Change::Failed(self.why_not(node));
        };
        match self.fits.get_mut(&node) {
            Some(f) if f.fit == fit => return Change::Unchanged,
            Some(f) => {
                f.fit = fit;
                f.placed = None;
            }
            None => {
                let fitted = Fitted {
                    aim: camera,
                    fit,
                    placed: None,
                };
                self.fits.insert(node, fitted);
            }
        }
        self.fit_view(node);
        Change::Changed
    }

    /// Leaves 3D view `node`'s camera where it is from here on, for [`Document::set_camera3d`] to place.
    /// [`Change::Unchanged`] when it wasn't keeping anything in view ([`Document::fit_camera3d`]).
    pub fn unfit_camera3d(&mut self, node: NodeId) -> Change {
        Change::when(self.fits.remove(&node).is_some())
    }

    /// What 3D view `node`'s camera keeps in view, if anything ([`Document::fit_camera3d`]).
    pub fn camera_fit3d(&self, node: NodeId) -> Option<&Fit> {
        self.fits.get(&node).map(|f| &f.fit)
    }

    /// The size of `node`'s content box in the live frame, if it's laid out.
    fn content_size(layout: &LayoutResult, node: NodeId) -> Option<[f32; 2]> {
        let b = layout.box_of(node)?;
        let r = Rect::new(0.0, 0.0, b.rect.w, b.rect.h).inset(b.border).inset(b.padding);
        Some([r.w, r.h])
    }

    /// Places the camera of view `node` for what it keeps in the live frame's layout; before the first, it's left
    /// as the app set it.
    fn fit_view(&mut self, node: NodeId) -> bool {
        let size = self
            .current
            .as_ref()
            .and_then(|(f, _)| Self::content_size(&f.layout, node));
        self.fit_to(node, size)
    }

    /// Places every camera that keeps something in view, in the live frame's layout. Returns whether any moved.
    pub(crate) fn sync_fits(&mut self) -> bool {
        if self.fits.is_empty() {
            return false;
        }
        let nodes: Vec<NodeId> = self.fits.keys().copied().collect();
        nodes.into_iter().fold(false, |moved, n| self.fit_view(n) | moved)
    }

    /// Places them in `layout`, as [`Document::sync_fits`] does in the live frame's.
    pub(crate) fn fit_views(&mut self, layout: &LayoutResult) -> bool {
        if self.fits.is_empty() {
            return false;
        }
        let nodes: Vec<NodeId> = self.fits.keys().copied().collect();
        nodes
            .into_iter()
            .fold(false, |moved, n| self.fit_to(n, Self::content_size(layout, n)) | moved)
    }

    /// Places the camera of view `node` for what it keeps in a content box of `size`. Returns whether it moved.
    fn fit_to(&mut self, node: NodeId, size: Option<[f32; 2]>) -> bool {
        let (Some(f), Some(view)) = (self.fits.get(&node), self.media.views.get(&node)) else {
            return false;
        };
        let (aim, view) = (f.aim, view.clone());
        let camera = match size {
            None => aim,
            Some(size) => {
                let pieces = view.pieces();
                if f.placed
                    .as_ref()
                    .is_some_and(|(s, p)| *s == size && Arc::ptr_eq(p, &pieces))
                {
                    return false;
                }
                profiling::scope!("ruin fit 3D camera");
                let fit = f.fit.clone();
                let camera = match fit.kept_node() {
                    Some(n) => aim.fitted(size, &fit, &self.shapes_of(node, n)),
                    None => aim.fitted(size, &fit, view.shapes()),
                };
                if let Some(f) = self.fits.get_mut(&node) {
                    f.placed = Some((size, pieces));
                }
                camera
            }
        };
        if view.camera == camera {
            return false;
        }
        // Let go of it first, so it's changed in place unless a frame holds it.
        drop(view);
        if let Some(v) = self.media.views.get_mut(&node) {
            Arc::make_mut(v).camera = camera;
        }
        self.repainted.push(node);
        true
    }

    /// Draws 3D view `node` with `samples` a pixel, or with the document's for `None` (see
    /// [`View3d::set_samples`]). Fails for a node that isn't a 3D view.
    pub fn set_view_samples3d(&mut self, node: NodeId, samples: Option<u8>) -> Change {
        let Some(view) = self.media.views.get_mut(&node) else {
            return Change::Failed(self.why_not(node));
        };
        if view.samples() == samples.map(crate::paint::view3d::held_samples) {
            return Change::Unchanged;
        }
        Arc::make_mut(view).set_samples(samples);
        self.repainted.push(node);
        Change::Changed
    }

    /// Draws the document's 3D views with `samples` a pixel (1, 2, 4 or 8; others as the nearest below), unless a
    /// view says otherwise ([`Document::set_view_samples3d`]). It starts at [`crate::paint::view3d::SAMPLES`].
    pub fn set_samples3d(&mut self, samples: u8) -> Change {
        let samples = crate::paint::view3d::held_samples(samples);
        if self.media.samples3d == samples {
            return Change::Unchanged;
        }
        self.media.samples3d = samples;
        let nodes: Vec<NodeId> = self.media.views.keys().copied().collect();
        self.repainted.extend(nodes);
        Change::Changed
    }

    /// Records what 3D view `node` draws: what `f` adds replaces what it drew before. A frame that draws the same
    /// as the last repaints nothing, and is [`Change::Unchanged`]. Fails, with `f` not called, when `node` isn't
    /// a 3D view yet ([`Document::set_camera3d`] makes it one). In a view with a scene ([`Document::scene3d_mut`]),
    /// what `f` adds is drawn over the scene.
    ///
    /// ```
    /// use ruin::document::view3d::{Camera, Color, Px, Stroke, World};
    /// use ruin::document::Document;
    ///
    /// let mut doc = Document::from_html("radar", "<div id='radar' style='width:200px;height:200px'></div>");
    /// let radar = doc.element_by_id("radar").unwrap();
    /// doc.set_camera3d(radar, Camera::orbit([0.0; 3], 30.0, 40.0, 1200.0));
    /// doc.draw3d(radar, |d| {
    ///     d.stroke(Stroke::px(1.5).color(Color::from_hex(0x3dd6c6)).dash(Px(5.0), Px(5.0)));
    ///     for km in 1..=3 {
    ///         d.ring([0.0; 3], World(km as f32 * 150.0));
    ///     }
    ///     d.pick(7).fill(Color::WHITE).disc([80.0, 40.0, 0.0], Px(5.0)).facing_camera();
    /// });
    /// ```
    pub fn draw3d(&mut self, node: NodeId, f: impl FnOnce(&mut Draw3d<'_>)) -> Change {
        let Some(view) = self.media.views.get_mut(&node) else {
            return Change::Failed(self.why_not(node));
        };
        let mut next = View3d::new(view.camera);
        // A view that's being drawn elsewhere too keeps its room.
        if let Some(view) = Arc::get_mut(view) {
            *next.shapes_mut() = view.room();
        }
        next.add_with(Some(self.letters3d(node)), f);
        self.set_shapes3d(node, next.into_shapes())
    }

    /// What [`Document::set_shapes3d`] gives a view: the shapes it draws, or, for a view with a scene, the
    /// shapes the app draws over it.
    fn set_shapes_or_overlay(&mut self, node: NodeId, shapes: Vec<Shape3d>) -> bool {
        if let Some(slot) = self.scenes.get_mut(&node) {
            if slot.overlay == shapes {
                return false;
            }
            slot.overlay = shapes;
            slot.dirty = true;
            return true;
        }
        let Some(view) = self.media.views.get_mut(&node) else {
            return false;
        };
        if view.shapes() == shapes {
            if let Some(view) = Arc::get_mut(view) {
                view.keep_room(shapes);
            }
            return false;
        }
        Arc::make_mut(view).set_shapes(shapes);
        self.repainted.push(node);
        true
    }

    /// What text in 3D view `node` is set with ([`Draw3d::text`]): the document's text engine, in the font of the
    /// element `node` (sans-serif before it's styled), for shapes recorded with [`View3d::add_with`].
    pub fn letters3d(&mut self, node: NodeId) -> Letters<'_> {
        let (families, weight, italic) = match self.current().and_then(|f| f.styles.get(node)) {
            Some(s) => (s.font_family.clone(), s.font_weight, s.font_style != FontStyle::Normal),
            None => (Arc::from([Arc::from("sans-serif")]), 400, false),
        };
        let choice = self.engine.choose(&families, weight, FontStyle::when(italic));
        Letters::new(&mut self.engine, choice)
    }

    /// Sets what 3D view `node` draws to `shapes`, recorded elsewhere ([`View3d::record`] and [`View3d::add`]),
    /// as [`Document::draw3d`] does. In a view with a scene ([`Document::scene3d_mut`]) they're drawn over the
    /// scene. Fails when `node` isn't a 3D view.
    pub fn set_shapes3d(&mut self, node: NodeId, shapes: Vec<Shape3d>) -> Change {
        if !self.media.views.contains_key(&node) {
            return Change::Failed(self.why_not(node));
        }
        self.input.turns_drawn.insert(node, self.input.turns);
        Change::when(self.set_shapes_or_overlay(node, shapes))
    }

    /// Stops element `node` being a 3D view: its content box draws nothing again. [`Change::Unchanged`] when it
    /// wasn't one.
    pub fn remove_view3d(&mut self, node: NodeId) -> Change {
        self.scenes.remove(&node);
        self.fits.remove(&node);
        self.orbits.retain(|(n, _), _| *n != node);
        self.input.turns_drawn.remove(&node);
        if self.media.views.remove(&node).is_none() {
            return Change::Unchanged;
        }
        self.repainted.push(node);
        Change::Changed
    }

    /// What 3D view `node` draws: its camera and its shapes.
    pub fn view3d(&self, node: NodeId) -> Option<&View3d> {
        self.media.views.get(&node).map(|v| &**v)
    }

    /// What tells 3D view `node` from a page's other textures while it's drawn: the key of its texture
    /// ([`crate::render::TextureInfo::key`]) and of its pass ([`crate::render::Pass3d::key`]), for a host that lays it
    /// over a scene of its own. What it draws on top is a view of its own there, with another key.
    pub fn view3d_key(&self, node: NodeId) -> u64 {
        crate::paint::view3d::key_of(node)
    }

    /// The elements that are 3D views ([`Document::set_camera3d`]), in no particular order.
    pub fn views3d(&self) -> impl Iterator<Item = NodeId> + '_ {
        self.media.views.keys().copied()
    }

    /// Where scene point `point` falls in 3D view `node`, in the box's own coordinates (from its border box's
    /// top left corner, as [`Document::point_in`] gives them): where to put a label that follows it, absolutely
    /// positioned in the box. `None` behind the camera's near plane, or for a node that isn't a laid out view.
    pub fn project3d(&self, node: NodeId, point: Vec3) -> Option<(f32, f32)> {
        let view = self.media.views.get(&node)?;
        let (frame, _) = self.current.as_ref()?;
        let b = frame.layout.box_of(node)?;
        let content = Rect::new(0.0, 0.0, b.rect.w, b.rect.h).inset(b.border).inset(b.padding);
        view.project(content, point).map(|[x, y]| (x, y))
    }

    /// The pick id of the shape of 3D view `node` under page point (`x`, `y`), the one drawn last of those
    /// recorded with an id ([`Draw3d::pick`]): a point in its fill, or within a few pixels of its line. The
    /// point is taken through what the view is drawn through, as [`Document::point_in`] takes it, so what's
    /// clicked is what's seen. A press's or a drag's point ([`crate::document::EventKind::Press`]) asks it which part of
    /// a gizmo or which contact on a radar was pressed.
    pub fn pick3d(&self, node: NodeId, x: f32, y: f32) -> Option<u64> {
        let view = self.media.views.get(&node)?;
        let (frame, _) = self.current.as_ref()?;
        let b = frame.layout.box_of(node)?;
        let (px, py) = self.point_in(node, x, y)?;
        let content = Rect::new(0.0, 0.0, b.rect.w, b.rect.h).inset(b.border).inset(b.padding);
        view.pick(content, [px, py], PICK_SLOP)
    }

    /// The ray of 3D view `node` under page point (`x`, `y`): the camera's eye, and the way from it through the point, a
    /// unit long. It's what a pointer is over where [`Document::pick3d`] has no shape to name: where on the ground a
    /// click lands ([`crate::view3d::Voxels::hit`]), or where a drag crosses a plane. The point is taken as `pick3d`
    /// takes it. `None` for a node that isn't a laid out view.
    pub fn ray3d(&self, node: NodeId, x: f32, y: f32) -> Option<[Vec3; 2]> {
        let view = self.media.views.get(&node)?;
        let (frame, _) = self.current.as_ref()?;
        let b = frame.layout.box_of(node)?;
        let (px, py) = self.point_in(node, x, y)?;
        let content = Rect::new(0.0, 0.0, b.rect.w, b.rect.h).inset(b.border).inset(b.padding);
        view.ray(content, [px, py])
    }

    /// What `user`'s pointer is doing in 3D view `node`, for the gizmos drawn in it ([`Gizmos::frame`]): where it is in
    /// the view, whether it's pressed, and whether Ctrl (steps) and Shift (fine movement) are held. The pointer is in the
    /// view while the view itself is what it's over, not a button on it, and from a press on the view until it's let go.
    /// It also has where the button went down and came up since the view was last drawn, so that a drag begins and ends
    /// there however far the pointer went on before the frame. `None` for a node that isn't a laid out view.
    pub fn gizmo_input(&self, node: NodeId, user: User) -> Option<GizmoInput> {
        let view = self.media.views.get(&node)?;
        let (frame, _) = self.current.as_ref()?;
        let b = frame.layout.box_of(node)?;
        let content = Rect::new(0.0, 0.0, b.rect.w, b.rect.h).inset(b.border).inset(b.padding);
        let ui = &self.users[user.index()];
        let over = if ui.button_down {
            ui.press_target
        } else {
            self.hovered(user)
        };
        let place = |(x, y): (f32, f32)| {
            let (x, y) = self.point_in(node, x, y)?;
            Some([x - content.x, y - content.y])
        };
        let drawn = self.input.turns_drawn.get(&node).copied().unwrap_or(0);
        let since = |turn: Option<ButtonTurn>| turn.filter(|t| t.count > drawn);
        let mods = self.modifiers(user);
        let mut input = GizmoInput::new(view.camera, [content.w, content.h]);
        if self.pointer(user).is_some_and(|p| p.kind == PointerKind::Touch) {
            input.reach = TOUCH_REACH;
        }
        Some(GizmoInput {
            at: ui.pointer.filter(|_| over == Some(node)).and_then(place),
            down: ui.button_down,
            pressed_at: (since(ui.went_down).filter(|t| t.on == Some(node))).and_then(|t| place(t.at)),
            released_at: since(ui.came_up).and_then(|t| place(t.at)),
            // Command does what Ctrl does, as on a Mac.
            step_key: mods.ctrl || mods.meta,
            fine: mods.shift,
            from_middle: mods.alt,
            ..input
        })
    }

    /// Pins element `label` to scene point `point` of 3D view `view`: each update moves it, with a translate
    /// ([`Document::set_offset`]), so that its `anchor` (shares of its border box's width and height: (0.5, 1.0)
    /// is the middle of its bottom edge) is where the point is seen through the view's camera. A name over a
    /// contact, a marker on a map or a tooltip at a gizmo's tip is markup, styled and hit as any other, that
    /// follows the scene as the camera turns. The label should be an absolutely positioned child of the view,
    /// with no transforms of its own. A point the camera can't see (behind its near plane) puts the label just
    /// off the view's top left corner, where `overflow: clip` on the view hides it, as it does labels whose points
    /// are seen outside the box. Fails when `label` or `view` isn't an element.
    pub fn pin3d(&mut self, label: NodeId, view: NodeId, point: Vec3, anchor: (f32, f32)) -> Change {
        if let Some(why) = self.no_pin(label, view) {
            return Change::Failed(why);
        }
        let pin = Pin {
            view,
            node: None,
            point,
            anchor,
        };
        Change::when(self.pins.insert(label, pin) != Some(pin))
    }

    /// Has pinned label `label` make room for the others pinned in its view, as the names on a map do: it's
    /// `:state(crowded)` while its box, with `room` pixels more on every side, is over that of a label with a
    /// higher `rank` that's shown (of two the same, the one pinned with the lower node goes first). The page's CSS
    /// says what that does, and can ease it:
    ///
    /// ```css
    /// .name { transition: opacity 200ms }
    /// .name:state(crowded) { opacity: 0; pointer-events: none }
    /// ```
    ///
    /// Labels without a rank take no part, and nor do ones that aren't laid out (`display: none`) or are out of the
    /// view. `None` takes the rank away. Fails when `label` isn't an element.
    pub fn rank_pin3d(&mut self, label: NodeId, rank: Option<i32>, room: f32) -> Change {
        if self.tree.element(label).is_none() {
            return Change::Failed(self.why_not(label));
        }
        let rank = rank.map(|rank| PinRank {
            rank,
            room: if room.is_finite() { room } else { 0.0 },
        });
        Change::when(match rank {
            Some(r) => self.pin_ranks.insert(label, r) != Some(r),
            None => {
                self.set_custom_state(label, CROWDED, false);
                self.pin_ranks.remove(&label).is_some()
            }
        })
    }

    /// Pins element `label` to scene node `node` of 3D view `view`, as [`Document::pin3d`] pins one to a point:
    /// to `point` in the node's own space, so it follows the node as the node and its groups move. While the
    /// node isn't in the scene, the label is hidden as one whose point is behind the camera is. Fails when
    /// `label` or `view` isn't an element.
    pub fn pin3d_to(
        &mut self,
        label: NodeId,
        view: NodeId,
        node: SceneNode,
        point: Vec3,
        anchor: (f32, f32),
    ) -> Change {
        if let Some(why) = self.no_pin(label, view) {
            return Change::Failed(why);
        }
        let pin = Pin {
            view,
            node: Some(node),
            point,
            anchor,
        };
        Change::when(self.pins.insert(label, pin) != Some(pin))
    }

    /// Unpins `label` ([`Document::pin3d`]), putting it back where it's laid out. [`Change::Unchanged`] when it
    /// wasn't pinned.
    pub fn unpin3d(&mut self, label: NodeId) -> Change {
        if self.pins.remove(&label).is_none() {
            return Change::Unchanged;
        }
        self.set_offset(label, None);
        Change::Changed
    }

    /// Why `label` can't be pinned in `view`, if it can't.
    fn no_pin(&self, label: NodeId, view: NodeId) -> Option<crate::SetError> {
        [label, view]
            .into_iter()
            .find(|&n| self.tree.element(n).is_none())
            .map(|n| self.why_not(n))
    }

    /// Moves each pinned label where its point is seen; returns whether any moved.
    pub(crate) fn place_pins(&mut self) -> bool {
        if self.pins.is_empty() {
            return false;
        }
        let Some((frame, _)) = self.current.as_ref() else {
            return false;
        };
        let mut moves = Vec::with_capacity(self.pins.len());
        // The labels with ranks that are in sight: their boxes on the page.
        let mut ranked: Vec<(NodeId, NodeId, PinRank, Rect)> = Vec::new();
        for (&label, pin) in &self.pins {
            let (Some(v), Some(l), Some(view)) = (
                frame.layout.box_of(pin.view),
                frame.layout.box_of(label),
                self.media.views.get(&pin.view),
            ) else {
                continue;
            };
            let content = Rect::new(0.0, 0.0, v.rect.w, v.rect.h).inset(v.border).inset(v.padding);
            let point = match pin.node {
                Some(n) => self
                    .scenes
                    .get(&pin.view)
                    .and_then(|s| s.scene.world_point(n, pin.point)),
                None => Some(pin.point),
            };
            let (to, anchor) = match point.and_then(|p| view.project(content, p)) {
                Some([x, y]) => ((v.rect.x + x, v.rect.y + y), pin.anchor),
                // Its bottom right corner a pixel above and left of the view's.
                None => ((v.rect.x - 1.0, v.rect.y - 1.0), (1.0, 1.0)),
            };
            let offset = Translate {
                x: to.0 - l.rect.x,
                y: to.1 - l.rect.y,
                x_percent: -100.0 * anchor.0,
                y_percent: -100.0 * anchor.1,
            };
            moves.push((label, offset));
            if let Some(&rank) = self.pin_ranks.get(&label) {
                let at = Rect::new(
                    to.0 - l.rect.w * anchor.0,
                    to.1 - l.rect.h * anchor.1,
                    l.rect.w,
                    l.rect.h,
                );
                if overlap(at, v.rect, 0.0) {
                    ranked.push((label, pin.view, rank, at));
                }
            }
        }
        let mut moved = self.make_room(ranked);
        for (label, offset) in moves {
            moved |= self.set_offset(label, Some(offset)).changed();
        }
        moved
    }

    /// Marks the labels of `ranked` (each with its view, its rank and its box) that have no room. Whether that
    /// changed any.
    fn make_room(&mut self, mut ranked: Vec<(NodeId, NodeId, PinRank, Rect)>) -> bool {
        ranked.order_by_key(|&(label, view, rank, _)| (view, std::cmp::Reverse(rank.rank), label));
        let mut shown: Vec<(NodeId, Rect)> = Vec::with_capacity(ranked.len());
        let mut changed = false;
        for (label, view, rank, at) in ranked {
            let more = if self.has_custom_state(label, CROWDED) {
                RETURN
            } else {
                0.0
            };
            let crowded = (shown.iter().rev())
                .take_while(|s| s.0 == view)
                .any(|s| overlap(at, s.1, rank.room + more));
            if !crowded {
                shown.push((view, at));
            }
            changed |= self.set_custom_state(label, CROWDED, crowded).changed();
        }
        changed
    }
}

/// Whether `a`, with `room` more on every side, is over `b`.
fn overlap(a: Rect, b: Rect, room: f32) -> bool {
    a.x - room < b.x + b.w && b.x < a.x + a.w + room && a.y - room < b.y + b.h && b.y < a.y + a.h + room
}
