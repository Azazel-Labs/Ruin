
use super::*;
use crate::style::values::{Color, ColorValue, Length};
use std::sync::Arc;

#[test]
fn only_colors_and_custom_properties_may_differ() {
    let a = ComputedStyle::initial();
    let mut b = a.clone();
    b.color = Color::WHITE;
    b.background_color = ColorValue::Color(Color::BLACK);
    b.border_color = [ColorValue::Color(Color::WHITE); 4];
    b.outline_color = ColorValue::Color(Color::BLACK);
    b.custom = Arc::from([(Arc::from("--panel"), Arc::from("#123"))]);
    assert!(only_colors_differ(&a, &b));
    let mut c = b.clone();
    c.opacity = 0.5;
    assert!(!only_colors_differ(&a, &c), "opacity is more than a color");
    let mut c = b.clone();
    c.outline_width = Length::Px(5.0);
    assert!(!only_colors_differ(&a, &c));
    let mut c = b;
    c.color_set = !a.color_set;
    assert!(only_colors_differ(&a, &c), "a color set or inherited is still a color");
    c.font_size = 40.0;
    assert!(!only_colors_differ(&a, &c));
}
