//! `RuinView`'s methods on the 3D scenes its page shows, by the `id` of the element a scene is in and the `name`s of its nodes.

use godot::prelude::*;
use ruin::view3d::Camera;
use ruin::view3d::scene::{Scene, SceneNode, Transform};
use ruin::{Change, Document, NodeId};

use crate::view::RuinView;

#[godot_api(secondary)]
impl RuinView {
    /// Shows a 3D scene in an element, in place of the one it had. `markup` is a `<scene>` of shapes, as Ruin's guide
    /// describes, and what's wrong in it is in `get_diagnostics`. With no markup the scene is taken away.
    #[func]
    pub fn set_element_scene(&mut self, id: GString, markup: GString) -> bool {
        self.element(&id, |doc, node| {
            if markup.is_empty() {
                doc.remove_scene3d(node);
                true
            } else {
                !doc.load_scene3d(node, &format!("{id}.scene"), &markup.to_string())
                    .failed()
            }
        })
        .unwrap_or(false)
    }

    /// Looks at an element's scene from `eye` toward `target`, `fov` degrees of it from the view's top to its bottom.
    #[func]
    pub fn set_element_camera(
        &mut self,
        id: GString,
        eye: Vector3,
        target: Vector3,
        #[opt(default = 45.0)] fov: f32,
    ) -> bool {
        let camera = Camera::look_at(eye.to_array(), target.to_array()).fov_deg(fov);
        self.element(&id, |doc, node| doc.set_camera3d(node, camera)).is_some()
    }

    /// Sets a property of a node of an element's scene, as in its markup: `fill`, `stroke`, `opacity`. A property or
    /// value that isn't one is a warning.
    #[func]
    pub fn set_scene_property(&mut self, id: GString, node: GString, property: GString, value: GString) -> bool {
        let set = |scene: &mut Scene, at| scene.set_property(at, &property.to_string(), &value.to_string());
        match self.scene_node(&id, &node, set) {
            Some(Change::Failed(e)) => {
                godot_warn!("Ruin: {property} of {node}: {e}");
                false
            }
            set => set.is_some(),
        }
    }

    /// Places a node of an element's scene in its group: moved, turned and scaled as a Node3D would be. A Transform3D that's
    /// sheared loses that.
    #[func]
    pub fn set_scene_transform(&mut self, id: GString, node: GString, transform: Transform3D) -> bool {
        let turn = transform.basis.get_quaternion();
        let to = Transform {
            translate: transform.origin.to_array(),
            rotate: [turn.x, turn.y, turn.z, turn.w],
            scale: transform.basis.get_scale().to_array(),
        };
        to.valid()
            && self
                .scene_node(&id, &node, |scene, at| scene.set_transform(at, to))
                .is_some()
    }

    /// The name of the node drawn at a place in the view, of an element's scene, or of the nearest group around it that has
    /// one. Empty for none.
    #[func]
    pub fn get_scene_node_at(&mut self, id: GString, position: Vector2) -> GString {
        let at = position / self.scale();
        self.element(&id, |doc, view| name_of(doc, view, doc.pick_scene3d(view, at.x, at.y)?))
            .flatten()
            .unwrap_or_default()
    }
}

impl RuinView {
    /// What `f` does with the node named `node` in the scene of element `id`, if there is one.
    fn scene_node<R>(&mut self, id: &GString, node: &GString, f: impl FnOnce(&mut Scene, SceneNode) -> R) -> Option<R> {
        self.element(id, |doc, element| {
            // Asked first, as a scene that's changed is drawn again.
            let at = doc.scene3d(element)?.find(&node.to_string())?;
            Some(f(doc.scene3d_mut(element)?, at))
        })
        .flatten()
    }
}

/// The name of node `node` of the scene in 3D view `view`, or of the nearest group around it that has one.
pub(crate) fn name_of(doc: &Document, view: NodeId, node: SceneNode) -> Option<GString> {
    let scene = doc.scene3d(view)?;
    let mut node = Some(node);
    while let Some(n) = node {
        if let Some(name) = scene.name(n) {
            return Some(GString::from(name));
        }
        node = scene.parent(n);
    }
    None
}
