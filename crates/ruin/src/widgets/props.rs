//! Property grids: the divider every row follows, the stripes, rows that open, go back to their default or turn on
//! and off, and the search over them.

use crate::components::{self as c, PropsView, disable_controls, filter_props, icons, props_split, write_props_style};
use crate::document::{Document, EventKind, NodeId, User};

use crate::widgets::basic::set_label;
use crate::widgets::{Reply, Ui, Var};

impl Ui {
    /// A property grid: build its [`Ui::prop`]s and [`Ui::prop_group`]s in it, one under another, names in one
    /// column and what edits them in the other. The divider between the columns is dragged to share the room out, and
    /// every row follows it, however deep. [`Ui::props_with`] lets the app keep where it is, and search the rows.
    #[track_caller]
    pub fn props(&mut self, doc: &mut Document, parent: NodeId) -> NodeId {
        let view = self.var(PropsView::default());
        self.props_with(doc, parent, &view)
    }

    /// [`Ui::props`], shown as `view` says: where the divider is (two grids given the same view part at the same place)
    /// and what the rows are searched for. [`Ui::props_bar`] edits the search.
    #[track_caller]
    pub fn props_with(&mut self, doc: &mut Document, parent: NodeId, view: &Var<PropsView>) -> NodeId {
        let grid = self.component(doc, parent, &c::PROPS).node;
        let v = view.clone();
        let mut buf = String::new();
        self.effect(doc, move |doc| {
            buf.clear();
            write_props_style(v.with(|v| v.split), &mut buf);
            doc.set_attr(grid, "style", Some(&*buf).filter(|b| !b.is_empty()));
        });
        let held = self.var(false);
        // The whole divider shows, not one row's part of it, while the pointer drags it or rests on it.
        let (h, mut shown) = (held.clone(), false);
        self.tick(move |doc| {
            let now = h.peek() || on_divider(doc, grid);
            if now != shown {
                shown = now;
                doc.set_class(grid, "dividing", now);
            }
        });
        let v = view.clone();
        self.on(grid, move |doc, e| {
            let (x, y) = match e.kind {
                EventKind::Press { x, y } if has_class(doc, e.node, "ru-divide") => {
                    held.set(true);
                    (x, y)
                }
                EventKind::Drag { x, y } if held.peek() => (x, y),
                EventKind::Release => {
                    held.set(false);
                    return Reply::Unhandled;
                }
                _ => return Reply::Unhandled,
            };
            if let Some(split) = props_split(doc, grid, x, y)
                && v.with(|v| v.split != Some(split))
            {
                v.update(|v| v.split = Some(split));
            }
            Reply::Handled
        });
        let rows = self.prop_rows.get_or_insert_with(|| self.binds.var(0)).clone();
        let v = view.clone();
        self.effect(doc, move |doc| {
            _ = rows.get();
            v.with(|v| filter_props(doc, grid, v));
        });
        grid
    }

    /// A bar to put over a [`Ui::props_with`]: a box that searches its rows by name, and a button that leaves only
    /// those changed from their default ([`Ui::prop_or`]). Returns the bar.
    #[track_caller]
    pub fn props_bar(&mut self, doc: &mut Document, parent: NodeId, view: &Var<PropsView>) -> NodeId {
        let bar = self.component(doc, parent, &c::PROPS_BAR).node;
        let text = self.var(view.with(|v| v.filter.clone()));
        self.search(doc, bar, "Search properties", &text);
        // The box's text and the view's follow each other.
        let (t, v) = (text.clone(), view.clone());
        self.effect(doc, move |_| {
            let filter = t.get();
            if v.peek().filter != filter {
                v.update(|v| v.filter = filter);
            }
        });
        let v = view.clone();
        self.effect(doc, move |_| text.set(v.with(|v| v.filter.clone())));
        let (on, v) = (view.clone(), view.clone());
        let only = self.icon(icons::FILTER).tool(
            doc,
            bar,
            "",
            move || on.with(|v| v.modified_only),
            move |_| v.update(|v| v.modified_only = !v.modified_only),
        );
        doc.set_attr(only, "title", Some("Only what's changed from its default"));
        bar
    }

    /// A property grid's row named `name`: returns where what edits it goes (a [`Ui::drag`], a [`Ui::checkbox`],
    /// a [`Ui::combo`]... with an empty label, since the row names it).
    #[track_caller]
    pub fn prop(&mut self, doc: &mut Document, parent: NodeId, name: &str) -> NodeId {
        let made = self.component(doc, parent, &c::PROP);
        set_label(doc, &made, name);
        self.rows_changed();
        made.body.expect("a property has a value")
    }

    /// [`Ui::prop`] for `value`, with an arrow at the row's end while it isn't `default` that puts it back.
    #[track_caller]
    pub fn prop_or<T: Clone + PartialEq + 'static>(
        &mut self,
        doc: &mut Document,
        parent: NodeId,
        name: &str,
        value: &Var<T>,
        default: T,
    ) -> NodeId {
        let made = self.component(doc, parent, &c::PROP);
        set_label(doc, &made, name);
        let body = made.body.expect("a property has a value");
        let arrow = self.component(doc, body, &c::PROP_RESET).node;
        let grid = std::iter::successors(Some(parent), |&n| doc.tree().get(n)?.parent())
            .find(|&n| has_class(doc, n, "ru-props"));
        if let Some(grid) = grid {
            doc.set_class(grid, "gutter", true);
        }
        let rows = self.rows_changed();
        let (v, d) = (value.clone(), default.clone());
        self.effect(doc, move |doc| {
            let modified = v.with(|v| *v != d);
            doc.set_class(made.node, "modified", modified);
            doc.set_attr(arrow, "hidden", (!modified).then_some(""));
            if let Some(rows) = &rows {
                rows.update(|n| *n = n.wrapping_add(1));
            }
        });
        let v = value.clone();
        self.on_click(arrow, move |_| v.set(default.clone()));
        body
    }

    /// [`Ui::prop`] whose name is a checkbox for `on`: what edits the property takes input only while it's checked.
    #[track_caller]
    pub fn prop_when(&mut self, doc: &mut Document, parent: NodeId, name: &str, on: &Var<bool>) -> NodeId {
        let made = self.component(doc, parent, &c::PROP_CHECK);
        set_label(doc, &made, name);
        let body = made.body.expect("a property has a value");
        let o = on.clone();
        self.bind_class(doc, made.node, "on", move || o.get());
        let o = on.clone();
        self.bind_class(doc, made.node, "disabled", move || !o.get());
        if let Some(name) = made.fill {
            let o = on.clone();
            self.on_click(name, move |_| o.update(|on| *on = !*on));
        }
        // Its controls are built after this, and it hears of rows then too.
        let rows = self.rows_changed();
        let (o, mut was) = (on.clone(), false);
        self.effect(doc, move |doc| {
            if let Some(rows) = &rows {
                _ = rows.get();
            }
            let off = !o.get();
            if off || was {
                disable_controls(doc, body, off);
            }
            was = off;
        });
        self.rows_changed();
        body
    }

    /// A property grid's row with no name, as wide as the grid: a row of buttons, a curve, a note. Returns where that
    /// goes.
    #[track_caller]
    pub fn prop_wide(&mut self, doc: &mut Document, parent: NodeId) -> NodeId {
        let made = self.component(doc, parent, &c::PROP_WIDE);
        self.rows_changed();
        made.body.expect("a wide row has a place for what it holds")
    }

    /// A row with rows of its own, shown while `open` is, which its arrow changes. Returns where what's beside its name
    /// goes, and where its rows do.
    #[track_caller]
    pub fn prop_node(&mut self, doc: &mut Document, parent: NodeId, name: &str, open: &Var<bool>) -> (NodeId, NodeId) {
        let node = self.component(doc, parent, &c::PROP_NODE).node;
        let head = self.component(doc, node, &c::PROP_HEAD);
        set_label(doc, &head, name);
        let rows = self.component(doc, node, &c::PROP_ROWS).node;
        if let Some(name) = head.fill {
            let o = open.clone();
            self.on_click(name, move |_| o.update(|open| *open = !*open));
        }
        let o = open.clone();
        self.bind_class(doc, node, "open", move || o.get());
        self.follow_open(doc, open);
        (head.body.expect("a property has a value"), rows)
    }

    /// A group of a property grid's rows under a header that closes and opens it, open while `open` is: returns
    /// where its rows go.
    #[track_caller]
    pub fn prop_group(&mut self, doc: &mut Document, parent: NodeId, name: &str, open: &Var<bool>) -> NodeId {
        let rows = self.fold(doc, parent, &c::PROP_GROUP, name, open);
        self.follow_open(doc, open);
        rows
    }

    /// Notes that a property grid's rows came, went or moved, for its stripes and its search to follow.
    pub(crate) fn rows_changed(&mut self) -> Option<Var<u32>> {
        let rows = self.prop_rows.clone();
        if let Some(rows) = &rows {
            rows.update(|n| *n = n.wrapping_add(1));
        }
        rows
    }

    #[track_caller]
    fn follow_open(&mut self, doc: &mut Document, open: &Var<bool>) {
        let (rows, open) = (self.rows_changed(), open.clone());
        self.effect(doc, move |_| {
            _ = open.get();
            if let Some(rows) = &rows {
                rows.update(|n| *n = n.wrapping_add(1));
            }
        });
    }
}

fn has_class(doc: &Document, n: NodeId, class: &str) -> bool {
    let atom = doc.atoms().get(class);
    atom.is_some_and(|a| doc.tree().element(n).is_some_and(|e| e.has_class(a)))
}

/// Whether a pointer rests on the divider between the columns of property grid `grid`.
fn on_divider(doc: &Document, grid: NodeId) -> bool {
    let tree = doc.tree();
    let grid_of =
        |n| std::iter::successors(Some(n), |&n| tree.get(n)?.parent()).find(|&n| has_class(doc, n, "ru-props"));
    User::ALL
        .into_iter()
        .filter_map(|u| doc.hovered(u))
        .any(|n| has_class(doc, n, "ru-divide") && grid_of(n) == Some(grid))
}
