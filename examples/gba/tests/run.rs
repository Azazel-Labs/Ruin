//! Runs the menu against a pretend console, with buttons pressed at random.
use menu::app::{App, DOWN, SELECT};
use menu::paint::{H, W};

mod console;
use console::{Console, band};

#[test]
fn the_layout_it_starts_with_is_this_pages() {
    let fresh = App::starting_from(&[]);
    assert!(
        App::new().places() == fresh.places(),
        "src/start.rs is out of date: cargo run --example start > start.rs && mv start.rs src/"
    );
}

#[test]
fn drawing_only_what_changed_matches_drawing_it_all() {
    let (mut app, mut console, mut band) = (App::new(), Console::new(), band());
    let (mut seed, mut held, mut scrolls, mut layouts) = (1u32, 0, 0, 0);
    for frame in 0..20_000 {
        app.draw(&mut band, &mut console);
        console.show(&app, &app.tiles);
        app.shown();
        let mut fresh = Console::new();
        let tiles = app.draw_afresh(&mut band, &mut fresh);
        // It has every color there is, the shared palette's.
        console.colors = fresh.colors;
        fresh.change(&tiles.changes);
        let (now, all) = (console.picture(&app), fresh.picture(&app));
        if let Some(i) = (0..all.len()).find(|&i| all[i] != now[i]) {
            panic!(
                "frame {frame}: the pixel at {}, {} is stale",
                i as i32 % W,
                i as i32 / W
            );
        }
        assert_eq!(console.drawn_while_showing, 0, "frame {frame} drew on the screen");
        assert_eq!(app.tiles.torn, 0, "frame {frame} had nowhere to draw");

        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let n = seed >> 16;
        let before = held;
        // Mostly holds what it held, so that rows repeat; else a button, or none.
        if n.is_multiple_of(9) {
            held = if (n / 9).is_multiple_of(3) {
                0
            } else {
                1 << (n / 27 % 10)
            };
        }
        let (was, scrolled) = (app.layouts, app.scrolled().0);
        app.input(held, held & !before);
        if n.is_multiple_of(13) {
            app.took(n);
        }
        scrolls += u32::from(app.scrolled().0 != scrolled);
        // Not each time, so that what's kept builds up over a few changes.
        if app.layouts != was && app.layouts.is_multiple_of(3) {
            assert!(
                app.layout_is_fresh(),
                "frame {frame}: the layout isn't what a fresh one is"
            );
            layouts += 1;
        }
    }
    assert!(scrolls > 1000 && layouts > 50, "{scrolls} scrolls, {layouts} layouts");
    assert!(app.colors() < 256, "the page needs more colors than the console shows");
}

/// Writing the number lays out the page, which takes longer than a frame has. So it isn't written while anything moves, and
/// the frame that writes it doesn't count.
#[test]
fn select_shows_the_longest_frame_but_its_own() {
    let mut app = App::new();
    let mut play = |held: u32, pushed: u32, frames: u32, ms: u32| {
        for i in 0..frames {
            let layouts = app.layouts;
            app.input(held, if i == 0 { pushed } else { 0 });
            app.took(if app.layouts == layouts { ms } else { 2_200 });
        }
        app.corner().to_string()
    };
    assert_eq!(play(SELECT, SELECT, 2, 31), "Select: speed");
    assert_eq!(play(0, 0, 200, 31), "0.31 ms");
    // Scrolling, it still says what it did. It counts the hint under the list, which is laid out too.
    assert_eq!(play(DOWN, DOWN, 100, 950), "0.31 ms");
    assert_eq!(play(0, 0, 200, 31), "22.00 ms");
    assert_eq!(play(0, 0, 200, 31), "22.00 ms");
}

/// Ruin draws the same page the same way, but for the edges of letters, which it puts anywhere between pixels.
#[test]
fn it_looks_like_ruins_own_picture() {
    let (mut app, mut console, mut band) = (App::new(), Console::new(), band());
    app.draw(&mut band, &mut console);
    console.show(&app, &app.tiles);
    let ours = console.picture(&app);
    let html = include_str!("../page.html");
    let ppm = ruin_small_bake::picture(html, W as u32, H as u32, &[("focus", "continue")]);
    let theirs = &ppm[ppm.len() - ours.len() * 3..];
    let mut off = 0;
    for (a, b) in ours.iter().zip(theirs.as_chunks::<3>().0) {
        let apart = |i: usize| ((a >> (5 * i) & 31) as i32 * 255 / 31 - b[i] as i32).abs();
        off += u32::from((0..3).any(|i| apart(i) > 40));
    }
    if let Some(to) = std::env::var_os("MENU_PICTURE") {
        let rgb = ours
            .iter()
            .flat_map(|c| [0, 5, 10].map(|at| ((c >> at & 31) * 255 / 31) as u8));
        std::fs::write(to, [format!("P6 {W} {H} 255\n").into_bytes(), rgb.collect()].concat()).unwrap();
    }
    let part = f64::from(off) / ours.len() as f64;
    assert!(
        part < 0.04,
        "{:.1}% of the pixels are another color than Ruin's",
        part * 100.0
    );
}
