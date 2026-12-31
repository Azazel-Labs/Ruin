//! Tests of modal windows: what opens and closes one, where the focus goes, and what Escape is for.

use crate::document::{Button, Input, Key, User};

use super::tests_tools::{center, click, down, mounted, update};
use super::*;

#[derive(Default)]
struct App {
    open: bool,
    called: bool,
    at: usize,
    amount: f32,
}

fn frame(doc: &mut Document, cx: &mut Context, app: &mut App) {
    cx.frame(doc, |ui| {
        app.open |= ui.button("Ask").clicked();
        if app.called {
            ui.modal("Quit?", &mut app.open, |ui| {
                ui.combo("Mode", &mut app.at, &["Slow", "Fast"]);
                ui.slider("Amount", &mut app.amount, 0.0..=1.0);
                ui.button("Stay");
            });
        }
    });
    assert!(cx.problems().is_empty(), "{:?}", cx.problems());
    update(doc);
}

fn settle(doc: &mut Document, cx: &mut Context, app: &mut App) {
    (0..4).for_each(|_| frame(doc, cx, app));
}

fn escape(doc: &mut Document) {
    for down in [true, false] {
        let key = Key::Escape;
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

fn named(doc: &Document, class: &str) -> NodeId {
    let class = doc.atoms().get(class).unwrap();
    let tree = doc.tree();
    tree.descendants(tree.root())
        .find(|&n| tree.element(n).is_some_and(|e| e.has_class(class)))
        .unwrap()
}

/// A page with the window open, by a click of its button.
fn opened() -> (Document, Context, App, NodeId) {
    let (mut doc, mut cx) = mounted();
    let mut app = App {
        called: true,
        ..App::default()
    };
    frame(&mut doc, &mut cx, &mut app);
    let ask = named(&doc, "ru-button");
    let at = center(&doc, ask);
    click(&mut doc, at);
    settle(&mut doc, &mut cx, &mut app);
    let modal = named(&doc, "ru-modal");
    assert!(app.open && doc.is_modal(modal));
    (doc, cx, app, ask)
}

#[test]
fn escape_closes_a_modal_and_the_focus_goes_back() {
    let (mut doc, mut cx, mut app, ask) = opened();
    let modal = named(&doc, "ru-modal");
    let focused = doc.focused(User::FIRST).unwrap();
    assert!(doc.tree().is_inside(focused, modal));
    // What's under it isn't there to click.
    click(&mut doc, (3.0, 3.0));
    settle(&mut doc, &mut cx, &mut app);
    assert!(app.open);
    escape(&mut doc);
    settle(&mut doc, &mut cx, &mut app);
    assert!(!app.open && !doc.is_modal(modal));
    assert_eq!(doc.focused(User::FIRST), Some(ask));
}

#[test]
fn its_button_or_the_app_closes_a_modal() {
    let (mut doc, mut cx, mut app, ask) = opened();
    let modal = named(&doc, "ru-modal");
    let close = named(&doc, "ru-close");
    let at = center(&doc, close);
    click(&mut doc, at);
    settle(&mut doc, &mut cx, &mut app);
    assert!(!app.open && !doc.is_modal(modal));
    app.open = true;
    settle(&mut doc, &mut cx, &mut app);
    assert!(doc.is_modal(modal));
    app.open = false;
    settle(&mut doc, &mut cx, &mut app);
    assert!(!doc.is_modal(modal));
    assert_eq!(doc.focused(User::FIRST), Some(ask));
}

#[test]
fn a_modal_no_longer_built_gives_the_focus_back() {
    let (mut doc, mut cx, mut app, ask) = opened();
    app.called = false;
    settle(&mut doc, &mut cx, &mut app);
    assert_eq!(doc.focused(User::FIRST), Some(ask));
    let at = center(&doc, ask);
    click(&mut doc, at);
    frame(&mut doc, &mut cx, &mut app);
    assert!(app.open);
}

#[test]
fn escape_is_first_for_a_popup_or_a_drag_in_a_modal() {
    let (mut doc, mut cx, mut app, _) = opened();
    let pick = named(&doc, "ru-pick");
    let at = center(&doc, pick);
    click(&mut doc, at);
    settle(&mut doc, &mut cx, &mut app);
    escape(&mut doc);
    settle(&mut doc, &mut cx, &mut app);
    assert!(app.open);
    let rail = named(&doc, "ru-slider");
    let at = center(&doc, rail);
    down(&mut doc, at, Button::Primary);
    settle(&mut doc, &mut cx, &mut app);
    escape(&mut doc);
    settle(&mut doc, &mut cx, &mut app);
    assert!(app.open);
    let at = center(&doc, rail);
    click(&mut doc, at);
    settle(&mut doc, &mut cx, &mut app);
    escape(&mut doc);
    settle(&mut doc, &mut cx, &mut app);
    assert!(!app.open);
}
