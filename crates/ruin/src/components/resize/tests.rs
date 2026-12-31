
use super::*;

#[test]
fn each_handle_moves_its_own_sides() {
    let at = Rect::new(100.0, 100.0, 200.0, 150.0);
    let r = |e| resize_rect(at, e, (10.0, 20.0), (50.0, 40.0), None);
    assert_eq!(r(Edge::Right), Rect::new(100.0, 100.0, 210.0, 150.0));
    assert_eq!(r(Edge::Left), Rect::new(110.0, 100.0, 190.0, 150.0));
    assert_eq!(r(Edge::Top), Rect::new(100.0, 120.0, 200.0, 130.0));
    assert_eq!(r(Edge::Bottom), Rect::new(100.0, 100.0, 200.0, 170.0));
    assert_eq!(r(Edge::TopLeft), Rect::new(110.0, 120.0, 190.0, 130.0));
    assert_eq!(r(Edge::TopRight), Rect::new(100.0, 120.0, 210.0, 130.0));
    assert_eq!(r(Edge::BottomLeft), Rect::new(110.0, 100.0, 190.0, 170.0));
    assert_eq!(r(Edge::BottomRight), Rect::new(100.0, 100.0, 210.0, 170.0));
}

#[test]
fn sizes_stop_at_the_least_and_at_the_area() {
    let at = Rect::new(100.0, 100.0, 200.0, 150.0);
    let area = Some(Rect::new(0.0, 0.0, 400.0, 300.0));
    // Dragged past the other side: the least size, the other side staying put.
    let r = resize_rect(at, Edge::Left, (500.0, 0.0), (50.0, 40.0), area);
    assert_eq!(r, Rect::new(250.0, 100.0, 50.0, 150.0));
    let r = resize_rect(at, Edge::Top, (0.0, 500.0), (50.0, 40.0), area);
    assert_eq!(r, Rect::new(100.0, 210.0, 200.0, 40.0));
    // Out past the area's edges: stopped there.
    let r = resize_rect(at, Edge::TopLeft, (-500.0, -500.0), (50.0, 40.0), area);
    assert_eq!(r, Rect::new(0.0, 0.0, 300.0, 250.0));
    let r = resize_rect(at, Edge::BottomRight, (500.0, 500.0), (50.0, 40.0), area);
    assert_eq!(r, Rect::new(100.0, 100.0, 300.0, 200.0));
    // A box already past the area isn't pulled in by a drag that doesn't reach it.
    let out = Rect::new(-40.0, 10.0, 200.0, 100.0);
    assert_eq!(resize_rect(out, Edge::Left, (10.0, 0.0), (50.0, 40.0), area).x, -30.0);
}

#[test]
fn handles_say_their_class_and_cursor() {
    let classes: Vec<_> = Edge::ALL.iter().map(|e| e.class()).collect();
    assert_eq!(classes, ["n", "s", "w", "e", "nw", "ne", "sw", "se"]);
    assert_eq!(Edge::TopRight.cursor(), "nesw-resize");
    assert_eq!(Edge::Left.cursor(), "ew-resize");
}
