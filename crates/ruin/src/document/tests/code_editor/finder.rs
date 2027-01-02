//! The find box on a page: its keys, its fields and buttons, and what it has marked in the text.

use super::*;
use crate::document::access::Role;

/// The element of the find box with this name for a reader.
fn named(d: &Document, n: NodeId, label: &str) -> NodeId {
    let has = |&c: &NodeId| d.attr(c, "aria-label") == Some(label);
    d.tree.descendants(n).find(has).unwrap_or_else(|| panic!("no {label}"))
}

fn inner(d: &Document, n: NodeId, tag: &str) -> NodeId {
    let has = |&c: &NodeId| d.tag_name(c) == Some(tag);
    d.tree.descendants(n).find(has).unwrap_or_else(|| panic!("no {tag}"))
}

fn said(d: &Document, node: NodeId) -> String {
    d.text_content(node)
}

fn count(d: &Document, n: NodeId) -> String {
    said(d, inner(d, n, "ruin-code-count"))
}

fn is_open(d: &Document, n: NodeId) -> bool {
    d.attr(inner(d, n, "ruin-code-finder"), "class")
        .is_some_and(|c| c.split(' ').any(|c| c == "on"))
}

/// How many marks of a kind are in the text.
fn marks(d: &Document, n: NodeId, tag: &str) -> usize {
    let has = |&c: &NodeId| d.tag_name(c) == Some(tag) && d.attr(c, "class") == Some("on");
    d.tree.descendants(n).filter(has).count()
}

fn selected(d: &Document, n: NodeId) -> ((usize, usize), (usize, usize)) {
    let s = d.code_editor(n).unwrap().selections()[0];
    ((s.start().line, s.start().at), (s.end().line, s.end().at))
}

fn typed(d: &mut Document, text: &str) -> Response {
    let r = d.input(User::FIRST, Input::Text(text));
    d.update(viewport());
    r
}

fn click(d: &mut Document, node: NodeId) {
    let b = d.frame(viewport()).layout.box_of(node).unwrap().rect;
    let at = (b.x + b.w / 2.0, b.y + b.h / 2.0);
    down(d, at);
    up(d, at);
    d.update(viewport());
}

const TEXT: &str = "one two\nOne three\nbone\n";

#[test]
fn finds_what_is_typed_and_goes_through_it() {
    let (mut d, n) = page("", TEXT);
    key(&mut d, "c", "f");
    d.update(viewport());
    let find = named(&d, n, "Find");
    assert!(is_open(&d, n));
    assert_eq!(d.focused(User::FIRST), Some(find));
    assert_eq!(d.value(find), Some("one"), "the word at the cursor");
    typed(&mut d, "on");
    let r = typed(&mut d, "e");
    assert_eq!(r.outcome, KeyOutcome::Caret(n), "an app knows of the editor alone");
    assert_eq!(text(&d, n), TEXT, "it's typed in the field");
    assert_eq!(d.value(find), Some("one"));
    assert_eq!(count(&d, n), "1 of 3");
    assert_eq!(selected(&d, n), ((0, 0), (0, 3)));
    assert_eq!((marks(&d, n, "ruin-code-at"), marks(&d, n, "ruin-code-found")), (1, 2));
    key(&mut d, "", "Enter");
    d.update(viewport());
    assert_eq!((count(&d, n).as_str(), selected(&d, n)), ("2 of 3", ((1, 0), (1, 3))));
    key(&mut d, "s", "Enter");
    key(&mut d, "s", "Enter");
    d.update(viewport());
    assert_eq!((count(&d, n).as_str(), selected(&d, n)), ("3 of 3", ((2, 1), (2, 4))));
    // Its options.
    key(&mut d, "a", "c");
    d.update(viewport());
    assert_eq!(d.attr(named(&d, n, "Match Case"), "aria-checked"), Some("true"));
    assert!(count(&d, n).ends_with("of 2"), "{}", count(&d, n));
    let to = named(&d, n, "Match Whole Word");
    click(&mut d, to);
    assert!(count(&d, n).ends_with("of 1"), "{}", count(&d, n));
    assert_eq!(d.focused(User::FIRST), Some(find), "a button leaves the focus");
    typed(&mut d, "x");
    assert_eq!(count(&d, n), "No results");
    assert_eq!(marks(&d, n, "ruin-code-at") + marks(&d, n, "ruin-code-found"), 0);
    key(&mut d, "", "Escape");
    d.update(viewport());
    assert!(!is_open(&d, n));
    assert_eq!(d.focused(User::FIRST), Some(n));
}

#[test]
fn starts_from_what_is_selected() {
    let (mut d, n) = page("", TEXT);
    let select = |d: &mut Document, at: usize, to: usize| {
        let e = d.code_editor_mut(n).unwrap();
        e.set_selections([Selection::new(Place::new(1, at), Place::new(1, to))]);
        d.focus(User::FIRST, Some(n), FocusFrom::Script);
    };
    select(&mut d, 4, 9);
    key(&mut d, "c", "f");
    d.update(viewport());
    assert_eq!(d.value(named(&d, n, "Find")), Some("three"));
    assert_eq!(count(&d, n), "1 of 1");
    // All of it is selected, so what's typed takes its place.
    typed(&mut d, "b");
    assert_eq!(d.value(named(&d, n, "Find")), Some("b"));
    key(&mut d, "", "Escape");
    select(&mut d, 0, 3);
    key(&mut d, "c", "h");
    d.update(viewport());
    assert_eq!(d.value(named(&d, n, "Find")), Some("One"));
    assert_eq!(d.focused(User::FIRST), Some(named(&d, n, "Replace")));
}

#[test]
fn replaces_one_and_all() {
    let (mut d, n) = page("", TEXT);
    key(&mut d, "c", "h");
    typed(&mut d, "one");
    key(&mut d, "", "Tab");
    d.update(viewport());
    assert_eq!(d.focused(User::FIRST), Some(named(&d, n, "Replace")));
    typed(&mut d, "1");
    key(&mut d, "", "Enter");
    d.update(viewport());
    assert_eq!(text(&d, n), "1 two\nOne three\nbone\n");
    assert_eq!(selected(&d, n), ((1, 0), (1, 3)));
    let to = named(&d, n, "Replace All");
    click(&mut d, to);
    assert_eq!(text(&d, n), "1 two\n1 three\nb1\n");
    assert_eq!(count(&d, n), "No results");
    key(&mut d, "", "Escape");
    key(&mut d, "c", "z");
    assert_eq!(text(&d, n), "1 two\nOne three\nbone\n", "all at once");
}

#[test]
fn a_wrong_expression_says_so() {
    let (mut d, n) = page("", TEXT);
    key(&mut d, "c", "f");
    key(&mut d, "a", "r");
    typed(&mut d, "(one");
    let wrong = inner(&d, n, "ruin-code-wrong");
    assert!(!said(&d, wrong).is_empty());
    assert_eq!(d.attr(named(&d, n, "Find"), "aria-invalid"), Some("true"));
    typed(&mut d, ")");
    assert_eq!(said(&d, wrong), "");
    assert_eq!(count(&d, n), "1 of 3");
}

#[test]
fn looks_in_the_lines_selected() {
    let (mut d, n) = page("", TEXT);
    let e = d.code_editor_mut(n).unwrap();
    e.set_selections([Selection::new(Place::new(0, 0), Place::new(1, 9))]);
    key(&mut d, "c", "f");
    key(&mut d, "a", "l");
    typed(&mut d, "one");
    assert!(count(&d, n).ends_with("of 2"), "{}", count(&d, n));
    assert_eq!(marks(&d, n, "ruin-code-within"), 2);
    assert_eq!(d.attr(named(&d, n, "Find in Selection"), "aria-checked"), Some("true"));
}

#[test]
fn a_press_in_the_box_leaves_the_text_alone() {
    let (mut d, n) = page("", TEXT);
    key(&mut d, "", "ArrowRight");
    key(&mut d, "c", "f");
    d.update(viewport());
    let to = inner(&d, n, "ruin-code-count");
    click(&mut d, to);
    assert_eq!(caret(&d, n), (0, 1));
    assert_eq!(d.focused(User::FIRST), Some(named(&d, n, "Find")));
    // Keys that are the editor's stay in the field.
    typed(&mut d, "ab");
    key(&mut d, "", "Backspace");
    key(&mut d, "cs", "K");
    key(&mut d, "c", "Enter");
    d.update(viewport());
    assert_eq!(d.value(named(&d, n, "Find")), Some("a\n"));
    assert_eq!(text(&d, n), TEXT);
    let to = named(&d, n, "Close");
    click(&mut d, to);
    assert!(!is_open(&d, n));
    assert_eq!(d.focused(User::FIRST), Some(n));
}

#[test]
fn one_to_read_only_finds_but_replaces_nothing() {
    let (mut d, n) = page("readonly", TEXT);
    key(&mut d, "c", "h");
    d.update(viewport());
    assert!(!d.code_editor(n).unwrap().is_finding());
    key(&mut d, "c", "f");
    typed(&mut d, "one");
    assert_eq!(count(&d, n), "1 of 3");
    key(&mut d, "cs", "1");
    key(&mut d, "ca", "Enter");
    assert_eq!(text(&d, n), TEXT);
}

#[test]
fn each_step_is_as_a_fresh_frame_has_it() {
    let (mut d, n) = page("theme=Night", &lines(200));
    for (mods, k) in [("c", "h"), ("", "Tab"), ("s", "Tab"), ("a", "r")] {
        step(&mut d, |d| key(d, mods, k));
    }
    for t in ["1", "[", "0", "]"] {
        step(&mut d, |d| d.input(User::FIRST, Input::Text(t)));
    }
    for (mods, k) in [
        ("", "Enter"),
        ("", "Enter"),
        ("s", "Enter"),
        ("s", "Enter"),
        ("cs", "1"),
        ("ca", "Enter"),
        ("a", "w"),
        ("a", "Enter"),
        ("", "Escape"),
        ("", "Escape"),
        ("", "F3"),
        ("c", "f"),
    ] {
        step(&mut d, |d| key(d, mods, k));
    }
    step(&mut d, |d| d.code_editor_mut(n).unwrap().set_text("one"));
    step(&mut d, |d| d.set_attr(n, "style", Some("width: 200px")));
    step(&mut d, |d| key(d, "", "Escape"));
}

#[test]
fn a_reader_hears_the_box_and_presses_its_buttons() {
    let (mut d, n) = page("aria-label=Shader", TEXT);
    let read = |d: &Document| {
        let tree = d.access_tree(User::FIRST);
        (tree.iter().filter(|a| d.tree.is_inside(a.node, n) && a.node != n))
            .map(|a| (a.role, a.name.clone()))
            .collect::<Vec<_>>()
    };
    assert_eq!(read(&d), [], "nothing but the text until it's open");
    key(&mut d, "c", "f");
    typed(&mut d, "one");
    let all = read(&d);
    for (role, name) in [
        (Role::Dialog, "Find / Replace"),
        (Role::CheckBox, "Match Case"),
        (Role::Button, "Next Match"),
        (Role::Button, "Close"),
    ] {
        assert!(all.contains(&(role, name.to_owned())), "{role:?} {name} in {all:?}");
    }
    assert!(all.iter().any(|(_, name)| name == "Find"), "{all:?}");
    assert!(
        !all.iter().any(|(_, name)| name == "Replace All"),
        "it isn't shown: {all:?}"
    );
    let next = named(&d, n, "Next Match");
    d.activate(User::FIRST, next);
    d.update(viewport());
    assert_eq!(selected(&d, n), ((0, 0), (0, 3)));
    key(&mut d, "", "Escape");
    d.update(viewport());
    assert_eq!(read(&d), []);
}
