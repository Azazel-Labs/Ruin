//! What's wrong with the text, on the page: what's under it, the box that says what, and the marks beside the scroll bar.

use super::*;
use crate::code::{Problem, Severity};

pub(super) fn problem(line: usize, at: Range<usize>, severity: Severity, message: &str) -> Problem {
    Problem::new(Place::new(line, at.start)..Place::new(line, at.end), severity, message)
}

pub(super) fn set(d: &mut Document, n: NodeId, problems: Vec<Problem>) {
    step(d, |d| {
        assert!(d.code_editor_mut(n).unwrap().set_problems(problems).changed())
    });
}

pub(super) fn has_class(d: &Document, n: NodeId, class: &str) -> bool {
    d.attr(n, "class").is_some_and(|all| all.split(' ').any(|c| c == class))
}

/// The boxes with this tag that are shown, from the top.
pub(super) fn boxes(d: &Document, n: NodeId, tag: &str) -> Vec<Rect> {
    let all = d.tree.descendants(n).filter(|&c| d.tag_name(c) == Some(tag));
    let mut all: Vec<Rect> = (all.filter(|&c| has_class(d, c, "on")))
        .filter_map(|c| d.drawn_rect(c))
        .collect();
    all.sort_by(|a, b| (a.y, a.x).partial_cmp(&(b.y, b.x)).unwrap());
    all
}

pub(super) fn one(d: &Document, n: NodeId, tag: &str) -> NodeId {
    d.tree.descendants(n).find(|&c| d.tag_name(c) == Some(tag)).unwrap()
}

#[test]
fn a_line_is_under_what_is_wrong() {
    let (mut d, n) = page("theme=Night", &lines(40));
    let (from, to) = (point(&mut d, n, 1, 4).0 - 1.0, point(&mut d, n, 1, 9).0 - 1.0);
    let letter = (to - from) / 5.0;
    set(
        &mut d,
        n,
        vec![
            problem(1, 4..7, Severity::Error, "no"),
            problem(1, 6..9, Severity::Error, "it touches the last one"),
            problem(1, 4..9, Severity::Warning, "both are seen"),
            problem(2, 10..10, Severity::Info, "nothing is a letter wide"),
            problem(3, 4..9, Severity::Hint, "three dots"),
            problem(30, 4..9, Severity::Error, "out of view"),
        ],
    );
    let near = |r: &Rect, x: f32, y: f32, w: f32| {
        assert!((r.x - x).abs() < 1.0 && (r.w - w).abs() < 1.0, "{r:?} {x} {w}");
        assert_eq!((r.y, r.h), (y, 19.0));
    };
    let error = boxes(&d, n, "ruin-code-error");
    assert_eq!(error.len(), 1);
    near(&error[0], from, 19.0, letter * 5.0);
    let warning = boxes(&d, n, "ruin-code-warning");
    assert_eq!(warning.len(), 1);
    near(&warning[0], from, 19.0, letter * 5.0);
    let info = boxes(&d, n, "ruin-code-info");
    assert_eq!(info.len(), 1);
    let (x, r) = (point(&mut d, n, 2, 10).0 - 1.0, &info[0]);
    assert!(r.x < x && x < r.x + r.w && r.w > 5.0 && r.w < 12.0, "{r:?} {x}");
    assert_eq!(boxes(&d, n, "ruin-code-hint").len(), 1);
    // They go with the text, and one that's typed in grows.
    step(&mut d, |d| key(d, "", "Enter"));
    near(&boxes(&d, n, "ruin-code-error")[0], from, 38.0, letter * 5.0);
    set(&mut d, n, Vec::new());
    for tag in ["error", "warning", "info", "hint"] {
        assert_eq!(boxes(&d, n, &format!("ruin-code-{tag}")), []);
    }
}

#[test]
fn one_over_several_lines_is_under_each() {
    let (mut d, n) = page("", &lines(40));
    let range = Place::new(1, 4)..Place::new(4, 0);
    set(&mut d, n, vec![Problem::new(range, Severity::Error, "no")]);
    let ys: Vec<f32> = boxes(&d, n, "ruin-code-error").iter().map(|r| r.y).collect();
    assert_eq!(
        ys,
        [19.0, 38.0, 57.0],
        "it has nothing of the line that it ends at the start of"
    );
}

#[test]
fn text_with_no_use_is_faded_and_what_is_going_away_is_crossed_out() {
    let (mut d, n) = page("theme=Night", "let one = two;\n");
    let mut unused = problem(0, 4..7, Severity::Hint, "never used");
    unused.unnecessary = true;
    let mut old = problem(0, 10..13, Severity::Hint, "going away");
    old.deprecated = true;
    set(&mut d, n, vec![unused, old]);
    let of = |d: &Document, class: &str| -> String {
        let all =
            (d.tree.descendants(n)).filter(|&c| d.tag_name(c) == Some("ruin-code-piece") && has_class(d, c, class));
        all.map(|c| d.text_inside(c)).collect::<Vec<_>>().join("|")
    };
    assert_eq!((of(&d, "faded"), of(&d, "old")), ("one".to_owned(), "two".to_owned()));
    assert_eq!(boxes(&d, n, "ruin-code-hint"), [], "how the text looks says it");
    assert_eq!(boxes(&d, n, "ruin-code-unused").len(), 1);
    // Typing before them moves both.
    step(&mut d, |d| d.input(User::FIRST, Input::Text("x")));
    assert_eq!((of(&d, "faded"), of(&d, "old")), ("one".to_owned(), "two".to_owned()));
    set(&mut d, n, Vec::new());
    assert_eq!((of(&d, "faded"), of(&d, "old")), (String::new(), String::new()));
}

#[test]
fn a_key_goes_to_the_next_one_and_a_box_says_what_it_is() {
    let (mut d, n) = page("theme=Night", &lines(60));
    let mut second = problem(30, 4..10, Severity::Warning, "hm\nwhy").from("lint", "W1");
    second.range.end.at = 10;
    set(&mut d, n, vec![problem(2, 4..9, Severity::Error, "not that"), second]);
    step(&mut d, |d| key(d, "", "F8"));
    let root = one(&d, n, "ruin-code-problem");
    let says = |d: &Document, tag: &str| d.text_inside(one(d, n, tag));
    assert_eq!(says(&d, "ruin-code-problem-count"), "1 of 2 problems");
    assert_eq!(says(&d, "ruin-code-problem-text"), "not that");
    assert!(has_class(&d, root, "error"));
    assert_eq!(caret(&d, n), (2, 4));
    let r = d.drawn_rect(root).unwrap();
    assert_eq!((r.y, r.h), (57.0, 76.0));
    // The arrow points at what it's about.
    let arrow = d.drawn_rect(one(&d, n, "ruin-code-problem-arrow")).unwrap();
    let x = d.code_caret_rect(n).unwrap().x;
    assert!((arrow.x + arrow.w / 2.0 - x).abs() <= 1.5, "{arrow:?} {x}");
    step(&mut d, |d| key(d, "", "F8"));
    assert_eq!(says(&d, "ruin-code-problem-count"), "2 of 2 problems");
    assert_eq!(says(&d, "ruin-code-problem-text"), "hm\nwhy");
    assert_eq!(says(&d, "ruin-code-problem-from"), "lint(W1)");
    assert!(has_class(&d, root, "warning") && !has_class(&d, root, "error"));
    let (line, r) = (d.code_caret_rect(n).unwrap(), d.drawn_rect(root).unwrap());
    assert!(line.y >= 0.0 && r.y + r.h <= 190.0, "both are in view: {line:?} {r:?}");
    // It stays where it is beside the text while that goes sideways.
    let scroll = one(&d, n, "ruin-code-scroll");
    step(&mut d, |d| d.scroll_set(scroll, (40.0, 400.0)));
    assert_eq!(d.drawn_rect(root).unwrap().x, r.x);
    step(&mut d, |d| key(d, "", "Escape"));
    assert!(!has_class(&d, root, "on"));
}

#[test]
fn its_buttons_do_what_the_keys_do_and_the_text_keeps_the_focus() {
    let (mut d, n) = page("", &lines(60));
    set(
        &mut d,
        n,
        vec![
            problem(2, 4..9, Severity::Error, "a"),
            problem(4, 4..9, Severity::Error, "b"),
        ],
    );
    key(&mut d, "", "F8");
    d.update(viewport());
    let press = |d: &mut Document, name: &str| {
        let all: Vec<NodeId> = d.tree.descendants(one(d, n, "ruin-code-problem")).collect();
        let button = all.into_iter().find(|&c| d.attr(c, "aria-label") == Some(name));
        let r = d.drawn_rect(button.unwrap()).unwrap();
        let at = (r.x + r.w / 2.0, r.y + r.h / 2.0);
        step(d, |d| {
            down(d, at);
            up(d, at);
        });
        assert_eq!(d.focused(User::FIRST), Some(n));
    };
    press(&mut d, "Go to Next Problem");
    assert_eq!(caret(&d, n), (4, 4));
    press(&mut d, "Go to Previous Problem");
    assert_eq!(caret(&d, n), (2, 4));
    // A press elsewhere in it isn't one in the text under it.
    let r = d.drawn_rect(one(&d, n, "ruin-code-problem-text")).unwrap();
    down(&mut d, (r.x + 2.0, r.y + 2.0));
    up(&mut d, (r.x + 2.0, r.y + 2.0));
    assert_eq!(caret(&d, n), (2, 4));
    press(&mut d, "Close");
    assert!(d.code_editor(n).unwrap().told().is_none());
}

#[test]
fn what_is_said_about_the_last_line_is_in_view() {
    let (mut d, n) = page("", lines(60).trim_end());
    set(&mut d, n, vec![problem(59, 4..9, Severity::Error, "a")]);
    step(&mut d, |d| key(d, "", "F8"));
    d.update(viewport());
    let r = d.drawn_rect(one(&d, n, "ruin-code-problem")).unwrap();
    assert!(r.y > 0.0 && r.y + r.h <= 190.0, "{r:?}");
}

#[test]
fn marks_beside_the_scroll_bar_are_where_they_are_in_the_whole_text() {
    let (mut d, n) = page("minimap=off", &lines(100));
    set(
        &mut d,
        n,
        vec![
            problem(50, 4..9, Severity::Error, "a"),
            problem(51, 4..9, Severity::Error, "b"),
            problem(80, 4..9, Severity::Warning, "c"),
        ],
    );
    let ruler = d.drawn_rect(one(&d, n, "ruin-code-ruler")).unwrap();
    assert_eq!((ruler.w, ruler.h), (14.0, 190.0));
    let error = boxes(&d, n, "ruin-code-ruler-error");
    assert_eq!(error.len(), 1, "they touch");
    let all = {
        let scroll = one(&d, n, "ruin-code-scroll");
        190.0 + d.scroll_range(scroll).unwrap().1
    };
    let middle = 51.0 * 19.0 / all * 190.0;
    assert!(
        (error[0].y + error[0].h / 2.0 - middle).abs() < 2.5,
        "{error:?} {middle}"
    );
    assert_eq!(boxes(&d, n, "ruin-code-ruler-warning").len(), 1);
    assert_eq!(boxes(&d, n, "ruin-code-ruler-caret")[0].h, 2.0);
    step(&mut d, |d| key(d, "c", "End"));
    let at = boxes(&d, n, "ruin-code-ruler-caret")[0].y;
    assert!(at > 100.0, "{at}");
}
