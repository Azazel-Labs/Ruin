
use super::*;

#[test]
fn a_pixels_count_runs_from_black_to_white_at_32() {
    assert_eq!((of_count(0), of_count(32), of_count(900)), (0.0, 1.0, 1.0));
    assert!((1..32).all(|n| of_count(n) > of_count(n - 1)));
}
