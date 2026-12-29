use crate::controls::{Controls, Trouble};
use crate::film::{self, Cue, Film, SCENES, SIZE};
use crate::layout::{Layout, Safe};
use crate::words::LANGS;
use crate::{sound, voice};

/// Every scene opens with nothing to complain of, from the files packed with it.
#[test]
fn every_scene_opens_cleanly() {
    for (i, (name, ..)) in SCENES.iter().enumerate() {
        let doc = film::open(i, 0);
        let mut wrong = doc.diagnostics();
        wrong.extend(doc.current().unwrap().diagnostics.iter().cloned());
        assert!(wrong.is_empty(), "{name}:\n{}", doc.render_diagnostics(&wrong));
    }
}

/// The emoji scene's text is drawn with the font packed for it: its face is yellow.
#[test]
fn a_scene_brings_its_own_font() {
    let scene = SCENES.iter().position(|s| s.0 == "14-emoji").unwrap();
    let mut film = Film::new();
    film.draw(film::start(scene) + 4.0, 0.5, &mut Vec::new());
    let yellow = |p: &&[u8]| p[0] > 230 && (150..235).contains(&p[1]) && p[2] < 90;
    let face = film.image().pixels.chunks(4).filter(yellow).count();
    assert!(face > 500, "{face} pixels of a face");
}

/// The Arabic word put together in the lettering scene is one stroke where its letters join: each reaches under the next,
/// past the box it's drawn in.
#[test]
fn arabic_letters_join() {
    let scene = SCENES.iter().position(|s| s.0 == "4-letters").unwrap();
    let mut film = Film::new();
    film.draw(film::start(scene) + 19.6, 3.0, &mut Vec::new());
    // Where beh meets ain, and ain lam, from a little over the line they stand on to near the stroke's top.
    for join in [594.2f32, 646.1] {
        for y in 276 * 3..284 * 3 {
            for x in (join * 3.0) as u32 - 4..=(join * 3.0) as u32 + 4 {
                let pixel = film.image().pixel(x, y);
                assert!(pixel[0] < 60, "a gap at {x}, {y}: {pixel:?}");
            }
        }
    }
}

/// How many of a picture's values aren't as they are in `fresh`, by more than rounding, and where the first is.
fn differ(picture: &ruin::Image, fresh: &ruin::Image) -> (usize, Option<(u32, u32)>) {
    let mut wrong = (picture.pixels.iter().zip(&fresh.pixels).enumerate()).filter(|(_, (a, b))| a.abs_diff(**b) > 2);
    let first = wrong
        .next()
        .map(|(i, _)| (i as u32 / 4 % fresh.width, i as u32 / 4 / fresh.width));
    (wrong.count() + usize::from(first.is_some()), first)
}

/// A moment gone to, forward or back, or played up to, looks as it does in a film opened there.
#[test]
fn a_moment_looks_the_same_however_it_was_reached() {
    let (mut film, mut wrong) = (Film::new(), String::new());
    for (i, (name, seconds, _)) in SCENES.iter().enumerate() {
        let start = film::start(i);
        for share in [0.7, 0.35, 0.9] {
            let time = start + seconds * share;
            film.draw(time, 1.0, &mut Vec::new());
            let mut played = Film::new();
            for step in 0..=12 {
                played.draw(start + seconds * share * f64::from(step) / 12.0, 1.0, &mut Vec::new());
            }
            let mut fresh = Film::new();
            fresh.draw(time, 1.0, &mut Vec::new());
            for (how, reached) in [("gone to", &film), ("played to", &played)] {
                if let (n, Some(at)) = differ(reached.image(), fresh.image()) {
                    wrong += &format!("{name} {how} {:.2} s: {n} values, first at {at:?}\n", seconds * share);
                }
            }
        }
    }
    assert!(wrong.is_empty(), "not as in a film opened there:\n{wrong}");
}

/// The animations that start in the whole film, each with its scene, played at `fps` frames a second.
fn animations_played(fps: u32) -> Vec<(usize, String)> {
    let (mut film, mut names) = (Film::new(), Vec::new());
    for frame in 0..(film::length() * f64::from(fps)) as u32 {
        let mut cues = Vec::new();
        film.draw(f64::from(frame) / f64::from(fps), 0.05, &mut cues);
        names.extend(cues.into_iter().filter_map(|c| match c {
            Cue::Animation(scene, _, name) => Some((scene, name)),
            Cue::Moment(..) => None,
        }));
    }
    names
}

/// `sounds.txt` names sounds, scenes and animations that there are.
#[test]
fn every_cue_is_in_the_film() {
    assert!(sound::read(include_str!("sounds.txt")).unwrap() > 0);
    let played = animations_played(20);
    for (scene, name) in sound::animations() {
        let there = played.iter().any(|p| p.1 == name && scene.is_none_or(|s| s == p.0));
        assert!(
            there,
            "no animation is named {name} in {}",
            scene.map_or("the film", |s| SCENES[s].0)
        );
    }
    assert!(sound::read("nowhere 1 pop").is_err());
    assert!(sound::read("0-button 1 nothing").is_err());
    assert!(sound::read("0-button @slide 2-1 pop").is_err());
}

/// A scene's own rule for an animation is heard instead of the film's, and only while it says.
#[test]
fn a_scene_has_sounds_of_its_own() {
    let mut sounds = sound::Sounds::read("@step step\n1-hatch @step 2-3 tick 0.5\n2-family @step none").unwrap();
    let mut heard = |scene, at| {
        let plays = sounds.of(&[Cue::Animation(scene, at, "step".into())]);
        plays.iter().map(|p| sound::SOUNDS[p.sound].0).collect::<Vec<_>>()
    };
    let scene = |name| SCENES.iter().position(|s| s.0 == name).unwrap();
    assert_eq!(heard(scene("0-button"), 1.0), ["step"]);
    assert_eq!(heard(scene("1-hatch"), 1.0), [""; 0]);
    assert_eq!(heard(scene("1-hatch"), 2.5), ["tick"]);
    assert_eq!(heard(scene("2-family"), 2.5), [""; 0]);
}

#[test]
fn sounds_are_short_and_dont_clip() {
    for (name, make) in sound::SOUNDS {
        let samples = make();
        let loudest = samples.iter().fold(0.0f32, |m, s| m.max(s.abs()));
        assert!(samples.len() < sound::RATE as usize * 3 / 2, "{name} is too long");
        assert!((0.08..0.999).contains(&loudest), "{name} peaks at {loudest}");
    }
}

/// The middle of the element `id` of the controls would do, but its page is the player's own: these are where the bar
/// has them, in a player 1280 by 720.
const PLAY: (f32, f32) = (46.0, 683.0);

fn tap(c: &mut Controls, (x, y): (f32, f32)) {
    c.pointer_down(false, 1, x, y);
    c.pointer_up(false, 1, x, y);
    c.draw(SIZE, 1.0);
}

#[test]
fn the_controls_play_pause_and_seek() {
    let mut c = Controls::new(true);
    c.lay_out(SIZE);
    c.draw(SIZE, 1.0);
    assert!(!c.film_shows());
    c.advance(1.0);
    assert_eq!(c.state.time, 0.0, "the film waits to be started");
    // The cover's button is under its middle.
    let start = c.middle("start");
    tap(&mut c, start);
    assert!(c.film_shows() && c.state.playing);
    c.advance(0.25);
    assert_eq!(c.state.time, 0.25);
    c.pointer_moved(false, 1, 600.0, 300.0);
    c.draw(SIZE, 1.0);
    let play = c.middle("play");
    assert!(
        (play.0 - PLAY.0).abs() < 8.0 && (play.1 - PLAY.1).abs() < 12.0,
        "{play:?}"
    );
    tap(&mut c, play);
    assert!(!c.state.playing);
    // Dragging along the track moves the film with it, and it stays paused.
    let seek = c.middle("seek");
    c.pointer_down(false, 1, seek.0, seek.1);
    assert!((c.state.time - film::length() / 2.0).abs() < 0.5, "{}", c.state.time);
    c.pointer_moved(false, 1, 5000.0, seek.1);
    c.pointer_up(false, 1, 5000.0, seek.1);
    assert!(c.film_shows() && c.state.time > film::length() - 0.5);
    // At the end the cover is back, and plays it again.
    c.play_pause();
    c.advance(1.0);
    c.draw(SIZE, 1.0);
    assert!(!c.film_shows() && !c.state.playing);
    let start = c.middle("start");
    tap(&mut c, start);
    assert_eq!((c.state.time, c.state.playing), (0.0, true));
}

/// A finger's first tap brings the bar back, and pauses nothing.
#[test]
fn a_tap_wakes_the_bar() {
    let mut c = Controls::new(false);
    c.lay_out((740.0, 360.0));
    c.draw((740.0, 360.0), 2.0);
    c.pointer_down(true, 6, 100.0, 40.0);
    c.pointer_up(true, 6, 100.0, 40.0);
    assert!(c.state.playing, "a tap on the cover starts the film");
    c.advance(4.0);
    c.draw((740.0, 360.0), 2.0);
    for playing in [true, false] {
        c.pointer_down(true, 7, 300.0, 150.0);
        c.pointer_up(true, 7, 300.0, 150.0);
        c.pointer_left(true, 7);
        assert_eq!(c.state.playing, playing);
        c.advance(1.0);
    }
}

/// The subtitles make way for the bar, and come back down.
#[test]
fn the_subtitles_stay_clear_of_the_bar() {
    let mut c = Controls::new(true);
    c.lay_out(SIZE);
    c.play_pause();
    assert_eq!(c.captions(), Some(78));
    let mut film = Film::new();
    // "This is a button." is being said.
    film.draw(4.5, 1.0, &mut Vec::new());
    let low = film.image().clone();
    film.set_captions(c.captions());
    film.draw(4.5, 1.0, &mut Vec::new());
    assert!(differ(film.image(), &low).0 > 0);
    c.advance(4.0);
    assert_eq!(c.captions(), Some(film::LOW));
    film.set_captions(c.captions());
    film.draw(4.5, 1.0, &mut Vec::new());
    assert_eq!(differ(film.image(), &low), (0, None));
    // In a squarer window there's room for the bar under the film.
    c.lay_out((1000.0, 900.0));
    c.play_pause();
    assert_eq!(c.captions(), Some(film::LOW));
    // On a phone held upright they're in the panel.
    c.lay_out((390.0, 760.0));
    assert_eq!(c.captions(), None);
    c.lay_out(SIZE);
    assert!(c.captions().is_some());
    c.key("c");
    assert_eq!(c.captions(), None);
}

/// The logo in the film's corner makes way for the bar as well, and for a phone's round corner.
#[test]
fn the_logo_stays_clear_of_the_bar() {
    let mut c = Controls::new(true);
    c.lay_out(SIZE);
    c.play_pause();
    assert_eq!(c.corner(), (0, 48));
    // With the subtitles off too.
    c.key("c");
    assert_eq!((c.captions(), c.corner()), (None, (0, 48)));
    c.advance(4.0);
    assert_eq!(c.corner(), (0, 0));
    let safe = Safe {
        right: 59.0,
        ..Safe::default()
    };
    c.lay_out_within((932.0, 430.0), safe);
    assert_eq!(c.corner(), (49, 0));
    // Upright, the bar is in the panel.
    c.lay_out((390.0, 760.0));
    c.play_pause();
    assert_eq!(c.corner(), (0, 0));
}

/// What's said to be drawn again is all that changed: the page copies nothing else to its canvas.
#[test]
fn what_changed_is_drawn_again() {
    let mut c = Controls::new(true);
    let mut canvas = ruin::Image::default();
    let mut show = |c: &mut Controls, what: &str| {
        for _ in 0..3 {
            c.advance(1.0 / 60.0);
            let drawn = c.draw(SIZE, 1.0);
            let image = c.image();
            if canvas.width != image.width {
                canvas = image.clone();
            }
            for (x, y, w, h) in drawn {
                for row in y..y + h {
                    let (from, to) = (
                        ((row * image.width + x) * 4) as usize,
                        ((row * image.width + x + w) * 4) as usize,
                    );
                    canvas.pixels[from..to].copy_from_slice(&image.pixels[from..to]);
                }
            }
            assert_eq!(differ(&canvas, image), (0, None), "{what}");
        }
        canvas.pixel(100, 100)[3]
    };
    c.lay_out(SIZE);
    assert_eq!(show(&mut c, "the cover"), 255);
    c.play_pause();
    assert_eq!(show(&mut c, "started"), 0, "the cover is away");
    c.pointer_moved(false, 1, 600.0, 300.0);
    assert_eq!(show(&mut c, "moved"), 0);
    c.play_pause();
    assert_eq!(show(&mut c, "paused"), 0);
    c.seek(100.0);
    assert_eq!(show(&mut c, "sought"), 0);
}

/// The film stands still for what isn't here, says so once that takes a moment, and goes on from there.
#[test]
fn the_film_waits_and_says_why() {
    let mut c = Controls::new(true);
    c.lay_out((1280.0, 720.0));
    c.seek(100.0);
    c.state.playing = true;
    let mut frame = |waits: bool, trouble: Trouble| {
        c.wait(waits, trouble);
        c.advance(0.1);
        c.draw((1280.0, 720.0), 1.0);
        ((c.state.time * 10.0).round() as u32, c.shows("wait"), c.why())
    };
    assert_eq!(frame(false, Trouble::None), (1001, false, None));
    for _ in 0..3 {
        assert_eq!(frame(true, Trouble::None), (1001, false, None));
    }
    frame(true, Trouble::None);
    assert_eq!(frame(true, Trouble::None), (1001, true, Some("Loading the film")));
    let lost = frame(true, Trouble::Connection);
    assert_eq!(lost, (1001, true, Some("Waiting for the connection")));
    assert_eq!(frame(false, Trouble::None), (1002, false, None));
    let complaints = c.complaints();
    assert!(complaints.is_empty(), "{complaints}");
}

/// The narrator says one line at a time, all of them in the film, and each is an MP3.
#[test]
fn the_narrator_says_a_line_at_a_time() {
    let lines = voice::lines();
    for (i, line) in lines.iter().enumerate() {
        assert!(
            line.at >= 0.0 && line.at + line.seconds <= film::length(),
            "line {i} is outside of the film"
        );
        assert_eq!(voice::from(&lines, line.at + line.seconds / 2.0), i);
        assert!(voice::under(&lines, line.at - 0.1) && voice::under(&lines, line.at));
        // An MP3 starts with its tags, or with eleven set bits.
        assert!(
            line.mp3
                .get()
                .is_none_or(|mp3| mp3.starts_with(b"ID3") || mp3[0] == 0xff),
            "line {i} isn't an MP3"
        );
    }
    for pair in lines.windows(2) {
        assert!(
            pair[0].at + pair[0].seconds <= pair[1].at,
            "two lines at {}",
            pair[1].at
        );
    }
}

/// The film reaches the edges of a phone on its side, and takes the whole width of one held upright, under what covers
/// its top.
#[test]
fn the_film_uses_the_whole_screen() {
    let phone = Safe {
        top: 78.0,
        right: 47.0,
        bottom: 21.0,
        left: 47.0,
    };
    for size in [(844.0, 390.0), (844.0, 340.0), (932.0, 430.0), (1280.0, 720.0)] {
        let film = Layout::of(size, phone);
        assert!(film.width > size.0 - 1.5 && film.left < 1.0, "{size:?}: {film:?}");
        assert!((film.height, film.top, film.panel) == (size.1, 0.0, false), "{film:?}");
        // The stage itself stays clear of the camera.
        assert!(size == SIZE || film.room * film.fit() > 47.0, "{size:?}: {film:?}");
    }
    let film = Layout::of((390.0, 844.0), Safe { top: 59.0, ..phone });
    assert_eq!((film.left, film.top, film.width, film.panel), (0.0, 59.0, 390.0, true));
    // A window that's a little too tall has the film in its middle.
    let film = Layout::of((1280.0, 800.0), Safe::default());
    assert_eq!((film.top, film.height, film.panel), (40.0, 720.0, false));
}

/// Under the film, the panel has the words and the film's parts, and a press on one goes there.
#[test]
fn the_panel_goes_to_a_step() {
    let mut c = Controls::new(false);
    let size = (390.0, 760.0);
    c.lay_out(size);
    c.draw(size, 1.0);
    c.play_pause();
    c.draw(size, 1.0);
    assert_eq!(film::parts().count(), film::STEPS + 2);
    for (i, scene) in film::parts().enumerate() {
        let (x, y) = c.middle(&format!("step-{i}"));
        c.pointer_down(true, 3, x, y);
        c.pointer_up(true, 3, x, y);
        assert_eq!((c.state.time, c.state.playing), (film::start(scene), true));
        c.advance(6.0);
        c.draw(size, 1.0);
    }
    // The bar stays, so a tap on the film pauses it at once, and one beside the steps does nothing.
    c.advance(9.0);
    for (y, playing) in [(300.0, true), (100.0, false), (300.0, false)] {
        c.pointer_down(true, 3, 200.0, y);
        c.pointer_up(true, 3, 200.0, y);
        assert_eq!(c.state.playing, playing);
    }
    // The words show, over the steps.
    c.seek(4.5);
    c.draw(size, 1.0);
    let ink = |c: &Controls| {
        (240..500)
            .flat_map(|y| (0..390).map(move |x| (x, y)))
            .filter(|&(x, y)| c.image().pixel(x, y)[0] < 60)
            .count()
    };
    assert!(ink(&c) > 500, "{} pixels of words", ink(&c));
    c.key("c");
    c.draw(size, 1.0);
    assert_eq!(ink(&c), 0, "without subtitles there are none");
    assert_eq!(film::words(0.0, 0), "");
    assert_eq!(film::words(4.5, 0), "This is a button.");
    assert!((0..SCENES.len()).all(|i| film::backdrop(film::start(i)).starts_with('#')));
    assert_eq!(film::backdrop(film::length()), "#f3ede2", "the last card's own");
}

/// The menu puts the film in another language, by press and by key, and a press beside it only closes it.
#[test]
fn the_menu_changes_the_language() {
    if LANGS.len() == 1 {
        return;
    }
    let mut c = Controls::new(false);
    c.lay_out(SIZE);
    c.draw(SIZE, 1.0);
    let french = LANGS.iter().position(|l| l.0 == "fr").unwrap();
    let press = |c: &mut Controls, id: &str| {
        let at = c.middle(id);
        tap(c, at);
    };
    // On the cover.
    press(&mut c, "cover-language");
    press(&mut c, &format!("language-{french}"));
    assert_eq!((c.lang(), c.film_shows()), (french, false));
    assert_eq!(film::words(4.5, c.lang()), "Voici un bouton.");
    // Over the film, which goes on.
    c.play_pause();
    c.draw(SIZE, 1.0);
    press(&mut c, "language");
    c.advance(60.0);
    tap(&mut c, (200.0, 200.0));
    assert!(c.state.playing, "a press beside the menu pauses nothing");
    tap(&mut c, (200.0, 200.0));
    assert!(!c.state.playing, "and the next one does");
    for (keys, lang) in [
        (&["l", "Home", "ArrowLeft", "Enter"][..], french - 1),
        (&["l", "ArrowRight", "Escape"], french - 1),
        (
            &["l", "ArrowUp", "ArrowUp", "ArrowUp", "ArrowUp", "ArrowDown", " "],
            french - 1,
        ),
    ] {
        for key in keys {
            c.key(key);
            c.draw(SIZE, 1.0);
        }
        assert_eq!(c.lang(), lang, "{keys:?}");
        c.draw(SIZE, 1.0);
    }
}

/// In every language the controls have nothing to complain of, and their words fit: on the steps' buttons, in the menu,
/// and the film's name on the cover.
#[test]
fn the_controls_fit_in_every_language() {
    for (lang, (code, _)) in LANGS.iter().enumerate() {
        for size in [(360.0, 700.0), (932.0, 430.0), (640.0, 360.0)] {
            let mut c = Controls::new(true);
            c.set_lang(lang);
            c.lay_out(size);
            c.draw(size, 1.0);
            let what = format!("{code} at {size:?}");
            assert_eq!(c.complaints(), "", "{what}");
            c.fits("name", "cover", 4.0, &what);
            c.fits("about", "cover", 4.0, &what);
            c.fits("start-text", "start", 6.0, &what);
            c.play_pause();
            c.draw(size, 1.0);
            if size.1 > size.0 {
                for i in 0..film::parts().count() {
                    if i < film::STEPS {
                        c.fits(&format!("step-number-{i}"), &format!("step-{i}"), 4.0, &what);
                    }
                    c.fits(&format!("step-name-{i}"), &format!("step-{i}"), 4.0, &what);
                }
            }
            c.key("l");
            c.draw(size, 1.0);
            c.fits("languages", "stage", 2.0, &what);
        }
    }
}

/// A scene opened again in another language makes no sound of what's behind it, and looks as it does in a fresh film.
#[test]
fn another_language_goes_on_from_the_same_moment() {
    let last = LANGS.len() - 1;
    let time = film::start(8) + 9.0;
    let (mut film, mut cues) = (Film::new(), Vec::new());
    film.draw(time, 0.5, &mut cues);
    film.set_lang(last);
    film.draw(time + 0.03, 0.5, &mut cues);
    assert!(cues.is_empty() || last == 0, "{cues:?}");
    let mut fresh = Film::new();
    fresh.set_lang(last);
    fresh.draw(time + 0.03, 0.5, &mut Vec::new());
    assert_eq!(differ(film.image(), fresh.image()), (0, None));
}

/// `room.css` changes animations and elements that its scenes still have, and only the picture around the stage.
#[test]
fn a_wider_screen_shows_more_of_the_same_scenes() {
    let shared = include_str!("../../film.css");
    for part in include_str!("room.css").split("/* == ").skip(1) {
        let (name, css) = part.split_once(" == ").unwrap();
        let scene = SCENES.iter().find(|s| s.0 == name).map_or(shared, |s| s.2);
        for frames in css.split("@keyframes ").skip(1) {
            let frames = frames.split_once(' ').unwrap().0;
            assert!(
                scene.contains(&format!("@keyframes {frames} ")),
                "{name} has no {frames}"
            );
        }
        for line in css.lines().filter(|l| l.starts_with('.')) {
            let class = &line[..line[1..].find([' ', ':', ',']).unwrap() + 1];
            assert!(scene.contains(class) || shared.contains(class), "{name} has no {class}");
        }
    }
    let (mut film, mut wide) = (Film::new(), Film::new());
    wide.set_room(300.0);
    // The logo is in the screen's own corner, which is looked at first.
    film.draw(4.5, 0.5, &mut Vec::new());
    wide.draw(4.5, 0.5, &mut Vec::new());
    // How many pixels are as dark as its outline.
    let logo = |film: &Film, right: u32| {
        let image = film.image();
        let at = |x, y| image.pixel(image.width - right - 70 + x, image.height - 42 + y);
        (0..24 * 56).filter(|i| at(i % 56, i / 56)[0] < 60).count()
    };
    assert!(logo(&film, 0) > 50 && logo(&wide, 0) > 50);
    assert_eq!(logo(&wide, 150), 0);
    // For the rest it's put back in the stage's.
    wide.set_corner((300, 0));
    for time in [4.5, 60.0, 120.0] {
        film.draw(time, 0.5, &mut Vec::new());
        wide.draw(time, 0.5, &mut Vec::new());
        let (film, wide) = (film.image(), wide.image());
        assert_eq!((film.width, wide.width, wide.height), (640, 940, film.height));
        let mut other = 0;
        for y in 0..film.height {
            for x in 0..film.width {
                let (a, b) = (film.pixel(x, y), wide.pixel(x + 150, y));
                other += usize::from((0..3).any(|i| a[i].abs_diff(b[i]) > 24));
            }
        }
        assert!(other < 200, "{other} pixels of the stage differ at {time} s");
    }
}
