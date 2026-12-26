use crate::components::{Made, SPIN, SpinControl};
use crate::document::{FocusFrom, Input, Key, User};

use crate::im::{
    SpinSpec,
    tests_tools::{mounted, update, viewport},
};

#[test]
fn spin_edits_steps_cancels_blurs_and_reuses_unchanged_frames() {
    let (mut doc, mut cx) = mounted();
    let spec = SpinSpec::new(0.25, -10.0, 10.0, 2).unwrap();
    let mut value = 1.0;
    let node = cx.frame(&mut doc, |ui| ui.spin("Number", &mut value, spec)).node();
    update(&mut doc);
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let made = Made::find(&doc, node, &SPIN);
    let parts = SpinControl::from_parts(&doc, made.body.unwrap(), made.handle.unwrap());
    let field = parts.field;
    let key = |doc: &mut crate::document::Document, user, key, shift| {
        for down in [true, false] {
            doc.input(user, Input::Nav { key, shift, down });
        }
    };
    let frame = |doc: &mut crate::document::Document, cx: &mut crate::im::Context, value: &mut f64| {
        let response = cx.frame(doc, |ui| ui.spin("Number", value, spec));
        update(doc);
        response
    };
    assert_eq!(doc.value(field), Some("1.00"));
    let user = User::new(2).unwrap();
    doc.focus(user, Some(field), FocusFrom::Keyboard);
    key(&mut doc, user, Key::Up, false);
    assert!(frame(&mut doc, &mut cx, &mut value).changed());
    assert_eq!(value, 1.25);
    assert_eq!(doc.focused(user), Some(field));
    key(&mut doc, user, Key::Down, true);
    frame(&mut doc, &mut cx, &mut value);
    assert_eq!(value, -1.25);
    doc.select_all(user);
    doc.input(user, Input::Text("2.346"));
    assert!(!frame(&mut doc, &mut cx, &mut value).changed());
    assert_eq!(doc.value(field), Some("2.346"));
    key(&mut doc, user, Key::Enter, false);
    assert!(frame(&mut doc, &mut cx, &mut value).submitted());
    assert_eq!(value, 2.35);
    doc.select_all(user);
    doc.input(user, Input::Text("9"));
    frame(&mut doc, &mut cx, &mut value);
    value = 4.0; // External model changes must not destroy an unfinished edit.
    frame(&mut doc, &mut cx, &mut value);
    assert_eq!(doc.value(field), Some("9"));
    key(&mut doc, user, Key::Escape, false);
    frame(&mut doc, &mut cx, &mut value);
    assert_eq!((value, doc.value(field)), (4.0, Some("4.00")));
    doc.select_all(user);
    doc.input(user, Input::Text("-"));
    key(&mut doc, user, Key::Enter, false);
    frame(&mut doc, &mut cx, &mut value);
    assert_eq!(doc.value(field), Some("4.00"));
    doc.select_all(user);
    doc.input(user, Input::Text("5"));
    assert_eq!(
        doc.value(field),
        Some("5"),
        "focus {:?}, selection {:?}",
        doc.focused(user),
        doc.selection(user)
    );
    // An arrow button first uses pending valid text, then steps, even within the same input batch.
    doc.focus(user, Some(parts.increase), FocusFrom::Keyboard);
    key(&mut doc, user, Key::Enter, false);
    frame(&mut doc, &mut cx, &mut value);
    assert_eq!(value, 5.25);
    doc.focus(user, Some(field), FocusFrom::Keyboard);
    doc.select_all(user);
    doc.input(user, Input::Text("99"));
    doc.focus(user, None, FocusFrom::Script);
    assert!(frame(&mut doc, &mut cx, &mut value).changed());
    assert_eq!(value, 10.0);
    doc.focus(user, Some(field), FocusFrom::Keyboard);
    key(&mut doc, user, Key::PageDown, false);
    frame(&mut doc, &mut cx, &mut value);
    assert_eq!(value, 7.5);
    key(&mut doc, user, Key::Home, false);
    frame(&mut doc, &mut cx, &mut value);
    assert_eq!(value, 7.5, "Home retains its native caret meaning");
    doc.focus(user, None, FocusFrom::Script);
    frame(&mut doc, &mut cx, &mut value);
    let response = cx.frame(&mut doc, |ui| ui.spin("Number", &mut value, spec));
    assert!(!response.changed());
    assert_eq!(doc.update(viewport()), crate::document::Damage::None);
    cx.frame(&mut doc, |_| {});
    assert!(
        cx.spin_controls.is_empty(),
        "removing a widget releases its input and controller state"
    );
}
