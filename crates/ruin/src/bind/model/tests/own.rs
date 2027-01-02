//! A component's own values: `<template name="fold-out" state="open: false">`.
use super::*;
use crate::bind::ComponentLibrary;
use crate::{Event, EventKind, NodeId};

/// The `nth` element `name` in `main`.
fn find(doc: &Document, name: &str, nth: usize) -> NodeId {
    doc.tree()
        .descendants(doc.element_by_id("main").unwrap())
        .filter(|&n| doc.tag_name(n) == Some(name))
        .nth(nth)
        .unwrap()
}

fn press(binds: &mut Bindings, doc: &mut Document, nth: usize) {
    let button = find(doc, "button", nth);
    binds.take_events(doc, &[Event::new(User::FIRST, button, EventKind::Activated)]);
    binds.flush(doc);
}

fn text(doc: &Document) -> String {
    doc.text_content(doc.element_by_id("main").unwrap())
}

const FOLD: &str = r#"<template name="fold-out" state="open: false"><button on:activated="{{open = !open}}">{{open ? '-' : '+'}}{{title}}</button>{{if open}}<slot></slot>{{/if}}</template>"#;

#[test]
fn each_component_on_the_page_has_its_own_values() {
    let mut doc = open(&format!(
        "{FOLD}<main id='main'><fold-out title='A'>{{{{gold}}}}</fold-out><fold-out title='B'>two</fold-out></main>"
    ));
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let mut binds = Bindings::new();
    let gold = binds.var(5);
    let model = Model::new(&binds);
    model.value("gold", &gold);
    bind(&model, &mut binds, &mut doc);
    assert_eq!(text(&doc), "+A+B");
    press(&mut binds, &mut doc, 0);
    assert_eq!(text(&doc), "-A5+B");
    gold.set(6);
    press(&mut binds, &mut doc, 1);
    assert_eq!(text(&doc), "-A6-Btwo");
    press(&mut binds, &mut doc, 0);
    assert_eq!(text(&doc), "+A-Btwo");
    assert_fresh(
        &mut doc,
        "<main id='main'><fold-out title='A'><button>+A</button></fold-out><fold-out title='B'><button>-B</button>two</fold-out></main>",
    );
    assert_eq!(model.take_problems(), vec![]);
}

#[test]
fn a_row_keeps_its_components_values_where_it_goes_and_a_new_one_starts_again() {
    let mut doc = open(&format!(
        "{FOLD}<main id='main'>{{{{for item in items key item}}}}<fold-out title='{{{{item}}}}'>!</fold-out>{{{{/for}}}}</main>"
    ));
    let mut binds = Bindings::new();
    let items = binds.var(vec!["a", "b", "c"]);
    let model = Model::new(&binds);
    model.list("items", &items);
    bind(&model, &mut binds, &mut doc);
    press(&mut binds, &mut doc, 1);
    assert_eq!(text(&doc), "+a-b!+c");
    items.set(vec!["c", "b", "a"]);
    binds.flush(&mut doc);
    assert_eq!(text(&doc), "+c-b!+a");
    press(&mut binds, &mut doc, 2);
    assert_eq!(text(&doc), "+c-b!-a!");
    items.set(vec!["a", "c"]);
    binds.flush(&mut doc);
    assert_eq!(text(&doc), "-a!+c");
    items.set(vec!["a", "b"]);
    binds.flush(&mut doc);
    assert_eq!(text(&doc), "-a!+b", "b went, so it starts again");
}

#[test]
fn it_starts_from_an_input_once_and_a_handler_takes_its_steps_in_order() {
    let mut doc = open(
        r#"<template name="x-count" state="n: start, label: 'n; ', last"><button on:activated="{{n = n + step; last = n; emit('changed', n); n = n * 2}}">{{label}}{{n}}/{{last ?? '-'}}</button></template>
           <main id="main"><x-count start="{{first}}" step="{{2}}" on:changed="{{log($event); log(first)}}"/></main>"#,
    );
    let mut binds = Bindings::new();
    let first = binds.var(3);
    let model = Model::new(&binds);
    let seen = Rc::new(RefCell::new(vec![]));
    let log = seen.clone();
    model
        .value("first", &first)
        .handler("log", move |n: f64| log.borrow_mut().push(n));
    bind(&model, &mut binds, &mut doc);
    assert_eq!(text(&doc).trim(), "n; 3/-");
    press(&mut binds, &mut doc, 0);
    assert_eq!(text(&doc).trim(), "n; 10/5");
    assert_eq!(seen.take(), [5., 3.]);
    first.set(100);
    binds.flush(&mut doc);
    assert_eq!(text(&doc).trim(), "n; 10/5", "the start is read once");
    press(&mut binds, &mut doc, 0);
    assert_eq!(seen.take(), [12., 100.]);
}

#[test]
fn controls_write_it_and_it_passes_to_components_inside() {
    let mut doc = open(
        r#"<template name="x-field"><input value="{{text}}"></template>
           <template name="x-search" state="query: '', all: false"><x-field bind:text="{{query}}"/><input type="checkbox" checked="{{all}}"><b>{{query}}{{all ? ' all' : ''}}</b><x-field text="{{query}}"/></template>
           <main id="main"><x-search/><x-search/></main>"#,
    );
    let mut binds = Bindings::new();
    let model = Model::new(&binds);
    bind(&model, &mut binds, &mut doc);
    let fields = |doc: &Document| [0, 1, 2, 3, 4, 5].map(|i| doc.value(find(doc, "input", i)).unwrap_or("").to_owned());
    doc.set_value(find(&doc, "input", 0), "rope");
    let edited = Event::new(User::FIRST, find(&doc, "input", 0), EventKind::Edited);
    binds.take_events(&doc, &[edited]);
    binds.flush(&mut doc);
    assert_eq!(doc.text_content(find(&doc, "b", 0)), "rope");
    let shown = fields(&doc);
    assert_eq!((&*shown[0], &*shown[2], &*shown[3]), ("rope", "rope", ""));
    doc.set_checked(find(&doc, "input", 4), true);
    let edited = Event::new(User::FIRST, find(&doc, "input", 4), EventKind::Edited);
    binds.take_events(&doc, &[edited]);
    binds.flush(&mut doc);
    assert_eq!(doc.text_content(find(&doc, "b", 0)), "rope");
    assert_eq!(doc.text_content(find(&doc, "b", 1)), " all");
    assert_eq!(model.take_problems(), vec![]);
}

#[test]
fn what_is_typed_in_a_row_stays_its_components() {
    let mut doc = open(
        r#"<template name="x-note" state="isOpen: true, note: ''"><button on:activated="{{isOpen = !isOpen}}">{{name}}</button>{{if isOpen}}<input value="{{note}}"><b>{{note}}</b>{{/if}}</template>
           <main id="main">{{for item in items key item}}<x-note name="{{item}}"/>{{/for}}</main>"#,
    );
    let mut binds = Bindings::new();
    let items = binds.var(vec!["a", "b"]);
    let model = Model::new(&binds);
    model.list("items", &items);
    bind(&model, &mut binds, &mut doc);
    binds.flush(&mut doc);
    let field = find(&doc, "input", 1);
    doc.set_value(field, "hi");
    binds.take_events(&doc, &[Event::new(User::FIRST, field, EventKind::Edited)]);
    binds.flush(&mut doc);
    assert_eq!(text(&doc), "abhihi");
    items.set(vec!["c", "b"]);
    binds.flush(&mut doc);
    assert_eq!(doc.value(field), Some("hi"));
    press(&mut binds, &mut doc, 1);
    assert_eq!(text(&doc), "cb");
    press(&mut binds, &mut doc, 1);
    assert_eq!(doc.value(find(&doc, "input", 1)), Some("hi"));
    assert_eq!(model.take_problems(), vec![]);
}

#[test]
fn a_component_in_another_of_its_kind_has_values_of_its_own_and_hears_the_outer_one() {
    let mut doc = open(&format!(
        r#"{FOLD}<template name="x-pick" state="chosen: 'none'"><fold-out title="{{{{chosen}}}}"><fold-out title="in"><button on:activated="{{{{chosen = 'rope'; pick(chosen)}}}}">{{{{chosen}}}}</button></fold-out></fold-out></template><main id="main"><x-pick/></main>"#
    ));
    let mut binds = Bindings::new();
    let model = Model::new(&binds);
    let picked = Rc::new(RefCell::new(vec![]));
    let log = picked.clone();
    model.handler("pick", move |what: String| log.borrow_mut().push(what));
    bind(&model, &mut binds, &mut doc);
    assert_eq!(text(&doc), "+none");
    press(&mut binds, &mut doc, 0);
    assert_eq!(text(&doc), "-none+in");
    press(&mut binds, &mut doc, 1);
    assert_eq!(text(&doc), "-none-innone");
    press(&mut binds, &mut doc, 2);
    assert_eq!(text(&doc), "-rope-inrope");
    assert_eq!(picked.take(), ["rope"]);
    press(&mut binds, &mut doc, 0);
    assert_eq!(text(&doc), "+rope");
    press(&mut binds, &mut doc, 0);
    assert_eq!(text(&doc), "-rope+in", "what was inside came again");
}

#[test]
fn a_record_can_be_a_components_own_and_goes_to_the_caller_whole() {
    let mut doc = open(
        r#"<template name="x-list" state="chosen"><div>{{for item in items key item.id}}<button on:activated="{{chosen = item}}">{{item.name}}</button>{{/for}}{{if chosen}}<b>{{chosen.name}}</b>{{/if}}</div><button on:activated="{{emit('sell', chosen)}}">Sell</button></template>
           <main id="main"><x-list items="{{all}}" on:sell="{{sell($event.id)}}"/></main>"#,
    );
    let mut binds = Bindings::new();
    let item = |id: i32, name: &str| Data::map([("id", id.into()), ("name", name.into())]);
    let all = binds.var(Data::List(vec![item(4, "Rope"), item(7, "Lamp")]));
    let model = Model::new(&binds);
    let sold = Rc::new(Cell::new(0));
    let sell = sold.clone();
    model.data("all", &all).handler("sell", move |id: i32| sell.set(id));
    bind(&model, &mut binds, &mut doc);
    assert_eq!(text(&doc), "RopeLampSell");
    press(&mut binds, &mut doc, 1);
    assert_eq!(text(&doc), "RopeLampLampSell");
    press(&mut binds, &mut doc, 2);
    assert_eq!(sold.get(), 7);
    assert_eq!(model.take_problems(), vec![]);
}

#[test]
fn a_component_bound_by_itself_has_its_values_too() {
    let mut doc = open(&format!("{FOLD}<fold-out id='main' title='A'>in</fold-out>"));
    let mut binds = Bindings::new();
    let model = Model::new(&binds);
    let host = doc.element_by_id("main").unwrap();
    let bound = model.bind(&mut binds, &mut doc, host);
    assert!(bound.errors.is_empty(), "{:?}", bound.errors);
    press(&mut binds, &mut doc, 0);
    assert_eq!(text(&doc), "-Ain");
    press(&mut binds, &mut doc, 0);
    assert_eq!(text(&doc), "+A");
}

#[test]
fn a_front_ends_component_keeps_its_values_when_its_inputs_and_slots_change() {
    let mut doc = open(
        r#"<template name="x-fold" state="open: wide ?? false"><button on:activated="{{open = !open}}">{{title ?? '?'}}</button>{{if open}}<slot>empty</slot>{{/if}}</template><main id="main"></main>"#,
    );
    let mut library = ComponentLibrary::new(&doc, doc.tree().root()).unwrap();
    let info = library.describe(&doc, "x-fold").unwrap();
    assert_eq!(info.inputs, ["title", "wide"]);
    assert!(info.editable.is_empty() && info.events.is_empty());
    let main = doc.element_by_id("main").unwrap();
    let hosts = [0, 1].map(|_| doc.create_element(main, None, "x-fold", &[]).unwrap());
    for host in hosts {
        library.show(&mut doc, host, &[]).unwrap();
    }
    assert_eq!(text(&doc), "??");
    let click = Event::new(User::FIRST, find(&doc, "button", 0), EventKind::Activated);
    assert!(library.take_events(&doc, &[click]).is_empty());
    assert!(library.flush(&mut doc).changed());
    assert!(!library.flush(&mut doc).changed());
    assert_eq!(text(&doc), "?empty?");
    library.show(&mut doc, hosts[0], &[("title", "T".into())]).unwrap();
    assert_eq!(text(&doc), "Tempty?");
    let click = Event::new(User::FIRST, find(&doc, "button", 0), EventKind::Activated);
    library.take_events(&doc, &[click]);
    library.show(&mut doc, hosts[0], &[("title", "T".into())]).unwrap();
    assert_eq!(text(&doc), "T?");
    let wrong = library.show(&mut doc, hosts[1], &[("open", true.into())]).unwrap_err();
    assert!(wrong[0].message.contains("can't be passed"), "{wrong:?}");
}

#[test]
fn mistakes_say_what_to_write() {
    for (page, says) in [
        (
            "<template name='x-a' state='n: 1'>{{n}}</template><x-a n='2'/>",
            "`n` is one of `<x-a>`'s own values",
        ),
        // An attribute is in lowercase in the tree.
        (
            "<template name='x-a' state='isOpen: false'>{{isOpen}}</template><x-a isOpen/>",
            "`isOpen` is one of `<x-a>`'s own values",
        ),
        (
            "<template name='x-a' state='n: 1, n: 2'>{{n}}</template><x-a/>",
            "twice",
        ),
        (
            "<template name='x-a' state='n = 1'>{{n}}</template><x-a/>",
            "name: value",
        ),
        ("<template name='x-a' state=''>n</template><x-a/>", "`state`"),
        (
            "<template name='x-a' state='n: 1'>{{n}}</template><x-a state='n: 3'/>",
            "unknown input `state`",
        ),
        (
            "<template name='x-a'><button on:activated='{{n = 1}}'>{{n}}</button></template><x-a n='{{gold}}'/>",
            "emit",
        ),
        ("<button on:activated='{{gold = 1}}'></button>", "call a handler"),
        (
            "<template name='x-a' state='n: 1'><x-b on:go='{{m = 1}}'/></template><template name='x-b' state='m: 1'><button on:activated=\"{{emit('go')}}\">{{m}}</button></template><x-a/>",
            "`m` isn't the component's own",
        ),
        (
            "<template name='x-a' state='n: 1'><x-b n='{{n}}'/></template><template name='x-b'><button on:activated='{{n = 2}}'>{{n}}</button></template><x-a/>",
            "`n` isn't the component's own",
        ),
    ] {
        let mut doc = open(page);
        let mut binds = Bindings::new();
        let model = Model::new(&binds);
        model.value("gold", &binds.var(1));
        let root = doc.tree().root();
        let bound = model.bind(&mut binds, &mut doc, root);
        let said: Vec<_> = bound.errors.iter().map(|e| e.message.as_str()).collect();
        assert!(said.iter().any(|m| m.contains(says)), "{page}\n{said:?}");
    }
    let doc = open("<div state='n: 1'></div>");
    assert_eq!(doc.diagnostics()[0].code, "unknown-attribute");
}
