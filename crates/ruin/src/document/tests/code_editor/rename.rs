//! The field for another name.

use super::problems::{has_class, one};
use super::*;
use crate::code::{Answers, Ask, Edit, Question, RenamePlace};

fn start(attributes: &str, asks_first: bool) -> (Document, NodeId) {
    let (mut d, n) = page(attributes, "let one = 1;\none + one\n\n\n\n\n\n\n\n\n\n\n\n\nlast\n");
    d.code_editor_mut(n).unwrap().set_answers(Answers {
        renames: true,
        rename_places: asks_first,
        ..Default::default()
    });
    go(&mut d, n, 0, 5);
    (d, n)
}

fn go(d: &mut Document, n: NodeId, line: usize, at: usize) {
    let to = [Selection::at(Place::new(line, at))];
    step(d, |d| d.code_editor_mut(n).unwrap().set_selections(to));
}

fn asked(d: &mut Document) -> Option<Question> {
    d.take_code_question().map(|(_, question)| question)
}

fn field(d: &Document, n: NodeId) -> Option<NodeId> {
    let root = d.open_rename_box(n)?;
    assert!(has_class(d, root, "on"));
    d.tree.descendants(root).find(|&c| d.tag_name(c) == Some("input"))
}

#[test]
fn a_name_is_typed_by_the_one_it_is_for() {
    let (mut d, n) = start("theme=Night", false);
    assert_eq!(field(&d, n), None);
    step(&mut d, |d| key(d, "", "F2"));
    let input = field(&d, n).unwrap();
    assert_eq!((d.focused(User::FIRST), d.value(input)), (Some(input), Some("one")));
    let root = one(&d, n, "ruin-code-rename");
    let r = d.drawn_rect(root).unwrap();
    let (x, _) = point(&mut d, n, 0, 4);
    assert!(r.y == 19.0 && (r.x - x).abs() <= 1.5 && r.w > 200.0, "{r:?} {x}");
    // All of it is selected, so what's typed is the name.
    for letter in ["t", "w", "o"] {
        step(&mut d, |d| key(d, "", letter));
    }
    assert_eq!(
        (d.value(input), text(&d, n).starts_with("let one")),
        (Some("two"), true)
    );
    step(&mut d, |d| key(d, "", "Enter"));
    assert_eq!((field(&d, n), d.focused(User::FIRST)), (None, Some(n)));
    let question = asked(&mut d).unwrap();
    assert_eq!(question.ask, Ask::Rename { to: "two".to_owned() });
    let edit = |line, at: Range<usize>| Edit::new(Place::new(line, at.start)..Place::new(line, at.end), "two");
    let edits = vec![edit(0, 4..7), edit(1, 0..3), edit(1, 6..9)];
    step(&mut d, |d| {
        let out = d.code_editor_mut(n).unwrap().answer_rename(question.id, Ok(edits));
        assert!(out.changed());
    });
    assert!(text(&d, n).starts_with("let two = 1;\ntwo + two\n"));
    step(&mut d, |d| key(d, "c", "z"));
    assert!(text(&d, n).starts_with("let one = 1;\none + one\n"));
}

#[test]
fn escape_and_leaving_it_change_nothing() {
    let (mut d, n) = start("", false);
    for leaves in [false, true] {
        step(&mut d, |d| key(d, "", "F2"));
        step(&mut d, |d| key(d, "", "x"));
        let next = d.element_by_id("next");
        if leaves {
            step(&mut d, |d| d.focus(User::FIRST, next, FocusFrom::Script));
        } else {
            step(&mut d, |d| key(d, "", "Escape"));
        }
        assert_eq!((field(&d, n), asked(&mut d)), (None, None));
        assert_eq!(d.focused(User::FIRST), if leaves { next } else { Some(n) });
        step(&mut d, |d| d.focus(User::FIRST, Some(n), FocusFrom::Script));
    }
    assert!(text(&d, n).starts_with("let one"));
    // A change of the text from elsewhere ends it.
    step(&mut d, |d| key(d, "", "F2"));
    step(&mut d, |d| d.code_editor_mut(n).unwrap().set_text("new"));
    assert_eq!((field(&d, n), d.focused(User::FIRST)), (None, Some(n)));
}

#[test]
fn an_app_may_say_first_what_has_a_name() {
    let (mut d, n) = start("", true);
    step(&mut d, |d| key(d, "", "F2"));
    assert_eq!((field(&d, n), d.focused(User::FIRST)), (None, Some(n)));
    let question = asked(&mut d).unwrap();
    assert_eq!(question.ask, Ask::RenamePlace);
    step(&mut d, |d| {
        let editor = d.code_editor_mut(n).unwrap();
        editor.answer_rename_place(question.id, RenamePlace::Word);
    });
    assert_eq!((field(&d, n), d.focused(User::FIRST)), (field(&d, n), field(&d, n)));
    assert!(field(&d, n).is_some());
    step(&mut d, |d| key(d, "", "Escape"));
    step(&mut d, |d| key(d, "", "F2"));
    let question = asked(&mut d).unwrap();
    step(&mut d, |d| {
        let editor = d.code_editor_mut(n).unwrap();
        editor.answer_rename_place(question.id, RenamePlace::No("It has no name.".to_owned()));
    });
    assert_eq!(field(&d, n), None);
    let message = d.open_message(n).unwrap();
    assert_eq!(d.text_content(message).trim(), "It has no name.");
}

#[test]
fn a_host_that_says_what_keys_do_has_it_too() {
    let (mut d, n) = start("", false);
    step(&mut d, |d| key(d, "", "F2"));
    step(&mut d, |d| d.input(User::FIRST, Input::Text("two")));
    let nav = |d: &mut Document, key| {
        let input = Input::Nav {
            key,
            down: true,
            shift: false,
        };
        step(d, |d| d.input(User::FIRST, input));
    };
    nav(&mut d, Key::Left);
    assert!(field(&d, n).is_some());
    nav(&mut d, Key::Enter);
    assert_eq!(asked(&mut d).unwrap().ask, Ask::Rename { to: "two".to_owned() });
    step(&mut d, |d| key(d, "", "F2"));
    nav(&mut d, Key::Escape);
    assert_eq!((field(&d, n), d.focused(User::FIRST)), (None, Some(n)));
}

#[test]
fn one_to_read_only_has_none() {
    let (mut d, n) = start("readonly", false);
    step(&mut d, |d| key(d, "", "F2"));
    assert_eq!((field(&d, n), asked(&mut d)), (None, None));
}
