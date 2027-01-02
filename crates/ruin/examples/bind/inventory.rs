//! A hero's inventory made of components: HTML files of their own in examples/inventory, given a Rust struct's values.
//! Edit any of them while it runs, and the window shows it as you save.
//!
//! `cargo run -p ruin --features window,derive --example inventory`

use ruin::bind::{Bind, calls};

#[derive(Bind)]
struct Hero {
    name: String,
    health: u32,
    gold: u32,
    /// What the hero calls the bag, which can be typed over in it.
    satchel: String,
    items: Vec<Item>,
    /// The id of the item looked at, or 0.
    chosen: u32,
}

#[derive(Bind, Clone)]
struct Item {
    id: u32,
    name: String,
    icon: String,
    kind: String,
    about: String,
    /// What using it is called.
    verb: String,
    count: u32,
    price: u32,
    weight: f32,
    condition: u32,
    worn: bool,
}

#[calls]
impl Hero {
    fn look_at(&mut self, id: u32) {
        self.chosen = id;
    }

    /// Puts on or takes off gear, and takes supplies.
    fn use_item(&mut self, id: u32) {
        let Some(i) = self.items.iter().position(|i| i.id == id) else {
            return;
        };
        let item = &mut self.items[i];
        if item.kind == "gear" {
            item.worn = !item.worn;
            item.verb = if item.worn { "Take off" } else { "Wear" }.into();
            return;
        }
        if item.verb == "Drink" || item.verb == "Eat" {
            self.health = (self.health + 20).min(100);
            self.take_one(i);
        }
    }

    fn sell(&mut self, id: u32) {
        if let Some(i) = self.items.iter().position(|i| i.id == id) {
            self.gold += self.items[i].price;
            self.take_one(i);
        }
    }
}

impl Hero {
    fn new() -> Hero {
        let gear = |id, name: &str, icon: &str, about: &str, price, weight, condition, worn| Item {
            id,
            name: name.into(),
            icon: format!("icons/{icon}.svg"),
            kind: "gear".into(),
            about: about.into(),
            verb: if worn { "Take off" } else { "Wear" }.into(),
            count: 1,
            price,
            weight,
            condition,
            worn,
        };
        let supply = |id, name: &str, icon: &str, about: &str, verb: &str, count, price, weight| Item {
            kind: "supply".into(),
            verb: verb.into(),
            count,
            condition: 100,
            ..gear(id, name, icon, about, price, weight, 100, false)
        };
        Hero {
            name: "Mirela of the Fens".into(),
            health: 45,
            gold: 120,
            satchel: "Old leather satchel".into(),
            items: vec![
                gear(
                    1,
                    "Riverglass sword",
                    "sword",
                    "Light, and never quite dry.",
                    85,
                    1.4,
                    72,
                    true,
                ),
                gear(
                    2,
                    "Sunward shield",
                    "shield",
                    "Someone's family crest, polished daily.",
                    60,
                    3.2,
                    24,
                    true,
                ),
                gear(
                    3,
                    "Watch captain's helm",
                    "helm",
                    "Smells faintly of onions.",
                    40,
                    1.8,
                    90,
                    false,
                ),
                gear(
                    4,
                    "Marsh boots",
                    "boots",
                    "Dry inside, which is all that matters.",
                    22,
                    1.1,
                    55,
                    false,
                ),
                supply(
                    5,
                    "Healing draught",
                    "potion",
                    "Tastes of cherries. 20 health.",
                    "Drink",
                    3,
                    15,
                    0.3,
                ),
                supply(6, "Rye loaf", "bread", "Baked yesterday. 20 health.", "Eat", 2, 2, 0.5),
                supply(
                    7,
                    "Map of the fens",
                    "map",
                    "Half of it has moved since.",
                    "Read",
                    1,
                    30,
                    0.1,
                ),
                supply(
                    8,
                    "Brass lantern",
                    "lantern",
                    "Good for one long night.",
                    "Light",
                    1,
                    12,
                    0.9,
                ),
            ],
            chosen: 2,
        }
    }

    fn take_one(&mut self, i: usize) {
        self.items[i].count -= 1;
        if self.items[i].count == 0 {
            self.items.remove(i);
            self.chosen = 0;
        }
    }
}

const PAGE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/inventory/inventory.html");

#[cfg(feature = "window")]
fn main() -> Result<(), String> {
    use ruin::window::{Options, run_game};
    run_game(PAGE.as_ref(), Options::default(), Hero::new(), |_hero, _frame| {})
}

/// The tests need no window, so neither does building this.
#[cfg(not(feature = "window"))]
fn main() {
    eprintln!(
        "Add `--features window` to see {}'s inventory ({PAGE}).",
        Hero::new().name
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use ruin::bind::PageOf;
    use ruin::document::{Button, Input, Pointer, Role, User};
    use ruin::test::Page;
    use std::path::Path;

    struct Open {
        page: Page,
        hero: Hero,
        binds: PageOf<Hero>,
    }

    impl Open {
        fn new() -> Open {
            let mut page = Page::open(PAGE).expect("the page is there").with_size(900.0, 520.0);
            let hero = Hero::new();
            let binds = PageOf::new(page.document_mut(), &hero);
            let mut open = Open { page, hero, binds };
            open.frame();
            let doc = open.page.document();
            assert_eq!(doc.diagnostics(), [], "{}", doc.render_diagnostics(&doc.diagnostics()));
            open
        }

        fn frame(&mut self) {
            self.binds.take_events(self.page.document(), &mut self.hero);
            self.binds.flush(self.page.document_mut(), &self.hero);
            assert_eq!(self.binds.take_problems(), Vec::<String>::new());
            // The window reads these itself.
            self.page
                .document_mut()
                .load_images(Path::new(PAGE).parent().expect("a folder"));
            self.page.settle();
            // What moves is where it goes to by the next press.
            let doc = self.page.document_mut();
            doc.set_time(doc.time() + 1.0);
            self.page.settle();
        }

        fn press(&mut self, button: &str) {
            let node = self.page.get(Role::Button, button);
            let (x, y) = self.page.point_of(node);
            let (pointer, button) = (Pointer::mouse(x, y), Button::Primary);
            // Without an update between them, which would leave their events behind.
            let doc = self.page.document_mut();
            doc.input(User::FIRST, Input::PointerMove(pointer));
            doc.input(User::FIRST, Input::PointerDown { pointer, button });
            doc.input(User::FIRST, Input::PointerUp { pointer, button });
            self.frame();
        }

        fn shows(&self, text: &str) -> bool {
            self.page.snapshot().contains(text)
        }
    }

    /// What's sold shrinks away while the others slide into its place.
    #[test]
    fn the_satchel_moves_when_something_is_sold() {
        let mut open = Open::new();
        assert!(!open.page.document().is_animating());
        open.hero.items.remove(2);
        open.binds.flush(open.page.document_mut(), &open.hero);
        open.page.settle();
        assert!(open.page.document().is_animating());
        let t = open.page.document().time();
        open.page.document_mut().set_time(t + 1.0);
        open.page.settle();
        assert!(!open.page.document().is_animating());
    }

    #[test]
    fn the_inventory_picks_uses_sells_and_sorts() {
        let mut open = Open::new();
        assert!(open.shows("Sunward shield") && open.shows("24 / 100"));

        open.press("Healing draught 3");
        assert_eq!(open.hero.chosen, 5);
        assert!(open.shows("Tastes of cherries") && !open.shows("Sunward shield, polished"));
        open.press("Drink");
        assert_eq!((open.hero.health, open.hero.items[4].count), (65, 2));
        assert!(open.shows("65 / 100"));

        // Selling asks first, and what one item was asked isn't asked of the next.
        open.press("Sell");
        assert_eq!(open.hero.gold, 120);
        open.press("Marsh boots");
        open.press("Sell");
        open.press("Sure?");
        assert_eq!((open.hero.gold, open.hero.chosen, open.hero.items.len()), (142, 0, 7));
        assert!(open.shows("Pick something to look at."));

        // What kind is shown is the bag's own value, and stays as the items change.
        open.press("Gear");
        assert!(open.shows("Riverglass sword") && !open.shows("Rye loaf"));
        open.press("Riverglass sword worn");
        open.press("Take off");
        assert!(!open.hero.items[0].worn && open.shows("Wear"));
        assert!(!open.shows("Rye loaf"));
        open.press("All");
        assert!(open.shows("Rye loaf"));

        // The bag's name is typed over in its component, and is the hero's.
        let title = open.page.get(Role::TextInput, "The bag's name");
        open.page.focus(title);
        open.page.document_mut().input(User::FIRST, Input::Text("!"));
        open.frame();
        assert_eq!(open.hero.satchel, "Old leather satchel!");
    }
}
