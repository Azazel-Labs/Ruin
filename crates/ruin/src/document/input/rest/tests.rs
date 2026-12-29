use super::*;
use crate::document::{EventKind, InputTime, InputTimes, Viewport};

const VIEW: Viewport = Viewport {
    width: 400.0,
    height: 300.0,
    auto_height: false,
};
const P1: User = User::FIRST;

/// A page whose buttons are pressed by resting on them for a second.
fn page() -> Document {
    let mut doc = Document::from_html(
        "rest.html",
        "<html><head><style>body { margin: 0 } button { display: block; width: 100px; height: 30px }</style></head>
         <body><button id=a>A</button><button id=b commandfor=d command=show-modal>B</button><p>Text</p>
         <dialog id=d>Hello</dialog></body></html>",
    );
    doc.update(VIEW);
    doc.set_input_times(P1, InputTimes::default().with(InputTime::Rest, 1.0));
    tick(&mut doc, 10.0);
    doc
}

/// The buttons pressed as the clock goes on to `time`.
fn tick(doc: &mut Document, time: f64) -> Vec<String> {
    doc.set_time(time);
    doc.update(VIEW);
    clicks(doc)
}

fn at(doc: &mut Document, x: f32, y: f32) {
    doc.input(P1, Input::PointerMove(Pointer::mouse(x, y)));
}

fn clicks(doc: &Document) -> Vec<String> {
    let on = |n| doc.attr(n, "id").unwrap_or("").to_owned();
    (doc.events().iter())
        .filter(|e| matches!(e.kind, EventKind::Activated))
        .map(|e| on(e.node))
        .collect()
}

#[test]
fn a_pointer_that_rests_presses_once() {
    let mut doc = page();
    at(&mut doc, 5.0, 5.0);
    // The host may have slept since the last frame: the wait is from this one.
    tick(&mut doc, 50.0);
    assert_eq!(doc.next_frame_at(), Some(51.0));
    // Moving about on it is still resting on it.
    at(&mut doc, 9.0, 8.0);
    assert!(tick(&mut doc, 50.9).is_empty());
    assert_eq!(tick(&mut doc, 51.0), ["a"]);
    at(&mut doc, 12.0, 8.0);
    assert!(tick(&mut doc, 60.0).is_empty());
    assert!(tick(&mut doc, 70.0).is_empty());
    assert_eq!(doc.next_frame_at(), None);
    // Away and back.
    at(&mut doc, 300.0, 200.0);
    at(&mut doc, 5.0, 5.0);
    tick(&mut doc, 71.0);
    assert_eq!(tick(&mut doc, 72.0), ["a"]);
}

#[test]
fn what_it_presses_does_what_a_click_does() {
    let mut doc = page();
    at(&mut doc, 5.0, 40.0);
    tick(&mut doc, 11.0);
    tick(&mut doc, 12.0);
    let d = doc.element_by_id("d").unwrap();
    assert!(doc.attr(d, "open").is_some());
}

#[test]
fn passing_over_leaving_and_pressing_oneself_dont_count() {
    let mut doc = page();
    at(&mut doc, 5.0, 5.0);
    tick(&mut doc, 10.5);
    at(&mut doc, 5.0, 40.0);
    assert!(tick(&mut doc, 11.2).is_empty(), "the wait is for each");
    doc.input(P1, Input::PointerLeave(Pointer::mouse(5.0, 40.0)));
    assert!(tick(&mut doc, 20.0).is_empty());
    at(&mut doc, 5.0, 5.0);
    let (pointer, button) = (Pointer::mouse(5.0, 5.0), Button::Primary);
    doc.input(P1, Input::PointerDown { pointer, button });
    doc.input(P1, Input::PointerUp { pointer, button });
    assert_eq!(clicks(&doc), ["a"]);
    at(&mut doc, 6.0, 5.0);
    assert!(tick(&mut doc, 21.0).is_empty());
    assert!(tick(&mut doc, 30.0).is_empty(), "their own press is the only one");
}

#[test]
fn what_comes_under_a_still_pointer_isnt_pressed() {
    let mut doc = page();
    at(&mut doc, 5.0, 75.0);
    let a = doc.element_by_id("a").unwrap();
    doc.set_style(a, "height", Some("100px")).unwrap();
    for k in 0..5 {
        assert!(tick(&mut doc, 11.0 + f64::from(k)).is_empty());
    }
}
