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
    let mut doc =
        open("<link rel=components href='cards.html'><main><x-card hp='{amount}' label='HTML'/></main><aside></aside>");
    let root = doc.tree().root();
    assert!(ComponentLibrary::new(&doc, root).is_err());
    doc.load_components(
        "cards.html",
        "<template name='x-card'><b>{label}</b>{if hp > 0}<i>{hp + 1}</i>{/if}</template>",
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
    let inputs = [("hp", 7.into()), ("label", "{amount}<b>!".into())];
    assert_eq!(library.show(&mut doc, host, &inputs), Ok(Change::Changed));
    let label = find(&doc, host, "b");
    assert!(doc.written_at(label).unwrap().starts_with("cards.html:"));
    assert_eq!(doc.text_content(host), "{amount}<b>!8");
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
fn focus_edits_and_forwarded_events_stay_with_the_keyed_host() {
    let mut doc = open(
        r#"<template name="x-panel"><input value="{title}"><x-act on:choose="{emit('pick')}"/></template>
        <template name="x-act"><button on:activated="{emit('choose')}">Select</button></template><main></main>"#,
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
    assert_eq!(library.input(ids[1], "title"), Some("Bo".into()));
    draw(&mut doc, &mut library, &["Bo"]);
    assert_eq!(library.input(a, "title"), None);
    assert!(library.take_events(&doc, &events[1..]).is_empty());
}

#[test]
fn adjacent_slots_follow_the_active_branch_and_keyed_rows_without_wrappers() {
    let mut doc = open(
        "<template name='x-list'><div>{for row in rows key row.id}<b>{row.id}</b>{if row.show}<slot name='lead'></slot>{/if}<slot></slot>!{/for}<slot name='end'>Done</slot></div></template><main></main>",
    );
    let root = doc.tree().root();
    let mut library = ComponentLibrary::new(&doc, root).unwrap();
    let host = doc
        .create_element(find(&doc, root, "main"), None, "x-list", &[])
        .unwrap();
    let row = |id: &str, show: bool| Data::map([("id", id.into()), ("show", show.into())]);
    let mut draw = |doc: &mut Document, rows: Vec<Data>, text: &str| {
        library
            .show_with(
                doc,
                host,
                &[("rows", rows.into())],
                &["lead", ""],
                |_, doc, name, out| {
                    if name == "lead" {
                        out.text(doc, ">>")?;
                    } else {
                        out.open(doc, &Element::new("em"))?;
                        out.text(doc, text)?;
                        out.close(doc);
                    }
                    Ok(())
                },
            )
            .unwrap();
    };
    draw(&mut doc, vec![row("A", true), row("B", false)], "one");
    assert_eq!(doc.text_content(host), "A>>one!Bone!Done");
    let first = find(&doc, host, "em");
    draw(&mut doc, vec![row("B", true), row("A", false)], "two");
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
}

#[test]
fn misspellings_and_invalid_mounts_leave_existing_content_alone() {
    let mut doc = open("<template name='x-bar'><b id='hp'>{hp}</b></template><x-bar id='bar'></x-bar>");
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
