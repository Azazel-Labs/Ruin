//! The list, which knows the page and nothing of the phone: what's on it, what's in the basket, and how both are kept.

use ruin::bind::{Bindings, Model, Record, Value, Var};
use ruin::{Damage, Document, Viewport};

/// The page.
fn page() -> Document {
    Document::from_html("market.html", include_str!("../market.html"))
}

/// Pictures for what people often buy, by a word in its name: the phone's own emoji.
const PICTURES: &[(&str, &str)] = &[
    ("apple", "🍎"),
    ("avocado", "🥑"),
    ("banana", "🍌"),
    ("bread", "🍞"),
    ("butter", "🧈"),
    ("carrot", "🥕"),
    ("cheese", "🧀"),
    ("chicken", "🍗"),
    ("chocolate", "🍫"),
    ("coffee", "☕"),
    ("corn", "🌽"),
    ("egg", "🥚"),
    ("fish", "🐟"),
    ("flower", "💐"),
    ("garlic", "🧄"),
    ("grape", "🍇"),
    ("honey", "🍯"),
    ("kiwi", "🥝"),
    ("lemon", "🍋"),
    ("mango", "🥭"),
    ("milk", "🥛"),
    ("mushroom", "🍄"),
    ("noodle", "🍜"),
    ("onion", "🧅"),
    ("orange", "🍊"),
    ("peach", "🍑"),
    ("pepper", "🌶️"),
    ("potato", "🥔"),
    ("rice", "🍚"),
    ("salt", "🧂"),
    ("soap", "🧼"),
    ("strawberr", "🍓"),
    ("tea", "🍵"),
    ("tomato", "🍅"),
    ("watermelon", "🍉"),
];

/// What isn't among them.
const OTHER: &str = "🛒";

fn picture(name: &str) -> &'static str {
    let name = name.to_lowercase();
    let known = PICTURES
        .iter()
        .find(|(word, _)| name.split(|c: char| !c.is_alphanumeric()).any(|w| w.starts_with(word)));
    known.map_or(OTHER, |(_, picture)| picture)
}

/// What's on the list the first time.
const FIRST: &[(&str, bool)] = &[
    ("Tomatoes", false),
    ("Bread", false),
    ("Eggs, a dozen", false),
    ("Lemons", false),
    ("Rice", false),
    ("Green tea", false),
    ("Mushrooms", false),
    ("Milk", true),
    ("Honey", true),
];

#[derive(Clone, Debug, PartialEq)]
struct Item {
    id: u32,
    name: String,
    got: bool,
}

impl Record for Item {
    fn field(&self, name: &str) -> Option<Value> {
        match name {
            "id" => Some(f64::from(self.id).into()),
            "name" => Some(self.name.as_str().into()),
            "picture" => Some(picture(&self.name).into()),
            _ => None,
        }
    }
}

/// What the page shows.
#[derive(Clone)]
struct Shown {
    items: Var<Vec<Item>>,
    /// The same items, by whether they're in the basket.
    todo: Var<Vec<Item>>,
    basket: Var<Vec<Item>>,
    left: Var<String>,
    typed: Var<String>,
}

impl Shown {
    fn change(&self, how: impl FnOnce(&mut Vec<Item>)) {
        self.items.update(how);
        let (basket, todo): (Vec<Item>, Vec<Item>) = self.items.peek().into_iter().partition(|item| item.got);
        self.left.set(match todo.len() {
            0 => "All done".to_owned(),
            1 => "1 thing to buy".to_owned(),
            n => format!("{n} things to buy"),
        });
        self.todo.set(todo);
        self.basket.set(basket);
    }

    fn tick(&self, id: u32) {
        self.change(|items| {
            for item in items.iter_mut().filter(|item| item.id == id) {
                item.got = !item.got;
            }
        });
    }

    /// Puts what's typed on top of the list.
    fn add(&self) {
        let typed = self.typed.peek();
        let name = typed.split_whitespace().collect::<Vec<_>>().join(" ");
        if name.is_empty() {
            return;
        }
        self.typed.set(String::new());
        self.change(|items| {
            let id = items.iter().map(|item| item.id).max().map_or(0, |id| id + 1);
            items.insert(0, Item { id, name, got: false });
        });
    }
}

/// The page and the list behind it.
pub struct Market {
    pub doc: Document,
    binds: Bindings,
    shown: Shown,
    kept: String,
}

impl Market {
    /// The list as `kept` left it, or a first one.
    pub fn new(kept: Option<&str>) -> Market {
        let mut doc = page();
        doc.set_event_log(true);
        let mut binds = Bindings::new();
        let shown = Shown {
            items: binds.var(kept.map_or_else(first, read)),
            todo: binds.var(Vec::new()),
            basket: binds.var(Vec::new()),
            left: binds.var(String::new()),
            typed: binds.var(String::new()),
        };
        shown.change(|_| {});
        let model = Model::new(&binds);
        model
            .list("todo", &shown.todo)
            .list("basket", &shown.basket)
            .value("left", &shown.left)
            .value("typed", &shown.typed);
        let list = shown.clone();
        model.handler("tick", move |id: u32| list.tick(id));
        let list = shown.clone();
        model.handler("add", move || list.add());
        let list = shown.clone();
        model.handler("clear", move || list.change(|items| items.retain(|item| !item.got)));
        let root = doc.tree().root();
        for problem in model.bind(&mut binds, &mut doc, root).errors {
            eprintln!("{problem}");
        }
        binds.flush(&mut doc);
        let kept = keep(&shown.items.peek());
        Market {
            doc,
            binds,
            shown,
            kept,
        }
    }

    /// Takes in what was pressed and typed, and lays the page out. Returns what changed on it.
    pub fn update(&mut self, viewport: Viewport) -> Damage {
        self.binds.take_events(&self.doc, self.doc.events());
        self.binds.flush(&mut self.doc);
        self.doc.update(viewport)
    }

    /// The list as text, to open again with, if it changed since this was last asked.
    pub fn news(&mut self) -> Option<&str> {
        let now = keep(&self.shown.items.peek());
        if now == self.kept {
            return None;
        }
        self.kept = now;
        Some(&self.kept)
    }
}

fn first() -> Vec<Item> {
    let each = (0..).zip(FIRST).map(|(id, (name, got))| Item {
        id,
        name: (*name).to_owned(),
        got: *got,
    });
    each.collect()
}

/// A line for each item: whether it's in the basket, and its name.
fn keep(items: &[Item]) -> String {
    let line = |item: &Item| format!("{} {}\n", if item.got { 'x' } else { '-' }, item.name);
    items.iter().map(line).collect()
}

/// What [`keep`] wrote. A line it didn't write is left out.
fn read(text: &str) -> Vec<Item> {
    let lines = text.lines().filter_map(|line| {
        let (mark, name) = line.split_once(' ')?;
        (matches!(mark, "x" | "-") && !name.is_empty()).then_some((name, mark == "x"))
    });
    let each = (0..).zip(lines).map(|(id, (name, got))| Item {
        id,
        name: name.to_owned(),
        got,
    });
    each.collect()
}

#[cfg(test)]
mod tests {
    use ruin::NodeId;
    use ruin::document::{Button, Input, KeyEvent, Pointer, User};

    use super::*;

    const PHONE: Viewport = Viewport {
        width: 360.0,
        height: 720.0,
        auto_height: false,
    };

    /// The last button in the element `id`, or it itself when it has none.
    fn control(doc: &Document, id: &str) -> NodeId {
        let node = doc.element_by_id(id).unwrap_or_else(|| panic!("no {id}"));
        let tree = doc.tree();
        let is_button = |n: &NodeId| {
            tree.node(*n)
                .element()
                .is_some_and(|e| doc.atoms().name(e.tag) == "button")
        };
        let buttons = tree.descendants(node).filter(is_button);
        buttons.last().unwrap_or(node)
    }

    fn tap(market: &mut Market, id: &str) {
        let node = control(&market.doc, id);
        let at = market.doc.element_rect(node).expect("it's shown");
        let pointer = Pointer::touch(1, at.x + at.w / 2.0, at.y + at.h / 2.0);
        let button = Button::Primary;
        market.doc.input(User::FIRST, Input::PointerDown { pointer, button });
        market.doc.input(User::FIRST, Input::PointerUp { pointer, button });
        market.update(PHONE);
    }

    fn open(kept: Option<&str>) -> Market {
        let mut market = Market::new(kept);
        market.update(PHONE);
        market
    }

    fn names(market: &Market, got: bool) -> Vec<String> {
        let items = market.shown.items.peek().into_iter();
        items.filter(|i| i.got == got).map(|i| i.name).collect()
    }

    #[test]
    fn the_page_has_nothing_wrong_with_it() {
        let market = open(None);
        assert!(market.doc.diagnostics().is_empty(), "{:?}", market.doc.diagnostics());
    }

    #[test]
    fn a_tap_puts_things_in_the_basket_and_takes_them_out() {
        let mut market = open(Some("- Bread\n- Milk\n"));
        tap(&mut market, "todo");
        assert_eq!(
            (names(&market, false), names(&market, true)),
            (vec!["Bread".into()], vec!["Milk".into()])
        );
        assert_eq!(market.news(), Some("- Bread\nx Milk\n"));
        assert_eq!(market.news(), None);
        tap(&mut market, "basket");
        assert_eq!(names(&market, true), Vec::<String>::new());
    }

    #[test]
    fn what_is_typed_goes_on_top() {
        let mut market = open(Some("- Bread\n"));
        tap(&mut market, "new");
        assert!(
            market.doc.text_input(User::FIRST).is_some(),
            "the phone shows its keyboard for this"
        );
        market.doc.input(User::FIRST, Input::Text("  Two   lemons "));
        market.update(PHONE);
        market
            .doc
            .input(User::FIRST, Input::Key(KeyEvent::down("Enter", "Enter")));
        market.update(PHONE);
        assert_eq!(names(&market, false), ["Two lemons", "Bread"]);
        assert_eq!(market.shown.typed.peek(), "");
        // An empty field adds nothing.
        market
            .doc
            .input(User::FIRST, Input::Key(KeyEvent::down("Enter", "Enter")));
        market.update(PHONE);
        assert_eq!(names(&market, false).len(), 2);
    }

    #[test]
    fn clearing_takes_only_the_basket() {
        let mut market = open(Some("- Bread\nx Milk\nx Honey\n"));
        tap(&mut market, "clear");
        assert_eq!(names(&market, false), ["Bread"]);
        assert_eq!(names(&market, true), Vec::<String>::new());
    }

    #[test]
    fn a_kept_list_opens_again() {
        let items = first();
        assert_eq!(read(&keep(&items)), items);
        assert_eq!(read("nonsense\n\nx \n- Tea\n").len(), 1);
    }

    #[test]
    fn pictures_go_by_whole_words() {
        assert_eq!(picture("Green tea"), "🍵");
        assert_eq!(picture("Steak"), OTHER);
        assert_eq!(picture("STRAWBERRIES"), "🍓");
    }
}
