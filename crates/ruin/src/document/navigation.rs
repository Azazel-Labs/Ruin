//! Explicit CSS directional routes, resolved against the live tree on input.

use crate::dom::{NodeId, USERS};

use crate::document::{Document, FocusFrom, Key, User};

impl Document {
    /// Each document is its own root context, without child frames. Named contexts that do not
    /// exist fall back to current, as CSS UI specifies. Focus domains do not form a frame tree.
    pub(crate) fn navigation_target(&self, user: User, from: NodeId, key: Key) -> Option<NodeId> {
        let side = match key {
            Key::Up => 0,
            Key::Right => 1,
            Key::Down => 2,
            Key::Left => 3,
            _ => return None,
        };
        let styles = &self.current.as_ref()?.0.styles;
        let target = self.media.navigation_at(&self.tree, styles, from, side)?;
        let node = self.element_by_id(&target.id)?;
        (self.navigation_eligible(node) && self.reachable(user, node)).then_some(node)
    }

    /// An explicit route can focus an ordinary element, but never a disabled or unrendered one.
    pub(crate) fn navigation_eligible(&self, node: NodeId) -> bool {
        self.tree.element(node).is_some() && self.attr(node, "disabled").is_none() && self.focus_shown(node)
    }

    /// The nearest `navscope` element at or above `node`: arrows from inside it stay inside.
    pub(crate) fn nav_scope(&self, node: NodeId) -> Option<NodeId> {
        let name = self.atoms.get("navscope")?;
        let mut at = Some(node);
        while let Some(n) = at {
            if self.tree.element(n).is_some_and(|e| e.attr(name).is_some()) {
                return Some(n);
            }
            at = self.tree.node(n).parent();
        }
        None
    }

    /// The elements around `node`, nearest first, that arrows look inside before they look any further
    /// (`-ruin-spatial-navigation-contain`), up to and without `scope`.
    pub(crate) fn nav_containers(&self, node: NodeId, scope: Option<NodeId>) -> Vec<NodeId> {
        let Some((frame, _)) = &self.current else {
            return Vec::new();
        };
        self.tree
            .ancestors(node)
            .take_while(|&n| Some(n) != scope)
            .filter(|&n| frame.styles.get(n).is_some_and(|s| s.spatial.contains_navigation()))
            .collect()
    }

    pub(crate) fn navigation_focus(&self, user: User) -> bool {
        self.navigation_focus & (1 << user.index()) != 0
    }

    pub(crate) fn set_navigation_focus(&mut self, user: User, node: NodeId) {
        self.move_focus(user, Some(node), FocusFrom::Keyboard);
        self.navigation_focus |= 1 << user.index();
    }

    /// Style changes can hide a target (including an ancestor). Retire the temporary focus
    /// permission when that happens; changing or removing the source route does not revoke it.
    pub(crate) fn sync_navigation_focus(&mut self) -> bool {
        if self.navigation_focus == 0 {
            return false;
        }
        let mut changed = false;
        for number in 1..=USERS {
            let user = User::new(number).expect("a user");
            if self.navigation_focus(user) && self.focused(user).is_some_and(|node| !self.navigation_eligible(node)) {
                changed |= self.move_focus(user, None, FocusFrom::Script);
            }
        }
        changed
    }
}
