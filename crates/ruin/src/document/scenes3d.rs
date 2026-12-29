//! Scenes in 3D views: a tree of nodes kept between frames ([`Scene`]), drawn into its view at each update it
//! changed, its `var()`s reading the custom properties of the view's element.

use ruin_css::sort::Sort as _;
use std::sync::Arc;

use crate::Change;
use crate::dom::{Diagnostic, SourceId, Span};
use crate::paint::view3d::scene::{Scene, SceneFile, SceneNode, parse_color};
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
    /// What was wrong in the file it was read from.
    pub diagnostics: Vec<Diagnostic>,
    /// The file it was read from, and where its first tag is.
    pub file: Option<(SourceId, Span)>,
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
    /// properties its `var()`s read did; the view needs a camera ([`Document::set_camera3d`]). `None` for a node
    /// that isn't an element.
    ///
    /// ```
    /// use ruin::document::view3d::scene::{Shape, Transform};
    /// use ruin::document::view3d::{Camera, World};
    /// use ruin::document::Document;
    ///
    /// let mut doc = Document::from_html("orrery", "<div id='sky' style='width:200px;height:200px;--sun:gold'></div>");
    /// let sky = doc.element_by_id("sky").unwrap();
    /// doc.set_camera3d(sky, Camera::orbit([0.0; 3], 30.0, 20.0, 12.0));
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

    /// Makes `markup`, a scene file ([`SceneFile`]), the scene element `node` shows as a 3D view, in place of the one it
    /// had, and moves its camera where the file's `<camera>` is, if it has one. A file without one needs the app to say
    /// where to look from ([`Document::set_camera3d`]): until then nothing is drawn, and a `no-camera` warning says so.
    /// What's wrong in it is among [`Document::diagnostics`] under `name`, until the view's scene is read again or taken
    /// away; the rest of it is shown. Fails for a node that isn't an element, and is [`Change::Changed`] otherwise: the
    /// scene is a new one, even when the file is the same.
    ///
    /// ```
    /// use ruin::document::Document;
    ///
    /// let mut doc = Document::from_html("score", "<div id='stage' style='width:200px;height:100px'></div>");
    /// let stage = doc.element_by_id("stage").unwrap();
    /// doc.load_scene3d(
    ///     stage,
    ///     "clock.scene",
    ///     r#"<scene>
    ///          <camera eye="0 0 6" />
    ///          <text name="score" at="0 1 0" size="0.6" fill="white">3 : 1</text>
    ///          <arc name="clock" center="0 0 0" radius="1" from="90" sweep="270" normal="0 0 1" stroke="gold" />
    ///        </scene>"#,
    /// );
    /// assert!(doc.diagnostics().is_empty());
    /// let score = doc.scene3d(stage).unwrap().find("score");
    /// assert!(score.is_some());
    /// ```
    pub fn load_scene3d(&mut self, node: NodeId, name: &str, markup: &str) -> Change {
        if self.tree.element(node).is_none() {
            return Change::Failed(self.why_not(node));
        }
        let source = self.sources.add(name, markup);
        let file = SceneFile::read_as(source, self.sources.get(source));
        if let Some(camera) = file.camera {
            self.set_camera3d(node, camera);
        }
        let slot = self.scenes.entry(node).or_default();
        slot.scene = file.scene;
        slot.diagnostics = file.diagnostics;
        let start = markup.len() - markup.trim_start().len();
        let end = markup[start..].find('>').map_or(markup.len(), |at| start + at + 1);
        slot.file = Some((source, Span::new(start, end)));
        slot.presses.clear();
        slot.dirty = true;
        Change::Changed
    }

    /// What's wrong in the scene files read, in their order: a view nobody gave a camera too, which draws nothing.
    pub(crate) fn scene_problems(&self) -> Vec<Diagnostic> {
        let mut all: Vec<Diagnostic> = self.scenes.values().flat_map(|s| &s.diagnostics).cloned().collect();
        let blind = self
            .scenes
            .iter()
            .filter(|(node, _)| !self.media.views.contains_key(node))
            .filter_map(|(_, s)| s.file);
        all.extend(blind.map(|(source, span)| {
            Diagnostic::warning(
                "no-camera",
                source,
                span,
                "this scene isn't drawn: its view has no camera",
            )
            .with_help(
                "add a `<camera eye=\"0 0 10\" target=\"0 0 0\" />` to it, or give the view one with `set_camera3d`",
            )
        }));
        all.order_by_key(|d| (d.source.0, d.span.start));
        all
    }

    /// Takes the scene away from 3D view `node`: it draws only what [`Document::draw3d`] draws again.
    /// [`Change::Unchanged`] when it had none.
    pub fn remove_scene3d(&mut self, node: NodeId) -> Change {
        let Some(slot) = self.scenes.remove(&node) else {
            return Change::Unchanged;
        };
        if let Some(view) = self.media.views.get_mut(&node) {
            Arc::make_mut(view).set_shapes(slot.overlay);
            self.repainted.push(node);
        }
        Change::Changed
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
