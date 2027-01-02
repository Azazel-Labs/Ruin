//! The principal writing mode: a page flows as its `body` does, so the root element is laid out with the `body`'s
//! `writing-mode` and `direction` rather than its own. What its children inherit stays what it computed to.
//!
//! Few pages have a `body` that flows unlike their root element. On those the root element's slot holds a copy of its
//! style with the `body`'s two, and [`Styles::computed_root`] the one it computed to, which is put back for as long as a
//! restyle runs.

use super::*;
use crate::style::computed::{Contain, TextDirection, WritingMode};

/// How a page flows.
type Flow = (WritingMode, TextDirection);

/// The style the root element was used with before a restyle.
pub(super) struct Used {
    node: NodeId,
    style: StyleId,
}

fn flow(s: &ComputedStyle) -> Flow {
    (s.writing_mode, s.direction)
}

impl Styles {
    /// Puts the style that the root element computed to back in its place, for a restyle to go by.
    pub(super) fn root_as_computed(&mut self) -> Option<Used> {
        let (node, computed) = self.computed_root.take()?;
        let used = self.take(node);
        self.set(node, Some(computed));
        used.map(|style| Used { node, style })
    }

    /// Has the root element of `tree` flow as its `body` does, once both are styled. It was used as `was` before, and
    /// is added to `changes` when it flows another way now.
    pub(super) fn root_as_used(
        &mut self,
        tree: &Tree,
        atoms: &Atoms,
        was: Option<Used>,
        changes: Option<&mut Vec<StyleChange>>,
    ) {
        let found = self.body_flow(tree, atoms);
        let before = was.as_ref().map(|u| (u.node, flow(self.style(u.style))));
        if let Some(changes) = changes
            && found != before
        {
            let nodes = [before, found].map(|f| f.map(|(n, _)| n));
            for node in nodes.into_iter().flatten().filter(|&n| tree.get(n).is_some()) {
                match changes.iter_mut().find(|c| c.node == node) {
                    Some(c) => (c.layout, c.recolor) = (true, false),
                    None => changes.push(StyleChange {
                        node,
                        layout: true,
                        recolor: false,
                    }),
                }
            }
        }
        if let Some(was) = was {
            self.release(was.style);
        }
        let Some((node, (writing_mode, direction))) = found else {
            return;
        };
        let Some(computed) = self.take(node) else { return };
        let mut used = self.style(computed).clone();
        (used.writing_mode, used.direction) = (writing_mode, direction);
        let used = self.add(used);
        self.set(node, Some(used));
        self.computed_root = Some((node, computed));
    }

    /// The root element, and how its `body` flows, when that's another way than its own. Containment on either keeps it to
    /// the `body`, and with an image in the root's place there's none.
    fn body_flow(&self, tree: &Tree, atoms: &Atoms) -> Option<(NodeId, Flow)> {
        let child = |of: NodeId, tag: &str| {
            let tag = atoms.get(tag)?;
            tree.children(of)
                .find(|&n| tree.element(n).is_some_and(|e| e.tag == tag))
        };
        let html = child(tree.root(), "html")?;
        let body = child(html, "body")?;
        let (root, style) = (self.get(html)?, self.get(body)?);
        let open = |s: &ComputedStyle| s.display != Display::None && s.containment() == Contain::default();
        let shown = root.content.replacement().is_none();
        (flow(root) != flow(style) && shown && open(root) && open(style)).then(|| (html, flow(style)))
    }

    /// Whether `node` is the root element, and flows as its `body` does rather than as its own style says: with the
    /// `body` gone, it's to be restyled.
    #[doc(hidden)]
    pub fn flows_as_body(&self, node: NodeId) -> bool {
        self.computed_root.is_some_and(|(root, _)| root == node)
    }

    /// The style that children of `node` inherit from: what it computed to.
    pub(super) fn inherited_from(&self, node: NodeId) -> Option<StyleId> {
        match self.computed_root {
            Some((root, id)) if root == node => Some(id),
            _ => self.id(node),
        }
    }
}
