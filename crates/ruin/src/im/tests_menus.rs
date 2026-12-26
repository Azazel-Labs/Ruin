use super::*;
use crate::components::menu::{has_class, header};
use crate::document::{Input, Key, Pointer};
use crate::im::tests_tools::{mounted, update};

#[derive(Default)]
struct App {
    clicks: usize,
    check: bool,
}

fn frame(doc: &mut Document, cx: &mut Context, app: &mut App) {
    cx.frame(doc, |ui| {
        ui.button("Before");
        ui.menu_bar(|ui| {
            ui.menu("File", |ui| {
                if ui.menu_item("New", "").clicked() {
                    app.clicks += 1;
                }
                ui.menu_check("Checked", "", &mut app.check);
                ui.separator();
                ui.menu("Recent", |ui| {
                    ui.menu_item("One", "");
                    ui.menu_item("Two", "");
                });
                ui.menu_item("Last", "");
            });
            ui.menu("Edit", |ui| {
                ui.menu_item("Copy", "");
            });
        });
        let target = ui.button("After").node();
        ui.context_menu(target, |ui| {
            ui.menu_item("Context action", "");
        });
    });
    tests::built_in(doc, cx, "tests_menus.rs");
    update(doc);
}

fn settle(doc: &mut Document, cx: &mut Context, app: &mut App) {
    for _ in 0..3 {
        frame(doc, cx, app);
    }
    assert!(cx.problems().is_empty());
}

fn node(cx: &Context, doc: &Document, text: &str) -> NodeId {
    cx.slots
        .iter()
        .find(|s| {
            s.seen == cx.frame
                && s.label
                    .is_some_and(|n| doc.tree().get(n).and_then(|n| n.text()) == Some(text))
        })
        .map(|s| s.handle.unwrap_or(s.node))
        .unwrap()
}

fn send(doc: &mut Document, cx: &mut Context, app: &mut App, user: User, key: Key, shift: bool) {
    doc.input(user, Input::Nav { key, down: true, shift });
    doc.input(
        user,
        Input::Nav {
            key,
            down: false,
            shift,
        },
    );
    settle(doc, cx, app);
}

#[test]
fn menu_keys_navigate_nested_menus_and_leave_the_bar() {
    let (mut doc, mut cx) = mounted();
    let mut app = App::default();
    settle(&mut doc, &mut cx, &mut app);
    let file = node(&cx, &doc, "File");
    doc.focus(User::FIRST, Some(file), FocusFrom::Keyboard);
    send(&mut doc, &mut cx, &mut app, User::FIRST, Key::Down, false);
    assert_eq!(doc.focused(User::FIRST), Some(node(&cx, &doc, "New")));
    send(&mut doc, &mut cx, &mut app, User::FIRST, Key::Down, false);
    assert_eq!(doc.focused(User::FIRST), Some(node(&cx, &doc, "Checked")));
    send(&mut doc, &mut cx, &mut app, User::FIRST, Key::Down, false);
    let recent = node(&cx, &doc, "Recent");
    assert_eq!(doc.focused(User::FIRST), Some(recent));
    send(&mut doc, &mut cx, &mut app, User::FIRST, Key::Right, false);
    assert_eq!(doc.focused(User::FIRST), Some(node(&cx, &doc, "One")));
    send(&mut doc, &mut cx, &mut app, User::FIRST, Key::End, false);
    assert_eq!(doc.focused(User::FIRST), Some(node(&cx, &doc, "Two")));
    send(&mut doc, &mut cx, &mut app, User::FIRST, Key::Escape, false);
    assert_eq!(doc.focused(User::FIRST), Some(recent));
    assert!(has_class(&doc, doc.tree().get(file).unwrap().parent().unwrap(), "open"));
    send(&mut doc, &mut cx, &mut app, User::FIRST, Key::Home, false);
    send(&mut doc, &mut cx, &mut app, User::FIRST, Key::Enter, false);
    assert_eq!(app.clicks, 1);
    assert_eq!(doc.focused(User::FIRST), Some(file));
    send(&mut doc, &mut cx, &mut app, User::FIRST, Key::Up, false);
    assert_eq!(doc.focused(User::FIRST), Some(node(&cx, &doc, "Last")));
    send(&mut doc, &mut cx, &mut app, User::FIRST, Key::Tab, false);
    assert_eq!(doc.focused(User::FIRST), Some(node(&cx, &doc, "After")));
    doc.focus(User::FIRST, Some(file), FocusFrom::Keyboard);
    send(&mut doc, &mut cx, &mut app, User::FIRST, Key::Enter, false);
    send(&mut doc, &mut cx, &mut app, User::FIRST, Key::Tab, true);
    assert_eq!(doc.focused(User::FIRST), Some(node(&cx, &doc, "Before")));
}

#[test]
fn menu_keys_ignore_stationary_hover_and_keep_users_separate() {
    let (mut doc, mut cx) = mounted();
    let mut app = App::default();
    settle(&mut doc, &mut cx, &mut app);
    let file = node(&cx, &doc, "File");
    let edit = node(&cx, &doc, "Edit");
    let before = node(&cx, &doc, "Before");
    let r = doc.drawn_rect(file).unwrap();
    doc.input(User::FIRST, Input::PointerMove(Pointer::mouse(r.x + 3.0, r.y + 3.0)));
    doc.focus(User::FIRST, Some(before), FocusFrom::Keyboard);
    let two = User::new(2).unwrap();
    doc.focus(two, Some(file), FocusFrom::Keyboard);
    send(&mut doc, &mut cx, &mut app, two, Key::Enter, false);
    send(&mut doc, &mut cx, &mut app, two, Key::Right, false);
    assert_eq!(doc.focused(two), Some(node(&cx, &doc, "Copy")));
    assert_eq!(doc.focused(User::FIRST), Some(before));
    send(&mut doc, &mut cx, &mut app, two, Key::Escape, false);
    assert_eq!(doc.focused(two), Some(edit));
    let parent = doc.tree().get(edit).unwrap().parent().unwrap();
    assert!(!has_class(&doc, parent, "open"));
    assert_eq!(header(&doc, parent), Some(edit));
}

#[test]
fn menu_keys_skip_disabled_hidden_and_separator_rows() {
    let (mut doc, mut cx) = mounted();
    let mut app = App::default();
    settle(&mut doc, &mut cx, &mut app);
    let file = node(&cx, &doc, "File");
    doc.focus(User::FIRST, Some(file), FocusFrom::Keyboard);
    send(&mut doc, &mut cx, &mut app, User::FIRST, Key::Enter, false);
    let checked = node(&cx, &doc, "Checked");
    doc.set_attr(checked, "disabled", Some(""));
    let recent = node(&cx, &doc, "Recent");
    doc.set_attr(recent, "style", Some("display: none"));
    frame(&mut doc, &mut cx, &mut app);
    send(&mut doc, &mut cx, &mut app, User::FIRST, Key::Down, false);
    assert_eq!(doc.focused(User::FIRST), Some(node(&cx, &doc, "Last")));
    send(&mut doc, &mut cx, &mut app, User::FIRST, Key::Down, false);
    assert_eq!(doc.focused(User::FIRST), Some(node(&cx, &doc, "New")));
}

#[test]
fn batched_menu_arrows_advance_each_time() {
    let (mut doc, mut cx) = mounted();
    let mut app = App::default();
    settle(&mut doc, &mut cx, &mut app);
    let file = node(&cx, &doc, "File");
    doc.focus(User::FIRST, Some(file), FocusFrom::Keyboard);
    send(&mut doc, &mut cx, &mut app, User::FIRST, Key::Enter, false);
    for _ in 0..2 {
        doc.input(
            User::FIRST,
            Input::Nav {
                key: Key::Down,
                down: true,
                shift: false,
            },
        );
    }
    settle(&mut doc, &mut cx, &mut app);
    assert_eq!(doc.focused(User::FIRST), Some(node(&cx, &doc, "Recent")));
}

#[test]
fn batched_menu_navigation_activates_the_destination() {
    let (mut doc, mut cx) = mounted();
    let mut app = App::default();
    settle(&mut doc, &mut cx, &mut app);
    let file = node(&cx, &doc, "File");
    doc.focus(User::FIRST, Some(file), FocusFrom::Keyboard);
    send(&mut doc, &mut cx, &mut app, User::FIRST, Key::Enter, false);
    for key in [Key::Down, Key::Enter] {
        doc.input(
            User::FIRST,
            Input::Nav {
                key,
                down: true,
                shift: false,
            },
        );
    }
    settle(&mut doc, &mut cx, &mut app);
    assert!(app.check);
    assert_eq!(app.clicks, 0);
    assert_eq!(doc.focused(User::FIRST), Some(file));
}

#[test]
fn menu_keys_switch_headers_and_close_one_submenu_with_left() {
    let (mut doc, mut cx) = mounted();
    let mut app = App::default();
    settle(&mut doc, &mut cx, &mut app);
    let file = node(&cx, &doc, "File");
    let edit = node(&cx, &doc, "Edit");
    doc.focus(User::FIRST, Some(file), FocusFrom::Keyboard);
    for (key, expected) in [
        (Key::Right, edit),
        (Key::Left, file),
        (Key::End, edit),
        (Key::Home, file),
    ] {
        send(&mut doc, &mut cx, &mut app, User::FIRST, key, false);
        assert_eq!(doc.focused(User::FIRST), Some(expected));
    }
    send(&mut doc, &mut cx, &mut app, User::FIRST, Key::Enter, false);
    for key in [Key::Down, Key::Down, Key::Right, Key::Left] {
        send(&mut doc, &mut cx, &mut app, User::FIRST, key, false);
    }
    assert_eq!(doc.focused(User::FIRST), Some(node(&cx, &doc, "Recent")));
    send(&mut doc, &mut cx, &mut app, User::FIRST, Key::Escape, false);
    assert_eq!(doc.focused(User::FIRST), Some(file));
}

#[test]
fn context_menu_keys_restore_the_invoking_element() {
    let (mut doc, mut cx) = mounted();
    let mut app = App::default();
    settle(&mut doc, &mut cx, &mut app);
    let after = node(&cx, &doc, "After");
    let r = doc.drawn_rect(after).unwrap();
    doc.input(
        User::FIRST,
        Input::PointerDown {
            pointer: Pointer::mouse(r.x + 4.0, r.y + 4.0),
            button: crate::document::Button::Secondary,
        },
    );
    settle(&mut doc, &mut cx, &mut app);
    assert_eq!(doc.focused(User::FIRST), Some(node(&cx, &doc, "Context action")));
    send(&mut doc, &mut cx, &mut app, User::FIRST, Key::Escape, false);
    assert_eq!(doc.focused(User::FIRST), Some(after));
}

#[test]
fn pending_menu_focus_does_not_override_a_new_pointer_press() {
    let (mut doc, mut cx) = mounted();
    let mut app = App::default();
    settle(&mut doc, &mut cx, &mut app);
    let file = node(&cx, &doc, "File");
    let before = node(&cx, &doc, "Before");
    doc.focus(User::FIRST, Some(file), FocusFrom::Keyboard);
    doc.input(
        User::FIRST,
        Input::Nav {
            key: Key::Enter,
            down: true,
            shift: false,
        },
    );
    frame(&mut doc, &mut cx, &mut app);
    tests_tools::click_on(&mut doc, before);
    settle(&mut doc, &mut cx, &mut app);
    assert_eq!(doc.focused(User::FIRST), Some(before));
}

#[test]
fn text_and_enter_in_one_frame_activate_the_matching_menu_item() {
    let (mut doc, mut cx) = mounted();
    let mut app = App::default();
    settle(&mut doc, &mut cx, &mut app);
    let file = node(&cx, &doc, "File");
    doc.focus(User::FIRST, Some(file), FocusFrom::Keyboard);
    send(&mut doc, &mut cx, &mut app, User::FIRST, Key::Down, false);
    doc.input(User::FIRST, Input::Text("c"));
    doc.input(User::FIRST, Input::Text("h"));
    doc.input(
        User::FIRST,
        Input::Nav {
            key: Key::Enter,
            down: true,
            shift: false,
        },
    );
    settle(&mut doc, &mut cx, &mut app);
    assert!(app.check);
    assert_eq!(app.clicks, 0);
    assert_eq!(doc.focused(User::FIRST), Some(file));
    doc.input(User::FIRST, Input::Text("e"));
    settle(&mut doc, &mut cx, &mut app);
    assert_eq!(doc.focused(User::FIRST), Some(node(&cx, &doc, "Edit")));
}

#[test]
fn keyboard_context_requests_open_without_a_pointer_and_restore_each_invoker() {
    let (mut doc, mut cx) = mounted();
    let mut app = App::default();
    settle(&mut doc, &mut cx, &mut app);
    let after = node(&cx, &doc, "After");
    let before = node(&cx, &doc, "Before");
    let two = User::new(2).unwrap();
    doc.focus(User::FIRST, Some(before), FocusFrom::Keyboard);
    for name in ["ContextMenu", "F10"] {
        doc.focus(two, Some(after), FocusFrom::Keyboard);
        let key =
            crate::document::KeyEvent::down(name, name).with_mods(Modifiers::new(name == "F10", false, false, false));
        assert!(doc.input(two, Input::Key(key)).taken);
        settle(&mut doc, &mut cx, &mut app);
        assert_eq!(doc.focused(two), Some(node(&cx, &doc, "Context action")));
        assert_eq!(doc.focused(User::FIRST), Some(before));
        assert!(!cx.menu_hover);
        send(&mut doc, &mut cx, &mut app, two, Key::Escape, false);
        assert_eq!(doc.focused(two), Some(after));
    }
}

/// The native style has a menu of its own in a text field: an app's for the same click takes its place.
#[test]
fn an_apps_menu_on_a_field_replaces_the_native_one() {
    let (mut doc, mut cx) = mounted();
    doc.use_native_style();
    let (mut own, mut name) = (true, String::from("Ada"));
    let mut frame = |doc: &mut Document, own: bool| {
        let mut built = (None, false);
        cx.frame(doc, |ui| {
            let field = ui.input_text("Name", &mut name).node();
            built.0 = Some(field);
            if own {
                built.1 = ui.context_menu(field, |ui| ui.menu_item("Mine", "")).is_some();
            }
        });
        update(doc);
        built
    };
    for _ in 0..2 {
        let (field, _) = (0..3).map(|_| frame(&mut doc, own)).last().unwrap();
        let input = (doc.tree().descendants(field.unwrap()))
            .find(|&n| doc.tag_name(n) == Some("input"))
            .unwrap();
        let r = doc.drawn_rect(input).unwrap();
        let pointer = Pointer::mouse(r.x + 5.0, r.y + r.h / 2.0);
        let button = crate::document::Button::Secondary;
        doc.input(User::FIRST, Input::PointerDown { pointer, button });
        assert_eq!(frame(&mut doc, own).1, own);
        assert_eq!(doc.close_edit_menu(User::FIRST), !own, "only one of them");
        own = false;
    }
}
