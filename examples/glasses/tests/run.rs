//! Uses the guide with no glasses: every constellation and its star, with a picture of each in `target/tmp`, how close the
//! words are to Ruin's own, how much of the screen is lit, and a check that drawing only what changed matches drawing it all.
use stargazer::app::{App, Hand};
use stargazer::paint::{H, W};
use stargazer::sky::SKY;

const PAIR: &str = if cfg!(feature = "g2") { "g2" } else { "ray-ban" };

struct Run {
    app: App,
    now: f64,
}

impl Run {
    fn new() -> Run {
        Run {
            app: App::new(),
            now: 0.0,
        }
    }

    fn frame(&mut self) {
        self.app.frame(self.now);
        self.now += 33.0;
        let shown = self.app.pixels().to_vec();
        self.app.draw_all();
        let off = shown.iter().zip(self.app.pixels()).position(|(a, b)| a != b);
        let off = off.map(|i| (i as i32 / 4 % W, i as i32 / 4 / W));
        assert!(
            off.is_none(),
            "stale at {off:?}, {} ms in: {}",
            self.now,
            self.app.says()
        );
    }

    fn settle(&mut self) {
        let from = self.now;
        while self.app.is_moving() {
            self.frame();
            assert!(self.now - from < 3000.0, "it never comes to rest");
        }
    }

    fn save(&self, name: &str) {
        let mut out = format!("P6 {W} {H} 255\n").into_bytes();
        out.extend(self.app.pixels().chunks(4).flat_map(|p| &p[..3]));
        std::fs::write(format!("{}/{PAIR}-{name}.ppm", env!("CARGO_TARGET_TMPDIR")), out).unwrap();
    }
}

#[test]
fn every_constellation_and_its_star() {
    let mut run = Run::new();
    for (i, of) in SKY.iter().enumerate() {
        for looking in [false, true] {
            if looking {
                assert!(run.app.hand(Hand::Look));
            }
            run.settle();
            assert!(run.app.layout_is_fresh(), "the layout isn't what a fresh one is");
            let name = if looking { of.star_name } else { of.name };
            let text = if looking { of.star_text } else { of.text };
            assert!(
                run.app.says().starts_with(&format!("{name}. {text}")),
                "{}",
                run.app.says()
            );
            assert!(
                run.app.has_its_letters(),
                "{name} has a letter that data-also doesn't list"
            );
            run.save(&format!("{i}-{}", name.to_lowercase().replace(' ', "-")));
            // A screen that lights everything hides what's behind it.
            let light: u64 = run
                .app
                .pixels()
                .chunks(4)
                .flat_map(|p| &p[..3])
                .map(|v| *v as u64)
                .sum();
            let light = light as f64 / (W * H * 3 * 255) as f64;
            println!("{name}: {:.1}% of the light there could be", light * 100.0);
            assert!((0.005..0.08).contains(&light), "{name} lights {light} of the screen");
            words_match(&run.app, name, text, i, looking);
        }
        assert!(run.app.hand(Hand::Next));
    }
    // Round again, and back the way it came.
    run.settle();
    assert!(run.app.says().starts_with("Orion."));
    run.app.hand(Hand::Before);
    assert!(run.app.says().starts_with("Scorpius."));
    // Back leaves the star, and then it's for the glasses.
    run.app.hand(Hand::Look);
    assert!(run.app.hand(Hand::Back) && !run.app.hand(Hand::Back));
}

/// The words are close to Ruin's own picture of the page. It has no stars.
fn words_match(app: &App, name: &str, text: &str, which: usize, looking: bool) {
    let says = app.says();
    let hint = says.strip_prefix(&format!("{name}. {text} ")).unwrap();
    let dot = format!("dot{}", which + 1);
    let changes = [("alt", dot.as_str()), ("name", name), ("text", text), ("hint", hint)];
    let ruin = ruin_small_bake::picture(include_str!("../page.html"), W as u32, H as u32, &changes);
    let which = format!("{}/{PAIR}-{which}-{looking}-ruin.ppm", env!("CARGO_TARGET_TMPDIR"));
    std::fs::write(which, &ruin).unwrap();
    let ruin = &ruin[ruin.len() - (W * H * 3) as usize..];
    let words = |i: usize| {
        if W == H {
            i / W as usize >= 380
        } else {
            i % W as usize >= 288
        }
    };
    let far = |(a, b): (&[u8], &[u8])| a.iter().zip(b).any(|(a, b)| a.abs_diff(*b) > 100);
    let off = app
        .pixels()
        .chunks(4)
        .zip(ruin.chunks(3))
        .enumerate()
        .filter(|(i, p)| words(*i) && far(*p))
        .count();
    // Large letters are on whole pixels here, so the name's are up to a pixel or two from Ruin's.
    println!("{name}, looking {looking}: {off} pixels aren't Ruin's");
    assert!(off < 3000, "{name}: {off} pixels aren't Ruin's");
}

/// It draws nothing while nobody does anything.
#[test]
fn rests() {
    let mut run = Run::new();
    run.settle();
    assert!((0..60).all(|i| run.app.frame(run.now + i as f64 * 33.0).is_empty()));
}

/// Anything at all, at any time, to look for a part of the screen left stale.
#[test]
fn drawing_what_changed_is_drawing_it_all() {
    let mut run = Run::new();
    let mut seed = 1u32;
    for _ in 0..600 {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        match seed >> 24 {
            0..20 => _ = run.app.hand(Hand::Next),
            20..30 => _ = run.app.hand(Hand::Before),
            30..60 => _ = run.app.hand(Hand::Look),
            60..80 => _ = run.app.hand(Hand::Back),
            _ => {}
        }
        run.frame();
    }
}

/// A screen put together from the pictures as they're sent is the screen, in 16 levels of light.
#[cfg(feature = "g2")]
#[test]
fn the_pictures_make_the_screen() {
    use stargazer::pictures::{COUNT, Pictures, area};
    let mut run = Run::new();
    let mut sent = Pictures::default();
    let mut glasses = vec![0u8; (W * H) as usize];
    let mut counts = Vec::new();
    for hand in [
        None,
        Some(Hand::Next),
        Some(Hand::Look),
        Some(Hand::Back),
        Some(Hand::Before),
    ] {
        if let Some(hand) = hand {
            run.app.hand(hand);
        }
        run.settle();
        let mut count = 0;
        while let Some((i, pixels)) = sent.next(run.app.pixels()) {
            count += 1;
            let [l, t, r, _] = area(i).0;
            assert_eq!(pixels.len(), 288 * 144 / 2);
            for (n, two) in pixels.iter().enumerate() {
                let (x, y) = (l + n as i32 * 2 % (r - l), t + n as i32 * 2 / (r - l));
                glasses[(y * W + x) as usize] = two >> 4;
                glasses[(y * W + x) as usize + 1] = two & 15;
            }
        }
        counts.push(count);
        for (shown, p) in glasses.iter().zip(run.app.pixels().chunks(4)) {
            let gray = 0.2126 * p[0] as f32 + 0.7152 * p[1] as f32 + 0.0722 * p[2] as f32;
            // As light, which is what the levels are.
            let light = (gray / 255.0).powf(2.2) * 15.0;
            assert!((*shown as f32 - light).abs() < 0.6, "{shown} for {light}");
        }
    }
    // The first time all of them, and then no more than changed.
    assert!(
        counts[0] == COUNT && counts[1..].iter().all(|c| (1..=COUNT).contains(c)),
        "{counts:?}"
    );
    assert!(sent.next(run.app.pixels()).is_none());
    let mut lost = sent;
    lost.lost(2);
    assert_eq!(lost.next(run.app.pixels()).unwrap().0, 2);
}
