use super::*;

#[test]
fn inputs_and_projected_handlers_keep_their_callers_loop() {
    let mut doc = open(
        r#"<template name="pet-list">{{for item, i in pets}}<b>{{owner}}:{{row}}/{{item}}:{{i}}</b><slot></slot>{{/for}}</template>
           <div id="list">{{for item, i in players key item}}<pet-list pets="{{pets}}" owner="{{item}}" row="{{i}}"><button on:activated="{{heal(item,i)}}">{{item}}</button></pet-list>{{/for}}</div>"#,
    );
    let mut binds = Bindings::new();
    let players = binds.var(vec!["Mira", "Orin"]);
    let received = Rc::new(RefCell::new(Vec::new()));
    let log = received.clone();
    let model = Model::new(&binds);
    model
        .list("players", &players)
        .list("pets", &binds.var(vec!["Cat"]))
        .handler("heal", move |name: String, row: usize| {
            log.borrow_mut().push((name, row))
        });
    bind(&model, &mut binds, &mut doc);
    let list = doc.element_by_id("list").unwrap();
    assert_eq!(doc.text_content(list), "Mira:0/Cat:0MiraOrin:1/Cat:0Orin");
    players.set(vec!["Orin", "Mira"]);
    binds.flush(&mut doc);
    assert_eq!(doc.text_content(list), "Orin:0/Cat:0OrinMira:1/Cat:0Mira");
    doc.update(viewport());
    for key in [Key::Tab, Key::Enter] {
        for down in [true, false] {
            doc.input(
                User::FIRST,
                Input::Nav {
                    key,
                    down,
                    shift: false,
                },
            );
        }
    }
    binds.take_events(&doc, doc.events());
    assert_eq!(received.take(), [("Orin".into(), 0)]);
}

#[test]
fn named_slots_forward_caller_content_and_fall_back_independently() {
    let mut doc = open(
        r#"<template name="x-frame"><header><slot name="top">Title</slot></header><slot>Body</slot><footer><slot name="bottom">Done</slot></footer></template>
           <template name="x-dialog"><x-frame><slot slot="top" name="title">Question</slot><slot></slot><slot slot="bottom" name="actions">OK</slot></x-frame></template>
           <x-dialog id="a"><b slot="actions">Yes</b><i slot="title">{{title}}</i>Really?<b slot="actions">No</b></x-dialog>
           <x-frame id="b">
               <b slot="top">Only title</b>
           </x-frame>
           <x-dialog id="c"><p>Here</p></x-dialog>"#,
    );
    let mut binds = Bindings::new();
    let title = binds.var("Delete".to_string());
    let model = Model::new(&binds);
    model.value("title", &title);
    bind(&model, &mut binds, &mut doc);
    let text = |doc: &Document, id| doc.text_content(doc.element_by_id(id).unwrap());
    assert_eq!(text(&doc, "a"), "DeleteReally?YesNo");
    assert_eq!(text(&doc, "b"), "Only titleBodyDone");
    assert_eq!(text(&doc, "c"), "QuestionHereOK");
    title.set("Save".to_string());
    binds.flush(&mut doc);
    assert_eq!(text(&doc, "a"), "SaveReally?YesNo");
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
}

#[test]
fn filling_a_slot_can_hide_an_input_and_forwarding_an_empty_one_keeps_the_fallback() {
    let mut doc = open(
        r#"<template name="x-title"><slot name="title">{{heading}}</slot></template>
           <template name="x-wrap"><x-title heading="Default"><slot slot="title"></slot></x-title></template>
           <x-wrap id="a">Replacement</x-wrap><x-wrap id="b"></x-wrap>"#,
    );
    let mut binds = Bindings::new();
    bind(&Model::new(&binds), &mut binds, &mut doc);
    assert_eq!(doc.text_content(doc.element_by_id("a").unwrap()), "Replacement");
    assert_eq!(doc.text_content(doc.element_by_id("b").unwrap()), "Default");
}

#[test]
fn an_instance_can_fill_a_slot_with_another_of_its_kind() {
    let mut doc = open(
        "<x-card id='one'><x-card>Inner</x-card></x-card><template name='x-card'><div>[<slot></slot>]</div></template>",
    );
    let mut binds = Bindings::new();
    bind(&Model::new(&binds), &mut binds, &mut doc);
    assert_eq!(doc.text_content(doc.element_by_id("one").unwrap()), "[[Inner]]");
    assert_fresh(
        &mut doc,
        "<x-card id='one'><div>[<x-card><div>[Inner]</div></x-card>]</div></x-card>",
    );
}

#[test]
fn events_forward_through_components_and_follow_keyed_items() {
    let mut doc = open(
        r#"<template name="x-button"><button id="act-{{who}}" on:activated="{{emit('press-item', who)}}">Act</button></template>
           <template name="x-item">{{for item in labels}}<x-button who="{{owner}}" on:press-item="{{emit('equip', $event + item)}}"></x-button>{{/for}}</template>
           {{for item, i in players key item}}<x-item owner="{{item}}" labels="{{labels}}" on:equip="{{pick($event, i)}}"></x-item>{{/for}}"#,
    );
    let mut binds = Bindings::new();
    let players = binds.var(vec!["Ada", "Ben"]);
    let log = Rc::new(RefCell::new(Vec::new()));
    let heard = log.clone();
    let model = Model::new(&binds);
    model
        .list("players", &players)
        .list("labels", &binds.var(vec!["Equip"]))
        .handler("pick", move |s: String, i: usize| heard.borrow_mut().push((s, i)));
    let uses = model.uses(&doc, doc.tree().root());
    assert!(uses.iter().any(|u| u.name == "pick"));
    assert!(!uses.iter().any(|u| u.name == "emit"));
    bind(&model, &mut binds, &mut doc);
    let ada = doc.element_by_id("act-Ada").unwrap();
    calls::activate(&mut doc, &mut binds, "act-Ada");
    players.set(vec!["Ben", "Ada"]);
    binds.flush(&mut doc);
    assert_eq!(doc.element_by_id("act-Ada"), Some(ada));
    calls::activate(&mut doc, &mut binds, "act-Ada");
    assert_eq!(log.take(), [("AdaEquip".into(), 0), ("AdaEquip".into(), 1)]);
}

#[test]
fn a_forwarded_binding_edits_the_callers_number_and_keeps_the_control() {
    use crate::{Event, EventKind};
    let mut doc = open(
        "<template name='x-slider'><input id='volume' value='{{amount}}'></template><template name='x-row'><x-slider bind:amount='{{value}}'/></template><x-row bind:value='{{settings.audio.volume}}'/><b>{{settings.audio.volume}}</b>",
    );
    let mut binds = Bindings::new();
    let settings = binds.var(Data::map([("audio", Data::map([("volume", 4.into())]))]));
    let model = Model::new(&binds);
    model.data("settings", &settings);
    bind(&model, &mut binds, &mut doc);
    let input = doc.element_by_id("volume").unwrap();
    assert_eq!(doc.value(input), Some("4"));
    doc.update(viewport());
    doc.set_value(input, "8");
    binds.take_events(&doc, &[Event::new(User::FIRST, input, EventKind::Edited)]);
    binds.flush(&mut doc);
    assert_eq!(settings.peek().at("audio.volume"), Some(&Data::Num(8.)));
    assert_eq!(model.take_problems(), vec![]);
    assert_fresh(
        &mut doc,
        "<x-row><x-slider><input id='volume' value='8'></x-slider></x-row><b>8</b>",
    );
}

#[test]
fn an_input_with_capitals_is_matched_however_its_written() {
    let template = "<template name='x-card'>{{if showHealth ?? true}}<em>Health</em>{{/if}}<b>{{showHealth ?? 'none'}}</b></template>";
    for call in ["showHealth", "showhealth", "SHOWHEALTH"] {
        let mut doc = open(&format!(
            "{template}<x-card id='c' {call}='{{{{false}}}}'></x-card><div id='d'></div>"
        ));
        let d = doc.element_by_id("d").unwrap();
        doc.create_element(d, None, "x-card", &[(call, "{{false}}")]).unwrap();
        let mut binds = Bindings::new();
        bind(&Model::new(&binds), &mut binds, &mut doc);
        for id in ["c", "d"] {
            assert_eq!(doc.text_content(doc.element_by_id(id).unwrap()), "false", "{call} {id}");
        }
    }
    // A row's name is as it's written.
    let mut doc = open(
        "<template name='x-row'><b>{{rowName ?? 'none'}}</b></template><p id='p'>{{for rowname in rows}}<x-row></x-row>{{/for}}</p>",
    );
    let mut binds = Bindings::new();
    let model = Model::new(&binds);
    model.data("rows", &binds.var(Data::List(vec!["a".into()])));
    bind(&model, &mut binds, &mut doc);
    assert_eq!(doc.text_content(doc.element_by_id("p").unwrap()), "none");
}

#[test]
fn inline_defaults_only_replace_absent_or_null_values() {
    let mut doc = open(
        r#"<template name="player-card"><b>{{player.name}}</b><i>{{title ?? 'Adventurer'}}</i>{{if showHealth ?? true}}<em>Health</em>{{/if}}<button>{{buttonLabel ?? 'Inspect'}}</button></template><player-card id="first" player="{{hero}}"/><player-card id="other" player="{{hero}}" title="{{caption}}" showHealth="{{false}}" buttonLabel=""/>"#,
    );
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let mut binds = Bindings::new();
    let model = Model::new(&binds);
    let caption = binds.var(Data::Null);
    model
        .data("hero", &binds.var(Data::map([("name", "Ada".into())])))
        .data("caption", &caption);
    bind(&model, &mut binds, &mut doc);
    let first = doc.element_by_id("first").unwrap();
    let other = doc.element_by_id("other").unwrap();
    assert_eq!(doc.text_content(first), "AdaAdventurerHealthInspect");
    assert_eq!(doc.text_content(other), "AdaAdventurer");
    doc.update(viewport());
    for (value, text) in [
        (0.into(), "Ada0"),
        (false.into(), "Adafalse"),
        ("".into(), "Ada"),
        (Data::Null, "AdaAdventurer"),
    ] {
        caption.set(value);
        binds.flush(&mut doc);
        assert_eq!(doc.text_content(other), text);
    }
    assert_eq!(model.take_problems(), vec![]);
    assert_fresh(
        &mut doc,
        "<player-card id='first'><b>Ada</b><i>Adventurer</i><em>Health</em><button>Inspect</button></player-card><player-card id='other'><b>Ada</b><i>Adventurer</i><button></button></player-card>",
    );
}

#[test]
fn defaults_are_lazy_and_follow_late_values_and_row_fields() {
    let mut doc =
        open("<main id='out'>{{nickname ?? backup ?? get()}}|{{for row in rows}}{{row.label ?? '-'}}{{/for}}</main>");
    let mut binds = Bindings::new();
    let model = Model::new(&binds);
    let calls = Rc::new(Cell::new(0));
    let counter = calls.clone();
    let rows = Data::List(vec![
        Data::map([("label", Data::Null)]),
        Data::map([("label", "".into())]),
        Data::map([("label", 0.into())]),
        Data::Map(vec![]),
    ]);
    model.data("rows", &binds.var(rows)).function("get", move || {
        counter.set(counter.get() + 1);
        "fallback".to_owned()
    });
    bind(&model, &mut binds, &mut doc);
    let out = doc.element_by_id("out").unwrap();
    assert_eq!(doc.text_content(out), "fallback|-0-");
    model.data("backup", &binds.var("B".into()));
    binds.flush(&mut doc);
    assert_eq!(doc.text_content(out), "B|-0-");
    model.data("nickname", &binds.var("".into()));
    model.function_changed("get");
    binds.flush(&mut doc);
    assert_eq!(doc.text_content(out), "|-0-");
    assert_eq!(calls.get(), 1);
    assert!(model.take_problems().is_empty());
}

#[test]
fn required_inputs_warn_once_at_the_call_and_the_rest_still_works() {
    let mut doc = open(
        "<template name='x-card'><b>{{title ?? 'Hero'}}</b>{{player.name}}{{player.id}}{{for row in rows}}{{row}}{{/for}}<button>Open</button></template>\n<x-card id='first'/>\n<x-card id='other' player='{{hero}}' rows='{{items}}'/>",
    );
    let mut binds = Bindings::new();
    let model = Model::new(&binds);
    model
        .data(
            "hero",
            &binds.var(Data::map([("name", "Ada".into()), ("id", 1.into())])),
        )
        .list("items", &binds.var(vec![2]));
    bind(&model, &mut binds, &mut doc);
    let warnings = doc.diagnostics();
    assert_eq!(warnings.len(), 2, "{warnings:?}");
    assert!(warnings.iter().all(|w| w.code == "missing-component-input"
        && w.severity == crate::document::Severity::Warning
        && w.help.is_some()));
    let problems = model.take_problems();
    assert_eq!(problems.len(), 2, "{problems:?}");
    assert!(problems[0].message.contains("model.html:2:1") && problems[0].message.contains("`player`"));
    assert!(problems[1].message.contains("`rows`"));
    let first = doc.element_by_id("first").unwrap();
    assert_eq!(doc.text_content(first), "HeroOpen");
    assert_eq!(doc.text_content(doc.element_by_id("other").unwrap()), "HeroAda12Open");
    model
        .data(
            "player",
            &binds.var(Data::map([("name", "Ben".into()), ("id", 3.into())])),
        )
        .list("rows", &binds.var(vec![4]));
    binds.flush(&mut doc);
    // The page's own names were never what the call left out.
    assert_eq!(doc.text_content(first), "HeroOpen");
    assert!(model.take_problems().is_empty());
}

#[test]
fn a_template_reads_what_its_call_gives_it_and_nothing_of_the_page() {
    let mut doc = open(
        "<template name='x-price'><b>{{gold}}</b></template>
<template name='x-shop'><i>{{title ?? 'Shop'}}</i>{{for item in items}}<u>{{item}}</u>{{/for}}<x-price/><slot></slot><button on:activated='{{buy(gold)}}'>Buy</button></template>
<x-shop id='bare'><s>{{gold}}</s></x-shop><x-shop id='full' title='{{title}}' items='{{items}}' gold='{{gold}}'/>",
    );
    let mut binds = Bindings::new();
    let model = Model::new(&binds);
    let bought = Rc::new(Cell::new(0));
    let seen = bought.clone();
    model
        .value("gold", &binds.var(7))
        .value("title", &binds.var("Smith".to_owned()))
        .list("items", &binds.var(vec!["Axe"]))
        .handler("buy", move |gold: i32| seen.set(gold));
    bind(&model, &mut binds, &mut doc);
    let text = |id| doc.text_content(doc.element_by_id(id).unwrap());
    assert_eq!(text("bare"), "Shop7Buy");
    assert_eq!(text("full"), "SmithAxeBuy");
    let mut told: Vec<_> = model.take_problems().into_iter().map(|p| p.message).collect();
    told.sort();
    assert_eq!(told.len(), 3, "{told:?}");
    for (message, said) in told.iter().zip([
        "`gold` on `<x-price>`: model.html:2",
        "`gold` on `<x-shop>`: model.html:3",
        "`items` on `<x-shop>`: model.html:3",
    ]) {
        let (what, at) = said.split_once(": ").unwrap();
        assert!(message.contains(what) && message.contains(at), "{message}");
    }
}

#[test]
fn a_missing_field_warns_once_at_the_call_until_it_is_supplied() {
    let mut doc = open(
        "<template name='player-card'>{{player.name}}{{player.name}}{{player.nick ?? 'Guest'}}<button>Open</button></template>\n<player-card id='first' player='{{hero}}'/>",
    );
    let mut binds = Bindings::new();
    let hero = binds.var(Data::Map(vec![]));
    let model = Model::new(&binds);
    model.data("hero", &hero);
    bind(&model, &mut binds, &mut doc);
    let first = doc.element_by_id("first").unwrap();
    let check = |doc: &Document| {
        let warnings = doc.diagnostics();
        assert_eq!(warnings.len(), 1, "{warnings:?}");
        assert_eq!(warnings[0].severity, crate::document::Severity::Warning);
        assert_eq!(warnings[0].code, "missing-component-field");
        assert!(warnings[0].help.as_ref().unwrap().contains("??"));
        let message = doc.render_diagnostics(&warnings);
        assert!(
            message.contains("model.html:2:1") && message.contains("`player.name`"),
            "{message}"
        );
        assert_eq!(doc.text_content(first), "GuestOpen");
        let problems = model.take_problems();
        assert_eq!(problems.len(), 1);
        assert_eq!(problems[0].node, first);
        assert!(problems[0].message.contains("warning[missing-component-field]"));
    };
    check(&doc);
    hero.set(Data::map([("other", 1.into())]));
    binds.flush(&mut doc);
    assert!(model.take_problems().is_empty());
    assert_eq!(doc.diagnostics().len(), 1);
    for value in [Data::Null, "".into(), 0.into(), false.into(), "Ada".into()] {
        hero.set(Data::map([("name", value)]));
        binds.flush(&mut doc);
        assert!(doc.diagnostics().is_empty());
        assert!(model.take_problems().is_empty());
    }
    assert_eq!(doc.text_content(first), "AdaAdaGuestOpen");
    assert_fresh(
        &mut doc,
        "<player-card id='first'>AdaAdaGuest<button>Open</button></player-card>",
    );
    hero.set(Data::Map(vec![]));
    binds.flush(&mut doc);
    check(&doc);
}

#[test]
fn only_active_component_reads_warn_in_rows_and_conditions() {
    let mut doc = open(
        "<template name='x-row'>{{if player.active}}{{player.info.name}}{{/if}}{{player.nick ?? '-'}}<slot>{{player.fallback}}</slot></template>\n<div id='rows'>{{for row in people}}<x-row player='{{row}}'>!</x-row>{{/for}}</div>",
    );
    let mut binds = Bindings::new();
    let inactive = Data::map([("active", false.into())]);
    let active = Data::map([("active", true.into())]);
    let people = binds.var(Data::List(vec![inactive.clone(), active.clone(), active]));
    let model = Model::new(&binds);
    model.data("people", &people);
    bind(&model, &mut binds, &mut doc);
    let rows = doc.element_by_id("rows").unwrap();
    assert_eq!(doc.text_content(rows), "-!-!-!");
    let warnings = doc.diagnostics();
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    assert!(warnings[0].message.contains("`player.info.name`"));
    people.set(Data::List(vec![inactive]));
    binds.flush(&mut doc);
    assert_eq!(doc.text_content(rows), "-!");
    assert!(doc.diagnostics().is_empty());
}

#[test]
fn missing_record_fields_warn_only_if_the_expression_reaches_them() {
    let mut doc = open(
        "<template name='x-card'>{{job.title ?? job.backup}} {{if job.done}}{{job.owner}}{{/if}}</template><x-card job='{{task}}'/>",
    );
    let mut binds = Bindings::new();
    let record = binds.var(task("First", false));
    let model = Model::new(&binds);
    model.record("task", &record);
    bind(&model, &mut binds, &mut doc);
    assert!(doc.diagnostics().is_empty());
    record.set(task("Second", true));
    binds.flush(&mut doc);
    let warnings = doc.diagnostics();
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    assert!(warnings[0].message.contains("`job.owner`"));
    record.set(task("Third", false));
    binds.flush(&mut doc);
    assert!(doc.diagnostics().is_empty());
}

#[test]
fn a_required_read_still_counts_beside_a_default_and_a_typo_suggests_the_input() {
    let mut doc =
        open("<template name='x-card'>{{title ?? 'First'}}{{title}}</template><x-card id='host' titel='Ada'/>");
    let mut binds = Bindings::new();
    let model = Model::new(&binds);
    let root = doc.tree().root();
    let bound = model.bind(&mut binds, &mut doc, root);
    assert!(
        bound.errors.iter().any(|e| e.message.contains("did you mean `title`?")),
        "{:?}",
        bound.errors
    );
    assert!(!model.is_optional("title"));
    assert_eq!(doc.text_content(doc.element_by_id("host").unwrap()), "First");
    assert_eq!(model.take_problems().len(), 1);
}

#[test]
fn mistakes_are_reported_where_they_were_written() {
    for (html, expected) in [
        ("<x-missing/>", "unknown component"),
        (
            "<template name='x-a'>{{text}}</template><x-a bind:text='{{label}}'/>",
            "editable control",
        ),
        (
            "<template name='x-a'><input value='{{text}}'></template><x-a bind:text='{{label + 1}}'/>",
            "writable name",
        ),
        (
            "<template name='x-a'><input value='{{text}}'></template><x-a text='b' bind:text='{{label}}'/>",
            "only once",
        ),
        ("<div bind:value='{{label}}'></div>", "template instance"),
        ("<b>{{$event}}</b>", "with a payload"),
        (
            r#"<template name="x-a"><button on:activated="{{emit('pick')}}"></button></template><x-a on:pick="{{go($event)}}"/>"#,
            "with a payload",
        ),
        (
            r#"<template name="x-a"><button on:activated="{{emit('pick', 1, 2)}}"></button></template><x-a/>"#,
            "at most one payload",
        ),
        (
            "<template name='x-label'>{{label}}</template><x-label lable='Wrong'/>",
            "unknown input `lable`",
        ),
        (
            "<template name='x-icon'>Icon</template><x-icon>Lost</x-icon>",
            "default `<slot>`",
        ),
        (
            "<template name='x-icon'><slot></slot></template><x-icon><b slot='lost'>Lost</b></x-icon>",
            "slot named `lost`",
        ),
        (
            "<template name='x-a'><x-b/></template><template name='x-b'><x-a/></template><x-a/>",
            "recursive template",
        ),
        (
            "<template name='x-a'><button on:activated=\"{{emit(label)}}\"></button></template><x-a/>",
            "literal event name",
        ),
        (
            "<template name='x-a'><button on:activated=\"{{emit('pick')}}\"></button></template><x-a on:pik='{{go()}}'/>",
            "no event",
        ),
    ] {
        let mut doc = open(html);
        let mut binds = Bindings::new();
        let model = Model::new(&binds);
        model.value("label", &binds.var("Page".to_string()));
        let root = doc.tree().root();
        let errors = model.bind(&mut binds, &mut doc, root).errors;
        assert!(
            errors
                .iter()
                .any(|e| e.message.contains("model.html:") && e.message.contains(expected)),
            "{html}: {errors:?}"
        );
    }
}
