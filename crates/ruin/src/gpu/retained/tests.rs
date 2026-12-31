
use super::*;

#[test]
fn frames_that_change_most_of_the_page_are_drawn_straight_after_a_few() {
    assert!(!straight(0, true) && !straight(1, true) && !straight(BUSY, true));
    assert!(straight(BUSY + 1, true));
    // At another size, from the first; a small change has the frame kept from there.
    assert!(straight(1, false));
    assert!(!straight(0, false));
}
