//! 3D views from code: an element's content box with a camera of its own, where a game or tool draws lines,
//! rings, discs, sectors, grids and arrows each frame (see [`sprig_paint::view3d`]).

use std::sync::Arc;

use sprig_layout::Rect;
use sprig_paint::view3d::{Camera, Draw3d, View3d};

use crate::{Document, NodeId};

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

    /// Records what 3D view `node` draws: what `f` adds replaces what it drew before. A frame that draws the same
    /// as the last repaints nothing. Returns whether it changed; false, with `f` not called, when `node` isn't
    /// a 3D view yet ([`Document::set_camera`] makes it one).
    ///
    /// ```
    /// use sprig_document::view3d::{Camera, Color, Px, Stroke, World};
    /// use sprig_document::Document;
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
        next.record(f);
        if next == **view {
            return false;
        }
        self.media.views.insert(node, Arc::new(next));
        self.repainted.push(node);
        true
    }

    /// Stops element `node` being a 3D view: its content box draws nothing again. Returns whether it was one.
    pub fn remove_view3d(&mut self, node: NodeId) -> bool {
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

    /// Where scene point `point` falls in 3D view `node`, in the box's own coordinates (from its border box's
    /// top left corner, as [`Document::point_in`] gives them): where to put a label that follows it, absolutely
    /// positioned in the box. `None` behind the camera's near plane, or for a node that isn't a laid out view.
    pub fn project3d(&self, node: NodeId, point: sprig_paint::view3d::Vec3) -> Option<(f32, f32)> {
        let view = self.media.views.get(&node)?;
        let (frame, _) = self.current.as_ref()?;
        let b = frame.layout.box_of(node)?;
        let content = Rect::new(0.0, 0.0, b.rect.w, b.rect.h).inset(b.border).inset(b.padding);
        view.project(content, point).map(|[x, y]| (x, y))
    }

    /// The pick id of the shape of 3D view `node` under page point (`x`, `y`), the one drawn last of those
    /// recorded with an id ([`Draw3d::pick`]): a point in its fill, or within a few pixels of its line. The
    /// point is taken through what the view is drawn through, as [`Document::point_in`] takes it, so what's
    /// clicked is what's seen. A press's or a drag's point ([`crate::EventKind::Press`]) asks it which part of
    /// a gizmo or which contact on a radar was pressed.
    pub fn pick3d(&self, node: NodeId, x: f32, y: f32) -> Option<u64> {
        let view = self.media.views.get(&node)?;
        let (frame, _) = self.current.as_ref()?;
        let b = frame.layout.box_of(node)?;
        let (px, py) = self.point_in(node, x, y)?;
        let content = Rect::new(0.0, 0.0, b.rect.w, b.rect.h).inset(b.border).inset(b.padding);
        view.pick(content, [px, py], PICK_SLOP)
    }
}
