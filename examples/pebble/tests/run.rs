//! Runs the app with no watch: a scripted finger and buttons, a picture of each step in `target/tmp`, and a check that
//! laying out only what changed matches laying out everything. `emulator/check.py` does the same steps in Pebble's
//! emulator, and compares its screen with the pictures.
use today::app::*;
use today::paint::{H, W};

/// Wider than the screen, as a device's rows may be.
const STRIDE: usize = W as usize + 8;

struct Run {
    app: App,
    screen: Vec<u8>,
}

impl Run {
    fn draw(&mut self) {
        self.app.draw(&mut self.screen, STRIDE);
        for row in self.screen.chunks(STRIDE) {
            assert!(
                row[W as usize..].iter().all(|p| *p == 0x55),
                "drew past the end of a row"
            );
            assert!(
                row[..W as usize].iter().all(|p| p >> 6 == 3),
                "a pixel that isn't solid"
            );
        }
        let (scroll, most) = self.app.scrolled();
        assert!((0..=most).contains(&scroll));
    }

    /// As the watch does after each of these.
    fn does(&mut self, what: impl FnOnce(&mut App)) {
        what(&mut self.app);
        self.app.settle();
    }

    /// Lets everything come to rest.
    fn rest(&mut self) {
        for _ in 0..300 {
            let more = self.app.frame();
            self.draw();
            if !more {
                return;
            }
        }
        panic!("it never stops moving");
    }

    /// Waits with the finger still on the screen, until the list's bar has gone.
    fn rest_held(&mut self) {
        for _ in 0..30 {
            self.app.frame();
        }
        self.draw();
    }

    fn press(&mut self, button: Button) {
        self.does(|app| app.button(button));
        self.rest();
    }

    fn touch(&mut self, what: Touch, y: i32) {
        self.does(|app| app.touch(what, 100, y));
        self.app.frame();
        self.draw();
    }

    fn tap(&mut self, y: i32) {
        self.touch(Touch::Down, y);
        self.touch(Touch::Up, y);
        self.rest();
    }

    /// Drags a finger up or down the screen, a step a frame.
    fn drag(&mut self, from: i32, to: i32, step: i32) {
        self.touch(Touch::Down, from);
        let mut y = from;
        while y != to {
            y += (to - y).clamp(-step, step);
            self.touch(Touch::Move, y);
        }
    }

    fn save(&mut self, name: &str) {
        self.draw();
        assert!(
            self.app.layout_is_fresh(),
            "{name}: the layout isn't what a fresh one is"
        );
        let mut out = format!("P6 {W} {H} 255\n").into_bytes();
        for row in self.screen.chunks(STRIDE) {
            for p in &row[..W as usize] {
                out.extend([p >> 4 & 3, p >> 2 & 3, p & 3].map(|c| c * 85));
            }
        }
        std::fs::write(format!("{}/{name}.ppm", env!("CARGO_TARGET_TMPDIR")), out).unwrap();
    }
}

/// Opened with this many glasses of water already drunk.
fn start(glasses: usize) -> Run {
    let mut r = Run {
        app: App::new(glasses),
        screen: vec![0x55; STRIDE * H as usize],
    };
    r.does(|app| {
        app.time(10, 24, false, "Thu", "Dec 24");
        app.health(6_240, 72);
    });
    r
}

#[test]
fn a_day_on_the_watch() {
    let mut r = start(0);
    r.save("1-start");

    r.press(Button::Down);
    r.press(Button::Down);
    r.press(Button::Select);
    r.press(Button::Select);
    assert_eq!(r.app.glasses, 2);
    r.save("2-water");

    // A finger pulls the list down to the top, stays, and lets go.
    r.drag(100, 200, 25);
    r.rest_held();
    r.touch(Touch::Up, 200);
    r.rest();
    assert_eq!(r.app.scrolled().0, 0, "the top");
    r.save("3-top");
    r.drag(200, 130, 10);
    r.rest_held();
    r.save("4-dragged");
    r.touch(Touch::Up, 130);
    r.rest();

    // A flick goes on after the finger is gone, here to the end.
    r.drag(210, 90, 40);
    r.touch(Touch::Up, 90);
    r.rest();
    assert_eq!(r.app.scrolled().0, r.app.scrolled().1, "a flick reaches the end");
    // Water, then tea.
    r.tap(100);
    assert_eq!(r.app.glasses, 3);
    r.save("5-tapped");
    r.tap(180);
    assert!(r.app.brewing());
    // The emulator takes its picture somewhere in these.
    for second in 1..=30 {
        r.does(|app| assert!(!app.seconds(1)));
        r.save(&format!("6-tea-{second:02}"));
    }
    r.press(Button::Select);
    assert!(!r.app.brewing());
    r.save("7-stopped");

    // All four minutes of it.
    r.press(Button::Select);
    let mut seconds = 1;
    loop {
        let mut ready = false;
        r.does(|app| ready = app.seconds(1));
        if ready {
            break;
        }
        seconds += 1;
    }
    assert_eq!(seconds, 240);
    r.rest();
    r.save("8-ready");

    // Closed and opened again.
    start(3).save("9-again");
}

#[test]
fn anything_at_all_is_laid_out_as_afresh() {
    let mut r = start(0);
    let mut seed = 1u32;
    for i in 0..20_000 {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let n = (seed >> 16) as i32;
        let (x, y) = (n % 200, n / 7 % 228);
        r.does(|app| match n % 13 {
            0 => app.button(Button::Up),
            1 => app.button(Button::Select),
            2 => app.button(Button::Down),
            3 => app.touch(Touch::Down, x, y),
            4 | 5 => app.touch(Touch::Move, x, y),
            6 => app.touch(Touch::Up, x, y),
            7 => drop(app.seconds(1)),
            8 => app.health(n as u32 / 3, n as u32 % 200),
            9 => app.time(1 + n as u32 % 12, n as u32 % 60, n % 2 == 0, "Wed", "Nov 30"),
            _ => drop(app.frame()),
        });
        r.draw();
        if i % 50 == 0 {
            assert!(
                r.app.layout_is_fresh(),
                "step {i}: the layout isn't what a fresh one is"
            );
        }
    }
}
