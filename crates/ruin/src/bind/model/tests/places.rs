//! `items[0]`, one place in a list, and `items.length`, how many it has.
use super::*;
use crate::bind::Var;
use crate::document::{Event, EventKind};
use std::cell::RefCell;

pub(super) fn stack(name: &str, count: f64) -> Data {
    Data::map([("name", Data::from(name)), ("count", Data::Num(count))])
}

pub(super) fn live(markup: &str, items: Data) -> (Document, Bindings, Model, Var<Data>) {
    let mut doc = open(markup);
    doc.set_event_log(true);
    let mut binds = Bindings::new();
    let items = binds.var(items);
    let model = Model::new(&binds);
    model.data("items", &items);
    bind(&model, &mut binds, &mut doc);
    (doc, binds, model, items)
}

#[test]
fn a_place_in_a_list_follows_whats_there() {
    let (mut doc, mut binds, model, items) = live(
        "<p class:many='{{items.length > 1}}'>{{items[0].name}} of {{items.length}}, then {{items[1].name ?? 'none'}}</p>",
        Data::List(vec![stack("axe", 1.0)]),
    );
    assert_fresh(&mut doc, "<p>axe of 1, then none</p>");
    for (now, shown) in [
        (
            vec![stack("bow", 1.0), stack("axe", 1.0)],
            "<p class=many>bow of 2, then axe</p>",
        ),
        (vec![], "<p> of 0, then none</p>"),
        (vec![stack("cap", 1.0)], "<p>cap of 1, then none</p>"),
    ] {
        items.set(Data::List(now));
        binds.flush(&mut doc);
        assert_fresh(&mut doc, shown);
    }
    assert!(model.take_problems().is_empty());
}

#[test]
fn lists_in_records_and_in_lists_have_places_too() {
    let hero = |name: &str, bag: &[&str]| {
        Data::map([
            ("name", Data::from(name)),
            ("bag", Data::List(bag.iter().map(|i| stack(i, 1.0)).collect())),
        ])
    };
    let (mut doc, mut binds, _model, items) = live(
        "<p>{{items[1].bag[0].name}} {{items[1].bag.length}}</p>\
         {{for item in items[0].bag}}<a>{{item.name}}</a>{{else}}<s>empty</s>{{/for}}\
         {{for hero in items}}<u>{{hero.bag.length}} {{hero.bag[0].name ?? '-'}}</u>{{/for}}",
        Data::List(vec![hero("Ada", &["axe", "bow"]), hero("Bo", &["cap"])]),
    );
    assert_fresh(&mut doc, "<p>cap 1</p><a>axe</a><a>bow</a><u>2 axe</u><u>1 cap</u>");
    items.set(Data::List(vec![hero("Ada", &[]), hero("Bo", &["orb", "cap"])]));
    binds.flush(&mut doc);
    assert_fresh(&mut doc, "<p>orb 2</p><s>empty</s><u>0 -</u><u>2 orb</u>");
}

#[test]
fn a_record_may_have_a_length_of_its_own() {
    let rope = Data::map([("length", Data::Num(12.0)), ("name", Data::from("rope"))]);
    let (mut doc, ..) = live("<p>{{items.length}}</p>", rope);
    assert_fresh(&mut doc, "<p>12</p>");
}

#[test]
fn a_programs_own_list_has_places() {
    let mut doc = open("<p class:done='{{tasks[1].done}}'>{{tasks[1].title}} {{tasks.length}} {{names[0]}}</p>");
    let mut binds = Bindings::new();
    let tasks = binds.var(vec![task("Wash", false), task("Cook", true)]);
    let names = binds.var(vec!["Ada"]);
    let model = Model::new(&binds);
    model.list("tasks", &tasks).list("names", &names);
    bind(&model, &mut binds, &mut doc);
    assert_fresh(&mut doc, "<p class=done>Cook 2 Ada</p>");
    tasks.update(|t| t.truncate(1));
    binds.flush(&mut doc);
    assert_fresh(&mut doc, "<p> 1 Ada</p>");
    tasks.update(|t| t.push(task("Eat", false)));
    binds.flush(&mut doc);
    assert_fresh(&mut doc, "<p>Eat 2 Ada</p>");
}

#[test]
fn a_component_is_given_one_place() {
    let (mut doc, mut binds, model, items) = live(
        "<template name='item-card'><p>{{item.name}} x{{item.count}}</p></template>\
         <template name='item-bag'><p>{{all.length}}: {{all[0].name}}</p></template>\
         <item-card item='{{items[1]}}'/><item-bag all='{{items}}'/>",
        Data::List(vec![stack("axe", 1.0), stack("bow", 2.0)]),
    );
    let shown = |doc: &mut Document| {
        doc.update(viewport());
        doc.text_content(doc.tree().root())
    };
    assert!(shown(&mut doc).ends_with("bow x22: axe"), "{}", shown(&mut doc));
    items.set(Data::List(vec![stack("orb", 1.0), stack("cap", 4.0)]));
    binds.flush(&mut doc);
    assert!(shown(&mut doc).ends_with("cap x42: orb"), "{}", shown(&mut doc));
    assert!(model.take_problems().is_empty());

    items.set(Data::List(vec![
        Data::map([("nom", Data::from("orb"))]),
        stack("cap", 4.0),
    ]));
    binds.flush(&mut doc);
    let problems = model.take_problems();
    assert!(
        problems.len() == 1 && problems[0].message.contains("all[0].name"),
        "{problems:?}"
    );
}

#[test]
fn whats_typed_is_written_to_its_place() {
    let (mut doc, mut binds, _model, items) = live(
        "<input id='n' value='{{items[1].count}}'><p id='p'>{{items[1].count}}</p>",
        Data::List(vec![stack("axe", 1.0), stack("bow", 2.0)]),
    );
    edits::retype(&mut doc, &mut binds, "n", "7");
    assert_eq!(items.peek().at("1.count").unwrap().shown().to_string(), "7");
    assert_eq!(items.peek().at("0.count").unwrap().shown().to_string(), "1");
    let p = doc.element_by_id("p").unwrap();
    assert_eq!(doc.text_content(p), "7");
}

#[test]
fn a_handler_is_given_the_lists_own_item() {
    let mut doc = open(
        "<button id='a' on:activated='{{drop(items[1])}}'></button><button id='b' on:activated='{{drop(items[1].name)}}'></button>",
    );
    let mut binds = Bindings::new();
    let model = Model::new(&binds);
    model.data(
        "items",
        &binds.var(Data::List(vec![stack("axe", 1.0), stack("bow", 2.0)])),
    );
    let origins = model.origins();
    let seen = Rc::new(RefCell::new(vec![]));
    let log = seen.clone();
    model.handler("drop", move |_: Data| {
        let from = origins.borrow()[0].clone().unwrap();
        log.borrow_mut()
            .push((from.name.to_string(), from.row, format!("{:?}", from.part)));
    });
    bind(&model, &mut binds, &mut doc);
    for id in ["a", "b"] {
        let node = doc.element_by_id(id).unwrap();
        binds.take_events(&doc, &[Event::new(User::FIRST, node, EventKind::Activated)]);
    }
    binds.flush(&mut doc);
    let seen = seen.borrow();
    assert_eq!(
        (seen[0].0.as_str(), seen[0].1, seen[0].2.as_str()),
        ("items", 1, "Item")
    );
    assert_eq!((seen[1].1, seen[1].2.as_str()), (1, "Field(\"name\")"));
}

#[test]
fn what_has_no_places_says_so() {
    for (markup, why) in [
        ("{{items[i]}}", "a place in a list is a whole number, as in `items[0]`"),
        ("{{items[1}}", "a place in a list is a whole number, as in `items[0]`"),
        ("{{items[-1]}}", "a place in a list is a whole number, as in `items[0]`"),
        ("{{items.name}}", "or one of them with `items[0].name`"),
        ("{{who[0]}}", "`who` isn't a list"),
        ("{{score[0]}}", "`score` is a value, with no fields"),
        (
            "{{tasks[0].a.b}}",
            "`tasks[0].a.b`: a field's own fields are read of a list",
        ),
    ] {
        let mut doc = open(&format!("<p>{markup}</p>"));
        let mut binds = Bindings::new();
        let model = Model::new(&binds);
        model
            .data("items", &binds.var(Data::List(vec![])))
            .data("who", &binds.var(stack("axe", 1.0)))
            .value("score", &binds.var(5u32))
            .list("tasks", &binds.var(vec![task("Wash", false)]));
        let root = doc.tree().root();
        let errors = model.bind(&mut binds, &mut doc, root).errors;
        assert!(
            errors.len() == 1 && errors[0].message.contains(why),
            "{markup}: {errors:?}"
        );
    }
}
