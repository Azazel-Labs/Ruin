//! Scenes in 3D views: a tree of nodes kept between frames ([`Scene`]), drawn into its view at each update it
//! changed, its `var()`s reading the custom properties of the view's element.

use std::sync::Arc;

use crate::paint::view3d::scene::{Scene, SceneNode, parse_color};
use crate::paint::view3d::{Color, Shape3d, View3d};

use crate::document::{Document, NodeId};

/// A view's scene, and what it was last drawn with.
#[derive(Default)]
pub(crate) struct SceneSlot {
    pub scene: Scene,
    /// What the app draws over it ([`Document::draw3d`]).
    pub overlay: Vec<Shape3d>,
    /// Whether it changed since it was last drawn.
    pub dirty: bool,
    /// The custom properties it read when it was last drawn, and what they were.
    pub vars: Vec<(Arc<str>, Option<Color>)>,
    /// Users' presses on its nodes.
    pub presses: Vec<crate::document::scene_input::ScenePress>,
}

impl Document {
    /// The scene 3D view `node` shows, if it has one.
    pub fn scene3d(&self, node: NodeId) -> Option<&Scene> {
        self.scenes.get(&node).map(|s| &s.scene)
    }

    /// The scene element `node` shows as a 3D view, to change, made empty the first time it's asked for: nodes
    /// kept from frame to frame, with their own transforms, names, classes and looks, where [`Document::draw3d`]
    /// draws a view again each frame. What `draw3d` draws in a view with a scene is drawn over it. The scene is
    /// drawn into the view at the next update, and again at each update after it changed or the custom
    /// properties its `var()`s read did; the view needs a camera ([`Document::set_camera`]). `None` for a node
    /// that isn't an element.
    ///
    /// ```
    /// use ruin::document::view3d::scene::{Shape, Transform};
    /// use ruin::document::view3d::{Camera, World};
    /// use ruin::document::Document;
    ///
    /// let mut doc = Document::from_html("orrery", "<div id='sky' style='width:200px;height:200px;--sun:gold'></div>");
    /// let sky = doc.element_by_id("sky").unwrap();
    /// doc.set_camera(sky, Camera::orbit([0.0; 3], 30.0, 20.0, 12.0));
    /// let scene = doc.scene3d_mut(sky).unwrap();
    /// let sun = scene.add(Shape::sphere([0.0; 3], World(1.0)));
    /// scene.set_property(sun, "fill", "var(--sun)").unwrap();
    /// let orbit = scene.add(Shape::group());
    /// scene.set_transform(orbit, Transform::IDENTITY.rotate([0.0, 1.0, 0.0], 40.0));
    /// let earth = scene.add_to(orbit, Shape::sphere([4.0, 0.0, 0.0], World(0.4))).unwrap();
    /// scene.set_name(earth, Some("earth"));
    /// scene.set_property(earth, "fill", "steelblue").unwrap();
    /// ```
    pub fn scene3d_mut(&mut self, node: NodeId) -> Option<&mut Scene> {
        self.tree.element(node)?;
        let slot = self.scenes.entry(node).or_default();
        slot.dirty = true;
        Some(&mut slot.scene)
    }

    /// Takes the scene away from 3D view `node`: it draws only what [`Document::draw3d`] draws again. Returns
    /// whether it had one.
    pub fn remove_scene3d(&mut self, node: NodeId) -> bool {
        let Some(slot) = self.scenes.remove(&node) else {
            return false;
        };
        if let Some(view) = self.media.views.get_mut(&node) {
            Arc::make_mut(view).set_shapes(slot.overlay);
            self.repainted.push(node);
        }
        true
    }

    /// The scene node of 3D view `node` under page point (`x`, `y`), as [`Document::pick3d`] finds a shape: the
    /// one drawn last there of those a click can pick (`pointer-events`). `None` when that's a shape the app
    /// drew itself over the scene, or nothing.
    pub fn pick_scene3d(&self, node: NodeId, x: f32, y: f32) -> Option<SceneNode> {
        self.pick3d(node, x, y).and_then(SceneNode::from_pick)
    }

    /// What scene node `n` of view `view` and the nodes in it draw, as the scene was last drawn.
    pub(crate) fn shapes_of(&mut self, view: NodeId, n: SceneNode) -> Vec<Shape3d> {
        // Out of the document while its text is set.
        let Some(slot) = self.scenes.remove(&view) else {
            return Vec::new();
        };
        let lookup = |name: &str| slot.vars.iter().find(|(v, _)| &**v == name).and_then(|(_, c)| *c);
        let mut part = View3d::new(crate::paint::view3d::Camera::look_at([0.0, 0.0, 1.0], [0.0; 3]));
        part.add_with(Some(self.letters3d(view)), |d| slot.scene.record_node(n, d, &lookup));
        self.scenes.insert(view, slot);
        part.into_shapes()
    }

    /// Draws each scene that changed, or whose `var()`s' custom properties did, into its view. Returns whether any
    /// was drawn.
    pub(crate) fn sync_scenes(&mut self) -> bool {
        if self.scenes.is_empty() {
            return false;
        }
        let mut drawn = false;
        let nodes: Vec<NodeId> = self.scenes.keys().copied().collect();
        for node in nodes {
            let Some(camera) = self.media.views.get(&node).map(|v| v.camera) else {
                continue;
            };
            let style = self.current().and_then(|f| f.styles.get(node));
            let slot = &self.scenes[&node];
            let vars: Vec<(Arc<str>, Option<Color>)> = slot
                .scene
                .vars()
                .into_iter()
                .map(|name| {
                    let value = style.and_then(|s| s.custom_property(&name)).and_then(parse_color);
                    (name, value)
                })
                .collect();
            if !slot.dirty && slot.vars == vars {
                continue;
            }
            let Some(mut slot) = self.scenes.remove(&node) else {
                continue;
            };
            profiling::scope!("ruin record 3D scene");
            let mut next = View3d::new(camera);
            let lookup = |name: &str| vars.iter().find(|(n, _)| &**n == name).and_then(|(_, c)| *c);
            next.add_with(Some(self.letters3d(node)), |d| slot.scene.record(d, &lookup));
            next.shapes_mut().extend(slot.overlay.iter().cloned());
            slot.dirty = false;
            slot.vars = vars;
            self.scenes.insert(node, slot);
            // What a node its camera keeps in view holds may have changed, whatever the view draws.
            if let Some(f) = self.fits.get_mut(&node) {
                f.scene_changed();
            }
            let view = self.media.views.get_mut(&node).expect("the view was there");
            if view.shapes() != next.shapes() {
                Arc::make_mut(view).set_shapes(next.into_shapes());
                self.repainted.push(node);
                drawn = true;
            }
        }
        drawn
    }
}
