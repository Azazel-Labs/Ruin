//! Property grids: an inspector's rows of names and what edits them.
//!
//! One divider parts every row of a grid. A row's divider is an element of its own, so it's there to press wherever
//! there is a row, but its place is the grid's ([`PropsView::split`]): each row takes its name's width from it, and
//! its depth indents its name inside that width.

use crate::components::{
    PopupSide, PropsView, TOOLTIP_FRAMES, contains_folded, disable_controls, icons, props_split, write_props_style,
};
use crate::document::{Event, EventKind, NodeId};

use crate::im::{Kind, Response, Selected, Stored, Ui, mix, shown_part};

/// Mixed into a grid's id to make its tooltip's.
const TOOLTIP: u64 = 0x7001_9809;

/// The property grids being built, and what input did to one.
#[derive(Default)]
pub(crate) struct Props {
    /// The grids being built, innermost last.
    grids: Vec<Grid>,
    /// The last grid's list of rows, kept for the next.
    spare: Vec<Row>,
    /// The drag of a divider: the row it's on, where the pointer is, and whether it's still held.
    drag: Option<(u32, (f32, f32), bool)>,
    /// The row whose context menu is open, by its grid's id and its own, and its element.
    menu: Option<Menu>,
    /// What was chosen in a row's context menu, for the row of this id to do when it's built next.
    act: Option<(u64, Act)>,
    /// The grid (by id) whose groups are all to open or close.
    fold: Option<(u64, bool)>,
}

impl Props {
    /// Starts taking a frame's input.
    pub(crate) fn begin(&mut self) {
        self.drag = self.drag.filter(|d| d.2);
    }

    /// Event `e` happened to row `s`'s divider.
    pub(crate) fn divider(&mut self, s: u32, e: &Event) {
        match e.kind {
            EventKind::Press { x, y } => self.drag = Some((s, (x, y), true)),
            EventKind::Drag { x, y } => {
                if let Some(d) = &mut self.drag {
                    d.1 = (x, y);
                }
            }
            EventKind::Release => {
                if let Some(d) = &mut self.drag {
                    d.2 = false;
                }
            }
            _ => {}
        }
    }
}

/// A property grid being built.
struct Grid {
    id: u64,
    rows: Vec<Row>,
    filter: String,
    modified_only: bool,
    /// A group around what's being built has the filter in its name: its rows all show.
    shown: bool,
    /// Its rows keep room at their right edge for an arrow or a cross.
    gutter: bool,
    /// Every group and row that opens is to open, or close, as it's built.
    fold: Option<bool>,
    /// The name the pointer is on that has a tooltip: its row's id, its element and the text.
    tip: Option<(u64, NodeId, String)>,
}

/// A row, or a group or a row with rows of its own, as it was built.
#[derive(Clone, Copy)]
struct Row {
    /// The element hidden when it's filtered out.
    node: NodeId,
    /// The row to stripe (a group has none), and its divider.
    stripe: Option<NodeId>,
    divider: Option<NodeId>,
    off: bool,
}

/// A row's context menu.
struct Menu {
    grid: u64,
    row: u64,
    node: NodeId,
    /// What it offers: resetting, copying and pasting, and what's done to a list's row.
    reset: bool,
    text: bool,
    item: bool,
}

/// What a row's context menu, or one of its buttons, asked for.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Act {
    Reset,
    Copy,
    Paste(String),
    Insert,
    Duplicate,
    Remove,
    Up,
    Down,
}

/// A property grid's row: its name, and what else [`Ui::prop_row`] shows of it. A name is one too (`"Speed".into()`).
#[derive(Debug)]
pub struct Prop<'a> {
    pub(crate) name: &'a str,
    pub(crate) tip: Option<&'a str>,
    pub(crate) modified: Option<bool>,
    pub(crate) enabled: bool,
    pub(crate) when: Option<&'a mut bool>,
    /// What `when` is by default.
    pub(crate) when_default: Option<bool>,
    pub(crate) mixed: bool,
    /// It can be copied and pasted as text.
    pub(crate) text: bool,
    /// It's a list's row.
    pub(crate) item: bool,
}

impl<'a> Prop<'a> {
    /// A row called `name`, whose id is made from it too, as a widget's from its label.
    pub fn new(name: &'a str) -> Prop<'a> {
        Prop {
            name,
            tip: None,
            modified: None,
            enabled: true,
            when: None,
            when_default: None,
            mixed: false,
            text: false,
            item: false,
        }
    }

    /// Shows `tip` once the pointer has rested on the name.
    pub fn tip(self, tip: &'a str) -> Prop<'a> {
        Prop { tip: Some(tip), ..self }
    }

    /// The property has a default, and is `modified` from it or not: while it is, an arrow at the row's end puts it
    /// back ([`PropResponse::reset`]). [`Ui::prop_or`] does this for a value.
    pub fn modified(self, modified: bool) -> Prop<'a> {
        Prop {
            modified: Some(modified),
            ..self
        }
    }

    /// Whether what edits it takes input: dimmed when it doesn't.
    pub fn enabled(self, enabled: bool) -> Prop<'a> {
        Prop { enabled, ..self }
    }

    /// The name is a checkbox for `on`, and what edits the property takes input only while it's checked: an override,
    /// or a setting that may be left alone.
    pub fn when(self, on: &'a mut bool) -> Prop<'a> {
        Prop { when: Some(on), ..self }
    }

    /// [`Prop::when`], for a checkbox with a default of its own: while it isn't `default`, the property is changed from
    /// its default too, and the arrow puts both back.
    pub fn when_or(self, on: &'a mut bool, default: bool) -> Prop<'a> {
        Prop {
            when: Some(on),
            when_default: Some(default),
            ..self
        }
    }

    /// Whether it's changed from its default: `None` when it has none.
    fn changed(&self) -> Option<bool> {
        let on = self
            .when
            .as_deref()
            .zip(self.when_default)
            .map(|(&on, default)| on != default);
        match (self.modified, on) {
            (Some(a), Some(b)) => Some(a || b),
            (a, b) => a.or(b),
        }
    }

    /// Several objects are being edited and their values differ: the row says "Multiple values" rather than show one
    /// of them. [`Ui::prop_many`] does this for a list of values.
    pub fn mixed(self, mixed: bool) -> Prop<'a> {
        Prop { mixed, ..self }
    }
}

impl<'a> From<&'a str> for Prop<'a> {
    fn from(name: &'a str) -> Prop<'a> {
        Prop::new(name)
    }
}

/// An item of a list of names, as iterating over it gives.
impl<'a> From<&&'a str> for Prop<'a> {
    fn from(name: &&'a str) -> Prop<'a> {
        Prop::new(name)
    }
}

impl<'a> From<&'a String> for Prop<'a> {
    fn from(name: &'a String) -> Prop<'a> {
        Prop::new(name)
    }
}

/// What a property grid's row did this frame.
#[derive(Clone, Debug)]
pub struct PropResponse<R> {
    /// What building the value returned.
    pub inner: R,
    /// The property is to go back to its default: its arrow was pressed, or its menu's item chosen.
    pub reset: bool,
    /// The row's element.
    pub node: NodeId,
    pub(crate) act: Option<Act>,
    /// The row's slot.
    pub(crate) slot: u32,
}

impl Ui<'_> {
    /// A property grid: its [`Ui::prop`]s and [`Ui::prop_group`]s one under another, names in one column and
    /// what edits them in the other. The divider between the columns is dragged to share the room out, and every
    /// row follows it, however deep; the grid remembers where it was put. [`Ui::props_with`] lets the app keep
    /// that, and search the rows.
    #[track_caller]
    pub fn props<R>(&mut self, build: impl FnOnce(&mut Self) -> R) -> R {
        let s = self.widget(Kind::Props, None);
        let id = self.slot(s).id;
        let mut view = PropsView {
            split: Some(self.stored(s).value as f32).filter(|&v| v > 0.0),
            ..PropsView::default()
        };
        let r = self.props_in(s, &mut view, build);
        if let Some(split) = view.split {
            self.cx.state.entry(id).or_default().value = f64::from(split);
        }
        r
    }

    /// [`Ui::props`], shown as `view` says: the app keeps where the divider is (two grids given the same view part at
    /// the same place) and what the rows are searched for. [`Ui::props_bar`] edits the search.
    #[track_caller]
    pub fn props_with<R>(&mut self, view: &mut PropsView, build: impl FnOnce(&mut Self) -> R) -> R {
        let s = self.widget(Kind::Props, None);
        self.props_in(s, view, build)
    }

    /// A bar to put over a [`Ui::props_with`]: a box that searches its rows by name, and a button that leaves only
    /// those changed from their default.
    #[track_caller]
    pub fn props_bar(&mut self, view: &mut PropsView) -> Response {
        self.parts(|ui| {
            let s = ui.widget(Kind::PropsBar, None);
            ui.inside(s, |ui| {
                let hint = ui.doc.word("Search properties");
                let mut r = ui.search(&hint, &mut view.filter);
                let m = ui
                    .icon(icons::FILTER)
                    .tool("##modified", Selected::when(view.modified_only));
                if m.clicked() {
                    view.modified_only = !view.modified_only;
                    r.changed = true;
                }
                // A `title` and not a tooltip, as it names the button to a screen reader too.
                let tip = ui.doc.word("Only what's changed from its default");
                ui.doc.set_attr(m.node(), "title", Some(&tip));
                r
            })
        })
    }

    #[track_caller]
    fn props_in<R>(&mut self, s: u32, view: &mut PropsView, build: impl FnOnce(&mut Self) -> R) -> R {
        let place = self.place();
        let (id, node) = (self.slot(s).id, self.slot(s).node);
        // The divider first, so every row of this frame is where it's dragged to.
        let held = self.cx.props.drag.filter(|d| self.grid_of(d.0) == Some(s));
        if let Some((_, (x, y), _)) = held
            && let Some(split) = props_split(self.doc, node, x, y)
        {
            view.split = Some(split);
        }
        let shown = view.split.map_or(0.0, |v| (v * 10000.0).round());
        if self.slot(s).shown != shown {
            self.cx.slots[s as usize].shown = shown;
            let mut buf = std::mem::take(&mut self.cx.scratch);
            buf.clear();
            write_props_style(view.split, &mut buf);
            self.cx.set_own_style(self.doc, s, &buf);
            self.cx.scratch = buf;
        }
        let props = &mut self.cx.props;
        let fold = props.fold.take_if(|f| f.0 == id).map(|f| f.1);
        let mut rows = std::mem::take(&mut props.spare);
        rows.clear();
        props.grids.push(Grid {
            id,
            rows,
            filter: view.filter.clone(),
            modified_only: view.modified_only,
            shown: false,
            gutter: false,
            fold,
            tip: None,
        });
        let r = self.inside(s, |ui| {
            let r = build(ui);
            ui.built_at(Some(place), |ui| ui.props_end());
            r
        });
        let grid = self.cx.props.grids.pop().expect("the grid is open");
        // Every other row shown is striped, whatever it's in.
        let (mut hot, mut alt) = (held.is_some_and(|h| h.2), false);
        for row in &grid.rows {
            self.doc.set_class(row.node, "off", row.off);
            if row.off {
                continue;
            }
            if let Some(n) = row.stripe {
                self.doc.set_class(n, "alt", alt);
                alt = !alt;
            }
            hot |= row.divider.is_some_and(|d| self.hovered(d));
        }
        self.doc.set_class(node, "dividing", hot);
        self.doc.set_class(node, "gutter", grid.gutter);
        self.cx.props.spare = grid.rows;
        r
    }

    /// What goes in a grid after its rows: its tooltip, the menu open on one of them, and a word when none is left.
    fn props_end(&mut self) {
        let grid = self.cx.props.grids.last_mut().expect("the grid is open");
        let (id, tip) = (grid.id, grid.tip.take());
        let none = !grid.filter.is_empty() && grid.rows.iter().all(|r| r.off);
        if none {
            let said = self.doc.word(crate::components::NO_MATCH);
            self.parts(|ui| ui.class("ru-none").text(said));
        }
        // The tooltip of the name the pointer rests on.
        let frame = self.cx.frame;
        let st = self.cx.state.entry(mix(id, TOOLTIP)).or_default();
        let row = tip.as_ref().map_or(0, |t| t.0);
        if st.pick != row {
            st.pick = row;
            st.since = frame;
        }
        if let Some((row, name, text)) = tip
            && frame >= st.since + u64::from(TOOLTIP_FRAMES)
        {
            self.cx.pending_id = Some(row);
            let t = self.parts(|ui| ui.widget(Kind::Tooltip, None));
            self.set_label(t, &text);
            let node = self.slot(t).node;
            self.doc.set_class(node, "open", true);
            if let Some(r) = self.doc.drawn_rect(name) {
                self.place_popup(node, r, PopupSide::Below, 4.0);
            }
        }
        let Some(menu) = self.cx.props.menu.take_if(|m| m.grid == id) else {
            return;
        };
        if !self.cx.by_node.contains_key(&menu.node) {
            return;
        }
        let (mut act, mut fold) = (None, None);
        let open = self.parts(|ui| {
            ui.context_menu(menu.node, |ui| {
                if menu.text {
                    if ui.word_item("Copy").clicked() {
                        act = Some(Act::Copy);
                    }
                    if ui.word_item("Paste").clicked() {
                        act = ui.doc.paste_text().map(Act::Paste);
                    }
                }
                if menu.reset && ui.word_item("Reset to default").clicked() {
                    act = Some(Act::Reset);
                }
                if menu.item {
                    for (name, does) in [
                        ("Insert above", Act::Insert),
                        ("Duplicate", Act::Duplicate),
                        ("Move up", Act::Up),
                        ("Move down", Act::Down),
                        ("Remove", Act::Remove),
                    ] {
                        if ui.word_item(name).clicked() {
                            act = Some(does);
                        }
                    }
                }
                if menu.text || menu.reset || menu.item {
                    ui.separator();
                }
                if ui.word_item("Expand all").clicked() {
                    fold = Some(true);
                }
                if ui.word_item("Collapse all").clicked() {
                    fold = Some(false);
                }
            })
        });
        let props = &mut self.cx.props;
        if let Some(act) = act {
            props.act = Some((menu.row, act));
        }
        if let Some(fold) = fold {
            props.fold = Some((id, fold));
        }
        if open.is_some() {
            props.menu = Some(menu);
        }
    }

    /// The property grid widget `s` is in.
    fn grid_of(&self, s: u32) -> Option<u32> {
        let mut at = self.cx.slots.get(s as usize)?.parent;
        while at != crate::im::ROOT {
            if self.slot(at).kind == Kind::Props {
                return Some(at);
            }
            at = self.slot(at).parent;
        }
        None
    }

    /// Notes a row, a group or a row with rows of its own (its element `node`) in the grid being built: whether it's
    /// named what the grid is searched for, and where in the grid's list it is, to [`Ui::row_ends`] with.
    fn row_starts(&mut self, name: &str, node: NodeId, row: Option<u32>, modified: bool) -> (bool, usize) {
        let row = row.map(|s| (self.slot(s).node, self.slot(s).rail));
        let Some(g) = self.cx.props.grids.last_mut() else {
            return (false, 0);
        };
        let named = !g.filter.is_empty() && contains_folded(name, &g.filter);
        g.rows.push(Row {
            node,
            stripe: row.map(|r| r.0),
            divider: row.and_then(|r| r.1),
            off: !(g.shown || g.filter.is_empty() || named) || (g.modified_only && !modified),
        });
        (named, g.rows.len())
    }

    /// Builds the rows under the group or row last noted ([`Ui::row_starts`]'s answer), which shows when one of them
    /// does. While it isn't `open` (they're built to close what's in them), they're none of the grid's.
    fn rows_under<R>(&mut self, (named, from): (bool, usize), open: bool, build: impl FnOnce(&mut Self) -> R) -> R {
        let before = match self.cx.props.grids.last_mut() {
            Some(g) => {
                let before = g.shown;
                g.shown |= named;
                before
            }
            None => false,
        };
        let r = build(self);
        if let Some(g) = self.cx.props.grids.last_mut() {
            g.shown = before;
            if !open {
                g.rows.truncate(from);
            } else if g.rows[from..].iter().any(|r| !r.off) {
                g.rows[from - 1].off = false;
            }
        }
        r
    }

    /// Whether the group or row `s`, clicked `clicks` times, is open, and whether to build what's in it: a search
    /// opens all of them, without changing what they go back to. Shift and a click opens or closes everything in it.
    fn unfold(&mut self, s: u32, clicks: u16, first: bool) -> (bool, bool, Option<bool>) {
        let id = self.slot(s).id;
        let shift = clicks % 2 == 1 && self.modifiers().shift;
        let (fold, filtering) = self
            .cx
            .props
            .grids
            .last()
            .map_or((None, false), |g| (g.fold, g.modified_only || !g.filter.is_empty()));
        let st = self.cx.state.entry(id).or_insert(Stored {
            open: first,
            ..Stored::default()
        });
        if clicks % 2 == 1 {
            st.open = !st.open;
        }
        if let Some(open) = fold {
            st.open = open;
        }
        let open = st.open || filtering;
        let fold = fold.or(shift.then_some(st.open));
        (open, open || fold.is_some(), fold)
    }

    /// Builds with `build`, every group and row that opens in it opening or closing as `fold` says.
    fn folding<R>(&mut self, fold: Option<bool>, build: impl FnOnce(&mut Self) -> R) -> R {
        let before = match self.cx.props.grids.last_mut() {
            Some(g) => std::mem::replace(&mut g.fold, fold),
            None => None,
        };
        let r = build(self);
        if let Some(g) = self.cx.props.grids.last_mut() {
            g.fold = before;
        }
        r
    }

    /// A property grid's row: `name`, and what `build` builds to edit it (a [`Ui::drag`], a [`Ui::checkbox`],
    /// a [`Ui::combo`]... with a label of `"##"` and something, since the row names it).
    #[track_caller]
    pub fn prop<R>(&mut self, name: &str, build: impl FnOnce(&mut Self) -> R) -> R {
        self.prop_row(name, build).inner
    }

    /// [`Ui::prop`], with a tooltip, an arrow back to its default, a checkbox that turns it on, or the rest
    /// [`Prop`] has:
    ///
    /// ```
    /// # use ruin::im::{Context, DragSpec, Prop};
    /// # let mut doc = ruin::document::Document::new();
    /// # let (mut fog, mut density) = (true, 0.5f32);
    /// # Context::new(&mut doc).frame(&mut doc, |ui| ui.props(|ui| {
    /// ui.prop_row(Prop::new("Density").tip("How thick the fog is").when(&mut fog), |ui| {
    ///     ui.drag("##density", &mut density, DragSpec::default().range(0.0, 1.0))
    /// });
    /// # }));
    /// ```
    #[track_caller]
    pub fn prop_row<'p, R>(
        &mut self,
        prop: impl Into<Prop<'p>>,
        build: impl FnOnce(&mut Self) -> R,
    ) -> PropResponse<R> {
        self.plain_row(prop.into(), |ui, _| build(ui))
    }

    /// A row without rows of its own, noted in the grid: its name is a checkbox when it has one.
    #[track_caller]
    pub(crate) fn plain_row<R>(
        &mut self,
        prop: Prop<'_>,
        value: impl FnOnce(&mut Self, Option<&Act>) -> R,
    ) -> PropResponse<R> {
        let (name, modified) = (prop.name, prop.changed() == Some(true));
        let kind = if prop.item {
            Kind::PropHead
        } else if prop.when.is_some() {
            Kind::PropCheck
        } else {
            Kind::Prop
        };
        let r = self.row_of(kind, prop, value);
        if kind == Kind::PropHead {
            self.doc.set_class(r.node, "leaf", true);
        }
        self.row_starts(shown_part(name), r.node, Some(r.slot), modified);
        r
    }

    /// A row for `value`, with an arrow at its end while it isn't `default` that puts it back: `build` builds what
    /// edits it. [`Response::changed`] when either changed it.
    #[track_caller]
    pub fn prop_or<'p, T: Clone + PartialEq>(
        &mut self,
        prop: impl Into<Prop<'p>>,
        value: &mut T,
        default: &T,
        build: impl FnOnce(&mut Self, &mut T) -> Response,
    ) -> Response {
        let prop = prop.into().modified(value != default);
        let r = self.plain_row(prop, |ui, act| {
            if act == Some(&Act::Reset) {
                value.clone_from(default);
            }
            build(ui, value)
        });
        Response {
            changed: r.inner.changed || r.reset,
            ..r.inner
        }
    }

    /// A row for the same property of several objects: `build` edits one value, and a change is made to all of
    /// them. While they differ, the row says "Multiple values".
    #[track_caller]
    pub fn prop_many<'p, T: Clone + PartialEq>(
        &mut self,
        prop: impl Into<Prop<'p>>,
        values: &mut [&mut T],
        build: impl FnOnce(&mut Self, &mut T) -> Response,
    ) -> Option<Response> {
        let mut value = T::clone(values.first()?);
        let mixed = values.iter().any(|v| **v != value);
        let r = self.prop_row(prop.into().mixed(mixed), |ui| build(ui, &mut value));
        if r.inner.changed {
            for v in values {
                (**v).clone_from(&value);
            }
        }
        Some(r.inner)
    }

    /// A row with no name, as wide as the grid: a row of buttons, a curve, a preview, a note.
    #[track_caller]
    pub fn prop_wide<R>(&mut self, build: impl FnOnce(&mut Self) -> R) -> R {
        let s = self.widget(Kind::PropWide, None);
        let node = self.slot(s).node;
        self.row_starts("", node, Some(s), false);
        self.inside(s, build)
    }

    /// A row with rows of its own: `value` builds what's beside its name, and `rows` the rows under it, once its
    /// arrow has opened it. Returns what each did (`rows`' only if it ran). Closed at first, unless
    /// [`Ui::default_open`] comes before it.
    ///
    /// ```
    /// # use ruin::im::{Context, DragSpec};
    /// # let mut doc = ruin::document::Document::new();
    /// # let mut at = [0.0f32; 3];
    /// # Context::new(&mut doc).frame(&mut doc, |ui| ui.props(|ui| {
    /// ui.prop_node("Position", &mut at, |ui, at| ui.vec3("##at", at, DragSpec::default()), |ui, at| {
    ///     for (name, v) in ["X", "Y", "Z"].iter().zip(at) {
    ///         ui.inspect(name, v);
    ///     }
    /// });
    /// # }));
    /// ```
    #[track_caller]
    pub fn prop_node<'p, S: ?Sized, R, Q>(
        &mut self,
        prop: impl Into<Prop<'p>>,
        state: &mut S,
        value: impl FnOnce(&mut Self, &mut S) -> R,
        rows: impl FnOnce(&mut Self, &mut S) -> Q,
    ) -> (PropResponse<R>, Option<Q>) {
        self.node_of(prop.into(), state, |ui, state, _| value(ui, state), rows)
    }

    #[track_caller]
    pub(crate) fn node_of<S: ?Sized, R, Q>(
        &mut self,
        prop: Prop<'_>,
        state: &mut S,
        value: impl FnOnce(&mut Self, &mut S, Option<&Act>) -> R,
        rows: impl FnOnce(&mut Self, &mut S) -> Q,
    ) -> (PropResponse<R>, Option<Q>) {
        let first = std::mem::take(&mut self.cx.pending_open);
        let (name, modified) = (prop.name, prop.changed() == Some(true));
        let s = self.widget(Kind::PropNode, Some(name));
        let node = self.slot(s).node;
        let outer = self.cx.outer;
        let (mut head, mut inner) = (None, None);
        self.parts(|ui| {
            ui.inside(s, |ui| {
                let r = ui.row_of(Kind::PropHead, prop, |ui, act| {
                    ui.built_at(outer, |ui| value(ui, &mut *state, act))
                });
                let at = ui.row_starts(shown_part(name), node, Some(r.slot), modified);
                let clicks = ui.slot(r.slot).input.clicks;
                let (open, build, fold) = ui.unfold(s, clicks, first);
                ui.show_flag(s, "open", open);
                let under = ui.widget(Kind::PropRows, None);
                inner = ui.inside(under, |ui| {
                    build.then(|| {
                        ui.folding(fold, |ui| {
                            ui.rows_under(at, open, |ui| ui.built_at(outer, |ui| rows(ui, &mut *state)))
                        })
                    })
                });
                head = Some(r);
            });
        });
        (head.expect("the row was built"), inner)
    }

    /// A group of a property grid's rows under a header that closes and opens it, open at first. Returns what
    /// `build` did, if it ran. Groups go in groups too, their rows a step further in.
    #[track_caller]
    pub fn prop_group<R>(&mut self, name: &str, build: impl FnOnce(&mut Self) -> R) -> Option<R> {
        self.cx.pending_open = false;
        self.group_of(name, true, build)
    }

    /// [`Ui::prop_group`], closed at first: for what's seldom changed.
    #[track_caller]
    pub fn prop_group_closed<R>(&mut self, name: &str, build: impl FnOnce(&mut Self) -> R) -> Option<R> {
        self.cx.pending_open = false;
        self.group_of(name, false, build)
    }

    #[track_caller]
    fn group_of<R>(&mut self, name: &str, first: bool, build: impl FnOnce(&mut Self) -> R) -> Option<R> {
        let s = self.widget(Kind::PropGroup, Some(name));
        self.set_label(s, shown_part(name));
        let (node, input) = (self.slot(s).node, self.slot(s).input);
        if input.context.is_some() {
            self.row_menu(s, false, false, false);
        }
        let at = self.row_starts(shown_part(name), node, None, false);
        let (open, build_it, fold) = self.unfold(s, input.clicks, first);
        self.show_flag(s, "open", open);
        self.inside(s, |ui| {
            build_it.then(|| ui.folding(fold, |ui| ui.rows_under(at, open, build)))
        })
    }

    /// Opens row `s`'s context menu: it was asked for this frame.
    fn row_menu(&mut self, s: u32, reset: bool, text: bool, item: bool) {
        let Some(grid) = self.cx.props.grids.last().map(|g| g.id) else {
            return;
        };
        let slot = self.slot(s);
        self.cx.props.menu = Some(Menu {
            grid,
            row: slot.id,
            node: slot.node,
            reset,
            text,
            item,
        });
    }

    /// A row of `kind` (a plain one, one that opens, or one with a checkbox): `value` builds what edits it, given
    /// what its menu or its arrow asked for.
    #[track_caller]
    pub(crate) fn row_of<R>(
        &mut self,
        kind: Kind,
        mut prop: Prop<'_>,
        value: impl FnOnce(&mut Self, Option<&Act>) -> R,
    ) -> PropResponse<R> {
        let s = self.widget(kind, Some(prop.name));
        self.set_label(s, shown_part(prop.name));
        let slot = self.slot(s);
        let (id, node, input, key, body) = (slot.id, slot.node, slot.input, slot.fill, slot.body);
        if let Some(on) = prop.when.as_deref_mut()
            && prop.enabled
            && input.clicks % 2 == 1
        {
            *on = !*on;
        }
        let has_default = prop.changed().is_some();
        let (place, modified) = (self.place(), prop.changed() == Some(true));
        let mut enabled = prop.enabled;
        if let Some(on) = prop.when.as_deref() {
            enabled &= *on;
            self.doc.set_class(node, "on", *on);
        }
        self.doc.set_class(node, "modified", modified);
        self.doc.set_class(node, "mixed", prop.mixed);
        self.doc.set_class(node, "disabled", !enabled);
        if kind == Kind::PropHead {
            self.doc.set_class(node, "item", prop.item);
        }
        if input.context.is_some() {
            self.row_menu(s, modified, prop.text, prop.item);
        }
        let mut act = self.cx.props.act.take_if(|a| a.0 == id).map(|a| a.1);
        let hovered = prop.tip.is_some() && key.is_some_and(|k| self.hovered(k));
        if let Some(g) = self.cx.props.grids.last_mut() {
            g.gutter |= has_default || prop.item;
            if let (true, Some(tip), Some(key)) = (hovered, prop.tip, key) {
                g.tip = Some((id, key, tip.to_owned()));
            }
        }
        let inner = self.inside(s, |ui| {
            // Before the value, which then shows what the press made of it this frame.
            let button = match (modified && prop.enabled, prop.item) {
                (true, _) => Some((Kind::PropReset, Act::Reset)),
                (_, true) => Some((Kind::PropRemove, Act::Remove)),
                _ => None,
            };
            if let Some((kind, does)) = button {
                let b = ui.built_at(Some(place), |ui| ui.widget(kind, None));
                if ui.slot(b).input.clicks > 0 {
                    act = Some(does);
                }
            }
            // Its checkbox shows it from the next frame on.
            if let (Some(Act::Reset), Some(on), Some(default)) = (&act, prop.when, prop.when_default) {
                *on = default;
            }
            value(ui, act.as_ref())
        });
        // Turned off, its controls take no input: those built while it's off too.
        let was = std::mem::replace(&mut self.cx.slots[s as usize].shown_hash, u64::from(!enabled)) != 0;
        if let Some(body) = body.filter(|_| was || !enabled) {
            disable_controls(self.doc, body, !enabled);
        }
        PropResponse {
            inner,
            reset: act == Some(Act::Reset),
            node,
            act,
            slot: s,
        }
    }
}
