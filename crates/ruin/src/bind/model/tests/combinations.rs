use super::*;
use crate::bind::ComponentLibrary;
use crate::{Event, EventKind};

#[test]
fn formatting_a_wrapper_does_not_erase_the_inner_fallback() {
    let html = r#"<template name="x-child"><slot>Empty</slot></template>
    <template name="x-wrap"><x-child>
        <slot></slot>
    </x-child></template>
    <x-wrap id="empty"></x-wrap><x-wrap id="full">Content</x-wrap>"#;
    let mut doc = open(html);
    let mut binds = Bindings::new();
    bind(&Model::new(&binds), &mut binds, &mut doc);
    for (id, expected) in [("empty", "Empty"), ("full", "Content")] {
        let value = doc.text_content(doc.element_by_id(id).unwrap());
        assert_eq!(value.trim(), expected, "{id}");
    }
}

#[test]
fn optional_forwarded_values_do_not_become_required_in_the_wrapper() {
    let mut doc = open(
        r#"<template name="x-label">{{text ?? 'Guest'}}</template>
      <template name="x-card"><x-label text="{{caption}}"/></template><x-card id="card"/>"#,
    );
    let mut lib = ComponentLibrary::new(&doc, doc.tree().root()).unwrap();
    let info = lib.describe(&doc, "x-card").unwrap();
    let host = doc.element_by_id("card").unwrap();
    lib.show(&mut doc, host, &[]).unwrap();
    assert_eq!(doc.text_content(host), "Guest");
    assert!(
        lib.missing_inputs(host).is_empty(),
        "{info:?} {:?}",
        lib.missing_inputs(host)
    );
    assert_eq!(info.optional, ["caption"]);
}

#[test]
fn an_optional_nested_field_stays_optional_when_forwarded() {
    let mut doc = open(
        r#"<template name="x-label">{{text ?? 'Guest'}}</template>
      <template name="x-card"><x-label text="{{player.name}}"/></template><x-card id="card"/>"#,
    );
    let mut lib = ComponentLibrary::new(&doc, doc.tree().root()).unwrap();
    let host = doc.element_by_id("card").unwrap();
    lib.show(&mut doc, host, &[("player", Data::Map(vec![]))]).unwrap();
    assert_eq!(doc.text_content(host), "Guest");
    assert!(lib.missing_fields(host).is_empty(), "{:?}", lib.missing_fields(host));
}

#[test]
fn a_required_read_still_warns_and_host_attributes_still_follow_the_data() {
    let mut doc = open(
        r#"<template name="x-badge">{{text ?? 'Guest'}}</template>
        <template name="x-card"><x-badge text="{{player.name}}" title="{{player.hint}}"/>{{player.id}}</template>
        <x-card id="host" player="{{hero}}"/>"#,
    );
    let mut binds = Bindings::new();
    let hero = binds.var(Data::Map(vec![]));
    let model = Model::new(&binds);
    model.data("hero", &hero);
    bind(&model, &mut binds, &mut doc);
    let host = doc.element_by_id("host").unwrap();
    let badge = doc.tree().children(host).next().unwrap();
    assert_eq!(doc.text_content(host), "Guest");
    let problems = model.take_problems();
    assert_eq!(problems.len(), 2, "{problems:?}");
    for field in ["player.hint", "player.id"] {
        assert!(problems.iter().any(|p| p.message.contains(field)));
    }
    hero.set(Data::map([
        ("name", "Ada".into()),
        ("hint", "Online".into()),
        ("id", 2.into()),
    ]));
    binds.flush(&mut doc);
    assert_eq!(doc.text_content(host), "Ada2");
    assert_eq!(doc.attr(badge, "text"), Some("Ada"));
    assert_eq!(doc.attr(badge, "title"), Some("Online"));
    assert!(doc.diagnostics().is_empty());
}

#[test]
fn a_whole_record_fallback_can_be_used_as_a_component_input() {
    let mut doc =
        open(r#"<template name="x-name">{{player.name}}</template><x-name id="user" player="{{selected ?? guest}}"/>"#);
    let mut binds = Bindings::new();
    let model = Model::new(&binds);
    let selected = binds.var(Data::Null);
    model
        .data("selected", &selected)
        .data("guest", &binds.var(Data::map([("name", "Guest".into())])));
    bind(&model, &mut binds, &mut doc);
    let host = doc.element_by_id("user").unwrap();
    assert_eq!(doc.text_content(host), "Guest");
    selected.set(Data::map([("name", "Ada".into())]));
    binds.flush(&mut doc);
    assert_eq!(doc.text_content(host), "Ada");
    selected.set(Data::Map(vec![]));
    binds.flush(&mut doc);
    assert_eq!(doc.text_content(host), "");
    assert_eq!(doc.diagnostics().len(), 1);
    assert!(doc.diagnostics()[0].message.contains("`player.name`"));
    selected.set(Data::map([("name", Data::Null)]));
    binds.flush(&mut doc);
    assert_eq!(doc.text_content(host), "");
    assert!(doc.diagnostics().is_empty());
    selected.set(Data::Null);
    binds.flush(&mut doc);
    assert_eq!(doc.text_content(host), "Guest");
}

#[test]
fn an_event_can_read_a_field_of_a_fallback_payload() {
    let mut doc = open(
        r#"<template name="x-name"><button id="pick" on:activated="{{emit('select', selected ?? guest)}}">Pick</button></template><x-name guest="{{user}}" on:select="{{pick($event.name)}}"/>"#,
    );
    let mut binds = Bindings::new();
    let model = Model::new(&binds);
    let seen = Rc::new(RefCell::new(String::new()));
    let out = seen.clone();
    model
        .data("user", &binds.var(Data::map([("name", "Guest".into())])))
        .handler("pick", move |name: String| *out.borrow_mut() = name);
    bind(&model, &mut binds, &mut doc);
    let button = doc.element_by_id("pick").unwrap();
    binds.take_events(&doc, &[Event::new(User::FIRST, button, EventKind::Activated)]);
    assert_eq!(seen.take(), "Guest");
}

#[test]
fn record_defaults_pick_one_record_for_nested_fields_and_lists() {
    let mut doc = open(
        r#"<template name="x-bag">{{owner.name ?? 'Unnamed'}}:{{for item in owner.items key item.id}}{{item.id}}{{/for}}</template>
    <template name="x-wrap"><x-bag owner="{{preferred ?? backup ?? guest}}"/></template><x-wrap id="bag"/>"#,
    );
    let mut lib = ComponentLibrary::new(&doc, doc.tree().root()).unwrap();
    let host = doc.element_by_id("bag").unwrap();
    let player = |name: &str, id: &str| {
        Data::map([
            ("name", name.into()),
            ("items", Data::List(vec![Data::map([("id", id.into())])])),
        ])
    };
    let info = lib.describe(&doc, "x-wrap").unwrap();
    assert_eq!(info.optional, ["backup", "preferred"]);
    assert_eq!(info.required, ["guest"]);
    let mut inputs = [
        ("preferred", Data::Null),
        ("backup", Data::Null),
        ("guest", player("Guest", "A")),
    ];
    for (preferred, backup, expected) in [
        (Data::Null, Data::Null, "Guest:A"),
        (Data::Null, player("Ben", "B"), "Ben:B"),
        (player("Ada", "C"), player("Ben", "B"), "Ada:C"),
        (
            Data::map([("items", Data::List(vec![]))]),
            player("Ben", "B"),
            "Unnamed:",
        ),
    ] {
        inputs[0].1 = preferred;
        inputs[1].1 = backup;
        lib.show(&mut doc, host, &inputs).unwrap();
        assert_eq!(doc.text_content(host), expected);
        assert!(lib.missing_fields(host).is_empty());
    }
}

#[test]
fn a_second_wrapper_can_select_a_nested_record_again() {
    let mut doc = open(
        r#"<template name="x-name">{{who.name}}</template>
        <template name="x-sub"><x-name who="{{person.friend ?? other}}"/></template>
        <template name="x-wrap"><x-sub person="{{a ?? b}}" other="{{other}}"/></template>
        <x-wrap id="host"/>"#,
    );
    let mut lib = ComponentLibrary::new(&doc, doc.tree().root()).unwrap();
    let host = doc.element_by_id("host").unwrap();
    let person = |name: &str| Data::map([("friend", Data::map([("name", name.into())]))]);
    let mut inputs = [
        ("a", Data::Null),
        ("b", person("B")),
        ("other", Data::map([("name", "Other".into())])),
    ];
    for (a, expected) in [(Data::Null, "B"), (person("A"), "A"), (Data::Map(vec![]), "Other")] {
        inputs[0].1 = a;
        lib.show(&mut doc, host, &inputs).unwrap();
        assert_eq!(doc.text_content(host), expected);
        assert!(lib.missing_fields(host).is_empty());
    }
}

#[test]
fn nested_slots_with_the_same_loop_variable_and_live_event_payloads() {
    let mut doc = open(
        r#"<template name="x-team">{{for item in members key item.id}}<button id="pick-{{team}}-{{item.id}}" on:activated="{{emit('pick', item)}}">{{item.id}}</button><slot></slot>{{/for}}</template>
        <main id="out">{{for item, i in teams key item.id}}<x-team members="{{item.members}}" team="{{item.id}}" on:pick="{{pick(i, item.id, $event.id)}}"><i>{{item.id}}</i></x-team>{{/for}}</main>"#,
    );
    let mut binds = Bindings::new();
    let model = Model::new(&binds);
    let team = |id: &str, ids: &[&str]| {
        Data::map([
            ("id", id.into()),
            (
                "members",
                Data::List(ids.iter().map(|m| Data::map([("id", (*m).into())])).collect()),
            ),
        ])
    };
    let teams = binds.var(Data::List(vec![team("A", &["1", "2"]), team("B", &["1"])]));
    let seen = Rc::new(RefCell::new(vec![]));
    let out = seen.clone();
    model
        .data("teams", &teams)
        .handler("pick", move |i: usize, id: String, m: String| {
            out.borrow_mut().push((i, id, m))
        });
    bind(&model, &mut binds, &mut doc);
    let host = doc.element_by_id("out").unwrap();
    assert_eq!(doc.text_content(host), "1A2A1B");
    let button = doc.element_by_id("pick-A-2").unwrap();
    let click = || Event::new(User::FIRST, button, EventKind::Activated);
    teams.set(Data::List(vec![team("B", &["1"]), team("A", &["2", "1"])]));
    binds.take_events(&doc, &[click()]);
    assert_eq!(seen.take(), [(1, "A".into(), "2".into())]);
    binds.flush(&mut doc);
    assert_eq!(doc.element_by_id("pick-A-2"), Some(button));
    assert_eq!(doc.text_content(host), "1B2A1A");
    teams.set(Data::List(vec![team("A", &["1"])]));
    binds.take_events(&doc, &[click()]);
    assert!(seen.take().is_empty());
}

#[test]
fn a_forwarded_slot_with_indentation_can_switch_back_to_its_fallback() {
    let mut doc = open(
        r#"<template name="x-child"><slot><b>Empty</b></slot><i>Tail</i></template>
    <template name="x-wrap"><x-child>
        <slot name="body"></slot>
    </x-child></template>
    <x-wrap id="host"></x-wrap>"#,
    );
    let mut lib = ComponentLibrary::new(&doc, doc.tree().root()).unwrap();
    let host = doc.element_by_id("host").unwrap();
    let mut tail = None;
    for filled in [false, true, false, true, false] {
        let slots: &[&str] = if filled { &["body"] } else { &[] };
        lib.show_with(&mut doc, host, &[], slots, |_, doc, _, out| {
            out.text(doc, "Filled")?;
            Ok(())
        })
        .unwrap();
        let visible: String = doc.text_content(host).split_whitespace().collect();
        assert_eq!(visible, if filled { "FilledTail" } else { "EmptyTail" });
        let last = doc
            .tree()
            .descendants(host)
            .find(|&n| doc.tag_name(n) == Some("i"))
            .unwrap();
        assert_eq!(*tail.get_or_insert(last), last);
    }
}
