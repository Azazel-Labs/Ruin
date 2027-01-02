//! Runs the timer with no Pico: the buttons of `steps.txt`, a picture of each step in `target/tmp`, how close they are to Ruin's own,
//! and a check that drawing and laying out only what changed match doing all of it. `emulator/check.mjs` compares the
//! emulated display with the pictures.
use ruin_small::Area;
use tea_timer::app::App;
use tea_timer::paint::{H, W};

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
    now: u32,
    drawn: usize,
    frames: u32,
    checked: u32,
}

impl Run {
    fn frame(&mut self, keys: [bool; 4]) {
        let layouts = self.app.layouts;
        self.app.update(self.now, keys);
        self.frames += 1;
        self.now += 20;
        // Most frames change nothing.
        if !self.app.is_stale() {
            return;
        }
        let mut strip = [0; W as usize * ROWS];
        self.app.draw(&mut strip, |area, pixels| {
            self.drawn += pixels.len();
            put(&mut self.screen, area, pixels);
        });
        let mut all = vec![0x1234; (W * H) as usize];
        self.app
            .draw_all(&mut strip, |area, pixels| put(&mut all, area, pixels));
        assert!(all == self.screen, "frame {}: part of the screen is stale", self.frames);
        // Not each time, so that what's kept builds up over a few changes.
        if self.app.layouts != layouts && self.app.layouts.is_multiple_of(5) {
            assert!(
                self.app.layout_is_fresh(),
                "frame {}: the layout isn't what a fresh one is",
                self.frames
            );
            self.checked += 1;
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

    /// Checks the screen is close to Ruin's own picture of the page.
    fn compare(&self, name: &str, changes: &[(&str, &str)]) {
        let ruin = ruin_small_bake::picture(include_str!("../page.html"), W as u32, H as u32, changes);
        std::fs::write(format!("{}/{name}-ruin.ppm", env!("CARGO_TARGET_TMPDIR")), &ruin).unwrap();
        let ours = self.save(name);
        let start = ruin.len() - (W * H * 3) as usize;
        assert_eq!(ours[..start], ruin[..start]);
        let far = |(a, b): (&[u8], &[u8])| a.iter().zip(b).any(|(a, b)| a.abs_diff(*b) > 24);
        let off = ours[start..]
            .chunks(3)
            .zip(ruin[start..].chunks(3))
            .filter(|p| far(*p))
            .count();
        println!("{name}: {off} pixels aren't Ruin's");
        assert!(off < 2500, "{name}: {off} pixels aren't Ruin's");
    }
}

#[test]
fn drawing_what_changed_is_drawing_it_all() {
    let mut r = Run {
        app: App::new(),
        screen: vec![0; (W * H) as usize],
        now: 0,
        drawn: 0,
        frames: 0,
        checked: 0,
    };
    let mut keys = [false; 4];
    for line in include_str!("steps.txt").lines().filter(|l| !l.starts_with('#')) {
        let [at, what, name] = line.split(' ').collect::<Vec<_>>()[..] else {
            panic!("{line}")
        };
        let before = (r.drawn, r.now);
        while r.now <= at.parse().unwrap() {
            r.frame(keys);
        }
        if name == "3-steeping" {
            let seconds = (r.now - before.1) as usize / 1000;
            println!(
                "a second of steeping draws {} of {} pixels",
                (r.drawn - before.0) / seconds,
                W * H
            );
        }
        match (what, name) {
            ("shot", "1-start") => r.compare(name, &[("alt", "tea1")]),
            ("shot", "2-next") => r.compare(
                name,
                &[
                    ("alt", "tea2"),
                    ("alt", "b"),
                    ("name", "Oolong"),
                    ("heat", "90 °C"),
                    ("clock", "3:00"),
                ],
            ),
            ("shot", _) => _ = r.save(name),
            _ => keys["abxy".find(name).unwrap()] = what == "down",
        }
        let lights = match name {
            "3-steeping" | "4-why" | "6-more" => Some([true, true, false]),
            "1-start" | "2-next" | "7-stopped" => Some([false; 3]),
            _ => None,
        };
        assert!(lights.is_none_or(|l| l == r.app.light(r.now)), "{name}: the light");
    }
    // Anything at all, to look for a part of the screen left stale.
    let mut seed = 1u32;
    for _ in 0..6_000 {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let n = seed >> 12;
        if n.is_multiple_of(6) {
            keys = std::array::from_fn(|i| n / 6 % 7 == i as u32);
        }
        // Now and then, time leaps.
        r.now += if n % 50 == 1 { n / 50 % 60_000 } else { 0 };
        r.frame(keys);
    }
    assert!(r.checked > 30, "the layout was checked {} times", r.checked);
}
