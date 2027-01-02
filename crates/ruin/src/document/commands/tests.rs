use super::*;

use crate::{
    AccessAction, AccessStates, Button, EventKind, FocusFrom, Input, KeyEvent, KeyOutcome, Modifiers, Pointer, Role,
    Toggled, Viewport,
};

const U: User = User::FIRST;
const SIZE: Viewport = Viewport {
    width: 640.0,
    height: 320.0,
    auto_height: false,
};

fn page(html: &str) -> Document {
    let mut doc = Document::from_html("commands", html);
    doc.update(SIZE);
    doc
}

fn id(doc: &Document, id: &str) -> NodeId {
    doc.element_by_id(id).unwrap()
}

fn key(name: &str, mods: Modifiers) -> Input<'_> {
    Input::Key(KeyEvent::down(name, "").with_mods(mods))
}

fn pad(button: PadButton) -> Input<'static> {
    Input::Pad { button, down: true }
}

fn save() -> Command {
    Command::new("save", "Save")
        .shortcut(Shortcut::primary("s"))
        .gamepad(PadButton::North)
}

#[test]
fn a_button_and_its_alternatives_are_one_action() {
    let mut d = page("<button id=a>old</button><button id=b><b id=icon>+</b></button>");
    let (a, b) = (id(&d, "a"), id(&d, "b"));
    d.register_command(save()).unwrap();
    d.bind_command(a, "save").unwrap();
    d.bind_command(b, "save").unwrap();
    d.update(SIZE);
    assert_eq!(d.text_content(a), "Save");
    assert_eq!(d.text_content(b), "+");
    assert_eq!(d.attr(b, "aria-label"), Some("Save"));
    let rect = d.element_rect(a).unwrap();
    let pointer = Pointer::mouse(rect.x + rect.w / 2., rect.y + rect.h / 2.);
    d.input(
        U,
        Input::PointerDown {
            pointer,
            button: Button::Primary,
        },
    );
    assert_eq!(
        d.input(
            U,
            Input::PointerUp {
                pointer,
                button: Button::Primary
            }
        )
        .outcome,
        KeyOutcome::Activated(a)
    );
    assert_eq!(d.access_action(U, b, AccessAction::Click), KeyOutcome::Activated(b));
    d.focus(U, Some(b), FocusFrom::Keyboard).unwrap();
    assert_eq!(
        d.input(U, key("Enter", Modifiers::NONE)).outcome,
        KeyOutcome::Activated(b)
    );
    d.input(U, pad(PadButton::South));
    d.input(
        U,
        Input::Pad {
            button: PadButton::South,
            down: false,
        },
    );
    assert!(d.input(U, key("s", Modifiers::CTRL)).taken);
    assert!(d.input(U, pad(PadButton::North)).taken);
    assert!(d.invoke_command(U, "save"));
    let all = d.take_commands();
    assert!(
        all.iter()
            .all(|call| &*call.command == "save" && call.scope == Scope::Application)
    );
    assert_eq!(
        all.iter().map(|call| call.source).collect::<Vec<_>>(),
        [
            Source::Button(a),
            Source::Button(b),
            Source::Button(b),
            Source::Button(b),
            Source::Shortcut,
            Source::Gamepad(PadButton::North),
            Source::Programmatic
        ]
    );
    assert!(d.take_commands().is_empty());
    assert_eq!(d.events().iter().filter(|e| e.kind == EventKind::Activated).count(), 4);
}

#[test]
fn a_menu_item_and_toolbar_follow_checks_disabled_and_keys() {
    let mut d = page(
        r#"<button id=m class=ru-mitem><span class=ru-mark></span><span class=ru-label></span><span id=k class=ru-keys></span></button><button id=t></button>"#,
    );
    let (menu, toolbar, keys) = (id(&d, "m"), id(&d, "t"), id(&d, "k"));
    d.register_command(
        Command::new("pin", "Pin")
            .state(State::Checked)
            .shortcut(Shortcut::new("p", Modifiers::CTRL)),
    )
    .unwrap();
    for n in [menu, toolbar] {
        d.bind_command(n, "pin").unwrap();
    }
    d.update(SIZE);
    assert_eq!(d.text_content(keys), "Ctrl+P");
    assert_eq!(d.text_content(toolbar), "Pin");
    assert!(d.element(menu).has_class("on"));
    assert_eq!(
        d.set_command_state("pin", Scope::Application, State::DisabledChecked),
        Change::Changed
    );
    assert_eq!(
        d.set_command_state("pin", Scope::Application, State::DisabledChecked),
        Change::Unchanged
    );
    assert_eq!(d.sync_commands(U), Change::Unchanged);
    d.update(SIZE);
    let t = d.access_tree(U);
    let pins: Vec<_> = t.with_role(Role::Button).collect();
    assert_eq!(pins.len(), 2);
    for b in pins {
        assert_eq!(b.name, "Pin");
        assert_eq!(b.pressed, Some(Toggled::True));
        assert!(b.states.contains(AccessStates::DISABLED));
        assert_eq!(b.key_shortcuts.as_deref(), Some("Control+P"));
    }
    assert_eq!(d.access_action(U, toolbar, AccessAction::Click), KeyOutcome::Ignored);
    assert_eq!(d.activate(U, menu), KeyOutcome::Ignored);
    assert!(d.input(U, key("p", Modifiers::CTRL)).taken);
    assert!(!d.invoke_command(U, "pin"));
    assert!(d.take_commands().is_empty());
    d.set_command_state("pin", Scope::Application, State::Unchecked)
        .unwrap();
    assert!(!d.element(menu).has_class("on"));
    assert_eq!(d.attr(toolbar, "aria-pressed"), Some("false"));
    assert_eq!(d.attr(toolbar, "disabled"), None);
    d.set_command_shortcut("pin", Some(Shortcut::new("F4", Modifiers::NONE)))
        .unwrap();
    assert_eq!(d.text_content(keys), "F4");
    assert_eq!(d.attr(menu, "aria-keyshortcuts"), Some("F4"));
    d.set_command_shortcut("pin", None).unwrap();
    assert_eq!(d.text_content(keys), "");
    assert_eq!(d.attr(toolbar, "aria-keyshortcuts"), None);
    d.update(SIZE);
    let fresh = d.frame(SIZE);
    assert_eq!(d.current().unwrap().display_list, fresh.display_list);
}

#[test]
fn selection_and_ancestor_route_before_document_window_and_application() {
    let mut d = page("<div id=p><button id=cell>Cell</button></div><button id=t></button><button id=m></button>");
    let (cell, p, t, m) = (id(&d, "cell"), id(&d, "p"), id(&d, "t"), id(&d, "m"));
    let second = User::new(2).unwrap();
    d.register_command(save()).unwrap();
    for scope in [Scope::Window, Scope::Document, Scope::Node(p)] {
        d.set_command_state("save", scope, State::Enabled).unwrap();
    }
    d.focus(U, Some(cell), FocusFrom::Script).unwrap();
    d.bind_command(t, "save").unwrap();
    d.bind_command(m, "save").unwrap();
    assert!(d.invoke_command(U, "save"));
    d.set_command_state("save", Scope::Node(cell), State::Disabled).unwrap();
    assert!(!d.invoke_command(U, "save"));
    assert!(d.invoke_command(second, "save"));
    assert_eq!(d.attr(t, "disabled"), Some(""));
    d.set_command_state("save", Scope::Node(cell), State::Checked).unwrap();
    for n in [t, m] {
        d.focus(U, Some(n), FocusFrom::Keyboard).unwrap();
        d.input(U, key("Enter", Modifiers::NONE));
    }
    d.clear_command_state("save", Scope::Node(cell)).unwrap();
    d.clear_command_state("save", Scope::Node(p)).unwrap();
    d.clear_command_state("save", Scope::Document).unwrap();
    assert!(d.invoke_command(U, "save"));
    d.clear_command_state("save", Scope::Window).unwrap();
    assert!(d.invoke_command(U, "save"));
    let pending = d.take_commands();
    let routes: Vec<_> = pending.iter().map(|i| (i.scope, i.target, i.user)).collect();
    assert_eq!(
        routes,
        [
            (Scope::Node(p), Some(cell), U),
            (Scope::Document, None, second),
            (Scope::Node(cell), Some(cell), U),
            (Scope::Node(cell), Some(cell), U),
            (Scope::Window, Some(cell), U),
            (Scope::Application, Some(cell), U)
        ]
    );
}

#[test]
fn context_menu_pin_and_retired_handles() {
    let mut d = page("<div id=p><button id=row>Row</button></div><button id=m></button><input id=palette>");
    let (p, row, m, palette) = (id(&d, "p"), id(&d, "row"), id(&d, "m"), id(&d, "palette"));
    d.register_command(save()).unwrap();
    d.set_command_state("save", Scope::Node(p), State::Checked).unwrap();
    d.bind_command_at(m, "save", row).unwrap();
    d.focus(U, Some(palette), FocusFrom::Keyboard).unwrap();
    d.access_action(U, m, AccessAction::Click);
    assert_eq!(d.take_commands()[0].scope, Scope::Node(p));
    d.set_command_target(U, Some(row)).unwrap();
    assert_eq!(d.command_view(U, "save").unwrap().target, Some(row));
    d.remove(p).unwrap();
    d.sync_commands(U);
    assert_eq!(d.attr(m, "disabled"), Some(""));
    assert_eq!(
        d.set_command_target(U, Some(row)),
        Change::Failed(CommandError::InvalidTarget)
    );
    assert_eq!(d.command_view(U, "save").unwrap().target, Some(palette));
    assert_eq!(
        d.set_command_state("save", Scope::Node(row), State::Enabled),
        Change::Failed(CommandError::InvalidTarget)
    );
    assert!(d.unbind_command(m));
    d.set_attr(m, "disabled", None);
    d.activate(U, m);
    assert!(d.take_commands().is_empty());
}

#[test]
fn conflicting_changes_are_atomic_and_rebinding_releases_both_aliases() {
    let mut d = Document::new();
    d.register_command(save()).unwrap();
    assert_eq!(d.register_command(save()), Err(CommandError::Duplicate));
    d.register_command(
        Command::new("other", "Second")
            .shortcut(Shortcut::primary("a"))
            .gamepad(PadButton::Start),
    )
    .unwrap();
    let conflict = CommandError::Conflict("save".into());
    for mods in [Modifiers::META, Modifiers::CTRL] {
        assert_eq!(
            d.set_command_shortcut("other", Some(Shortcut::new("S", mods))),
            Change::Failed(conflict.clone())
        );
        assert!(d.input(U, key("a", mods)).taken);
    }
    assert_eq!(
        d.set_command_gamepad("other", Some(PadButton::North)),
        Change::Failed(conflict)
    );
    assert!(d.input(U, pad(PadButton::Start)).taken);
    assert_eq!(
        d.take_commands().iter().map(|r| &*r.command).collect::<Vec<_>>(),
        ["other"; 3]
    );
    d.set_command_shortcut("save", Some(Shortcut::primary("s").shift()))
        .unwrap();
    d.set_command_gamepad("save", None).unwrap();
    for mods in [Modifiers::META, Modifiers::CTRL] {
        d.input(U, key("s", mods));
        d.input(U, key("S", mods | Modifiers::SHIFT));
    }
    d.input(U, pad(PadButton::North));
    assert_eq!(d.take_commands().len(), 2);
    d.set_command_shortcut("other", Some(Shortcut::primary("s"))).unwrap();
    d.set_command_gamepad("other", Some(PadButton::North)).unwrap();
    assert!(d.input(U, key("s", Modifiers::CTRL)).taken);
    assert!(d.input(U, pad(PadButton::North)).taken);
    assert_eq!(
        d.take_commands().iter().map(|r| &*r.command).collect::<Vec<_>>(),
        ["other"; 2]
    );
}

#[test]
fn editing_and_menu_search_keep_their_keys() {
    let mut d = page("<input id=edit><div navkeys=app><button id=m>Menu</button></div>");
    let edit = id(&d, "edit");
    for name in ["a", "c", "x", "v", "z", "y"] {
        d.register_command(Command::new(name, name).shortcut(Shortcut::primary(name)))
            .unwrap();
    }
    d.register_command(Command::new("redo", "Redo").shortcut(Shortcut::primary("z").shift()))
        .unwrap();
    for name in ["q", "Delete", "Backspace"] {
        d.register_command(Command::new(name, name).shortcut(Shortcut::new(name, Modifiers::NONE)))
            .unwrap();
    }
    d.register_command(save()).unwrap();
    d.focus(U, Some(edit), FocusFrom::Keyboard).unwrap();
    d.input(U, key("q", Modifiers::NONE));
    d.input(U, Input::Text("q"));
    d.input(U, pad(PadButton::North));
    assert_eq!(d.value(edit), Some("q "));
    d.input(U, key("Backspace", Modifiers::NONE));
    d.input(U, key("Delete", Modifiers::NONE));
    assert_eq!(d.value(edit), Some("q"));
    d.input(
        U,
        Input::Compose {
            text: "文",
            cursor: None,
        },
    );
    d.input(U, key("s", Modifiers::META));
    d.input(U, Input::Text("文"));
    for name in ["a", "c", "x", "v", "z", "y"] {
        d.input(U, key(name, Modifiers::CTRL));
    }
    d.input(U, key("Z", Modifiers::META | Modifiers::SHIFT));
    assert!(d.take_commands().is_empty());
    assert!(d.input(U, key("s", Modifiers::META)).taken);
    assert_eq!(d.take_commands().len(), 1);
    d.focus(U, Some(id(&d, "m")), FocusFrom::Keyboard).unwrap();
    d.input(U, key("q", Modifiers::NONE));
    assert!(d.take_commands().is_empty());
    d.focus(U, None, FocusFrom::Script).unwrap();
    d.input(U, key("q", Modifiers::NONE));
    d.input(U, key("z", Modifiers::CTRL));
    assert_eq!(d.take_commands().len(), 2);
}

#[test]
fn opening_a_palette_with_a_printable_key_does_not_type_it() {
    let mut d = page("<input id=palette>");
    let field = id(&d, "palette");
    d.register_command(Command::new("search", "Search").shortcut(Shortcut::new("/", Modifiers::NONE)))
        .unwrap();
    assert!(d.input(U, key("/", Modifiers::NONE)).taken);
    assert_eq!(d.take_commands().len(), 1);
    d.focus(U, Some(field), FocusFrom::Keyboard).unwrap();
    d.input(U, Input::Text("/"));
    d.input(U, Input::Key(KeyEvent::up("/", "Slash")));
    d.input(U, key("a", Modifiers::NONE));
    d.input(U, Input::Text("a"));
    assert_eq!(d.value(field), Some("a"));
}

#[test]
fn input_respects_layout_modifiers_repeat_and_releases_with_no_event_log() {
    let mut d = page("<button id=b></button>");
    let b = id(&d, "b");
    d.register_command(save()).unwrap();
    d.bind_command(b, "save").unwrap();
    d.register_command(
        Command::new("zoom", "Zoom")
            .shortcut(Shortcut::primary("+"))
            .repeat(true),
    )
    .unwrap();
    d.set_event_log(false);
    for (name, mods) in [
        ("s", Modifiers::CTRL | Modifiers::SHIFT),
        ("s", Modifiers::CTRL | Modifiers::ALT),
        ("s", Modifiers::CTRL | Modifiers::ALT_GRAPH),
        ("s", Modifiers::CTRL | Modifiers::META),
        ("Dead", Modifiers::CTRL),
        ("Process", Modifiers::CTRL),
        ("a", Modifiers::CTRL),
    ] {
        d.input(U, Input::Key(KeyEvent::down(name, "KeyS").with_mods(mods)));
    }
    d.input(U, Input::Key(KeyEvent::up("s", "KeyS").with_mods(Modifiers::CTRL)));
    d.input(
        U,
        Input::Pad {
            button: PadButton::North,
            down: false,
        },
    );
    assert!(d.take_commands().is_empty());
    d.access_action(U, b, AccessAction::Click);
    let physical = KeyEvent::down("ы", "KeyS").with_mods(Modifiers::CTRL);
    assert!(d.input(U, Input::Key(physical)).taken);
    assert!(d.input(U, Input::Key(physical.repeated(true))).taken);
    let plus = KeyEvent::down("+", "").with_mods(Modifiers::META).repeated(true);
    assert!(d.input(U, Input::Key(plus)).taken);
    assert!(d.events().is_empty());
    assert_eq!(
        d.take_commands().iter().map(|r| &*r.command).collect::<Vec<_>>(),
        ["save", "save", "zoom"]
    );
}

#[test]
fn palette_is_ordered_searchable_and_rechecks_state_when_chosen() {
    let mut d = Document::new();
    d.register_command(save()).unwrap();
    d.register_command(Command::new("file.export", "Écrire SVG")).unwrap();
    d.register_command(Command::new("image.export", "Export image"))
        .unwrap();
    assert_eq!(d.command_palette(U, "").len(), 3);
    let rows = d.command_palette(U, "EXPort");
    assert_eq!(
        rows.iter().map(|v| &*v.label).collect::<Vec<_>>(),
        ["Écrire SVG", "Export image"]
    );
    assert_eq!(d.command_palette(U, "éCRi   file").len(), 1);
    d.set_command_state("file.export", Scope::Window, State::Disabled)
        .unwrap();
    assert!(!d.invoke_command(U, &rows[0].command));
    assert!(d.invoke_command(U, &rows[1].command));
    assert_eq!(d.take_commands().len(), 1);
}

#[test]
fn invalid_input_fails_before_mutating_the_registry() {
    let mut d = page("<div id=no></div>");
    assert_eq!(d.register_command(Command::new("", "No")), Err(CommandError::EmptyId));
    assert_eq!(
        d.register_command(Command::new("no", " ")),
        Err(CommandError::EmptyLabel)
    );
    assert_eq!(
        d.register_command(Command::new("no", "No").gamepad(PadButton::South)),
        Err(CommandError::InvalidShortcut)
    );
    for (name, mods) in [
        ("", Modifiers::NONE),
        ("Tab", Modifiers::NONE),
        ("F99", Modifiers::NONE),
        ("Enter", Modifiers::NONE),
        ("e", Modifiers::CTRL | Modifiers::ALT),
        ("F10", Modifiers::SHIFT),
    ] {
        let cmd = Command::new("no", "No").shortcut(Shortcut::new(name, mods));
        assert_eq!(d.register_command(cmd), Err(CommandError::InvalidShortcut));
    }
    assert!(d.command_palette(U, "").is_empty());
    assert!(!d.invoke_command(U, "no"));
    assert_eq!(
        d.set_command_state("no", Scope::Document, State::Enabled),
        Change::Failed(CommandError::Unknown)
    );
    d.register_command(save()).unwrap();
    assert_eq!(d.bind_command(id(&d, "no"), "save"), Err(CommandError::NotButton));
}

#[test]
fn a_modal_can_block_a_destructive_command_and_restore_it_on_close() {
    let mut d = page("<dialog id=confirm><button id=cancel>Cancel</button></dialog>");
    let dialog = id(&d, "confirm");
    let cancel = id(&d, "cancel");
    d.register_command(Command::new("remove", "Remove").shortcut(Shortcut::new("Delete", Modifiers::NONE)))
        .unwrap();
    d.set_command_state("remove", Scope::Node(dialog), State::Disabled)
        .unwrap();
    d.show_modal(U, dialog).unwrap();
    d.update(SIZE);
    d.focus(U, Some(cancel), FocusFrom::Keyboard).unwrap();
    d.input(U, key("Delete", Modifiers::NONE));
    assert_eq!(d.command_view(U, "remove").unwrap().state, State::Disabled);
    assert!(d.take_commands().is_empty());
    d.close_dialog(U, dialog, None).unwrap();
    d.update(SIZE);
    d.input(U, key("Delete", Modifiers::NONE));
    assert_eq!(d.take_commands()[0].scope, Scope::Application);
}

#[cfg(feature = "im")]
#[test]
fn an_immediate_button_dispatches_once_across_frames() {
    use crate::im::Context;
    fn build(doc: &mut Document, cx: &mut Context) -> NodeId {
        let node = cx.frame(doc, |ui| {
            let node = ui.button("##save").node();
            ui.document().bind_command(node, "save").unwrap();
            node
        });
        doc.update(SIZE);
        node
    }
    let mut d = Document::new();
    d.register_command(save()).unwrap();
    let mut cx = Context::new(&mut d);
    let button = build(&mut d, &mut cx);
    for _ in 0..3 {
        assert_eq!(build(&mut d, &mut cx), button);
    }
    assert_eq!(d.text_content(button), "Save");
    d.access_action(U, button, AccessAction::Click);
    build(&mut d, &mut cx);
    assert_eq!(d.take_commands().len(), 1);
    d.set_command_state("save", Scope::Application, State::Disabled)
        .unwrap();
    build(&mut d, &mut cx);
    assert_eq!(d.access_action(U, button, AccessAction::Click), KeyOutcome::Ignored);
    assert!(d.take_commands().is_empty());
}
