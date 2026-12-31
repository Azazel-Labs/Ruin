
use super::*;
use crate::document::{Document, NodeId};
use crate::layout::Rect;

#[test]
fn a_control_is_where_the_window_shows_it() {
    let node: NodeId = Document::from_html("a.html", "<p id=a>a").element_by_id("a").unwrap();
    let area = TapArea {
        node,
        rect: Rect::new(20.0, 640.0, 100.0, 44.0),
        radii: [[12.0, 12.0], [12.0, 12.0], [12.0, 4.0], [12.0, 12.0]],
    };
    let expected = Control {
        x: 20.0,
        y: 40.0,
        w: 100.0,
        h: 44.0,
        radius: 4.0,
    };
    assert_eq!(control(&area, 600.0), expected);
}
