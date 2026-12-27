//! A page of markup bindings, its values from Rust: the Rust of docs/binding.md, whose C is examples/c/binding.c and
//! whose script is examples/rhai/page/shop.rhai. `cargo run -p ruin --features derive --example bind_shop` prints what
//! the page shows.

use ruin::bind::{Bind, PageOf, calls};
use ruin::document::{Document, Input, Key, User, Viewport};

#[derive(Bind)]
struct Shop {
    name: String,
    gold: u32,
    shop: Vec<Item>,
}

#[derive(Bind)]
struct Item {
    name: String,
    price: u32,
}

#[calls]
impl Shop {
    // {{money(gold)}} shows what this returns.
    fn money(gold: u32) -> String {
        format!("{gold} g")
    }

    // data-on-activated="buy(i)" calls this.
    fn buy(&mut self, i: usize) {
        self.gold -= self.shop.remove(i).price;
    }
}

fn item(name: &str, price: u32) -> Item {
    Item {
        name: name.into(),
        price,
    }
}

fn main() {
    let mut open = Open::new();
    println!("{}", text(&open.doc, "gold")); // You have 25 g
    open.press_buy();
    println!("{}", text(&open.doc, "gold")); // You have 13 g
}

struct Open {
    doc: Document,
    shop: Shop,
    page: PageOf<Shop>,
}

impl Open {
    fn new() -> Open {
        let html = include_str!("../../../../examples/binding/shop.html");
        let mut doc = Document::from_html("shop.html", html);

        // Once:
        let shop = Shop {
            name: "Ada".into(),
            gold: 25,
            shop: vec![item("Lamp", 12), item("Map", 40)],
        };
        let page = PageOf::new(&mut doc, &shop);

        let mut open = Open { doc, shop, page };
        open.frame();
        open
    }

    /// Each frame, after its input.
    fn frame(&mut self) {
        self.page.take_events(&self.doc, &mut self.shop); // what was typed goes to `name`, and `buy` is called
        self.page.flush(&mut self.doc, &self.shop); // the page is given what changed
        for problem in self.page.take_problems() {
            eprintln!("{problem}");
        }
        self.doc.update(Viewport {
            width: 400.0,
            height: 300.0,
            auto_height: false,
        });
    }

    /// Presses the first Buy button, from the keyboard.
    fn press_buy(&mut self) {
        for key in [Key::Tab, Key::Enter] {
            for down in [true, false] {
                let shift = false;
                self.doc.input(User::FIRST, Input::Nav { key, down, shift });
            }
        }
        self.frame();
    }
}

/// The text in an element.
fn text(doc: &Document, id: &str) -> String {
    let tree = doc.tree();
    let texts = doc.element_by_id(id).into_iter().flat_map(|e| tree.descendants(e));
    let words = texts.filter_map(|n| tree.get(n)?.text()).map(str::trim);
    words.filter(|t| !t.is_empty()).collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    /// docs/binding.md shows this program, the C one and the script as they are.
    #[test]
    fn the_guide_shows_the_examples() {
        let read = |path: &str| {
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../..")
                .join(path);
            let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            text.lines().map(|l| l.trim().to_owned()).collect::<Vec<_>>().join("\n")
        };
        let guide = read("docs/binding.md");
        for file in [
            "examples/binding/shop.html",
            "crates/ruin/examples/bind/shop.rs",
            "examples/c/binding.c",
            "examples/rhai/page/shop.rhai",
        ] {
            let source = read(file);
            let mut shown = 0;
            for block in guide.split(&format!("<!-- {file} -->\n```")).skip(1) {
                let code = block.split_once('\n').expect("a block has a language").1;
                let code = code.split("\n```").next().unwrap_or_default();
                // `...` stands for lines left out.
                for part in code.split("\n...\n") {
                    assert!(
                        source.contains(part.trim()),
                        "{file} doesn't have this of the guide:\n{part}"
                    );
                }
                shown += 1;
            }
            assert!(shown > 0, "the guide shows none of {file}");
        }
    }

    #[test]
    fn the_page_shows_the_values_and_buys() {
        let mut shop = super::Open::new();
        assert_eq!(super::text(&shop.doc, "title"), "Ada's shop");
        assert_eq!(super::text(&shop.doc, "gold"), "You have 25 g");
        assert_eq!(super::text(&shop.doc, "shop"), "1. Lamp 12 g Buy 2. Map 40 g Buy");
        shop.press_buy();
        assert_eq!(super::text(&shop.doc, "gold"), "You have 13 g");
        assert_eq!(super::text(&shop.doc, "shop"), "1. Map 40 g Buy");
    }
}
