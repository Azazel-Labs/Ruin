
use super::*;

fn at(offsets: &[f32]) -> Vec<Position> {
    offsets
        .iter()
        .map(|&offset| Position { offset, always: false })
        .collect()
}

#[test]
fn a_notch_goes_on_to_the_next_position_and_a_drag_to_the_nearest() {
    let p = at(&[0.0, 100.0, 200.0, 300.0]);
    assert_eq!(pick(&p, 0.0, 40.0, Intent::Onward, false, 0.0), Some(100.0));
    assert_eq!(pick(&p, 100.0, 60.0, Intent::Onward, false, 0.0), Some(0.0));
    assert_eq!(pick(&p, 0.0, 40.0, Intent::Nearest, false, 0.0), Some(0.0));
    assert_eq!(pick(&p, 0.0, 260.0, Intent::Onward, false, 0.0), Some(300.0));
    // Past the last, it stays at the last.
    assert_eq!(pick(&p, 300.0, 340.0, Intent::Onward, false, 0.0), Some(300.0));
}

#[test]
fn a_position_that_stops_scrolls_isnt_passed_over() {
    let mut p = at(&[0.0, 100.0, 200.0, 300.0]);
    p[1].always = true;
    assert_eq!(pick(&p, 0.0, 290.0, Intent::Onward, false, 0.0), Some(100.0));
    assert_eq!(pick(&p, 0.0, 290.0, Intent::Nearest, false, 0.0), Some(100.0));
    assert_eq!(pick(&p, 100.0, 290.0, Intent::Onward, false, 0.0), Some(300.0));
}

#[test]
fn proximity_snaps_only_near_a_position() {
    let p = at(&[0.0, 100.0]);
    assert_eq!(pick(&p, 0.0, 90.0, Intent::Nearest, true, 30.0), Some(100.0));
    assert_eq!(pick(&p, 0.0, 50.0, Intent::Nearest, true, 30.0), None);
    assert_eq!(pick(&[], 0.0, 50.0, Intent::Nearest, false, 30.0), None);
}

#[test]
fn areas_align_with_the_snapport() {
    // A 50-wide area at 200 in a port from 10 to 110.
    assert_eq!(align(0, [200.0, 250.0], [10.0, 110.0], 1000.0), 190.0);
    assert_eq!(align(1, [200.0, 250.0], [10.0, 110.0], 1000.0), 140.0);
    assert_eq!(align(2, [200.0, 250.0], [10.0, 110.0], 1000.0), 165.0);
    assert_eq!(align(0, [200.0, 250.0], [10.0, 110.0], 100.0), 100.0);
}
