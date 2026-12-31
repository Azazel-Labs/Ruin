
use super::*;
use crate::style::values::Color;

/// Nothing set is as inheriting from the other element, and what's set stays.
#[test]
fn a_rebased_style_inherits_from_the_other_element() {
    let from = ComputedStyle::initial();
    let mut to = ComputedStyle::initial();
    (to.color, to.font_size, to.font_weight) = (Color::from_hex(0x12_34_56), 30.0, 700);
    (to.letter_spacing, to.opacity) = (2.0, 0.5);
    assert_eq!(
        ComputedStyle::inherit(&from).rebased(&from, &to),
        ComputedStyle::inherit(&to)
    );
    let mut own = ComputedStyle::inherit(&from);
    (own.font_size, own.opacity) = (40.0, 0.25);
    let s = own.rebased(&from, &to);
    assert_eq!((s.color, s.font_size, s.opacity), (to.color, 40.0, 0.25));
}
