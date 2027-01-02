//! The list of suggestions on a page: where it is, what's in it, its keys and the pointer, and what a reader hears.

use super::*;
use crate::code::{Answers, Suggested, Suggesting, Suggestion, SuggestionKind};
use crate::document::access::Role;
use crate::layout::Rect;

/// Types something at the top of the text, and answers what the editor asks for with some of each kind.
pub(super) fn offer(d: &mut Document, n: NodeId, typed: &str) {
    let e = d.code_editor_mut(n).unwrap();
    e.set_suggesting(Suggesting {
        app: true,
        ..Suggesting::default()
    });
    e.set_selections([Selection::at(Place::new(0, 0))]);
    d.reveal_code(n);
    d.input(User::FIRST, Input::Text(typed));
    d.update(viewport());
    answer(d, n);
    d.update(viewport());
}

fn answer(d: &mut Document, n: NodeId) {
    use SuggestionKind as K;
    let item = |label: &str, kind, detail: &str, documentation: &str| Suggestion {
        detail: detail.into(),
        documentation: documentation.into(),
        ..Suggestion::new(label, kind)
    };
    let mut all = vec![
        Suggestion {
            label_detail: "(text: &str)".into(),
            ..item(
                "print",
                K::Function,
                "fn(&str) -> usize",
                "Writes text, and says how much.\n\nIt may wait.",
            )
        },
        Suggestion {
            description: "std::ptr".into(),
            ..item("pointer", K::Class, "struct Pointer", "")
        },
        Suggestion {
            deprecated: true,
            ..item("plain", K::Method, "", "")
        },
        item("pink", K::Color, "#ff80c0", ""),
    ];
    let kinds = [
        K::Constructor,
        K::Field,
        K::Variable,
        K::Struct,
        K::Interface,
        K::Module,
        K::Property,
        K::Event,
        K::Operator,
    ];
    let more = [
        K::Unit,
        K::Value,
        K::Constant,
        K::Enum,
        K::EnumMember,
        K::Keyword,
        K::Text,
        K::File,
        K::Reference,
    ];
    let last = [K::Folder, K::TypeParameter, K::Snippet];
    for kind in kinds.into_iter().chain(more).chain(last) {
        all.push(item(&format!("pz{kind:?}"), kind, "", ""));
    }
    let e = d.code_editor_mut(n).unwrap();
    let id = e.suggestions_wanted().expect("it asks").id;
    e.suggest(id, all, Suggested::All);
}

fn open(text: &str) -> (Document, NodeId) {
    let (mut d, n) = page("", text);
    offer(&mut d, n, "p");
    (d, n)
}

fn inner(d: &Document, n: NodeId, tag: &str) -> NodeId {
    let has = |&c: &NodeId| d.tag_name(c) == Some(tag);
    d.tree.descendants(n).find(has).unwrap_or_else(|| panic!("no {tag}"))
}

fn is(d: &Document, n: NodeId, tag: &str, class: &str) -> bool {
    d.attr(inner(d, n, tag), "class")
        .is_some_and(|c| c.split(' ').any(|c| c == class))
}

/// The rows that are in view, by what a reader hears.
fn rows(d: &Document, n: NodeId) -> Vec<String> {
    let has = |&c: &NodeId| {
        d.tag_name(c) == Some("ruin-code-suggestion") && d.attr(c, "class").is_some_and(|c| c.contains("used"))
    };
    (d.tree.descendants(n).filter(has))
        .map(|c| d.attr(c, "aria-label").unwrap().to_owned())
        .collect()
}

fn row(d: &Document, n: NodeId, starts: &str) -> NodeId {
    let has = |&c: &NodeId| {
        d.tag_name(c) == Some("ruin-code-suggestion") && d.attr(c, "aria-label").is_some_and(|l| l.starts_with(starts))
    };
    d.tree.descendants(n).find(has).unwrap_or_else(|| panic!("no {starts}"))
}

fn rect(d: &Document, node: NodeId) -> Rect {
    d.drawn_rect(node).unwrap()
}

fn click(d: &mut Document, at: (f32, f32)) {
    down(d, at);
    up(d, at);
    d.update(viewport());
}

fn middle(r: Rect) -> (f32, f32) {
    (r.x + r.w / 2.0, r.y + r.h / 2.0)
}

fn chosen(d: &Document, n: NodeId) -> String {
    d.code_editor(n)
        .unwrap()
        .chosen_suggestion()
        .map_or(String::new(), |s| s.label.clone())
}

/// What's drawn is as a fresh frame has it.
fn checked(d: &mut Document) {
    step(d, |_| {});
}

#[test]
fn a_list_is_under_the_line_and_has_elements_for_what_is_in_view() {
    let (mut d, n) = open("\nend\n");
    checked(&mut d);
    assert!(is(&d, n, "ruin-code-suggestions", "on"));
    let shown = rows(&d, n);
    assert!(shown.len() <= 13, "{shown:?}");
    assert!(shown.iter().any(|r| r == "print (text: &str), Function"), "{shown:?}");
    let list = rect(&d, inner(&d, n, "ruin-code-suggestions"));
    let line = rect(&d, inner(&d, n, "ruin-code-line"));
    assert_eq!(list.y, line.bottom());
    assert_eq!(list.w, 430.0);
    // It goes past the editor's bottom edge, or over its text, and never out of the window.
    assert!(list.bottom() <= viewport().height);
}

#[test]
fn keys_go_through_the_list_and_it_scrolls_along() {
    let (mut d, n) = open("\nend\n");
    let count = d.code_editor(n).unwrap().suggestion_count();
    for _ in 0..count - 1 {
        key(&mut d, "", "ArrowDown");
        checked(&mut d);
        let list = rect(&d, inner(&d, n, "ruin-code-suggested"));
        let on = d.chosen_suggestion_row(n).expect("it's in view");
        let on = rect(&d, on);
        assert!(
            on.y >= list.y - 0.5 && on.bottom() <= list.bottom() + 0.5,
            "{on:?} in {list:?}"
        );
    }
    key(&mut d, "", "ArrowDown");
    checked(&mut d);
    assert_eq!(d.code_editor(n).unwrap().chosen_row(), Some(0), "it goes around");
    assert_eq!(d.scroll_offset(inner(&d, n, "ruin-code-suggested")), (0.0, 0.0));
    assert_eq!(text(&d, n), "p\nend\n");
    key(&mut d, "", "Escape");
    checked(&mut d);
    assert!(!is(&d, n, "ruin-code-suggestions", "on"));
    assert_eq!(text(&d, n), "p\nend\n");
}

#[test]
fn a_click_takes_one_and_the_text_keeps_the_focus() {
    let (mut d, n) = open("\nend\n");
    let at = middle(rect(&d, row(&d, n, "pointer")));
    click(&mut d, at);
    checked(&mut d);
    assert_eq!(text(&d, n), "pointer\nend\n");
    assert_eq!(d.focused(User::FIRST), Some(n));
    assert_eq!(caret(&d, n), (0, 7));
    assert!(!is(&d, n, "ruin-code-suggestions", "on"));
}

#[test]
fn a_wheel_over_the_list_scrolls_it_alone() {
    let (mut d, n) = page("style=\"height: 100px\"", &"\n".repeat(200));
    offer(&mut d, n, "p");
    let list = inner(&d, n, "ruin-code-suggested");
    let (x, y) = middle(rect(&d, list));
    let was = chosen(&d, n);
    moved(&mut d, (x, y));
    for _ in 0..30 {
        d.input(User::FIRST, Input::Wheel { dx: 0.0, dy: 60.0 });
        checked(&mut d);
    }
    let (_, most) = d.scroll_range(list).unwrap();
    assert!(most > 0.0);
    assert_eq!(d.scroll_offset(list).1, most);
    assert_eq!(
        d.scroll_offset(inner(&d, n, "ruin-code-scroll")).1,
        0.0,
        "the text stays"
    );
    assert_eq!(chosen(&d, n), was);
    assert!(rows(&d, n).last().unwrap().starts_with("pz"));
}

#[test]
fn what_is_known_of_the_chosen_one_is_beside_it() {
    let (mut d, n) = open("\nend\n");
    while chosen(&d, n) != "print" {
        key(&mut d, "", "ArrowDown");
    }
    checked(&mut d);
    assert!(!is(&d, n, "ruin-code-details", "on"));
    key(&mut d, "c", " ");
    checked(&mut d);
    assert!(is(&d, n, "ruin-code-details", "on"));
    let (list, details) = (inner(&d, n, "ruin-code-suggestions"), inner(&d, n, "ruin-code-details"));
    let (l, b) = (rect(&d, list), rect(&d, details));
    assert!(
        b.x >= l.right() - 1.0 || b.y >= l.bottom() - 1.0 || b.right() <= l.x + 1.0,
        "{b:?} {l:?}"
    );
    assert!(b.right() <= viewport().width && b.bottom() <= viewport().height);
    assert_eq!(
        d.text_content(inner(&d, details, "ruin-code-details-type")),
        "fn(&str) -> usize"
    );
    let heard = d.attr(row(&d, n, "print"), "aria-label").unwrap();
    assert!(heard.contains(", docs: fn(&str) -> usizeWrites text"), "{heard}");
    // Its button closes it, and the list stays.
    let close = middle(rect(&d, inner(&d, details, "ruin-code-button")));
    click(&mut d, close);
    checked(&mut d);
    assert!(!is(&d, n, "ruin-code-details", "on"));
    assert!(is(&d, n, "ruin-code-suggestions", "on"));
    assert_eq!(d.focused(User::FIRST), Some(n));
}

#[test]
fn what_the_app_says_later_takes_the_place_of_what_was_said() {
    let (mut d, n) = page("theme=Night", "");
    d.set_time(1.0);
    let e = d.code_editor_mut(n).unwrap();
    e.set_suggesting(Suggesting {
        app: true,
        ..Suggesting::default()
    });
    e.set_answers(Answers {
        suggestion_details: true,
        ..Answers::default()
    });
    d.reveal_code(n);
    key(&mut d, "c", " ");
    let (_, wanted) = d.take_suggestions_wanted().unwrap();
    let all = ["one", "two"].map(|label| Suggestion::new(label, SuggestionKind::Method));
    let _ = (d.code_editor_mut(n).unwrap()).suggest(wanted.id, all, Suggested::All);
    key(&mut d, "c", " ");
    checked(&mut d);
    let says = |d: &Document| {
        let on = is(d, n, "ruin-code-details", "on");
        on.then(|| d.text_content(inner(d, n, "ruin-code-details")).trim().to_owned())
    };
    // Nothing is known yet, which is said once it takes a while.
    assert_eq!(says(&d), None);
    let (_, first) = d.take_code_question().unwrap();
    d.set_time(1.3);
    checked(&mut d);
    assert_eq!(says(&d).as_deref(), Some("Loading..."));
    let more = |text: &str| Suggestion {
        documentation: text.to_owned(),
        documentation_is_markdown: true,
        ..Suggestion::default()
    };
    let answer = |d: &mut Document, id, text| {
        let _ = (d.code_editor_mut(n).unwrap()).answer_suggestion(id, more(text));
        checked(d);
    };
    answer(
        &mut d,
        first.id,
        "The *first*.\n```c\nlet a;\n```\n[more](https://a.b/c)",
    );
    let first_says = says(&d);
    assert!(first_says.as_ref().unwrap().starts_with("The first."), "{first_says:?}");
    let piece = inner(&d, inner(&d, n, "ruin-code-details"), "ruin-code-piece");
    assert!(d.attr(piece, "class").is_some_and(|class| !class.is_empty()));
    // The box stays as it is while the next one is asked about.
    key(&mut d, "", "ArrowDown");
    checked(&mut d);
    assert_eq!((chosen(&d, n).as_str(), says(&d)), ("two", first_says));
    let (_, second) = d.take_code_question().unwrap();
    answer(&mut d, second.id, "The **second**.");
    assert_eq!(says(&d).as_deref(), Some("The second."));
    answer(&mut d, second.id, "");
    assert_eq!(says(&d).as_deref(), Some("The second."), "it has its answer");
}

#[test]
fn near_the_bottom_it_is_over_the_line() {
    let (mut d, n) = page("style=\"height: 600px\"", &lines(200));
    let e = d.code_editor_mut(n).unwrap();
    e.set_suggesting(Suggesting {
        app: true,
        ..Suggesting::default()
    });
    let (_, tall) = d.scroll_range(inner(&d, n, "ruin-code-scroll")).unwrap();
    assert!(tall > 0.0);
    // The last line that's all in view.
    let scroll = rect(&d, inner(&d, n, "ruin-code-scroll"));
    let line = (scroll.h / rect(&d, inner(&d, n, "ruin-code-line")).h) as usize - 2;
    let e = d.code_editor_mut(n).unwrap();
    e.set_selections([Selection::at(Place::new(line, 0))]);
    d.input(User::FIRST, Input::Text("p"));
    answer(&mut d, n);
    d.update(viewport());
    checked(&mut d);
    let list = rect(&d, inner(&d, n, "ruin-code-suggestions"));
    let (_, y) = point(&mut d, n, line, 0);
    assert!(list.bottom() <= y && list.bottom() > y - 30.0, "{list:?} over {y}");
    assert!(list.y >= 0.0);
}

#[test]
fn one_who_leaves_has_no_list_after_it() {
    let (mut d, n) = open("\nend\n");
    d.focus(User::FIRST, None, FocusFrom::Script);
    checked(&mut d);
    assert!(!is(&d, n, "ruin-code-suggestions", "on"));
    assert_eq!(d.code_editor(n).unwrap().suggestion_count(), 0);
}

#[test]
fn a_list_that_was_asked_for_says_that_it_is_loading() {
    let (mut d, n) = page("", "\n");
    d.code_editor_mut(n).unwrap().set_suggesting(Suggesting {
        app: true,
        words: false,
        ..Suggesting::default()
    });
    key(&mut d, "c", " ");
    d.update(viewport());
    assert!(!is(&d, n, "ruin-code-suggestions", "on"), "not at once");
    let now = d.media.time;
    d.set_time(now + 0.3);
    checked(&mut d);
    let message = inner(&d, n, "ruin-code-suggest-message");
    assert!(is(&d, n, "ruin-code-suggestions", "on"));
    assert_eq!(d.text_content(message), "Loading...");
    let e = d.code_editor_mut(n).unwrap();
    let id = e.suggestions_wanted().unwrap().id;
    e.suggest(id, Vec::new(), Suggested::All);
    checked(&mut d);
    assert_eq!(d.text_content(message), "No suggestions.");
    key(&mut d, "", "Escape");
    checked(&mut d);
    assert!(!is(&d, n, "ruin-code-suggestions", "on"));
}

#[test]
fn a_reader_is_at_the_chosen_row() {
    let (mut d, n) = open("\nend\n");
    key(&mut d, "", "ArrowDown");
    d.update(viewport());
    let tree = d.access_tree(User::FIRST);
    let editor = tree.get(n).unwrap();
    let on = tree.get(editor.active_descendant.expect("one is chosen")).unwrap();
    assert_eq!(on.role, Role::ListBoxOption);
    assert!(on.name.starts_with(&chosen(&d, n)));
    let count = d.code_editor(n).unwrap().suggestion_count();
    assert_eq!(on.position, Some((2, count as u32)));
}
