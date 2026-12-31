//! Runs the menu with no Pocket: a script of buttons, how close the screen is to Ruin's own picture of the page, and
//! checks that drawing and laying out only what changed match doing all of it, in each of the three pictures the console
//! takes turns with. `emulator/check.py` compares the emulator's pictures with the ones this leaves in `target/tmp`.
use lantern::app::*;
use lantern::paint::{H, W};
use lantern::script::Script;
use std::io::Write;

struct Run {
    app: App,
    pictures: [Vec<u16>; PICTURES],
    frames: usize,
    checked: u32,
}

impl Run {
    fn new() -> Run {
        Run {
            app: App::new(),
            pictures: std::array::from_fn(|_| vec![0; (W * H) as usize]),
            frames: 0,
            checked: 0,
        }
    }

    /// The picture that this frame drew.
    fn frame(&mut self, held: u32, pushed: u32, which: usize) -> &[u16] {
        let layouts = self.app.layouts;
        self.app.frame(held, pushed);
        self.app.draw(&mut self.pictures[which], which);
        let mut all = vec![0x1234; (W * H) as usize];
        self.app.draw_all(&mut all);
        assert!(
            all == self.pictures[which],
            "frame {}: part of picture {which} is old",
            self.frames
        );
        // Not each time, so that what's kept builds up over a few changes.
        if self.app.layouts != layouts && self.app.layouts.is_multiple_of(5) {
            assert!(
                self.app.layout_is_fresh(),
                "frame {}: the layout isn't what a fresh one is",
                self.frames
            );
            self.checked += 1;
        }
        self.frames += 1;
        &self.pictures[which]
    }
}

fn tmp(name: &str) -> String {
    format!("{}/{name}", env!("CARGO_TARGET_TMPDIR"))
}

/// A picture as a PPM file.
fn ppm(pixels: &[u16]) -> Vec<u8> {
    let mut out = format!("P6 {W} {H} 255\n").into_bytes();
    for p in pixels {
        let (r, g, b) = (p >> 11, p >> 5 & 63, p & 31);
        out.extend([(r * 255 / 31) as u8, (g * 255 / 63) as u8, (b * 255 / 31) as u8]);
    }
    out
}

#[test]
fn the_script_plays() {
    let mut r = Run::new();
    // Every frame's pixels, for the emulator's to be compared with.
    let mut frames = std::fs::File::create(tmp("frames.565")).unwrap();
    for [held, pushed] in Script::new(include_str!("steps.txt").trim()) {
        let which = r.frames % 2;
        let bytes: Vec<u8> = r
            .frame(held, pushed, which)
            .iter()
            .flat_map(|p| p.to_le_bytes())
            .collect();
        frames.write_all(&bytes).unwrap();
    }
    println!("{} frames", r.frames);
    let ([_, t, _, b], [_, top, _, bottom]) = (r.app.focused().0, r.app.view().0);
    assert!(t >= top && b <= bottom, "the focus is out of view");
}

/// Checks the screen is close to Ruin's own picture of the page.
fn compare(name: &str, pixels: &[u16], changes: &[(&str, &str)]) {
    let ruin = ruin_small_bake::picture(include_str!("../page.html"), W as u32, H as u32, changes);
    let ours = ppm(pixels);
    std::fs::write(tmp(&format!("{name}.ppm")), &ours).unwrap();
    std::fs::write(tmp(&format!("{name}-ruin.ppm")), &ruin).unwrap();
    let start = ruin.len() - (W * H * 3) as usize;
    assert_eq!(ours[..start], ruin[..start]);
    let far = |(a, b): (&[u8], &[u8])| a.iter().zip(b).any(|(a, b)| a.abs_diff(*b) > 24);
    let off = ours[start..]
        .chunks(3)
        .zip(ruin[start..].chunks(3))
        .filter(|p| far(*p))
        .count();
    println!("{name}: {off} pixels aren't Ruin's");
    // Each pip and switch that's on is the page's second classes, and those with no id can't be asked for here.
    assert!(off < 3000, "{name}: {off} pixels aren't Ruin's");
}

#[test]
fn it_looks_like_ruins_own() {
    let mut r = Run::new();
    for _ in 0..60 {
        r.frame(0, 0, 0);
    }
    compare("start", &r.pictures[0], &[("focus", "continue")]);
}

#[test]
fn drawing_what_changed_is_drawing_it_all() {
    let mut r = Run::new();
    let mut seed = 1u32;
    let (mut held, mut which) = (0, 0);
    for _ in 0..8_000 {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let n = seed >> 12;
        let was = held;
        if n.is_multiple_of(6) {
            held = [0, UP, DOWN, DOWN, LEFT, RIGHT, A, L, R, SELECT, 0][(n / 6 % 11) as usize];
        }
        // The console may draw in either of the two that aren't on the screen.
        which = (which + 1 + (n >> 8 & 1) as usize) % PICTURES;
        r.app.took(n % 20_000);
        r.frame(held, held & !was, which);
    }
    assert!(r.checked > 30, "the layout was checked {} times", r.checked);
}

#[test]
fn select_shows_the_longest_frame_but_its_own() {
    let mut r = Run::new();
    for [held, pushed] in Script::new("s...d...") {
        r.frame(held, pushed, 0);
        r.app.took(if pushed == DOWN { 4_560 } else { 1_000 });
    }
    let shown = r.pictures[0].clone();
    // Nothing is left to do, so the number stays.
    for _ in 0..200 {
        r.frame(0, 0, 0);
        r.app.took(99);
    }
    let foot = ((H - 20) * W) as usize;
    assert!(shown[foot..] == r.pictures[0][foot..]);
    std::fs::write(tmp("longest.ppm"), ppm(&r.pictures[0])).unwrap();
}
