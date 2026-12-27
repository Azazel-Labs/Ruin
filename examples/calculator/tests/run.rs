//! Plays with no calculator: presses keys, draws pictures in `target/tmp`, says how close they are to Ruin's own, and
//! checks that laying out and drawing only what changed matches doing all of it.
use elements::app::{App, Key, about};
use elements::paint::{ALL, H, STRIDE, Screen, W, draw};

/// A pixel's `true` is black.
fn pixels(screen: &Screen) -> Vec<bool> {
    let at = |i: usize| screen[i / W as usize * STRIDE + i % W as usize / 8] >> (7 - i % W as usize % 8) & 1 == 0;
    (0..(W * H) as usize).map(at).collect()
}

fn save(name: &str, screen: &Screen) {
    let mut out = format!("P5 {W} {H} 255\n").into_bytes();
    out.extend(pixels(screen).iter().map(|black| if *black { 0 } else { 255 }));
    std::fs::write(format!("{}/{name}.pgm", env!("CARGO_TARGET_TMPDIR")), out).unwrap();
}

/// How many pixels aren't as in Ruin's own picture of the page.
fn off(element: usize, screen: &Screen) -> usize {
    let [symbol, name, mass, kind] = about(element);
    let (cell, number) = (format!("e{element}"), element.to_string());
    let changes = [
        ("focus", cell.as_str()),
        ("number", &number),
        ("symbol", symbol),
        ("name", name),
        ("mass", mass),
        ("kind", kind),
    ];
    let ruin = ruin_small_bake::picture(include_str!("../page.html"), W as u32, H as u32, &changes);
    std::fs::write(format!("{}/{element}-ruin.ppm", env!("CARGO_TARGET_TMPDIR")), &ruin).unwrap();
    let ruin = &ruin[ruin.len() - (W * H * 3) as usize..];
    let ours = pixels(screen);
    ours.iter()
        .zip(ruin.chunks(3))
        .filter(|(ours, r)| **ours != (r[1] < 128))
        .count()
}

#[test]
fn every_element() {
    let (mut app, mut screen) = (App::new(), Box::new([0; STRIDE * H as usize]));
    // For `emulator/check.py`: each picture, a bit a pixel.
    let mut all = Vec::new();
    for element in 1..=118 {
        assert_eq!(app.element, element);
        assert!(app.draw(&mut screen));
        let mut whole = Box::new([0; STRIDE * H as usize]);
        draw(&app.page, &mut whole, ALL);
        let (a, b) = (pixels(&screen), pixels(&whole));
        let wrong: Vec<_> = (0..a.len())
            .filter(|i| a[*i] != b[*i])
            .map(|i| (i % W as usize, i / W as usize))
            .collect();
        assert!(
            wrong.is_empty(),
            "{element}: drawing what changed isn't drawing it all: {wrong:?}"
        );
        if [1, 26, 79, 104].contains(&element) {
            save(&element.to_string(), &screen);
            println!("{element}: {} pixels aren't Ruin's", off(element, &screen));
        }
        for bits in pixels(&screen).chunks(8) {
            all.push(bits.iter().fold(0u8, |byte, black| byte << 1 | u8::from(*black)));
        }
        app.press(Key::Right);
    }
    std::fs::write(format!("{}/all.raw", env!("CARGO_TARGET_TMPDIR")), all).unwrap();
    // And where up and down go from each.
    let mut moves = String::new();
    for element in 1..=118 {
        let [up, down] = [Key::Up, Key::Down].map(|key| {
            let mut app = App::new();
            (1..element).for_each(|_| app.press(Key::Right));
            app.press(key);
            app.element
        });
        moves += &format!("{up} {down}\n");
    }
    std::fs::write(format!("{}/moves.txt", env!("CARGO_TARGET_TMPDIR")), moves).unwrap();
    assert_eq!(app.element, 1);
}

#[test]
fn starting_from_places() {
    let fresh = App::new();
    let mut started = App::starting_from(fresh.places());
    assert!(started.page.areas == fresh.page.areas);
    started.press(Key::Down);
    assert!(started.layout_is_fresh());
}

#[test]
fn ways_around() {
    let mut app = App::new();
    let mut goes = |keys: &[Key], to: &str| {
        keys.iter().for_each(|k| app.press(*k));
        assert_eq!(about(app.element)[0], to);
    };
    goes(&[Key::Down], "Li");
    goes(&[Key::Up, Key::Up], "H");
    goes(&[Key::Digit(7), Key::Digit(9)], "Au");
    goes(&[Key::Digit(6)], "C");
    goes(&[Key::Up], "C");
    goes(&[Key::Digit(3), Key::Digit(9), Key::Down], "La");
    goes(&[Key::Down], "Ac");
    goes(&[Key::Up, Key::Up], "Y");
    goes(&[Key::Digit(1), Key::Left], "Og");
}

#[test]
fn anything_at_all() {
    let (mut app, mut seed) = (App::new(), 1u32);
    for i in 0..2_000 {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let keys = [
            Key::Up,
            Key::Down,
            Key::Left,
            Key::Right,
            Key::Digit((seed >> 24) as u8 % 10),
        ];
        app.press(keys[(seed >> 12) as usize % keys.len()]);
        if i % 9 == 0 {
            assert!(app.layout_is_fresh(), "press {i}: the layout isn't what a fresh one is");
        }
    }
}
