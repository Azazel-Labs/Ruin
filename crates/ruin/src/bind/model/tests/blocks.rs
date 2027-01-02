use super::*;

#[test]
fn retired_bindings_are_errors_and_never_run() {
    for (tag, attr) in [
        ("p", "data-if"),
        ("p", "data-for"),
        ("p", "data-t"),
        ("p", "data-attr-title"),
        ("p", "data-style-width"),
        ("p", "data-class-low"),
        ("button", "data-on-activated"),
        ("input", "data-value"),
        ("input", "data-checked"),
    ] {
        let end = if tag == "input" {
            String::new()
        } else {
            format!("</{tag}>")
        };
        let mut doc = open(&format!("<{tag} {attr}='name'>{end}"));
        assert!(doc.diagnostics().iter().any(|d| d.code == "old-binding"), "{attr}");
        let mut binds = Bindings::new();
        let model = Model::new(&binds);
        model.value("name", &binds.var(true));
        let root = doc.tree().root();
        let result = model.bind(&mut binds, &mut doc, root);
        assert_eq!(result.errors.len(), 1, "{attr}");
        assert!(result.errors[0].message.contains("ruin upgrade"));
        assert!(result.bindings.is_empty());
    }
    let mut doc = open("<p id='both' title='{{name}}' data-key='demo'>{{name}}</p>");
    let mut binds = Bindings::new();
    let model = Model::new(&binds);
    model.value("name", &binds.var("Ada".to_owned()));
    let root = doc.tree().root();
    assert!(model.bind(&mut binds, &mut doc, root).errors.is_empty());
    assert_fresh(&mut doc, "<p id='both' title='Ada' data-key='demo'>Ada</p>");
}

#[test]
fn alternatives_replace_only_the_active_siblings() {
    let mut doc = open(
        "<div id='p'><b id='first'>Start</b>{{if score > 10}}<p>{{score}}</p><i>High</i>{{else if score}}Low{{else}}<b>Empty</b>{{/if}}<i id='last'>End</i></div>",
    );
    let mut binds = Bindings::new();
    let score = binds.var(0);
    let model = Model::new(&binds);
    model.value("score", &score);
    let first = doc.element_by_id("first");
    let last = doc.element_by_id("last");
    bind(&model, &mut binds, &mut doc);
    for (v, body) in [
        (0, "<b>Empty</b>"),
        (1, "Low"),
        (20, "<p>20</p><i>High</i>"),
        (11, "<p>11</p><i>High</i>"),
        (0, "<b>Empty</b>"),
    ] {
        score.set(v);
        binds.flush(&mut doc);
        assert_eq!(doc.element_by_id("first"), first);
        assert_eq!(doc.element_by_id("last"), last);
        assert_fresh(
            &mut doc,
            &format!("<div id='p'><b id='first'>Start</b>{body}<i id='last'>End</i></div>"),
        );
    }
}

#[test]
fn comparisons_and_controls_inside_a_branch() {
    let mut doc = open(
        r#"<div>{{ if hp < 10 && hp >= 0 }}<textarea id="note">careful</textarea><select id="mode" value="{{mode}}"><option value="A">A</option><option value="B">B</option></select>{{ else }}OK{{ /if }}</div>"#,
    );
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let mut binds = Bindings::new();
    let hp = binds.var(0);
    let model = Model::new(&binds);
    model.value("hp", &hp).value("mode", &binds.var("B".to_owned()));
    bind(&model, &mut binds, &mut doc);
    for value in [0, 10, 1] {
        hp.set(value);
        binds.flush(&mut doc);
        if value == 10 {
            assert!(doc.element_by_id("note").is_none());
        } else {
            assert_eq!(doc.value(doc.element_by_id("note").unwrap()), Some("careful"));
            assert_eq!(doc.value(doc.element_by_id("mode").unwrap()), Some("B"));
        }
    }
}

#[test]
fn a_nested_call_identifies_both_drawn_rows() {
    let mut doc = open(
        r#"<div>{{for p, i in players key p}}{{for t, j in tools key t}}<button id="{{p}}-{{t}}" on:activated="{{equip(p, i, t, j)}}">{{p}} {{t}}</button>{{/for}}{{/for}}</div>"#,
    );
    let mut binds = Bindings::new();
    let model = Model::new(&binds);
    let origins = model.origins();
    let called = Rc::new(Cell::new(false));
    let seen = called.clone();
    model
        .list("players", &binds.var(vec!["Ada", "Ben"]))
        .list("tools", &binds.var(vec!["axe", "net"]));
    model.add_handler("equip", 4, move |args| {
        assert_eq!(args[0], Data::from("Ben"));
        assert_eq!(args[2], Data::from("axe"));
        let rows = origins.borrow();
        for (arg, (list, row)) in rows
            .iter()
            .zip([("players", 1), ("players", 1), ("tools", 0), ("tools", 0)])
        {
            let arg = arg.as_ref().expect("a loop argument");
            assert_eq!((&*arg.name, arg.row), (list, row));
            assert_eq!(arg.key.len(), 1);
        }
        seen.set(true);
        Ok(())
    });
    bind(&model, &mut binds, &mut doc);
    calls::activate(&mut doc, &mut binds, "Ben-axe");
    assert!(called.get());
}

#[test]
fn inline_text_and_attributes_follow_changes() {
    let mut doc = open(
        r#"<p id="p" title="HP {{hp}}/{{max}}" class:low="{{hp < 2}}">{{hp}} {{if hp}}alive{{else}}gone{{/if}} {{'}'}}</p><button id="heal" disabled="{{hp == max}}">Heal</button>"#,
    );
    let mut binds = Bindings::new();
    let hp = binds.var(0);
    let model = Model::new(&binds);
    model.value("hp", &hp).value("max", &binds.var(10));
    let root = doc.tree().root();
    assert!(
        model
            .uses(&doc, root)
            .iter()
            .all(|u| matches!(u.name.as_str(), "hp" | "max"))
    );
    bind(&model, &mut binds, &mut doc);
    let p = doc.element_by_id("p").unwrap();
    assert_eq!(doc.text_content(p), "0 gone }");
    assert_eq!(doc.attr(p, "title"), Some("HP 0/10"));
    assert_eq!(doc.attr(doc.element_by_id("heal").unwrap(), "disabled"), None);
    hp.set(10);
    binds.flush(&mut doc);
    assert_eq!(doc.text_content(p), "10 alive }");
    assert_eq!(doc.attr(p, "title"), Some("HP 10/10"));
    assert!(doc.attr(doc.element_by_id("heal").unwrap(), "disabled").is_some());
}

#[test]
fn named_components_keep_whole_records_and_caller_slots() {
    let mut doc = open(
        r#"<template name="player-card"><p title="{{player.name}}">{{label}} {{player.name}}</p>{{if player.online}}<slot></slot>{{/if}}{{for item in player.inventory}}<i>{{player.name}}: {{item}}</i>{{/for}}</template><section id="list">{{for p, index in players key p.name}}<player-card id="card-{{p.name}}" player="{{p}}" label="Hi"><b>{{index}}</b></player-card>{{/for}}</section>"#,
    );
    let mut binds = Bindings::new();
    let player = |name: &str, online: bool| {
        Data::map([
            ("name", name.into()),
            ("online", online.into()),
            ("inventory", vec!["axe".into(), "bag".into()].into()),
        ])
    };
    let a = player("Ada", true);
    let b = player("Ben", false);
    let people = binds.var(Data::List(vec![a.clone(), b.clone()]));
    let model = Model::new(&binds);
    model.data("players", &people);
    let uses = model.uses(&doc, doc.tree().root());
    assert!(uses.iter().all(|u| u.name == "players"), "{uses:?}");
    bind(&model, &mut binds, &mut doc);
    let list = doc.element_by_id("list").unwrap();
    let ada = doc.element_by_id("card-Ada").unwrap();
    assert_eq!(doc.text_content(list), "Hi Ada0Ada: axeAda: bagHi BenBen: axeBen: bag");
    people.set(Data::List(vec![b, a]));
    binds.flush(&mut doc);
    assert_eq!(doc.element_by_id("card-Ada"), Some(ada));
    assert_eq!(doc.text_content(ada), "Hi Ada1Ada: axeAda: bag");
    people.set(Data::List(vec![]));
    binds.flush(&mut doc);
    assert_eq!(doc.text_content(list), "");
}

#[test]
fn branch_controls_and_events_follow_keyed_rows() {
    let mut doc = open(
        r#"<div>{{if open}}<input id="field" value="{{name}}">{{for x, i in rows key x}}{{if x}}<button id="pick-{{x}}" on:activated="{{pick(x, i)}}">{{x}}</button>{{/if}}{{/for}}{{/if}}</div>"#,
    );
    let mut binds = Bindings::new();
    let name = binds.var("A".to_owned());
    let rows = binds.var(vec!["Ada", "Ben"]);
    let show = binds.var(true);
    let log = Rc::new(RefCell::new(vec![]));
    let heard = log.clone();
    let model = Model::new(&binds);
    model
        .value("name", &name)
        .list("rows", &rows)
        .value("open", &show)
        .handler("pick", move |s: String, i: usize| heard.borrow_mut().push((s, i)));
    bind(&model, &mut binds, &mut doc);
    let field = doc.element_by_id("field").unwrap();
    doc.update(viewport());
    doc.focus(User::FIRST, Some(field), FocusFrom::Script);
    doc.input(User::FIRST, Input::Text("!"));
    binds.take_events(&doc, doc.events());
    assert_eq!(name.peek(), "A!");
    let ada = doc.element_by_id("pick-Ada").unwrap();
    rows.set(vec!["Ben", "Ada"]);
    binds.flush(&mut doc);
    assert_eq!(doc.element_by_id("pick-Ada"), Some(ada));
    calls::activate(&mut doc, &mut binds, "pick-Ada");
    assert_eq!(*log.borrow(), vec![("Ada".to_owned(), 1)]);
    show.set(false);
    binds.flush(&mut doc);
    assert!(doc.tree().get(ada).is_none());
    show.set(true);
    binds.flush(&mut doc);
    assert_eq!(doc.value(doc.element_by_id("field").unwrap()), Some("A!"));
}

#[test]
fn bad_blocks_give_source_locations_and_leave_the_markup() {
    for html in [
        "{{if ok}}yes",
        "{{else}}no",
        "{{for i in xs}}x{{/if}}",
        "{{if ok}}a{{else}}b{{else}}c{{/if}}",
        "{{if ok}}<p>{{/if}}</p>",
        "<template name='x-a'><x-a/></template><x-a/>",
    ] {
        let mut doc = open(html);
        let mut binds = Bindings::new();
        let model = Model::new(&binds);
        model.value("ok", &binds.var(true)).list("xs", &binds.var(vec![1]));
        let root = doc.tree().root();
        let errors = model.bind(&mut binds, &mut doc, root).errors;
        assert!(
            errors.iter().any(|error| error.message.contains("model.html:")),
            "{html}: {errors:?}"
        );
    }
}

#[test]
fn passing_inputs_on_cannot_expand_without_limit() {
    let mut html = String::from("<x-0 n='1'/>");
    for i in 0..16 {
        html.push_str(&format!(
            "<template name='x-{i}'><x-{} n='{{{{n + n}}}}'/></template>",
            i + 1
        ));
    }
    let mut doc = open(&html);
    let mut binds = Bindings::new();
    let model = Model::new(&binds);
    let root = doc.tree().root();
    let result = model.bind(&mut binds, &mut doc, root);
    assert!(
        result
            .errors
            .iter()
            .any(|e| e.message.contains("expression is too large"))
    );
}

#[test]
fn a_list_with_nothing_in_it_shows_its_else() {
    for key in ["", " key item.id"] {
        let mut doc = open(&format!(
            "<div id='p'><b id='first'>Bag</b>{{{{for item in bag{key}}}}}<p>{{{{item.name}}}}</p>{{{{else}}}}<i>{{{{name}}}} has </i>nothing{{{{/for}}}}<i id='last'>End</i></div>"
        ));
        let mut binds = Bindings::new();
        let item = |n: &str| Data::map([("id", Data::from(n)), ("name", Data::from(n))]);
        let bag = binds.var(Data::List(vec![]));
        let name = binds.var("Ada".to_owned());
        let model = Model::new(&binds);
        model.data("bag", &bag).value("name", &name);
        let (first, last) = (doc.element_by_id("first"), doc.element_by_id("last"));
        bind(&model, &mut binds, &mut doc);
        for (items, who) in [
            ("", "Ada"),
            ("a b", "Ada"),
            ("b", "Bo"),
            ("", "Bo"),
            ("", "Cy"),
            ("c", "Cy"),
            ("", "Cy"),
        ] {
            bag.set(Data::List(items.split_whitespace().map(item).collect()));
            name.set(who.to_owned());
            binds.flush(&mut doc);
            assert_eq!((doc.element_by_id("first"), doc.element_by_id("last")), (first, last));
            let rows: String = (items.split_whitespace())
                .map(|n| match key {
                    "" => format!("<p>{n}</p>"),
                    _ => format!("<p data-key='{n}'>{n}</p>"),
                })
                .collect();
            let shown = match rows.as_str() {
                "" => format!("<i>{who} has </i>nothing"),
                _ => rows,
            };
            let html = format!("<div id='p'><b id='first'>Bag</b>{shown}<i id='last'>End</i></div>");
            assert_fresh(&mut doc, &html);
        }
        // A bag that isn't there has nothing in it.
        bag.set(Data::Null);
        binds.flush(&mut doc);
        let html = "<div id='p'><b id='first'>Bag</b><i>Cy has </i>nothing<i id='last'>End</i></div>";
        assert_fresh(&mut doc, html);
    }
}

/// It reads the record around the list, goes where that goes, and what's pressed in it is about that record.
#[test]
fn an_else_in_a_list_in_a_list_is_the_outer_items() {
    use crate::document::{Event, EventKind, User};
    use std::cell::RefCell;
    let mut doc = open(
        "<div id='p'>{{for hero in heroes key hero.name}}{{for item in hero.bag}}<p>{{item}}</p>{{else}}<button on:activated='{{give(hero.name)}}'>{{hero.name}}</button>{{/for}}{{/for}}</div>",
    );
    let mut binds = Bindings::new();
    let hero = |name: &str, bag: &[&str]| {
        let bag = Data::List(bag.iter().map(|&i| i.into()).collect());
        Data::map([("name", name.into()), ("bag", bag)])
    };
    let heroes = binds.var(Data::List(vec![
        hero("Ada", &[]),
        hero("Bo", &["axe"]),
        hero("Cy", &[]),
    ]));
    let model = Model::new(&binds);
    model.data("heroes", &heroes);
    let given = Rc::new(RefCell::new(vec![]));
    let log = given.clone();
    model.handler("give", move |name: String| log.borrow_mut().push(name));
    bind(&model, &mut binds, &mut doc);
    let button = |n: &str| format!("<button data-key='{n}' on:activated='{{{{give(hero.name)}}}}'>{n}</button>");
    assert_fresh(
        &mut doc,
        &format!("<div id='p'>{}<p>axe</p>{}</div>", button("Ada"), button("Cy")),
    );
    let last = doc.tree().node(doc.element_by_id("p").unwrap()).last_child().unwrap();

    heroes.set(Data::List(vec![
        hero("Cy", &[]),
        hero("Bo", &[]),
        hero("Ada", &["bow"]),
    ]));
    binds.flush(&mut doc);
    assert_fresh(
        &mut doc,
        &format!("<div id='p'>{}{}<p>bow</p></div>", button("Cy"), button("Bo")),
    );
    assert!(doc.tree().node(last).prev_sibling().is_none(), "Cy's own button moved");
    let pressed = Event::new(User::FIRST, last, EventKind::Activated);
    binds.take_events(&doc, &[pressed]);
    assert_eq!(*given.borrow(), ["Cy"]);
}

#[test]
fn a_lists_else_is_the_last_thing_in_it() {
    for (markup, why) in [
        (
            "{{for i in l}}{{else if on}}b{{/for}}",
            "one `{{else}}` can come before its `{{/for}}`",
        ),
        (
            "{{for i in l}}{{else}}b{{else}}c{{/for}}",
            "one `{{else}}` can come before its `{{/for}}`",
        ),
        ("{{for i in l}}{{else}}b", "missing `{{/for}}`"),
        // It's outside the loop, so there's no item.
        ("{{for i in l}}{{else}}{{i.name}}{{/for}}", "no value named `i`"),
    ] {
        let mut doc = open(&format!("<div>{markup}</div>"));
        let mut binds = Bindings::new();
        let model = Model::new(&binds);
        model
            .data("l", &binds.var(Data::List(vec![])))
            .value("on", &binds.var(true));
        let root = doc.tree().root();
        let errors = model.bind(&mut binds, &mut doc, root).errors;
        assert!(
            errors.len() == 1 && errors[0].message.contains(why),
            "{markup}: {errors:?}"
        );
    }
}
