//! What a screen reader has of a code editor, and what it does there.

use super::*;
use crate::document::access::{AccessAction, AccessNode, AccessStates, Actions, Narrator, Role};

const PAGE: &str = r#"<html><head><style>body { margin: 0 } code-editor { height: 100px }</style></head><body>
<label for="code">Shader</label><code-editor id="code">fn a() {
    b
}
</code-editor><p>After</p></body></html>"#;

fn open(page: &str) -> (Document, NodeId) {
    let mut d = Document::from_html("p", page);
    d.update(viewport());
    let n = d.element_by_id("code").unwrap();
    (d, n)
}

fn read(d: &Document, n: NodeId) -> AccessNode {
    d.access_tree(User::FIRST).get(n).unwrap().clone()
}

fn lines(n: &AccessNode) -> Vec<&str> {
    n.text.as_ref().unwrap().lines.iter().map(|l| l.text.as_str()).collect()
}

fn selection(d: &Document, n: NodeId) -> Option<[(usize, usize); 2]> {
    read(d, n).text.unwrap().selection
}

#[test]
fn a_reader_has_its_lines_and_the_cursor() {
    let (mut d, n) = open(PAGE);
    let it = read(&d, n);
    assert_eq!((it.role, it.name.as_str()), (Role::MultilineTextInput, "Shader"));
    assert_eq!(lines(&it), ["fn a() {\n", "    b\n", "}\n", ""]);
    assert_eq!(it.value.as_deref(), Some("fn a() {\n    b\n}\n"));
    assert!(it.children.is_empty(), "its boxes are how it's drawn");
    assert!(
        it.actions
            .contains(Actions::FOCUS.or(Actions::SELECT).or(Actions::SET_VALUE))
    );
    assert_eq!(it.text.as_ref().unwrap().selection, None, "nobody is in it");

    // Each character is where it's drawn, and the line break has no width.
    let text = it.text.unwrap();
    let (first, second) = (&text.lines[0], &text.lines[1]);
    assert_eq!(first.edges.len(), 10);
    assert!(first.edges[..9].is_sorted_by(|a, b| a < b));
    assert_eq!(first.edges[8], first.edges[9]);
    let (a, b) = (first.bounds.unwrap(), second.bounds.unwrap());
    assert!(it.bounds.unwrap().x < a.x && a.y < b.y && a.w > b.w, "{a:?} {b:?}");

    d.focus(User::FIRST, Some(n), FocusFrom::Keyboard);
    d.code_editor_mut(n)
        .unwrap()
        .set_selections([Selection::new(Place::new(0, 3), Place::new(1, 4))]);
    d.update(viewport());
    assert_eq!(selection(&d, n), Some([(0, 3), (1, 4)]));
}

#[test]
fn a_reader_moves_the_cursor_and_writes() {
    let (mut d, n) = open(PAGE);
    d.access_action(User::FIRST, n, AccessAction::Select([(0, 3), (1, 5)]));
    assert_eq!(d.focused(User::FIRST), Some(n));
    let now = d.code_editor(n).unwrap().selections();
    assert_eq!(now, [Selection::new(Place::new(0, 3), Place::new(1, 5))]);
    // After a line's break is the next line, and past that there's nothing.
    d.access_action(User::FIRST, n, AccessAction::Select([(0, 9), (0, 9)]));
    assert_eq!(
        d.code_editor(n).unwrap().selections(),
        [Selection::at(Place::new(1, 0))]
    );
    d.access_action(User::FIRST, n, AccessAction::Select([(0, 10), (9, 0)]));
    assert_eq!(
        d.code_editor(n).unwrap().selections(),
        [Selection::at(Place::new(1, 0))]
    );

    d.access_action(User::FIRST, n, AccessAction::SetValue("other"));
    d.update(viewport());
    assert_eq!(lines(&read(&d, n)), ["other"]);
    key(&mut d, "c", "z");
    assert_eq!(d.value(n), Some("fn a() {\n    b\n}\n"));

    d.set_attr(n, "readonly", Some(""));
    d.update(viewport());
    let it = read(&d, n);
    assert!(it.states.contains(AccessStates::READ_ONLY));
    assert!(it.actions.contains(Actions::SELECT) && !it.actions.contains(Actions::SET_VALUE));
}

#[test]
fn a_reader_has_part_of_a_long_file() {
    let (mut d, n) = open(PAGE);
    let long: String = (0..9000).map(|i| format!("line {i}\n")).collect();
    d.code_editor_mut(n).unwrap().set_text(&long);
    d.focus(User::FIRST, Some(n), FocusFrom::Keyboard);
    d.update(viewport());
    let it = read(&d, n);
    assert_eq!((it.first_line, lines(&it).len()), (0, 2000));
    assert!(!it.actions.contains(Actions::SET_VALUE), "it would lose the rest");

    d.code_editor_mut(n)
        .unwrap()
        .set_selections([Selection::new(Place::new(10, 0), Place::new(5000, 2))]);
    d.reveal_code(n);
    d.update(viewport());
    let it = read(&d, n);
    assert_eq!(it.first_line, 4000);
    assert_eq!(lines(&it)[1000], "line 5000\n");
    let text = it.text.unwrap();
    assert_eq!(text.selection, Some([(0, 0), (1000, 2)]));
    assert!(text.lines[1000].bounds.is_some() && text.lines[0].bounds.is_none());
    d.access_action(User::FIRST, n, AccessAction::Select([(1001, 1), (1001, 1)]));
    assert_eq!(
        d.code_editor(n).unwrap().selections(),
        [Selection::at(Place::new(5001, 1))]
    );
}

#[test]
fn the_narrator_says_a_line_and_what_is_typed() {
    let (mut d, n) = open(PAGE);
    let long: String = (0..9000).map(|i| format!("line {i}\n")).collect();
    d.code_editor_mut(n).unwrap().set_text(&long);
    let mut narrator = Narrator::default();
    d.update(viewport());
    narrator.update(&d, User::FIRST);
    d.focus(User::FIRST, Some(n), FocusFrom::Keyboard);
    d.update(viewport());
    let mut said = |d: &mut Document| -> Vec<String> {
        d.update(viewport());
        narrator
            .update(d, User::FIRST)
            .iter()
            .map(|s| s.text.to_string())
            .collect()
    };
    let first = said(&mut d);
    assert!(
        first.len() == 1 && first[0].starts_with("Shader") && first[0].ends_with("line 0"),
        "{first:?}"
    );
    d.code_action(User::FIRST, Key::Down, false);
    assert_eq!(said(&mut d), ["line 1"]);
    key(&mut d, "", "x");
    assert_eq!(said(&mut d), ["x"]);
    // Further on are other lines, and none of them is new.
    d.code_editor_mut(n)
        .unwrap()
        .set_selections([Selection::at(Place::new(7000, 0))]);
    assert_eq!(said(&mut d), ["line 7000"]);
}
