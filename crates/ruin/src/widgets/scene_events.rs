//! Handlers on the nodes of a 3D view's scene: the page sends a view's pointer events to the node under the
//! pointer ([`EventKind::Scene`]), and they go up the node's groups to handlers here, then up the page from the
//! view, as an element's events go up the page.

use crate::document::view3d::scene::{NodeState, SceneNode};
use crate::document::{Document, Event, EventKind, NodeId, SceneEvent};

use crate::widgets::{On, Reply, Ui};

impl On {
    /// Whether a pointer event on a scene's node, `event`, is one of these: `Press`, `Release`, `Drag`,
    /// `ContextMenu` and `Wheel` are; a node's click is [`Ui::on_scene_click`]'s.
    pub fn takes_scene(self, event: &SceneEvent) -> bool {
        matches!(
            (self, event),
            (On::Press, SceneEvent::Press { .. })
                | (On::Release, SceneEvent::Release)
                | (On::Drag, SceneEvent::Drag { .. })
                | (On::ContextMenu, SceneEvent::ContextMenu { .. })
                | (On::Wheel, SceneEvent::Wheel { .. })
        )
    }
}

/// The scene event `e` is, if it is one.
fn scene_event(e: &Event) -> Option<SceneEvent> {
    match e.kind {
        EventKind::Scene { event, .. } => Some(event),
        _ => None,
    }
}

impl Ui {
    /// Puts `handler` on node `node` of 3D view `view`'s scene, for the pointer events that come to it or up to it
    /// from a node in it ([`EventKind::Scene`]): returning [`Reply::Handled`] stops one there.
    pub fn on_scene(
        &mut self,
        view: NodeId,
        node: SceneNode,
        handler: impl FnMut(&mut Document, &Event) -> Reply + 'static,
    ) {
        let scope = self.place().scope;
        self.scene_handlers
            .entry((view, node))
            .or_default()
            .push((scope, Box::new(handler)));
        self.scope_mut().scene_handled.push((view, node));
    }

    /// Runs `handler` for each pointer event of kind `on` that comes to node `node` of 3D view `view`'s scene, or
    /// up to it from a node in it, and stops the event there: what `scene!` writes `on:press = ..`.
    pub fn on_scene_event(
        &mut self,
        view: NodeId,
        node: SceneNode,
        on: On,
        mut handler: impl FnMut(&mut Document, &Event) + 'static,
    ) {
        self.on_scene(view, node, move |doc, e| {
            if scene_event(e).is_some_and(|s| on.takes_scene(&s)) {
                handler(doc, e);
                Reply::Handled
            } else {
                Reply::Unhandled
            }
        });
    }

    /// Runs `click` when node `node` of 3D view `view`'s scene, or a node in it, is clicked: pressed and let go
    /// without a drag. The click stops there.
    pub fn on_scene_click(&mut self, view: NodeId, node: SceneNode, mut click: impl FnMut(&mut Document) + 'static) {
        self.on_scene(view, node, move |doc, e| {
            if scene_event(e) == Some(SceneEvent::Click) {
                click(doc);
                Reply::Handled
            } else {
                Reply::Unhandled
            }
        });
    }

    /// Runs `hover` with `true` when a pointer comes onto node `node` of 3D view `view`'s scene (or onto a node in
    /// it) and with `false` when the last one leaves, at the update after it did, as [`Ui::on_hover`] does for an
    /// element.
    pub fn on_scene_hover(
        &mut self,
        view: NodeId,
        node: SceneNode,
        mut hover: impl FnMut(&mut Document, bool) + 'static,
    ) {
        let mut over = false;
        self.tick(move |doc| {
            let now = doc
                .scene3d(view)
                .is_some_and(|s| s.contains(node) && s.is(node, NodeState::Hover));
            if now != over {
                over = now;
                hover(doc, now);
            }
        });
    }

    /// Sends scene event `event` up from its node through its groups. Returns whether a handler handled it.
    pub(crate) fn dispatch_scene(&mut self, doc: &mut Document, event: &Event) -> bool {
        let EventKind::Scene { node, .. } = event.kind else {
            return false;
        };
        if self.scene_handlers.is_empty() {
            return false;
        }
        let view = event.node;
        let mut chain = Vec::new();
        if let Some(scene) = doc.scene3d(view) {
            let mut at = Some(node).filter(|n| scene.contains(*n));
            while let Some(n) = at {
                chain.push(n);
                at = scene.parent(n);
            }
        }
        for n in chain {
            if let Some(handlers) = self.scene_handlers.get_mut(&(view, n)) {
                for (_, h) in handlers.iter_mut() {
                    if h(doc, event) == Reply::Handled {
                        return true;
                    }
                }
            }
        }
        false
    }

    /// Lets go of the handlers of nodes no longer in their scene.
    pub(crate) fn prune_scene_handlers(&mut self, doc: &Document) {
        if !self.scene_handlers.is_empty() {
            self.scene_handlers
                .retain(|&(view, node), _| doc.scene3d(view).is_some_and(|s| s.contains(node)));
        }
    }
}
