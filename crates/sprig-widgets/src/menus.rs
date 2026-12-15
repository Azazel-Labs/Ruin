//! Menus: a menu bar, its menus and submenus, their items, and context menus.

use sprig_bind::Var;
use sprig_components::{self as c, place_popup};
use sprig_document::{Document, EventKind, NodeId};

use crate::basic::set_label;
use crate::popups::{Hover, Popup};
use crate::{Reply, Ui};

impl Ui {
    /// A menu bar: build its [`Ui::menu`]s in it. One opens with a click, and while it's open, moving the pointer
    /// over another opens that one instead; choosing an item, a press outside or Escape closes it.
    #[track_caller]
    pub fn menu_bar(&mut self, doc: &mut Document, parent: NodeId) -> NodeId {
        self.component(doc, parent, &c::MENU_BAR).node
    }

    /// A menu: a header that opens a popup, which this returns to build its items, separators and submenus in. In
    /// a [`Ui::menu_bar`] it opens below its header; in another menu's popup it's a submenu, opening beside it when
    /// the pointer rests on it.
    #[track_caller]
    pub fn menu(&mut self, doc: &mut Document, parent: NodeId, label: &str) -> NodeId {
        let in_bar = has_class(doc, parent, "sp-menubar");
        let submenu = has_class(doc, parent, "sp-popup");
        let made = self.component(doc, parent, &c::MENU);
        set_label(doc, &made, label);
        let head = made.handle.expect("a menu has a header");
        let popup = made.body.expect("a menu has a popup");
        c::menu::tab_stop(doc, made.node);
        let open = self.var(false);
        let o = open.clone();
        self.bind_class(doc, made.node, "open", move || o.get());
        let o = open.clone();
        let shared = self.shared.clone();
        self.on(head, move |_, e| {
            if e.kind != EventKind::Activated || e.node != head {
                return Reply::Unhandled;
            }
            let now = !o.peek();
            o.set(now);
            if now {
                shared.menu_focus(
                    e.user,
                    c::menu::Focus::Edge {
                        popup,
                        last: false,
                        fallback: Some(head),
                    },
                );
            }
            Reply::Handled
        });
        let hover = if in_bar {
            Hover::Switch
        } else if submenu {
            Hover::Open
        } else {
            Hover::Off
        };
        self.popup(Popup {
            menu: true,
            scope: 0,
            area: made.node,
            open,
            group: (in_bar || submenu).then_some(parent),
            head: Some(head),
            hover,
            back: self.var((!submenu).then_some(head)),
            place: Box::new(move |doc| {
                let Some(r) = doc.drawn_rect(head) else { return };
                if submenu {
                    place_popup(doc, popup, (r.x + r.w, r.y - 5.0), 0.0);
                } else {
                    place_popup(doc, popup, (r.x, r.y + r.h), r.h);
                }
            }),
            was: false,
        });
        popup
    }

    /// A menu's item, showing `shortcut` (its keys' text, or `""`) at its end: choosing it runs `click` and closes
    /// the menus it's in.
    #[track_caller]
    pub fn menu_item(
        &mut self,
        doc: &mut Document,
        parent: NodeId,
        label: &str,
        shortcut: &str,
        mut click: impl FnMut(&mut Document) + 'static,
    ) -> NodeId {
        let node = self.item(doc, parent, label, shortcut);
        let shared = self.shared.clone();
        self.on(node, move |doc, e| {
            if e.kind == EventKind::Activated && e.node == node {
                click(doc);
                shared.close_popups(e.user);
                Reply::Handled
            } else {
                Reply::Unhandled
            }
        });
        node
    }

    /// A menu's item with a mark for `value`, which choosing it turns over.
    #[track_caller]
    pub fn menu_check(
        &mut self,
        doc: &mut Document,
        parent: NodeId,
        label: &str,
        shortcut: &str,
        value: &Var<bool>,
    ) -> NodeId {
        let v = value.clone();
        let node = self.menu_item(doc, parent, label, shortcut, move |_| v.update(|on| *on = !*on));
        let v = value.clone();
        self.bind_class(doc, node, "on", move || v.get());
        node
    }

    #[track_caller]
    fn item(&mut self, doc: &mut Document, parent: NodeId, label: &str, shortcut: &str) -> NodeId {
        let made = self.component(doc, parent, &c::MENU_ITEM);
        set_label(doc, &made, label);
        if let Some(v) = made.value {
            doc.set_text(v, shortcut);
        }
        made.node
    }

    /// A menu requested by right click, Context Menu or Shift+F10 on element `on`: returns its
    /// popup, put in `parent`, to build its items in.
    #[track_caller]
    pub fn context_menu(&mut self, doc: &mut Document, parent: NodeId, on: NodeId) -> NodeId {
        let made = self.component(doc, parent, &c::POPUP);
        let popup = made.node;
        doc.set_attr(popup, "navkeys", Some("app"));
        let open = self.var(false);
        let o = open.clone();
        self.bind_class(doc, popup, "open", move || o.get());
        let at = std::rc::Rc::new(std::cell::Cell::new((0.0f32, 0.0f32)));
        let (o, a) = (open.clone(), at.clone());
        let back = self.var(Some(on));
        let restore = back.clone();
        let shared = self.shared.clone();
        self.on(on, move |_, e| match e.kind {
            EventKind::ContextMenu { x, y, keyboard } => {
                // A menu attached to a container restores the focused descendant that invoked it.
                let invoker = if keyboard { e.node } else { on };
                restore.set(Some(invoker));
                a.set((x, y));
                o.set(true);
                shared.menu_focus(
                    e.user,
                    c::menu::Focus::Edge {
                        popup,
                        last: false,
                        fallback: Some(invoker),
                    },
                );
                Reply::Handled
            }
            _ => Reply::Unhandled,
        });
        self.popup(Popup {
            menu: true,
            scope: 0,
            area: popup,
            open,
            group: None,
            head: None,
            hover: Hover::Off,
            back,
            place: Box::new(move |doc| place_popup(doc, popup, at.get(), 0.0)),
            was: false,
        });
        popup
    }
}

pub(crate) use sprig_components::menu::has_class;
