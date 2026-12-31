
use super::*;

#[test]
fn each_value_is_kept_apart_from_the_others() {
    for depth in -16..=15 {
        for style in [MathStyle::Normal, MathStyle::Compact] {
            for shift in [MathShift::Normal, MathShift::Compact] {
                let mut m = Math::default();
                m.set_sized(true);
                m.set_depth(-1);
                m.set_style(style);
                m.set_shift(shift);
                m.set_depth(depth);
                assert_eq!((m.style(), m.shift(), i32::from(m.depth())), (style, shift, depth));
                assert!(m.sized() && !m.inherited().sized());
                assert_eq!(m, m.inherited());
            }
        }
    }
    let mut m = Math::default();
    m.set_depth(i32::MAX);
    assert_eq!(m.depth(), 15);
    m.set_depth(i32::MIN);
    assert_eq!(m.depth(), -16);
}
