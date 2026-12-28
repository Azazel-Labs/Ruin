//! Input to the nodes of a 3D view's scene: the page's pointer events on the view go to the node under the
//! pointer ([`EventKind::Scene`]), a press and a let-go on it without a drag is a click, and the nodes pointers
//! are on and are pressing are hovered and pressed, so their `hover` and `active` values show.

use crate::paint::view3d::scene::SceneNode;

use crate::document::{Document, Event, EventKind, NodeId, User};

/// What a pointer did to a node of a 3D view's scene: an [`EventKind::Scene`] says which node, and the event's
/// own element is the view. Points are on the page, as [`EventKind::Press`] has them.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub enum SceneEvent {
    /// The user's primary button (or a touch) went down on the node.
    Press { x: f32, y: f32 },
    /// The pointer moved with the button still down on the node it pressed.
    Drag { x: f32, y: f32 },
    /// The press on the node ended.
    Release,
    /// The node was pressed and let go without the pointer moving more than 4 page pixels between: a click,
    /// after its [`SceneEvent::Release`].
    Click,
    /// A context menu was asked for on the node.
    ContextMenu { x: f32, y: f32 },
    /// The wheel turned over the node, `dx` and `dy` as [`EventKind::Wheel`] has them.
    Wheel { x: f32, y: f32, dx: f32, dy: f32 },
}

/// Page pixels a press can move and still be a click on a scene's node, not a drag.
const CLICK_SLOP: f32 = 4.0;

/// A user's press on a node of a view's scene.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ScenePress {
    user: User,
    node: SceneNode,
    at: (f32, f32),
    /// Whether it moved further than a click goes, or was cancelled: no click when it ends.
    moved: bool,
}

impl Document {
    /// The 3D view with a scene that element `node` is, or is in.
    fn scene_view_of(&self, mut node: NodeId) -> Option<NodeId> {
        loop {
            if self.scenes.contains_key(&node) {
                return Some(node);
            }
            node = self.tree.get(node)?.parent()?;
        }
    }

    /// The scene events `event` makes, as it's logged: a press, a menu or the wheel on a view goes to the node it
    /// picks, and a drag and a let-go to the node the user's press is on.
    pub(crate) fn scene_input(&mut self, event: &Event) -> Vec<Event> {
        let mut out = Vec::new();
        let user = event.user;
        let mods = event.mods;
        let to = |view: NodeId, node: SceneNode, event: SceneEvent| Event {
            mods,
            ..Event::new(user, view, EventKind::Scene { node, event })
        };
        match event.kind {
            EventKind::Press { x, y } | EventKind::ContextMenu { x, y, .. } | EventKind::Wheel { x, y, .. } => {
                let Some(view) = self.scene_view_of(event.node) else {
                    return out;
                };
                let Some(node) = self.pick_scene3d(view, x, y) else {
                    return out;
                };
                let e = match event.kind {
                    EventKind::Press { .. } => {
                        let slot = self.scenes.get_mut(&view).expect("the view has a scene");
                        slot.presses.retain(|p| p.user != user);
                        slot.presses.push(ScenePress {
                            user,
                            node,
                            at: (x, y),
                            moved: false,
                        });
                        self.sync_pressed(view);
                        SceneEvent::Press { x, y }
                    }
                    EventKind::Wheel { dx, dy, .. } => SceneEvent::Wheel { x, y, dx, dy },
                    _ => SceneEvent::ContextMenu { x, y },
                };
                out.push(to(view, node, e));
            }
            EventKind::Drag { x, y } => {
                for (&view, slot) in &mut self.scenes {
                    if let Some(p) = slot.presses.iter_mut().find(|p| p.user == user) {
                        p.moved |= (x - p.at.0).hypot(y - p.at.1) > CLICK_SLOP;
                        out.push(to(view, p.node, SceneEvent::Drag { x, y }));
                    }
                }
            }
            EventKind::Release => {
                let mut released = Vec::new();
                for (&view, slot) in &mut self.scenes {
                    if let Some(i) = slot.presses.iter().position(|p| p.user == user) {
                        let p = slot.presses.remove(i);
                        out.push(to(view, p.node, SceneEvent::Release));
                        if !p.moved && slot.scene.contains(p.node) {
                            out.push(to(view, p.node, SceneEvent::Click));
                        }
                        released.push(view);
                    }
                }
                for view in released {
                    self.sync_pressed(view);
                }
            }
            _ => {}
        }
        out
    }

    /// Makes `user`'s press on a scene's node no click: the press was cancelled (a touch's cancel, the window's
    /// focus lost), and its release is only a release.
    pub(crate) fn cancel_scene_press(&mut self, user: User) {
        for slot in self.scenes.values_mut() {
            for p in slot.presses.iter_mut().filter(|p| p.user == user) {
                p.moved = true;
            }
        }
    }

    /// Tells view `view`'s scene which nodes are pressed.
    fn sync_pressed(&mut self, view: NodeId) {
        let Some(slot) = self.scenes.get_mut(&view) else { return };
        let pressed: Vec<SceneNode> = slot.presses.iter().map(|p| p.node).collect();
        if slot.scene.set_pressed(&pressed).changed() {
            slot.dirty = true;
        }
    }

    /// Tells each scene which of its nodes users' pointers are on: the node each picks, where the element under
    /// the pointer is its view or in it.
    pub(crate) fn sync_scene_hover(&mut self) {
        if self.scenes.is_empty() {
            return;
        }
        let views: Vec<NodeId> = self.scenes.keys().copied().collect();
        for view in views {
            let mut on = Vec::new();
            for user in (1..=8).filter_map(User::new) {
                let u = &self.users[user.index()];
                let (Some((x, y)), Some(over)) = (u.pointer, self.hovered(user)) else {
                    continue;
                };
                if self.scene_view_of(over) != Some(view) {
                    continue;
                }
                if let Some(node) = self.pick_scene3d(view, x, y)
                    && !on.contains(&node)
                {
                    on.push(node);
                }
            }
            let slot = self.scenes.get_mut(&view).expect("the view has a scene");
            if slot.scene.set_hovered(&on).changed() {
                slot.dirty = true;
            }
        }
    }
}
