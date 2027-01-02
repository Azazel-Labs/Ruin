//! Property grids: the divider every row follows, the stripes, rows that open, go back to their default or turn on
//! and off, and the search over them.

use std::cell::Cell;
use std::rc::Rc;

use crate::components::{
    self as c, Made, PropsView, disable_controls, filter_props, icons, props_gutter, props_split, write_props_style,
};
use crate::document::{Document, EventKind, NodeId, User};

use crate::widgets::basic::set_label;
use crate::widgets::{Reply, Ui, Var, While};

/// A property grid's row: its name, and what else [`Ui::prop`] and the rest show of it. A name is one too
/// (`"Speed".into()`), so the rows take either.
///
/// ```
/// use ruin::document::Document;
/// use ruin::widgets::{DragSpec, Prop, Ui};
///
/// let mut doc = Document::new();
/// let mut ui = Ui::new(&mut doc);
/// let root = ui.root();
/// let (fog, density) = (ui.var(true), ui.var(0.5f32));
/// let grid = ui.props(&mut doc, root);
/// let row = Prop::new("Density").tip("How thick the fog is").when(&fog);
/// let value = ui.prop(&mut doc, grid, row);
/// ui.drag(&mut doc, value, "", &density, DragSpec::default().range(0.0, 1.0));
/// ```
pub struct Prop {
    name: String,
    tip: Option<String>,
    enabled: Option<While>,
    mixed: Option<While>,
    /// Whether it's changed from its default, and what puts it back.
    modified: Option<(While, Box<dyn FnMut()>)>,
    when: Option<Var<bool>>,
    /// It's a list's row: what takes it out of the list.
    pub(crate) remove: Option<Box<dyn FnMut()>>,
}

impl Prop {
    /// A row called `name`.
    pub fn new(name: impl Into<String>) -> Prop {
        Prop {
            name: name.into(),
            tip: None,
            enabled: None,
            mixed: None,
            modified: None,
            when: None,
            remove: None,
        }
    }

    /// Shows `tip` once the pointer has rested on the name.
    pub fn tip(self, tip: impl Into<String>) -> Prop {
        Prop {
            tip: Some(tip.into()),
            ..self
        }
    }

    /// What edits it takes input only while `enabled` is true, and is dimmed while it isn't.
    pub fn enabled(self, enabled: impl FnMut() -> bool + 'static) -> Prop {
        Prop {
            enabled: Some(Box::new(enabled)),
            ..self
        }
    }

    /// While `mixed` is true, several objects are being edited and their values differ: the row says "Multiple
    /// values" rather than show one of them. [`Ui::prop_many`] does this for a list of values.
    pub fn mixed(self, mixed: impl FnMut() -> bool + 'static) -> Prop {
        Prop {
            mixed: Some(Box::new(mixed)),
            ..self
        }
    }

    /// The property has a default, and while `modified` is true it's changed from it: an arrow at the row's end puts
    /// it back, with `reset`. [`Ui::prop_or`] does this for a value.
    pub fn modified(self, modified: impl FnMut() -> bool + 'static, reset: impl FnMut() + 'static) -> Prop {
        Prop {
            modified: Some((Box::new(modified), Box::new(reset))),
            ..self
        }
    }

    /// The name is a checkbox for `on`, and what edits the property takes input only while it's checked: an override,
    /// or a setting that may be left alone. The name of a row that opens ([`Ui::prop_node`]) does that instead, so
    /// put a checkbox beside it.
    pub fn when(self, on: &Var<bool>) -> Prop {
        Prop {
            when: Some(on.clone()),
            ..self
        }
    }
}

impl std::fmt::Debug for Prop {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Prop")
            .field("name", &self.name)
            .field("tip", &self.tip)
            .field("when", &self.when)
            .finish_non_exhaustive()
    }
}

impl From<&str> for Prop {
    fn from(name: &str) -> Prop {
        Prop::new(name)
    }
}

/// An item of a list of names, as iterating over it gives.
impl From<&&str> for Prop {
    fn from(name: &&str) -> Prop {
        Prop::new(*name)
    }
}

impl From<&String> for Prop {
    fn from(name: &String) -> Prop {
        Prop::new(name.as_str())
    }
}

impl From<String> for Prop {
    fn from(name: String) -> Prop {
        Prop::new(name)
    }
}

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
            v.with(|v| {
                filter_props(doc, grid, v);
                props_gutter(doc, grid, v.is_filtering());
            });
        });
        grid
    }

    /// A bar to put over a [`Ui::props_with`]: a box that searches its rows by name, and a button that leaves only
    /// those changed from their default ([`Ui::prop_or`]). Returns the bar.
    #[track_caller]
    pub fn props_bar(&mut self, doc: &mut Document, parent: NodeId, view: &Var<PropsView>) -> NodeId {
        let bar = self.component(doc, parent, &c::PROPS_BAR).node;
        let text = self.var(view.with(|v| v.filter.clone()));
        let search = self.search(doc, bar, "", &text);
        if let Some(field) = Made::find(doc, search, &c::SEARCH).body {
            doc.set_attr_word(field, "placeholder", "Search properties");
        }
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
        doc.set_attr_word(only, "title", "Only what's changed from its default");
        bar
    }

    /// A property grid's row, a name or a [`Prop`]: returns where what edits it goes (a [`Ui::drag`], a
    /// [`Ui::checkbox`], a [`Ui::combo`]... with an empty label, since the row names it).
    #[track_caller]
    pub fn prop(&mut self, doc: &mut Document, parent: NodeId, prop: impl Into<Prop>) -> NodeId {
        let made = self.prop_parts(doc, parent, prop.into(), false);
        made.body.expect("a property has a value")
    }

    /// [`Ui::prop`] for `value`, with an arrow at the row's end while it isn't `default` that puts it back.
    #[track_caller]
    pub fn prop_or<T: Clone + PartialEq + 'static>(
        &mut self,
        doc: &mut Document,
        parent: NodeId,
        prop: impl Into<Prop>,
        value: &Var<T>,
        default: T,
    ) -> NodeId {
        let (v, d) = (value.clone(), default.clone());
        let to = value.clone();
        let prop = prop
            .into()
            .modified(move || v.with(|v| *v != d), move || to.set(default.clone()));
        self.prop(doc, parent, prop)
    }

    /// [`Ui::prop`] whose name is a checkbox for `on` ([`Prop::when`]): what edits the property takes input only while
    /// it's checked.
    #[track_caller]
    pub fn prop_when(&mut self, doc: &mut Document, parent: NodeId, prop: impl Into<Prop>, on: &Var<bool>) -> NodeId {
        self.prop(doc, parent, prop.into().when(on))
    }

    /// A row for the same property of several objects: returns where what edits it goes, and the one value for that to
    /// edit, whose changes are made to all of `values`. While they differ, the row says "Multiple values". Nothing
    /// is built when there are none.
    #[track_caller]
    pub fn prop_many<T: Clone + PartialEq + 'static>(
        &mut self,
        doc: &mut Document,
        parent: NodeId,
        prop: impl Into<Prop>,
        values: &[Var<T>],
    ) -> Option<(NodeId, Var<T>)> {
        let first = values.first()?.clone();
        let one = self.var(first.peek());
        let all: Rc<[Var<T>]> = values.into();
        let (f, vs) = (first.clone(), all.clone());
        let mixed = move || f.with(|f| vs.iter().any(|v| v.with(|v| v != f)));
        let node = self.prop(doc, parent, prop.into().mixed(mixed));
        let (f, o) = (first.clone(), one.clone());
        self.effect(doc, move |_| o.set(f.get()));
        // The app's change to the first gets here through the effect above, and is none to the others.
        let o = one.clone();
        self.effect(doc, move |_| {
            let v = o.get();
            if first.peek_with(|f| *f != v) {
                for each in all.iter() {
                    each.set(v.clone());
                }
            }
        });
        Some((node, one))
    }

    /// A row of `prop`'s, with what it shows and does besides what edits it: the first of a [`c::PROP_NODE`] when
    /// it's a `head`.
    #[track_caller]
    pub(crate) fn prop_parts(&mut self, doc: &mut Document, parent: NodeId, prop: Prop, head: bool) -> Made {
        let Prop {
            name,
            tip,
            mut enabled,
            mixed,
            modified,
            when,
            remove,
        } = prop;
        let kind = match (head || remove.is_some(), &when) {
            (true, _) => &c::PROP_HEAD,
            (_, Some(_)) => &c::PROP_CHECK,
            _ => &c::PROP,
        };
        let made = self.component(doc, parent, kind);
        let node = made.node;
        set_label(doc, &made, &name);
        let body = made.body.expect("a property has a value");
        if let Some(mut remove) = remove {
            doc.set_class(node, "item", true);
            doc.set_class(node, "leaf", !head);
            let cross = self.component(doc, body, &c::PROP_REMOVE).node;
            self.on_click(cross, move |_| remove());
        }
        // No `map`: a closure of this file's would be where the arrow says it was built.
        let mut modified = match modified {
            Some((modified, mut reset)) => {
                let arrow = self.component(doc, body, &c::PROP_RESET).node;
                self.on_click(arrow, move |_| reset());
                Some((modified, arrow))
            }
            None => None,
        };
        if let (Some(tip), Some(name)) = (tip, made.fill) {
            self.tooltip(doc, node, name, &tip);
        }
        if let Some(mixed) = mixed {
            self.bind_class(doc, node, "mixed", mixed);
        }
        let usable = Rc::new(Cell::new(true));
        if let (Some(name), Some(on), false) = (made.fill, &when, head) {
            let (on, usable) = (on.clone(), usable.clone());
            self.on_click(name, move |_| {
                if usable.get() {
                    on.update(|on| *on = !*on);
                }
            });
        }
        let rows = self.rows_changed();
        let turns = enabled.is_some() || when.is_some();
        if turns || modified.is_some() {
            let (mut was_off, mut was_modified) = (false, false);
            self.effect(doc, move |doc| {
                // Its controls are built after this, and it hears of rows then too.
                if let Some(rows) = rows.as_ref().filter(|_| turns) {
                    _ = rows.get();
                }
                let enabled = enabled.as_mut().is_none_or(|e| e());
                usable.set(enabled);
                let on = when.as_ref().is_none_or(Var::get);
                doc.set_class(node, "on", on && when.is_some());
                let off = !(enabled && on);
                doc.set_class(node, "disabled", off);
                if off || was_off {
                    disable_controls(doc, body, off);
                }
                was_off = off;
                let Some((modified, arrow)) = &mut modified else { return };
                let modified = modified();
                doc.set_class(node, "modified", modified);
                doc.set_attr(*arrow, "hidden", (!(modified && enabled)).then_some(""));
                // A search may be for what's changed.
                if let Some(rows) = rows.as_ref().filter(|_| modified != was_modified) {
                    rows.update(|n| *n = n.wrapping_add(1));
                }
                was_modified = modified;
            });
            self.rows_changed();
        }
        made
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
    pub fn prop_node(
        &mut self,
        doc: &mut Document,
        parent: NodeId,
        prop: impl Into<Prop>,
        open: &Var<bool>,
    ) -> (NodeId, NodeId) {
        let (_, head, rows) = self.node_parts(doc, parent, prop.into(), open);
        if let Some(name) = head.fill {
            let o = open.clone();
            self.on_click(name, move |_| o.update(|open| *open = !*open));
        }
        (head.body.expect("a property has a value"), rows)
    }

    /// A row with rows of its own, shown while `open` is: it, its first row and where its others go.
    #[track_caller]
    pub(crate) fn node_parts(
        &mut self,
        doc: &mut Document,
        parent: NodeId,
        prop: Prop,
        open: &Var<bool>,
    ) -> (NodeId, Made, NodeId) {
        let node = self.component(doc, parent, &c::PROP_NODE).node;
        let head = self.prop_parts(doc, node, prop, true);
        let rows = self.component(doc, node, &c::PROP_ROWS).node;
        let o = open.clone();
        self.bind_class(doc, node, "open", move || o.get());
        self.follow_open(doc, open);
        (node, head, rows)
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
