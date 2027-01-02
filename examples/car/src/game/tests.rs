use ruin::document::EdgeInsets;
use ruin::layout::{Rect, Viewport};
use ruin::{Document, Input, Key, Toward, User};

use super::*;

/// Google's sizes for an app a car may take (developer.android.com/docs/quality-guidelines/car-app-quality, UX-1 to
/// UX-3), in dp and sp, which are the page's pixels.
const TOUCH: f32 = 64.0;
const APART: f32 = 24.0;
const TEXT: f32 = 24.0;

/// The screens of Android Studio's car emulators, and what a car's bars cover of them: along the bottom, or down a
/// side as well.
const SCREENS: [(f32, f32); 7] = [
    (1024.0, 768.0),
    (1080.0, 600.0),
    (1408.0, 792.0),
    (800.0, 1280.0),
    (1280.0, 1606.0),
    (3904.0, 1320.0),
    (1920.0, 1080.0),
];
const BARS: [EdgeInsets; 3] = [bars(0.0, 0.0, 0.0), bars(76.0, 96.0, 0.0), bars(48.0, 0.0, 120.0)];

const fn bars(top: f32, bottom: f32, left: f32) -> EdgeInsets {
    EdgeInsets {
        top,
        right: 0.0,
        bottom,
        left,
    }
}

fn page() -> Document {
    let mut doc = super::page();
    doc.set_platform(Some(ruin::document::Platform::Android));
    doc
}

fn view(width: f32, height: f32) -> Viewport {
    Viewport {
        width,
        height,
        auto_height: false,
    }
}

fn press(doc: &mut Document, game: &mut Game, tile: usize) -> bool {
    let node = doc.element_by_id(&format!("t-{tile}")).unwrap();
    doc.focus(User::FIRST, Some(node), ruin::document::FocusFrom::Keyboard);
    for down in [true, false] {
        doc.input(
            User::FIRST,
            Input::Nav {
                key: Key::Enter,
                down,
                shift: false,
            },
        );
    }
    // A frame clears what the last one logged.
    let changed = game.update(doc);
    doc.update(view(1408.0, 792.0));
    changed
}

/// The two tiles that have each picture.
fn pairs(game: &Game) -> Vec<(usize, usize)> {
    (0..TILES)
        .flat_map(|a| (a + 1..TILES).map(move |b| (a, b)))
        .filter(|(a, b)| game.picture(*a) == game.picture(*b))
        .collect()
}

fn text(doc: &Document, game: &Game) -> (u32, Option<u32>, usize) {
    let up = game
        .tiles
        .iter()
        .filter(|t| doc.attr(**t, "class").is_some_and(|c| c.contains("up")));
    (game.state.turns, game.state.best, up.count())
}

#[test]
fn every_screen_a_car_has_gives_it_room() {
    for (w, h) in SCREENS {
        for inset in BARS {
            let mut doc = page();
            Game::new(&mut doc, None, 7);
            doc.set_env_variables(ruin::document::EnvVariables {
                safe_area_inset: inset,
                ..doc.env_variables()
            });
            doc.update(view(w, h));
            let at = format!("{w}x{h} {inset:?}");
            assert!(doc.diagnostics().is_empty(), "{at}: {:?}", doc.diagnostics());

            let mut buttons: Vec<Rect> = (0..TILES)
                .map(|i| doc.element_rect(doc.element_by_id(&format!("t-{i}")).unwrap()).unwrap())
                .collect();
            buttons.push(doc.element_rect(doc.element_by_id("again").unwrap()).unwrap());
            for (i, a) in buttons.iter().enumerate() {
                assert!(a.w >= TOUCH && a.h >= TOUCH, "{at}: {a:?} is small to touch");
                // Clear of the car's bars and the screen's edges, with nothing to scroll to.
                assert!(
                    a.x >= inset.left + APART - 0.01 && a.y >= inset.top + APART - 0.01,
                    "{at}: {a:?}"
                );
                assert!(a.right() <= w - APART + 0.01, "{at}: {a:?}");
                assert!(a.bottom() <= h - inset.bottom - APART + 0.01, "{at}: {a:?}");
                for b in &buttons[i + 1..] {
                    let (x, y) = (
                        (b.x - a.right()).max(a.x - b.right()),
                        (b.y - a.bottom()).max(a.y - b.bottom()),
                    );
                    assert!(x.max(y) >= APART - 0.01, "{at}: {a:?} and {b:?} are close");
                }
            }
            let frame = doc.frame(view(w, h));
            assert!(!frame.layout.texts.is_empty());
            for t in &frame.layout.texts {
                for run in t.content.runs.iter() {
                    assert!(run.size >= TEXT, "{at}: small text in {:?}", t.content.text);
                }
            }
        }
    }
}

#[test]
fn a_board_plays_to_its_end_and_keeps_the_best() {
    let mut doc = page();
    let mut game = Game::new(&mut doc, None, 1);
    doc.update(view(1408.0, 792.0));
    let all = pairs(&game);
    assert_eq!(all.len(), TILES / 2);

    // Two that don't match stay up until the next.
    assert!(press(&mut doc, &mut game, all[0].0));
    assert!(!press(&mut doc, &mut game, all[0].0), "the same one again");
    assert!(press(&mut doc, &mut game, all[1].0));
    assert_eq!(text(&doc, &game), (1, None, 2));
    for (a, b) in &all {
        assert!(press(&mut doc, &mut game, *a));
        assert!(press(&mut doc, &mut game, *b));
    }
    assert_eq!(text(&doc, &game), (7, Some(7), TILES));
    assert!(!press(&mut doc, &mut game, 3), "it's found");

    // It opens as it was.
    let mut again = page();
    let kept = game.kept();
    let game = Game::new(&mut again, Some(&kept), 99);
    assert_eq!(text(&again, &game), (7, Some(7), TILES));
    assert_eq!(game.kept(), kept);
}

#[test]
fn what_isnt_a_board_is_dealt_afresh() {
    let good = State::dealt(3, Some(8));
    assert_eq!(State::read(&good.kept()), Some(good.clone()));
    for bad in ["", "1 2 3\n\n\n0\n", &good.kept().replace("11", "10"), "x\n\n\n0\n"] {
        assert_eq!(State::read(bad), None, "{bad:?}");
    }
}

/// The knob: turned, it goes from one to the next; pushed to a side, to what's there; pressed, it turns a tile over.
#[test]
fn a_knob_reaches_every_tile() {
    let mut doc = page();
    let mut game = Game::new(&mut doc, None, 5);
    doc.update(view(1408.0, 792.0));
    let mut seen = Vec::new();
    for _ in 0..=TILES {
        seen.extend(doc.focus_next(User::FIRST, Toward::Next));
    }
    let every: Vec<_> = game.again.into_iter().chain(game.tiles.iter().copied()).collect();
    assert_eq!(seen, every);
    let nudge = |doc: &mut Document, key| {
        doc.input(
            User::FIRST,
            Input::Nav {
                key,
                down: true,
                shift: false,
            },
        );
        doc.input(
            User::FIRST,
            Input::Nav {
                key,
                down: false,
                shift: false,
            },
        );
        doc.focused(User::FIRST)
    };
    assert_eq!(nudge(&mut doc, Key::Up), Some(game.tiles[7]));
    assert_eq!(nudge(&mut doc, Key::Left), Some(game.tiles[6]));
    nudge(&mut doc, Key::Enter);
    assert!(game.update(&mut doc));
    assert_eq!(game.state.up, [6]);
}
