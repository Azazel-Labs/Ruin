//! Keyed virtualization on both axes, and drafts kept outside the cells that edit them.

use std::cell::RefCell;
use std::collections::HashMap;
use std::hash::Hash;
use std::ops::Range;
use std::panic::Location;
use std::rc::Rc;

use crate::collections::{Axis, Edits, Selection};
use crate::document::{Document, EventKind, NodeId, User};
use crate::widgets::{Reply, Ui, Var};
use ruin_css::sort::Sort as _;

/// The portion of a [`Grid`] currently in view, in display order. Does not include an extra
/// focused editor that may still be mounted outside the viewport.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GridWindow {
    pub rows: Range<usize>,
    pub columns: Range<usize>,
}

/// A scrollable view of cells identified by stable row and column keys. Reorder or filter either
/// [`Axis`] without renaming the items. Use [`draft_field`] for text that must survive losing focus
/// and scrolling away. For uniform rows with sortable headings see [`Ui::table_with`].
///
/// Each mounted grid needs its own window. Assign the `.ru-grid` element a bounded height in CSS.
/// Give each cell's contents room in its axis sizes, including borders and padding.
#[derive(Clone)]
pub struct Grid<R: Eq + Hash, C: Eq + Hash> {
    /// Ordered row keys and heights.
    pub rows: Var<Axis<R>>,
    /// Ordered column keys and widths.
    pub columns: Var<Axis<C>>,
    /// Press a cell to select a row, Ctrl or Command to toggle, Shift to extend.
    pub selection: Var<Selection<R>>,
    /// Updated as the grid scrolls. A provider can use these ranges to fetch data.
    pub window: Var<GridWindow>,
}

#[derive(Clone, PartialEq)]
struct Cell<R, C> {
    key: (R, C),
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

impl<R, C> Cell<R, C> {
    fn style(&self) -> String {
        let Self { x, y, w, h, .. } = self;
        format!("position:absolute;left:{x}px;top:{y}px;width:{w}px;height:{h}px;overflow:hidden")
    }
}

type Mounted<R, C> = HashMap<NodeId, (R, C)>;

impl<R: Clone + Eq + Hash + 'static, C: Clone + Eq + Hash + 'static> Grid<R, C> {
    /// Start with an empty selection.
    pub fn new(ui: &Ui, rows: Axis<R>, columns: Axis<C>) -> Self {
        Self {
            rows: ui.var(rows),
            columns: ui.var(columns),
            selection: ui.var(Selection::default()),
            window: ui.var(GridWindow::default()),
        }
    }

    /// Build a scrolling element and return it for [`Document::scroll_to`]. The builder receives the
    /// cell element, row key and column key when the cell enters view. Make its contents follow the
    /// model with bindings. Only visible cells and cells with focus stay mounted. An item removed
    /// from the axes loses focus. The selection and any external drafts survive.
    ///
    /// ```
    /// use ruin::{Document, collections::Axis, widgets::{Grid, Ui}};
    /// let mut doc = Document::new();
    /// let mut ui = Ui::new(&mut doc);
    /// let root = ui.root();
    /// doc.set_stylesheet("grid", ".ru-grid { height: 240px; flex: none }");
    /// let rows = Axis::new((0..100_000).map(|id| (id, 28.0))).unwrap();
    /// let cols = Axis::new([("name", 160.0), ("size", 90.0)]).unwrap();
    /// let grid = Grid::new(&ui, rows, cols);
    /// grid.mount(&mut ui, &mut doc, root, |ui, doc, at, id, col| {
    ///     ui.static_text(doc, at, &format!("{col} of {id}"));
    /// });
    /// ```
    #[track_caller]
    pub fn mount(
        &self,
        ui: &mut Ui,
        doc: &mut Document,
        parent: NodeId,
        mut build: impl FnMut(&mut Ui, &mut Document, NodeId, R, C) + 'static,
    ) -> NodeId {
        let site = Location::caller();
        let body = ui.element(doc, parent, r#"<div class="ru-grid" style="overflow:auto"></div>"#);
        let sheet = ui.element(doc, body, r#"<div class="ru-grid-sheet"></div>"#);
        let view = ui.var(Vec::<Cell<R, C>>::new());
        let nodes = Rc::new(RefCell::new(Mounted::new()));
        let (mounted, grid) = (nodes.clone(), self.clone());
        ui.each(
            doc,
            sheet,
            &view,
            |cell| cell.key.clone(),
            move |ui, doc, parent, cell| {
                ui.parts_at(site, |ui| {
                    let node = ui.element(doc, parent, r#"<div class="ru-grid-cell"></div>"#);
                    let (row, col) = cell.peek().key;
                    mounted.borrow_mut().insert(node, (row.clone(), col.clone()));
                    let mounted = mounted.clone();
                    ui.on_drop(move || {
                        mounted.borrow_mut().remove(&node);
                    });
                    ui.bind_attr(doc, node, "style", move || Some(cell.with(Cell::style)));
                    let (key, selection) = (row.clone(), grid.selection.clone());
                    ui.bind_class(doc, node, "on", move || selection.with(|s| s.contains(&key)));
                    let (key, selection, rows) = (row.clone(), grid.selection.clone(), grid.rows.clone());
                    ui.on(node, move |_, e| {
                        if matches!(e.kind, EventKind::Press { .. }) {
                            rows.peek_with(|axis| {
                                if axis.index(&key).is_none() {
                                    return;
                                }
                                selection.update(|s| {
                                    if e.mods.shift {
                                        s.extend_in(axis, key.clone());
                                    } else if e.mods.ctrl || e.mods.meta {
                                        s.toggle(key.clone());
                                    } else {
                                        s.select(key.clone());
                                    }
                                });
                            });
                        }
                        Reply::Unhandled
                    });
                    ui.app_code(|ui| build(ui, doc, node, row, col));
                });
            },
        );
        let (grid, mut last) = (self.clone(), None);
        let mut dimensions = None;
        let mut shown = None;
        ui.tick(move |doc| {
            let (x, y) = doc.scroll_offset(body);
            let (w, h) = doc.drawn_rect(body).map_or((0.0, 0.0), |r| (r.w, r.h));
            let focus = User::ALL.map(|user| doc.focused(user));
            let axes = (grid.rows.version(), grid.columns.version());
            let stamp = (axes, x, y, w, h, focus);
            if last == Some(stamp) {
                return;
            }
            last = Some(stamp);
            grid.rows.peek_with(|rows| {
                grid.columns.peek_with(|cols| {
                    let window = GridWindow {
                        rows: rows.window(y, h),
                        columns: cols.window(x, w),
                    };
                    if dimensions != Some(axes) {
                        dimensions = Some(axes);
                        let style = format!(
                            "position:relative;flex:none;width:{}px;height:{}px",
                            cols.total(),
                            rows.total()
                        );
                        doc.set_attr(sheet, "style", Some(&style));
                    }
                    if shown == Some((axes, focus)) && grid.window.peek_with(|old| *old == window) {
                        return;
                    }
                    shown = Some((axes, focus));
                    let mounted = nodes.borrow();
                    let pinned = focus
                        .into_iter()
                        .flatten()
                        .filter_map(|f| focused_cell(doc, f, &mounted));
                    view.set(cells(rows, cols, &window, pinned));
                    grid.window.set(window);
                })
            });
        });
        body
    }
}

fn focused_cell<'a, R, C>(doc: &Document, mut node: NodeId, mounted: &'a Mounted<R, C>) -> Option<&'a (R, C)> {
    let tree = doc.tree();
    loop {
        if let Some(cell) = mounted.get(&node) {
            return Some(cell);
        }
        node = tree.get(node)?.parent()?;
    }
}

fn cells<'a, R: Eq + Hash + Clone + 'a, C: Eq + Hash + Clone + 'a>(
    rows: &Axis<R>,
    cols: &Axis<C>,
    window: &GridWindow,
    focused: impl Iterator<Item = &'a (R, C)>,
) -> Vec<Cell<R, C>> {
    let mut indices = Vec::with_capacity(window.rows.len() * window.columns.len());
    for r in window.rows.clone() {
        indices.extend(window.columns.clone().map(|c| (r, c)));
    }
    let visible = indices.len();
    for (row, col) in focused {
        if let (Some(r), Some(c)) = (rows.index(row), cols.index(col))
            && !(window.rows.contains(&r) && window.columns.contains(&c))
            && !indices[visible..].contains(&(r, c))
        {
            indices.push((r, c));
        }
    }
    if indices.len() != visible {
        // Keep focus navigation in display order, including off-screen editors.
        indices.order_by_key(|&at| at);
    }
    indices
        .into_iter()
        .map(|(r, c)| Cell {
            key: (rows.keys()[r].clone(), cols.keys()[c].clone()),
            x: cols.offset(c),
            y: rows.offset(r),
            w: cols.size(c).unwrap(),
            h: rows.size(r).unwrap(),
        })
        .collect()
}

/// A [`Ui::field`] that shows a pending draft, or the current value from a reactive model lookup.
/// The first edit records the value that was *displayed*, even if the model changed before the
/// event arrived. Editing doesn't write the model. Commit or cancel through [`Edits`]. Typing or undoing
/// back to that value drops the draft.
///
/// A missing item with no draft disables the field. The field wrapper has class `draft` while
/// editing and `conflict` when its original value is stale or gone.
#[track_caller]
pub fn draft_field<K: Clone + Eq + Hash + 'static>(
    ui: &mut Ui,
    doc: &mut Document,
    parent: NodeId,
    label: &str,
    key: K,
    edits: &Var<Edits<K, String>>,
    mut read: impl FnMut() -> Option<String> + 'static,
) -> NodeId {
    let value = ui.var(String::new());
    let (field, input) = ui.text_field(doc, parent, label, &value, &crate::components::FIELD);
    let original = Rc::new(RefCell::new(None::<String>));
    let (shown, id, pending) = (original.clone(), key.clone(), edits.clone());
    ui.on(field, move |doc, event| {
        if event.kind == EventKind::Edited
            && event.node == input
            && let Some(before) = shown.borrow().as_ref()
            && let Some(text) = doc.value(input)
        {
            pending.update(|drafts| {
                if text == before {
                    drafts.cancel(&id);
                    return;
                }
                drafts.begin(id.clone(), before.clone());
                drafts.update(&id, text.to_owned()).expect("the edit just began");
            });
        }
        Reply::Unhandled
    });
    let pending = edits.clone();
    ui.effect(doc, move |doc| {
        let model = read();
        pending.with(|drafts| {
            let draft = drafts.get(&key);
            let conflict = draft.is_some_and(|edit| model.as_ref() != Some(&edit.before));
            doc.set_class(field, "draft", draft.is_some());
            doc.set_class(field, "conflict", conflict);
            doc.set_attr(input, "disabled", (draft.is_none() && model.is_none()).then_some(""));
            let text = draft.map(|edit| &edit.after).or(model.as_ref());
            value.set(text.cloned().unwrap_or_default());
            original.replace(draft.map(|edit| edit.before.clone()).or(model));
        });
    });
    field
}
