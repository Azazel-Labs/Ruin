//! Uses the sample with no calculator: the keys of `steps.txt`, with a picture after each in `target/tmp`, how close those
//! are to Ruin's own, and a check that drawing and laying out only what changed match doing all of it.
//! `simulator/check.py` and `chip/check.py` compare theirs with the pictures.
use final_grade::app::{Answer, App, Key, answer};
use final_grade::paint::{H, W};
use ruin_small::Area;

/// As many rows as `app/main.c` draws at a time.
const ROWS: usize = 16;

fn put(screen: &mut [u16], Area([l, t, r, b]): Area, pixels: &[u16]) {
    let wide = (r - l) as usize;
    for y in t..b {
        screen[(y * W + l) as usize..][..wide].copy_from_slice(&pixels[(y - t) as usize * wide..][..wide]);
    }
}

struct Run {
    app: App,
    screen: Vec<u16>,
    drawn: usize,
    keys: u32,
}

impl Run {
    fn new() -> Run {
        let mut run = Run {
            app: App::new(),
            screen: vec![0; (W * H) as usize],
            drawn: 0,
            keys: 0,
        };
        run.show();
        run
    }

    fn press(&mut self, key: Key) {
        self.app.press(key);
        self.keys += 1;
        self.show();
    }

    fn show(&mut self) {
        let mut strip = [0; W as usize * ROWS];
        while let Some(area) = self.app.draw(&mut strip) {
            let Area([l, t, r, b]) = area;
            self.drawn += ((r - l) * (b - t)) as usize;
            put(&mut self.screen, area, &strip);
        }
        let mut all = vec![0x1234; (W * H) as usize];
        self.app
            .draw_all(&mut strip, |area, pixels| put(&mut all, area, pixels));
        assert!(
            all == self.screen,
            "after {} keys, part of the screen is stale",
            self.keys
        );
        // Not each time, so that what's kept builds up over a few changes.
        if self.keys.is_multiple_of(5) {
            assert!(
                self.app.layout_is_fresh(),
                "after {} keys, the layout isn't fresh",
                self.keys
            );
        }
    }

    /// The screen as a picture.
    fn save(&self, name: &str) -> Vec<u8> {
        let mut out = format!("P6 {W} {H} 255\n").into_bytes();
        for p in &self.screen {
            let (r, g, b) = (p >> 11, p >> 5 & 63, p & 31);
            out.extend([(r * 255 / 31) as u8, (g * 255 / 63) as u8, (b * 255 / 31) as u8]);
        }
        std::fs::write(format!("{}/{name}.ppm", env!("CARGO_TARGET_TMPDIR")), &out).unwrap();
        out
    }
}

/// The key NumWorks calls this.
fn key(name: &str) -> Key {
    const DIGITS: [&str; 10] = [
        "Zero", "One", "Two", "Three", "Four", "Five", "Six", "Seven", "Eight", "Nine",
    ];
    match name {
        "Up" => Key::Up,
        // Done with this one.
        "Down" | "OK" | "EXE" => Key::Down,
        "Left" => Key::Left,
        "Right" => Key::Right,
        "Plus" => Key::Plus,
        "Minus" => Key::Minus,
        "Backspace" => Key::Delete,
        _ => Key::Digit(DIGITS.iter().position(|d| *d == name).expect(name) as u8),
    }
}

#[test]
fn the_steps() {
    let mut r = Run::new();
    let picture = r.save("step-0000");
    let ruin = ruin_small_bake::picture(include_str!("../page.html"), W as u32, H as u32, &[]);
    std::fs::write(concat!(env!("CARGO_TARGET_TMPDIR"), "/ruin.ppm"), &ruin).unwrap();
    // Ruin's own has nothing focused, so not the first row.
    let start = ruin.len() - (W * H * 3) as usize;
    let off = (0..(W * H) as usize)
        .filter(|i| *i as i32 % W >= 210 || *i as i32 / W >= 85)
        .filter(|i| (0..3).any(|c| ruin[start + i * 3 + c].abs_diff(picture[start + i * 3 + c]) > 24))
        .count();
    println!("{off} pixels aren't Ruin's");
    assert!(off < 1500, "{off} pixels aren't Ruin's");
    let steps = include_str!("steps.txt").lines().filter(|l| !l.starts_with('#'));
    let before = r.drawn;
    for (i, step) in steps.enumerate() {
        r.press(key(step));
        r.save(&format!("step-{:04}", i + 1));
    }
    println!(
        "a key draws {} of {} pixels",
        (r.drawn - before) / r.keys as usize,
        W * H
    );
    let (marks, parts, says) = r.app.state();
    assert_eq!(marks, [Some(92), Some(85), Some(88), Some(96)]);
    assert_eq!((parts, says), ([20, 20, 30, 30], Answer::Total(91)));
}

#[test]
fn drawing_what_changed_is_drawing_it_all() {
    let mut r = Run::new();
    let mut seed = 1u32;
    for _ in 0..3_000 {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let n = seed >> 12;
        r.press(match n % 20 {
            0..=9 => Key::Digit((n % 20) as u8),
            10 | 11 => Key::Down,
            12 => Key::Up,
            13 => Key::Left,
            14 => Key::Right,
            15 | 16 => Key::Plus,
            17 => Key::Minus,
            _ => Key::Delete,
        });
        let (marks, parts, _) = r.app.state();
        assert!(marks.iter().flatten().all(|m| *m <= 100));
        assert!(parts.iter().sum::<u32>() == 100 && parts.iter().all(|p| *p >= 5));
    }
}

#[test]
fn what_you_need() {
    let parts = [20, 20, 25, 35];
    let some = |marks: [i32; 4]| marks.map(|m| u32::try_from(m).ok());
    assert_eq!(answer([None; 4], parts, 80), Answer::Need(80));
    assert_eq!(answer(some([92, 85, 78, -1]), parts, 90), Answer::Need(99));
    assert_eq!(answer(some([92, 85, 78, -1]), parts, 80), Answer::Need(71));
    assert_eq!(answer(some([20, 20, 20, -1]), parts, 90), Answer::Need(219));
    assert_eq!(answer(some([100, 100, 100, -1]), parts, 60), Answer::Need(0));
    assert_eq!(answer(some([92, 85, 78, 100]), parts, 90), Answer::Total(90));
    // The mark it says is enough, and one less isn't.
    for marks in 0..=100 {
        for goal in [90, 80, 70, 60] {
            let Answer::Need(need) = answer(some([marks, 71, -1, 83]), parts, goal) else {
                panic!("a mark is missing")
            };
            let total = |half| match answer(some([marks, 71, half, 83]), parts, goal) {
                Answer::Total(total) => total,
                Answer::Need(_) => panic!("they're all in"),
            };
            assert!(total(need as i32) >= goal, "{marks} {goal} {need}");
            assert!(need == 0 || total(need as i32 - 1) < goal, "{marks} {goal} {need}");
        }
    }
}
