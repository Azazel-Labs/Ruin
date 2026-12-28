use super::*;
use crate::document::{Input, Pointer, User};

const U: User = User::FIRST;
const PAGE: &str =
    "<style>body {margin:0} button {display:block; width:50px; height:20px} button:hover {width:90px}</style>
<button id='a'>A</button><button id='b'>B</button>";

fn width(d: &Document, id: &str) -> f32 {
    d.element_rect(d.element_by_id(id).unwrap()).unwrap().w
}

fn reloaded(old: &Document, page: &str) -> Document {
    let mut new = Document::from_html("page.html", page);
    new.keep_state_from(old);
    new
}

#[test]
fn whats_under_a_mouse_that_hasnt_moved_is_hovered_in_a_reloaded_page() {
    let mut old = Document::from_html("page.html", PAGE);
    old.update(viewport());
    old.input(U, Input::PointerMove(Pointer::mouse(10.0, 30.0)));
    old.update(viewport());
    assert_eq!((width(&old, "a"), width(&old, "b")), (50.0, 90.0));

    // In the first frame it's drawn in, and what's there now, not what was.
    let mut new = reloaded(&old, PAGE);
    new.update(viewport());
    assert_eq!((width(&new, "a"), width(&new, "b")), (50.0, 90.0));
    let live = new.current().unwrap().display_list.clone();
    assert_eq!(live, new.frame(viewport()).display_list);
    let mut other = reloaded(&new, &PAGE.replace("height:20px", "height:40px"));
    other.update(viewport());
    assert_eq!((width(&other, "a"), width(&other, "b")), (90.0, 50.0));

    // It leaves as it would have.
    other.input(U, Input::PointerLeave(Pointer::mouse(10.0, 30.0)));
    other.update(viewport());
    assert_eq!(other.hovered(U), None);
    assert_eq!(width(&reloaded_and_shown(&other), "a"), 50.0);

    // Where the host says that it is before the first frame wins.
    let mut moved = reloaded(&old, PAGE);
    moved.input(U, Input::PointerMove(Pointer::mouse(10.0, 200.0)));
    moved.update(viewport());
    assert_eq!((width(&moved, "a"), width(&moved, "b")), (50.0, 50.0));
    let mut gone = reloaded(&old, PAGE);
    gone.input(U, Input::PointerLeave(Pointer::mouse(10.0, 30.0)));
    gone.update(viewport());
    assert_eq!((width(&gone, "a"), width(&gone, "b")), (50.0, 50.0));
}

fn reloaded_and_shown(old: &Document) -> Document {
    let mut new = reloaded(old, PAGE);
    new.update(viewport());
    new
}
