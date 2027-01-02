//! The box that says what the text under the mouse is.

use super::problems::{boxes, has_class, one, problem, set};
use super::*;
use crate::code::{Answers, Ask, Hover, HoverPart, Question, Severity};
use crate::document::Key;

const TEXT: &str = "let count = total;\nlet other = 1;\nlast\n";

/// An editor with an app that says what things are, and two problems on `total`.
fn start(attributes: &str) -> (Document, NodeId) {
    let (mut d, n) = page(attributes, TEXT);
    // The caret's blinking would have frames of its own.
    d.focus(User::FIRST, None, FocusFrom::Script);
    d.code_editor_mut(n).unwrap().set_answers(Answers {
        hovers: true,
        ..Default::default()
    });
    set(
        &mut d,
        n,
        vec![
            problem(0, 12..17, Severity::Warning, "it could be less"),
            problem(0, 12..17, Severity::Error, "there is no such thing"),
        ],
    );
    (d, n)
}

/// What the box says, when it's shown: its parts and what's under them.
fn says(d: &Document, n: NodeId) -> Option<Vec<String>> {
    let root = d.open_hover_box(n)?;
    assert!(has_class(d, root, "on"));
    let parts = d
        .tree
        .descendants(root)
        .filter(|&c| matches!(d.tag_name(c), Some("ruin-code-hover-part" | "ruin-code-hover-action")));
    Some(parts.map(|c| d.text_content(c).trim().to_owned()).collect())
}

fn at(d: &mut Document, time: f64) {
    step(d, |d| d.set_time(time));
}

/// The mouse goes to a letter of a line.
fn to(d: &mut Document, n: NodeId, line: usize, letter: usize) {
    let (x, y) = point(d, n, line, letter);
    step(d, |d| moved(d, (x + 2.0, y)));
}

fn asked(d: &mut Document, n: NodeId) -> Option<Question> {
    d.take_code_question().map(|(node, question)| {
        assert_eq!((node, &question.ask), (n, &Ask::Hover));
        question
    })
}

fn answer(d: &mut Document, n: NodeId, question: Question, text: &str) {
    let parts = [HoverPart::Text(text.to_owned())]
        .into_iter()
        .filter(|_| !text.is_empty());
    let hover = Hover::new(parts);
    step(d, |d| {
        assert!(d.code_editor_mut(n).unwrap().answer_hover(question.id, hover).changed())
    });
}

fn rect(d: &Document, n: NodeId) -> Rect {
    d.drawn_rect(d.open_hover_box(n).unwrap()).unwrap()
}

#[test]
fn it_shows_once_the_mouse_rests_on_something() {
    let (mut d, n) = start("theme=Night");
    to(&mut d, n, 0, 13);
    assert_eq!((says(&d, n), asked(&mut d, n)), (None, None));
    assert_eq!(d.next_frame_at(), Some(0.15));
    at(&mut d, 0.15);
    let question = asked(&mut d, n).unwrap();
    assert_eq!((question.place, asked(&mut d, n)), (Place::new(0, 13), None));
    assert_eq!((says(&d, n), d.next_frame_at()), (None, Some(0.3)));
    at(&mut d, 0.3);
    let problems = ["there is no such thing", "it could be less"].map(str::to_owned);
    let with = |more: &[&str]| {
        let mut all = problems.to_vec();
        all.extend(more.iter().map(|s| (*s).to_owned()));
        all.push("View Problem".to_owned());
        Some(all)
    };
    assert_eq!(says(&d, n), with(&[]));
    at(&mut d, 0.9);
    assert_eq!(says(&d, n), with(&["Loading..."]));
    answer(&mut d, n, question, "let total: number");
    assert_eq!(says(&d, n), with(&["let total: number"]));
    assert_eq!(d.next_frame_at(), None);
    // It's under its line, as there's no room over it, and the word is marked.
    let (x, _) = point(&mut d, n, 0, 13);
    let r = rect(&d, n);
    assert!((r.x - x).abs() < 2.0 && r.y == 19.0, "{r:?} {x}");
    let mark = boxes(&d, n, "ruin-code-hovered");
    assert_eq!((mark.len(), mark[0].y, mark[0].h), (1, 0.0, 19.0));
    // On another letter of the word it goes on, and asks about that.
    to(&mut d, n, 0, 15);
    at(&mut d, 1.3);
    assert!(says(&d, n).is_some());
    // Where there's nothing to say it goes away.
    to(&mut d, n, 2, 9);
    at(&mut d, 1.7);
    assert_eq!(says(&d, n), None);
    assert_eq!(boxes(&d, n, "ruin-code-hovered"), []);
}

#[test]
fn what_has_nothing_to_say_shows_nothing() {
    let (mut d, n) = start("");
    to(&mut d, n, 1, 5);
    at(&mut d, 0.2);
    let question = asked(&mut d, n).unwrap();
    answer(&mut d, n, question, "");
    at(&mut d, 1.0);
    assert_eq!((says(&d, n), asked(&mut d, n), d.next_frame_at()), (None, None, None));
    // The same letter isn't asked about again.
    let (x, y) = point(&mut d, n, 1, 5);
    step(&mut d, |d| moved(d, (x + 3.0, y + 2.0)));
    at(&mut d, 2.0);
    assert_eq!(asked(&mut d, n), None);
    // Neither are the numbers, what's after a line and what's under them all.
    let mut time = 2.0;
    for place in [(3.0, 9.0), (x + 300.0, 9.0), (x, 170.0)] {
        step(&mut d, |d| moved(d, place));
        time += 1.0;
        at(&mut d, time);
        assert_eq!((says(&d, n), asked(&mut d, n)), (None, None), "{place:?}");
    }
}

#[test]
fn someone_can_go_into_it_with_the_mouse() {
    let (mut d, n) = start("");
    to(&mut d, n, 0, 13);
    at(&mut d, 0.3);
    let r = rect(&d, n);
    // Over the next line, on the way there.
    let (x, _) = point(&mut d, n, 0, 13);
    step(&mut d, |d| moved(d, (x + 20.0, r.y + 30.0)));
    at(&mut d, 5.0);
    assert!(says(&d, n).is_some());
    step(&mut d, |d| {
        down(d, (x + 20.0, r.y + 30.0));
        up(d, (x + 20.0, r.y + 30.0));
    });
    assert!(says(&d, n).is_some(), "a press in it keeps it");
    // Out of it, and off the editor.
    step(&mut d, |d| moved(d, (x, 195.0)));
    assert_eq!(says(&d, n), None);
}

#[test]
fn it_goes_when_something_else_is_done() {
    let (mut d, n) = start("");
    step(&mut d, |d| {
        d.focus(User::FIRST, Some(n), FocusFrom::Script);
    });
    let mut time = 0.0;
    let doing: [fn(&mut Document, NodeId); 5] = [
        |d, _| {
            key(d, "", "ArrowRight");
        },
        |d, _| {
            down(d, (100.0, 180.0));
            up(d, (100.0, 180.0));
        },
        |d, n| {
            d.code_editor_mut(n).unwrap().type_text("x");
        },
        |d, n| {
            d.set_attr(n, "language", Some(""));
        },
        |d, _| {
            d.input(User::FIRST, Input::PointerLeave(Pointer::mouse(0.0, 0.0)));
        },
    ];
    for (i, act) in doing.into_iter().enumerate() {
        to(&mut d, n, 2, 2);
        to(&mut d, n, 0, 14);
        time += 1.0;
        at(&mut d, time);
        assert!(says(&d, n).is_some(), "{i}");
        step(&mut d, |d| act(d, n));
        assert_eq!(says(&d, n), None, "{i}");
    }
}

#[test]
fn keys_show_it_and_go_into_it() {
    let (mut d, n) = start("");
    let user = User::FIRST;
    step(&mut d, |d| {
        d.focus(user, Some(n), FocusFrom::Script);
        let place = Selection::at(Place::new(0, 12));
        d.code_editor_mut(n).unwrap().set_selections([place]);
    });
    let show = |d: &mut Document| {
        step(d, |d| key(d, "ctrl", "k"));
        step(d, |d| key(d, "ctrl", "i"));
    };
    show(&mut d);
    // There's nothing to wait for.
    assert_eq!(says(&d, n).unwrap().len(), 4);
    let question = asked(&mut d, n).unwrap();
    let long: String = (0..60).map(|i| format!("line {i}\n")).collect();
    answer(&mut d, n, question, &long);
    let root = d.open_hover_box(n).unwrap();
    assert_eq!(d.focused(user), Some(n));
    show(&mut d);
    assert_eq!(d.focused(user), Some(root));
    let body = d.tree.children(root).next().unwrap();
    let scrolled = |d: &Document| d.media.scroll_offset(body).1;
    step(&mut d, |d| key(d, "", "ArrowDown"));
    assert_eq!(scrolled(&d), 19.0);
    step(&mut d, |d| key(d, "", "End"));
    assert_eq!(scrolled(&d), d.scroll_range(body).unwrap().1);
    assert!(scrolled(&d) > 500.0);
    step(&mut d, |d| key(d, "", "Home"));
    assert_eq!(scrolled(&d), 0.0);
    // The text isn't typed in meanwhile, and has the focus again after it.
    step(&mut d, |d| key(d, "", "x"));
    step(&mut d, |d| key(d, "", "Escape"));
    assert_eq!((says(&d, n), d.focused(user)), (None, Some(n)));
    assert_eq!(d.code_editor(n).unwrap().text().to_string(), TEXT);
    // A host that says what keys do gets there too.
    show(&mut d);
    show(&mut d);
    step(&mut d, |d| {
        d.key_down(user, Key::Down, Modifiers::default());
    });
    step(&mut d, |d| {
        d.key_down(user, Key::Escape, Modifiers::default());
    });
    assert_eq!((says(&d, n), d.focused(user)), (None, Some(n)));
}

#[test]
fn its_button_shows_the_problem_in_the_text() {
    let (mut d, n) = start("");
    to(&mut d, n, 0, 13);
    at(&mut d, 0.3);
    let root = d.open_hover_box(n).unwrap();
    let button = one(&d, root, "ruin-code-hover-action");
    let r = d.drawn_rect(button).unwrap();
    let place = (r.x + 5.0, r.y + 5.0);
    step(&mut d, |d| moved(d, place));
    step(&mut d, |d| {
        down(d, place);
        up(d, place);
    });
    assert_eq!((says(&d, n), d.focused(User::FIRST)), (None, Some(n)));
    let told = d.code_editor(n).unwrap().told().unwrap();
    assert_eq!(
        (told.problem.message.as_str(), told.nth, told.count),
        ("there is no such thing", 1, 2)
    );
}

#[test]
fn code_has_its_colors() {
    let (mut d, n) = page("theme=Night", "abc");
    d.code_editor_mut(n).unwrap().set_answers(Answers {
        hovers: true,
        ..Default::default()
    });
    to(&mut d, n, 0, 1);
    at(&mut d, 0.3);
    let question = asked(&mut d, n).unwrap();
    let code = |language: &str| HoverPart::Code {
        language: language.to_owned(),
        text: "let a;\nint b;\n".to_owned(),
    };
    let hover = Hover {
        range: Some(Place::new(0, 0)..Place::new(7, 9)),
        parts: vec![code("c"), code("nothing known")],
    };
    step(&mut d, |d| {
        d.code_editor_mut(n).unwrap().answer_hover(question.id, hover);
    });
    assert_eq!(says(&d, n).unwrap(), ["let a;\nint b;", "let a;\nint b;"]);
    let root = d.open_hover_box(n).unwrap();
    let pieces = d
        .tree
        .descendants(root)
        .filter(|&c| d.tag_name(c) == Some("ruin-code-piece"));
    let classes: Vec<bool> = pieces.map(|c| d.attr(c, "class").is_some()).collect();
    assert!(classes.iter().filter(|&&has| has).count() >= 1, "{classes:?}");
    assert_eq!(classes.last(), Some(&false));
}

#[test]
fn markdown_is_laid_out_and_its_links_are_pressed_as_any_other() {
    let (mut d, n) = page("theme=Night", "abc");
    d.code_editor_mut(n).unwrap().set_answers(Answers {
        hovers: true,
        ..Default::default()
    });
    to(&mut d, n, 0, 1);
    at(&mut d, 0.3);
    let question = asked(&mut d, n).unwrap();
    let text = "```c\nlet a;\n```\n\n---\n\nAn *answer*, see [there](https://a.b/c).\n\n1. one\n2. two\n   ```c\n   let b;\n   ```";
    let hover = Hover::new([HoverPart::Markdown(text.to_owned())]);
    let said = d.diagnostics().len();
    step(&mut d, |d| {
        d.code_editor_mut(n).unwrap().answer_hover(question.id, hover);
    });
    assert_eq!(d.diagnostics().len(), said, "{:?}", d.diagnostics());
    let root = d.open_hover_box(n).unwrap();
    let all = |d: &Document, tag: &str| -> Vec<NodeId> {
        d.tree
            .descendants(root)
            .filter(|&c| d.tag_name(c) == Some(tag))
            .collect()
    };
    let colored = all(&d, "ruin-code-piece");
    assert!(
        colored
            .iter()
            .any(|&c| d.attr(c, "class").is_some_and(|c| !c.is_empty()))
    );
    // Each is under the one before.
    let mut above = 0.0;
    for tag in [
        "ruin-code-md-block",
        "ruin-code-md-rule",
        "ruin-code-md-p",
        "ruin-code-md-item",
    ] {
        let at = d.drawn_rect(all(&d, tag)[0]).unwrap();
        assert!(at.y >= above && at.h > 0.0, "{tag} is at {at:?}, under {above}");
        above = at.y + at.h;
    }
    let items = all(&d, "ruin-code-md-item");
    let tall = |i: usize| d.drawn_rect(items[i]).unwrap().h;
    assert!(tall(1) > 1.8 * tall(0));

    let link = all(&d, "a")[0];
    let out = d.activate(User::FIRST, link);
    assert!(matches!(out, KeyOutcome::Activated(node) if node == link), "{out:?}");
    assert_eq!(d.attr(link, "href"), Some("https://a.b/c"));
}
