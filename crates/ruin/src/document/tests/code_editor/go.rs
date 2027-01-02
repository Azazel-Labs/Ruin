//! Going to where something is defined, and the small message at the cursor.

use super::problems::{boxes, has_class, one};
use super::*;
use crate::code::{Answers, Ask, Question, Target};

/// An editor of 60 lines, with an app that knows where things are defined.
fn start() -> (Document, NodeId) {
    let (mut d, n) = page("theme=Night", &lines(60));
    d.code_editor_mut(n).unwrap().set_answers(Answers {
        definitions: true,
        ..Default::default()
    });
    (d, n)
}

fn asked(d: &mut Document, n: NodeId) -> Option<Question> {
    d.take_code_question().map(|(node, question)| {
        assert_eq!((node, &question.ask), (n, &Ask::Definition));
        question
    })
}

/// The app answers that it's on a line.
fn answer(d: &mut Document, n: NodeId, question: &Question, line: Option<usize>) {
    let at = line.map(|line| Target::here(Place::new(line, 4)..Place::new(line, 10)));
    step(d, |d| {
        d.code_editor_mut(n).unwrap().answer_definition(question.id, at);
    });
}

fn hold(d: &mut Document, held: bool) {
    let k = if held {
        KeyEvent::down("Control", "ControlLeft")
    } else {
        KeyEvent::up("Control", "ControlLeft")
    };
    step(d, |d| d.input(User::FIRST, Input::Key(k)));
}

/// The text that looks like a link.
fn link(d: &Document, n: NodeId) -> String {
    let all = (d.tree.descendants(n)).filter(|&c| has_class(d, c, "link"));
    all.map(|c| d.text_content(c)).collect()
}

fn says(d: &Document, n: NodeId) -> Option<String> {
    d.open_message(n).map(|root| {
        assert!(has_class(d, root, "on"));
        d.text_content(root).trim().to_owned()
    })
}

fn scrolled(d: &Document, n: NodeId) -> f32 {
    d.media.scroll_offset(one(d, n, "ruin-code-scroll")).1
}

#[test]
fn a_key_goes_there_and_it_is_marked_for_a_moment() {
    let (mut d, n) = start();
    step(&mut d, |d| key(d, "", "F12"));
    let question = asked(&mut d, n).unwrap();
    answer(&mut d, n, &question, Some(40));
    assert_eq!(caret(&d, n), (40, 4));
    // It's over the middle where there's room for that, and here three lines are under it.
    assert_eq!(scrolled(&d, n), 34.0 * 19.0);
    let mark = boxes(&d, n, "ruin-code-arrived");
    assert_eq!((mark.len(), mark[0].y), (1, 114.0));
    step(&mut d, |d| d.set_time(0.4));
    assert_eq!(boxes(&d, n, "ruin-code-arrived"), []);
    // What's in view already stays where it is.
    step(&mut d, |d| key(d, "", "F12"));
    let question = asked(&mut d, n).unwrap();
    answer(&mut d, n, &question, Some(38));
    assert_eq!((caret(&d, n), scrolled(&d, n)), ((38, 4), 34.0 * 19.0));
    // At the end of the text there isn't so much under it.
    step(&mut d, |d| key(d, "", "F12"));
    let question = asked(&mut d, n).unwrap();
    answer(&mut d, n, &question, Some(59));
    assert_eq!(caret(&d, n), (59, 4));
    let line = d.code_caret_rect(n).unwrap();
    assert!(line.y >= 0.0 && line.y + line.h <= 190.0, "{line:?}");
}

#[test]
fn what_is_under_the_mouse_is_a_link_while_the_key_is_held() {
    let (mut d, n) = start();
    let at = point(&mut d, n, 1, 6);
    step(&mut d, |d| moved(d, at));
    assert_eq!(asked(&mut d, n), None);
    hold(&mut d, true);
    let question = asked(&mut d, n).unwrap();
    assert_eq!((question.place.line, link(&d, n)), (1, String::new()));
    answer(&mut d, n, &question, Some(3));
    assert_eq!(link(&d, n), "line2");
    // Another letter of it isn't another question.
    step(&mut d, |d| moved(d, (at.0 + 9.0, at.1)));
    assert_eq!((asked(&mut d, n), &*link(&d, n)), (None, "line2"));
    hold(&mut d, false);
    assert_eq!(link(&d, n), "");
    // One that's defined nowhere isn't one, and a click says nothing.
    hold(&mut d, true);
    let question = asked(&mut d, n).unwrap();
    answer(&mut d, n, &question, None);
    assert_eq!(link(&d, n), "");
    step(&mut d, |d| {
        down(d, at);
        up(d, at);
    });
    assert_eq!((says(&d, n), caret(&d, n).0), (None, 1));
}

#[test]
fn a_click_goes_there() {
    let (mut d, n) = start();
    let at = point(&mut d, n, 1, 6);
    step(&mut d, |d| moved(d, at));
    hold(&mut d, true);
    let question = asked(&mut d, n).unwrap();
    answer(&mut d, n, &question, Some(3));
    step(&mut d, |d| {
        down(d, at);
    });
    assert_eq!(caret(&d, n).0, 1);
    step(&mut d, |d| up(d, at));
    assert_eq!((caret(&d, n), &*link(&d, n)), ((3, 4), ""));
    // One before the app has answered goes once it does.
    let at = point(&mut d, n, 2, 6);
    step(&mut d, |d| {
        down(d, at);
        up(d, at);
    });
    let question = asked(&mut d, n).unwrap();
    answer(&mut d, n, &question, Some(5));
    assert_eq!(caret(&d, n), (5, 4));
    // Something selected with the key held isn't a click.
    step(&mut d, |d| {
        down(d, at);
        moved(d, (at.0 + 40.0, at.1));
        up(d, (at.0 + 40.0, at.1));
    });
    assert_eq!(asked(&mut d, n), None);
    assert!(!d.code_editor(n).unwrap().selections()[0].is_empty());
    hold(&mut d, false);
    step(&mut d, |d| {
        down(d, at);
        up(d, at);
    });
    assert_eq!(asked(&mut d, n), None);
}

#[test]
fn a_message_is_by_the_cursor_until_something_else_is_done() {
    let (mut d, n) = start();
    let fail = |d: &mut Document, line: usize| {
        let places = [Selection::at(Place::new(line, 5))];
        d.code_editor_mut(n).unwrap().set_selections(places);
        step(d, |d| key(d, "", "F12"));
        let question = asked(d, n).unwrap();
        answer(d, n, &question, None);
        // It has faded in.
        let now = d.media.time;
        step(d, |d| d.set_time(now + 1.0));
        d.drawn_rect(d.open_message(n).unwrap()).unwrap()
    };
    let r = fail(&mut d, 5);
    assert_eq!(says(&d, n).as_deref(), Some("No definition found for 'line6'"));
    let line = d.code_caret_rect(n).unwrap();
    assert_eq!(r.y + r.h, 5.0 * 19.0 - 8.0);
    assert!((r.x + 6.0 - line.x).abs() <= 1.0, "{r:?} {line:?}");
    step(&mut d, |d| key(d, "", "Escape"));
    assert_eq!(says(&d, n), None);
    // There's no room over the first line.
    assert_eq!(fail(&mut d, 0).y, 19.0 + 8.0);
    step(&mut d, |d| key(d, "", "ArrowRight"));
    assert_eq!(says(&d, n), None);
    // The mouse goes away from it, or comes nearer first.
    fail(&mut d, 2);
    let (x, _) = point(&mut d, n, 2, 5);
    fail(&mut d, 2);
    for (line, stays) in [(4.5, true), (2.5, true), (7.5, true), (8.5, false)] {
        step(&mut d, |d| moved(d, (x, line * 19.0)));
        assert_eq!(says(&d, n).is_some(), stays, "{line}");
    }
    fail(&mut d, 3);
    step(&mut d, |d| d.focus(User::FIRST, None, FocusFrom::Script));
    assert_eq!(says(&d, n), None);
}

#[test]
fn someone_who_types_where_they_may_not_is_told() {
    let (mut d, n) = page("readonly", "one\n");
    for k in ["x", "Backspace", "Enter"] {
        step(&mut d, |d| key(d, "", k));
        assert_eq!(says(&d, n).as_deref(), Some("Cannot edit in read-only editor"), "{k}");
        step(&mut d, |d| key(d, "", "Escape"));
        assert_eq!(says(&d, n), None);
    }
    step(&mut d, |d| key(d, "c", "z"));
    assert_eq!(says(&d, n), None);
}
