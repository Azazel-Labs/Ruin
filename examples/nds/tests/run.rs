//! Plays the xylophone on the computer that builds it, with no console.
use xylophone::app::{App, BEATS, NOTES};
use xylophone::sound::{PITCHES, RATE, bar};
use xylophone::{HIGH, WIDE};

mod hands;
use hands::{Do, Pictures, steps};

/// Fails where drawing only what changed isn't what drawing everything gives, or laying out again what laying out afresh.
fn check(app: &App, pictures: &Pictures, when: &str) {
    let mut fresh = Pictures::new();
    fresh.draw_all(&app.top, &app.touch);
    for (name, now, all) in [
        ("upper", &pictures.top, &fresh.top),
        ("touch", &pictures.touch, &fresh.touch),
    ] {
        if let Some(i) = (0..all.len()).find(|&i| all[i] != now[i]) {
            panic!("{when}: the {name} screen is stale at {}, {}", i % WIDE, i / WIDE);
        }
    }
}

#[test]
fn drawing_only_what_changed_matches_drawing_it_all() {
    let (mut app, mut pictures) = (App::new(), Pictures::new());
    let (mut seed, mut held, mut stylus, mut layouts, mut struck) = (1u32, 0, None, 0, 0);
    for frame in 0..3_000 {
        pictures.draw(&mut app);
        check(&app, &pictures, &format!("frame {frame}"));
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let n = seed >> 16;
        // Mostly goes on as it was, so that what repeats does.
        if n.is_multiple_of(11) {
            held = [0, 1, 8, 16, 32, 64, 128, 1 | 16, 0][n as usize / 11 % 9];
        }
        if n.is_multiple_of(5) {
            let at = [(n / 5 * 7 % WIDE as u32) as i32, (n / 5 * 3 % HIGH as u32) as i32];
            stylus = if (n / 5).is_multiple_of(3) { None } else { Some(at) };
        }
        let was = app.layouts;
        struck += app.frame(held, stylus).iter().filter(|s| **s).count();
        if app.layouts != was {
            assert!(
                app.top.layout_is_fresh() && app.touch.layout_is_fresh(),
                "frame {frame}: a stale layout"
            );
            layouts += 1;
        }
    }
    assert!(layouts > 12 && struck > 125, "{layouts} layouts, {struck} notes");
}

#[test]
fn the_stylus_puts_notes_in_and_takes_them_out() {
    let mut app = App::new();
    let count = |app: &App| (0..NOTES * BEATS).filter(|i| app.has(i / BEATS, i % BEATS)).count();
    // Everything out, by the last button.
    let wipe = app.middle(3, BEATS);
    app.frame(0, Some(wipe));
    app.frame(0, None);
    assert_eq!(count(&app), 0);
    // Along the top row, the highest note's, in one go.
    let [from, to] = [0, 7].map(|beat| app.middle(0, beat));
    let mut struck = 0;
    for x in from[0]..=to[0] {
        let notes = app.frame(0, Some([x, from[1]]));
        struck += u32::from(notes[NOTES - 1]);
    }
    app.frame(0, None);
    assert_eq!((count(&app), struck), (8, 8));
    assert!((0..BEATS).all(|beat| app.has(NOTES - 1, beat)));
    // Back over half of them takes those out, without a sound.
    for x in (app.middle(0, 4)[0]..=to[0]).rev() {
        assert_eq!(app.frame(0, Some([x, to[1]])), [false; NOTES]);
    }
    assert_eq!(count(&app), 4);
}

#[test]
fn it_does_what_the_steps_say() {
    let (mut app, mut pictures) = (App::new(), Pictures::new());
    for (line, all) in steps("tests/steps.txt", &app) {
        for what in all {
            if let Do::Frame(held, stylus) = what {
                app.frame(held, stylus);
                pictures.draw(&mut app);
            }
        }
        check(&app, &pictures, &line);
    }
    assert!(!app.is_playing());
}

/// Ruin draws the same pages the same way, but for the edges of letters, which it puts anywhere between pixels.
#[test]
fn it_looks_like_ruins_own_picture() {
    let (mut app, mut pictures) = (App::new(), Pictures::new());
    // Without a tune, as the page is.
    let wipe = app.middle(3, BEATS);
    app.frame(0, Some(wipe));
    app.frame(0, None);
    pictures.draw(&mut app);
    for (name, ours) in [("top", &pictures.top), ("touch", &pictures.touch)] {
        let html = std::fs::read_to_string(format!("pages/{name}.html")).unwrap();
        let ppm = ruin_small_bake::picture(&html, WIDE as u32, HIGH as u32, &[]);
        let theirs = &ppm[ppm.len() - ours.len() * 3..];
        let mut off = 0;
        for (a, b) in ours.iter().zip(theirs.as_chunks::<3>().0) {
            let apart = |i: usize| (i32::from(a >> (5 * i) & 31) * 255 / 31 - i32::from(b[i])).abs();
            off += u32::from((0..3).any(|i| apart(i) > 40));
        }
        let part = f64::from(off) / ours.len() as f64;
        assert!(
            part < 0.02,
            "{name}: {:.1}% of the pixels are another color than Ruin's",
            part * 100.0
        );
    }
}

/// How much of a frequency there is in a sound.
fn loud(sound: &[i16], hz: f64) -> f64 {
    let turn = std::f64::consts::TAU * hz / f64::from(RATE);
    let (mut c, mut s) = (0.0, 0.0);
    for (i, v) in sound.iter().enumerate() {
        c += f64::from(*v) * (turn * i as f64).cos();
        s += f64::from(*v) * (turn * i as f64).sin();
    }
    2.0 * f64::hypot(c, s) / sound.len() as f64
}

#[test]
fn each_bar_sounds_its_note_and_dies_away() {
    let hz = PITCHES.map(|p| f64::from(p) / 16.0);
    for note in 0..NOTES {
        let sound = bar(note);
        let most = sound.iter().map(|v| v.unsigned_abs()).max().unwrap();
        assert!((8_000..32_000).contains(&most), "note {note}: {most}");
        let loudest = (0..NOTES)
            .max_by(|a, b| loud(&sound, hz[*a]).total_cmp(&loud(&sound, hz[*b])))
            .unwrap();
        assert_eq!(loudest, note);
        // In tune: it isn't louder a quarter of a half tone to either side.
        let near = [0.985, 1.0, 1.015].map(|by| loud(&sound, hz[note] * by));
        assert!(near[1] > near[0] && near[1] > near[2], "note {note}: {near:?}");
        let quarter = sound.len() / 4;
        let parts: Vec<f64> = sound.chunks(quarter).map(|p| loud(p, hz[note])).collect();
        assert!(parts.windows(2).all(|p| p[1] < p[0] * 0.8), "note {note}: {parts:?}");
        assert!(sound.last().unwrap().abs() < 20);
    }
}
