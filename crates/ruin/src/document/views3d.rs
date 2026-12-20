//! 3D views from code: an element's content box with a camera of its own, where a game or tool draws lines,
//! rings, discs, sectors, grids and arrows each frame (see [`ruin::paint::view3d`]).

use std::sync::Arc;

use crate::layout::Rect;

use crate::paint::view3d::scene::SceneNode;
use crate::paint::view3d::{Camera, Draw3d, Letters, Shape3d, Vec3, View3d};

use crate::document::{Document, NodeId, Translate};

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

/// How many pixels off a line a click on it may land and still pick it.
const PICK_SLOP: f32 = 3.0;

impl Document {
    /// Makes element `node`'s content box a 3D view looking through `camera`, or turns the camera of the view
    /// it is. CSS sizes, clips, transforms and fades the box as any other; what's drawn in it comes from
    /// [`Document::draw3d`]. Nothing is restyled or laid out: the next update repaints the box alone. Returns
    /// whether anything changed (false for a node that isn't an element).
    pub fn set_camera(&mut self, node: NodeId, camera: Camera) -> bool {
        if self.tree.element(node).is_none() {
            return false;
        }
        match self.media.views.get_mut(&node) {
            Some(v) if v.camera == camera => return false,
            Some(v) => Arc::make_mut(v).camera = camera,
            None => {
                self.media.views.insert(node, Arc::new(View3d::new(camera)));
            }
        }
        self.repainted.push(node);
        true
    }

    /// Draws 3D view `node` with `samples` a pixel, or with the document's for `None` (see
    /// [`View3d::set_samples`]). Returns whether it changed; false for a node that isn't a 3D view.
    pub fn set_view_samples3d(&mut self, node: NodeId, samples: Option<u8>) -> bool {
        let Some(view) = self.media.views.get_mut(&node) else {
            return false;
        };
        if view.samples() == samples.map(crate::paint::view3d::held_samples) {
            return false;
        }
        Arc::make_mut(view).set_samples(samples);
        self.repainted.push(node);
        true
    }

    /// Draws the document's 3D views with `samples` a pixel (1, 2, 4 or 8; others as the nearest below), unless a
    /// view says otherwise ([`Document::set_view_samples3d`]). It starts at [`crate::paint::view3d::SAMPLES`].
    pub fn set_samples3d(&mut self, samples: u8) {
        let samples = crate::paint::view3d::held_samples(samples);
        if self.media.samples3d == samples {
            return;
        }
        self.media.samples3d = samples;
        let nodes: Vec<NodeId> = self.media.views.keys().copied().collect();
        self.repainted.extend(nodes);
    }

    /// Records what 3D view `node` draws: what `f` adds replaces what it drew before. A frame that draws the same
    /// as the last repaints nothing. Returns whether it changed; false, with `f` not called, when `node` isn't
    /// a 3D view yet ([`Document::set_camera`] makes it one). In a view with a scene ([`Document::scene3d_mut`]),
    /// what `f` adds is drawn over the scene.
    ///
    /// ```
    /// use ruin::document::view3d::{Camera, Color, Px, Stroke, World};
    /// use ruin::document::Document;
    ///
    /// let mut doc = Document::from_html("radar", "<div id='radar' style='width:200px;height:200px'></div>");
    /// let radar = doc.element_by_id("radar").unwrap();
    /// doc.set_camera(radar, Camera::orbit([0.0; 3], 30.0, 40.0, 1200.0));
    /// doc.draw3d(radar, |d| {
    ///     d.stroke(Stroke::px(1.5).color(Color::from_hex(0x3dd6c6)).dash(Px(5.0), Px(5.0)));
    ///     for km in 1..=3 {
    ///         d.ring([0.0; 3], World(km as f32 * 150.0));
    ///     }
    ///     d.pick(7).fill(Color::WHITE).disc([80.0, 40.0, 0.0], Px(5.0)).facing_camera();
    /// });
    /// ```
    pub fn draw3d(&mut self, node: NodeId, f: impl FnOnce(&mut Draw3d<'_>)) -> bool {
        let Some(view) = self.media.views.get(&node) else {
            return false;
        };
        let mut next = View3d::new(view.camera);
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
            Some(s) => (
                s.font_family.clone(),
                s.font_weight,
                s.font_style == crate::style::computed::FontStyle::Italic,
            ),
            None => (Arc::from([Arc::from("sans-serif")]), 400, false),
        };
        let choice = self.engine.choose(&families, weight, italic);
        Letters::new(&mut self.engine, choice)
    }

    /// Sets what 3D view `node` draws to `shapes`, recorded elsewhere ([`View3d::record`] and [`View3d::add`]),
    /// as [`Document::draw3d`] does. In a view with a scene ([`Document::scene3d_mut`]) they're drawn over the
    /// scene. Returns whether it changed; false when `node` isn't a 3D view.
    pub fn set_shapes3d(&mut self, node: NodeId, shapes: Vec<Shape3d>) -> bool {
        if !self.media.views.contains_key(&node) {
            return false;
        }
        self.set_shapes_or_overlay(node, shapes)
    }

    /// Stops element `node` being a 3D view: its content box draws nothing again. Returns whether it was one.
    pub fn remove_view3d(&mut self, node: NodeId) -> bool {
        self.scenes.remove(&node);
        if self.media.views.remove(&node).is_none() {
            return false;
        }
        self.repainted.push(node);
        true
    }

    /// What 3D view `node` draws: its camera and its shapes.
    pub fn view3d(&self, node: NodeId) -> Option<&View3d> {
        self.media.views.get(&node).map(|v| &**v)
    }

    /// The elements that are 3D views ([`Document::set_camera`]), in no particular order.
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

    /// Pins element `label` to scene point `point` of 3D view `view`: each update moves it, with a translate
    /// ([`Document::set_offset`]), so that its `anchor` (shares of its border box's width and height: (0.5, 1.0)
    /// is the middle of its bottom edge) is where the point is seen through the view's camera. A name over a
    /// contact, a marker on a map or a tooltip at a gizmo's tip is markup, styled and hit as any other, that
    /// follows the scene as the camera turns. The label should be an absolutely positioned child of the view,
    /// with no transforms of its own. A point the camera can't see (behind its near plane) puts the label just
    /// off the view's top left corner, where `overflow: clip` on the view hides it, as it does labels whose points
    /// are seen outside the box. Returns whether the pin changed.
    pub fn pin3d(&mut self, label: NodeId, view: NodeId, point: Vec3, anchor: (f32, f32)) -> bool {
        if self.tree.element(label).is_none() || self.tree.element(view).is_none() {
            return false;
        }
        let pin = Pin {
            view,
            node: None,
            point,
            anchor,
        };
        self.pins.insert(label, pin) != Some(pin)
    }

    /// Pins element `label` to scene node `node` of 3D view `view`, as [`Document::pin3d`] pins one to a point:
    /// to `point` in the node's own space, so it follows the node as the node and its groups move. While the
    /// node isn't in the scene, the label is hidden as one whose point is behind the camera is. Returns whether
    /// the pin changed.
    pub fn pin3d_to(&mut self, label: NodeId, view: NodeId, node: SceneNode, point: Vec3, anchor: (f32, f32)) -> bool {
        if self.tree.element(label).is_none() || self.tree.element(view).is_none() {
            return false;
        }
        let pin = Pin {
            view,
            node: Some(node),
            point,
            anchor,
        };
        self.pins.insert(label, pin) != Some(pin)
    }

    /// Unpins `label` ([`Document::pin3d`]), putting it back where it's laid out. Returns whether it was pinned.
    pub fn unpin3d(&mut self, label: NodeId) -> bool {
        if self.pins.remove(&label).is_none() {
            return false;
        }
        self.set_offset(label, None);
        true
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
        }
        let mut moved = false;
        for (label, offset) in moves {
            moved |= self.set_offset(label, Some(offset));
        }
        moved
    }
}
