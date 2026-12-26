use crate::components::{Made, SPIN, SpinControl};
use crate::document::{FocusFrom, Input, Key, User};

use crate::widgets::{
    SpinSpec,
    tests_tools::{key, mounted, run},
};

#[test]
fn spin_binding_preserves_pending_text_and_commits_once() {
    let (mut doc, mut ui) = mounted();
    let model = ui.var(1.0f64);
    let root = doc.element_by_id("ui").unwrap();
    let spec = SpinSpec::new(0.5, 0.0, 20.0, 1).unwrap();
    let node = ui.spin(&mut doc, root, "Number", &model, spec);
    run(&mut ui, &mut doc);
    let made = Made::find(&doc, node, &SPIN);
    let parts = SpinControl::from_parts(&doc, made.body.unwrap(), made.handle.unwrap());
    doc.focus(User::FIRST, Some(parts.field), FocusFrom::Keyboard);
    doc.select_all(User::FIRST);
    doc.input(User::FIRST, Input::Text("2.34"));
    run(&mut ui, &mut doc);
    assert_eq!(model.peek(), 1.0);
    model.set(4.0);
    run(&mut ui, &mut doc);
    assert_eq!(doc.value(parts.field), Some("2.34"));
    key(&mut doc, Key::Enter);
    run(&mut ui, &mut doc);
    assert_eq!(model.peek(), 2.3);
    key(&mut doc, Key::Up);
    run(&mut ui, &mut doc);
    assert_eq!(model.peek(), 2.8);
    doc.select_all(User::FIRST);
    doc.input(User::FIRST, Input::Text("19"));
    key(&mut doc, Key::Escape);
    run(&mut ui, &mut doc);
    assert_eq!((model.peek(), doc.value(parts.field)), (2.8, Some("2.8")));
    doc.select_all(User::FIRST);
    doc.input(User::FIRST, Input::Text("5"));
    doc.focus(User::FIRST, Some(parts.decrease), FocusFrom::Keyboard);
    key(&mut doc, Key::Enter);
    run(&mut ui, &mut doc);
    assert_eq!(model.peek(), 4.5);
    run(&mut ui, &mut doc);
    assert_eq!(model.peek(), 4.5, "non-consuming events are processed once");
    doc.focus(User::FIRST, Some(parts.field), FocusFrom::Keyboard);
    doc.select_all(User::FIRST);
    doc.input(User::FIRST, Input::Text("12.26"));
    doc.focus(User::FIRST, None, FocusFrom::Script);
    run(&mut ui, &mut doc);
    assert_eq!(model.peek(), 12.3);
    model.set(8.0);
    ui.flush(&mut doc);
    assert_eq!(doc.value(parts.field), Some("8.0"));
    run(&mut ui, &mut doc);
    assert_eq!(
        doc.update(super::tests_tools::viewport()),
        crate::document::Damage::None
    );
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
}

#[test]
fn spin_is_available_in_the_retained_widget_macro() {
    let (mut doc, mut ui) = mounted();
    let number = ui.var(2.0f64);
    let root = doc.element_by_id("ui").unwrap();
    {
        let (ui, doc) = (&mut ui, &mut doc);
        crate::widgets::ui! { ui, doc, root; [number] spin("Number", number, SpinSpec::default()) }
    }
    run(&mut ui, &mut doc);
    assert!(doc.diagnostics().is_empty());
}

#[test]
fn removing_a_spin_scope_releases_its_handlers_bindings_and_tick() {
    let (mut doc, mut ui) = mounted();
    let baseline = ui.counts();
    let shown = ui.var(true);
    let model = ui.var(2.0f64);
    let visible = shown.clone();
    let value = model.clone();
    let root = ui.root();
    ui.show_if(
        &mut doc,
        root,
        move || visible.get(),
        move |ui, doc, parent| {
            ui.spin(doc, parent, "Number", &value, SpinSpec::default());
        },
    );
    run(&mut ui, &mut doc);
    assert_eq!(ui.ticks.len(), 1);
    shown.set(false);
    run(&mut ui, &mut doc);
    let (bindings, handlers, scopes) = ui.counts();
    assert_eq!((bindings, handlers, scopes), (baseline.0 + 1, baseline.1, baseline.2));
    assert!(ui.ticks.is_empty());
    model.set(10.0);
    run(&mut ui, &mut doc);
    assert_eq!(
        doc.tree().children(root).count(),
        1,
        "only the conditional anchor remains"
    );
}
