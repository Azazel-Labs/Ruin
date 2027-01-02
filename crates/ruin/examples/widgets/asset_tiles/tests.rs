use super::asset_tiles::*;
use ruin::document::{FocusFrom, Role};
use ruin::{Button, Document, Input, KeyEvent, Modifiers, NodeId, Pointer, User};

const ME: User = User::FIRST;

struct Page {
    doc: Document,
    app: Tiles,
    size: (f32, f32),
}

impl Page {
    fn new() -> Self {
        let mut doc = Document::new();
        let app = Tiles::new(&mut doc);
        let mut page = Self {
            doc,
            app,
            size: (980., 720.),
        };
        page.settle();
        page
    }

    /// A single frame, which has to be right by itself: what it changed is what a fresh frame draws, everything in view
    /// is there, and nothing else is.
    fn step(&mut self) {
        let viewport = ruin::Viewport {
            width: self.size.0,
            height: self.size.1,
            auto_height: false,
        };
        self.app.update(&mut self.doc);
        self.doc.update(viewport);
        let fresh = self.doc.frame(viewport).display_list;
        assert!(
            self.doc.current().unwrap().display_list == fresh,
            "differs from a fresh frame"
        );
        let d = self.doc.diagnostics();
        assert!(d.is_empty(), "{}", self.doc.render_diagnostics(&d));
    }

    fn settle(&mut self) {
        for _ in 0..4 {
            self.step();
        }
        self.check();
    }

    fn check(&mut self) {
        let view = self.doc.element_rect(self.app.scroll).unwrap();
        let lines = &self.app.lines;
        let should: Vec<_> = lines
            .view(self.top(), view.h, &[])
            .into_iter()
            .map(|p| p.stop)
            .collect();
        for &stop in &should {
            assert!(self.node(stop).is_some(), "{stop:?} is in view and isn't there");
        }
        // Besides those, only the one Tab goes to, and one that still has the focus.
        let made = self.stops().len();
        assert!(made <= should.len() + 2, "{made} made for {} in view", should.len());
        let tab: Vec<_> = self
            .stops()
            .into_iter()
            .filter(|&n| self.doc.attr(n, "tabindex") == Some("0"))
            .collect();
        assert_eq!(
            tab,
            [self.node(self.app.active.peek()).expect("Tab has somewhere to go")]
        );
    }

    fn stops(&self) -> Vec<NodeId> {
        let tree = self.doc.tree();
        tree.descendants(tree.root())
            .filter(|&n| self.doc.attr(n, "role") == Some("treeitem"))
            .collect()
    }

    fn node(&self, stop: Stop) -> Option<NodeId> {
        self.doc.element_by_id(&id(stop))
    }

    fn top(&self) -> f32 {
        self.doc.scroll_offset(self.app.scroll).1
    }

    /// Where `stop` is drawn, from the top of the view.
    fn y(&self, stop: Stop) -> f32 {
        let node = self.node(stop).unwrap_or_else(|| panic!("{stop:?} isn't there"));
        self.doc.drawn_rect(node).unwrap().y - self.doc.element_rect(self.app.scroll).unwrap().y
    }

    fn scroll(&mut self, y: f32) {
        self.doc.scroll_to(self.app.scroll, (0., y)).unwrap();
        self.settle();
    }

    fn key(&mut self, key: &str, mods: Modifiers) {
        for event in [KeyEvent::down(key, key), KeyEvent::up(key, key)] {
            self.doc.input(ME, Input::Key(event.with_mods(mods)));
        }
        self.step();
        self.settle();
        assert_eq!(self.doc.focused(ME), self.node(self.app.active.peek()), "after {key}");
    }

    fn press(&mut self, key: &str) -> Stop {
        self.key(key, Modifiers::NONE);
        self.app.active.peek()
    }

    fn click(&mut self, node: NodeId, mods: Modifiers) {
        let r = self.doc.drawn_rect(node).unwrap();
        let pointer = Pointer::mouse(r.x + r.w / 2., r.y + r.h / 2.);
        for (key, on) in [("Shift", mods.shift), ("Control", mods.ctrl)] {
            if on {
                self.doc.input(ME, Input::Key(KeyEvent::down(key, key).with_mods(mods)));
            }
        }
        let button = Button::Primary;
        self.doc.input(ME, Input::PointerMove(pointer));
        self.doc.input(ME, Input::PointerDown { pointer, button });
        self.doc.input(ME, Input::PointerUp { pointer, button });
        for (key, on) in [("Shift", mods.shift), ("Control", mods.ctrl)] {
            if on {
                self.doc.input(ME, Input::Key(KeyEvent::up(key, key)));
            }
        }
        self.step();
    }

    fn go(&mut self, stop: Stop) {
        self.app.go(&mut self.doc, ME, stop);
        self.settle();
        assert_eq!(self.app.active.peek(), stop);
    }

    fn toggle(&mut self, group: Group) {
        self.app.open.update(|t| t.toggle(group));
        self.step();
    }

    fn chosen(&self) -> Vec<usize> {
        self.app.selection.with(|s| {
            let mut all: Vec<_> = s.iter().copied().collect();
            all.sort();
            all
        })
    }

    /// The items of a group, as it shows them.
    fn items(&self, pack: usize, kind: usize) -> Vec<usize> {
        let of = |&&i: &&usize| (self.app.assets[i].pack, self.app.assets[i].kind) == (pack, kind);
        self.app.lines.order().iter().filter(of).copied().collect()
    }

    fn snapshot(&mut self, name: &str) {
        let Some(dir) = std::env::var_os("RUIN_TILES_PNG") else {
            return;
        };
        let frame = self.doc.current().unwrap().clone();
        let image = self.doc.render(&frame, 2.0);
        let file = std::fs::File::create(std::path::Path::new(&dir).join(name)).unwrap();
        let mut encoder = png::Encoder::new(file, image.width, image.height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.write_header().unwrap().write_image_data(&image.pixels).unwrap();
    }
}

fn near(a: f32, b: f32) {
    assert!((a - b).abs() < 1., "{a} isn't {b}");
}

#[test]
fn only_the_tiles_in_view_are_made() {
    let mut p = Page::new();
    assert!(p.app.assets.len() > 50_000);
    let end = p.app.lines.height();
    for part in 0..=20 {
        p.scroll(end * part as f32 / 20.);
        assert!(p.stops().len() < 140, "{} elements", p.stops().len());
    }
    // The very last tile is in view at the end.
    let last = Stop::Tile(*p.app.lines.order().last().unwrap());
    assert!(p.y(last) > 0.);
    p.snapshot("end.png");
}

#[test]
fn a_narrower_window_has_fewer_columns_and_keeps_the_readers_place() {
    let mut p = Page::new();
    let item = p.items(5, 1)[203];
    let place = p.app.lines.place(Stop::Tile(item)).unwrap();
    p.scroll(place.y - 100.);
    let first = p.app.lines.first_at(p.top() + 36.).unwrap();
    let (was, top) = (p.y(first), p.top());
    for width in [700., 431., 300., 1400., 640., 980.] {
        p.size.0 = width;
        p.step();
        p.step();
        near(p.y(first), was);
        p.settle();
        near(p.y(first), was);
    }
    near(p.top(), top);
}

#[test]
fn the_place_is_kept_at_the_far_end_too() {
    let mut p = Page::new();
    let last = Stop::Tile(*p.app.lines.order().last().unwrap());
    p.go(last);
    let was = p.y(last);
    // Narrower is taller, and the view is already as far down as it went.
    p.size.0 = 420.;
    p.step();
    p.step();
    near(p.y(last), was);
    p.size.0 = 980.;
    p.step();
    p.step();
    near(p.y(last), was);
    // A group opened above it makes the sheet longer by more than a screen in one frame.
    p.toggle(Group::Pack(0));
    near(p.y(last), was);
    p.toggle(Group::Pack(0));
    near(p.y(last), was);
}

#[test]
fn closing_above_in_and_below_the_view() {
    let mut p = Page::new();
    let items = p.items(6, 1);
    p.scroll(p.app.lines.place(Stop::Tile(items[100])).unwrap().y - 60.);
    let (tile, was) = (Stop::Tile(items[100]), p.y(Stop::Tile(items[100])));
    for group in [Group::Both(6, 0), Group::Pack(2), Group::Both(6, 2), Group::Pack(7)] {
        p.toggle(group);
        near(p.y(tile), was);
    }
    for group in [Group::Pack(2), Group::Both(6, 0)] {
        p.toggle(group);
        near(p.y(tile), was);
    }
    // The group being read: its heading takes the top.
    p.toggle(Group::Both(6, 1));
    near(p.y(Stop::Head(Group::Both(6, 1))), 0.);
    p.toggle(Group::Both(6, 1));
    near(p.y(Stop::Head(Group::Both(6, 1))), 0.);
    // And the group around it.
    p.scroll(p.app.lines.place(tile).unwrap().y - 60.);
    p.toggle(Group::Pack(6));
    near(p.y(Stop::Head(Group::Pack(6))), 0.);
    // All of them closed leaves less than a screen.
    for pack in 0..12 {
        if p.app.open.with(|t| t.is_open(&Group::Pack(pack))) {
            p.app.open.update(|t| t.toggle(Group::Pack(pack)));
        }
    }
    p.step();
    p.settle();
    assert_eq!((p.top(), p.stops().len()), (0., 12));
}

#[test]
fn groups_with_nothing_or_one_thing() {
    let mut p = Page::new();
    let amounts: Vec<_> = (0..96).map(|i| p.items(i / 8, i % 8).len()).collect();
    let empty = amounts.iter().position(|&n| n == 0).unwrap();
    let single = amounts.iter().position(|&n| n == 1).unwrap();
    for (at, n) in [(empty, 0), (single, 1)] {
        let group = Group::Both(at / 8, at % 8);
        p.go(Stop::Head(group));
        p.snapshot(if n == 0 { "empty.png" } else { "single.png" });
        let next = p
            .app
            .lines
            .heading_at(p.app.lines.place(Stop::Head(group)).unwrap().y)
            .unwrap()
            .1;
        let place = p.app.lines.place(Stop::Head(group)).unwrap();
        assert_eq!(next > place.y + place.h, n > 0);
        // Down goes past it, and Up comes back.
        assert_ne!(p.press("ArrowDown"), Stop::Head(group));
        assert_eq!(p.press("ArrowUp"), Stop::Head(group));
    }
}

#[test]
fn arrows_keep_the_column_through_short_rows_and_other_sizes() {
    let mut p = Page::new();
    // The last full row before a short one.
    let (pack, kind) = (0, 0);
    let items = p.items(pack, kind);
    let columns = {
        let y = |i: usize| p.app.lines.place(Stop::Tile(items[i])).unwrap().y;
        (1..items.len()).find(|&i| y(i) > y(0)).unwrap()
    };
    let short = (0..8).find(|&k| {
        let n = p.items(0, k).len();
        let all = p.items(0, k);
        n > 50 && {
            let y = |i: usize| p.app.lines.place(Stop::Tile(all[i])).unwrap().y;
            y(n - 2) > y(n - 3) || y(n - 1) > y(n - 2) || y(n - 1) > y(n - 4)
        }
    });
    assert!(columns > 2);
    let kind = short.expect("a group with a short last row");
    let items = p.items(0, kind);
    let last = p.app.lines.place(Stop::Tile(*items.last().unwrap())).unwrap();
    // The one over the short row's empty end.
    let above = items.iter().rev().map(|&i| p.app.lines.place(Stop::Tile(i)).unwrap());
    let above = above
        .into_iter()
        .find(|a| a.y < last.y && a.x > last.x + last.w)
        .unwrap();
    p.go(above.stop);
    assert_eq!(p.press("ArrowDown"), last.stop);
    let under = p.press("ArrowDown");
    assert!(matches!(under, Stop::Head(_)));
    let mut next = p.press("ArrowDown");
    while matches!(next, Stop::Head(_)) {
        next = p.press("ArrowDown");
    }
    let place = p.app.lines.place(next).unwrap();
    let middle = above.x + above.w / 2.;
    assert!(
        place.x - 10. <= middle && middle <= place.x + place.w + 10.,
        "{place:?} isn't under {above:?}"
    );
    while p.press("ArrowUp") != last.stop {}
    assert_eq!(p.press("ArrowUp"), above.stop);
    // Right from the last of a group goes to the first of the next, past the headings, and Left comes back.
    p.go(last.stop);
    let Stop::Tile(after) = p.press("ArrowRight") else {
        panic!()
    };
    assert_ne!(p.app.assets[after].kind, kind);
    assert_eq!(p.press("ArrowLeft"), last.stop);
}

#[test]
fn home_end_and_pages() {
    let mut p = Page::new();
    let items = p.items(3, 1);
    p.go(Stop::Tile(items[45]));
    let y = |p: &Page, s| p.app.lines.place(s).unwrap().y;
    let row = y(&p, Stop::Tile(items[45]));
    let (home, end) = (p.press("Home"), p.press("End"));
    assert_eq!((y(&p, home), y(&p, end)), (row, row));
    assert_ne!(home, end);
    // To the far end and back a page at a time, always moving, by about a screen.
    p.key("End", Modifiers::CTRL);
    let last = p.app.active.peek();
    assert_eq!(last, Stop::Tile(*p.app.lines.order().last().unwrap()));
    let view = p.doc.element_rect(p.app.scroll).unwrap().h;
    let mut at = y(&p, last);
    for _ in 0..25 {
        let stop = p.press("PageUp");
        let now = y(&p, stop);
        assert!(now < at && at - now < view + 170., "{at} to {now}");
        at = now;
    }
    for _ in 0..40 {
        let stop = p.press("PageDown");
        let now = y(&p, stop);
        assert!(
            (now > at && now - at < view + 170.) || p.app.lines.height() - now < 220.,
            "{at} to {now}"
        );
        at = now;
    }
    assert!(p.app.lines.height() - at < 220.);
    p.key("Home", Modifiers::CTRL);
    assert_eq!(p.app.active.peek(), Stop::Head(Group::Pack(0)));
    assert_eq!(p.top(), 0.);
}

#[test]
fn headings_open_and_close_from_the_keyboard() {
    let mut p = Page::new();
    let (pack, both) = (Group::Pack(4), Group::Both(4, 1));
    p.go(Stop::Head(both));
    let open = |p: &Page, g| p.app.open.with(|t| t.is_open(&g));
    assert_eq!(p.press("ArrowLeft"), Stop::Head(both));
    assert!(!open(&p, both));
    assert_eq!(p.press("ArrowLeft"), Stop::Head(pack));
    assert_eq!(p.press("ArrowRight"), Stop::Head(Group::Both(4, 0)));
    p.go(Stop::Head(both));
    p.press("ArrowRight");
    assert!(open(&p, both));
    let first = Stop::Tile(p.items(4, 1)[0]);
    assert_eq!(p.press("ArrowRight"), first);
    p.go(Stop::Head(both));
    p.press("Enter");
    assert!(!open(&p, both));
    p.press(" ");
    assert!(open(&p, both));
}

#[test]
fn selecting_one_several_and_across_groups() {
    let mut p = Page::new();
    let (a, b) = (p.items(0, 0), p.items(0, 1));
    p.go(Stop::Tile(a[2]));
    let node = p.node(Stop::Tile(a[2])).unwrap();
    p.click(node, Modifiers::NONE);
    assert_eq!(p.chosen(), [a[2]]);
    let node = p.node(Stop::Tile(a[4])).unwrap();
    p.click(node, Modifiers::CTRL);
    assert_eq!(p.chosen(), {
        let mut v = vec![a[2], a[4]];
        v.sort();
        v
    });
    // A range whose other end was scrolled away, into the next group.
    p.go(Stop::Tile(b[7]));
    let node = p.node(Stop::Tile(b[7])).unwrap();
    p.click(node, Modifiers::SHIFT);
    assert_eq!(p.chosen().len(), a.len() - 4 + 8);
    p.snapshot("range.png");
    // What's selected and not in view is still selected there.
    p.scroll(0.);
    let gone = p.node(Stop::Tile(a[5])).unwrap();
    assert_eq!(p.doc.attr(gone, "aria-selected"), Some("true"));
    // Shift and the arrows, over the edge of a group.
    let c = p.items(0, 1);
    p.go(Stop::Tile(*a.last().unwrap()));
    p.key(" ", Modifiers::NONE);
    p.key("ArrowRight", Modifiers::SHIFT);
    p.key("ArrowRight", Modifiers::SHIFT);
    assert_eq!(p.chosen().len(), 3);
    assert!(p.chosen().contains(&c[1]));
    p.key("ArrowLeft", Modifiers::SHIFT);
    assert_eq!(p.chosen().len(), 2);
    // Ctrl moves without selecting, and everything can be.
    p.key("ArrowDown", Modifiers::CTRL);
    assert_eq!(p.chosen().len(), 2);
    p.key("ArrowRight", Modifiers::CTRL);
    assert_eq!(p.chosen().len(), 2);
    p.key("a", Modifiers::CTRL);
    assert_eq!(p.chosen().len(), p.app.assets.len());
}

#[test]
fn filtering_sorting_and_regrouping_while_scrolled() {
    let mut p = Page::new();
    let items = p.items(7, 2);
    let tile = Stop::Tile(items[120]);
    p.go(tile);
    p.key(" ", Modifiers::NONE);
    let was = p.y(tile);
    for by in [By::Kind, By::KindAlone, By::Pack] {
        p.app.by.set(by);
        p.step();
        near(p.y(tile), was);
        p.settle();
        p.snapshot(&format!("{by:?}.png"));
    }
    p.app.sort.set(Sort::Largest);
    p.step();
    near(p.y(tile), was);
    // One that the filter leaves, then one that it takes away.
    let name = p.app.assets[items[120]].name.clone();
    p.app.query.set(name[..name.len() - 1].to_string());
    p.step();
    p.settle();
    assert!(p.node(tile).is_some());
    assert!(p.app.lines.order().len() < 200);
    p.snapshot("filter.png");
    p.app.query.set("harbor cobble".into());
    p.step();
    p.settle();
    assert!(p.node(tile).is_none());
    assert_eq!(p.chosen(), [items[120]]);
    assert!(p.doc.focused(ME).is_some(), "the focus is on what's nearest");
    p.app.query.set("nothing is called this".into());
    p.step();
    p.app.update(&mut p.doc);
    assert!(p.stops().is_empty());
    p.app.query.set(String::new());
    p.step();
    p.settle();
}

#[test]
fn the_focus_outlives_its_tile_leaving_the_view() {
    let mut p = Page::new();
    let tile = Stop::Tile(p.items(1, 0)[11]);
    p.go(tile);
    let node = p.node(tile).unwrap();
    p.scroll(p.app.lines.height() / 2.);
    assert_eq!(p.doc.focused(ME), Some(node));
    // It goes on from where it was, and the view goes back to it.
    let next = p.press("ArrowRight");
    assert_eq!(next, Stop::Tile(p.items(1, 0)[12]));
    assert!(p.y(next) >= 36.);
    // Its group closes: the heading has the focus.
    p.toggle(Group::Both(1, 0));
    assert_eq!(p.doc.focused(ME), p.node(Stop::Head(Group::Both(1, 0))));
    // Somebody typing in the search field isn't interrupted.
    let field = p.doc.element_by_id("search").unwrap();
    p.doc.focus(ME, Some(field), FocusFrom::Keyboard).unwrap();
    p.doc.input(ME, Input::Text("lantern"));
    p.step();
    p.settle();
    assert_eq!(p.doc.focused(ME), Some(field));
}

#[test]
fn the_heading_sticks_until_the_next_pushes_it() {
    let mut p = Page::new();
    let bar = p
        .doc
        .tree()
        .descendants(p.app.scroll)
        .find(|&n| p.doc.attr(n, "class").is_some_and(|c| c.starts_with("stuck")))
        .unwrap();
    assert!(p.doc.drawn_rect(bar).is_none());
    let next = p.app.lines.place(Stop::Head(Group::Both(0, 1))).unwrap().y;
    let view = p.doc.element_rect(p.app.scroll).unwrap();
    p.scroll(next - 200.);
    near(p.doc.drawn_rect(bar).unwrap().y, view.y);
    assert!(p.doc.text_content(bar).contains("Harbor  /  Models"));
    p.snapshot("stuck.png");
    p.scroll(next - 20.);
    near(p.doc.drawn_rect(bar).unwrap().y, view.y - 16.);
    // Pressing it goes to the group's heading.
    p.scroll(next - 200.);
    p.click(bar, Modifiers::NONE);
    p.settle();
    assert_eq!(p.app.active.peek(), Stop::Head(Group::Both(0, 0)));
    assert!(p.y(Stop::Head(Group::Both(0, 0))) >= 0.);
}

#[test]
fn a_screen_reader_hears_where_each_tile_is() {
    let mut p = Page::new();
    let items = p.items(2, 3);
    p.go(Stop::Tile(items[30]));
    p.key(" ", Modifiers::NONE);
    let tree = p.doc.access_tree(ME);
    let node = tree.get(p.node(Stop::Tile(items[30])).unwrap()).unwrap();
    assert_eq!(node.role, Role::TreeItem);
    let name = &p.app.assets[items[30]].name;
    let (pack, short) = name.split_once(' ').unwrap();
    assert!(
        node.name.starts_with(short) && node.name.contains(pack),
        "{}",
        node.name
    );
    assert_eq!(node.level, Some(3));
    assert_eq!(node.position, Some((31, items.len() as u32)));
    assert_eq!(node.selected, Some(true));
    assert_eq!(tree.focus(), Some(node.node));
    p.go(Stop::Head(Group::Both(2, 3)));
    let tree = p.doc.access_tree(ME);
    let head = tree.get(p.node(Stop::Head(Group::Both(2, 3))).unwrap()).unwrap();
    assert_eq!(
        (head.level, head.position, head.expanded),
        (Some(2), Some((4, 8)), Some(true))
    );
}

/// A few numbers that look random and are the same in every run.
struct Dice(u64);

impl Dice {
    fn roll(&mut self, sides: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) as usize % sides
    }

    fn pick<T: Copy>(&mut self, all: &[T]) -> T {
        all[self.roll(all.len())]
    }
}

/// Everything above, several at once and in any order.
fn mixed(seed: u64) {
    const KEYS: [&str; 10] = [
        "ArrowUp",
        "ArrowDown",
        "ArrowLeft",
        "ArrowRight",
        "PageUp",
        "PageDown",
        "Home",
        "End",
        " ",
        "Enter",
    ];
    let (mut p, mut dice) = (Page::new(), Dice(seed));
    p.go(Stop::Tile(p.items(3, 0)[5]));
    for turn in 0..90 {
        let mut did = Vec::new();
        for _ in 0..1 + dice.roll(3) {
            let what = dice.roll(9);
            did.push(what);
            match what {
                0..=2 => {
                    let (key, mods) = (
                        dice.pick(&KEYS),
                        dice.pick(&[Modifiers::NONE, Modifiers::CTRL, Modifiers::SHIFT]),
                    );
                    for event in [KeyEvent::down(key, key), KeyEvent::up(key, key)] {
                        p.doc.input(ME, Input::Key(event.with_mods(mods)));
                    }
                }
                3 => {
                    let to = p.app.lines.height() * dice.roll(101) as f32 / 100.;
                    p.doc.scroll_to(p.app.scroll, (0., to)).unwrap();
                }
                4 => {
                    p.size = (
                        dice.pick(&[300., 480., 733., 980., 1500.]),
                        dice.pick(&[400., 720., 1100.]),
                    )
                }
                5 => {
                    let (pack, kind) = (dice.roll(12), dice.roll(8));
                    let group = dice.pick(&[Group::Pack(pack), Group::Kind(kind), Group::Both(pack, kind)]);
                    p.app.open.update(|t| t.toggle(group));
                }
                6 => p.app.by.set(dice.pick(&[By::Pack, By::Kind, By::KindAlone])),
                7 => p.app.sort.set(dice.pick(&[Sort::Name, Sort::Largest])),
                _ => p
                    .app
                    .query
                    .set(dice.pick(&["", "", "harbor", "01", "no such thing"]).to_string()),
            }
        }
        p.step();
        p.step();
        p.step();
        if !p.app.lines.has(p.app.active.peek()) {
            assert!(p.stops().is_empty(), "seed {seed}, turn {turn}: {did:?}");
            continue;
        }
        p.check();
        let end = (p.app.lines.height() + 10. - p.doc.element_rect(p.app.scroll).unwrap().h).max(0.);
        assert!(
            p.top() <= end + 1.,
            "seed {seed}, turn {turn}: {did:?} scrolled to {} of {end}",
            p.top()
        );
    }
}

#[test]
fn many_changes_at_once() {
    mixed(1);
}

#[test]
fn many_more_changes_at_once() {
    mixed(2);
}
