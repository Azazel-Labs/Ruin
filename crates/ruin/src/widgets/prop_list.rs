//! A property grid's lists: a row that says how many there are and adds to them, and a row an item, dragged to
//! another place, taken out, or copied from its menu.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::panic::Location;
use std::rc::Rc;

use crate::components::{DRAG_THRESHOLD, icons};
use crate::document::{Document, EventKind, NodeId};

use crate::widgets::{BuildRow, Prop, Reply, Ui, Var};

/// A list being edited, and which of its rows is which.
struct List<T> {
    items: Var<Vec<T>>,
    /// Each item's own number, by its place: a row stays its item's as the list moves it.
    ids: RefCell<Vec<u64>>,
    next: Cell<u64>,
    new: RefCell<Box<dyn FnMut() -> T>>,
    /// Each item's element, its rows included, and its own row's.
    nodes: RefCell<HashMap<u64, (NodeId, NodeId)>>,
    /// The item whose menu was asked for last.
    menu: Cell<Option<u64>>,
    /// The item being dragged, and how far down the page the pointer is.
    held: Cell<Option<(u64, f32)>>,
    /// An item was dragged this update: letting go of it is no click.
    dragged: Cell<bool>,
}

impl<T: Clone + PartialEq + 'static> List<T> {
    /// Makes there be a number for each of `n` items. What the app did to the list itself is read as changes to its
    /// items where they are.
    fn number(&self, n: usize) {
        let mut ids = self.ids.borrow_mut();
        while ids.len() < n {
            ids.push(self.id());
        }
        ids.truncate(n);
    }

    fn id(&self) -> u64 {
        self.next.replace(self.next.get() + 1)
    }

    /// Where item `id` is.
    fn at(&self, id: u64) -> Option<usize> {
        self.ids.borrow().iter().position(|&i| i == id)
    }

    /// Changes the list and its items' numbers in step.
    fn change(&self, f: impl FnOnce(&mut Vec<T>, &mut Vec<u64>)) {
        self.number(self.items.peek_with(Vec::len));
        self.items.update(|items| f(items, &mut self.ids.borrow_mut()));
    }

    /// Puts a new item before item `before`, or last.
    fn insert(&self, before: Option<u64>) {
        let item = (self.new.borrow_mut())();
        let id = self.id();
        self.change(|items, ids| {
            let at = before
                .and_then(|b| ids.iter().position(|&i| i == b))
                .unwrap_or(items.len());
            items.insert(at, item);
            ids.insert(at, id);
        });
    }

    fn duplicate(&self, id: u64) {
        let (Some(at), copy) = (self.at(id), self.id()) else {
            return;
        };
        self.change(|items, ids| {
            if let Some(item) = items.get(at).cloned() {
                items.insert(at + 1, item);
                ids.insert(at + 1, copy);
            }
        });
    }

    fn remove(&self, id: u64) {
        let Some(at) = self.at(id) else { return };
        self.change(|items, ids| {
            if at < items.len() {
                items.remove(at);
                ids.remove(at);
            }
        });
    }

    /// Takes item `id` out and puts it back at `to`, counted without it.
    fn shift(&self, id: u64, to: usize) {
        let Some(from) = self.at(id).filter(|&from| from != to) else {
            return;
        };
        self.change(|items, ids| {
            if from < items.len() && to < items.len() {
                let item = items.remove(from);
                items.insert(to, item);
                let id = ids.remove(from);
                ids.insert(to, id);
            }
        });
    }

    fn step(&self, id: u64, down: bool) {
        let to = self
            .at(id)
            .and_then(|at| if down { at.checked_add(1) } else { at.checked_sub(1) });
        if let Some(to) = to {
            self.shift(id, to);
        }
    }

    /// The items' elements, in their order.
    fn elements(&self) -> Vec<(NodeId, NodeId)> {
        let nodes = self.nodes.borrow();
        self.ids
            .borrow()
            .iter()
            .filter_map(|id| nodes.get(id).copied())
            .collect()
    }

    /// Where a row let go of at `y` lands: after every item whose middle is above it.
    fn land(&self, doc: &Document, y: f32) -> usize {
        let above = |&&(n, _): &&(NodeId, NodeId)| doc.drawn_rect(n).is_some_and(|r| r.y + r.h / 2.0 < y);
        self.elements().iter().filter(above).count()
    }

    /// Shows which row is dragged, and where it would land.
    fn mark(&self, doc: &mut Document) {
        let mark = self
            .held
            .get()
            .and_then(|(id, y)| Some((self.at(id)?, self.land(doc, y))));
        let moves = mark.filter(|&(from, to)| to != from && to != from + 1);
        let nodes = self.elements();
        for (k, &(whole, row)) in nodes.iter().enumerate() {
            doc.set_class(row, "dragging", mark.is_some_and(|m| m.0 == k));
            doc.set_class(whole, "drop-before", moves.is_some_and(|m| m.1 == k));
            let last = k + 1 == nodes.len();
            doc.set_class(whole, "drop-after", last && moves.is_some_and(|m| m.1 == k + 1));
        }
    }

    /// Puts the row that was dragged where the pointer let go of it.
    fn drop_held(&self, doc: &mut Document) {
        let Some((id, y)) = self.held.get() else { return };
        let to = self.land(doc, y);
        self.held.set(None);
        self.mark(doc);
        if let Some(from) = self.at(id) {
            self.shift(id, if to > from { to - 1 } else { to });
        }
    }
}

/// What an item's menu does to the list, given the item's number.
type OfItem<T> = fn(&List<T>, u64);

/// What builds an item's value, or its rows.
type BuildItem<T> = Rc<RefCell<BuildRow<T>>>;

impl Ui {
    /// A list of things: a row that says how many there are, with buttons that add one (made by `new`) and empty it,
    /// and under it a row an item, which `item` builds the value of, given the UI, the page, where it goes and the
    /// item to edit. An item's row is dragged by its grip to another place; its cross takes it out, and its context
    /// menu inserts, duplicates and moves it. Closed at first. Returns the list's element.
    ///
    /// ```
    /// use ruin::document::Document;
    /// use ruin::widgets::{DragSpec, Ui};
    ///
    /// let mut doc = Document::new();
    /// let mut ui = Ui::new(&mut doc);
    /// let root = ui.root();
    /// let waves = ui.var(vec![3, 5]);
    /// let grid = ui.props(&mut doc, root);
    /// ui.prop_list(&mut doc, grid, "Waves", &waves, || 1, |ui, doc, at, n| {
    ///     ui.drag_int(doc, at, "", &n, DragSpec::int());
    /// });
    /// ```
    #[track_caller]
    pub fn prop_list<T: Clone + PartialEq + 'static>(
        &mut self,
        doc: &mut Document,
        parent: NodeId,
        prop: impl Into<Prop>,
        items: &Var<Vec<T>>,
        new: impl FnMut() -> T + 'static,
        item: impl FnMut(&mut Ui, &mut Document, NodeId, Var<T>) + 'static,
    ) -> NodeId {
        self.list_of(
            doc,
            parent,
            prop.into(),
            items,
            Box::new(new),
            Rc::new(RefCell::new(item)),
            None,
        )
    }

    /// [`Ui::prop_list`] for items with rows of their own: `rows` builds an item's, shown once its arrow has opened
    /// it.
    #[track_caller]
    #[expect(
        clippy::too_many_arguments,
        reason = "each is one of the list's parts, as `prop_list`'s are"
    )]
    pub fn prop_list_nodes<T: Clone + PartialEq + 'static>(
        &mut self,
        doc: &mut Document,
        parent: NodeId,
        prop: impl Into<Prop>,
        items: &Var<Vec<T>>,
        new: impl FnMut() -> T + 'static,
        item: impl FnMut(&mut Ui, &mut Document, NodeId, Var<T>) + 'static,
        rows: impl FnMut(&mut Ui, &mut Document, NodeId, Var<T>) + 'static,
    ) -> NodeId {
        let rows: BuildItem<T> = Rc::new(RefCell::new(rows));
        let item = Rc::new(RefCell::new(item));
        self.list_of(doc, parent, prop.into(), items, Box::new(new), item, Some(rows))
    }

    #[track_caller]
    #[expect(
        clippy::too_many_arguments,
        reason = "each is one of the list's parts, as `prop_list`'s are"
    )]
    fn list_of<T: Clone + PartialEq + 'static>(
        &mut self,
        doc: &mut Document,
        parent: NodeId,
        prop: Prop,
        items: &Var<Vec<T>>,
        new: Box<dyn FnMut() -> T>,
        item: BuildItem<T>,
        rows: Option<BuildItem<T>>,
    ) -> NodeId {
        let site = Location::caller();
        let list = Rc::new(List {
            items: items.clone(),
            ids: RefCell::default(),
            next: Cell::new(0),
            new: RefCell::new(new),
            nodes: RefCell::default(),
            menu: Cell::new(None),
            held: Cell::new(None),
            dragged: Cell::new(false),
        });
        let open = self.var(false);
        let (node, head, under) = self.node_parts(doc, parent, prop, &open);
        if let Some(name) = head.fill {
            let o = open.clone();
            self.on_click(name, move |_| o.update(|open| *open = !*open));
        }
        let beside = head.body.expect("a property has a value");
        let v = items.clone();
        self.text(doc, beside, move || {
            let n = v.with(Vec::len);
            format!("{n} {}", if n == 1 { "item" } else { "items" })
        });
        let (l, o) = (list.clone(), open.clone());
        let add = self.icon(icons::PLUS).tool(
            doc,
            beside,
            "",
            || false,
            move |_| {
                l.insert(None);
                // To see the one that was added.
                o.set(true);
            },
        );
        self.tooltip(doc, node, add, "Add one");
        let l = list.clone();
        let clear = self.icon(icons::TRASH).tool(
            doc,
            beside,
            "",
            || false,
            move |_| {
                l.change(|items, ids| {
                    items.clear();
                    ids.clear();
                });
            },
        );
        self.tooltip(doc, node, clear, "Remove all");

        // Each item's number and its place, for the rows to follow.
        let places = self.var(Vec::<(u64, usize)>::new());
        let (l, p) = (list.clone(), places.clone());
        self.effect(doc, move |_| {
            l.number(l.items.with(Vec::len));
            p.set(l.ids.borrow().iter().enumerate().map(|(at, &id)| (id, at)).collect());
        });
        let l = list.clone();
        self.each(
            doc,
            under,
            &places,
            |p| p.0,
            move |ui, doc, under, place| {
                ui.parts_at(site, |ui| ui.list_item(doc, under, &l, &place, &item, rows.as_ref()));
            },
        );
        let l = list.clone();
        self.tick(move |_| l.dragged.set(l.held.get().is_some()));

        let menu = self.context_menu(doc, node, under);
        let does: [(&str, OfItem<T>); 5] = [
            ("Insert above", |l, id| l.insert(Some(id))),
            ("Duplicate", |l, id| l.duplicate(id)),
            ("Move up", |l, id| l.step(id, false)),
            ("Move down", |l, id| l.step(id, true)),
            ("Remove", |l, id| l.remove(id)),
        ];
        for (name, does) in does {
            let l = list.clone();
            self.menu_item(doc, menu, name, "", move |_| {
                if let Some(id) = l.menu.get() {
                    does(&l, id);
                }
            });
        }
        node
    }

    /// The row of the item whose number and place is `place`.
    #[track_caller]
    fn list_item<T: Clone + PartialEq + 'static>(
        &mut self,
        doc: &mut Document,
        parent: NodeId,
        list: &Rc<List<T>>,
        place: &Var<(u64, usize)>,
        item: &BuildItem<T>,
        rows: Option<&BuildItem<T>>,
    ) {
        let (id, at) = place.peek();
        let Some(value) = list.items.peek_with(|items| items.get(at).cloned()) else {
            return;
        };
        let value = self.var(value);
        let mut prop = Prop::new(at.to_string());
        let l = list.clone();
        prop.remove = Some(Box::new(move || l.remove(id)));
        let (whole, head, under) = if rows.is_some() {
            let open = self.var(false);
            let (node, head, under) = self.node_parts(doc, parent, prop, &open);
            if let Some(name) = head.fill {
                let l = list.clone();
                self.on_click(name, move |_| {
                    if !l.dragged.get() {
                        open.update(|open| *open = !*open);
                    }
                });
            }
            (node, head, Some(under))
        } else {
            let made = self.prop_parts(doc, parent, prop, false);
            (made.node, made, None)
        };
        if let Some(label) = head.label {
            let p = place.clone();
            self.bind_text(doc, label, move || p.get().1);
        }
        list.nodes.borrow_mut().insert(id, (whole, head.node));
        let l = list.clone();
        self.on_drop(move || _ = l.nodes.borrow_mut().remove(&id));

        // The item and the value its widgets edit follow each other, wherever the item has gone.
        let (l, v) = (list.clone(), value.clone());
        self.effect(doc, move |_| {
            let now = l.items.with(|items| l.at(id).and_then(|at| items.get(at).cloned()));
            if let Some(now) = now {
                v.set(now);
            }
        });
        let (l, v) = (list.clone(), value.clone());
        self.effect(doc, move |_| {
            v.with(|v| {
                let differs = |at: &usize| l.items.peek_with(|items| items.get(*at).is_some_and(|i| i != v));
                if let Some(at) = l.at(id).filter(differs) {
                    l.items.update(|items| items[at] = v.clone());
                }
            });
        });

        let l = list.clone();
        self.on(whole, move |_, e| {
            if let EventKind::ContextMenu { .. } = e.kind {
                l.menu.set(Some(id));
            }
            Reply::Unhandled
        });
        if let Some(name) = head.fill {
            let l = list.clone();
            let mut from = (0.0f32, 0.0f32);
            self.on(name, move |doc, e| {
                match e.kind {
                    EventKind::Press { x, y } => {
                        from = (x, y);
                        return Reply::Unhandled;
                    }
                    // A click may move a little.
                    EventKind::Drag { x, y }
                        if l.held.get().is_some() || (x - from.0).hypot(y - from.1) > DRAG_THRESHOLD =>
                    {
                        l.held.set(Some((id, y)));
                        l.dragged.set(true);
                        l.mark(doc);
                    }
                    EventKind::Release if l.held.get().is_some() => l.drop_held(doc),
                    _ => return Reply::Unhandled,
                }
                Reply::Handled
            });
        }
        let beside = head.body.expect("a property has a value");
        self.app_code(|ui| {
            (item.borrow_mut())(ui, doc, beside, value.clone());
            if let (Some(rows), Some(under)) = (rows, under) {
                (rows.borrow_mut())(ui, doc, under, value);
            }
        });
    }
}
