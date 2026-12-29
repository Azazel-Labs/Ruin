//! A mouse that rests hovers what the page brings under it.

use super::*;
use crate::document::{Button, Input, Pointer};

const PAGE: &str = "<html><head><style>body { margin: 0; font-size: 14px } b { display: block; height: 20px }\
    b:hover { background: #ff0000 } .tall { height: 50px } .tall b:hover { height: 45px } .hides:hover { display: none }\
    #list { height: 60px; overflow-y: scroll }</style></head><body><p id='top' style='margin: 0; height: 20px'></p>\
    <b id='a'>A</b><b id='c'>C</b><div id='list'><b id='x'>X</b><b id='y'>Y</b><b>Z</b><b>W</b><b>V</b></div></body></html>";

fn page(at: (f32, f32)) -> Document {
    let mut doc = Document::from_html("rest.html", PAGE);
    doc.update(viewport());
    doc.input(User::FIRST, Input::PointerMove(Pointer::mouse(at.0, at.1)));
    doc.update(viewport());
    doc
}

fn ids<const N: usize>(doc: &Document, ids: [&str; N]) -> [NodeId; N] {
    ids.map(|id| doc.element_by_id(id).unwrap())
}

#[test]
fn a_resting_mouse_hovers_what_moves_under_it() {
    let mut doc = page((10.0, 50.0));
    let [top, a, c, list, x, y] = ids(&doc, ["top", "a", "c", "list", "x", "y"]);
    let u = User::FIRST;
    assert_eq!(doc.hovered(u), Some(c));
    step(&mut doc, |d| {
        _ = d.set_attr(top, "style", Some("margin: 0; height: 40px"))
    });
    assert_eq!(doc.hovered(u), Some(a));
    assert!(doc.tree().node(a).state.contains(ElementState::HOVER));
    step(&mut doc, |d| assert!(d.set_class(a, "tall", true).changed()));
    assert_eq!(doc.hovered(u), Some(a));
    step(&mut doc, |d| assert!(d.set_class(a, "tall", false).changed()));
    // What's taken out from under it leaves what comes in its place.
    step(&mut doc, |d| _ = d.remove(a));
    assert_eq!(doc.hovered(u), Some(c));
    // And what the app scrolls.
    step(&mut doc, |d| {
        _ = d.set_attr(top, "style", Some("margin: 0; height: 20px"))
    });
    assert_eq!(doc.hovered(u), Some(x));
    step(&mut doc, |d| assert!(d.scroll_to(list, (0.0, 20.0)).changed()));
    assert_eq!(doc.hovered(u), Some(y));
}

/// A hover that moves the page out from under the mouse is settled at the next layout, not in turns.
#[test]
fn a_hover_that_moves_the_page_comes_to_rest() {
    let mut doc = page((10.0, 10.0));
    let [top, a] = ids(&doc, ["top", "a"]);
    step(&mut doc, |d| assert!(d.set_class(a, "hides", true).changed()));
    step(&mut doc, |d| _ = d.set_attr(top, "style", Some("margin: 0; height: 0")));
    let hovered = doc.hovered(User::FIRST);
    assert_eq!(hovered, Some(a));
    for _ in 0..3 {
        assert_eq!(doc.update(viewport()), Damage::None);
        assert_eq!(doc.hovered(User::FIRST), hovered);
    }
}

/// A mouse that holds a button stays on what it pressed, and a touch, one that left, and a page that only repaints
/// hover nothing new.
#[test]
fn a_mouse_that_presses_or_left_hovers_nothing_new() {
    let u = User::FIRST;
    let mut doc = page((10.0, 50.0));
    let [top, a, c] = ids(&doc, ["top", "a", "c"]);
    let pointer = Pointer::mouse(10.0, 50.0);
    let button = Button::Primary;
    doc.input(u, Input::PointerDown { pointer, button });
    step(&mut doc, |d| {
        _ = d.set_attr(top, "style", Some("margin: 0; height: 40px"))
    });
    assert_eq!(doc.hovered(u), Some(c));
    assert!(doc.tree().node(c).state.contains(ElementState::ACTIVE));
    doc.input(u, Input::PointerUp { pointer, button });
    assert_eq!(doc.hovered(u), Some(a));
    doc.input(u, Input::PointerLeave(pointer));
    step(&mut doc, |d| {
        _ = d.set_attr(top, "style", Some("margin: 0; height: 20px"))
    });
    assert_eq!(doc.hovered(u), None);

    let mut doc = page((10.0, 50.0));
    // A page that asks where the pointer is only when it was laid out takes no notice of a new color.
    doc.set_hovered(u, None);
    let c = doc.element_by_id("c").unwrap();
    step(&mut doc, |d| _ = d.set_attr(c, "style", Some("color: #00ff00")));
    assert_eq!(doc.hovered(u), None);
}
