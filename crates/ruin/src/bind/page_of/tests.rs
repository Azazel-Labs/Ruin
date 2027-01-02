use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, HashMap};

use super::super::find_row;
use super::*;
use crate::document::{Button, FocusFrom, Input, KeyEvent, NodeId, Pointer, User, Viewport};

/// A type that no page can read.
struct Engine;

#[derive(Bind)]
struct Shop {
    gold: i32,
    max_health: f32,
    name: String,
    near: Option<Item>,
    items: Vec<Item>,
    mood: Mood,
    #[allow(dead_code)]
    engine: Engine,
}

#[derive(Bind, Clone, Debug, PartialEq)]
struct Item {
    name: String,
    price: i32,
}

#[derive(Bind, Clone, Copy, Debug, PartialEq)]
enum Mood {
    Calm,
    Angry,
}

thread_local! {
    static COUNTED: Cell<usize> = const { Cell::new(0) };
    static ASKED: Cell<usize> = const { Cell::new(0) };
    static LOGGED: RefCell<String> = const { RefCell::new(String::new()) };
}

#[calls]
impl Shop {
    const START: i32 = 25;

    fn buy(&mut self, i: usize) -> Result<(), String> {
        if self.items[i].price > self.gold {
            return Err(format!("{} costs too much", self.items[i].name));
        }
        self.gold -= self.items.remove(i).price;
        Ok(())
    }

    fn rename(&mut self, to: &str) {
        to.clone_into(&mut self.name);
    }

    fn wake(&self) {}

    fn buy_if(&mut self, can: bool) {
        self.name = if can { "bought" } else { "too dear" }.into();
    }

    fn total(&self) -> i32 {
        COUNTED.set(COUNTED.get() + 1);
        self.items.iter().map(|i| i.price).sum()
    }

    fn first(&self) -> Option<&str> {
        self.items.first().map(|i| i.name.as_str())
    }

    fn money(gold: i32) -> String {
        format!("{gold} g")
    }

    fn can_buy(&self, price: i32) -> bool {
        ASKED.set(ASKED.get() + 1);
        price <= self.gold
    }

    /// One that a page may show the answer of, or call for what it does.
    fn log(&self, text: &str) -> String {
        LOGGED.with_borrow_mut(|l| *l += &format!("{} says {text};", self.name));
        text.to_uppercase()
    }

    fn engine_of(&self) -> &Engine {
        &self.engine
    }

    fn new() -> Shop {
        Shop {
            gold: Self::START,
            max_health: 0.1,
            name: "Ada".into(),
            near: None,
            items: vec![item("Lamp", 12), item("Rope", 3), item("Map", 40)],
            mood: Mood::Calm,
            engine: Engine,
        }
    }
}

fn item(name: &str, price: i32) -> Item {
    Item {
        name: name.into(),
        price,
    }
}

const VIEW: Viewport = Viewport {
    width: 400.0,
    height: 400.0,
    auto_height: false,
};

/// The text in an element, a space for each run of them, also of one that ends where an element starts.
fn shown(doc: &Document, node: NodeId) -> String {
    fn all(doc: &Document, node: NodeId, text: &mut String) {
        let tree = doc.tree();
        *text += tree.get(node).and_then(|n| n.text()).unwrap_or("");
        for child in tree.children(node) {
            all(doc, child, text);
        }
    }
    let mut text = String::new();
    all(doc, node, &mut text);
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn press(doc: &mut Document, node: NodeId) {
    let r = doc.element_rect(node).unwrap();
    let (pointer, button) = (Pointer::mouse(r.x + r.w / 2.0, r.y + r.h / 2.0), Button::Primary);
    doc.input(User::FIRST, Input::PointerMove(pointer));
    doc.input(User::FIRST, Input::PointerDown { pointer, button });
    doc.input(User::FIRST, Input::PointerUp { pointer, button });
}

struct Page {
    doc: Document,
    game: Shop,
    bound: PageOf<Shop>,
}

impl Page {
    fn new(html: &str) -> Page {
        let mut doc = Document::from_html("shop.html", html);
        assert_eq!(doc.diagnostics().len(), 0, "{:?}", doc.diagnostics());
        doc.set_event_log(true);
        let game = Shop::new();
        let bound = PageOf::new(&mut doc, &game);
        let mut page = Page { doc, game, bound };
        page.frame();
        page
    }

    fn frame(&mut self) {
        self.bound.take_events(&self.doc, &mut self.game);
        self.bound.flush(&mut self.doc, &self.game);
        self.doc.update(VIEW);
    }

    fn text(&self, id: &str) -> String {
        shown(&self.doc, self.doc.element_by_id(id).unwrap())
    }

    fn press(&mut self, id: &str) {
        let node = self.doc.element_by_id(id).unwrap();
        press(&mut self.doc, node);
        self.frame();
    }
}

#[test]
fn a_struct_is_its_pages_values_and_handlers() {
    let mut page = Page::new(
        r#"<p id="gold">{{money(gold)}} of {{total}}, {{maxHealth}} {{max_health}} {{mood}}</p>
        <p id="near">{{near.name}}</p><p id="first">{{first}}</p>
        <div id="items">{{for item, i in items}}<div>{{i}} {{item.name}}
          <button id="{{item.name}}" on:activated="{{buy(i)}}">Buy</button></div>{{/for}}</div>
        <button id="second" on:activated="{{buy(1)}}">Second</button>"#,
    );
    assert_eq!(page.bound.take_problems(), Vec::<String>::new());
    assert_eq!(page.text("gold"), "25 g of 55, 0.1 0.1 Calm");
    assert_eq!(page.text("near"), "");
    assert_eq!(page.text("first"), "Lamp");

    page.game.near = Some(item("Bell", 1));
    page.game.mood = Mood::Angry;
    page.game.items[0].name = "Lantern".into();
    page.frame();
    assert_eq!(page.text("gold"), "25 g of 55, 0.1 0.1 Angry");
    assert_eq!(page.text("near"), "Bell");
    assert_eq!(page.text("first"), "Lantern");

    page.press("Rope");
    assert_eq!((page.game.gold, page.game.items.len()), (22, 2));
    assert_eq!(page.text("gold"), "22 g of 52, 0.1 0.1 Angry");
    page.press("second");
    assert_eq!(page.bound.take_problems(), ["`buy()`: Map costs too much"]);
}

/// What it shows follows a field that the page itself never names.
#[test]
fn a_function_of_the_struct_follows_its_fields() {
    let mut page = Page::new(
        r#"<p id="map">{{can_buy(20)}}</p><p id="shout">{{log('hi')}}</p>
        <div id="items">{{for item in items}}<i>{{item.name}} {{canBuy(item.price) ? 'yes' : 'no'}}
          <button id="{{item.name}}" on:activated="{{buy_if(can_buy(item.price))}}"
            disabled="{{!can_buy(item.price)}}"></button>;</i>{{/for}}</div>
        <button id="log" on:activated="{{log('ho')}}">Log</button>"#,
    );
    assert_eq!(page.bound.take_problems(), Vec::<String>::new());
    assert_eq!(page.text("items"), "Lamp yes ;Rope yes ;Map no ;");
    let disabled = |page: &Page, id: &str| {
        let node = page.doc.element_by_id(id).unwrap();
        page.doc.attr(node, "disabled").is_some()
    };
    assert_eq!((disabled(&page, "Lamp"), disabled(&page, "Map")), (false, true));

    page.game.gold = 5;
    page.frame();
    assert_eq!(
        (page.text("map"), page.text("items")),
        ("false".into(), "Lamp no ;Rope yes ;Map no ;".into())
    );
    assert!(disabled(&page, "Lamp"));
    page.game.gold = 50;
    page.frame();
    assert_eq!(
        (page.text("map"), page.text("items")),
        ("true".into(), "Lamp yes ;Rope yes ;Map yes ;".into())
    );

    // It's asked once for each place in the page that shows it.
    ASKED.set(0);
    page.frame();
    assert_eq!(ASKED.get(), 1 + 3 * 2);
    // In what a handler is given too, where it says what's so by then.
    page.game.gold = 5;
    page.press("Rope");
    assert_eq!(page.game.name, "bought");

    // The same method called by an event: what it returns goes nowhere.
    assert_eq!(page.text("shout"), "HI");
    LOGGED.with_borrow_mut(String::clear);
    page.press("log");
    assert_eq!(LOGGED.with_borrow(Clone::clone), "bought says ho;bought says hi;");
    assert_eq!(page.bound.take_problems(), Vec::<String>::new());
}

/// What's pressed is what was drawn, though the program has changed its list since.
#[test]
fn a_handler_gets_the_row_that_was_pressed() {
    let html = r#"{{for item, row in items}}<div><button id="{{item.name}}" on:activated="{{buy(row)}}">{{item.name}}
        {{item.price}}</button></div>{{/for}}"#;
    let names = |page: &Page| {
        page.game
            .items
            .iter()
            .map(|i| i.name.clone())
            .collect::<Vec<_>>()
            .join(" ")
    };

    // One before it is gone, or one has come.
    let mut page = Page::new(html);
    page.game.items.remove(0);
    page.press("Rope");
    assert_eq!((names(&page), page.game.gold), ("Map".into(), 22));
    let mut page = Page::new(html);
    page.game.items.insert(0, item("Bell", 1));
    page.press("Rope");
    assert_eq!(names(&page), "Bell Lamp Map");

    // It's gone itself: the last one, or one with another in its place now.
    let mut page = Page::new(html);
    page.game.items.truncate(1);
    page.press("Rope");
    assert_eq!(names(&page), "Lamp");
    let mut page = Page::new(html);
    page.game.items.remove(1);
    page.game.items.push(item("Bell", 1));
    page.press("Rope");
    assert_eq!(names(&page), "Lamp Map Bell");

    let mut page = Page::new(html);
    page.game.items[1] = item("Bell", 1);
    page.press("Rope");
    assert_eq!(names(&page), "Lamp Bell Map");

    // It's cheaper than it was drawn, and still that one.
    let mut page = Page::new(html);
    page.game.items[1].price = 2;
    page.press("Rope");
    assert_eq!((names(&page), page.game.gold), ("Lamp Map".into(), 23));
    assert_eq!(page.bound.take_problems(), Vec::<String>::new());
}

/// An item with a field that isn't a number is found, as is one that moved with it.
#[test]
fn an_item_that_holds_nan_is_itself() {
    let spot = |x: f64| Data::map([("x", Data::Num(x))]);
    let drawn = [spot(f64::NAN), spot(1.0)];
    for key in [&[][..], &["x"], &[""]] {
        assert_eq!(find_row(&drawn, &drawn, 0, key), Some(0));
        assert_eq!(find_row(&drawn, &[spot(1.0), spot(f64::NAN)], 0, key), Some(1));
        assert_eq!(find_row(&drawn, &[spot(1.0)], 0, key), None);
    }
}

/// With a `data-key`, an item is the one with its key, however like it another is and whatever else changed.
#[test]
fn a_press_goes_by_the_key_of_a_list_that_has_one() {
    let html = |key: &str| {
        format!(
            r#"{{{{for item, row in items{key}}}}}<div><button id="{{{{item.name}}}}" on:activated="{{{{buy(row)}}}}">{{{{item.price}}}}
            </button></div>{{{{/for}}}}"#
        )
    };
    let bought = |key: &str, items: Vec<Item>| {
        let mut page = Page::new(&html(key));
        page.game.items = items;
        let had = page.game.items.len();
        page.press("Rope");
        assert_eq!(page.bound.take_problems(), Vec::<String>::new());
        let left: Vec<_> = page.game.items.iter().map(|i| i.name.clone()).collect();
        (left.len() < had, left.join(" "))
    };
    let price = Page::new(&html("")).game.items[1].price;
    let poison = || vec![item("Lamp", 1), item("Poison", price), item("Map", 1)];
    let key = " key item.name";
    // Half of its fields are the Rope's, so without a key it's taken for the Rope.
    assert_eq!(bought("", poison()), (true, "Lamp Map".into()));
    assert_eq!(bought(key, poison()), (false, "Lamp Poison Map".into()));
    // The Rope moved, and costs something else.
    let moved = || vec![item("Rope", 2), item("Bell", 1)];
    assert_eq!(bought(key, moved()), (true, "Bell".into()));
    assert_eq!(bought("", moved()), (false, "Rope Bell".into()));
    // Two candidates with the same name make a late press ambiguous.
    let twins = || vec![item("Rope", 2), item("Rope", price)];
    let mut page = Page::new(&html(key));
    page.game.items = twins();
    page.press("Rope");
    assert_eq!(page.game.items.len(), 2);
    assert_eq!(
        page.bound.take_problems(),
        ["two records of `items` have the same key `Rope`"]
    );
    // In a list that's as it was drawn, each of them is the one in its row.
    let mut page = Page::new(
        r#"{{for item, row in items key item.name}}<button id="b{{row}}" on:activated="{{buy(row)}}">{{item.name}}</button>{{/for}}"#,
    );
    page.game.items = twins();
    page.frame();
    page.press("b1");
    let left: Vec<_> = page.game.items.iter().map(|i| i.price).collect();
    assert_eq!(left, [2]);
    // They changed places, so nothing says which it was, but one that changed where it is can only be itself.
    let data = |price: f64| Data::map([("name", "Rope".into()), ("price", price.into())]);
    let (drawn, name) = ([data(1.0), data(2.0)], ["name"]);
    for row in [0, 1] {
        assert_eq!(find_row(&drawn, &drawn, row, &name), Some(row));
        assert_eq!(find_row(&drawn, &[data(2.0), data(1.0)], row, &name), None);
        assert_eq!(find_row(&drawn, &[data(1.0), data(2.0), data(3.0)], row, &name), None);
        assert_eq!(find_row(&drawn, &drawn[1..], row, &name), None);
    }
    assert_eq!(find_row(&drawn, &[data(3.0), data(2.0)], 0, &name), Some(0));
    // A key of more than one field can still pick the right one.
    let both = " key item.name + item.price";
    assert_eq!(bought(both, twins()), (true, "Rope".into()));
    assert_eq!(bought(both, moved()), (false, "Rope Bell".into()));
}

/// Lists and maps of all kinds, and methods that take what's in them.
#[derive(Bind)]
struct Bag {
    items: Vec<Item>,
    numbers: Vec<i32>,
    words: Vec<String>,
    moods: Vec<Mood>,
    prices: BTreeMap<String, i32>,
    stock: HashMap<i32, Item>,
    rocks: Vec<Rock>,
    held: Option<Item>,
    got: String,
}

/// One that can't be cloned.
#[derive(Bind)]
struct Rock {
    weight: i32,
}

#[calls]
impl Bag {
    fn cheap(&self) -> Vec<&Item> {
        self.items.iter().filter(|i| i.price < 10).collect()
    }

    fn take(&mut self, item: Item) {
        self.got = format!("{item:?}");
    }

    fn look(&mut self, item: &Item) {
        self.got = format!("looked at {}", item.name);
    }

    fn number(&mut self, n: i32) {
        self.got = format!("number {n}");
    }

    fn word(&mut self, word: &str) {
        self.got = format!("word {word}");
    }

    fn mood(&mut self, mood: Mood) {
        self.got = format!("mood {mood:?}");
    }

    fn throw(&mut self, rock: &Rock) {
        self.got = format!("threw {}", rock.weight);
    }

    fn tag(&self, row: usize) -> String {
        self.items.get(row).map_or(String::new(), |i| i.name.to_lowercase())
    }

    /// What no page can give, which is no reason not to compile.
    fn load(&mut self, from: &std::path::Path) {
        self.got = from.display().to_string();
    }
}

impl Bag {
    fn page(html: &str) -> (Document, Bag, PageOf<Bag>) {
        let bag = Bag {
            items: vec![item("Lamp", 12), item("Rope", 3)],
            numbers: vec![70, 80],
            words: vec!["a".into(), "b".into()],
            moods: vec![Mood::Calm, Mood::Angry],
            prices: BTreeMap::from([("Oil".into(), 4), ("Ink".into(), 9)]),
            stock: HashMap::from([(30, item("Axe", 7)), (4, item("Saw", 8)), (12, item("Jug", 2))]),
            rocks: vec![Rock { weight: 5 }],
            held: Some(item("Bow", 20)),
            got: String::new(),
        };
        let mut doc = Document::from_html("bag.html", html);
        doc.set_event_log(true);
        let bound = PageOf::new(&mut doc, &bag);
        (doc, bag, bound)
    }

    /// What `call` gives a method, for the last row of `list`.
    fn given(list: &str, call: &str) -> String {
        let (mut doc, mut bag, mut bound) = Bag::page(&format!(
            r#"{{{{for {list}}}}}<div><button on:activated="{{{{{call}}}}}">Press</button></div>{{{{/for}}}}"#
        ));
        let mut frame = |doc: &mut Document, bag: &mut Bag| {
            bound.take_events(doc, bag);
            bound.flush(doc, bag);
            doc.update(VIEW);
            bound.take_problems().join(", ")
        };
        let before = frame(&mut doc, &mut bag);
        let tree = doc.tree();
        let last = tree.children(tree.root()).last().unwrap();
        let last = tree.children(last).next().unwrap();
        press(&mut doc, last);
        let after = frame(&mut doc, &mut bag);
        format!("{before}{}{after}", bag.got)
    }
}

/// `item` is always the item, in its own type, whatever the list is of.
#[test]
fn an_item_is_given_as_what_it_is() {
    assert_eq!(Bag::given("n in numbers", "number(n)"), "number 80");
    assert_eq!(Bag::given("n, row in numbers", "number(row)"), "number 1");
    assert_eq!(Bag::given("w in words", "word(w)"), "word b");
    assert_eq!(Bag::given("m in moods", "mood(m)"), "mood Angry");
    let rope = r#"Item { name: "Rope", price: 3 }"#;
    assert_eq!(Bag::given("item in items", "take(item)"), rope);
    assert_eq!(Bag::given("item in items", "look(item)"), "looked at Rope");
    assert_eq!(Bag::given("item in items", "word(item.name)"), "word Rope");
    assert_eq!(Bag::given("item in cheap", "take(item)"), rope);

    // What isn't of a list is itself too.
    assert_eq!(Bag::given("item in items", "look(held)"), "looked at Bow");
    assert_eq!(Bag::given("item in items", "mood('Calm')"), "mood Calm");

    assert_eq!(Bag::given("e in prices", "word(e.key)"), "word Oil");
    assert_eq!(Bag::given("e in prices", "number(e.value)"), "number 4");
    assert_eq!(Bag::given("e in stock", "number(e.key)"), "number 30");
    assert_eq!(Bag::given("e in stock", "look(e.value)"), "looked at Axe");
    assert_eq!(Bag::given("e in stock", "number(e.value.price)"), "number 7");
}

/// A key that a method makes from the struct as it is now, though the page still has the list as it was: what was pressed is
/// what was drawn.
#[test]
fn a_press_is_of_what_was_drawn_when_a_method_makes_the_key() {
    let pressed = |change: fn(&mut Vec<Item>)| {
        let (mut doc, mut bag, mut bound) = Bag::page(
            r#"{{for item, row in items key tag(row)}}<div><button id="{{item.name}}"
            on:activated="{{word(item.name)}}">Press</button></div>{{/for}}"#,
        );
        doc.update(VIEW);
        change(&mut bag.items);
        let rope = doc.element_by_id("Rope").unwrap();
        press(&mut doc, rope);
        bound.take_events(&doc, &mut bag);
        assert_eq!(bound.take_problems(), Vec::<String>::new());
        bag.got
    };
    assert_eq!(pressed(|_| {}), "word Rope");
    assert_eq!(pressed(|items| items.clear()), "word Rope");
    assert_eq!(pressed(|items| items.swap(0, 1)), "word Rope");
    assert_eq!(pressed(|items| items.insert(0, item("Bell", 1))), "word Rope");
    assert_eq!(pressed(|items| items[1].name = "Cord".into()), "word Rope");
}

#[test]
fn an_item_that_a_method_cant_take_says_what_to_write() {
    let of = Bag::given;
    assert_eq!(
        of("item in items", "number(item)"),
        "`number()`: was given a whole item, and takes a `i32`. For its row, name it, \
         `{{for item, row in items}}`, and give it `row`"
    );
    assert_eq!(
        of("rock in rocks", "throw(rock)"),
        "`throw()`: was given a whole item, and takes a `&Rock`. A method can take an item as its own type, when that \
         has `#[derive(Clone)]`"
    );
    assert_eq!(
        of("rock in rocks", "look(rock)"),
        of("rock in rocks", "throw(rock)")
            .replace("throw", "look")
            .replace("Rock", "Item")
    );
}

#[test]
fn a_map_is_a_list_of_its_entries() {
    let (mut doc, mut bag, mut bound) = Bag::page(
        r#"<p id="all">{{for e, i in prices}}<span>{{i}} {{e.key}} {{e.value}}, </span>{{/for}}</p>
        <p id="stock">{{for e in stock}}<span>{{e.key}} {{e.value.name}} {{e.value.price}}, </span>{{/for}}</p>"#,
    );
    let mut show = |bag: &Bag| {
        bound.flush(&mut doc, bag);
        doc.update(VIEW);
        assert_eq!(bound.take_problems(), Vec::<String>::new());
        ["all", "stock"].map(|id| shown(&doc, doc.element_by_id(id).unwrap()))
    };
    assert_eq!(show(&bag), ["0 Ink 9, 1 Oil 4,", "4 Saw 8, 12 Jug 2, 30 Axe 7,"]);
    bag.prices.insert("Nut".into(), 1);
    bag.stock.remove(&12);
    if let Some(i) = bag.stock.get_mut(&30) {
        i.price = 6;
    }
    assert_eq!(show(&bag), ["0 Ink 9, 1 Nut 1, 2 Oil 4,", "4 Saw 8, 30 Axe 6,"]);
}

#[test]
fn a_default_does_not_require_a_field_on_the_game() {
    let mut page = Page::new(
        "<template name='x-label'>{{prefix ?? 'Player'}} {{name}}</template><x-label id='label' prefix='{{prefix}}' name='{{name}}'/>",
    );
    assert_eq!(page.text("label"), "Player Ada");
    assert!(page.bound.take_problems().is_empty());
}

#[test]
fn a_component_only_writes_the_edited_nested_field() {
    #[derive(Bind)]
    struct GameState {
        gear: Item,
    }
    let mut game = GameState { gear: item("Bow", 20) };
    let mut doc = Document::from_html(
        "test.html",
        "<template name='x-name'><input id='edit' value='{{value}}'></template><x-name bind:value='{{gear.name}}'/>",
    );
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let mut page = PageOf::new(&mut doc, &game);
    assert_eq!(page.take_problems(), Vec::<String>::new());
    doc.update(VIEW);
    let input = doc.element_by_id("edit").unwrap();
    doc.focus(User::FIRST, Some(input), FocusFrom::Script);
    doc.input(User::FIRST, Input::Text("!"));
    game.gear.price = 42;
    assert!(page.take_events(&doc, &mut game));
    assert!(game.gear.name.contains('!'));
    assert_eq!(game.gear.price, 42);
    game.gear.name = "Sword".into();
    page.flush(&mut doc, &game);
    assert_eq!(doc.value(input), Some("Sword"));
}

#[test]
fn whats_typed_in_a_loop_goes_to_its_field() {
    #[derive(Bind)]
    struct Options {
        name: String,
        muted: bool,
        rows: Vec<i32>,
    }
    for key in ["", " key row"] {
        let mut game = Options {
            name: "Ada".into(),
            muted: false,
            rows: vec![1, 2],
        };
        let html = format!(
            "<div>{{{{for row in rows{key}}}}}<p>{{{{row}}}}<input id='name{{{{row}}}}' value='{{{{name}}}}' aria-label='Name'>\
             <input type='checkbox' id='muted{{{{row}}}}' checked='{{{{muted}}}}' aria-label='Muted'></p>{{{{/for}}}}</div>"
        );
        let mut doc = Document::from_html("test.html", &html);
        let mut page = PageOf::new(&mut doc, &game);
        doc.update(VIEW);
        let name = doc.element_by_id("name2").unwrap();
        doc.focus(User::FIRST, Some(name), FocusFrom::Script);
        for c in ["B", "o", "b"] {
            doc.input(User::FIRST, Input::Text(c));
            assert!(page.take_events(&doc, &mut game), "{key}");
            page.flush(&mut doc, &game);
            doc.update(VIEW);
        }
        assert_eq!(game.name, "AdaBob", "{key}");
        for id in ["name1", "name2"] {
            assert_eq!(doc.value(doc.element_by_id(id).unwrap()), Some("AdaBob"), "{key} {id}");
        }
        let muted = doc.element_by_id("muted1").unwrap();
        doc.focus(User::FIRST, Some(muted), FocusFrom::Script);
        doc.input(User::FIRST, Input::Key(KeyEvent::down(" ", "Space")));
        doc.input(User::FIRST, Input::Key(KeyEvent::up(" ", "Space")));
        page.take_events(&doc, &mut game);
        page.flush(&mut doc, &game);
        doc.update(VIEW);
        assert!(game.muted, "{key}");
        for id in ["muted1", "muted2"] {
            assert_eq!(doc.checked(doc.element_by_id(id).unwrap()), Some(true), "{key} {id}");
        }
        assert_eq!(page.take_problems(), Vec::<String>::new());
    }
}

#[test]
fn whats_typed_goes_to_its_field() {
    let mut page = Page::new(
        r#"<input id="name" value="{{name}}" aria-label="Name"><p id="hello">{{name}}</p>
        <input id="gold" value="{{gold}}" aria-label="Gold"><button id="b" on:activated="{{rename('Bo')}}">Bo</button>"#,
    );
    let type_in = |page: &mut Page, id: &str, text: &str| {
        let node = page.doc.element_by_id(id).unwrap();
        page.doc.focus(User::FIRST, Some(node), FocusFrom::Script);
        page.doc.input(User::FIRST, Input::Text(text));
        page.frame();
    };
    type_in(&mut page, "name", "!");
    assert!(
        page.game.name.contains('!') && page.game.name.contains("Ada"),
        "{}",
        page.game.name
    );
    assert_eq!(page.text("hello"), page.game.name);
    // Not a number yet: the game has what it had, and what's typed stays.
    type_in(&mut page, "gold", "x");
    assert_eq!(page.game.gold, 25);
    let gold = page.doc.element_by_id("gold").unwrap();
    assert!(page.doc.value(gold).unwrap().contains('x'));
    page.game.gold = 30;
    page.frame();
    assert_eq!(page.doc.value(gold), Some("30"));
    type_in(&mut page, "gold", ".0");
    assert_eq!(
        (page.game.gold, page.doc.value(gold)),
        (30, Some("30.0")),
        "it isn't written another way"
    );
    page.press("b");
    assert_eq!(page.game.name, "Bo");
    assert_eq!(page.text("hello"), "Bo");
}

#[test]
fn a_page_that_names_what_isnt_there_says_what_to_write() {
    let mut page = Page::new(
        "<p>{{glod}} {{maxMana}} {{engine}} {{total()}} {{monny(1)}} {{engineOf}} {{wake()}}</p>\n<p id=\"ok\">{{gold}}</p>\n\
         <button on:activated=\"{{sell(gold, 2)}}\">Sell</button><button on:activated=\"{{buy()}}\">Buy</button>\
         <button on:activated=\"{{money(1)}}\">Money</button>",
    );
    let said = page.bound.take_problems();
    for wants in [
        "Shop has no `glod`. Did you mean `gold`?",
        "Shop has no `max_mana`. It would be a field: max_mana: i32",
        "the type of Shop's `engine` isn't one a page can read: `#[derive(Bind)]` makes a struct or an enum one",
        "`fn total(&self) -> i32` is a value: write `total`, with no `()`",
        "Shop has no method `monny`. Did you mean `money`?",
        "`fn engine_of(&self) -> &Engine` returns what a page can't read",
        "`fn wake(&self)` is a handler: one that says what's shown takes `&self`, and returns it",
        "Shop has no method `sell`. In an `impl` with `#[calls]`, it would be: fn sell(&mut self, a: i32, b: i32)",
        "it's given 0 here, and `fn buy(&mut self, i: usize) -> Result<(), String>` takes 1",
        "`fn money(gold: i32) -> String` doesn't take `&mut self`, so it can't do anything",
    ] {
        assert!(said.iter().any(|s| s.ends_with(wants)), "{wants}\nis not in {said:#?}");
    }
    assert_eq!(said.len(), 10, "{said:#?}");
    assert!(said[0].starts_with("shop.html:1:"), "{}", said[0]);
    // The rest works, and nothing's said twice.
    page.game.gold = 7;
    page.frame();
    assert_eq!(page.text("ok"), "7");
    assert_eq!(page.bound.take_problems(), Vec::<String>::new());
}

/// One call that's wrong takes nothing from those that aren't, whichever comes first.
#[test]
fn a_call_with_the_wrong_number_of_arguments_leaves_the_others() {
    for calls in [
        "{{money(gold)}}|{{money(gold, 1)}}",
        "{{money(gold, 1)}}|{{money(gold)}}",
    ] {
        let mut page = Page::new(&format!(
            "<p id=\"all\">{calls}</p>{{{{for item, i in items}}}}<b>\
             <button id=\"b\" on:activated=\"{{{{buy(i)}}}}\"></button><button on:activated=\"{{{{buy(i, 2)}}}}\"></button></b>{{{{/for}}}}"
        ));
        let said = page.bound.take_problems();
        assert_eq!(said.len(), 2, "{said:#?}");
        assert!(
            said.iter().all(|s| s.contains("it's given 2 here, and `fn ")),
            "{said:#?}"
        );
        let gold = Shop::money(page.game.gold);
        assert_eq!(page.text("all").replace('|', ""), gold);
        let had = page.game.items.len();
        page.press("b");
        assert_eq!(page.game.items.len(), had - 1);
    }
}

#[test]
fn only_what_the_page_names_is_read_and_only_what_changed_is_given() {
    COUNTED.set(0);
    let mut page = Page::new("<p id=\"gold\">{{gold}}</p>");
    page.game.items.clear();
    page.frame();
    assert_eq!(COUNTED.get(), 0, "the page doesn't show the total");
    let before = page.bound.shown[0].var.version();
    page.frame();
    assert_eq!(page.bound.shown[0].var.version(), before);
    page.game.gold = 3;
    page.frame();
    assert_eq!(page.bound.shown[0].var.version(), before + 1);
}

/// A list nobody changed isn't copied: it says so of what the page has of it, whose rows markup numbers.
#[test]
fn a_list_that_is_as_it_was_is_not_given_again() {
    let mut page = Page::new(
        r#"{{for item, row in items}}<i>{{row}} {{item.name}} {{if item.price > 5}}<b>!</b>{{/if}}</i>{{/for}}"#,
    );
    page.frame();
    page.frame();
    let shown = page.bound.shown.iter().find(|s| s.name == "items").unwrap();
    assert!(shown.var.with(|had| page.game.items.is(had)));
    let before = shown.var.version();
    page.frame();
    let version = |page: &Page| {
        page.bound
            .shown
            .iter()
            .find(|s| s.name == "items")
            .unwrap()
            .var
            .version()
    };
    assert_eq!(version(&page), before);
    page.game.items[0].price += 1;
    page.frame();
    assert_eq!(version(&page), before + 1);
}

/// One without `#[calls]` does too.
#[test]
fn a_struct_needs_no_methods() {
    let mut doc = Document::from_html("item.html", "<p id=\"p\">{{name}}</p>");
    let mut bound = PageOf::new(&mut doc, &item("Lamp", 1));
    assert_eq!(bound.take_problems(), Vec::<String>::new());
    assert_eq!(shown(&doc, doc.element_by_id("p").unwrap()), "Lamp");
}

/// Puts `text` in place of what's in the field `id`, as someone typing does.
fn retype(doc: &mut Document, id: &str, text: &str) {
    let field = doc.element_by_id(id).unwrap_or_else(|| panic!("no {id}"));
    doc.focus(User::FIRST, Some(field), FocusFrom::Script);
    let mut all = KeyEvent::down("a", "KeyA");
    all.mods.ctrl = true;
    doc.input(User::FIRST, Input::Key(all));
    doc.input(User::FIRST, Input::Text(text));
}

#[test]
fn whats_typed_in_a_list_goes_to_its_item() {
    let (mut doc, mut bag, mut page) = Bag::page(
        r#"{{for item, i in items}}<input id="n{{i}}" value="{{item.name}}"><input id="p{{i}}" value="{{item.price}}">{{/for}}
        {{for n, i in numbers}}<input id="i{{i}}" value="{{n}}">{{/for}}
        {{for e in prices}}<input id="{{e.key}}" value="{{e.value}}">{{/for}}
        {{for e in stock}}<input id="s{{e.key}}" value="{{e.value.name}}">{{/for}}
        <input id="held" value="{{held.price}}">"#,
    );
    for (id, text) in [
        ("n1", "Cord"),
        ("p0", "13"),
        ("i1", "81"),
        ("Ink", "6"),
        ("s12", "Mug"),
        ("held", "21"),
    ] {
        doc.update(VIEW);
        retype(&mut doc, id, text);
        assert!(page.take_events(&doc, &mut bag), "{id}");
        page.flush(&mut doc, &bag);
        assert_eq!(doc.value(doc.element_by_id(id).unwrap()), Some(text), "{id}");
    }
    assert_eq!(page.take_problems(), Vec::<String>::new());
    assert_eq!(bag.items, [item("Lamp", 13), item("Cord", 3)]);
    assert_eq!(bag.numbers, [70, 81]);
    assert_eq!(bag.prices, BTreeMap::from([("Oil".into(), 4), ("Ink".into(), 6)]));
    assert_eq!((&*bag.stock[&12].name, &*bag.stock[&4].name), ("Mug", "Saw"));
    assert_eq!(bag.held, Some(item("Bow", 21)));
}

/// The program put another item first after the page was drawn: what's typed is still of the one it was typed in.
#[test]
fn whats_typed_goes_to_the_item_it_was_typed_in() {
    for key in ["", " key item.name"] {
        let (mut doc, mut bag, mut page) = Bag::page(&format!(
            r#"{{{{for item, i in items{key}}}}}<input id="p{{{{i}}}}" value="{{{{item.price}}}}">{{{{/for}}}}"#
        ));
        doc.update(VIEW);
        bag.items.insert(0, item("Oil", 1));
        retype(&mut doc, "p1", "4");
        page.take_events(&doc, &mut bag);
        assert_eq!(bag.items, [item("Oil", 1), item("Lamp", 12), item("Rope", 4)], "{key}");
        page.flush(&mut doc, &bag);
        doc.update(VIEW);
        // And one that's gone takes nothing with it.
        bag.items.pop();
        retype(&mut doc, "p2", "5");
        page.take_events(&doc, &mut bag);
        assert_eq!(bag.items, [item("Oil", 1), item("Lamp", 12)], "{key}");
        assert_eq!(page.take_problems(), Vec::<String>::new());
    }
    // With a key, one that changed as it moved is itself.
    let (mut doc, mut bag, mut page) =
        Bag::page(r#"{{for item, i in items key item.name}}<input id="p{{i}}" value="{{item.price}}">{{/for}}"#);
    doc.update(VIEW);
    bag.items = vec![item("Rope", 30), item("Lamp", 12)];
    retype(&mut doc, "p1", "4");
    page.take_events(&doc, &mut bag);
    assert_eq!(bag.items, [item("Rope", 4), item("Lamp", 12)]);
}

/// `items[1]` is the struct's own second item: shown, typed in, and given to a method in its own type.
#[test]
fn one_place_in_a_list_is_the_structs_own() {
    let (mut doc, mut bag, mut bound) = Bag::page(
        r#"<p id="all">{{items.length}} {{items[1].name}} {{items[2].name ?? 'none'}} {{prices[0].key}} {{numbers[1]}}</p>
        <div><button id="take" on:activated="{{take(items[1])}}">Take</button></div>
        <input id="name" value="{{items[1].name}}"><input id="second" value="{{numbers[1]}}">"#,
    );
    let all = |doc: &Document| shown(doc, doc.element_by_id("all").unwrap());
    doc.update(VIEW);
    assert_eq!(all(&doc), "2 Rope none Ink 80");
    let take = doc.element_by_id("take").unwrap();
    press(&mut doc, take);
    bound.take_events(&doc, &mut bag);
    assert_eq!(bag.got, r#"Item { name: "Rope", price: 3 }"#);

    for (id, text) in [("name", "Cord"), ("second", "81")] {
        let field = doc.element_by_id(id);
        doc.focus(User::FIRST, field, FocusFrom::Script);
        let mut whole = KeyEvent::down("a", "KeyA");
        whole.mods.ctrl = true;
        doc.input(User::FIRST, Input::Key(whole));
        doc.input(User::FIRST, Input::Text(text));
        bound.take_events(&doc, &mut bag);
        bound.flush(&mut doc, &bag);
        doc.update(VIEW);
    }
    assert_eq!((&bag.items[1].name[..], bag.numbers[1]), ("Cord", 81));
    bag.items.insert(0, item("Axe", 7));
    bound.flush(&mut doc, &bag);
    doc.update(VIEW);
    assert_eq!(all(&doc), "3 Lamp Cord Ink 81");
    assert_eq!(bound.take_problems(), Vec::<String>::new());
}

mod inner;
