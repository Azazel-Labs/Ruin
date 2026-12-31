//! Plays the voyages with no console.

use voyages::{PadButton, Touch, Voyages};

fn wait(voyages: &mut Voyages, time: &mut f64, seconds: f64) {
    for _ in 0..(seconds * 60.0) as u32 {
        *time += 1.0 / 60.0;
        voyages.update(*time);
    }
}

fn press(voyages: &mut Voyages, time: &mut f64, button: PadButton) {
    voyages.button(button, true);
    wait(voyages, time, 0.05);
    voyages.button(button, false);
    wait(voyages, time, 1.0);
}

fn drag(voyages: &mut Voyages, time: &mut f64, from: f32, to: f32) {
    voyages.touch(1, Touch::Down, from, 250.0);
    for i in 1..=8 {
        wait(voyages, time, 0.02);
        voyages.touch(1, Touch::Move, from + (to - from) * i as f32 / 8.0, 250.0);
    }
    voyages.touch(1, Touch::Up, to, 250.0);
    wait(voyages, time, 2.0);
}

fn tap(voyages: &mut Voyages, time: &mut f64, x: f32, y: f32) {
    voyages.touch(1, Touch::Down, x, y);
    wait(voyages, time, 0.05);
    voyages.touch(1, Touch::Up, x, y);
    wait(voyages, time, 1.0);
}

#[test]
fn the_page_has_nothing_ruin_ignores() {
    let voyages = Voyages::new();
    for doc in voyages.postcards.iter().map(|(doc, _)| doc).chain([&voyages.doc]) {
        let found: Vec<_> = doc.diagnostics().iter().map(|d| d.message.clone()).collect();
        assert!(found.is_empty(), "{found:#?}");
    }
}

#[test]
fn it_plays_by_button_and_by_touch() {
    let (mut voyages, mut time) = (Voyages::new(), 0.0);
    wait(&mut voyages, &mut time, 0.5);
    assert_eq!(voyages.picked().name, "Gull Rock");
    press(&mut voyages, &mut time, PadButton::Right);
    assert_eq!(voyages.picked().name, "The Glass Reef");
    press(&mut voyages, &mut time, PadButton::South);
    assert!(voyages.sailed());
    // A swipe goes on from there, and the D-pad from where that ends.
    drag(&mut voyages, &mut time, 700.0, 400.0);
    let reached = voyages.picked().name;
    assert_ne!(reached, "The Glass Reef");
    press(&mut voyages, &mut time, PadButton::Left);
    assert_ne!(voyages.picked().name, reached);
    // The postcard beside the middle one comes to it when it's tapped, and the button is tapped too.
    let before = voyages.picked().name;
    tap(&mut voyages, &mut time, 880.0, 250.0);
    assert_ne!(voyages.picked().name, before);
    let sailed = voyages.sailed();
    tap(&mut voyages, &mut time, 800.0, 480.0);
    assert_eq!(voyages.sailed(), !sailed);
}

#[test]
fn nothing_is_drawn_while_nothing_happens() {
    let (mut voyages, mut time) = (Voyages::new(), 0.0);
    wait(&mut voyages, &mut time, 1.0);
    let changed = voyages.update(time + 1.0);
    assert!(
        changed.page.is_empty() && changed.cards.iter().all(Vec::is_empty),
        "{changed:?}"
    );
}

#[test]
fn moving_the_row_draws_no_postcard() {
    let (mut voyages, mut time) = (Voyages::new(), 0.0);
    wait(&mut voyages, &mut time, 1.0);
    let places = |voyages: &Voyages| voyages.in_view().map(|(i, r)| (i, r.x as i32)).collect::<Vec<_>>();
    let before = places(&voyages);
    voyages.button(PadButton::Right, true);
    for _ in 0..60 {
        time += 1.0 / 60.0;
        let changed = voyages.update(time);
        assert!(changed.cards.iter().all(Vec::is_empty), "{changed:?}");
        // The words below the row change, and the row's own part of the page doesn't.
        assert!(
            changed.page.iter().all(|(_, y, _, h)| *y >= 400 || y + h <= 80),
            "{changed:?}"
        );
    }
    assert_ne!(places(&voyages), before);
}
