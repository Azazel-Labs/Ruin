//! `{{let total = item.price * item.count}}`, a name for what markup works out.
use super::super::blocks::NAMED;
use super::places::{live, stack};
use super::*;
use crate::document::{Event, EventKind};
use std::cell::RefCell;

fn problem(markup: &str) -> String {
    let mut doc = open(markup);
    let mut binds = Bindings::new();
    let model = Model::new(&binds);
    model
        .data("items", &binds.var(Data::List(vec![stack("axe", 1.0)])))
        .value("price", &binds.var(5u32));
    let root = doc.tree().root();
    let errors = model.bind(&mut binds, &mut doc, root).errors;
    assert_eq!(errors.len(), 1, "{markup}: {errors:?}");
    errors[0].message.clone()
}

#[test]
fn a_name_in_a_row_follows_its_item() {
    let (mut doc, mut binds, model, items) = live(
        "{{for item in items key item.name}}{{let twice = item.count * 2}}{{let many = twice > 3}}\
         <p class:many='{{many}}'>{{item.name}} {{twice}}{{if many}}<a>{{twice + 1}}</a>{{/if}}</p>{{/for}}",
        Data::List(vec![stack("axe", 1.0), stack("bow", 2.0)]),
    );
    assert_fresh(
        &mut doc,
        "<p data-key=axe>axe 2</p><p class=many data-key=bow>bow 4<a>5</a></p>",
    );
    items.set(Data::List(vec![stack("bow", 1.0), stack("axe", 3.0)]));
    binds.flush(&mut doc);
    assert_fresh(
        &mut doc,
        "<p data-key=bow>bow 2</p><p class=many data-key=axe>axe 6<a>7</a></p>",
    );
    assert!(model.take_problems().is_empty());
}

/// What follows a `{{let}}` on the page itself is still what it was: no copy, so a handle to it works.
#[test]
fn a_name_on_the_page_keeps_the_elements_after_it() {
    let mut doc = open(
        "<p id=before>{{items.length}}</p>{{let first = items[0]}}<p id=p>{{first.name}}</p><a>{{first.count}}</a>",
    );
    let p = doc.element_by_id("p").unwrap();
    let mut binds = Bindings::new();
    let items = binds.var(Data::List(vec![stack("axe", 1.0)]));
    let model = Model::new(&binds);
    model.data("items", &items);
    bind(&model, &mut binds, &mut doc);
    assert_eq!(doc.element_by_id("p"), Some(p));
    assert_fresh(&mut doc, "<p id=before>1</p><p id=p>axe</p><a>1</a>");
    items.set(Data::List(vec![stack("bow", 2.0), stack("axe", 1.0)]));
    binds.flush(&mut doc);
    assert_fresh(&mut doc, "<p id=before>2</p><p id=p>bow</p><a>2</a>");
}

/// A name lasts to the end of the element or block it's in. One inside hides one from outside, or the page's own.
#[test]
fn a_name_lasts_as_long_as_what_its_in() {
    let (mut doc, ..) = live(
        "{{let n = items.length}}<p>{{n}} {{let m = n + 1}}{{m}}</p>\
         <p>{{let n = 'in'}}{{n}}</p>\
         {{if n > 1}}{{let n = n * 10}}<a>{{n}}</a>{{else}}<s>{{n}}</s>{{/if}}\
         {{for n in items}}<u>{{n.name}}</u>{{/for}}<p>{{n}}{{let items = 'own'}} {{items}}</p>",
        Data::List(vec![stack("axe", 1.0), stack("bow", 2.0)]),
    );
    assert_fresh(&mut doc, "<p>2 3</p><p>in</p><a>20</a><u>axe</u><u>bow</u><p>2 own</p>");
    let why = problem("<p>{{let n = price}}</p><p>{{n}}</p>");
    assert!(why.contains('n') && why.contains("`{{n}}`"), "{why}");
}

/// A name for an item is that item: its own field is typed in, and a handler is given its row.
#[test]
fn a_name_for_an_item_is_the_item() {
    let mut doc = open(
        "{{let second = items[1]}}<input id='n' value='{{second.count}}'>\
         {{for item in items}}{{let it = item}}<button id='{{it.name}}' on:activated='{{drop(it)}}'></button>{{/for}}\
         <p id='p'>{{let all = items}}{{for i in all}}{{i.name}}{{i.count}} {{/for}}</p>",
    );
    doc.set_event_log(true);
    let mut binds = Bindings::new();
    let items = binds.var(Data::List(vec![stack("axe", 1.0), stack("bow", 2.0)]));
    let model = Model::new(&binds);
    model.data("items", &items);
    let (origins, seen) = (model.origins(), Rc::new(RefCell::new(vec![])));
    let log = seen.clone();
    model.handler("drop", move |_: Data| {
        let from = origins.borrow()[0].clone().unwrap();
        log.borrow_mut()
            .push(format!("{} {} {:?}", from.name, from.row, from.part));
    });
    bind(&model, &mut binds, &mut doc);
    edits::retype(&mut doc, &mut binds, "n", "7");
    assert_eq!(items.peek().at("1.count").unwrap().shown().to_string(), "7");
    let p = doc.element_by_id("p").unwrap();
    assert_eq!(doc.text_content(p), "axe1 bow7 ");
    let bow = doc.element_by_id("bow").unwrap();
    binds.take_events(&doc, &[Event::new(User::FIRST, bow, EventKind::Activated)]);
    binds.flush(&mut doc);
    assert_eq!(*seen.borrow(), ["items 1 Item"]);
}

#[test]
fn a_component_names_what_it_works_out() {
    let (mut doc, mut binds, model, items) = live(
        "<template name='item-row' state='open: false'>{{let total = item.count * item.count}}{{let item = item.name}}\
         <b>{{item}} {{total}}</b><slot>{{let other = extra}}{{other}}</slot></template>\
         {{for i in items}}{{let n = i.count}}<item-row item='{{i}}' extra='{{n}}'><s>{{n}}</s></item-row>{{/for}}",
        Data::List(vec![stack("axe", 1.0), stack("bow", 3.0)]),
    );
    let shown = |doc: &mut Document| {
        doc.update(viewport());
        doc.text_content(doc.tree().root())
    };
    assert!(shown(&mut doc).ends_with("axe 11bow 93"), "{}", shown(&mut doc));
    items.set(Data::List(vec![stack("cap", 4.0)]));
    binds.flush(&mut doc);
    assert!(shown(&mut doc).ends_with("cap 164"), "{}", shown(&mut doc));
    assert!(model.take_problems().is_empty());
}

#[test]
fn a_bad_name_says_what_to_write() {
    for (markup, why) in [
        (
            "<p>{{let total}}</p>",
            "`{{let total}}`: write a name and what it stands for",
        ),
        ("<p>{{let = 5}}</p>", "write a name and what it stands for"),
        ("<p>{{let 2x = 5}}</p>", "write a name and what it stands for"),
        ("<p>{{let x = }}</p>", "write a name and what it stands for"),
        ("<p>{{let x = 1}}{{let x = 2}}</p>", "`x` has been given here already"),
        ("{{let x = 1}}<p></p>{{let x = 2}}", "`x` has been given here already"),
        ("<p>{{let x = prise * 2}}</p>", "`{{let x = prise * 2}}`: "),
        (
            "<p class='{{let x = 1}}'></p>",
            "goes between elements, before what reads the name",
        ),
    ] {
        let said = problem(markup);
        assert!(said.contains(why), "{markup}: {said}");
    }
}

#[test]
fn names_of_names_cannot_grow_without_limit() {
    let mut page = String::from("{{let a0 = price + price}}");
    for i in 0..40 {
        page += &format!("{{{{let a{} = a{i} + a{i}}}}}", i + 1);
    }
    let said = problem(&page);
    assert!(said.contains("too large") || said.contains("too deep"), "{said}");
}

/// `let` alone is a name like any other.
#[test]
fn let_is_still_a_name() {
    let mut doc = open("<p>{{let}}</p>");
    let mut binds = Bindings::new();
    let model = Model::new(&binds);
    model.value("let", &binds.var(5u32));
    bind(&model, &mut binds, &mut doc);
    assert_fresh(&mut doc, "<p>5</p>");
}

/// And so are the sums that start with it.
#[test]
fn let_can_be_reckoned_with() {
    let mut doc = open(
        "<p title='{{let * 2}}'>{{let + 1}} {{let - 1}} {{let == 5}} {{let ? 'y' : 'n'}} {{let ?? 0}} {{let > 9 || let < 9}}</p>\
         {{let let = let + 2}}<a>{{let % 4}}</a>",
    );
    let mut binds = Bindings::new();
    let model = Model::new(&binds);
    model.value("let", &binds.var(5u32));
    bind(&model, &mut binds, &mut doc);
    assert_fresh(&mut doc, "<p title=10>6 4 true y 5 true</p><a>3</a>");
}

/// Every block finds the names around it where they are: none copies them for its own.
#[test]
fn a_block_copies_no_names_from_around_it() {
    let blocks: [fn(usize) -> String; 4] = [
        |i| format!("<p>{{{{let b = a{i}}}}}{{{{b}}}}</p>"),
        |i| format!("{{{{for item in items}}}}<p>{{{{a{i}}}}}{{{{item.name}}}}</p>{{{{/for}}}}"),
        |i| format!("<my-row><p>{{{{let b = a{i}}}}}{{{{b}}}}</p></my-row>"),
        |i| format!("<my-button on:press='{{{{go($event, a{i})}}}}'></my-button>"),
    ];
    for block in blocks {
        let named = |many: usize| {
            let mut page = String::from(
                "<template name=my-row state='open: true'><div><slot></slot></div></template>\
                 <template name=my-button><button on:clicked='{{emit(\"press\", 1)}}'></button></template>",
            );
            (0..many).for_each(|i| page += &format!("{{{{let a{i} = price + {i}}}}}{}", block(i)));
            let mut doc = open(&page);
            let mut binds = Bindings::new();
            let model = Model::new(&binds);
            model
                .data("items", &binds.var(Data::List(vec![stack("axe", 1.0)])))
                .value("price", &binds.var(5u32));
            model.handler("go", |_: Data, _: f64| {});
            let before = NAMED.get();
            bind(&model, &mut binds, &mut doc);
            NAMED.get() - before
        };
        let (few, many) = (named(20), named(40));
        assert!(few >= 40 && many <= 2 * few, "{few}, then {many}: {}", block(0));
    }
}

/// A name isn't there for what comes before it, which is read again when what it shows comes back.
#[test]
fn a_name_is_for_what_follows_it() {
    let (mut doc, mut binds, _, items) = live(
        "<section>{{let a = 'one'}}{{let all = items}}{{for x in all}}<p>{{a}} {{items.length}}</p>{{/for}}\
         {{let items = 'two'}}{{for x in all}}<b>{{a}} {{items}}</b>{{/for}}</section>",
        Data::List(vec![stack("axe", 1.0)]),
    );
    let page = "<section><p>one 1</p><b>one two</b></section>";
    assert_fresh(&mut doc, page);
    items.set(Data::List(vec![]));
    binds.flush(&mut doc);
    assert_fresh(&mut doc, "<section></section>");
    items.set(Data::List(vec![stack("bow", 1.0)]));
    binds.flush(&mut doc);
    assert_fresh(&mut doc, page);
}

/// What a name stands for is what it meant where it was given, whatever an inner list calls its own items.
#[test]
fn a_name_keeps_what_it_meant_where_it_was_given() {
    let hero = |name: &str, bag: &[&str]| {
        Data::map([
            ("name", Data::from(name)),
            ("bag", Data::List(bag.iter().map(|i| stack(i, 1.0)).collect())),
        ])
    };
    let (mut doc, mut binds, model, items) = live(
        "{{let first = items[0].name}}\
         {{for item, i in items}}{{let owner = item}}{{let at = i}}{{let item = item.name}}\
         {{for item, i in owner.bag}}<p>{{first}} {{owner.name}} {{at}} {{item.name}} {{i}}</p>{{/for}}<s>{{item}}</s>{{/for}}\
         {{for items in items}}<b>{{first}} {{items.name}}</b>{{/for}}",
        Data::List(vec![hero("Ada", &["axe"]), hero("Bo", &["cap", "orb"])]),
    );
    assert_fresh(
        &mut doc,
        "<p>Ada Ada 0 axe 0</p><s>Ada</s><p>Ada Bo 1 cap 0</p><p>Ada Bo 1 orb 1</p><s>Bo</s><b>Ada Ada</b><b>Ada Bo</b>",
    );
    items.set(Data::List(vec![hero("Cy", &["bow"])]));
    binds.flush(&mut doc);
    assert_fresh(&mut doc, "<p>Cy Cy 0 bow 0</p><s>Cy</s><b>Cy Cy</b>");
    assert!(model.take_problems().is_empty());
}
