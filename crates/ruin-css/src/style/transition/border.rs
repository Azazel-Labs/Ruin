//! Border color timing identities and shorthand list slots.
use super::*;
use crate::style::{props, token::tokenize};

#[test]
fn each_border_side_uses_the_last_matching_slot_without_expanding_lists() {
    let mut style = ComputedStyle::default();
    let defaults = ComputedStyle::default();
    let root = crate::style::values::Root::default();
    for d in props::parse(
        "transition",
        &tokenize("all 5s linear, border-color 3s linear, border-right 2s .5s linear, border-top-color 0s"),
    )
    .unwrap()
    {
        props::apply(&mut style, &d, &defaults, root, (800.0, 600.0));
    }
    let t = style.transitions.as_ref().unwrap();
    assert_eq!(t.property.len(), 4);
    assert!(t.of(Animatable::BorderTopColor).is_none());
    let right = t.of(Animatable::BorderRightColor).unwrap();
    assert_eq!((right.duration, right.delay), (2.0, 0.5));
    assert_eq!(t.of(Animatable::BorderBottomColor).unwrap().duration, 3.0);
    assert_eq!(t.of(Animatable::BorderLeftColor).unwrap().duration, 3.0);
    assert_eq!(t.of(Animatable::Opacity).unwrap().duration, 5.0);
    for d in props::parse("transition-duration", &tokenize("1s, 2s")).unwrap() {
        props::apply(&mut style, &d, &defaults, root, (800.0, 600.0));
    }
    let t = style.transitions.as_ref().unwrap();
    assert_eq!(t.of(Animatable::BorderTopColor).unwrap().duration, 2.0);
    assert_eq!(t.of(Animatable::BorderRightColor).unwrap().duration, 1.0);
    assert_eq!(t.of(Animatable::BorderBottomColor).unwrap().duration, 2.0);
}
