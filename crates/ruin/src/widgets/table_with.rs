//! A table whose cells hold widgets: a row is built as it scrolls into view and taken away as it leaves, and an
//! edit in a cell goes back to the app's rows.

use ruin_css::sort::Sort as _;
use std::cell::{Cell, RefCell};
use std::cmp::Ordering;
use std::collections::HashSet;
use std::panic::Location;
use std::rc::Rc;

use crate::bind::Var;
use crate::components as c;
use crate::document::{Document, NodeId, User};

use crate::widgets::basic::set_label;
use crate::widgets::popups::contains;
use crate::widgets::{TableVars, Ui};

/// A row's height until one has been drawn.
const ROW: f32 = 24.0;

/// A built row: its own number, which stays its item's as the rows change, and its item's index.
type Place = (u64, usize);

/// A row that's built.
struct Built<T> {
    node: NodeId,
    place: Var<Place>,
    /// Its item as its cells have it.
    item: Var<T>,
    /// Its item as the app's rows had it last.
    known: RefCell<T>,
    /// Its item was taken out of the rows: what its cells say goes nowhere.
    lost: Cell<bool>,
}

struct Table<T> {
    rows: Var<Vec<T>>,
    /// The rows' version and length when they were last read, or written from a cell.
    seen: Cell<u64>,
    len: Cell<usize>,
    built: RefCell<Vec<Rc<Built<T>>>>,
    resort: Cell<bool>,
}

impl<T: Clone + PartialEq + 'static> Table<T> {
    /// When the app changed the rows, finds each built row's item in them again.
    fn follow(&self, doc: &Document) {
        let version = self.rows.version();
        if self.seen.replace(version) == version {
            return;
        }
        self.resort.set(true);
        let focus: Vec<NodeId> = User::ALL.iter().filter_map(|&u| doc.focused(u)).collect();
        let mut built = std::mem::take(&mut *self.built.borrow_mut());
        let focused: HashSet<NodeId> = built
            .iter()
            .map(|b| b.node)
            .filter(|&n| focus.iter().any(|&f| contains(doc, n, f)))
            .collect();
        // Those the user is in choose first.
        built.order_by_key(|b| !focused.contains(&b.node));
        // What was where, so that an item that was there already isn't taken for one like it having moved.
        let before: Vec<(usize, T)> = built
            .iter()
            .map(|b| (b.place.peek().1, b.known.borrow().clone()))
            .collect();
        self.rows.peek_with(|rows| {
            let grew = rows.len() as isize - self.len.replace(rows.len()) as isize;
            let mut taken = HashSet::new();
            built.retain(|b| {
                let (id, at) = b.place.peek();
                let to = {
                    let known = b.known.borrow();
                    let is = |i: &usize| rows.get(*i) == Some(&*known) && !taken.contains(i);
                    let moved = || Some(at.checked_add_signed(grew)?).filter(|i| grew != 0 && is(i));
                    // Looking through them all is for the row that would lose what's being typed.
                    let mut elsewhere = (0..rows.len())
                        .filter(|_| focused.contains(&b.node))
                        .filter(|i| is(i) && !(grew == 0 && before.iter().any(|(at, was)| at == i && was == &*known)));
                    Some(at)
                        .filter(is)
                        .or_else(moved)
                        .or_else(|| match (elsewhere.next(), elsewhere.next()) {
                            (Some(i), None) => Some(i),
                            // Its item itself was changed.
                            (None, _) => Some(at).filter(|i| grew == 0 && *i < rows.len() && !taken.contains(i)),
                            // Any of them could be it.
                            _ => None,
                        })
                };
                let Some(to) = to else {
                    b.lost.set(true);
                    return false;
                };
                taken.insert(to);
                b.place.set((id, to));
                if *b.known.borrow() != rows[to] {
                    b.known.replace(rows[to].clone());
                    b.item.set(rows[to].clone());
                }
                true
            });
        });
        *self.built.borrow_mut() = built;
    }

    /// Writes what row `b`'s cells changed back to the app's rows.
    fn write(&self, doc: &Document, b: &Built<T>) {
        if b.item.with(|i| *i == *b.known.borrow()) {
            return;
        }
        self.follow(doc);
        let (_, at) = b.place.peek();
        let there = || self.rows.peek_with(|r| r.get(at) == Some(&*b.known.borrow()));
        if b.lost.get() || !there() {
            return;
        }
        let item = b.item.peek();
        if item == *b.known.borrow() {
            return;
        }
        b.known.replace(item.clone());
        self.rows.update(|r| r[at] = item);
        self.seen.set(self.rows.version());
    }
}

impl Ui {
    /// [`Ui::table`] with widgets in its cells: `cell` builds one, given the UI, the page, the cell, its row's item
    /// and the column. Only the rows in view are built, so a table of a hundred thousand rows costs what a
    /// screenful does.
    ///
    /// The item is a [`Var`] that writes back: setting it sets the row in `rows`. That doesn't sort the rows again,
    /// so a row stays where it is as it's edited; a click on a heading does, and so does the app changing `rows`.
    /// Then each row in view follows its item to its new place, by comparing them: of two equal items next to each
    /// other, it can't say which one went.
    ///
    /// A press on a row chooses it, on a widget in it too. A row that scrolls out of view is taken away, so a field
    /// in it loses the focus, and what was typed and not yet set.
    /// For stable row and column keys, variable sizes and persistent edits, see [`crate::widgets::Grid`]
    /// and [`crate::widgets::draft_field`].
    ///
    /// ```
    /// use ruin::document::Document;
    /// use ruin::widgets::{Column, TableVars, Ui, bind};
    ///
    /// let mut doc = Document::new();
    /// let mut ui = Ui::new(&mut doc);
    /// let root = ui.root();
    /// let files = ui.var(vec![("main.rs", true), ("app.rs", false)]);
    /// let vars = TableVars::new(&ui, vec![Column::new("Name", 160.0), Column::new("Open", 60.0)]);
    /// ui.table_with(
    ///     &mut doc,
    ///     root,
    ///     &files,
    ///     &vars,
    ///     |ui, doc, at, file, column| match column {
    ///         0 => _ = ui.text(doc, at, bind!(file => file.get().0)),
    ///         _ => {
    ///             let name = bind!(file => if file.get().1 { "Close" } else { "Open" });
    ///             let row = ui.element(doc, at, "<button></button>");
    ///             ui.text(doc, row, name);
    ///             ui.on_click(row, move |_| file.update(|f| f.1 = !f.1));
    ///         }
    ///     },
    ///     |a, b, _| a.0.cmp(b.0),
    /// );
    /// ```
    #[track_caller]
    pub fn table_with<T: Clone + PartialEq + 'static>(
        &mut self,
        doc: &mut Document,
        parent: NodeId,
        rows: &Var<Vec<T>>,
        vars: &TableVars,
        cell: impl FnMut(&mut Ui, &mut Document, NodeId, Var<T>, usize) + 'static,
        compare: impl Fn(&T, &T, usize) -> Ordering + 'static,
    ) -> NodeId {
        let site = Location::caller();
        let (node, body, count) = self.table_parts(doc, parent, vars);
        let table = Rc::new(Table {
            rows: rows.clone(),
            seen: Cell::new(rows.version()),
            len: Cell::new(rows.peek_with(Vec::len)),
            built: RefCell::default(),
            resort: Cell::new(true),
        });
        // The rows in view, between the room of those above and below.
        let view = self.var(Vec::<Place>::new());
        let above = self.space(doc, body);
        let (t, sel) = (table.clone(), vars.selected.clone());
        let mut cell = cell;
        self.each(
            doc,
            body,
            &view,
            |p| p.0,
            move |ui, doc, body, place| {
                // The app can have changed its rows since: the next update looks at them again.
                let Some(item) = t.rows.peek_with(|r| r.get(place.peek().1).cloned()) else {
                    return;
                };
                ui.parts_at(site, |ui| {
                    let row = ui.component(doc, body, &c::TABLE_ROW).node;
                    let (s, p) = (sel.clone(), place.clone());
                    ui.bind_class(doc, row, "on", move || s.get() == Some(p.get().1));
                    let built = Rc::new(Built {
                        node: row,
                        place,
                        item: ui.var(item.clone()),
                        known: RefCell::new(item),
                        lost: Cell::new(false),
                    });
                    t.built.borrow_mut().push(built.clone());
                    let (t, b) = (t.clone(), built.clone());
                    ui.effect(doc, move |doc| t.write(doc, &b));
                    let mut style = String::new();
                    for i in 0..count {
                        let made = ui.component(doc, row, &c::TABLE_CELL);
                        set_label(doc, &made, "");
                        style.clear();
                        c::write_cell_style(i, &mut style);
                        doc.set_attr(made.node, "style", Some(&style));
                        ui.app_code(|ui| cell(ui, doc, made.node, built.item.clone(), i));
                    }
                });
            },
        );
        let below = self.space(doc, body);

        let (shared, sort, selected) = (self.shared.clone(), vars.sort.clone(), vars.selected.clone());
        let mut sorted = sort.version();
        // The rows in the order they show, and the heights last given to the room above and below.
        let (mut order, mut room) = (Vec::new(), [0.0; 2]);
        let (mut line, mut next) = (ROW, 0);
        self.tick(move |doc| {
            table.follow(doc);
            for &n in shared.pressed.borrow().iter() {
                if let Some(b) = table.built.borrow().iter().find(|b| contains(doc, b.node, n)) {
                    selected.set(Some(b.place.peek().1));
                }
            }
            if table.resort.replace(false) | (std::mem::replace(&mut sorted, sort.version()) != sorted) {
                table.rows.peek_with(|r| {
                    let s = sort.peek();
                    order.clear();
                    order.extend(0..r.len());
                    if let Some(col) = s.column {
                        order.order_by(|&a: &usize, &b: &usize| s.order(compare(&r[a], &r[b], col)));
                    }
                });
            }
            let mut built = table.built.borrow_mut();
            if let Some(r) = built.iter().find_map(|b| doc.drawn_rect(b.node)) {
                line = r.h.max(1.0);
            }
            let height = doc.drawn_rect(body).map_or(0.0, |r| r.h);
            let top = doc.scroll_offset(body).1;
            let from = ((top / line).floor().max(0.0) as usize).min(order.len());
            let to = (from + (height / line).ceil() as usize + 2).min(order.len());
            let now: Vec<Place> = order[from..to]
                .iter()
                .map(|&at| {
                    let there = built.iter().map(|b| b.place.peek()).find(|p| p.1 == at);
                    there.unwrap_or_else(|| {
                        next += 1;
                        (next, at)
                    })
                })
                .collect();
            built.retain(|b| now.contains(&b.place.peek()));
            view.set(now);
            let rooms = [from as f32 * line, (order.len() - to) as f32 * line];
            for ((node, h), had) in [above, below].into_iter().zip(rooms).zip(&mut room) {
                if h != *had {
                    *had = h;
                    doc.set_attr(node, "style", Some(&format!("height: {h}px")));
                }
            }
        });
        node
    }
}
