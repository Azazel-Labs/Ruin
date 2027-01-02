//! A property grid's lists: a row that says how many there are and adds to them, and a row an item, dragged to
//! another place, taken out, or copied from its menu.

use crate::components::icons;
use crate::document::NodeId;

use crate::im::props::Act;
use crate::im::{Kind, Prop, Response, Selected, Ui};

/// What a list's rows edit.
pub(crate) trait Items {
    fn count(&mut self) -> usize;
    /// Puts a new item at `at`.
    fn insert(&mut self, at: usize);
    fn duplicate(&mut self, at: usize);
    fn remove(&mut self, at: usize);
    /// Takes the item at `from` out and puts it back at `to`, counted without it.
    fn shift(&mut self, from: usize, to: usize);
    fn clear(&mut self);
    /// Puts the whole list back to its default.
    fn reset(&mut self) {}
    /// Whether item `at` has rows of its own.
    fn has_rows(&mut self, at: usize) -> bool;
    /// Whether item `at` can be copied and pasted as text.
    fn copies(&mut self, _at: usize) -> bool {
        false
    }
    /// Builds what edits item `at` beside its number: whether it changed.
    fn value(&mut self, ui: &mut Ui<'_>, at: usize, act: Option<&Act>) -> bool;
    /// Builds item `at`'s own rows: whether it changed.
    fn rows(&mut self, ui: &mut Ui<'_>, at: usize) -> bool;
}

/// A `Vec` whose items the app's closures build.
struct Built<'v, T, N, V, R> {
    items: &'v mut Vec<T>,
    new: N,
    value: V,
    rows: Option<R>,
}

impl<T, N, V, R> Items for Built<'_, T, N, V, R>
where
    T: Clone,
    N: FnMut() -> T,
    V: FnMut(&mut Ui<'_>, &mut T) -> Response,
    R: FnMut(&mut Ui<'_>, &mut T) -> bool,
{
    fn count(&mut self) -> usize {
        self.items.len()
    }
    fn insert(&mut self, at: usize) {
        self.items.insert(at, (self.new)());
    }
    fn duplicate(&mut self, at: usize) {
        self.items.insert(at + 1, self.items[at].clone());
    }
    fn remove(&mut self, at: usize) {
        self.items.remove(at);
    }
    fn shift(&mut self, from: usize, to: usize) {
        let item = self.items.remove(from);
        self.items.insert(to, item);
    }
    fn clear(&mut self) {
        self.items.clear();
    }
    fn has_rows(&mut self, _: usize) -> bool {
        self.rows.is_some()
    }
    fn value(&mut self, ui: &mut Ui<'_>, at: usize, _: Option<&Act>) -> bool {
        ui.app_code(|ui| (self.value)(ui, &mut self.items[at])).changed
    }
    fn rows(&mut self, ui: &mut Ui<'_>, at: usize) -> bool {
        self.rows
            .as_mut()
            .is_some_and(|rows| ui.app_code(|ui| rows(ui, &mut self.items[at])))
    }
}

/// What the user asked of a list that isn't Ruin's to change: see [`prop_list_edits`].
#[doc(hidden)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ListEdit {
    Insert(usize),
    Duplicate(usize),
    Remove(usize),
    /// `to` is counted without the item.
    Move {
        from: usize,
        to: usize,
    },
    Clear,
    Reset,
}

type BuildItem<'a> = &'a mut (dyn FnMut(&mut Ui<'_>, usize) + 'a);

/// A list whose items the host keeps, and changes itself.
struct Asked<'a> {
    count: usize,
    value: BuildItem<'a>,
    rows: Option<BuildItem<'a>>,
    edit: Option<ListEdit>,
}

impl Asked<'_> {
    /// One a frame: what's asked for after it was of the list as it is, which the first changes.
    fn ask(&mut self, edit: ListEdit) {
        self.edit.get_or_insert(edit);
    }
}

impl Items for Asked<'_> {
    fn count(&mut self) -> usize {
        self.count
    }
    fn insert(&mut self, at: usize) {
        self.ask(ListEdit::Insert(at));
    }
    fn duplicate(&mut self, at: usize) {
        self.ask(ListEdit::Duplicate(at));
    }
    fn remove(&mut self, at: usize) {
        self.ask(ListEdit::Remove(at));
    }
    fn shift(&mut self, from: usize, to: usize) {
        self.ask(ListEdit::Move { from, to });
    }
    fn clear(&mut self) {
        self.ask(ListEdit::Clear);
    }
    fn reset(&mut self) {
        self.ask(ListEdit::Reset);
    }
    fn has_rows(&mut self, _: usize) -> bool {
        self.rows.is_some()
    }
    fn value(&mut self, ui: &mut Ui<'_>, at: usize, _: Option<&Act>) -> bool {
        ui.app_code(|ui| (self.value)(ui, at));
        false
    }
    fn rows(&mut self, ui: &mut Ui<'_>, at: usize) -> bool {
        if let Some(rows) = &mut self.rows {
            ui.app_code(|ui| rows(ui, at));
        }
        false
    }
}

/// [`Ui::prop_list`], or with `rows` [`Ui::prop_list_nodes`], for `count` items that a host keeps, as the C API's do: it
/// says what the user asked for in place of doing it.
#[doc(hidden)]
#[track_caller]
pub fn prop_list_edits<'a>(
    ui: &mut Ui<'_>,
    prop: Prop<'_>,
    count: usize,
    value: BuildItem<'a>,
    rows: Option<BuildItem<'a>>,
) -> Option<ListEdit> {
    let mut items = Asked {
        count,
        value,
        rows,
        edit: None,
    };
    ui.list_of(prop, &mut items);
    items.edit
}

impl Ui<'_> {
    /// A list of things: a row that says how many there are, with buttons that add one (made by `new`) and empty
    /// it, and under it a row an item, which `item` builds the value of. An item's row is dragged by its grip to
    /// another place; its cross takes it out, and its context menu inserts, duplicates and moves it.
    ///
    /// ```
    /// # use ruin::im::{Context, DragSpec};
    /// # let mut doc = ruin::document::Document::new();
    /// # let mut waves = vec![3, 5];
    /// # Context::new(&mut doc).frame(&mut doc, |ui| ui.props(|ui| {
    /// ui.prop_list("Waves", &mut waves, || 1, |ui, n| ui.drag_int("##n", n, DragSpec::int()));
    /// # }));
    /// ```
    #[track_caller]
    pub fn prop_list<'p, T: Clone>(
        &mut self,
        prop: impl Into<Prop<'p>>,
        items: &mut Vec<T>,
        new: impl FnMut() -> T,
        item: impl FnMut(&mut Ui<'_>, &mut T) -> Response,
    ) -> Response {
        let rows: Option<fn(&mut Ui<'_>, &mut T) -> bool> = None;
        self.list_of(
            prop.into(),
            &mut Built {
                items,
                new,
                value: item,
                rows,
            },
        )
    }

    /// [`Ui::prop_list`] for items with rows of their own: `rows` builds an item's, once its arrow has opened it,
    /// and says whether it changed something.
    #[track_caller]
    pub fn prop_list_nodes<'p, T: Clone>(
        &mut self,
        prop: impl Into<Prop<'p>>,
        items: &mut Vec<T>,
        new: impl FnMut() -> T,
        item: impl FnMut(&mut Ui<'_>, &mut T) -> Response,
        rows: impl FnMut(&mut Ui<'_>, &mut T) -> bool,
    ) -> Response {
        self.list_of(
            prop.into(),
            &mut Built {
                items,
                new,
                value: item,
                rows: Some(rows),
            },
        )
    }

    #[track_caller]
    pub(crate) fn list_of(&mut self, prop: Prop<'_>, items: &mut dyn Items) -> Response {
        self.parts(|ui| ui.list_row(prop, items))
    }

    #[track_caller]
    fn list_row(&mut self, prop: Prop<'_>, items: &mut dyn Items) -> Response {
        let (mut changed, mut added) = (false, false);
        let (r, inner) = self.node_of(
            prop,
            items,
            |ui, items, act| {
                if act == Some(&Act::Reset) {
                    items.reset();
                    changed = true;
                }
                let n = items.count();
                let word = if n == 1 { "{1} item" } else { "{1} items" };
                let said = ui.doc.word_with(word, [n]);
                let r = ui.text(said);
                let add = ui.icon(icons::PLUS).tool("##add", Selected::No);
                let tip = ui.doc.word("Add one");
                ui.tooltip(&add, &tip);
                if add.clicked() {
                    items.insert(n);
                    added = true;
                }
                let clear = ui.icon(icons::TRASH).tool("##clear", Selected::No);
                let tip = ui.doc.word("Remove all");
                ui.tooltip(&clear, &tip);
                if clear.clicked() && n > 0 {
                    items.clear();
                    changed = true;
                }
                r
            },
            |ui, items| ui.list_items(items),
        );
        if added {
            // To see the one that was added.
            let node = self.slot(r.slot).parent;
            self.stored(node).open = true;
        }
        Response {
            changed: changed || added || inner == Some(true),
            ..r.inner
        }
    }

    #[track_caller]
    fn list_items(&mut self, items: &mut dyn Items) -> bool {
        let mut changed = false;
        let mut does = None;
        // The row being dragged and the one let go of, each with where the pointer is down the page.
        let (mut held, mut dropped) = (None, None);
        // Each item's element, its rows included, and its own row's.
        let mut nodes: Vec<(NodeId, NodeId)> = Vec::new();
        for i in 0..items.count() {
            let name = i.to_string();
            let prop = Prop {
                item: true,
                text: items.copies(i),
                ..Prop::new(&name)
            };
            let (r, inner) = if items.has_rows(i) {
                self.node_of(
                    prop,
                    &mut *items,
                    |ui, items, act| items.value(ui, i, act),
                    |ui, items| items.rows(ui, i),
                )
            } else {
                let r = self.plain_row(prop, |ui, act| items.value(ui, i, act));
                (r, None)
            };
            changed |= r.inner || inner == Some(true);
            let whole = match self.slot(r.slot).parent {
                node if self.slot(node).kind == Kind::PropNode => self.slot(node).node,
                _ => r.node,
            };
            nodes.push((whole, r.node));
            if let Some(act) = r.act {
                does = Some((i, act));
            }
            let (input, down) = (self.slot(r.slot).input, self.slot(r.slot).held);
            let st = self.stored(r.slot);
            if input.press.is_some() {
                st.moved = false;
            }
            if let Some((_, y)) = input.drag {
                st.pos.1 = y;
                st.moved = true;
            }
            if st.moved && down {
                held = Some((i, st.pos.1));
            } else if st.moved && input.released {
                st.moved = false;
                dropped = Some((i, st.pos.1));
            }
        }
        // Where a row let go of at `y` lands: after every item whose middle is above it.
        let land = |ui: &Ui<'_>, y: f32| {
            let above = |&&(n, _): &&(NodeId, NodeId)| ui.doc.drawn_rect(n).is_some_and(|r| r.y + r.h / 2.0 < y);
            nodes.iter().filter(above).count()
        };
        let mark = held.map(|(from, y)| (from, land(self, y)));
        for (k, &(whole, row)) in nodes.iter().enumerate() {
            let moves = mark.filter(|&(from, to)| to != from && to != from + 1);
            self.doc.set_class(row, "dragging", mark.is_some_and(|m| m.0 == k));
            self.doc
                .set_class(whole, "drop-before", moves.is_some_and(|m| m.1 == k));
            let last = k + 1 == nodes.len();
            self.doc
                .set_class(whole, "drop-after", last && moves.is_some_and(|m| m.1 == k + 1));
        }
        if let Some((from, y)) = dropped {
            let to = land(self, y);
            let to = if to > from { to - 1 } else { to };
            if to != from {
                items.shift(from, to);
                changed = true;
            }
        }
        if let Some((i, act)) = does {
            let last = items.count() - 1;
            match act {
                Act::Insert => items.insert(i),
                Act::Duplicate => items.duplicate(i),
                Act::Remove => items.remove(i),
                Act::Up if i > 0 => items.shift(i, i - 1),
                Act::Down if i < last => items.shift(i, i + 1),
                _ => return changed,
            }
            changed = true;
        }
        changed
    }
}
