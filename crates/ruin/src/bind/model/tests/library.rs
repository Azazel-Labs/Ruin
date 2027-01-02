use super::*;
use crate::bind::{ComponentEvent, ComponentLibrary};
use crate::reconcile::{Element, Reconciler};
use crate::{Change, Event, EventKind, NodeId};

fn find(doc: &Document, parent: NodeId, name: &str) -> NodeId {
    doc.tree()
        .descendants(parent)
        .find(|&n| doc.tag_name(n) == Some(name))
        .unwrap()
}

#[test]
fn one_file_serves_markup_and_a_frontend_without_interpreting_its_strings() {
    let mut doc = open(
        "<link rel=components href='cards.html'><main><x-card hp='{{amount}}' label='HTML'/></main><aside></aside>",
    );
    let root = doc.tree().root();
    assert!(ComponentLibrary::new(&doc, root).is_err());
    doc.load_components(
        "cards.html",
        "<template name='x-card'><b>{{label}}</b>{{if hp > 0}}<i>{{hp + 1}}</i>{{/if}}</template>",
    );
    let mut library = ComponentLibrary::new(&doc, root).unwrap();
    let mut binds = Bindings::new();
    let model = Model::new(&binds);
    model.value("amount", &binds.var(12));
    let main = find(&doc, root, "main");
    assert!(library.bind(&model, &mut binds, &mut doc, main).errors.is_empty());
    assert_eq!(doc.text_content(main), "HTML13");

    let host = doc
        .create_element(find(&doc, root, "aside"), None, "x-card", &[])
        .unwrap();
    let inputs = [("hp", 7.into()), ("label", "{{amount}}<b>!".into())];
    assert_eq!(library.show(&mut doc, host, &inputs), Ok(Change::Changed));
    let label = find(&doc, host, "b");
    assert!(doc.written_at(label).unwrap().starts_with("cards.html:"));
    assert_eq!(doc.text_content(host), "{{amount}}<b>!8");
    assert_eq!(library.show(&mut doc, host, &inputs), Ok(Change::Unchanged));
    library
        .show(&mut doc, host, &[("label", "Ruin".into()), ("hp", 0.into())])
        .unwrap();
    assert_eq!(find(&doc, host, "b"), label);
    assert_eq!(doc.text_content(host), "Ruin");
    assert_eq!(doc.text_content(main), "HTML13");
    assert_fresh(
        &mut doc,
        "<main><x-card hp='12' label='HTML'><b>HTML</b><i>13</i></x-card></main><aside><x-card><b>Ruin</b></x-card></aside>",
    );
}

#[test]
fn field_warnings_belong_to_each_host_even_when_the_program_is_shared() {
    let mut doc = open(
        "<template name='x-card'>{{if show}}{{player.name}}{{player.title ?? player.rank ?? 'Guest'}}{{for p in player.items}}{{p.id}}{{/for}}{{/if}}<button>Open</button></template><x-card id='a'/><x-card id='b'/>",
    );
    let mut library = ComponentLibrary::new(&doc, doc.tree().root()).unwrap();
    let a = doc.element_by_id("a").unwrap();
    let b = doc.element_by_id("b").unwrap();
    let incomplete = [("player", Data::Map(vec![])), ("show", true.into())];
    let player = Data::map([("name", "Ada".into()), ("items", Data::List(vec![]))]);
    let complete = [("player", player), ("show", true.into())];
    library.show(&mut doc, a, &incomplete).unwrap();
    let button = find(&doc, a, "button");
    library.show(&mut doc, b, &complete).unwrap();
    assert_eq!(library.missing_fields(a), ["player.items", "player.name"]);
    assert!(library.missing_inputs(a).is_empty());
    assert!(library.missing_fields(b).is_empty());
    assert_eq!(doc.text_content(b), "AdaGuestOpen");
    assert_eq!(library.show(&mut doc, a, &incomplete), Ok(Change::Unchanged));
    assert_eq!(library.missing_fields(a), ["player.items", "player.name"]);
    library.show(&mut doc, a, &complete).unwrap();
    library.show(&mut doc, b, &incomplete).unwrap();
    assert!(library.missing_fields(a).is_empty());
    assert_eq!(find(&doc, a, "button"), button);
    assert_eq!(library.missing_fields(b), ["player.items", "player.name"]);
    library
        .show(&mut doc, b, &[("player", Data::Map(vec![])), ("show", false.into())])
        .unwrap();
    assert!(library.missing_fields(b).is_empty());
    assert!(doc.diagnostics().is_empty());
}

#[test]
fn an_editor_can_inspect_a_linked_template_before_mounting_it() {
    let mut doc = open("<link rel=components href='menu.html'><main></main>");
    doc.load_components("menu.html",r#"
        <template name="x-row"><button on:activated="{{emit('select', row.id)}}">{{row.name}}</button><slot name="private"></slot></template>
        <template name="x-menu"><slot name="heading">{{title}}</slot>
        <input value="{{query}}">
        {{for row, i in rows key row.id}}
            <x-row row="{{row}}" on:select="{{emit('pick', $event)}}"><slot slot="private">{{i}}</slot></x-row>
        {{/for}}
        {{if clearable}}<button on:activated="{{emit('clear')}}">Clear</button>{{/if}}
        <slot name="heading"></slot>
        </template>"#);
    let library = ComponentLibrary::new(&doc, doc.tree().root()).unwrap();
    let before = doc.tree().descendants(doc.tree().root()).count();
    assert_eq!(library.names(), ["x-menu", "x-row"]);
    let info = library.describe(&doc, "x-menu").unwrap();
    assert_eq!(info.inputs, ["clearable", "query", "rows", "title"]);
    assert_eq!(info.editable, ["query"]);
    assert_eq!(info.slots, ["", "heading"]);
    assert_eq!(info.events, ["clear", "pick"]);
    assert_eq!(info.payloads, ["pick"]);
    assert_eq!(library.describe(&doc, "x-row").unwrap().events, ["select"]);
    assert_eq!(doc.tree().descendants(doc.tree().root()).count(), before);
    assert!(library.describe(&doc, "x-unknown").is_err());
}

#[test]
fn inspection_finds_an_input_that_only_a_row_reads() {
    let doc =
        open(r#"<template name="x-prices">{{for item in items}}<b>{{item.name}} {{currency}}</b>{{/for}}</template>"#);
    let library = ComponentLibrary::new(&doc, doc.tree().root()).unwrap();
    let info = library.describe(&doc, "x-prices").unwrap();
    assert_eq!(info.inputs, ["currency", "items"]);
}

#[test]
fn inspection_reports_bad_definitions_at_their_source() {
    let mut doc = open("<link rel=components href='menu.html'>");
    doc.load_components(
        "menu.html",
        r#"<template name="x-bad"><button on:activated="{{emit(event)}}"></button></template>"#,
    );
    let library = ComponentLibrary::new(&doc, doc.tree().root()).unwrap();
    let errors = library.describe(&doc, "x-bad").unwrap_err();
    assert!(
        errors
            .iter()
            .any(|e| e.message.contains("menu.html:") && e.message.contains("literal event name")),
        "{errors:?}"
    );
}

#[test]
fn introspection_and_shared_templates_agree_about_omitted_inputs() {
    let mut doc = open(
        r#"<template name="x-card"><b>{{title ?? 'Hero'}}</b>{{if visible ?? true}}{{player.name}}{{/if}}<button on:activated="{{emit('pick', selection ?? player)}}">Pick</button></template><main></main>"#,
    );
    let mut library = ComponentLibrary::new(&doc, doc.tree().root()).unwrap();
    let info = library.describe(&doc, "x-card").unwrap();
    assert_eq!(info.required, ["player"]);
    assert_eq!(info.optional, ["selection", "title", "visible"]);
    assert_eq!(
        info.defaults,
        [
            ("selection".into(), "player".into()),
            ("title".into(), "'Hero'".into()),
            ("visible".into(), "true".into())
        ]
    );
    let main = find(&doc, doc.tree().root(), "main");
    for name in ["Ada", "Ben"] {
        let host = doc.create_element(main, None, "x-card", &[]).unwrap();
        let player = Data::map([("name", name.into())]);
        let inputs = [("player", player.clone())];
        library.show(&mut doc, host, &inputs).unwrap();
        let button = find(&doc, host, "button");
        assert_eq!(doc.text_content(host), format!("Hero{name}Pick"));
        let event = Event::new(User::FIRST, button, EventKind::Activated);
        assert_eq!(
            library.take_events_with_payload(&doc, &[event])[0].1,
            Some(player.clone())
        );
        library
            .show(
                &mut doc,
                host,
                &[("player", player), ("title", "".into()), ("visible", false.into())],
            )
            .unwrap();
        assert_eq!(doc.text_content(host), "Pick");
        library.show(&mut doc, host, &inputs).unwrap();
        assert_eq!(find(&doc, host, "button"), button);
    }
}

#[test]
fn a_cached_binding_still_checks_the_nested_target() {
    let mut doc = open(
        "<template name='x-field'><input value='{{value}}'></template><template name='x-settings'><x-field bind:value='{{settings.name}}'/></template><main></main>",
    );
    let mut library = ComponentLibrary::new(&doc, doc.tree().root()).unwrap();
    let main = find(&doc, doc.tree().root(), "main");
    let [a, b] = [(); 2].map(|_| doc.create_element(main, None, "x-settings", &[]).unwrap());
    library
        .show(&mut doc, a, &[("settings", Data::map([("name", "Ada".into())]))])
        .unwrap();
    let error = library
        .show(&mut doc, b, &[("settings", Data::Map(vec![]))])
        .unwrap_err();
    assert!(error[0].message.contains("writable"));
}

#[test]
fn identical_calls_share_instructions_and_validate_each_hosts_values() {
    use super::super::blocks::PLANS;
    let mut doc = open(
        r#"<template name="x-menu"><b>{{heading}}</b>{{for item in rows key item}}<button on:activated="{{emit('pick', item)}}">{{item}}</button>{{/for}}<slot>Empty</slot></template><main></main>"#,
    );
    let mut library = ComponentLibrary::new(&doc, doc.tree().root()).unwrap();
    let main = find(&doc, doc.tree().root(), "main");
    let [a, b, c] = [(); 3].map(|_| doc.create_element(main, None, "x-menu", &[]).unwrap());
    let rows = |text: &str| Data::List(vec![text.into()]);
    PLANS.set(0);
    library
        .show(&mut doc, a, &[("heading", "A".into()), ("rows", rows("Bow"))])
        .unwrap();
    library
        .show(&mut doc, b, &[("rows", rows("Axe")), ("heading", "B".into())])
        .unwrap();
    assert_eq!(doc.text_content(a), "ABowEmpty");
    assert_eq!(doc.text_content(b), "BAxeEmpty");
    let bad = [("rows", 1.into()), ("heading", "C".into())];
    for id in [a, c] {
        let errors = library.show(&mut doc, id, &bad).unwrap_err();
        assert!(errors[0].message.contains("isn't a list"));
    }
    assert_eq!(doc.text_content(a), "ABowEmpty");
    assert_eq!(doc.text_content(c), "");
    let event = Event::new(User::FIRST, find(&doc, b, "button"), EventKind::Activated);
    assert_eq!(
        library.take_events_with_payload(&doc, &[event]),
        [(
            ComponentEvent {
                host: b,
                name: "pick".into()
            },
            Some("Axe".into())
        )]
    );
    let b_inputs = [("rows", rows("Axe")), ("heading", "B".into())];
    library
        .show_with(&mut doc, b, &b_inputs, &[""], |_, doc, _, out| {
            out.text(doc, "Filled")?;
            Ok(())
        })
        .unwrap();
    assert_eq!(doc.text_content(b), "BAxeFilled");
    library.show(&mut doc, b, &b_inputs).unwrap();
    assert_eq!(doc.text_content(b), "BAxeEmpty");
    assert_eq!(PLANS.get(), 2, "one program per set of inputs and filled slots");
}

#[test]
fn focus_edits_and_forwarded_events_stay_with_the_keyed_host() {
    let mut doc = open(
        r#"<template name="x-panel"><input value="{{title}}"><x-act on:choose="{{emit('pick')}}"/></template>
        <template name="x-act"><button on:activated="{{emit('choose')}}">Select</button></template><main></main>"#,
    );
    let mut library = ComponentLibrary::new(&doc, doc.tree().root()).unwrap();
    let mut ui = Reconciler::new(find(&doc, doc.tree().root(), "main"));
    let mut draw = |doc: &mut Document, library: &mut ComponentLibrary, keys: &[&str]| {
        ui.begin(doc).unwrap();
        let mut ids = vec![];
        for &key in keys {
            let host = ui.open(doc, &Element::new("x-panel").key(key)).unwrap();
            library.show(doc, host, &[("title", key.into())]).unwrap();
            ids.push(host);
            ui.close(doc);
        }
        ui.end(doc);
        library.finish(doc);
        doc.update(viewport());
        ids
    };
    let ids = draw(&mut doc, &mut library, &["Ada", "Bo"]);
    let a = ids[0];
    let input = find(&doc, a, "input");
    doc.focus(User::FIRST, Some(input), FocusFrom::Script);
    assert_eq!(draw(&mut doc, &mut library, &["Bo", "Ada"]), [ids[1], a]);
    assert_eq!(doc.focused(User::FIRST), Some(input));
    assert!(library.emits(a, "pick"));
    assert!(!library.emits(a, "choose"));
    doc.set_value(input, "Edited");
    let click = |host| Event::new(User::FIRST, find(&doc, host, "button"), EventKind::Activated);
    let events = [
        click(ids[1]),
        Event::new(User::FIRST, input, EventKind::Edited),
        click(a),
    ];
    assert_eq!(
        library.take_events(&doc, &events),
        [
            ComponentEvent {
                host: ids[1],
                name: "pick".into()
            },
            ComponentEvent {
                host: a,
                name: "pick".into()
            },
        ]
    );
    assert_eq!(library.input(a, "title"), Some("Edited".into()));
    assert!(library.editable(a, "title"));
    assert_eq!(library.take_edits(), [(a, "title".into(), "Edited".into())]);
    assert!(library.take_edits().is_empty());
    assert_eq!(library.input(ids[1], "title"), Some("Bo".into()));
    draw(&mut doc, &mut library, &["Bo"]);
    assert_eq!(library.input(a, "title"), None);
    assert!(library.take_events(&doc, &events[1..]).is_empty());
}

#[test]
fn adjacent_slots_follow_the_active_branch_and_keyed_rows_without_wrappers() {
    let mut doc = open(
        "<template name='x-list'><div>{{for row in rows key row.id}}<b>{{row.id}}</b>{{if row.show}}<slot name='lead'></slot>{{/if}}<slot></slot>!{{/for}}<slot name='end'>Done</slot></div></template><main></main>",
    );
    let root = doc.tree().root();
    let mut library = ComponentLibrary::new(&doc, root).unwrap();
    let host = doc
        .create_element(find(&doc, root, "main"), None, "x-list", &[])
        .unwrap();
    let row = |id: &str, show: bool| Data::map([("id", id.into()), ("show", show.into())]);
    let mut draw = |doc: &mut Document, rows: Vec<Data>, text: &str, slots: &[&str]| {
        library
            .show_with(doc, host, &[("rows", rows.into())], slots, |_, doc, name, out| {
                if name == "lead" {
                    out.text(doc, ">>")?;
                } else {
                    out.open(doc, &Element::new("em"))?;
                    out.text(doc, text)?;
                    out.close(doc);
                }
                Ok(())
            })
            .unwrap();
    };
    draw(&mut doc, vec![row("A", true), row("B", false)], "one", &["lead", ""]);
    assert_eq!(doc.text_content(host), "A>>one!Bone!Done");
    let first = find(&doc, host, "em");
    draw(&mut doc, vec![row("B", true), row("A", false)], "two", &["lead", ""]);
    assert_eq!(doc.text_content(host), "B>>two!Atwo!Done");
    let parent = find(&doc, host, "div");
    assert_eq!(doc.tree().node(first).parent(), Some(parent));
    assert_eq!(
        doc.tree()
            .children(parent)
            .filter(|&n| doc.tag_name(n) == Some("em"))
            .last(),
        Some(first)
    );
    assert_fresh(
        &mut doc,
        "<main><x-list><div><b>B</b>&gt;&gt;<em>two</em>!<b>A</b><em>two</em>!Done</div></x-list></main>",
    );
    draw(&mut doc, vec![row("A", true), row("B", true)], "three", &[""]);
    assert_eq!(find(&doc, host, "em"), first);
    assert_eq!(doc.text_content(host), "Athree!Bthree!Done");
    assert_fresh(
        &mut doc,
        "<main><x-list><div><b>A</b><em>three</em>!<b>B</b><em>three</em>!Done</div></x-list></main>",
    );
}

#[test]
fn changing_input_and_slot_names_keeps_focus_and_the_other_slots_children() {
    let mut doc = open(
        "<template name='x-card'><slot name='start'></slot><input id='draft' value='seed'><slot name='heading'><b>{{caption}}</b>!</slot><slot></slot><i>{{count}}</i></template><x-card id='card'></x-card>",
    );
    let mut library = ComponentLibrary::new(&doc, doc.tree().root()).unwrap();
    let host = doc.element_by_id("card").unwrap();
    let draw = |library: &mut ComponentLibrary, doc: &mut Document, inputs: &[(&str, Data)], slots: &[&str]| {
        library.show_with(doc, host, inputs, slots, |_, doc, name, out| {
            match name {
                "" => {
                    out.open(doc, &Element::new("input").attrs(&[("id", "projected")]))?;
                    out.close(doc);
                }
                "start" => {
                    out.text(doc, "Start")?;
                }
                "heading" => {
                    out.text(doc, "Title")?;
                }
                _ => unreachable!(),
            }
            Ok(())
        })
    };
    let small = [("count", 1.into())];
    let large = [("count", 2.into()), ("caption", "Fallback".into())];
    let slots = ["heading", ""];
    draw(&mut library, &mut doc, &small, &slots).unwrap();
    doc.update(viewport());
    let draft = doc.element_by_id("draft").unwrap();
    let projected = doc.element_by_id("projected").unwrap();
    let count = find(&doc, host, "i");
    doc.focus(User::FIRST, Some(draft), FocusFrom::Script);
    doc.set_value(draft, "half typed");
    doc.set_value(projected, "still here");
    let check = |doc: &mut Document, prefix: &str, heading: &str, total: i32| {
        doc.update(viewport());
        assert_eq!(
            doc.text_content(host),
            format!("{prefix}half typed{heading}still here{total}")
        );
        assert_eq!(doc.focused(User::FIRST), Some(draft));
        assert_eq!(doc.value(draft), Some("half typed"));
        assert_eq!(doc.value(projected), Some("still here"));
        assert_eq!(doc.element_by_id("projected"), Some(projected));
        assert_eq!(find(doc, host, "i"), count);
    };
    // Only the input names change. The fallback that reads caption is still hidden.
    draw(&mut library, &mut doc, &large, &slots).unwrap();
    check(&mut doc, "", "Title", 2);
    draw(&mut library, &mut doc, &small, &slots).unwrap();
    assert_eq!(library.input(host, "caption"), None);
    check(&mut doc, "", "Title", 1);
    // A malformed call still leaves even the outgoing slot intact.
    assert!(draw(&mut library, &mut doc, &small, &["unknown"]).is_err());
    check(&mut doc, "", "Title", 1);
    // A missing required input warns only when its fallback becomes visible.
    assert!(library.missing_inputs(host).is_empty());
    draw(&mut library, &mut doc, &small, &[""]).unwrap();
    assert_eq!(library.missing_inputs(host), ["caption"]);
    check(&mut doc, "", "!", 1);
    draw(&mut library, &mut doc, &large, &["start", ""]).unwrap();
    assert!(library.missing_inputs(host).is_empty());
    check(&mut doc, "Start", "Fallback!", 2);
    let fallback = find(&doc, host, "b");
    draw(&mut library, &mut doc, &large, &[""]).unwrap();
    check(&mut doc, "", "Fallback!", 2);
    assert_eq!(find(&doc, host, "b"), fallback);
    draw(&mut library, &mut doc, &small, &slots).unwrap();
    check(&mut doc, "", "Title", 1);
    assert!(doc.tree().get(fallback).is_none());
    assert_eq!(
        draw(&mut library, &mut doc, &small, &["", "heading"]),
        Ok(Change::Unchanged)
    );
}

#[test]
fn empty_forwarded_slots_restore_fallback_events_only_once() {
    let mut doc = open(
        r#"<template name="x-inner"><slot><button on:activated="{{emit('pick')}}">Pick</button></slot><em>End</em></template><template name="x-outer"><x-inner on:pick="{{emit('choose')}}"><slot name="action"></slot></x-inner></template><x-outer id="host"></x-outer>"#,
    );
    let mut library = ComponentLibrary::new(&doc, doc.tree().root()).unwrap();
    let host = doc.element_by_id("host").unwrap();
    library.show(&mut doc, host, &[]).unwrap();
    let end = find(&doc, host, "em");
    for _ in 0..3 {
        let old = find(&doc, host, "button");
        library
            .show_with(&mut doc, host, &[], &["action"], |_, doc, _, ui| {
                ui.text(doc, "Override")?;
                Ok(())
            })
            .unwrap();
        assert_eq!(doc.text_content(host), "OverrideEnd");
        assert!(library.emits(host, "choose"));
        assert!(doc.tree().get(old).is_none());
        library.show(&mut doc, host, &[]).unwrap();
        assert_eq!(doc.text_content(host), "PickEnd");
        assert_eq!(find(&doc, host, "em"), end);
        let click = |node| Event::new(User::FIRST, node, EventKind::Activated);
        let events = [click(old), click(find(&doc, host, "button"))];
        assert_eq!(
            library.take_events(&doc, &events),
            [ComponentEvent {
                host,
                name: "choose".into()
            }]
        );
    }
}

#[test]
fn misspellings_and_invalid_mounts_leave_existing_content_alone() {
    let mut doc = open("<template name='x-bar'><b id='hp'>{{hp}}</b></template><x-bar id='bar'></x-bar>");
    let mut library = ComponentLibrary::new(&doc, doc.tree().root()).unwrap();
    let host = doc.element_by_id("bar").unwrap();
    assert_eq!(doc.element_by_id("hp"), None);
    library.show(&mut doc, host, &[("hp", 4.into())]).unwrap();
    assert_eq!(doc.element_by_id("hp"), Some(find(&doc, host, "b")));
    let wrong = library.show(&mut doc, host, &[("ph", 1.into())]).unwrap_err();
    assert!(wrong.iter().any(|e| e.message.contains("unknown input `ph`")));
    let wrong = library
        .show_with(&mut doc, host, &[("hp", 1.into())], &["oops"], |_, _, _, _| Ok(()))
        .unwrap_err();
    assert!(wrong[0].message.contains("slot named `oops`"));
    assert_eq!(doc.text_content(host), "4");
    doc.remove(host).unwrap();
    assert!(library.show(&mut doc, host, &[]).is_err());
    let doc = open("<template name='x-a'></template><template name='x-a'></template>");
    assert!(ComponentLibrary::new(&doc, doc.tree().root()).is_err());
}

#[test]
fn what_a_component_inside_a_template_lacks_is_told_once_at_its_call_there() {
    let mut doc = open(
        "<template name='x-price'>{{gold}}</template>\n<template name='x-shop'>{{title}}<x-price/></template><main id='root'></main>",
    );
    let mut library = ComponentLibrary::new(&doc, doc.tree().root()).unwrap();
    let root = doc.element_by_id("root").unwrap();
    for _ in 0..2 {
        let host = doc.create_element(root, None, "x-shop", &[]).unwrap();
        library.show(&mut doc, host, &[("gold", 7.into())]).unwrap_err();
        library.show(&mut doc, host, &[]).unwrap();
        assert_eq!(library.missing_inputs(host), ["title"]);
        assert_eq!(doc.text_content(host), "");
    }
    let warnings = doc.diagnostics();
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    assert!(warnings[0].message.contains("`gold` on `<x-price>`"), "{warnings:?}");
}
