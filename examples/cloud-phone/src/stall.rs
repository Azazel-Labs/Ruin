//! What the keys do, and what the page says of it.

use ruin::{Document, EventKind, FocusFrom, Key, Modifiers, NodeId, User, Viewport};

const PAGE: &str = include_str!("../page.html");
/// What's for sale, and for how much, in the keys' order. The page has the prices too.
const GOODS: [(&str, u32); 9] = [
    ("Tomatoes", 20),
    ("Onions", 15),
    ("Mango", 30),
    ("Bananas", 10),
    ("Egg", 8),
    ("Fish", 90),
    ("Bread", 25),
    ("Milk", 35),
    ("Soap", 40),
];
/// The most of one thing on a bill, and the most digits of the money given.
const MOST: u32 = 99;
const DIGITS: usize = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Shop,
    Bill,
    Pay,
}

/// The stall: its page, and what the page shows.
pub struct Stall {
    pub doc: Document,
    screen: Screen,
    counts: [u32; 9],
    /// The money that was given, as it's typed.
    given: String,
    sales: u32,
    taken: u32,
}

fn find(doc: &Document, id: &str) -> NodeId {
    doc.element_by_id(id).expect("it's in the page")
}

fn say(doc: &mut Document, id: &str, text: &str) {
    let node = find(doc, id);
    doc.set_text(node, text);
}

/// Where the shop says how many of a thing are on the bill.
fn badge(doc: &Document, number: usize) -> NodeId {
    let good = find(doc, &format!("good-{number}"));
    doc.tree().children(good).last().expect("the count is last")
}

/// Which of the goods an element's `id` is for: `good-1` and `line-1` are the first's.
fn good_of(id: &str) -> Option<usize> {
    let (_, number) = id.split_once('-')?;
    number
        .parse::<usize>()
        .ok()?
        .checked_sub(1)
        .filter(|&n| n < GOODS.len())
}

impl Default for Stall {
    fn default() -> Stall {
        Stall::new()
    }
}

impl Stall {
    pub fn new() -> Stall {
        let mut doc = Document::from_html("page.html", PAGE);
        doc.set_event_log(true);
        for good in 1..=GOODS.len() {
            // Nothing yet, but text that can be written over.
            let badge = badge(&doc, good);
            doc.create_text(badge, None, "").expect("the count takes text");
        }
        Stall {
            doc,
            screen: Screen::Shop,
            counts: [0; 9],
            given: String::new(),
            sales: 0,
            taken: 0,
        }
    }

    pub fn screen(&self) -> Screen {
        self.screen
    }

    pub fn total(&self) -> u32 {
        self.counts.iter().zip(GOODS).map(|(n, (_, price))| n * price).sum()
    }

    /// Lays the page out, and takes in what was clicked since: with a mouse, or a phone's own idea of a click.
    pub fn update(&mut self, width: f32, height: f32) {
        let clicked: Vec<NodeId> = self
            .doc
            .events()
            .iter()
            .filter(|e| e.kind == EventKind::Activated)
            .map(|e| e.node)
            .collect();
        for node in clicked {
            let good = self.doc.attr(node, "id").and_then(good_of);
            if let Some(good) = good {
                self.add(good);
            }
        }
        let viewport = Viewport {
            width,
            height,
            auto_height: false,
        };
        self.doc.update(viewport);
        if self.doc.focused(User::FIRST).is_none() {
            self.focus_first();
            self.doc.update(viewport);
        }
    }

    /// Takes a key by the name a browser has for it, and says whether it was one of the stall's.
    pub fn key(&mut self, key: &str) -> bool {
        match (self.screen, key) {
            (_, "ArrowUp") => self.go(Key::Up),
            (_, "ArrowDown") => self.go(Key::Down),
            (_, "ArrowLeft") => self.go(Key::Left),
            (_, "ArrowRight") => self.go(Key::Right),
            (Screen::Pay, "Enter") => self.sold(),
            (Screen::Pay, "*") => {
                self.given.pop();
                self.show_change();
            }
            (Screen::Pay, digit) if digit.len() == 1 && digit.as_bytes()[0].is_ascii_digit() => {
                if self.given.len() < DIGITS && (self.given.len(), digit) != (0, "0") {
                    self.given.push_str(digit);
                }
                self.show_change();
            }
            (_, "Enter") => {
                if let Some(good) = self.at() {
                    self.add(good);
                }
            }
            (_, "*") => {
                if let Some(good) = self.at() {
                    self.less(good);
                }
            }
            (_, "0") => {
                if self.total() > 0 {
                    self.given.clear();
                    self.show(Screen::Pay);
                    self.show_change();
                } else {
                    say(&mut self.doc, "said", "Nothing to pay");
                }
            }
            // Escape is the phone's left key under the screen, which opens an app's menu.
            (Screen::Shop, "#" | "Escape") => self.show(Screen::Bill),
            (_, "#" | "Escape") => self.show(Screen::Shop),
            (Screen::Shop, digit) => {
                let Some(good) = digit.parse::<usize>().ok().filter(|n| (1..=9).contains(n)) else {
                    return false;
                };
                let node = find(&self.doc, &format!("good-{good}"));
                self.doc.focus(User::FIRST, Some(node), FocusFrom::Keyboard);
                self.add(good - 1);
            }
            _ => return false,
        }
        true
    }

    /// The phone's right key under the screen. In the shop it isn't taken: the phone closes the app.
    pub fn back(&mut self) -> bool {
        let here = self.screen;
        if here != Screen::Shop {
            self.show(Screen::Shop);
        }
        here != Screen::Shop
    }

    /// Which of the goods has the focus, in the shop or on the bill.
    fn at(&self) -> Option<usize> {
        good_of(self.doc.attr(self.doc.focused(User::FIRST)?, "id")?)
    }

    fn go(&mut self, key: Key) {
        self.doc.key_down(User::FIRST, key, Modifiers::NONE);
        self.doc.key_up(User::FIRST, key);
        self.say_where();
    }

    /// Says what has the focus, as the shop's goods have no names on them.
    fn say_where(&mut self) {
        if let Some(good) = self.at() {
            self.say_good(good);
        }
    }

    fn say_good(&mut self, good: usize) {
        let text = match self.counts[good] {
            0 => GOODS[good].0.to_owned(),
            n => format!("{} \u{d7} {n}", GOODS[good].0),
        };
        say(&mut self.doc, "said", &text);
    }

    fn focus_first(&mut self) {
        let first = match self.screen {
            Screen::Shop => Some(find(&self.doc, "good-1")),
            Screen::Bill => self.doc.tree().children(find(&self.doc, "lines")).next(),
            Screen::Pay => None,
        };
        self.doc.focus(User::FIRST, first, FocusFrom::Keyboard);
    }

    fn show(&mut self, screen: Screen) {
        let body = self.doc.tree().node(find(&self.doc, "shop")).parent();
        let body = body.expect("the shop is in the body");
        for (one, class) in [(Screen::Shop, "shop"), (Screen::Bill, "bill"), (Screen::Pay, "pay")] {
            self.doc.set_class(body, class, one == screen);
        }
        self.screen = screen;
        match screen {
            Screen::Bill => {
                self.write_lines();
                let empty = self.total() == 0;
                say(&mut self.doc, "said", if empty { "Nothing yet" } else { "Bill" });
            }
            Screen::Pay => say(&mut self.doc, "said", "Pay"),
            Screen::Shop => {}
        }
        self.focus_first();
        if screen == Screen::Shop {
            self.say_where();
        }
    }

    fn add(&mut self, good: usize) {
        self.count(good, (self.counts[good] + 1).min(MOST));
    }

    fn less(&mut self, good: usize) {
        self.count(good, self.counts[good].saturating_sub(1));
    }

    fn count(&mut self, good: usize, count: u32) {
        self.counts[good] = count;
        let badge = badge(&self.doc, good + 1);
        let text = if count > 0 { count.to_string() } else { String::new() };
        self.doc.set_text(badge, &text);
        let total = self.total().to_string();
        say(&mut self.doc, "total", &total);
        if self.screen == Screen::Bill {
            self.write_line(good);
        }
        self.say_good(good);
    }

    /// The bill's lines from nothing: one for each of the goods that's on it.
    fn write_lines(&mut self) {
        let lines = find(&self.doc, "lines");
        let html: String = (0..GOODS.len())
            .filter(|&good| self.counts[good] > 0)
            .map(|good| {
                let (name, _) = GOODS[good];
                let (sum, all) = self.line(good);
                let id = good + 1;
                format!(r#"<button class="line" id="line-{id}"><span>{name}</span><em>{sum}</em><b>{all}</b></button>"#)
            })
            .collect();
        let old: Vec<NodeId> = self.doc.tree().children(lines).collect();
        for line in old {
            self.doc.remove(line).expect("it's in the list");
        }
        self.doc.insert_html(lines, None, &html).expect("the list takes lines");
    }

    /// The one line that changed. Its focus goes to a neighbor when it's gone.
    fn write_line(&mut self, good: usize) {
        let line = find(&self.doc, &format!("line-{}", good + 1));
        if self.counts[good] == 0 {
            let all: Vec<NodeId> = self.doc.tree().children(find(&self.doc, "lines")).collect();
            let at = all.iter().position(|&n| n == line).expect("it's in the list");
            let next = all.get(at + 1).or_else(|| at.checked_sub(1).and_then(|n| all.get(n)));
            self.doc.focus(User::FIRST, next.copied(), FocusFrom::Keyboard);
            self.doc.remove(line).expect("it's in the list");
            return;
        }
        let (sum, all) = self.line(good);
        let parts: Vec<NodeId> = self.doc.tree().children(line).collect();
        self.doc.set_text(parts[1], &sum);
        self.doc.set_text(parts[2], &all);
    }

    fn line(&self, good: usize) -> (String, String) {
        let (count, price) = (self.counts[good], GOODS[good].1);
        (format!("{count} \u{d7} {price}"), (count * price).to_string())
    }

    fn given(&self) -> u32 {
        self.given.parse().unwrap_or(0)
    }

    fn show_change(&mut self) {
        let (owed, given) = (self.total(), self.given());
        // Nothing typed is the right money.
        let short = given > 0 && given < owed;
        let change = if given == 0 { 0 } else { given.abs_diff(owed) };
        say(&mut self.doc, "owed", &owed.to_string());
        say(&mut self.doc, "given", if given == 0 { "0" } else { &self.given });
        say(&mut self.doc, "left", if short { "Still short" } else { "Change" });
        say(&mut self.doc, "change", &change.to_string());
        let pay = find(&self.doc, "pay");
        self.doc.set_class(pay, "short", short);
    }

    fn sold(&mut self) {
        let owed = self.total();
        if self.given() > 0 && self.given() < owed {
            return;
        }
        self.sales += 1;
        self.taken += owed;
        for good in 0..GOODS.len() {
            if self.counts[good] > 0 {
                self.count(good, 0);
            }
        }
        let sales = if self.sales == 1 { "sale" } else { "sales" };
        let today = format!("{} {sales} today: {}", self.sales, self.taken);
        say(&mut self.doc, "today", &today);
        self.show(Screen::Shop);
        say(&mut self.doc, "said", &format!("Sold for {owed}"));
    }
}
