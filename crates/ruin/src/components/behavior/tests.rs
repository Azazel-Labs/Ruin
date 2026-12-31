
use super::*;

#[test]
fn scrubbing_rounds_and_clamps() {
    let spec = DragSpec::default().range(0.0, 1.0).speed(0.01).decimals(2);
    assert_eq!(spec.scrub(0.5, 10.0, Modifiers::NONE), 0.6);
    assert_eq!(spec.scrub(0.5, 10.0, Modifiers::SHIFT), 1.0);
    assert_eq!(spec.scrub(0.5, 10.0, Modifiers::ALT), 0.51);
    assert_eq!(spec.scrub(0.5, -100.0, Modifiers::NONE), 0.0);
    let int = DragSpec::int();
    assert_eq!(int.scrub(3.0, 12.0, Modifiers::NONE), 5.0);
}

#[test]
fn writing_and_reading_numbers() {
    let spec = DragSpec::default().decimals(2);
    let mut s = String::new();
    spec.write(1.0 / 3.0, &mut s);
    assert_eq!(s, "0.33");
    s.clear();
    spec.write(-0.0, &mut s);
    assert_eq!(s, "0.00");
    assert_eq!(spec.parse(" 2.456 "), Some(2.46));
    assert_eq!(spec.range(0.0, 1.0).parse("7"), Some(1.0));
    assert_eq!(spec.parse("seven"), None);
    assert_eq!(spec.parse("inf"), None);
}

#[test]
fn searching_and_sharing() {
    assert!(contains_folded("Main Camera", "cam"));
    assert!(!contains_folded("Sun", "moon"));
    assert!(contains_folded("x", ""));
    assert_eq!(split_fraction(0.25, 200.0), Some(0.25));
    assert_eq!(split_fraction(0.0, 200.0), Some(0.2), "a pane keeps 40 px");
    assert_eq!(split_fraction(0.5, 60.0), None);
    assert_eq!(split_percent(0.33333), 33.3);
}

#[test]
fn keys_in_a_tree() {
    let row = |depth, open, leaf| TreeRow { depth, open, leaf };
    // a (open) / b (closed) / c (leaf) / d (leaf, top)
    let rows = [
        row(0, true, false),
        row(1, false, false),
        row(1, false, true),
        row(0, false, true),
    ];
    assert_eq!(tree_key(&rows, 0, Key::Down), TreeMove::Focus(1));
    assert_eq!(tree_key(&rows, 0, Key::Up), TreeMove::Stay);
    assert_eq!(tree_key(&rows, 1, Key::End), TreeMove::Focus(3));
    assert_eq!(tree_key(&rows, 3, Key::Home), TreeMove::Focus(0));
    assert_eq!(tree_key(&rows, 1, Key::Right), TreeMove::Open(1));
    assert_eq!(tree_key(&rows, 0, Key::Right), TreeMove::Focus(1));
    assert_eq!(tree_key(&rows, 0, Key::Left), TreeMove::Close(0));
    assert_eq!(tree_key(&rows, 2, Key::Left), TreeMove::Focus(0));
    assert_eq!(tree_key(&rows, 3, Key::Left), TreeMove::Stay);
    assert_eq!(tree_key(&rows, 2, Key::Right), TreeMove::Stay);
}
