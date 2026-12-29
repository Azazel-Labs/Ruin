use super::*;
use crate::document::focus::{FocusFrom, Key};
use crate::document::{Button, EventKind, Input, Pointer, Viewport};

const U: User = User::FIRST;
const VP: Viewport = Viewport {
    width: 300.0,
    height: 200.0,
    auto_height: false,
};

const PAGE: &str = r#"<style>
    body { margin: 0; interest-delay: 200ms 100ms }
    button, a { position: absolute; top: 0; width: 40px; height: 20px; padding: 0; border: 0 }
    [popover] { inset: auto; margin: 0; width: 60px; height: 30px; padding: 0; position-area: bottom span-right }
    :interest-source { color: #ff0000 } :interest-target { color: #0000ff }
    </style><body>
    <button id="a" style="left: 0" interestfor="tip">A</button>
    <a id="b" href="b" style="left: 100px; interest-delay-start: 1s" interestfor="card">B</a>
    <button id="off" style="left: 200px" interestfor="tip" disabled>C</button>
    <div id="tip" popover="hint">Saves</div><div id="card" popover="hint">Card</div></body>"#;

fn open() -> Document {
    let mut doc = Document::from_html("t.html", PAGE);
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    doc.set_event_log(true);
    doc.update(VP);
    doc
}

fn id(doc: &Document, name: &str) -> NodeId {
    doc.element_by_id(name).unwrap()
}

/// Points at (`x`, `y`) at time `t`, and says what's shown then.
fn point(doc: &mut Document, t: f64, x: f32, y: f32) -> [bool; 2] {
    doc.set_time(t);
    doc.input(U, Input::PointerMove(Pointer::mouse(x, y)));
    at(doc, t)
}

/// What's shown at time `t`, on a frame that's as a fresh one is.
fn at(doc: &mut Document, t: f64) -> [bool; 2] {
    doc.set_time(t);
    doc.update(VP);
    let fresh = doc.frame(VP);
    let live = doc.current().unwrap().clone();
    assert_eq!(doc.render(&live, 1.0).pixels, doc.render(&fresh, 1.0).pixels);
    ["tip", "card"].map(|n| doc.is_popover_open(id(doc, n)))
}

#[test]
fn pointing_at_a_button_shows_its_hint_after_a_while() {
    let mut doc = open();
    assert!(!doc.is_animating());
    assert_eq!(point(&mut doc, 1.0, 10.0, 10.0), [false, false]);
    assert!(doc.is_animating(), "it waits");
    assert_eq!(at(&mut doc, 1.1), [false, false]);
    assert_eq!(at(&mut doc, 1.25), [true, false]);
    assert!(!doc.is_animating(), "there's nothing to wait for");
    let [a, tip] = ["a", "tip"].map(|n| id(&doc, n));
    assert!(doc.tree.node(a).state.contains(ElementState::INTEREST_SOURCE));
    assert!(doc.tree.node(tip).state.contains(ElementState::INTEREST_TARGET));
    let r = doc.drawn_rect(tip).unwrap();
    assert_eq!((r.x, r.y), (0.0, 20.0), "beside it");
    // Into the hint, it stays; out of both, it goes in a while; back in time, it stays.
    assert_eq!(point(&mut doc, 2.0, 50.0, 30.0), [true, false]);
    assert_eq!(point(&mut doc, 3.0, 50.0, 100.0), [true, false]);
    assert_eq!(point(&mut doc, 3.05, 10.0, 10.0), [true, false]);
    assert_eq!(at(&mut doc, 4.0), [true, false]);
    assert_eq!(point(&mut doc, 5.0, 50.0, 100.0), [true, false]);
    assert_eq!(at(&mut doc, 5.15), [false, false]);
    assert!(!doc.tree.node(a).state.contains(ElementState::INTEREST_SOURCE));
    assert!(!doc.is_animating());
    // Passed over, nothing shows.
    point(&mut doc, 6.0, 10.0, 10.0);
    point(&mut doc, 6.1, 50.0, 100.0);
    assert_eq!(at(&mut doc, 7.0), [false, false]);
}

#[test]
fn each_has_its_own_delay_and_the_next_takes_its_place() {
    let mut doc = open();
    point(&mut doc, 0.0, 10.0, 10.0);
    assert_eq!(at(&mut doc, 0.3), [true, false]);
    assert_eq!(point(&mut doc, 0.4, 110.0, 10.0), [false, false], "at once");
    assert_eq!(at(&mut doc, 1.3), [false, false]);
    assert_eq!(at(&mut doc, 1.5), [false, true]);
    // A disabled one shows nothing.
    point(&mut doc, 2.0, 210.0, 10.0);
    assert_eq!(at(&mut doc, 4.0), [false, false]);
}

#[test]
fn escape_and_a_press_close_it_until_the_pointer_comes_back() {
    let mut doc = open();
    point(&mut doc, 0.0, 10.0, 10.0);
    at(&mut doc, 0.3);
    doc.input(
        U,
        Input::Nav {
            key: Key::Escape,
            down: true,
            shift: false,
        },
    );
    assert_eq!(at(&mut doc, 0.4), [false, false]);
    assert_eq!(point(&mut doc, 2.0, 11.0, 10.0), [false, false], "it's still there");
    assert_eq!(at(&mut doc, 3.0), [false, false]);
    point(&mut doc, 4.0, 50.0, 100.0);
    point(&mut doc, 4.1, 10.0, 10.0);
    assert_eq!(at(&mut doc, 4.4), [true, false]);
    // A press on the button that shows it isn't outside it.
    let (pointer, button) = (Pointer::mouse(10.0, 10.0), Button::Primary);
    doc.input(U, Input::PointerDown { pointer, button });
    assert_eq!(at(&mut doc, 4.5), [true, false]);
    doc.input(U, Input::PointerUp { pointer, button });
    // Gone with its button.
    let a = id(&doc, "a");
    doc.remove(a).unwrap();
    at(&mut doc, 5.0);
    assert!(
        !doc.tree
            .node(id(&doc, "tip"))
            .state
            .contains(ElementState::INTEREST_TARGET)
    );
}

#[test]
fn the_focus_from_a_keyboard_shows_it_too_and_its_text_describes_the_button() {
    let mut doc = open();
    let [a, tip] = ["a", "tip"].map(|n| id(&doc, n));
    let told = doc.access_tree(U).get(a).unwrap().description.clone();
    assert_eq!(told, "Saves");
    doc.focus(U, Some(a), FocusFrom::Keyboard);
    at(&mut doc, 0.0);
    assert_eq!(at(&mut doc, 0.3), [true, false]);
    assert_eq!(doc.focused(U), Some(a), "the focus stays");
    let told = |doc: &Document, name: &str| {
        let is = |k: &EventKind| matches!(k, EventKind::Custom { name: n, .. } if &**n == name);
        doc.events().iter().any(|e| e.node == tip && is(&e.kind))
    };
    doc.focus(U, None, FocusFrom::Script);
    at(&mut doc, 0.4);
    doc.set_time(0.6);
    doc.update(VP);
    assert!(!doc.is_popover_open(tip));
    assert!(told(&doc, "interest-end"));
    doc.focus(U, Some(a), FocusFrom::Pointer);
    at(&mut doc, 1.0);
    assert_eq!(at(&mut doc, 2.0), [false, false], "clicked, it's the pointer that says");
}
