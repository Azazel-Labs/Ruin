
use super::*;

#[test]
fn targets_past_the_end_share_the_last_stretch() {
    // Four slides, two showing at once: the last can't come to the start.
    let mut at = [0.0, 100.0, 200.0, 300.0];
    spread(&mut at, 200.0, 200.0);
    assert_eq!(at[..2], [0.0, 100.0]);
    assert!(at[2] < 200.0 && at[3] == 200.0, "{at:?}");
    assert_eq!(selected(&at, 0.0, 200.0), Some(0.0));
    assert_eq!(selected(&at, 100.0, 200.0), Some(100.0));
    assert_eq!(selected(&at, 200.0, 200.0), Some(200.0));
    assert_eq!(selected(&[50.0, 90.0], 0.0, 20.0), Some(50.0));
}
