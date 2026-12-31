//! Menus: a menu bar, its menus and submenus, their items, and context menus.

use crate::bind::Var;
use crate::components::{self as c, PopupSide, place_popup};
use crate::document::{Document, EventKind, NodeId, Rect};

use crate::widgets::basic::set_label;
use crate::widgets::popups::{Hover, Popup};
use crate::widgets::{Reply, Ui};

impl Ui {
    /// A menu bar: build its [`Ui::menu`]s in it. One opens with a click, and while it's open, moving the pointer
    /// over another opens that one instead; choosing an item, a press outside or Escape closes it.
    ///
    /// ```
    /// # use ruin::widgets::{Ui, ui};
    /// # let mut doc = ruin::Document::new();
    /// # let mut ui = Ui::new(&mut doc);
    /// # let app = ui.root();
    /// let (grid, quit) = (ui.var(true), ui.var(false));
    /// ui! { &mut ui, &mut doc, app; [grid, quit]
    ///     menu_bar() {
    ///         menu("File") {
    ///             menu("Open recent") { menu_item("harbor.map", "") } // a submenu
    ///             separator()
    ///             menu_item("Quit", "Ctrl+Q") => quit.set(true)
    ///         }
    ///         menu("View") { menu_check("Grid", "Ctrl+G", grid) }
    ///     }
    /// }
    /// # ui.update(&mut doc);
    /// ```
    #[track_caller]
    pub fn menu_bar(&mut self, doc: &mut Document, parent: NodeId) -> NodeId {
        self.component(doc, parent, &c::MENU_BAR).node
    }

    /// A menu: a header that opens a popup, which this returns to build its items, separators and submenus in. In
    /// a [`Ui::menu_bar`] it opens below its header; in another menu's popup it's a submenu, opening beside it when
    /// the pointer rests on it.
    #[track_caller]
    pub fn menu(&mut self, doc: &mut Document, parent: NodeId, label: &str) -> NodeId {
        let in_bar = has_class(doc, parent, "ru-menubar");
        let submenu = has_class(doc, parent, "ru-popup");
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
            place: Box::new(move |doc, avoid| {
                let r = doc.drawn_rect(head)?;
                if submenu {
                    // Its first item level with the item it opens from.
                    let at = Rect { y: r.y - 5.0, ..r };
                    place_popup(doc, popup, at, PopupSide::Right, 0.0, avoid)
                } else {
                    place_popup(doc, popup, r, PopupSide::Below, 0.0, avoid)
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
    ///
    /// ```
    /// # use ruin::widgets::{Ui, ui};
    /// # let mut doc = ruin::Document::new();
    /// # let mut ui = Ui::new(&mut doc);
    /// # let app = ui.root();
    /// let dropped = ui.var(false);
    /// ui! { &mut ui, &mut doc, app; [dropped]
    ///     sword @ button("Sword")
    ///     context_menu(sword) {
    ///         menu_item("Drop", "") => dropped.set(true)
    ///     }
    /// }
    /// # ui.update(&mut doc);
    /// ```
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
        self.on(on, move |doc, e| match e.kind {
            EventKind::ContextMenu { x, y, keyboard } => {
                // This one, not a text field's own.
                doc.close_edit_menu(e.user);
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
            place: Box::new(move |doc, avoid| {
                let (x, y) = at.get();
                place_popup(doc, popup, Rect { x, y, w: 0.0, h: 0.0 }, PopupSide::Below, 0.0, avoid)
            }),
            was: false,
        });
        popup
    }
}

pub(crate) use crate::components::menu::has_class;
