//! Keep one component alive through a repeatable mix of edits. Expectations
//! come from the input rows, independent of the reconciler and binding program.
use super::*;
use crate::bind::ComponentLibrary;
use crate::reconcile::Element;
use crate::{Event, EventKind, NodeId};

const MENU: &str = r#"<template name="x-item"><button id="pick-{{entry.id}}" on:activated="{{emit('pick', entry)}}">{{entry.id}}</button><slot>plain</slot></template><template name="x-menu"><b>{{label ?? 'Menu'}}</b><slot name="before">[</slot>{{for item, i in rows key item.id}}{{if item.show}}<i>{{i}}</i>{{/if}}<x-item entry="{{item}}" on:pick="{{emit('choose', $event)}}"><slot></slot></x-item><slot name="after">!</slot>{{/for}}<input id="draft"><em>End</em></template><x-menu id="menu"></x-menu>"#;

fn draw(
    doc: &mut Document,
    library: &mut ComponentLibrary,
    host: NodeId,
    round: usize,
    order: &[usize],
    kept: &mut [Option<NodeId>; 8],
) {
    let mut inputs = vec![];
    let mut slots = vec![];
    let mut text = String::new();
    let mut html = String::from("<x-menu id='menu'><b>");
    let mut expected = |tag: &str, content: &str| {
        text.push_str(content);
        html.push_str(&tag.replace('#', content));
    };
    if round & 1 != 0 {
        inputs.push(("label", "Gear".into()));
        expected("#</b>", "Gear");
    } else {
        expected("#</b>", "Menu");
    }
    if round & 2 != 0 {
        slots.push("before");
        expected("<u>#</u>", "Start");
    } else {
        expected("#", "[");
    }
    if round & 4 != 0 {
        slots.push("");
    }
    if round & 8 != 0 {
        slots.push("after");
    }

    let mut rows = vec![];
    for (i, &id) in order.iter().enumerate() {
        let show = !(id + round).is_multiple_of(3);
        rows.push(Data::map([
            ("id", (id as i32).into()),
            ("show", show.into()),
            ("round", (round as i32).into()),
        ]));
        if show {
            expected("<i>#</i>", &i.to_string());
        }
        expected("<x-item><button>#</button>", &id.to_string());
        if slots.contains(&"") {
            expected("<strong>#</strong></x-item>", "slot");
        } else {
            expected("#</x-item>", "plain");
        }
        if slots.contains(&"after") {
            expected("<u>#</u>", "After");
        } else {
            expected("#", "!");
        }
    }
    inputs.push(("rows", Data::List(rows.clone())));
    if round & 16 != 0 {
        inputs.reverse();
        slots.reverse();
    }
    library
        .show_with(doc, host, &inputs, &slots, |_, doc, name, out| {
            let (tag, text) = match name {
                "before" => ("u", "Start"),
                "after" => ("u", "After"),
                "" => ("strong", "slot"),
                _ => unreachable!(),
            };
            out.open(doc, &Element::new(tag))?;
            out.text(doc, text)?;
            out.close(doc);
            Ok(())
        })
        .unwrap_or_else(|errors| panic!("round {round}: {errors:?}"));
    assert!(library.missing_inputs(host).is_empty());
    assert!(library.missing_fields(host).is_empty());
    expected("<input id='draft'><em>#</em></x-menu>", "End");
    assert_eq!(doc.text_content(host), text, "round {round}, {order:?}");
    for (id, saved) in kept.iter_mut().enumerate() {
        let button = doc.element_by_id(&format!("pick-{id}"));
        if let Some(i) = order.iter().position(|&k| k == id) {
            let node = button.unwrap();
            if let Some(old) = *saved {
                assert_eq!(old, node, "round {round}, key {id}");
            }
            let event = Event::new(User::FIRST, node, EventKind::Activated);
            let heard = library.take_events_with_payload(doc, &[event]);
            assert_eq!(heard.len(), 1, "round {round}, key {id}");
            assert_eq!(heard[0].0.host, host);
            assert_eq!(heard[0].0.name, "choose");
            assert_eq!(heard[0].1.as_ref(), Some(&rows[i]));
        } else {
            assert_eq!(button, None);
            if let Some(old) = *saved {
                assert!(doc.tree().get(old).is_none());
                let stale = Event::new(User::FIRST, old, EventKind::Activated);
                assert!(library.take_events(doc, &[stale]).is_empty());
            }
        }
        *saved = button;
    }
    if round.is_multiple_of(67) {
        assert_fresh(doc, &html);
    }
}

#[test]
fn changing_keys_slots_branches_and_inputs_keeps_the_right_rows_and_actions() {
    let mut doc = open(MENU);
    let host = doc.element_by_id("menu").unwrap();
    let mut library = ComponentLibrary::new(&doc, doc.tree().root()).unwrap();
    let mut kept = [None; 8];
    let mut order = [0, 1, 2, 3, 4, 5, 6, 7];
    let mut seed = 0x5eed_u32;
    let mut next = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 16) as usize
    };
    let mut draft = None;
    for round in 0..1024 {
        for i in 1..order.len() {
            order.swap(i, next() % (i + 1));
        }
        let count = next() % (order.len() + 1);
        draw(&mut doc, &mut library, host, round, &order[..count], &mut kept);
        let input = doc.element_by_id("draft").unwrap();
        assert_eq!(*draft.get_or_insert(input), input, "round {round}");
        assert!(doc.diagnostics().is_empty(), "round {round}: {:?}", doc.diagnostics());
        library.finish(&doc);
    }
}
