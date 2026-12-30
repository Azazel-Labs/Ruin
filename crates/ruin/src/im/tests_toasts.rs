//! Tests of toasts: how long they stay, what stops their time, and what closes them.

use crate::document::{Input, Pointer, User};

use super::tests_tools::{center, click, mounted, update};
use super::*;

fn frame(doc: &mut Document, cx: &mut Context, toasts: &mut Toasts) {
    cx.frame(doc, |ui| ui.toasts(toasts));
    assert!(cx.problems().is_empty(), "{:?}", cx.problems());
    update(doc);
}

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
fn a_toast_goes_when_its_time_is_up() {
    let (mut doc, mut cx) = mounted();
    let mut toasts = Toasts::new();
    frame(&mut doc, &mut cx, &mut toasts);
    assert_eq!((doc.next_frame_at(), doc.is_animating()), (None, false));
    toasts.show("Saved");
    toasts.show(Toast::new("Built").seconds(2.0));
    toasts.show(Toast::new("No signal").level(Level::Error).stays());
    frame(&mut doc, &mut cx, &mut toasts);
    assert_eq!(shown(&doc), ["Saved", "Built", "No signal"]);
    // A host that sleeps until the page changes wakes for each, and not for the one that stays.
    for left in [&["Saved", "No signal"][..], &["No signal"]] {
        let at = doc.next_frame_at().unwrap();
        doc.set_time(at - 0.1);
        frame(&mut doc, &mut cx, &mut toasts);
        assert_eq!(shown(&doc).len(), left.len() + 1);
        doc.set_time(at);
        frame(&mut doc, &mut cx, &mut toasts);
        assert_eq!(shown(&doc), left);
    }
    assert_eq!(doc.time(), 5.0);
    doc.set_time(60.0);
    frame(&mut doc, &mut cx, &mut toasts);
    assert_eq!((shown(&doc).len(), toasts.len(), doc.next_frame_at()), (1, 1, None));
}

#[test]
fn the_pointer_on_a_toast_stops_the_time_of_all() {
    let (mut doc, mut cx) = mounted();
    let mut toasts = Toasts::new();
    toasts.show("One");
    toasts.show("Two");
    frame(&mut doc, &mut cx, &mut toasts);
    doc.set_time(4.0);
    frame(&mut doc, &mut cx, &mut toasts);
    let one = named(&doc, "ru-toast")[0];
    let (x, y) = center(&doc, one);
    doc.input(User::FIRST, Input::PointerMove(Pointer::mouse(x, y)));
    frame(&mut doc, &mut cx, &mut toasts);
    doc.set_time(100.0);
    frame(&mut doc, &mut cx, &mut toasts);
    assert_eq!(shown(&doc), ["One", "Two"]);
    doc.input(User::FIRST, Input::PointerMove(Pointer::mouse(5.0, 5.0)));
    frame(&mut doc, &mut cx, &mut toasts);
    assert_eq!(doc.next_frame_at(), Some(101.0));
    doc.set_time(101.0);
    frame(&mut doc, &mut cx, &mut toasts);
    assert!(shown(&doc).is_empty() && toasts.is_empty());
}

#[test]
fn a_toast_is_closed_by_its_button_or_by_the_app() {
    let (mut doc, mut cx) = mounted();
    let mut toasts = Toasts::new();
    toasts.show("One");
    let two = toasts.show("Two");
    toasts.show("Three");
    frame(&mut doc, &mut cx, &mut toasts);
    let close = named(&doc, "ru-toast-close")[0];
    let at = center(&doc, close);
    click(&mut doc, at);
    frame(&mut doc, &mut cx, &mut toasts);
    assert_eq!(shown(&doc), ["Two", "Three"]);
    assert!(toasts.dismiss(two) && !toasts.dismiss(two));
    frame(&mut doc, &mut cx, &mut toasts);
    assert_eq!(shown(&doc), ["Three"]);
    // A list begun anew has nothing of the one before.
    toasts = Toasts::new();
    toasts.show("Four");
    frame(&mut doc, &mut cx, &mut toasts);
    assert_eq!(shown(&doc), ["Four"]);
}
