//! Plays with no Flipper: the buttons of `steps.txt`, a picture of each step in `target/tmp`, how close they are to
//! Ruin's own, and a check that laying out only what changed matches doing all of it.
use five_dice::app::{App, Key, hand};
use five_dice::paint::{H, STRIDE, Screen, W};

/// What the dice fall by in these steps.
const CHANCE: u32 = 7;

/// A pixel's `true` is black.
fn pixels(screen: &Screen) -> Vec<bool> {
    let at = |i: usize| screen[i / W as usize * STRIDE + i % W as usize / 8] >> (7 - i % W as usize % 8) & 1 == 0;
    (0..(W * H) as usize).map(at).collect()
}

struct Run {
    app: App,
    screen: Box<Screen>,
    now: u32,
}

impl Run {
    fn new(chance: u32) -> Run {
        let mut run = Run {
            app: App::new(chance),
            screen: Box::new([0; STRIDE * H as usize]),
            now: 0,
        };
        assert!(run.app.draw(&mut run.screen), "it starts by drawing");
        run
    }

    fn wait(&mut self, time: u32) -> Option<u32> {
        let mut landed = None;
        for _ in 0..time / 20 {
            self.now += 20;
            landed = landed.or(self.app.tick(self.now));
            self.app.draw(&mut self.screen);
        }
        landed
    }

    fn save(&self, name: &str) {
        let mut out = format!("P5 {W} {H} 255\n").into_bytes();
        out.extend(pixels(&self.screen).iter().map(|black| if *black { 0 } else { 255 }));
        std::fs::write(format!("{}/{name}.pgm", env!("CARGO_TARGET_TMPDIR")), out).unwrap();
    }

    /// Checks the screen is close to Ruin's own picture of the page.
    fn compare(&self, name: &str) {
        let ruin = ruin_small_bake::picture(include_str!("../page.html"), W as u32, H as u32, &START);
        std::fs::write(format!("{}/{name}-ruin.ppm", env!("CARGO_TARGET_TMPDIR")), &ruin).unwrap();
        let ruin = &ruin[ruin.len() - (W * H * 3) as usize..];
        let ours = pixels(&self.screen);
        let off = ours
            .iter()
            .zip(ruin.chunks(3))
            .filter(|(ours, r)| **ours != (r[1] < 128))
            .count();
        println!("{name}: {off} of {} pixels aren't Ruin's", ours.len());
        assert!(off < 200, "{name}: {off} pixels aren't Ruin's");
    }
}

/// The page as the game starts, for Ruin: one to five, three rolls left.
const START: [(&str, &str); 19] = [
    ("focus", "button"),
    ("alt", "roll1"),
    ("alt", "roll2"),
    ("alt", "roll3"),
    ("alt", "a5"),
    ("alt", "b1"),
    ("alt", "b9"),
    ("alt", "c1"),
    ("alt", "c5"),
    ("alt", "c9"),
    ("alt", "d1"),
    ("alt", "d3"),
    ("alt", "d7"),
    ("alt", "d9"),
    ("alt", "e1"),
    ("alt", "e3"),
    ("alt", "e5"),
    ("alt", "e7"),
    ("alt", "e9"),
];

fn key(name: &str) -> Option<Key> {
    Some(match name {
        "up" => Key::Up,
        "down" => Key::Down,
        "left" => Key::Left,
        "right" => Key::Right,
        "ok" => Key::Ok,
        _ => return None,
    })
}

#[test]
fn a_game() {
    let mut run = Run::new(CHANCE);
    let mut before = run.app.dice().0;
    for line in include_str!("steps.txt").lines().filter(|l| !l.starts_with('#')) {
        if let Some(key) = key(line) {
            run.app.press(run.now, key);
            run.wait(1000);
            continue;
        }
        run.save(line);
        let (dice, kept) = run.app.dice();
        match line {
            "1-start" => run.compare(line),
            "4-kept" => assert_eq!(kept, [false, false, true, false, true]),
            // Those that are kept stay as they were.
            "5-second" | "6-last" => assert!([2, 4].into_iter().all(|i| dice[i] == before[i])),
            "7-again" => assert_eq!(kept, [false; 5]),
            _ => {}
        }
        before = dice;
    }
}

#[test]
fn anything_at_all() {
    let mut run = Run::new(1);
    let (mut seed, mut landed, mut checked) = (1u32, 0, 0);
    for i in 0..3_000 {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let keys = [Key::Up, Key::Down, Key::Left, Key::Right, Key::Ok, Key::Ok, Key::Ok];
        let layouts = run.app.layouts;
        run.app.press(run.now, keys[(seed >> 12) as usize % keys.len()]);
        landed += u32::from(run.wait(20 * (seed >> 20) % 900).is_some());
        // Not each time, so that what's kept builds up over a few changes.
        if i % 5 == 0 && run.app.layouts != layouts {
            assert!(
                run.app.layout_is_fresh(),
                "press {i}: the layout isn't what a fresh one is"
            );
            checked += 1;
        }
        assert!(run.app.dice().0.iter().all(|d| (1..=6).contains(d)));
    }
    assert!(landed > 100 && checked > 100, "{landed} rolls, {checked} layouts");
}

#[test]
fn hands() {
    for (dice, is) in [
        ([3, 3, 3, 3, 3], ("Five alike!", 50)),
        ([3, 1, 3, 3, 3], ("Four alike", 40)),
        ([5, 2, 4, 3, 1], ("Straight", 35)),
        ([5, 2, 4, 3, 6], ("Straight", 35)),
        ([6, 2, 4, 3, 1], ("Nothing", 0)),
        ([2, 5, 2, 5, 5], ("Full house", 30)),
        ([2, 5, 1, 5, 5], ("Three alike", 20)),
        ([2, 5, 2, 5, 1], ("Two pairs", 10)),
        ([2, 5, 2, 4, 3], ("Pair", 5)),
    ] {
        assert_eq!(hand(dice), is, "{dice:?}");
    }
}
