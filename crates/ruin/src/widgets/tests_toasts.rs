//! Tests of toasts: how long they stay, what closes them, and that waiting for them runs nothing.

use crate::document::{Button, Input, Pointer, User};

use super::tests_tools::{mounted, run};
use super::*;

/// The elements with `class`, in the page's order.
fn named(doc: &Document, class: &str) -> Vec<NodeId> {
    let tree = doc.tree();
    let has = |n: &NodeId| {
        let class = doc.atoms().get(class);
        class.is_some_and(|c| tree.element(*n).is_some_and(|e| e.has_class(c)))
    };
    tree.descendants(tree.root()).filter(has).collect()
}

/// What's shown of the toasts, the oldest first.
fn shown(doc: &Document) -> Vec<String> {
    let label = |n| doc.tree().children(n).next().map(|label| own_text(doc, label));
    named(doc, "ru-toast").into_iter().filter_map(label).collect()
}

fn own_text(doc: &Document, n: NodeId) -> String {
    let tree = doc.tree();
    tree.children(n).filter_map(|c| tree.get(c)?.text()).collect()
}

#[test]
fn toasts_go_by_themselves_or_when_closed() {
    let (mut doc, mut ui) = mounted();
    let at = ui.root();
    let toasts = ui.var(Toasts::new());
    ui.toasts(&mut doc, at, &toasts);
    run(&mut ui, &mut doc);
    assert_eq!(doc.next_frame_at(), None);
    toasts.update(|t| {
        t.show("Saved");
        t.show(Toast::new("No signal").level(Level::Error).stays());
        t.show("Built");
    });
    run(&mut ui, &mut doc);
    assert_eq!(shown(&doc), ["Saved", "No signal", "Built"]);
    // The app hears of its list only when it changes.
    let version = toasts.version();
    doc.set_time(3.0);
    assert_eq!(ui.update(&mut doc), 0);
    assert_eq!((toasts.version(), doc.next_frame_at()), (version, Some(5.0)));
    let close = named(&doc, "ru-toast-close")[0];
    let r = doc.drawn_rect(close).unwrap();
    let pointer = Pointer::mouse(r.x + r.w / 2.0, r.y + r.h / 2.0);
    let button = Button::Primary;
    doc.input(User::FIRST, Input::PointerMove(pointer));
    doc.input(User::FIRST, Input::PointerDown { pointer, button });
    doc.input(User::FIRST, Input::PointerUp { pointer, button });
    run(&mut ui, &mut doc);
    assert_eq!(shown(&doc), ["No signal", "Built"]);
    doc.input(User::FIRST, Input::PointerMove(Pointer::mouse(5.0, 5.0)));
    run(&mut ui, &mut doc);
    run(&mut ui, &mut doc);
    doc.set_time(doc.next_frame_at().unwrap());
    run(&mut ui, &mut doc);
    assert_eq!(
        (shown(&doc), toasts.with(|t| t.len())),
        (vec!["No signal".to_owned()], 1)
    );
    assert_eq!(doc.next_frame_at(), None);
}
