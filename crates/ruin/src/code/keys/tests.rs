use super::*;

/// An editor with these things so.
struct So(&'static [(&'static str, &'static str)]);

impl Context for So {
    fn value(&self, name: &str) -> &str {
        self.0.iter().find(|v| v.0 == name).map_or("", |v| v.1)
    }
}

const FOCUSED: So = So(&[("editorTextFocus", "true"), ("editorLangId", "rust")]);

fn press(keys: &Keymap, key: &str, code: &str, mods: Modifiers) -> Option<Found> {
    keys.find(None, &KeyEvent::down(key, code).with_mods(mods), &FOCUSED)
}

fn run(command: Command) -> Option<Found> {
    Some(Found::Act(Act::Run(command)))
}

#[test]
fn every_key_of_the_list_is_read() {
    for (command, keys) in usual::written() {
        assert!(act(command).is_some(), "{command}");
        read_keys(&keys.replace("mod", "ctrl")).unwrap();
    }
    for &(command, when) in usual::WHEN {
        assert!(act(command).is_some(), "{command}");
        when::check(when).unwrap();
    }
}

#[test]
fn keys_are_told_by_what_they_type_and_where_they_are() {
    let keys = Keymap::new(Platform::Windows);
    let (ctrl, shift, alt) = (Modifiers::CTRL, Modifiers::SHIFT, Modifiers::ALT);
    assert_eq!(press(&keys, "K", "KeyK", ctrl | shift), run(Command::DeleteLines));
    assert_eq!(press(&keys, "/", "Slash", ctrl), run(Command::CommentLine));
    // A German keyboard has that sign on Shift and 7, and a Russian one has no such letter as D.
    assert_eq!(press(&keys, "/", "Digit7", ctrl | shift), run(Command::CommentLine));
    assert_eq!(
        press(&keys, "в", "KeyD", ctrl),
        run(Command::AddSelectionToNextFindMatch)
    );
    // Dvorak's D isn't where a US keyboard's is.
    assert_eq!(
        press(&keys, "d", "KeyH", ctrl),
        run(Command::AddSelectionToNextFindMatch)
    );
    assert_eq!(press(&keys, "e", "KeyD", ctrl), None);
    assert_eq!(press(&keys, "ArrowUp", "ArrowUp", alt), run(Command::MoveLinesUp));
    assert_eq!(press(&keys, "a", "KeyA", Modifiers::NONE), None);
    assert_eq!(press(&keys, "Process", "KeyK", ctrl | shift), None);
}

#[test]
fn a_mac_has_its_own() {
    let keys = Keymap::new(Platform::MacOs);
    let (ctrl, meta) = (Modifiers::CTRL, Modifiers::META);
    assert_eq!(press(&keys, "/", "Slash", meta), run(Command::CommentLine));
    assert_eq!(press(&keys, "/", "Slash", ctrl), None);
    assert_eq!(press(&keys, "a", "KeyA", ctrl), run(Command::CursorLineStart));
    assert_eq!(press(&keys, "a", "KeyA", meta), run(Command::SelectAll));
}

#[test]
fn a_key_after_another_does_something_else() {
    let keys = Keymap::new(Platform::Linux);
    let ctrl = Modifiers::CTRL;
    let Some(Found::First(first)) = press(&keys, "k", "KeyK", ctrl) else {
        panic!("Ctrl+K is the first of two");
    };
    let then = |key, code| keys.find(Some(first), &KeyEvent::down(key, code).with_mods(ctrl), &FOCUSED);
    assert_eq!(then("c", "KeyC"), run(Command::AddCommentLine));
    assert_eq!(then("d", "KeyD"), run(Command::MoveSelectionToNextFindMatch));
    assert_eq!(then("x", "KeyX"), None);
}

#[test]
fn a_file_changes_them() {
    let mut keys = Keymap::new(Platform::Windows);
    let (ctrl, shift) = (Modifiers::CTRL, Modifiers::SHIFT);
    let unknown = keys
        .add(
            r#"// Place your key bindings in this file to override the defaults
            [
                {"key": "ctrl+d", "command": "editor.action.copyLinesDownAction", "when": "editorTextFocus && !editorReadonly"},
                {"key": "ctrl+d", "command": "undo", "when": "editorLangId == python"},
                {"key": "ctrl+shift+k", "command": "-editor.action.deleteLines", "when": "textInputFocus && !editorReadonly"},
                {"command": "-editor.action.commentLine"},
                {"key": "ctrl+l", "command": ""},
                {"key": "ctrl+[KeyJ]", "command": "editor.action.joinLines"},
                {"key": "f5", "command": "workbench.action.debug.start"},
            ]"#,
        )
        .unwrap();
    assert_eq!(unknown, ["workbench.action.debug.start"]);
    assert_eq!(press(&keys, "d", "KeyD", ctrl), run(Command::CopyLinesDown));
    assert_eq!(press(&keys, "K", "KeyK", ctrl | shift), None);
    assert_eq!(press(&keys, "/", "Slash", ctrl), None);
    assert_eq!(press(&keys, "l", "KeyL", ctrl), Some(Found::Act(Act::Nothing)));
    assert_eq!(press(&keys, "j", "KeyJ", ctrl), run(Command::JoinLines));
}

#[test]
fn a_file_with_a_fault_changes_nothing() {
    let mut keys = Keymap::new(Platform::Windows);
    for (file, problem) in [
        (r#"[{"command": "undo"}]"#, "a binding has no `key`"),
        (
            r#"[{"key": "ctrl+d", "command": "undo"}, {"key": "hyper+d"}]"#,
            "`hyper` in `hyper+d` is no key to hold down",
        ),
        (
            r#"[{"key": "ctrl+ö", "command": "undo"}]"#,
            "`ö` is no key that Ruin knows",
        ),
        (
            r#"[{"key": "a b c", "command": "undo"}]"#,
            "`a b c` takes more than two keys",
        ),
        (
            r#"[{"key": "a", "command": "undo", "when": "(a && b"}]"#,
            "`(a && b`: a `(` has no `)`",
        ),
    ] {
        assert_eq!(keys.add(file), Err(problem.to_owned()));
    }
    let d = press(&keys, "d", "KeyD", Modifiers::CTRL);
    assert_eq!(d, run(Command::AddSelectionToNextFindMatch));
}

#[test]
fn conditions_are_worked_out() {
    let context = So(&[("a", "true"), ("b", ""), ("lang", "rust"), ("no", "false")]);
    for (when, so) in [
        ("", true),
        ("a", true),
        ("!a", false),
        ("b || a && no", false),
        ("a || a && no", true),
        ("(b || a) && !no", true),
        ("!(a && b)", true),
        ("lang == rust && lang != 'c'", true),
        ("lang == 'rust'", true),
        ("!lang", false),
        (r"lang =~ /^ru\/|st$/i || a", true),
        ("unknown", false),
        ("true && !false", true),
    ] {
        when::check(when).unwrap();
        assert_eq!(when::holds(when, &context), so, "{when}");
    }
    for bad in [
        "a &&",
        "a b",
        "a == ",
        "x =~ y",
        "x =~ /y",
        "'a",
        "|| a",
        &"(".repeat(100),
    ] {
        assert!(when::check(bad).is_err(), "{bad}");
    }
}
