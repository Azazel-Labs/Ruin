
use super::{PopupSide, placement};
use crate::document::Rect;

fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect { x, y, w, h }
}

const VIEW: (f32, f32) = (800.0, 600.0);

#[test]
fn a_popup_opens_on_its_side_when_it_fits() {
    let at = placement(
        VIEW,
        (100.0, 50.0),
        rect(10.0, 10.0, 40.0, 20.0),
        PopupSide::Below,
        4.0,
        &[],
    );
    assert_eq!(at, (10.0, 34.0));
}

#[test]
fn a_popup_flips_to_the_other_side_at_an_edge() {
    // A tooltip under a button at the bottom goes over it.
    let at = placement(
        VIEW,
        (100.0, 50.0),
        rect(10.0, 570.0, 40.0, 20.0),
        PopupSide::Below,
        4.0,
        &[],
    );
    assert_eq!(at, (10.0, 516.0));
    // A submenu at the right edge opens to the left of its item.
    let at = placement(
        VIEW,
        (150.0, 80.0),
        rect(600.0, 100.0, 180.0, 24.0),
        PopupSide::Right,
        0.0,
        &[],
    );
    assert_eq!(at, (450.0, 100.0));
}

#[test]
fn along_its_anchor_a_popup_lines_up_with_the_end_at_an_edge() {
    // A menu bar's last menu lines its right edge up with its header's.
    let at = placement(
        VIEW,
        (200.0, 100.0),
        rect(700.0, 0.0, 60.0, 24.0),
        PopupSide::Below,
        0.0,
        &[],
    );
    assert_eq!(at, (560.0, 24.0));
    // A context menu near the right edge opens leftward from the pointer.
    let at = placement(
        VIEW,
        (200.0, 100.0),
        rect(750.0, 300.0, 0.0, 0.0),
        PopupSide::Below,
        0.0,
        &[],
    );
    assert_eq!(at, (550.0, 300.0));
    // A submenu near the bottom lines its bottom up with its item's.
    let at = placement(
        VIEW,
        (150.0, 200.0),
        rect(100.0, 500.0, 180.0, 24.0),
        PopupSide::Right,
        0.0,
        &[],
    );
    assert_eq!(at, (280.0, 324.0));
}

#[test]
fn a_popup_with_no_room_either_side_takes_the_roomier_and_stays_in_view() {
    let at = placement(
        VIEW,
        (100.0, 400.0),
        rect(10.0, 250.0, 40.0, 20.0),
        PopupSide::Below,
        0.0,
        &[],
    );
    // Below has 330px, above 250px: below, moved up into view.
    assert_eq!(at, (10.0, 200.0));
    // Bigger than the view: its top-left stays in view.
    let at = placement(
        VIEW,
        (900.0, 700.0),
        rect(10.0, 10.0, 0.0, 0.0),
        PopupSide::Below,
        0.0,
        &[],
    );
    assert_eq!(at, (0.0, 0.0));
}

#[test]
fn a_popup_opens_away_from_other_open_popups() {
    // Room below and above; an open popup below: it opens above.
    let open = [rect(0.0, 330.0, 300.0, 200.0)];
    let anchor = rect(10.0, 300.0, 40.0, 20.0);
    let at = placement(VIEW, (100.0, 50.0), anchor, PopupSide::Below, 4.0, &open);
    assert_eq!(at, (10.0, 246.0));
    // Nothing in the way: below, as asked.
    let at = placement(VIEW, (100.0, 50.0), anchor, PopupSide::Below, 4.0, &[]);
    assert_eq!(at, (10.0, 324.0));
}
