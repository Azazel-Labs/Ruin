//! Tests of captions: how long they stay, and that waiting for them runs nothing.

use super::tests_tools::{mounted, run};
use super::*;

/// How many elements have `class`.
fn count(doc: &Document, class: &str) -> usize {
    let tree = doc.tree();
    let Some(class) = doc.atoms().get(class) else { return 0 };
    let has = |n: &NodeId| tree.element(*n).is_some_and(|e| e.has_class(class));
    tree.descendants(tree.root()).filter(has).count()
}

#[test]
fn captions_go_by_themselves_and_hear_of_the_players_wishes() {
    let (mut doc, mut ui) = mounted();
    let at = ui.root();
    let captions = ui.var(Captions::new());
    ui.captions(&mut doc, at, &captions);
    run(&mut ui, &mut doc);
    assert_eq!((count(&doc, "medium"), doc.next_frame_at()), (1, None));
    captions.update(|c| {
        c.show(Caption::new("Run!").speaker("Mara"));
        c.show(Caption::new("[wind howls]").stays());
        c.set_size(CaptionSize::Large);
    });
    run(&mut ui, &mut doc);
    assert_eq!((count(&doc, "ru-caption"), count(&doc, "unnamed")), (2, 1));
    assert_eq!((count(&doc, "medium"), count(&doc, "large")), (0, 1));
    // The app hears of its list only when it changes.
    let version = captions.version();
    doc.set_time(1.0);
    assert_eq!(ui.update(&mut doc), 0);
    assert_eq!((captions.version(), doc.next_frame_at()), (version, Some(2.0)));
    doc.set_time(2.0);
    run(&mut ui, &mut doc);
    run(&mut ui, &mut doc);
    assert_eq!((count(&doc, "ru-caption"), captions.with(Captions::len)), (1, 1));
    assert_eq!(doc.next_frame_at(), None);
}
