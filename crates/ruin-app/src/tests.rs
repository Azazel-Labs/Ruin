use std::collections::HashMap;
use std::sync::Arc;

use crate::{Argument, Function, Origin, Page, PageError, Taken, Value};

fn number(value: f64) -> Value {
    Value::Number { value }
}

fn text(value: &str) -> Value {
    Value::Text { value: value.into() }
}

struct Money;

impl Function for Money {
    fn call(&self, arguments: Vec<Argument>) -> Result<Value, PageError> {
        match arguments[..] {
            [
                Argument {
                    value: Value::Number { value },
                    ..
                },
            ] if value >= 0.0 => Ok(text(&format!("{value} g"))),
            _ => Err(PageError::App {
                reason: "a debt".into(),
            }),
        }
    }
}

fn shop() -> Arc<Page> {
    let page = Page::from_html(
        r#"<p id="gold">{{money(gold)}}</p>
        <div id="list">{{for item, i in shop}}<button id="{{item.name}}" on:activated="{{buy(i)}}">{{item.name}}</button>{{/for}}</div>
        <input id="name" value="{{name}}">"#,
    );
    let item = |name: &str| Value::Record {
        fields: HashMap::from([("name".into(), text(name)), ("price".into(), number(4.0))]),
    };
    let items = vec![item("lamp"), item("map")];
    page.set("gold", number(25.0)).unwrap();
    page.set("name", text("Ada")).unwrap();
    page.set("shop", Value::List { items }).unwrap();
    page.set_function("money", Some(1), Arc::new(Money)).unwrap();
    page.set_handler("buy", None).unwrap();
    page.update(300, 200, 1.0).unwrap();
    page
}

#[test]
fn a_page_shows_values_and_says_what_was_pressed() {
    let page = shop();
    assert_eq!(page.diagnostics().unwrap(), "");
    assert_eq!(page.text("gold").unwrap(), "25 g");
    assert_eq!(page.text("list").unwrap(), "lampmap");
    assert!(page.click("map").unwrap());
    let taken = page.take().unwrap();
    assert_eq!(taken.changed, HashMap::new());
    assert_eq!(taken.calls.len(), 1);
    assert_eq!(taken.calls[0].name, "buy");
    let origin = Origin::Row {
        list: "shop".into(),
        row: 1,
        key: vec![],
    };
    let pressed = Argument {
        value: number(1.0),
        origin: Some(origin),
    };
    assert_eq!(taken.calls[0].arguments, [pressed]);
    assert_eq!(page.take().unwrap().calls.len(), 0);
    page.set("shop", Value::List { items: vec![] }).unwrap();
    assert!(page.update(300, 200, 1.0).unwrap());
    assert!(!page.update(300, 200, 1.0).unwrap());
    assert_eq!(page.text("list").unwrap(), "");
    assert_eq!(page.take().unwrap(), Taken::default());
}

#[test]
fn a_call_says_where_its_arguments_are_from() {
    let page = Page::from_html(
        r#"<button id="all" on:activated="{{tell(hero, hero.name, 1 + 1)}}">All</button>
        {{for it in shop}}<button id="one" on:activated="{{tell(it, it.maker.name)}}">One</button>{{/for}}
        {{for it, i in shop key it.name + '/' + it.maker.name}}<button id="two" on:activated="{{tell(i)}}">Two</button>{{/for}}
        {{for it, i in shop key it}}<button id="three" on:activated="{{tell(i)}}">Three</button>{{/for}}"#,
    );
    let named = |name: &str, more: Option<Value>| Value::Record {
        fields: HashMap::from_iter(
            [("name".into(), text(name))]
                .into_iter()
                .chain(more.map(|m| ("maker".into(), m))),
        ),
    };
    page.set("hero", named("Ada", None)).unwrap();
    let items = vec![named("lamp", Some(named("Bo", None)))];
    page.set("shop", Value::List { items }).unwrap();
    page.set_handler("tell", None).unwrap();
    page.update(300, 200, 1.0).unwrap();
    page.click("all").unwrap();
    page.click("one").unwrap();
    page.click("two").unwrap();
    page.click("three").unwrap();
    let calls = page.take().unwrap().calls;
    let origins = |i: usize| -> Vec<_> { calls[i].arguments.iter().map(|a| a.origin.clone()).collect() };
    let value = |field: Option<&str>| Origin::Value {
        name: "hero".into(),
        field: field.map(str::to_owned),
    };
    assert_eq!(origins(0), [Some(value(None)), Some(value(Some("name"))), None]);
    let item = |field: Option<&str>| Origin::Item {
        list: "shop".into(),
        row: 0,
        field: field.map(str::to_owned),
        key: vec![],
    };
    assert_eq!(origins(1), [Some(item(None)), Some(item(Some("maker.name")))]);
    // What tells the items apart.
    let row = |key: &[&str]| Origin::Row {
        list: "shop".into(),
        row: 0,
        key: key.iter().map(|k| k.to_string()).collect(),
    };
    assert_eq!(origins(2), [Some(row(&["name", "maker.name"]))]);
    assert_eq!(origins(3), [Some(row(&[""]))]);
}

#[test]
fn what_is_typed_is_taken_once() {
    let page = shop();
    page.click("name").unwrap();
    page.key("End", true, "End", false, false, false, false, false).unwrap();
    assert!(page.type_text("!").unwrap());
    let typed = HashMap::from([("name".to_owned(), text("Ada!"))]);
    assert_eq!(page.take().unwrap().changed, typed);
    assert_eq!(page.take().unwrap().changed, HashMap::new());
}

/// An app that has objects of its own sets what was typed there, so it's told which part of a value that is.
#[test]
fn what_is_typed_in_a_part_says_where() {
    let page = Page::from_html(
        r#"{{for item in bag key item.id}}<input id="{{'i' + item.id}}" type="number" value="{{item.count}}">{{/for}}
        {{for n, i in names}}<input id="{{'n' + i}}" value="{{n}}">{{/for}}<input id="h" value="{{hero.maker.name}}">"#,
    );
    let record = |fields: Vec<(&str, Value)>| Value::Record {
        fields: fields.into_iter().map(|(name, v)| (name.to_owned(), v)).collect(),
    };
    let item = |id: f64, count: f64| record(vec![("id", number(id)), ("count", number(count))]);
    let bag = |items| Value::List { items };
    page.set("bag", bag(vec![item(1.0, 2.0), item(2.0, 3.0)])).unwrap();
    page.set("names", bag(vec![text("Ada"), text("Bo")])).unwrap();
    page.set("hero", record(vec![("maker", record(vec![("name", text("Cy"))]))]))
        .unwrap();
    page.update(300, 200, 1.0).unwrap();
    for (id, typed) in [("i2", "0"), ("n1", "b"), ("h", "d")] {
        page.click(id).unwrap();
        page.key("End", true, "End", false, false, false, false, false).unwrap();
        assert!(page.type_text(typed).unwrap());
    }
    // The app gives another list before it asks.
    page.set("bag", bag(vec![item(2.0, 3.0)])).unwrap();
    let taken = page.take().unwrap();
    let at = |list: &str, field: Option<&str>, key: &[&str]| Origin::Item {
        list: list.into(),
        row: 1,
        field: field.map(str::to_owned),
        key: key.iter().map(|k| k.to_string()).collect(),
    };
    let maker = Origin::Value {
        name: "hero".into(),
        field: Some("maker.name".into()),
    };
    let edits: Vec<_> = taken.edits.into_iter().map(|e| (e.origin, e.value)).collect();
    let expected = [
        (at("bag", Some("count"), &["id"]), number(30.0)),
        (at("names", None, &[]), text("Bob")),
        (maker, text("Cyd")),
    ];
    assert_eq!(edits, expected);
    assert_eq!(taken.changed["bag"], bag(vec![item(1.0, 2.0), item(2.0, 30.0)]));
    assert_eq!(page.take().unwrap(), Default::default());
}

/// An app may change a list after a press and before it asks what was pressed: that's of the list that was shown.
#[test]
fn a_press_is_of_the_list_that_was_shown() {
    let page = Page::from_html(
        r#"{{for item, i in shop key item}}<button id="{{item}}" on:activated="{{buy(item, i)}}">{{item}}</button>{{/for}}
        <input id="name" value="{{name}}">"#,
    );
    let shop = |items: &[&str]| Value::List {
        items: items.iter().map(|i| text(i)).collect(),
    };
    page.set_handler("buy", Some(2)).unwrap();
    page.set("shop", shop(&["lamp", "map"])).unwrap();
    page.set("name", text("Ada")).unwrap();
    page.update(300, 200, 1.0).unwrap();
    page.click("map").unwrap();
    page.click("name").unwrap();
    page.key("End", true, "End", false, false, false, false, false).unwrap();
    assert!(page.type_text("!").unwrap());
    page.set("shop", shop(&["rope"])).unwrap();
    // What the user typed counts, as it does without a list.
    page.set("name", text("Bo")).unwrap();
    let taken = page.take().unwrap();
    let given: Vec<_> = taken.calls[0].arguments.iter().map(|a| a.value.clone()).collect();
    assert_eq!((taken.calls.len(), given), (1, vec![text("map"), number(1.0)]));
    assert_eq!(taken.changed, HashMap::from([("name".to_owned(), text("Ada!"))]));
    page.update(300, 200, 1.0).unwrap();
    page.click("rope").unwrap();
    assert_eq!(page.take().unwrap().calls.len(), 1);
}

#[test]
fn an_element_can_be_kept_and_is_found_again() {
    let page = Page::from_html(
        r#"<ul id="shop">{{for item in shop key item}}<li>{{item}}</li>{{/for}}</ul>
        <p id="note" class="quiet">Closed</p><input id="name" value="Ada"><input id="gift" type="checkbox">"#,
    );
    let shop = |items: &[&str]| Value::List {
        items: items.iter().map(|i| text(i)).collect(),
    };
    page.set("shop", shop(&["lamp", "map"])).unwrap();
    let map = page.clone().row("shop", "map");
    assert!(!map.exists().unwrap());
    page.update(300, 200, 1.0).unwrap();
    assert_eq!(map.text().unwrap(), "map");
    let top = map.rect().unwrap().y;
    // It's the same row wherever it goes, and another when it comes back.
    page.set("shop", shop(&["map", "rope", "lamp"])).unwrap();
    page.update(300, 200, 1.0).unwrap();
    assert_eq!(map.text().unwrap(), "map");
    assert!(map.rect().unwrap().y < top);
    page.set("shop", shop(&["lamp"])).unwrap();
    page.update(300, 200, 1.0).unwrap();
    let gone = map.text().unwrap_err();
    assert!(matches!(&gone, PageError::NoRow { list, key } if list == "shop" && key == "map"));
    page.set("shop", shop(&["map"])).unwrap();
    page.update(300, 200, 1.0).unwrap();
    assert_eq!(map.text().unwrap(), "map");

    let note = page.clone().element("note");
    assert!(note.set_text("Open").unwrap());
    assert!(!note.set_text("Open").unwrap());
    note.append_html("<b id=hours> till 9</b>").unwrap();
    assert_eq!(page.text("note").unwrap(), "Open till 9");
    page.clone().element("hours").remove().unwrap();
    assert_eq!(page.text("note").unwrap(), "Open");
    assert!(note.has_class("quiet").unwrap());
    assert!(note.set_class("quiet", false).unwrap());
    assert!(!note.has_class("quiet").unwrap());
    assert!(note.set_attribute("title", Some("Hours".into())).unwrap());
    assert_eq!(note.attribute("title").unwrap().as_deref(), Some("Hours"));
    assert!(note.set_attribute("title", None).unwrap());
    assert_eq!(note.attribute("title").unwrap(), None);
    assert!(note.set_style("width", Some("50px".into())).unwrap());
    page.update(300, 200, 2.0).unwrap();
    assert_eq!(note.rect().unwrap().width, 100.0);
    let wrong = note.set_style("widht", Some("50px".into())).unwrap_err();
    assert!(
        wrong.to_string().contains("note") && wrong.to_string().contains("widht"),
        "{wrong}"
    );

    let name = page.clone().element("name");
    assert_eq!(name.value().unwrap().as_deref(), Some("Ada"));
    assert!(name.set_value("Bo").unwrap());
    assert!(name.focus().unwrap());
    assert!(name.is_focused().unwrap());
    assert!(page.type_text("b").unwrap());
    assert!(name.value().unwrap().is_some_and(|v| v.len() == 3));
    let gift = page.clone().element("gift");
    assert!(gift.click().unwrap());
    assert_eq!(gift.checked().unwrap(), Some(true));
    assert!(gift.set_checked(false).unwrap());
    assert_eq!((gift.checked().unwrap(), note.checked().unwrap()), (Some(false), None));
    assert!(note.set_checked(true).unwrap_err().to_string().contains("note"));
    assert!(!page.element("nowhere").exists().unwrap());
}

#[test]
fn what_goes_wrong_is_an_error_that_says_why() {
    let page = shop();
    let said = |e: PageError| e.to_string();
    assert!(said(page.set("late", Value::Nothing).unwrap_err()).contains("`late`"));
    assert!(said(page.text("nowhere").unwrap_err()).contains("nowhere"));
    assert!(said(Page::open("nowhere.html").unwrap_err()).contains("nowhere.html"));
    assert!(said(Page::from_html("<p>").draw().unwrap_err()).contains("update"));
    page.set("gold", number(-1.0)).unwrap();
    page.flush().unwrap();
    assert!(page.problems().unwrap().contains("a debt"));
    let unnamed = Page::from_html("<p>{{gold}}</p>");
    assert!(matches!(unnamed.update(9, 9, 1.0), Err(PageError::Markup { .. })));
}

#[test]
fn a_page_stays_on_its_thread_and_is_dropped_there() {
    let page = shop();
    let id = page.id;
    let other = std::thread::spawn(move || page.text("gold").unwrap_err());
    assert!(other.join().unwrap().to_string().contains("thread"));
    // The other thread let go of it, and this one drops it when it next uses a page.
    let next = shop();
    next.text("gold").unwrap();
    assert!(crate::page::with(id, |_| Ok(())).is_err());
}

#[test]
fn a_page_is_drawn_at_its_scale() {
    let page = Page::from_html("<html style='background:#f00'></html>");
    page.update(8, 4, 2.0).unwrap();
    let image = page.draw().unwrap();
    assert_eq!((image.width, image.height), (8, 4));
    assert_eq!(image.pixels, [255, 0, 0, 255].repeat(32));
}

/// What's in a list that's in a list is known by the way to it, and by each list's key.
#[test]
fn a_list_in_a_list_says_the_way_to_what_was_typed_and_pressed() {
    let page = Page::from_html(
        r#"{{for h in heroes key h.name}}{{for i, row in h.bag key i.name}}<input id="{{i.name}}" type="number" value="{{i.count}}">
        <button id="{{'b' + i.name}}" on:activated="{{drop(i, row)}}">Drop</button>{{/for}}{{/for}}"#,
    );
    let stack = |name: &str, count: f64| Value::Record {
        fields: HashMap::from([("name".into(), text(name)), ("count".into(), number(count))]),
    };
    let hero = |name: &str, items: Vec<Value>| Value::Record {
        fields: HashMap::from([("name".into(), text(name)), ("bag".into(), Value::List { items })]),
    };
    let heroes = vec![
        hero("Ada", vec![stack("bow", 2.0), stack("axe", 1.0)]),
        hero("Bo", vec![]),
    ];
    page.set("heroes", Value::List { items: heroes }).unwrap();
    page.set_handler("drop", None).unwrap();
    page.update(300, 200, 1.0).unwrap();
    page.click("baxe").unwrap();
    page.click("axe").unwrap();
    page.key("End", true, "End", false, false, false, false, false).unwrap();
    assert!(page.type_text("7").unwrap());
    let taken = page.take().unwrap();
    let at = |path: &str, number: bool| Origin::Inner {
        name: "heroes".into(),
        path: path.into(),
        keys: vec![vec!["name".into()], vec!["name".into()]],
        number,
    };
    let given: Vec<_> = taken.calls[0].arguments.iter().map(|a| a.origin.clone()).collect();
    assert_eq!(given, [Some(at("0.bag.1", false)), Some(at("0.bag.1", true))]);
    let edits: Vec<_> = taken.edits.into_iter().map(|e| (e.origin, e.value)).collect();
    assert_eq!(edits, [(at("0.bag.1.count", false), number(17.0))]);
}
