
use super::*;

#[test]
fn keys_step_through_the_range() {
    let r = (0.0, 1.0);
    assert_eq!(step(Key::Right, 0.5, r, false), Some(0.51));
    assert_eq!(step(Key::Up, 0.5, r, false), Some(0.51));
    assert_eq!(step(Key::Left, 0.5, r, false), Some(0.49));
    assert_eq!(step(Key::Down, 0.5, r, false), Some(0.49));
    assert_eq!(step(Key::PageUp, 0.5, r, false), Some(0.6));
    assert_eq!(step(Key::PageDown, 0.05, r, false), Some(0.0));
    assert_eq!(step(Key::Home, 0.5, (-3.0, 9.0), false), Some(-3.0));
    assert_eq!(step(Key::End, 0.5, (-3.0, 9.0), false), Some(9.0));
    assert_eq!(step(Key::Right, 1.0, r, false), Some(1.0));
    assert_eq!(step(Key::Tab, 0.5, r, false), None);
    // From between two steps, to the next either way.
    assert_eq!(step(Key::Right, 0.503, r, false), Some(0.51));
    assert_eq!(step(Key::Left, 0.503, r, false), Some(0.5));
    // Out of the range, or not a number.
    assert_eq!(step(Key::Right, 7.0, r, false), Some(1.0));
    assert_eq!(step(Key::Right, f32::NAN, r, false), Some(0.01));
    assert_eq!(step(Key::Right, 1.0, (1.0, 1.0), false), None);
    assert_eq!(step(Key::Right, 1.0, (2.0, 1.0), false), None);
}

#[test]
fn a_hundred_steps_cross_it() {
    let mut v = -0.3;
    for i in 1..=100 {
        v = step(Key::Right, v, (-0.3, 0.7), false).unwrap();
        assert!((v - (i as f32 / 100.0 - 0.3)).abs() < 1e-6, "{i}: {v}");
    }
    assert_eq!(v, 0.7);
}

#[test]
fn left_and_right_turn_round_right_to_left() {
    let r = (0.0, 100.0);
    assert_eq!(step(Key::Right, 50.0, r, true), Some(49.0));
    assert_eq!(step(Key::Left, 50.0, r, true), Some(51.0));
    assert_eq!(step(Key::Up, 50.0, r, true), Some(51.0));
    assert_eq!(step(Key::Home, 50.0, r, true), Some(0.0));
}
