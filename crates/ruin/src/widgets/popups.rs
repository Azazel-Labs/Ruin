//! Popups: menus, pickers' lists and context menus, open while a value says so, and closed by a press outside,
//! Escape or a choice, as immediate mode's are.

use crate::bind::Var;
use crate::components::combo::{self, Combo};
use crate::components::menu::{self, Focus, Navigation};
use crate::document::{Document, ElementState, Event, EventKind, FocusFrom, Key, Modifiers, NodeId, Rect, User};

use crate::widgets::{Shared, Ui};

/// What the pointer resting on a popup's header does.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Hover {
    /// Nothing.
    Off,
    /// Opens it while another popup of its group is open: a menu bar's menus.
    Switch,
    /// Opens it, and the pointer on another of its group's items closes it: a submenu.
    Open,
}

/// A popup the UI closes for the page: what opens it is its widget's.
/// Places a popup away from the boxes of those placed before it, giving its own box if it's drawn.
pub(crate) type Place = dyn FnMut(&mut Document, &[Rect]) -> Option<Rect>;

pub(crate) struct Popup {
    pub(crate) menu: bool,
    pub(crate) scope: u32,
    /// What a press inside keeps it open: the header and the popup.
    pub(crate) area: NodeId,
    pub(crate) open: Var<bool>,
    /// Opening it closes the others of its group: the element its area is in.
    pub(crate) group: Option<NodeId>,
    /// The header it opens from, for [`Hover`].
    pub(crate) head: Option<NodeId>,
    pub(crate) hover: Hover,
    /// Where the focus goes back to when a choice closes it.
    pub(crate) back: Var<Option<NodeId>>,
    /// Places it while it's open, each update (it keeps in view as it's drawn), away from the popups placed
    /// before it: where it went, if it's drawn.
    pub(crate) place: Box<Place>,
    /// Whether it was open after the last update.
    pub(crate) was: bool,
}

impl Popup {
    /// Opens or closes it, its class with it: what's read of the page next finds it so.
    fn show(&self, doc: &mut Document, open: bool) {
        self.open.set(open);
        match Combo::of(doc, self.area) {
            Some(combo) => combo.show(doc, open),
            None => {
                doc.set_class(self.area, "open", open);
            }
        }
    }
}

/// A keyboard activation handled before the widgets' own handlers: whose, of what, and what it's meant for instead.
pub(crate) type Handled = (User, NodeId, Option<NodeId>);

#[derive(Default)]
pub(crate) struct Popups {
    pub(crate) navigation: Navigation,
    pub(crate) list: Vec<Popup>,
}

impl Popups {
    /// Handle menu navigation and outside presses before the normal activation handlers.
    /// Return keyboard activations already handled here, so headers do not toggle a second time, and the choices
    /// Enter made in pickers' search boxes, to activate.
    #[track_caller]
    pub(crate) fn before(&mut self, doc: &mut Document, events: &[Event]) -> (Vec<Handled>, Vec<(User, NodeId)>) {
        let mut activated = Vec::new();
        let mut chosen = Vec::new();
        for e in events {
            match e.kind {
                EventKind::Press { .. } | EventKind::ContextMenu { .. } => {
                    self.navigation.cancel(e.user);
                    if matches!(e.kind, EventKind::ContextMenu { keyboard: true, .. }) {
                        self.navigation.keyboard(doc);
                    } else {
                        self.navigation.pointer();
                    }
                    for p in &self.list {
                        if p.open.peek() && !contains(doc, p.area, e.node) {
                            p.open.set(false);
                        }
                    }
                }
                EventKind::Key { .. } | EventKind::Text { .. } => {
                    let node = self.navigation.target(doc, e.user, e.node);
                    let key = if let EventKind::Key { key, .. } = e.kind {
                        Some(key)
                    } else {
                        None
                    };
                    let command = match &e.kind {
                        EventKind::Key { key, shift } => {
                            self.navigation.reset_search(e.user);
                            menu::key(doc, node, *key, Modifiers::NONE.with_shift(*shift))
                                .or_else(|| combo::key(doc, e.user, node, *key, *shift))
                        }
                        EventKind::Text { text, time } => self.navigation.text(doc, e.user, node, text, *time),
                        _ => None,
                    };
                    if let Some(mut command) = command {
                        // Only handle menus and pickers registered with this UI.
                        let ours = |p: &Popup| p.menu || Combo::of(doc, p.area).is_some();
                        let belongs = self.list.iter().any(|p| ours(p) && contains(doc, p.area, e.node));
                        if !belongs {
                            continue;
                        }
                        self.navigation.keyboard(doc);
                        if key == Some(Key::Enter) {
                            activated.push((e.user, e.node, None));
                        }
                        if let Some(close) = command.close {
                            if let Some(p) = self.list.iter().find(|p| p.area == close && p.head.is_none()) {
                                match &mut command.focus {
                                    Focus::Restore(to) => *to = p.back.peek(),
                                    Focus::Exit { from, .. } => *from = p.back.peek(),
                                    _ => {}
                                }
                            }
                            for p in &self.list {
                                if contains(doc, close, p.area) {
                                    p.show(doc, false);
                                }
                            }
                        }
                        if let Some(open) = command.open
                            && let Some(p) = self.list.iter().find(|p| p.area == open)
                        {
                            if p.group.is_some() {
                                for q in &self.list {
                                    if q.area != open && q.group == p.group {
                                        q.open.set(false);
                                        doc.set_class(q.area, "open", false);
                                    }
                                }
                            }
                            p.show(doc, true);
                        }
                        self.navigation.defer(e.user, command.focus);
                    } else if key == Some(Key::Enter)
                        && node != e.node
                        && (menu::has_class(doc, node, "ru-mitem") || menu::has_class(doc, node, "ru-option"))
                    {
                        activated.push((e.user, e.node, Some(node)));
                    } else if key == Some(Key::Enter)
                        && let Some(found) = combo::found(doc, node)
                        && self.list.iter().any(|p| contains(doc, p.area, found))
                    {
                        // Enter in a picker's search box chooses the first option found.
                        self.navigation.cancel(e.user);
                        chosen.push((e.user, found));
                    } else if key == Some(Key::Escape) {
                        for p in &self.list {
                            if !p.menu && p.open.peek() {
                                p.open.set(false);
                                // The focus goes back from what's in it to what opened it.
                                if contains(doc, p.area, node) {
                                    self.navigation.defer(e.user, Focus::Restore(p.back.peek()));
                                }
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        (activated, chosen)
    }

    /// After the handlers: closes every popup when a choice was made, opens a menu the pointer rests on, keeps
    /// one popup of a group open, closes what's in a closed popup, and places the open ones.
    #[track_caller]
    pub(crate) fn after(&mut self, doc: &mut Document, shared: &Shared) {
        if let Some(user) = shared.closing.take() {
            // The focus goes back to where the outermost open popup came from.
            let back = self
                .list
                .iter()
                .filter(|p| p.open.peek())
                .filter(|p| {
                    !self
                        .list
                        .iter()
                        .any(|q| q.area != p.area && contains(doc, q.area, p.area))
                })
                .find_map(|p| p.back.peek());
            for p in &self.list {
                if p.open.peek() {
                    p.open.set(false);
                }
            }
            if let Some(b) = back {
                shared.focus_next(user, b, FocusFrom::Keyboard, false);
            }
        }
        let menu_hover = self.navigation.allow_hover(doc);
        let hovered =
            |doc: &Document, n: NodeId| doc.tree().get(n).is_some_and(|n| n.state.contains(ElementState::HOVER));
        for i in 0..self.list.len() {
            let p = &self.list[i];
            let Some(head) = p.head else { continue };
            if p.menu && !menu_hover {
                continue;
            }
            let open = p.open.peek();
            match p.hover {
                Hover::Off => {}
                Hover::Switch => {
                    if !open
                        && hovered(doc, head)
                        && self
                            .list
                            .iter()
                            .any(|q| q.group == p.group && q.area != p.area && q.open.peek())
                    {
                        p.open.set(true);
                    }
                }
                Hover::Open => {
                    if !open && hovered(doc, head) {
                        p.open.set(true);
                    } else if open && let Some(g) = p.group {
                        // The pointer on another item of the menu it's in closes it.
                        let other = doc.tree().children(g).any(|c| c != p.area && hovered(doc, c));
                        if other {
                            p.open.set(false);
                        }
                    }
                }
            }
        }
        // One open popup a group: the one that opened last.
        for i in 0..self.list.len() {
            let p = &self.list[i];
            if p.open.peek() && !p.was && p.group.is_some() {
                for (j, q) in self.list.iter().enumerate() {
                    if j != i && q.group == p.group && q.open.peek() {
                        q.open.set(false);
                    }
                }
            }
        }
        // What's in a closed popup closes with it.
        for i in 0..self.list.len() {
            let p = &self.list[i];
            if p.open.peek()
                && self
                    .list
                    .iter()
                    .any(|q| q.area != p.area && !q.open.peek() && contains(doc, q.area, p.area))
            {
                p.open.set(false);
            }
        }
        let mut placed = Vec::new();
        for p in &mut self.list {
            if p.menu && p.head.is_some() {
                menu::tab_stop(doc, p.area);
            }
            p.was = p.open.peek();
            if p.was {
                placed.extend((p.place)(doc, &placed));
            }
        }
    }

    /// Whether a popup in `node` is open.
    pub(crate) fn any_open_in(&self, doc: &Document, node: NodeId) -> bool {
        self.list.iter().any(|p| p.open.peek() && contains(doc, node, p.area))
    }

    pub(crate) fn drop_scope(&mut self, s: u32) {
        self.list.retain(|p| p.scope != s);
    }
}

impl Ui {
    /// Has the UI close `popup` for the page, while the part of the tree being built lasts.
    pub(crate) fn popup(&mut self, mut popup: Popup) {
        popup.scope = self.place().scope;
        popup.was = popup.open.peek();
        self.popups.list.push(popup);
        self.scope_mut().extras = true;
    }
}

/// Whether `node` is `ancestor` or inside it.
pub(crate) fn contains(doc: &Document, ancestor: NodeId, node: NodeId) -> bool {
    let tree = doc.tree();
    let mut at = Some(node);
    while let Some(n) = at {
        if n == ancestor {
            return true;
        }
        at = tree.get(n).and_then(|n| n.parent());
    }
    false
}
