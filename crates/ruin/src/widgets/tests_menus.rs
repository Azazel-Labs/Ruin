use super::*;
use crate::components::menu::has_class;
use crate::document::{Input, Key, Pointer};
use crate::widgets::tests_tools::{mounted, viewport};

struct Menus {
    before: NodeId,
    after: NodeId,
    file: NodeId,
    edit: NodeId,
    first: NodeId,
    checked: NodeId,
    recent: NodeId,
    one: NodeId,
    two: NodeId,
    last: NodeId,
    copy: NodeId,
    context: NodeId,
    action: NodeId,
    clicks: Var<usize>,
    check: Var<bool>,
}
fn setup() -> (Document, Ui, Menus) {
    let (mut doc, mut ui) = mounted();
    let root = ui.root();
    let before = ui.button(&mut doc, root, "Before", |_| {});
    let bar = ui.menu_bar(&mut doc, root);
    let file_popup = ui.menu(&mut doc, bar, "File");
    let file_menu = doc.tree().get(file_popup).unwrap().parent().unwrap();
    let file = crate::components::menu::header(&doc, file_menu).unwrap();
    let clicks = ui.var(0usize);
    let c = clicks.clone();
    let first = ui.menu_item(&mut doc, file_popup, "New", "", move |_| c.update(|n| *n += 1));
    let check = ui.var(false);
    let checked = ui.menu_check(&mut doc, file_popup, "Checked", "", &check);
    ui.separator(&mut doc, file_popup);
    let recent_popup = ui.menu(&mut doc, file_popup, "Recent");
    let recent_menu = doc.tree().get(recent_popup).unwrap().parent().unwrap();
    let recent = crate::components::menu::header(&doc, recent_menu).unwrap();
    let one = ui.menu_item(&mut doc, recent_popup, "One", "", |_| {});
    let two = ui.menu_item(&mut doc, recent_popup, "Two", "", |_| {});
    let last = ui.menu_item(&mut doc, file_popup, "Last", "", |_| {});
    let edit_popup = ui.menu(&mut doc, bar, "Edit");
    let edit_menu = doc.tree().get(edit_popup).unwrap().parent().unwrap();
    let edit = crate::components::menu::header(&doc, edit_menu).unwrap();
    let copy = ui.menu_item(&mut doc, edit_popup, "Copy", "", |_| {});
    let after = ui.button(&mut doc, root, "After", |_| {});
    let context = ui.context_menu(&mut doc, root, after);
    let action = ui.menu_item(&mut doc, context, "Context action", "", |_| {});
    settle(&mut doc, &mut ui);
    (
        doc,
        ui,
        Menus {
            before,
            after,
            file,
            edit,
            first,
            checked,
            recent,
            one,
            two,
            last,
            copy,
            context,
            action,
            clicks,
            check,
        },
    )
}
fn settle(doc: &mut Document, ui: &mut Ui) {
    for _ in 0..3 {
        ui.update(doc);
        doc.update(viewport());
        let live = doc.current().unwrap().display_list.clone();
        assert_eq!(live, doc.frame(viewport()).display_list);
    }
}
fn send(doc: &mut Document, ui: &mut Ui, user: User, key: Key, shift: bool) {
    doc.input(user, Input::Nav { key, down: true, shift });
    doc.input(
        user,
        Input::Nav {
            key,
            down: false,
            shift,
        },
    );
    settle(doc, ui);
}
#[test]
fn menu_keys_navigate_nested_menus_and_leave_the_bar() {
    let (mut doc, mut ui, m) = setup();
    doc.focus(User::FIRST, Some(m.file), FocusFrom::Keyboard);
    send(&mut doc, &mut ui, User::FIRST, Key::Down, false);
    assert_eq!(doc.focused(User::FIRST), Some(m.first));
    send(&mut doc, &mut ui, User::FIRST, Key::Down, false);
    assert_eq!(doc.focused(User::FIRST), Some(m.checked));
    send(&mut doc, &mut ui, User::FIRST, Key::Down, false);
    assert_eq!(doc.focused(User::FIRST), Some(m.recent));
    send(&mut doc, &mut ui, User::FIRST, Key::Right, false);
    assert_eq!(doc.focused(User::FIRST), Some(m.one));
    send(&mut doc, &mut ui, User::FIRST, Key::End, false);
    assert_eq!(doc.focused(User::FIRST), Some(m.two));
    send(&mut doc, &mut ui, User::FIRST, Key::Escape, false);
    assert_eq!(doc.focused(User::FIRST), Some(m.recent));
    assert!(has_class(
        &doc,
        doc.tree().get(m.file).unwrap().parent().unwrap(),
        "open"
    ));
    send(&mut doc, &mut ui, User::FIRST, Key::Home, false);
    send(&mut doc, &mut ui, User::FIRST, Key::Enter, false);
    assert_eq!(m.clicks.peek(), 1);
    assert_eq!(doc.focused(User::FIRST), Some(m.file));
    send(&mut doc, &mut ui, User::FIRST, Key::Up, false);
    assert_eq!(doc.focused(User::FIRST), Some(m.last));
    send(&mut doc, &mut ui, User::FIRST, Key::Tab, false);
    assert_eq!(doc.focused(User::FIRST), Some(m.after));
    doc.focus(User::FIRST, Some(m.file), FocusFrom::Keyboard);
    send(&mut doc, &mut ui, User::FIRST, Key::Enter, false);
    send(&mut doc, &mut ui, User::FIRST, Key::Tab, true);
    assert_eq!(doc.focused(User::FIRST), Some(m.before));
}
#[test]
fn menu_keys_ignore_stationary_hover_and_keep_users_separate() {
    let (mut doc, mut ui, m) = setup();
    let r = doc.drawn_rect(m.file).unwrap();
    doc.input(User::FIRST, Input::PointerMove(Pointer::mouse(r.x + 3.0, r.y + 3.0)));
    doc.focus(User::FIRST, Some(m.before), FocusFrom::Keyboard);
    let two = User::new(2).unwrap();
    doc.focus(two, Some(m.file), FocusFrom::Keyboard);
    send(&mut doc, &mut ui, two, Key::Enter, false);
    send(&mut doc, &mut ui, two, Key::Right, false);
    assert_eq!(doc.focused(two), Some(m.copy));
    assert_eq!(doc.focused(User::FIRST), Some(m.before));
    send(&mut doc, &mut ui, two, Key::Escape, false);
    assert_eq!(doc.focused(two), Some(m.edit));
    assert!(!has_class(
        &doc,
        doc.tree().get(m.edit).unwrap().parent().unwrap(),
        "open"
    ));
}
#[test]
fn menu_keys_skip_disabled_hidden_and_separator_rows() {
    let (mut doc, mut ui, m) = setup();
    doc.focus(User::FIRST, Some(m.file), FocusFrom::Keyboard);
    send(&mut doc, &mut ui, User::FIRST, Key::Enter, false);
    doc.set_attr(m.checked, "disabled", Some(""));
    doc.set_attr(m.recent, "style", Some("display: none"));
    settle(&mut doc, &mut ui);
    send(&mut doc, &mut ui, User::FIRST, Key::Down, false);
    assert_eq!(doc.focused(User::FIRST), Some(m.last));
    send(&mut doc, &mut ui, User::FIRST, Key::Down, false);
    assert_eq!(doc.focused(User::FIRST), Some(m.first));
}
#[test]
fn context_menu_keys_restore_the_invoking_element() {
    let (mut doc, mut ui, m) = setup();
    let r = doc.drawn_rect(m.after).unwrap();
    let p = Pointer::mouse(r.x + 4.0, r.y + 4.0);
    doc.input(
        User::FIRST,
        Input::PointerDown {
            pointer: p,
            button: crate::document::Button::Secondary,
        },
    );
    settle(&mut doc, &mut ui);
    assert_eq!(doc.focused(User::FIRST), Some(m.action));
    send(&mut doc, &mut ui, User::FIRST, Key::Escape, false);
    assert_eq!(doc.focused(User::FIRST), Some(m.after));
    assert!(!has_class(&doc, m.context, "open"));
}

#[test]
fn batched_menu_arrows_advance_each_time() {
    let (mut doc, mut ui, m) = setup();
    doc.focus(User::FIRST, Some(m.file), FocusFrom::Keyboard);
    send(&mut doc, &mut ui, User::FIRST, Key::Enter, false);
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
    settle(&mut doc, &mut ui);
    assert_eq!(doc.focused(User::FIRST), Some(m.recent));
}

#[test]
fn menubar_tab_entry_recovers_when_its_first_header_is_disabled() {
    let (mut doc, mut ui, m) = setup();
    doc.set_attr(m.file, "disabled", Some(""));
    settle(&mut doc, &mut ui);
    doc.focus(User::FIRST, Some(m.before), FocusFrom::Keyboard);
    send(&mut doc, &mut ui, User::FIRST, Key::Tab, false);
    assert_eq!(doc.focused(User::FIRST), Some(m.edit));
    doc.set_attr(m.file, "disabled", None);
    settle(&mut doc, &mut ui);
    doc.focus(User::FIRST, Some(m.before), FocusFrom::Keyboard);
    send(&mut doc, &mut ui, User::FIRST, Key::Tab, false);
    assert_eq!(doc.focused(User::FIRST), Some(m.file));
}

#[test]
fn batched_menu_navigation_activates_the_destination() {
    let (mut doc, mut ui, m) = setup();
    doc.focus(User::FIRST, Some(m.file), FocusFrom::Keyboard);
    send(&mut doc, &mut ui, User::FIRST, Key::Enter, false);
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
    settle(&mut doc, &mut ui);
    assert!(m.check.peek());
    assert_eq!(m.clicks.peek(), 0);
    assert_eq!(doc.focused(User::FIRST), Some(m.file));
}

#[test]
fn pending_menu_focus_does_not_override_a_new_pointer_press() {
    let (mut doc, mut ui, m) = setup();
    doc.focus(User::FIRST, Some(m.file), FocusFrom::Keyboard);
    doc.input(
        User::FIRST,
        Input::Nav {
            key: Key::Enter,
            down: true,
            shift: false,
        },
    );
    ui.update(&mut doc);
    doc.update(viewport());
    let r = doc.drawn_rect(m.before).unwrap();
    let p = Pointer::mouse(r.x + 4.0, r.y + 4.0);
    doc.input(
        User::FIRST,
        Input::PointerDown {
            pointer: p,
            button: crate::document::Button::Primary,
        },
    );
    doc.input(
        User::FIRST,
        Input::PointerUp {
            pointer: p,
            button: crate::document::Button::Primary,
        },
    );
    settle(&mut doc, &mut ui);
    assert_eq!(doc.focused(User::FIRST), Some(m.before));
}

#[test]
fn text_and_enter_in_one_frame_activate_the_matching_menu_item() {
    let (mut doc, mut ui, m) = setup();
    doc.focus(User::FIRST, Some(m.file), FocusFrom::Keyboard);
    send(&mut doc, &mut ui, User::FIRST, Key::Down, false);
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
    settle(&mut doc, &mut ui);
    assert!(m.check.get());
    assert_eq!(m.clicks.get(), 0);
    assert_eq!(doc.focused(User::FIRST), Some(m.file));
    doc.input(User::FIRST, Input::Text("e"));
    settle(&mut doc, &mut ui);
    assert_eq!(doc.focused(User::FIRST), Some(m.edit));
}

#[test]
fn buffered_text_uses_input_timestamps_and_keeps_users_separate() {
    let (mut doc, mut ui, m) = setup();
    doc.focus(User::FIRST, Some(m.file), FocusFrom::Keyboard);
    send(&mut doc, &mut ui, User::FIRST, Key::Down, false);
    let two = User::new(2).unwrap();
    doc.focus(two, Some(m.first), FocusFrom::Keyboard);
    doc.input(User::FIRST, Input::Text("c"));
    doc.input(two, Input::Text("l"));
    doc.set_time(2.0);
    doc.input(User::FIRST, Input::Text("r"));
    settle(&mut doc, &mut ui);
    assert_eq!(doc.focused(User::FIRST), Some(m.recent));
    assert_eq!(doc.focused(two), Some(m.last));
}

#[test]
fn keyboard_context_requests_restore_a_focused_descendant() {
    let (mut doc, mut ui, m) = setup();
    let two = User::new(2).unwrap();
    doc.focus(User::FIRST, Some(m.before), FocusFrom::Keyboard);
    for name in ["ContextMenu", "F10"] {
        doc.focus(two, Some(m.after), FocusFrom::Keyboard);
        let key = crate::document::KeyEvent::down(name, name).with_mods(crate::document::Modifiers::new(
            name == "F10",
            false,
            false,
            false,
        ));
        assert!(doc.input(two, Input::Key(key)).taken);
        settle(&mut doc, &mut ui);
        assert_eq!(doc.focused(two), Some(m.action));
        assert_eq!(doc.focused(User::FIRST), Some(m.before));
        assert!(!ui.popups.navigation.allow_hover(&doc));
        send(&mut doc, &mut ui, two, Key::Escape, false);
        assert_eq!(doc.focused(two), Some(m.after));
    }
    // Attach to an unfocusable container, then invoke from a descendant control.
    let root = ui.root();
    let popup = ui.context_menu(&mut doc, root, root);
    let action = ui.menu_item(&mut doc, popup, "Root action", "", |_| {});
    settle(&mut doc, &mut ui);
    doc.focus(two, Some(m.before), FocusFrom::Keyboard);
    doc.input(
        two,
        Input::Nav {
            key: Key::ContextMenu,
            down: true,
            shift: false,
        },
    );
    settle(&mut doc, &mut ui);
    assert_eq!(doc.focused(two), Some(action));
    send(&mut doc, &mut ui, two, Key::Escape, false);
    assert_eq!(doc.focused(two), Some(m.before));
    doc.input(
        two,
        Input::Nav {
            key: Key::ContextMenu,
            down: true,
            shift: false,
        },
    );
    settle(&mut doc, &mut ui);
    send(&mut doc, &mut ui, two, Key::Enter, false);
    assert_eq!(doc.focused(two), Some(m.before));
    assert!(!has_class(&doc, popup, "open"));
}
#[test]
fn a_submenu_opens_leftward_when_the_view_has_no_room_on_the_right() {
    let (mut doc, mut ui, m) = setup();
    doc.set_stylesheet("away", ".ru-menubar { margin-left: 400px }");
    settle(&mut doc, &mut ui);
    doc.focus(User::FIRST, Some(m.file), FocusFrom::Keyboard);
    for k in [Key::Down, Key::Down, Key::Down, Key::Right] {
        send(&mut doc, &mut ui, User::FIRST, k, false);
    }
    assert_eq!(doc.focused(User::FIRST), Some(m.one));
    let popup = |doc: &Document, item: NodeId| {
        let menu = doc.tree().get(item).unwrap().parent().unwrap();
        doc.drawn_rect(menu).unwrap()
    };
    let (file, recent) = (popup(&doc, m.first), popup(&doc, m.one));
    assert!(
        recent.x >= file.x + file.w - 10.0,
        "right of its menu: {file:?} {recent:?}"
    );
    // A view just wider than the File menu: the submenu has no room on the right, so it opens on the left of
    // the item it came from, over little of the File menu.
    let narrow = crate::document::Viewport {
        width: (file.x + file.w + recent.w * 0.5).round(),
        ..viewport()
    };
    for _ in 0..3 {
        ui.update(&mut doc);
        doc.update(narrow);
    }
    let (file, recent) = (popup(&doc, m.first), popup(&doc, m.one));
    assert!(
        recent.x < file.x && recent.x + recent.w <= file.x + 10.0,
        "{file:?} {recent:?}"
    );
}

/// The native style has a menu of its own in a text field: an app's for the same click takes its place.
#[test]
fn an_apps_menu_on_a_field_replaces_the_native_one() {
    let (mut doc, mut ui) = mounted();
    doc.use_native_style();
    let root = ui.root();
    let name = ui.var(String::from("Ada"));
    let fields = ["Mine", "Native"].map(|label| ui.field(&mut doc, root, label, &name));
    let popup = ui.context_menu(&mut doc, root, fields[0]);
    ui.menu_item(&mut doc, popup, "Mine", "", |_| {});
    settle(&mut doc, &mut ui);
    for (field, own) in fields.into_iter().zip([true, false]) {
        let input = (doc.tree().descendants(field))
            .find(|&n| doc.tag_name(n) == Some("input"))
            .unwrap();
        let r = doc.drawn_rect(input).unwrap();
        let pointer = Pointer::mouse(r.x + 5.0, r.y + r.h / 2.0);
        let button = crate::document::Button::Secondary;
        doc.input(User::FIRST, Input::PointerDown { pointer, button });
        settle(&mut doc, &mut ui);
        assert_eq!(has_class(&doc, popup, "open"), own);
        assert_eq!(doc.close_edit_menu(User::FIRST), !own, "only one of them");
        doc.input(
            User::FIRST,
            Input::Key(crate::document::KeyEvent::down("Escape", "Escape")),
        );
        settle(&mut doc, &mut ui);
    }
}
