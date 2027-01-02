//! Plays the satchel with no console.

use satchel::{PadButton, Satchel};

fn step(satchel: &mut Satchel, time: &mut f64) {
    *time += 1.0 / 60.0;
    satchel.update(*time);
}

fn press(satchel: &mut Satchel, time: &mut f64, button: PadButton) {
    satchel.button(button, true);
    step(satchel, time);
    satchel.button(button, false);
    step(satchel, time);
}

fn tap(satchel: &mut Satchel, time: &mut f64, x: f32, y: f32) {
    satchel.stylus(Some((x, y)));
    step(satchel, time);
    satchel.stylus(None);
    step(satchel, time);
}

#[test]
fn the_pages_have_nothing_ruin_ignores() {
    let satchel = Satchel::new();
    for page in [&satchel.back, &satchel.front, &satchel.touch] {
        let found: Vec<_> = page.doc.diagnostics().iter().map(|d| format!("{d:?}")).collect();
        assert!(found.is_empty(), "{found:#?}");
    }
}

#[test]
fn it_plays_by_button_and_by_touch() {
    let (mut satchel, mut time) = (Satchel::new(), 0.0);
    step(&mut satchel, &mut time);
    assert_eq!(satchel.picked().name, "Storm Lantern");
    press(&mut satchel, &mut time, PadButton::East);
    press(&mut satchel, &mut time, PadButton::Right);
    assert_eq!(satchel.picked().name, "Spyglass");
    press(&mut satchel, &mut time, PadButton::Down);
    assert_eq!(satchel.picked().name, "Salt Bread");
    // The bottom row's first, then a sale by touch.
    tap(&mut satchel, &mut time, 46.0, 150.0);
    assert_eq!(satchel.picked().name, "Moon Pearl");
    tap(&mut satchel, &mut time, 240.0, 212.0);
    assert_eq!((satchel.coins(), satchel.count("Moon Pearl")), (400, 1));
    // The D-pad goes on from the pearl.
    press(&mut satchel, &mut time, PadButton::Up);
    press(&mut satchel, &mut time, PadButton::Right);
    assert_eq!(satchel.picked().name, "Spyglass");
}

#[test]
fn nothing_is_drawn_while_nothing_happens() {
    let (mut satchel, mut time) = (Satchel::new(), 0.0);
    for _ in 0..40 {
        step(&mut satchel, &mut time);
    }
    time += 1.0;
    assert_eq!(satchel.update(time), satchel::Changed::default());
}
