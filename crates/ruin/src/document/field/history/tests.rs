use super::super::tests::{id, step};
use super::*;
use crate::{EventKind, FocusFrom, Input, Key, KeyEvent, Modifiers, NodeId};

const U: User = User::FIRST;

fn page(html: &str) -> (Document, NodeId) {
    let mut doc = Document::from_html("editor.html", html);
    let field = id(&doc, "edit");
    doc.set_event_log(true);
    step(&mut doc, |d| d.focus(U, Some(field), FocusFrom::Script));
    (doc, field)
}

fn key(d: &mut Document, key: &str, code: &str, mods: Modifiers) -> KeyOutcome {
    d.input(U, Input::Key(KeyEvent::down(key, code).with_mods(mods)))
        .outcome
}

fn marks(d: &Document) -> (usize, usize) {
    let selection = d.selection(U).unwrap();
    (selection.anchor, selection.caret)
}

#[test]
fn typing_coalesces_until_a_pause_a_move_or_a_focus_change() {
    let (mut d, field) = page("<input id=edit><input id=other>");
    for c in ["a", "b", "c"] {
        step(&mut d, |d| d.input(U, Input::Text(c)));
    }
    d.set_time(2.0);
    d.input(U, Input::Text("d"));
    d.select(U, 1, 1);
    d.select(U, 4, 4);
    d.input(U, Input::Text("e"));
    d.focus(U, d.element_by_id("other"), FocusFrom::Script);
    assert!(!d.can_undo_text(U));
    d.focus(U, Some(field), FocusFrom::Script);
    d.input(U, Input::Text("f"));
    for value in ["abcde", "abcd", "abc", ""] {
        assert!(d.can_undo_text(U));
        assert_eq!(step(&mut d, |d| d.undo_text(U)), KeyOutcome::Edited(field));
        assert_eq!(d.value(field), Some(value));
    }
    assert!(!d.can_undo_text(U));
    assert_eq!(d.undo_text(U), KeyOutcome::Caret(field));
    step(&mut d, |d| d.redo_text(U));
    assert_eq!(d.value(field), Some("abc"));
    step(&mut d, |d| d.input(U, Input::Text("!")));
    assert!(!d.can_redo_text(U));
    assert_eq!(d.redo_text(U), KeyOutcome::Caret(field));
}

#[test]
fn shortcut_and_menu_actions_log_each_edit_once_and_restore_a_backward_selection() {
    let (mut d, field) = page("<textarea id=edit>A\u{1f916}B</textarea>");
    d.select(U, 5, 1);
    step(&mut d, |d| d.paste(U, "two\r\nlines"));
    assert_eq!(d.value(field), Some("Atwo\nlinesB"));
    for (letter, code, mods, value, selection) in [
        ("\u{44f}", "KeyZ", Modifiers::CTRL, "A\u{1f916}B", (5, 1)),
        (
            "Z",
            "KeyZ",
            Modifiers::META | Modifiers::SHIFT,
            "Atwo\nlinesB",
            (10, 10),
        ),
        ("z", "KeyY", Modifiers::META, "A\u{1f916}B", (5, 1)),
        ("y", "KeyY", Modifiers::CTRL, "Atwo\nlinesB", (10, 10)),
    ] {
        step(&mut d, |d| {
            assert_eq!(key(d, letter, code, mods), KeyOutcome::Edited(field));
            assert_eq!(
                d.events()
                    .iter()
                    .filter(|e| e.node == field && e.kind == EventKind::Edited)
                    .count(),
                1
            );
        });
        assert_eq!(d.value(field), Some(value));
        assert_eq!(marks(&d), selection);
    }
    for ignored in ["Dead", "Process"] {
        key(&mut d, ignored, "KeyZ", Modifiers::CTRL);
    }
    key(&mut d, "z", "KeyZ", Modifiers::ALT | Modifiers::CTRL);
    assert_eq!(d.value(field), Some("Atwo\nlinesB"));
    step(&mut d, |d| {
        d.undo_text(U);
        assert_eq!(d.events().iter().filter(|e| e.kind == EventKind::Edited).count(), 1);
    });
    assert_eq!(d.selected_text(U), Some("\u{1f916}"));
    d.focus(U, None, FocusFrom::Script);
    assert_eq!(d.redo_text(U), KeyOutcome::Ignored);
    assert_eq!(key(&mut d, "z", "KeyZ", Modifiers::CTRL), KeyOutcome::Ignored);
}

#[test]
fn paste_cut_and_deletion_have_independent_steps() {
    let (mut d, f) = page("<input id=edit>");
    d.insert_text(U, "a");
    d.paste(U, "b");
    d.insert_text(U, "c");
    for _ in 0..2 {
        d.key_down(U, Key::Backspace, Modifiers::NONE);
    }
    assert_eq!(d.value(f), Some("a"));
    for expected in ["abc", "ab", "a", ""] {
        d.undo_text(U);
        assert_eq!(d.value(f), Some(expected));
    }
    d.set_value(f, "a\u{1f600}bcd");
    d.select(U, 1, 1);
    for _ in 0..2 {
        d.key_down(U, Key::Delete, Modifiers::NONE);
    }
    assert_eq!(d.value(f), Some("acd"));
    step(&mut d, |d| d.undo_text(U));
    assert_eq!(d.value(f), Some("a\u{1f600}bcd"));
    assert_eq!(marks(&d), (1, 1));
    d.select(U, 1, 5);
    d.cut(U);
    assert_eq!(d.value(f), Some("abcd"));
    d.undo_text(U);
    assert_eq!(d.selected_text(U), Some("\u{1f600}"));
}

#[test]
fn ime_replaces_a_selection_in_one_step_and_replays_only_committed_text() {
    let (mut d, f) = page("<input id=edit value=hello>");
    d.select(U, 5, 2);
    for text in ["n", "ni"] {
        step(&mut d, |d| d.input(U, Input::Compose { text, cursor: None }));
    }
    d.set_time(10.0);
    step(&mut d, |d| d.input(U, Input::Text("\u{4f60}")));
    assert_eq!(d.value(f), Some("he\u{4f60}"));
    step(&mut d, |d| d.undo_text(U));
    assert_eq!(d.value(f), Some("hello"));
    assert_eq!(marks(&d), (5, 2));
    assert!(!d.can_undo_text(U));
    step(&mut d, |d| d.redo_text(U));
    assert_eq!(d.value(f), Some("he\u{4f60}"));
    assert_eq!(d.composition(U), None);

    // winit sends an empty preedit just before the commit.
    d.undo_text(U);
    for text in ["n", ""] {
        d.input(U, Input::Compose { text, cursor: None });
    }
    step(&mut d, |d| d.input(U, Input::Text("\u{4f60}")));
    assert_eq!(d.value(f), Some("he\u{4f60}"));
    step(&mut d, |d| d.undo_text(U));
    assert_eq!(d.value(f), Some("hello"));
    assert_eq!(marks(&d), (5, 2));
}

#[test]
fn externally_replacing_a_value_resets_the_baseline_and_passwords_keep_no_edits() {
    let (mut d, f) = page("<input id=edit maxlength=2>");
    d.set_value(f, "over");
    d.select(U, 4, 0);
    d.paste(U, "long");
    assert_eq!(d.value(f), Some("lo"));
    assert!(!d.set_value(f, "lo").changed());
    d.undo_text(U);
    assert_eq!(d.value(f), Some("over"));
    d.set_value(f, "");
    assert!(!d.can_redo_text(U) && !d.can_undo_text(U));
    d.insert_text(U, "x");
    d.set_attr(f, "readonly", Some(""));
    assert!(!d.can_undo_text(U));
    assert_eq!(d.undo_text(U), KeyOutcome::Caret(f));
    d.set_attr(f, "readonly", None);
    assert!(d.can_undo_text(U));
    d.set_attr(f, "type", Some("password"));
    d.insert_text(U, "y");
    assert!(d.fields.list[d.field_index(f).unwrap()].history.is_none());
    d.set_attr(f, "type", Some("text"));
    assert!(!d.can_undo_text(U));
    assert_eq!(d.value(f), Some("xy"));
}

#[test]
fn a_system_prompt_replaces_the_whole_value_as_one_undoable_change() {
    let (mut d, field) = page("<input id=edit value=start>");
    d.insert_text(U, "!");
    d.select(U, 1, 4);
    step(&mut d, |d| d.commit_text(U, "new", crate::Submit::No));
    assert_eq!(d.value(field), Some("new"));
    step(&mut d, |d| d.undo_text(U));
    assert_eq!(d.value(field), Some("start!"));
    assert_eq!(marks(&d), (1, 4));
    d.undo_text(U);
    assert_eq!(d.value(field), Some("start"));
    d.redo_text(U);
    d.redo_text(U);
    assert_eq!(d.value(field), Some("new"));
}

#[test]
fn one_history_per_field_moves_the_other_users_caret_on_replay() {
    let (mut d, f) = page("<input id=edit value=end>");
    let other = User::new(2).unwrap();
    d.focus(other, Some(f), FocusFrom::Script);
    d.select(U, 0, 0);
    d.insert_text(U, "abc");
    assert_eq!(d.selection(other).unwrap().caret, 6);
    step(&mut d, |d| d.undo_text(U));
    assert_eq!(d.selection(other).unwrap().caret, 3);
    step(&mut d, |d| d.redo_text(U));
    assert_eq!(d.selection(other).unwrap().caret, 6);
    d.insert_text(other, "!");
    d.undo_text(U);
    assert_eq!(d.value(f), Some("abcend"));
}

#[cfg(feature = "bind")]
#[test]
fn two_way_bindings_see_history_edits_without_resetting_the_stack() {
    let (mut d, field) = page("<input id=edit>");
    let mut binds = crate::bind::Bindings::new();
    let name = binds.var("Ada".to_string());
    binds.input(&mut d, field, &name);
    for (key_name, expected) in [("", "Ada!"), ("z", "Ada"), ("y", "Ada!")] {
        step(&mut d, |d| {
            if key_name.is_empty() {
                d.input(U, Input::Text("!"));
            } else {
                key(d, key_name, "", Modifiers::CTRL);
            }
            binds.take_events(d, d.events());
            binds.flush(d);
            assert_eq!(name.peek(), expected);
            assert_eq!(d.value(field), Some(expected));
        });
    }
    name.set("Bo".to_string());
    binds.flush(&mut d);
    assert!(!d.can_undo_text(U) && !d.can_redo_text(U));
}

#[test]
fn retained_text_is_limited_even_with_only_a_few_pastes() {
    // Exercise the history directly so there is no need to lay out a megabyte of type.
    let (mut d, f) = page("<input id=edit>");
    let selection = d.selection(U).unwrap();
    let i = d.field_index(f).unwrap();
    let field = &mut d.fields.list[i];
    let large = "a".repeat(LIMIT / 2 + 1);
    for _ in 0..2 {
        field.remember((U, Origin::Single, 0.0), selection, 0..0, &large);
    }
    let stack = &mut field.history.as_mut().unwrap().steps;
    assert!(stack.undo(|_| {}));
    assert!(!stack.can_undo());
    field.remember((U, Origin::Single, 0.0), selection, 0..0, &"a".repeat(LIMIT + 1));
    assert!(field.history.is_none());
}
