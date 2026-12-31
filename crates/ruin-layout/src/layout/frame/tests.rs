
use super::*;

#[test]
fn frames_are_their_writing_modes_sides() {
    for m in [
        WritingMode::HorizontalTb,
        WritingMode::VerticalRl,
        WritingMode::VerticalLr,
        WritingMode::SidewaysRl,
        WritingMode::SidewaysLr,
    ] {
        assert_eq!(Frame::of(m).sides(), m.sides(false), "{m:?}");
    }
}

#[test]
fn sides_go_in_and_back_out() {
    let r = Rect {
        top: 1.0,
        right: 2.0,
        bottom: 3.0,
        left: 4.0,
    };
    for f in [Frame::Page, Frame::Lr, Frame::Rl, Frame::Up] {
        assert_eq!(f.sides_out(f.sides_in(r)), r, "{f:?}");
    }
    // Vertical-rl: block-start (its top) is the page's right, inline-start (its left) the page's top.
    let rl = Frame::Rl.sides_in(r);
    assert_eq!((rl.top, rl.left, rl.bottom, rl.right), (2.0, 1.0, 4.0, 3.0));
}

#[test]
fn places_turn_onto_the_page() {
    let (at, size) = (
        Point { x: 10.0, y: 20.0 },
        Size {
            width: 30.0,
            height: 40.0,
        },
    );
    let outer = Size {
        width: 200.0,
        height: 100.0,
    };
    let turned = Size {
        width: 40.0,
        height: 30.0,
    };
    assert_eq!(Frame::Lr.place(at, size, outer), (Point { x: 20.0, y: 10.0 }, turned));
    // Blocks from the right: 100 across on the page, the box's block-start 20 in from it.
    assert_eq!(Frame::Rl.place(at, size, outer), (Point { x: 40.0, y: 10.0 }, turned));
    // Lines from the bottom: 200 down on the page.
    assert_eq!(Frame::Up.place(at, size, outer), (Point { x: 20.0, y: 160.0 }, turned));
}
