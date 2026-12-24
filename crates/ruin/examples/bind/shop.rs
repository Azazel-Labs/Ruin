//! A page of markup bindings, its values from Rust: the Rust of docs/binding.md, whose C is examples/c/binding.c and
//! whose script is examples/rhai/page/shop.rhai. `cargo run -p ruin --features bind --example bind_shop` prints what
//! the page shows.

use ruin::bind::{Bindings, Model, Record, Value};
use ruin::document::{Document, Input, Key, User, Viewport};

// What `data-for="item in shop"` makes a row for, and the fields markup reads of it.
struct Item {
    name: String,
    price: u32,
}

impl Record for Item {
    fn field(&self, name: &str) -> Option<Value> {
        match name {
            "name" => Some(self.name.as_str().into()),
            "price" => Some(f64::from(self.price).into()),
            _ => None,
        }
    }
}

fn item(name: &str, price: u32) -> Item {
    Item {
        name: name.into(),
        price,
    }
}

fn main() {
    let mut shop = Shop::open();
    println!("{}", text(&shop.doc, "gold")); // You have 25 g
    shop.press_buy();
    println!("{}", text(&shop.doc, "gold")); // You have 13 g
}

struct Shop {
    doc: Document,
    binds: Bindings,
}

impl Shop {
    fn open() -> Shop {
        let html = include_str!("../../../../examples/binding/shop.html");
        let mut doc = Document::from_html("shop.html", html);

        // Once: the values, every name the page uses, and the page bound to them.
        let mut binds = Bindings::new();
        let name = binds.var("Ada".to_owned());
        let gold = binds.var(25);
        let shop = binds.var(vec![item("Lamp", 12), item("Map", 40)]);
        let model = Model::new(&binds);
        model.value("name", &name).value("gold", &gold).list("shop", &shop);
        model.function("money", |n: u32| format!("{n} g"));
        model.handler("buy", move |i: usize| {
            let bought = shop.update(|items| items.remove(i));
            gold.update(|gold| *gold -= bought.price);
        });
        let root = doc.tree().root();
        for problem in model.bind(&mut binds, &mut doc, root).errors {
            eprintln!("{problem}");
        }

        let mut shop = Shop { doc, binds };
        shop.frame();
        shop
    }

    /// Each frame, after its input.
    fn frame(&mut self) {
        self.binds.take_events(&self.doc, self.doc.events()); // what was typed goes to `name`, and `buy` is called
        self.binds.flush(&mut self.doc); // only what reads a value that changed runs again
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
        let mut shop = super::Shop::open();
        assert_eq!(super::text(&shop.doc, "title"), "Ada's shop");
        assert_eq!(super::text(&shop.doc, "gold"), "You have 25 g");
        assert_eq!(super::text(&shop.doc, "shop"), "1. Lamp 12 g Buy 2. Map 40 g Buy");
        shop.press_buy();
        assert_eq!(super::text(&shop.doc, "gold"), "You have 13 g");
        assert_eq!(super::text(&shop.doc, "shop"), "1. Map 40 g Buy");
    }
}
