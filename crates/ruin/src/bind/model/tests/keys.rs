//! `data-key`: a list's copies follow their records.

use super::super::{KEY, blocks::MOVES};
use super::*;
use crate::bind::Var;
use crate::document::NodeId;

const SHOP: &str = "<ul id=shop><li>first</li>\
     {{for item, i in shop key item.name}}<li><input value=''>{{i + 1}}. {{item.name}} {{item.price}}</li>{{/for}}\
     <li>last</li></ul>";

fn item(name: &str, price: f64) -> Data {
    Data::map([("name", name.into()), ("price", Data::Num(price))])
}

fn items(names: &str) -> Data {
    Data::List(names.chars().map(|c| item(&c.to_string(), 1.0)).collect())
}

struct Shop {
    doc: Document,
    binds: Bindings,
    model: Model,
    shop: Var<Data>,
}

fn shop(html: &str, names: &str) -> Shop {
    let mut doc = open(html);
    let mut binds = Bindings::new();
    let shop = binds.var(items(names));
    let model = Model::new(&binds);
    model.data("shop", &shop);
    let root = doc.tree().root();
    assert!(model.bind(&mut binds, &mut doc, root).errors.is_empty());
    binds.flush(&mut doc);
    Shop {
        doc,
        binds,
        model,
        shop,
    }
}

impl Shop {
    fn set(&mut self, names: &str) {
        self.shop.set(items(names));
        self.binds.flush(&mut self.doc);
    }

    fn row(&self, key: &str) -> Option<NodeId> {
        let doc = &self.doc;
        doc.tree()
            .descendants(doc.tree().root())
            .find(|&n| doc.attr(n, KEY) == Some(key))
    }

    /// The keys of the rows, in the page's order.
    fn rows(&self) -> String {
        let doc = &self.doc;
        doc.tree()
            .descendants(doc.tree().root())
            .filter_map(|n| doc.attr(n, KEY))
            .collect()
    }
}

#[test]
fn a_row_goes_where_its_record_goes() {
    let mut s = shop(SHOP, "abcd");
    let (b, d) = (s.row("b").unwrap(), s.row("d").unwrap());
    let field = s.doc.tree().children(b).next().unwrap();
    s.doc.set_value(field, "typed");
    s.doc.focus(User::FIRST, Some(field), FocusFrom::Keyboard);

    for names in ["bcd", "dcb", "xdyb", "bd", "abcdefg"] {
        s.set(names);
        assert_eq!(s.rows(), names);
        assert_eq!((s.row("b"), s.row("d")), (Some(b), Some(d)), "{names}");
        assert_eq!(s.doc.value(field), Some("typed"), "{names}");
        assert_eq!(s.doc.focused(User::FIRST), Some(field), "{names}");
    }
    s.set("a");
    assert!(s.doc.tree().get(b).is_none());
    s.set("ab");
    assert_ne!(s.row("b"), Some(b));
}

#[test]
fn sorting_moves_only_the_rows_that_have_to_move() {
    let mut s = shop(SHOP, "abcde");
    let a = s.row("a");
    for (names, moves) in [
        ("bcdea", 1),
        ("abcde", 1),
        ("edcba", 4),
        ("xedyba", 0), // Add x and y, drop c.
        ("ebaxy", 2),  // Drop d, keep e, b and a in order.
    ] {
        MOVES.set(0);
        s.set(names);
        assert_eq!(MOVES.get(), moves, "{names}");
        assert_eq!(s.rows(), names);
        assert_eq!(s.row("a"), a);
    }
}

#[test]
fn a_row_can_have_several_siblings_or_none() {
    let mut s = shop(
        "<div><b>Start</b>{{for item in shop key item.name}}\
         {{if item.name == 'a'}}<i>A</i>+<i>A</i>{{else if item.name != 'x'}}<b>{{item.name}}</b>{{/if}}\
         {{/for}}<b>End</b></div>",
        "bcxa",
    );
    for (names, body) in [
        ("axbc", "<i>A</i>+<i>A</i><b>b</b><b>c</b>"),
        ("bcax", "<b>b</b><b>c</b><i>A</i>+<i>A</i>"),
    ] {
        MOVES.set(0);
        s.set(names);
        // Moving b and c costs two moves. Moving a would cost three.
        assert_eq!(MOVES.get(), 2, "{names}");
        assert_fresh(&mut s.doc, &format!("<div><b>Start</b>{body}<b>End</b></div>"));
    }
}

#[test]
fn a_nested_loop_moves_with_its_row() {
    let mut doc = open(
        "<div id=list>{{for row in rows key row}}{{for part in parts key part}}\
         <b id='{{row}}-{{part}}'>{{row}}{{part}}</b>{{/for}}{{/for}}</div>",
    );
    let mut binds = Bindings::new();
    let rows = binds.var(vec!["a", "b", "c"]);
    let parts = binds.var(vec!["1", "2"]);
    let model = Model::new(&binds);
    model.list("rows", &rows).list("parts", &parts);
    bind(&model, &mut binds, &mut doc);
    let list = doc.element_by_id("list").unwrap();
    let a = doc.element_by_id("a-1").unwrap();
    MOVES.set(0);
    rows.set(vec!["b", "c", "a"]);
    binds.flush(&mut doc);
    assert_eq!(MOVES.get(), 2);
    assert_eq!(doc.text_content(list), "b1b2c1c2a1a2");
    assert_eq!(doc.element_by_id("a-1"), Some(a));
    MOVES.set(0);
    parts.set(vec!["2", "1"]);
    binds.flush(&mut doc);
    assert_eq!(MOVES.get(), 3);
    assert_eq!(doc.text_content(list), "b2b1c2c1a2a1");
    assert_eq!(doc.element_by_id("a-1"), Some(a));
}

#[test]
fn any_change_of_a_list_draws_what_a_new_page_does() {
    let mut s = shop(SHOP, "");
    let mut random = 7u32;
    let mut next = move |below: usize| {
        random = random.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (random >> 8) as usize % below
    };
    let mut names: Vec<char> = Vec::new();
    for _ in 0..60 {
        for _ in 0..=next(4) {
            let c = char::from(b'a' + next(12) as u8);
            match names.iter().position(|&n| n == c) {
                Some(i) if next(2) == 0 => _ = names.remove(i),
                Some(i) => {
                    let to = next(names.len());
                    names.swap(i, to);
                }
                None => names.insert(next(names.len() + 1), c),
            }
        }
        let names: String = names.iter().collect();
        s.set(&names);
        assert_eq!(s.rows(), names);
        let rows: String = (names.chars().enumerate())
            .map(|(i, c)| format!("<li data-key={c}><input value=''>{}. {c} 1</li>", i + 1))
            .collect();
        assert_fresh(
            &mut s.doc,
            &format!("<ul id=shop><li>first</li>{rows}<li>last</li></ul>"),
        );
    }
    assert_eq!(s.model.take_problems().len(), 0);
}

#[test]
fn lists_with_keys_next_to_each_other_keep_their_order() {
    let html = "{{for a in shop key a.name}}<p>1</p>{{/for}}{{for b in more key b.name}}<p>2</p>{{/for}}";
    let mut s = shop("<p></p>", "");
    let mut doc = open(html);
    let more = s.binds.var(items("xy"));
    s.model.data("more", &more);
    let root = doc.tree().root();
    assert!(s.model.bind(&mut s.binds, &mut doc, root).errors.is_empty());
    s.doc = doc;
    for (first, second) in [("ab", "xy"), ("", "yx"), ("ba", "x"), ("cb", ""), ("b", "zx")] {
        more.set(items(second));
        s.set(first);
        assert_eq!(s.rows(), format!("{first}{second}"));
    }
}

#[test]
fn two_records_with_a_key_both_show_and_are_a_problem() {
    let mut s = shop(SHOP, "aba");
    assert_eq!(s.rows(), "aba");
    s.set("baa");
    assert_eq!(s.rows(), "baa");
    let told = s.model.take_problems();
    assert_eq!(told.len(), 1, "{told:?}");
    assert!(
        told[0].message.contains("two records of `shop` have the same key `a`"),
        "{told:?}"
    );
}

#[test]
fn a_key_that_reads_nothing_known_says_so() {
    let mut doc = open("{{for item in shop key itme.name}}<p>{{item.name}}</p>{{/for}}");
    let mut binds = Bindings::new();
    let shop = binds.var(items("a"));
    let model = Model::new(&binds);
    model.data("shop", &shop);
    let root = doc.tree().root();
    let told = model.bind(&mut binds, &mut doc, root).errors;
    let expected = "model.html:1:75: `{{for item in shop key itme.name}}`: the model has no value named `itme`";
    assert_eq!(told.iter().map(|e| &*e.message).collect::<Vec<_>>(), [expected]);
}

/// The page still shows what the list had when it was drawn, and a press on it is for the record that was pressed.
#[test]
fn a_press_reaches_the_record_that_was_drawn() {
    let page = |key: &str| {
        format!(
            "{{{{for item, i in shop{key}}}}}<div><button on:activated='{{{{pick(i, item.name, item)}}}}'>x</button></div>{{{{/for}}}}"
        )
    };
    // Presses `b` of `abcd`, and gives what the handler gets when the list has become `now` before it's called.
    let press = |html: &str, now: &str| {
        let mut doc = open(html);
        let (mut binds, got) = (Bindings::new(), Rc::new(RefCell::new(Vec::new())));
        let shop = binds.var(items("abcd"));
        let model = Model::new(&binds);
        model.data("shop", &shop);
        let heard = got.clone();
        model.handler_with("pick", Some(3), move |args| {
            let (row, name) = (args[0].shown(), args[1].shown().to_string());
            assert_eq!(args[2], item(&name, 1.0), "the item is the one its name is from");
            heard.borrow_mut().push(format!("{row} {name}"));
            Ok(())
        });
        let root = doc.tree().root();
        let bound = model.bind(&mut binds, &mut doc, root);
        assert!(bound.errors.is_empty(), "{:?}", bound.errors);
        binds.flush(&mut doc);
        doc.update(viewport());
        for key in [Key::Tab, Key::Tab, Key::Enter] {
            for down in [true, false] {
                let shift = false;
                doc.input(User::FIRST, Input::Nav { key, down, shift });
            }
        }
        shop.set(items(now));
        binds.take_events(&doc, doc.events());
        assert!(model.take_problems().is_empty());
        got.take()
    };
    let keyed = page(" key item.name");
    assert_eq!(press(&keyed, "abcd"), ["1 b"]);
    assert_eq!(press(&keyed, "bcd"), ["0 b"]);
    assert_eq!(press(&keyed, "xyacdb"), ["5 b"]);
    assert_eq!(press(&keyed, "acd"), [""; 0]);
    assert_eq!(press(&keyed, "abbcd"), [""; 0]);
    assert_eq!(press(&keyed, "aabcd"), ["2 b"]);
    assert_eq!(press(&keyed, "a"), [""; 0]);
    assert_eq!(press(&keyed, ""), [""; 0]);
    // Nothing says which record it was here, so it's the one in the same row.
    assert_eq!(press(&page(""), "acd"), ["1 c"]);
}
