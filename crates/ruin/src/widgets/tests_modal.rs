//! Tests of modal windows: what opens and closes one, where the focus goes, and what Escape is for.

use crate::document::{Button, Input, Key, Pointer, User};

use super::tests_tools::{mounted, run};
use super::*;

fn settle(ui: &mut Ui, doc: &mut Document) {
    (0..4).for_each(|_| run(ui, doc));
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

fn click(doc: &mut Document, n: NodeId) {
    let r = doc.drawn_rect(n).unwrap();
    let pointer = Pointer::mouse(r.x + r.w / 2.0, r.y + r.h / 2.0);
    let button = Button::Primary;
    doc.input(User::FIRST, Input::PointerMove(pointer));
    doc.input(User::FIRST, Input::PointerDown { pointer, button });
    doc.input(User::FIRST, Input::PointerUp { pointer, button });
}

fn named(doc: &Document, class: &str) -> NodeId {
    let class = doc.atoms().get(class).unwrap();
    let tree = doc.tree();
    tree.descendants(tree.root())
        .find(|&n| tree.element(n).is_some_and(|e| e.has_class(class)))
        .unwrap()
}

#[test]
fn a_modal_opens_and_closes_with_its_value() {
    let (mut doc, mut ui) = mounted();
    let at = ui.root();
    let (open, mode) = (ui.var(false), ui.var(0));
    let o = open.clone();
    let ask = ui.button(&mut doc, at, "Ask", move |_| o.set(true));
    let body = ui.modal(&mut doc, at, "Quit?", &open);
    let pick = ui.combo(&mut doc, body, "Mode", &mode, &["Slow", "Fast"]);
    settle(&mut ui, &mut doc);
    let modal = named(&doc, "ru-modal");
    assert!(!doc.is_modal(modal));
    click(&mut doc, ask);
    settle(&mut ui, &mut doc);
    assert!(doc.is_modal(modal));
    assert!(doc.tree().is_inside(doc.focused(User::FIRST).unwrap(), modal));
    // Escape closes the picker's list, and then the window.
    let pick = doc.tree().descendants(pick).chain([pick]).find(|&n| {
        let class = doc.atoms().get("ru-pick").unwrap();
        doc.tree().element(n).is_some_and(|e| e.has_class(class))
    });
    click(&mut doc, pick.unwrap());
    settle(&mut ui, &mut doc);
    escape(&mut doc);
    settle(&mut ui, &mut doc);
    assert!(open.peek() && doc.is_modal(modal));
    escape(&mut doc);
    settle(&mut ui, &mut doc);
    assert!(!open.peek() && !doc.is_modal(modal));
    assert_eq!(doc.focused(User::FIRST), Some(ask));
    open.set(true);
    settle(&mut ui, &mut doc);
    let close = named(&doc, "ru-close");
    click(&mut doc, close);
    settle(&mut ui, &mut doc);
    assert!(!open.peek() && !doc.is_modal(modal));
    // Nothing runs while it's closed.
    assert_eq!(ui.update(&mut doc), 0);
}

#[test]
fn a_modal_that_goes_with_its_block_gives_the_focus_back() {
    let (mut doc, mut ui) = mounted();
    let at = ui.root();
    let (there, open) = (ui.var(true), ui.var(false));
    let o = open.clone();
    let ask = ui.button(&mut doc, at, "Ask", move |_| o.set(true));
    let (shown, o) = (there.clone(), open.clone());
    ui! { &mut ui, &mut doc, at; []
        if shown.get() {
            modal("Quit?", o) { button("Stay") => {} }
        }
    };
    settle(&mut ui, &mut doc);
    click(&mut doc, ask);
    settle(&mut ui, &mut doc);
    assert_ne!(doc.focused(User::FIRST), Some(ask));
    there.set(false);
    settle(&mut ui, &mut doc);
    assert_eq!(doc.focused(User::FIRST), Some(ask));
    // Another in its place opens too.
    there.set(true);
    settle(&mut ui, &mut doc);
    assert!(doc.is_modal(named(&doc, "ru-modal")));
}
