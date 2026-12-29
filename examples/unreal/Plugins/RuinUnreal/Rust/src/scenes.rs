//! The 3D scenes a page shows, for the game: by the `id` of the element a scene is in and the `name`s of its nodes. Places
//! are in the scene's own space, whose y is up, as in its markup.

use ferreal::Vector3;
use ruin::view3d::Camera;
use ruin::view3d::scene::{Scene, SceneNode, Transform};
use ruin::{Document, NodeId};

/// The samples a pixel of a page's 3D views. Unreal's own setting is for what it draws of the level.
pub const SAMPLES: u8 = 4;

fn place(v: Vector3) -> [f32; 3] {
    [v.x, v.y, v.z].map(|v| v as f32)
}

/// Shows the scene in `markup` in element `id`, in place of the one it had, or takes that away when there's no markup.
/// What's wrong in it is the error, though the rest of it shows.
pub fn set(doc: &mut Document, view: NodeId, id: &str, markup: &str) -> Result<(), String> {
    if markup.is_empty() {
        doc.remove_scene3d(view);
        return Ok(());
    }
    let name = format!("{id}.scene");
    doc.load_scene3d(view, &name, markup);
    let mut wrong = doc.diagnostics();
    // The game may give the view a camera next.
    wrong.retain(|d| doc.sources().get(d.source).name == name && d.code != "no-camera");
    if wrong.is_empty() {
        Ok(())
    } else {
        Err(doc.render_diagnostics(&wrong))
    }
}

/// Looks at a view from `eye` toward `target`, `fov` degrees of it from its top to its bottom.
pub fn look(doc: &mut Document, view: NodeId, eye: Vector3, target: Vector3, fov: f32) {
    doc.set_camera3d(view, Camera::look_at(place(eye), place(target)).fov_deg(fov));
}

/// What `f` does with node `node` of the scene in `view`, if there is one.
fn change<R>(doc: &mut Document, view: NodeId, node: &str, f: impl FnOnce(&mut Scene, SceneNode) -> R) -> Option<R> {
    // Asked first, as a scene that's changed is drawn again.
    let at = doc.scene3d(view)?.find(node)?;
    Some(f(doc.scene3d_mut(view)?, at))
}

/// Sets a property of a node, as in its markup: `fill`, `stroke`, `opacity`.
pub fn set_property(doc: &mut Document, view: NodeId, node: &str, name: &str, value: &str) -> Result<(), String> {
    match change(doc, view, node, |scene, at| scene.set_property(at, name, value)) {
        Some(set) => set.result().map(|_| ()).map_err(|e| e.to_string()),
        None => Err("no such node".to_owned()),
    }
}

/// Moves a node to `at` in its group, turned `degrees` round `axis` and scaled. False when there's no such node, or a
/// number isn't one.
pub fn place_node(
    doc: &mut Document,
    view: NodeId,
    node: &str,
    at: Vector3,
    (axis, degrees): (Vector3, f32),
    scale: Vector3,
) -> bool {
    let to = Transform::translate(place(at))
        .rotate(place(axis), degrees)
        .scale3(place(scale));
    to.valid() && change(doc, view, node, |scene, at| scene.set_transform(at, to)).is_some()
}

/// The name of the node drawn at (`x`, `y`) of the page, in CSS pixels, or of the nearest group around it that has one.
pub fn node_at(doc: &Document, view: NodeId, x: f32, y: f32) -> Option<String> {
    let mut node = doc.pick_scene3d(view, x, y);
    let scene = doc.scene3d(view)?;
    while let Some(n) = node {
        if let Some(name) = scene.name(n) {
            return Some(name.to_owned());
        }
        node = scene.parent(n);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCENE: &str = r##"<scene><camera eye="0 0 10" target="0 0 0" fov="40deg" /><group stroke="none">
        <group name="ship"><block center="0 0 0" size="1 1 1" fill="#c33" /></group></group></scene>"##;

    fn page() -> (Document, NodeId) {
        let html = r#"<body style="margin: 0"><div id="map" style="width: 200px; height: 200px"></div></body>"#;
        let doc = Document::from_html("scene.html", html);
        let view = doc.element_by_id("map").unwrap();
        (doc, view)
    }

    fn name_at(doc: &mut Document, view: NodeId, x: f32) -> Option<String> {
        doc.update(ruin::Viewport {
            width: 200.0,
            height: 200.0,
            auto_height: false,
        });
        node_at(doc, view, x, 100.0)
    }

    #[test]
    fn a_game_shows_a_scene_and_moves_what_is_in_it() {
        let (mut doc, view) = page();
        assert_eq!(set(&mut doc, view, "map", SCENE), Ok(()));
        assert_eq!(name_at(&mut doc, view, 100.0).as_deref(), Some("ship"));
        let one = Vector3::new(1.0, 1.0, 1.0);
        let up = Vector3::new(0.0, 1.0, 0.0);
        let to = Vector3::new(2.0, 0.0, 0.0);
        assert!(place_node(&mut doc, view, "ship", to, (up, 30.0), one));
        assert!(!place_node(&mut doc, view, "boat", to, (up, 30.0), one));
        assert_eq!(name_at(&mut doc, view, 100.0), None);
        look(&mut doc, view, Vector3::new(2.0, 0.0, 10.0), to, 40.0);
        assert_eq!(name_at(&mut doc, view, 100.0).as_deref(), Some("ship"));
        assert_eq!(set_property(&mut doc, view, "ship", "opacity", "0.5"), Ok(()));
        assert!(set_property(&mut doc, view, "ship", "opacity", "much").is_err());
        assert_eq!(set(&mut doc, view, "map", ""), Ok(()));
        assert_eq!(name_at(&mut doc, view, 100.0), None);
    }

    #[test]
    fn what_is_wrong_in_a_scene_says_where() {
        let (mut doc, view) = page();
        let wrong = set(&mut doc, view, "map", r#"<scene><blok center="0 0 0" /></scene>"#).unwrap_err();
        assert!(wrong.contains("map.scene") && wrong.contains("blok"), "{wrong}");
    }
}
