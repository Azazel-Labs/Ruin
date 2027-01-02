// An asset browser: tens of thousands of tiles under headings that nest, close and stick. Only the
// tiles in view are elements. Everything else is a place in `tile_lines.rs`.
use std::cell::RefCell;
use std::rc::Rc;

use ruin::bind::Var;
use ruin::collections::{Selection, Tree};
use ruin::document::{FocusFrom, Key};
use ruin::widgets::{Reply, Ui};
use ruin::{Document, EventKind, Modifiers, NodeId, User};

#[path = "tile_lines.rs"]
mod tile_lines;
use tile_lines::{Lines, Over, Place, Shelf, Way};

const PACKS: [&str; 12] = [
    "Harbor", "Forest", "Caves", "Market", "Quarry", "Outpost", "River", "Village", "Desert", "Glacier", "Orchard",
    "Ruins",
];
// What's in a pack, and how big its tiles are.
const KINDS: [(&str, (f32, f32)); 8] = [
    ("Models", (140., 150.)),
    ("Textures", (96., 122.)),
    ("Materials", (96., 122.)),
    ("Icons", (94., 92.)),
    ("Sounds", (200., 72.)),
    ("Maps", (236., 164.)),
    ("Animations", (140., 150.)),
    ("Effects", (116., 136.)),
];
const THINGS: [[&str; 5]; 8] = [
    ["Crate", "Lantern", "Barrel", "Cart", "Statue"],
    ["Bark", "Cobble", "Plaster", "Moss", "Slate"],
    ["Brass", "Oak", "Wool", "Marble", "Glass"],
    ["Key", "Potion", "Scroll", "Coin", "Shield"],
    ["Footstep", "Creak", "Splash", "Wind", "Bell"],
    ["Cove", "Ridge", "Crossing", "Tower", "Hollow"],
    ["Walk", "Climb", "Wave", "Jump", "Rest"],
    ["Spark", "Smoke", "Ripple", "Glow", "Dust"],
];
const BAR: f32 = 36.;

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
pub(crate) enum Group {
    Pack(usize),
    Kind(usize),
    /// One kind of thing in one pack, whichever it's under.
    Both(usize, usize),
}

pub(crate) type Stop = tile_lines::Stop<Group>;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum By {
    Pack,
    Kind,
    KindAlone,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Sort {
    Name,
    Largest,
}

pub(crate) struct Asset {
    pub name: String,
    pub pack: usize,
    pub kind: usize,
    pub kb: usize,
}

// Some packs have none of a kind, and some a single one.
fn amount(pack: usize, kind: usize) -> usize {
    match (pack * 5 + kind * 3) % 17 {
        4 => 0,
        9 => 1,
        n => 240 + n * 47 + pack * 13,
    }
}

fn assets() -> Vec<Asset> {
    let mut all = Vec::new();
    for (pack, packed) in PACKS.iter().enumerate() {
        for (kind, things) in THINGS.iter().enumerate() {
            all.extend((0..amount(pack, kind)).map(|i| Asset {
                name: format!("{packed} {} {:03}", things[i % 5], i / 5 + 1),
                pack,
                kind,
                kb: (i * 7919 + pack * 31 + kind * 17) % 9000 + 12,
            }));
        }
    }
    all
}

/// Something the user did, to be acted on once all of a frame's input has been read.
enum Act {
    Pick(Stop, Modifiers),
    Focused(Stop),
    Key(User, Key, Modifiers),
    Heading(User, Group),
}

/// An element of the view: where it is, and its place in its group, for a screen reader.
#[derive(Clone, PartialEq)]
struct Shown {
    place: Place<Group>,
    level: usize,
    nth: usize,
    of: usize,
}

/// What stays where it is on the screen while everything around it moves.
struct Hold {
    stop: Stop,
    active: Stop,
    /// How far under the top of the view it is, and how far the view was scrolled for that.
    under: f32,
    scroll: f32,
}

pub(crate) struct Tiles {
    ui: Ui,
    pub assets: Rc<Vec<Asset>>,
    pub scroll: NodeId,
    sheet: NodeId,
    bar: NodeId,
    bar_group: Var<Option<Group>>,
    pub open: Var<Tree<Group>>,
    pub selection: Var<Selection<usize>>,
    pub query: Var<String>,
    pub by: Var<By>,
    pub sort: Var<Sort>,
    /// The one tile or heading that Tab goes to, and the arrow keys go on from.
    pub active: Var<Stop>,
    counts: Var<Vec<usize>>,
    status: Var<String>,
    shown: Var<Vec<Shown>>,
    acts: Rc<RefCell<Vec<Act>>>,
    pub(crate) lines: Lines<Group>,
    width: f32,
    made_of: Option<[u64; 4]>,
    told: Option<[u64; 2]>,
    layouts: u64,
    column: Option<f32>,
    hold: Option<Hold>,
}

fn title(group: Group, by: By) -> &'static str {
    match (group, by) {
        (Group::Pack(p), _) | (Group::Both(p, _), By::Kind) => PACKS[p],
        (Group::Kind(k), _) | (Group::Both(_, k), _) => KINDS[k].0,
    }
}

fn parent(group: Group, by: By) -> Option<Group> {
    match (group, by) {
        (Group::Both(p, _), By::Pack) => Some(Group::Pack(p)),
        (Group::Both(_, k), _) => Some(Group::Kind(k)),
        _ => None,
    }
}

fn children(group: Option<Group>, by: By) -> Vec<Group> {
    match (group, by) {
        (None, By::Pack) => (0..PACKS.len()).map(Group::Pack).collect(),
        (None, _) => (0..KINDS.len()).map(Group::Kind).collect(),
        (Some(Group::Pack(p)), _) => (0..KINDS.len()).map(|k| Group::Both(p, k)).collect(),
        (Some(Group::Kind(k)), By::Kind) => (0..PACKS.len()).map(|p| Group::Both(p, k)).collect(),
        _ => Vec::new(),
    }
}

/// Where a group's count is in `Tiles::counts`.
fn slot(group: Group) -> usize {
    match group {
        Group::Pack(p) => p,
        Group::Kind(k) => PACKS.len() + k,
        Group::Both(p, k) => PACKS.len() + KINDS.len() + p * KINDS.len() + k,
    }
}

pub(crate) fn id(stop: Stop) -> String {
    match stop {
        Stop::Tile(item) => format!("asset-{item}"),
        Stop::Head(group) => format!("group-{}", slot(group)),
    }
}

impl Tiles {
    pub(crate) fn new(doc: &mut Document) -> Self {
        let mut ui = Ui::new(doc);
        doc.set_stylesheet("tiles", include_str!("asset_tiles.css"));
        let root = ui.root();
        let main = ui.element(doc, root, r#"<div class="browser"></div>"#);
        let (query, by, sort) = (ui.var(String::new()), ui.var(By::Pack), ui.var(Sort::Name));
        let mut tree = Tree::default();
        for pack in 0..PACKS.len() {
            tree.toggle(Group::Pack(pack));
        }
        for kind in 0..KINDS.len() {
            tree.toggle(Group::Kind(kind));
            for pack in 0..PACKS.len() {
                tree.toggle(Group::Both(pack, kind));
            }
        }
        let status = ui.var(String::new());
        toolbar(&mut ui, doc, main, &query, &by, &sort, &status);
        let view = r#"<div class="view"></div>"#;
        let scroll = ui.element(doc, main, view);
        let tree_of =
            r#"<div class="sheet" role="tree" aria-label="Assets" aria-multiselectable="true" navkeys="app"></div>"#;
        let sheet = ui.element(doc, scroll, tree_of);
        let bar = ui.element(
            doc,
            scroll,
            r#"<button class="stuck" tabindex="-1" aria-hidden="true"></button>"#,
        );
        let app = Self {
            assets: Rc::new(assets()),
            scroll,
            sheet,
            bar,
            bar_group: ui.var(None),
            open: ui.var(tree),
            selection: ui.var(Selection::default()),
            active: ui.var(Stop::Head(Group::Pack(0))),
            counts: ui.var(Vec::new()),
            shown: ui.var(Vec::new()),
            acts: Rc::default(),
            lines: Lines::new(&[], 0, 0., |_| unreachable!()),
            width: 0.,
            made_of: None,
            told: None,
            layouts: 0,
            column: None,
            hold: None,
            query,
            by,
            sort,
            status,
            ui,
        };
        app.build(doc)
    }

    fn build(mut self, doc: &mut Document) -> Self {
        let acts = self.acts.clone();
        self.ui.on(self.sheet, move |_, e| {
            if let EventKind::Key { key, .. } = e.kind {
                acts.borrow_mut().push(Act::Key(e.user, key, e.mods));
            }
            Reply::Unhandled
        });
        let (acts, group) = (self.acts.clone(), self.bar_group.clone());
        self.ui.on(self.bar, move |_, e| {
            if let (EventKind::Activated, Some(group)) = (&e.kind, group.peek()) {
                acts.borrow_mut().push(Act::Heading(e.user, group));
            }
            Reply::Unhandled
        });
        let (group, by, counts) = (self.bar_group.clone(), self.by.clone(), self.counts.clone());
        self.ui.bind_text(doc, self.bar, move || {
            let (Some(group), by) = (group.get(), by.get()) else {
                return String::new();
            };
            let count = counts.with(|c| c.get(slot(group)).copied().unwrap_or(0));
            let above = parent(group, by).map_or(String::new(), |p| format!("{}  /  ", title(p, by)));
            format!("{above}{}   {count}", title(group, by))
        });
        let (acts, assets, active) = (self.acts.clone(), self.assets.clone(), self.active.clone());
        let (selection, open) = (self.selection.clone(), self.open.clone());
        let (by, counts) = (self.by.clone(), self.counts.clone());
        self.ui.each(
            doc,
            self.sheet,
            &self.shown,
            |s| s.place.stop,
            move |ui, doc, at, shown| {
                let stop = shown.peek().place.stop;
                let node = match stop {
                    Stop::Tile(item) => tile(ui, doc, at, &assets[item], item, &selection),
                    Stop::Head(group) => heading(ui, doc, at, group, &open, &by, &counts),
                };
                doc.set_attr(node, "id", Some(&id(stop)));
                let acts = acts.clone();
                ui.on(node, move |_, e| {
                    match e.kind {
                        EventKind::Activated => acts.borrow_mut().push(Act::Pick(stop, e.mods)),
                        EventKind::Focused => acts.borrow_mut().push(Act::Focused(stop)),
                        _ => {}
                    }
                    Reply::Unhandled
                });
                let active = active.clone();
                ui.bind_attr(doc, node, "tabindex", move || {
                    Some(if active.get() == stop { 0 } else { -1 })
                });
                let place = shown.clone();
                ui.bind_attr(doc, node, "style", move || {
                    let Place { x, y, w, h, .. } = place.get().place;
                    Some(format!("left:{x}px;top:{y}px;width:{w}px;height:{h}px"))
                });
                for (name, read) in [
                    ("aria-level", (|s| s.level) as fn(&Shown) -> usize),
                    ("aria-posinset", |s| s.nth + 1),
                    ("aria-setsize", |s| s.of),
                ] {
                    let shown = shown.clone();
                    ui.bind_attr(doc, node, name, move || Some(shown.with(read)));
                }
            },
        );
        self
    }

    /// One frame: takes the input, lays out what changed, and shows what's in view.
    pub(crate) fn update(&mut self, doc: &mut Document) {
        self.ui.update(doc);
        let acts = std::mem::take(&mut *self.acts.borrow_mut());
        for act in acts {
            self.arrange(doc);
            self.act(doc, act);
        }
        self.arrange(doc);
        self.show(doc);
        self.ui.flush(doc);
    }

    /// Lays everything out again when something it's made of changed, keeping what the user looks at where it is.
    fn arrange(&mut self, doc: &mut Document) {
        // The sheet is as wide as the view without its scrollbar.
        let Some(width) = doc.element_rect(self.sheet).map(|r| r.w) else {
            return;
        };
        let made_of = [
            self.open.version(),
            self.query.version(),
            self.by.version(),
            self.sort.version(),
        ];
        if self.made_of == Some(made_of) && self.width == width {
            return;
        }
        let hold = self.hold(doc);
        let lines = self.lay_out(width);
        let was = std::mem::replace(&mut self.lines, lines);
        (self.made_of, self.width, self.column) = (Some(made_of), width, None);
        self.layouts += 1;
        doc.set_attr(
            self.sheet,
            "style",
            Some(&format!("height:{}px", self.lines.height() + GAP_UNDER)),
        );
        let active = self.active.peek();
        let now = self.still(&was, active);
        if now != active {
            self.move_focus(doc, active, now);
        }
        let Some(mut hold) = hold else { return };
        let (stop, moved) = (self.still(&was, hold.stop), hold.stop);
        let Some(place) = self.lines.place(stop) else {
            return;
        };
        if stop != moved && matches!((stop, moved), (Stop::Head(_), Stop::Tile(_))) {
            // What was read has closed: its heading goes to the top.
            hold.under = 0.;
        }
        let end = self.lines.height() + GAP_UNDER - self.view_height(doc);
        let to = (place.y - hold.under).clamp(0., end.max(0.));
        doc.scroll_to(self.scroll, (0., to));
        self.hold = Some(Hold {
            stop,
            active: now,
            scroll: to,
            ..hold
        });
    }

    /// What to keep still. Until the user scrolls it's the same one, so that a window made narrow and wide again shows
    /// what it did.
    fn hold(&mut self, doc: &Document) -> Option<Hold> {
        let (scroll, active) = (doc.scroll_offset(self.scroll).1, self.active.peek());
        if let Some(hold) = self.hold.take()
            && hold.active == active
            && (hold.scroll - scroll).abs() < 0.5
        {
            return Some(hold);
        }
        let height = self.view_height(doc);
        let in_view = |p: &Place<Group>| p.y + p.h > scroll && p.y < scroll + height;
        let place = self.lines.place(active).filter(in_view).or_else(|| {
            let first = self.lines.first_at(scroll + if scroll > 0. { BAR } else { 0. })?;
            self.lines.place(first)
        })?;
        // At the very top, that's what stays.
        (scroll > 0. || place.stop == active).then_some(Hold {
            stop: place.stop,
            active,
            under: place.y - scroll,
            scroll,
        })
    }

    /// Where `stop`, which was in `was`, is now: itself, the heading it's closed under, or what was nearest.
    fn still(&self, was: &Lines<Group>, stop: Stop) -> Stop {
        if self.lines.has(stop) {
            return stop;
        }
        let mut group = match stop {
            Stop::Tile(item) => was.within(item).map(|(g, ..)| g),
            Stop::Head(group) => Some(group),
        };
        while let Some(g) = group {
            if self.lines.has(Stop::Head(g)) && !self.open.with(|t| t.is_open(&g)) {
                return Stop::Head(g);
            }
            group = parent(g, self.by.peek());
        }
        let near = was.nearest_in(stop, &self.lines);
        near.or_else(|| self.lines.end(Way::Back, Over::All)).unwrap_or(stop)
    }

    fn lay_out(&self, width: f32) -> Lines<Group> {
        let (by, query) = (self.by.peek(), self.query.peek().trim().to_lowercase());
        let mut items: Vec<_> = (0..self.assets.len())
            .filter(|&i| query.is_empty() || self.assets[i].name.to_lowercase().contains(&query))
            .collect();
        match self.sort.peek() {
            Sort::Name => items.sort_by(|&a, &b| self.assets[a].name.cmp(&self.assets[b].name)),
            Sort::Largest => items.sort_by_key(|&i| std::cmp::Reverse(self.assets[i].kb)),
        }
        let mut counts = vec![0; slot(Group::Both(PACKS.len(), 0))];
        let mut shelves = vec![Vec::new(); counts.len()];
        for i in items {
            let Asset { pack, kind, .. } = self.assets[i];
            for group in [Group::Pack(pack), Group::Kind(kind), Group::Both(pack, kind)] {
                counts[slot(group)] += 1;
            }
            let group = if by == By::KindAlone {
                Group::Kind(kind)
            } else {
                Group::Both(pack, kind)
            };
            shelves[slot(group)].push(i);
        }
        let some = |g: &Group| query.is_empty() || counts[slot(*g)] > 0;
        let of = |g| children(g, by).into_iter().filter(some).collect::<Vec<_>>();
        let rows = self.open.with(|tree| tree.rows(of(None), |&g| of(Some(g))).unwrap());
        let lines = Lines::new(&rows, self.assets.len(), width, |group| Shelf {
            head: if parent(group, by).is_none() { 46. } else { 34. },
            tile: match group {
                Group::Kind(k) | Group::Both(_, k) => KINDS[k].1,
                Group::Pack(_) => (1., 1.),
            },
            items: if self.open.with(|t| t.is_open(&group)) {
                std::mem::take(&mut shelves[slot(group)])
            } else {
                Vec::new()
            },
        });
        self.counts.set(counts);
        lines
    }

    fn view_height(&self, doc: &Document) -> f32 {
        doc.element_rect(self.scroll).map_or(0., |r| r.h)
    }

    fn show(&mut self, doc: &mut Document) {
        let (top, height, by) = (doc.scroll_offset(self.scroll).1, self.view_height(doc), self.by.peek());
        // The one Tab goes to is kept, wherever it's scrolled off to, and so is any that has the focus.
        let mut also = vec![self.active.peek()];
        also.extend(self.shown.with(|shown| {
            let focus = User::ALL.map(|u| doc.focused(u));
            let held = |s: &&Shown| {
                focus
                    .iter()
                    .flatten()
                    .any(|&n| doc.attr(n, "id") == Some(&id(s.place.stop)))
            };
            shown.iter().filter(held).map(|s| s.place.stop).collect::<Vec<_>>()
        }));
        let view = self.lines.view(top, height, &also);
        let shown = view.into_iter().map(|place| {
            let (group, nth, of) = match place.stop {
                Stop::Tile(item) => self.lines.within(item).unwrap(),
                Stop::Head(group) => {
                    let all = children(parent(group, by), by);
                    let mut shown = all.iter().filter(|&&g| self.lines.has(Stop::Head(g)));
                    (
                        group,
                        shown.position(|&g| g == group).unwrap(),
                        shown_count(&all, &self.lines),
                    )
                }
            };
            let level = 1 + usize::from(parent(group, by).is_some());
            let level = level + usize::from(matches!(place.stop, Stop::Tile(_)));
            Shown { place, level, nth, of }
        });
        self.shown.set(shown.collect());

        // The heading of what's at the top stays there once its own has gone, until the next pushes it out.
        let over = self
            .lines
            .heading_at(top)
            .filter(|&(group, _)| self.lines.place(Stop::Head(group)).is_some_and(|p| p.y < top));
        doc.set_class(self.bar, "on", over.is_some());
        if let Some((_, next)) = over {
            doc.set_translate(self.bar, Some((0., top + (next - top - BAR).min(0.))));
        }
        self.bar_group.set(over.map(|(group, _)| group));

        let told = [self.selection.version(), self.layouts];
        if self.told != Some(told) {
            self.told = Some(told);
            let of = self.counts.with(|c| c.iter().take(PACKS.len()).sum::<usize>());
            let (chosen, away) = self.selection.with(|s| {
                let away = s.iter().filter(|&&i| !self.lines.has(Stop::Tile(i))).count();
                (s.iter().len(), away)
            });
            let away = if away > 0 {
                format!(" ({away} not shown)")
            } else {
                String::new()
            };
            self.status.set(format!("{of} assets, {chosen} selected{away}"));
        }
    }

    fn act(&mut self, doc: &mut Document, act: Act) {
        match act {
            Act::Focused(stop) => {
                if self.active.peek() != stop && self.lines.has(stop) {
                    self.active.set(stop);
                    self.column = None;
                }
            }
            Act::Pick(Stop::Head(group), _) => _ = self.open.update(|t| t.toggle(group)),
            Act::Pick(Stop::Tile(item), mods) => self.select(item, mods.shift, mods.ctrl || mods.meta),
            Act::Heading(user, group) => {
                let stop = Stop::Head(group);
                if let Some(place) = self.lines.place(stop) {
                    doc.scroll_to(self.scroll, (0., place.y));
                    self.go(doc, user, stop);
                }
            }
            Act::Key(_, Key::SelectAll, _) => self.selection.update(|s| {
                let order = self.lines.order();
                if let (Some(&first), Some(&last)) = (order.first(), order.last()) {
                    s.select(first);
                    s.extend(order, last);
                }
            }),
            Act::Key(user, key, mods) => self.key(doc, user, key, mods),
        }
    }

    fn select(&self, item: usize, range: bool, toggle: bool) {
        self.selection.update(|s| {
            if range {
                s.extend(self.lines.order(), item);
            } else if toggle {
                s.toggle(item);
            } else {
                s.select(item);
            }
        });
    }

    fn key(&mut self, doc: &mut Document, user: User, key: Key, mods: Modifiers) {
        let (from, command) = (self.active.peek(), mods.ctrl || mods.meta);
        let Some(place) = self.lines.place(from) else { return };
        let column = self.column.unwrap_or(place.x + place.w / 2.);
        let column = if matches!((from, self.column), (Stop::Head(_), None)) {
            0.
        } else {
            column
        };
        let forward = matches!(key, Key::Down | Key::Right | Key::WordRight | Key::End | Key::PageDown);
        let way = if forward { Way::On } else { Way::Back };
        let over = if mods.shift { Over::Tiles } else { Over::All };
        let (lines, height) = (&self.lines, self.view_height(doc) - BAR);
        let to = match (key, from) {
            (Key::Up | Key::Down, _) => lines.across(from, column, way, over),
            (Key::PageUp | Key::PageDown, _) => lines.page(from, column, height, way),
            (Key::Home | Key::End, _) if command => lines.end(way, over),
            (Key::Home | Key::End, _) => lines.line_end(from, way),
            (Key::Left | Key::WordLeft | Key::Right | Key::WordRight, Stop::Tile(item)) => lines.beside(item, way),
            // On a heading, they open and close it, and go in and out.
            (Key::Left | Key::Right, Stop::Head(group)) => {
                let open = self.open.with(|t| t.is_open(&group));
                if open != forward {
                    self.open.update(|t| t.toggle(group));
                    return;
                } else if forward {
                    lines
                        .first_in(group)
                        .or_else(|| lines.across(from, 0., Way::On, Over::All))
                } else {
                    parent(group, self.by.peek()).map(Stop::Head)
                }
            }
            _ => return,
        };
        let Some(to) = to else { return };
        self.go(doc, user, to);
        if matches!(key, Key::Up | Key::Down | Key::PageUp | Key::PageDown) {
            self.column = Some(column);
        }
        if let Stop::Tile(item) = to
            && (!command || mods.shift)
        {
            self.select(item, mods.shift, false);
        }
    }

    /// Moves to `stop`, with the user's focus, and scrolls no further than shows it.
    pub(crate) fn go(&mut self, doc: &mut Document, user: User, stop: Stop) {
        let Some(place) = self.lines.place(stop) else { return };
        self.active.set(stop);
        self.column = None;
        let (top, height) = (doc.scroll_offset(self.scroll).1, self.view_height(doc));
        let bar = if matches!(stop, Stop::Head(_)) && place.y <= 0. {
            0.
        } else {
            BAR
        };
        let to = top.max(place.y + place.h + GAP_UNDER - height).min(place.y - bar);
        doc.scroll_to(self.scroll, (0., to));
        self.show(doc);
        self.ui.flush(doc);
        let node = doc.element_by_id(&id(stop)).unwrap();
        doc.focus(user, Some(node), FocusFrom::Keyboard);
    }

    /// Makes `to` the active one in place of `from`, which isn't shown any more. Only a user who was on it goes along.
    fn move_focus(&mut self, doc: &mut Document, from: Stop, to: Stop) {
        self.active.set(to);
        let Some(node) = doc.element_by_id(&id(from)) else {
            return;
        };
        let on: Vec<_> = User::ALL
            .into_iter()
            .filter(|&u| doc.focused(u) == Some(node))
            .collect();
        if on.is_empty() {
            return;
        }
        self.show(doc);
        self.ui.flush(doc);
        for user in on {
            doc.focus(user, doc.element_by_id(&id(to)), FocusFrom::Keyboard);
        }
    }
}

const GAP_UNDER: f32 = 10.;

fn shown_count(all: &[Group], lines: &Lines<Group>) -> usize {
    all.iter().filter(|&&g| lines.has(Stop::Head(g))).count()
}

fn toolbar(
    ui: &mut Ui,
    doc: &mut Document,
    main: NodeId,
    query: &Var<String>,
    by: &Var<By>,
    sort: &Var<Sort>,
    status: &Var<String>,
) {
    let bar = ui.element(doc, main, r#"<div class="tools"></div>"#);
    let name = ui.element(doc, bar, "<h1></h1>");
    ui.static_text(doc, name, "Assets");
    let field = ui.field(doc, bar, "", query);
    let input = doc.tree().descendants(field).find(|&n| doc.value(n).is_some()).unwrap();
    doc.set_attr(input, "id", Some("search"));
    doc.set_attr(input, "placeholder", Some("Search by name"));
    doc.set_attr(input, "aria-label", Some("Search by name"));
    let (to, now) = (by.clone(), by.clone());
    let group = ui.button(doc, bar, "", move |_| {
        to.update(|by| {
            *by = match by {
                By::Pack => By::Kind,
                By::Kind => By::KindAlone,
                By::KindAlone => By::Pack,
            }
        })
    });
    doc.set_attr(group, "id", Some("group"));
    ui.bind_text(doc, group, move || match now.get() {
        By::Pack => "By pack, then kind",
        By::Kind => "By kind, then pack",
        By::KindAlone => "By kind alone",
    });
    let (to, now) = (sort.clone(), sort.clone());
    let order = ui.button(doc, bar, "", move |_| {
        to.update(|s| *s = if *s == Sort::Name { Sort::Largest } else { Sort::Name })
    });
    doc.set_attr(order, "id", Some("sort"));
    ui.bind_text(doc, order, move || match now.get() {
        Sort::Name => "Sorted by name",
        Sort::Largest => "Largest first",
    });
    let line = ui.element(doc, bar, r#"<div id="status" role="status"></div>"#);
    let status = status.clone();
    ui.bind_text(doc, line, move || status.get());
}

fn tile(
    ui: &mut Ui,
    doc: &mut Document,
    parent: NodeId,
    asset: &Asset,
    item: usize,
    selection: &Var<Selection<usize>>,
) -> NodeId {
    let node = ui.element(doc, parent, r#"<button class="tile" role="treeitem"></button>"#);
    doc.set_class(node, &KINDS[asset.kind].0.to_lowercase(), true);
    let picture = ui.element(doc, node, r#"<i class="thumb"></i>"#);
    let hue = (asset.pack * 47 + item % 5 * 31 + item % 7 * 4) % 360;
    doc.set_attr(picture, "style", Some(&format!("--hue:{hue}")));
    let name = ui.element(doc, node, "<b></b>");
    // The pack's name is beside the size, where there's room for it.
    let short = asset.name.trim_start_matches(PACKS[asset.pack]).trim();
    ui.static_text(doc, name, short);
    let size = match asset.kb {
        kb @ 0..1000 => format!("{kb} KB"),
        kb => format!("{:.1} MB", kb as f32 / 1000.),
    };
    let line = ui.element(doc, node, "<small></small>");
    ui.static_text(doc, line, &format!("{}, {size}", PACKS[asset.pack]));
    let chosen = selection.clone();
    ui.bind_attr(doc, node, "aria-selected", move || {
        Some(chosen.with(|s| s.contains(&item)))
    });
    node
}

fn heading(
    ui: &mut Ui,
    doc: &mut Document,
    at: NodeId,
    group: Group,
    open: &Var<Tree<Group>>,
    by: &Var<By>,
    counts: &Var<Vec<usize>>,
) -> NodeId {
    let node = ui.element(doc, at, r#"<button class="heading" role="treeitem"></button>"#);
    doc.set_class(node, "under", matches!(group, Group::Both(..)));
    let open = open.clone();
    ui.bind_attr(doc, node, "aria-expanded", move || {
        Some(open.with(|t| t.is_open(&group)))
    });
    ui.element(doc, node, r#"<i class="arrow"></i>"#);
    let name = ui.element(doc, node, "<b></b>");
    let by = by.clone();
    ui.bind_text(doc, name, move || title(group, by.get()));
    let count = ui.element(doc, node, "<small></small>");
    let counts = counts.clone();
    ui.bind_text(doc, count, move || {
        match counts.with(|c| c.get(slot(group)).copied().unwrap_or(0)) {
            0 => "empty".to_string(),
            n => n.to_string(),
        }
    });
    node
}
