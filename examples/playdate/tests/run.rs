//! Runs the menu with no Playdate: a scripted crank and D-pad, a picture of each step in `target/tmp`, and a check that
//! drawing and laying out only what changed match doing all of it. `stand_in.py` compares the game with the pictures.
use menu::app::*;
use menu::paint::{H, STRIDE, Screen, W};

struct Run {
    app: App,
    screen: Box<Screen>,
    frames: u32,
    checked: u32,
}

impl Run {
    fn frame(&mut self, held: u32, pushed: u32, crank: f32) {
        let layouts = self.app.layouts;
        self.app.input(held, pushed, crank);
        let before = self.screen.clone();
        let (top, bottom) = self.app.draw(&mut self.screen).unwrap_or((0, 0));
        self.frames += 1;
        let mut all: Box<Screen> = Box::new([0x55; STRIDE * H as usize]);
        self.app.draw_all(&mut all);
        for y in 0..H as usize {
            let row = y * STRIDE..y * STRIDE + W as usize / 8;
            assert!(
                all[row.clone()] == self.screen[row.clone()],
                "frame {}: row {y} is stale",
                self.frames
            );
            let marked = (top..bottom).contains(&(y as i32));
            assert!(
                marked || before[row.clone()] == self.screen[row],
                "frame {}: row {y} isn't marked",
                self.frames
            );
        }
        // Not each time, so that what's kept builds up over a few changes.
        if self.app.layouts != layouts && self.app.layouts.is_multiple_of(5) {
            assert!(
                self.app.layout_is_fresh(),
                "frame {}: the layout isn't what a fresh one is",
                self.frames
            );
            self.checked += 1;
        }
        let (scroll, most) = self.app.scrolled();
        assert!((0..=most).contains(&scroll));
    }

    fn press(&mut self, button: u32) {
        self.frame(button, button, 0.0);
        self.rest();
    }

    /// Waits for the list to stop, and checks the focused row is in view.
    fn rest(&mut self) {
        for _ in 0..30 {
            self.frame(0, 0, 0.0);
        }
        let (view, row) = (self.app.view().0, self.app.focused().0);
        assert!(
            row[1] >= view[1] && row[3] <= view[3],
            "the focused row is out of view: {row:?} in {view:?}"
        );
    }

    fn save(&self, name: &str) {
        // In this kind of file 1 is black.
        let flip = if self.app.inverted() { 0 } else { 0xff };
        let mut out = format!("P4 {W} {H}\n").into_bytes();
        for row in self.screen.chunks(STRIDE) {
            out.extend(row[..W as usize / 8].iter().map(|b| b ^ flip));
        }
        std::fs::write(format!("{}/{name}.pbm", env!("CARGO_TARGET_TMPDIR")), out).unwrap();
    }
}

#[test]
fn drawing_what_changed_is_drawing_it_all() {
    let mut r = Run {
        app: App::new(),
        screen: Box::new([0; STRIDE * H as usize]),
        frames: 0,
        checked: 0,
    };
    r.frame(0, 0, 0.0);
    r.save("1-start");
    for _ in 0..20 {
        r.frame(0, 0, 6.0);
    }
    r.rest();
    r.save("2-cranked");
    for _ in 0..60 {
        r.frame(0, 0, 9.0);
    }
    r.rest();
    assert_eq!(r.app.scrolled().0, r.app.scrolled().1, "the crank reaches the end");
    r.save("3-end");
    r.press(UP);
    r.press(LEFT);
    r.press(LEFT);
    r.save("4-music");
    for _ in 0..12 {
        r.press(UP);
    }
    assert_eq!(r.app.scrolled().0, 0, "the D-pad reaches the start");
    for _ in 0..3 {
        r.press(DOWN);
    }
    r.press(RIGHT);
    r.save("5-hard");
    // Anything at all, to look for a part of the screen left stale.
    let mut seed = 1u32;
    for _ in 0..20_000 {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let n = seed >> 16;
        let button = if n.is_multiple_of(5) { 1 << (n / 5 % 6) } else { 0 };
        let crank = if n % 7 < 2 { (n % 91) as f32 - 45.0 } else { 0.0 };
        r.frame(button, button, crank);
        if n.is_multiple_of(11) {
            r.app.took(n as f32 / 1e6);
        }
    }
    assert!(r.checked > 100, "the layout was checked {} times", r.checked);
}
