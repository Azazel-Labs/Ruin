//! Going back the way the focus came, as a console's menus do.

use super::*;
use crate::document::{FocusFrom, Key, User};

const U: User = User::FIRST;
/// Three keys over a space bar as wide as all three, and a fourth key beside the bar.
const KEYS: &str = r#"<style>
body {margin:0} button {position:absolute; height:20px; width:50px; top:0}
#a {left:0} #b {left:50px} #c {left:100px} #d {left:150px; top:30px}
#space {left:0; top:30px; width:150px}
.gone {display:none}
</style><button id='a'>A</button><button id='b'>B</button><button id='c'>C</button><button id='d'>D</button>
<button id='space'>Space</button>"#;

fn id(doc: &Document, name: &str) -> NodeId {
    doc.element_by_id(name).unwrap()
}

fn go(doc: &mut Document, key: Key) -> Option<NodeId> {
    let mut to = None;
    step(doc, |d| to = d.focus_toward(U, key));
    to
}

fn start(at: &str) -> Document {
    let mut doc = Document::from_html("keys.html", KEYS);
    step(&mut doc, |_| {});
    let n = id(&doc, at);
    step(&mut doc, |d| {
        d.focus(U, Some(n), FocusFrom::Keyboard);
    });
    doc
}

#[test]
fn the_opposite_direction_goes_back_where_the_focus_came_from() {
    // Down from A onto the space bar, and up: A, not B over the bar's middle.
    let mut doc = start("a");
    assert_eq!(go(&mut doc, Key::Down), Some(id(&doc, "space")));
    assert_eq!(go(&mut doc, Key::Up), Some(id(&doc, "a")));
    // With nothing to go back to, up from the bar is the nearest key, over its middle.
    let space = id(&doc, "space");
    step(&mut doc, |d| {
        d.focus(U, Some(space), FocusFrom::Keyboard);
    });
    assert_eq!(go(&mut doc, Key::Up), Some(id(&doc, "b")));
    // A walk retraces itself, step by step.
    let mut doc = start("a");
    assert_eq!(go(&mut doc, Key::Down), Some(id(&doc, "space")));
    assert_eq!(go(&mut doc, Key::Right), Some(id(&doc, "d")));
    assert_eq!(go(&mut doc, Key::Left), Some(id(&doc, "space")));
    assert_eq!(go(&mut doc, Key::Up), Some(id(&doc, "a")));
}

#[test]
fn the_way_back_is_forgotten_when_the_focus_moves_otherwise_or_it_is_gone() {
    // Moved away and back by other means: the bar goes up to its middle.
    let mut doc = start("a");
    assert_eq!(go(&mut doc, Key::Down), Some(id(&doc, "space")));
    let (c, space) = (id(&doc, "c"), id(&doc, "space"));
    step(&mut doc, |d| {
        d.focus(U, Some(c), FocusFrom::Pointer);
    });
    step(&mut doc, |d| {
        d.focus(U, Some(space), FocusFrom::Keyboard);
    });
    assert_eq!(go(&mut doc, Key::Up), Some(id(&doc, "b")));
    // Where it came from hidden since: the nearest instead.
    let mut doc = start("a");
    assert_eq!(go(&mut doc, Key::Down), Some(id(&doc, "space")));
    let a = id(&doc, "a");
    step(&mut doc, |d| {
        d.set_class(a, "gone", true);
    });
    assert_eq!(go(&mut doc, Key::Up), Some(id(&doc, "b")));
    // Not the opposite way: the nearest that way.
    let mut doc = start("a");
    assert_eq!(go(&mut doc, Key::Down), Some(id(&doc, "space")));
    assert_eq!(go(&mut doc, Key::Down), None);
    assert_eq!(go(&mut doc, Key::Up), Some(id(&doc, "a")));
}
