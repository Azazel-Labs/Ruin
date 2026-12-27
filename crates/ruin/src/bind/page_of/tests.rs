use std::cell::Cell;

use super::*;
use crate::document::{Button, FocusFrom, Input, NodeId, Pointer, User, Viewport};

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

thread_local!(static COUNTED: Cell<usize> = const { Cell::new(0) });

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

/// The text in an element, a space for each run of them.
fn shown(doc: &Document, node: NodeId) -> String {
    let tree = doc.tree();
    let mut text = tree.get(node).and_then(|n| n.text()).unwrap_or("").to_owned();
    for child in tree.children(node) {
        text += &shown(doc, child);
    }
    text.split_whitespace().collect::<Vec<_>>().join(" ")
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
        let r = self.doc.element_rect(node).unwrap();
        let (pointer, button) = (Pointer::mouse(r.x + r.w / 2.0, r.y + r.h / 2.0), Button::Primary);
        self.doc.input(User::FIRST, Input::PointerMove(pointer));
        self.doc.input(User::FIRST, Input::PointerDown { pointer, button });
        self.doc.input(User::FIRST, Input::PointerUp { pointer, button });
        self.frame();
    }
}

#[test]
fn a_struct_is_its_pages_values_and_handlers() {
    let mut page = Page::new(
        r#"<p id="gold">{{money(gold)}} of {{total}}, {{maxHealth}} {{max_health}} {{mood}}</p>
        <p id="near">{{near.name}}</p><p id="first">{{first}}</p>
        <div id="items"><div data-for="item, i in items">{{i}} {{item.name}}
          <button data-attr-id="item.name" data-on-activated="buy(item)">Buy</button></div></div>
        <button id="second" data-on-activated="buy(1)">Second</button>"#,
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

#[test]
fn whats_typed_goes_to_its_field() {
    let mut page = Page::new(
        r#"<input id="name" data-value="name" aria-label="Name"><p id="hello">{{name}}</p>
        <input id="gold" data-value="gold" aria-label="Gold"><button id="b" data-on-activated="rename('Bo')">Bo</button>"#,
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
         <button data-on-activated=\"sell(gold, 2)\">Sell</button><button data-on-activated=\"buy()\">Buy</button>\
         <button data-on-activated=\"money(1)\">Money</button>",
    );
    let said = page.bound.take_problems();
    for wants in [
        "Shop has no `glod`. Did you mean `gold`?",
        "Shop has no `max_mana`. It would be a field: max_mana: i32",
        "the type of Shop's `engine` isn't one a page can read: `#[derive(Bind)]` makes a struct or an enum one",
        "`fn total(&self) -> i32` is a value: write `total`, with no `()`",
        "Shop has no method `monny`. Did you mean `money`?",
        "`fn engine_of(&self) -> &Engine` returns what a page can't read",
        "`fn wake(&self)` takes `self`, and what's shown goes by its arguments alone. Give it what it needs",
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

/// One without `#[calls]` does too.
#[test]
fn a_struct_needs_no_methods() {
    let mut doc = Document::from_html("item.html", "<p id=\"p\">{{name}}</p>");
    let mut bound = PageOf::new(&mut doc, &item("Lamp", 1));
    assert_eq!(bound.take_problems(), Vec::<String>::new());
    assert_eq!(shown(&doc, doc.element_by_id("p").unwrap()), "Lamp");
}
