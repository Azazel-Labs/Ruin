
use super::*;

/// Where `usize` is 32 bits, too.
#[test]
fn there_is_a_pixel_after_the_last_of_a_vast_box() {
    for up in [false, true] {
        let last = whole_pixel(1.0e38, up).unwrap();
        assert!(u32::try_from(last + 1).is_ok(), "{last}");
    }
}
