//! The game library's shelf, driven as a user would: swiped, clicked and stepped through with keys.

use ruin::{Button, Document, FocusFrom, Input, Key, Modifiers, Pointer, User, Viewport};

use crate::samples::{self, App};

const GAMES: [&str; 7] = ["emberfall", "tide", "starfold", "pines", "drift", "frost", "sandsea"];
const STEP: f32 = 180.0;

struct Page {
    doc: Document,
    app: Box<dyn App>,
    time: f64,
    view: Viewport,
}

impl Page {
    fn new(width: f32, height: f32) -> Page {
        let name = "library.html";
        let html = samples::SAMPLES.iter().find(|(n, _)| *n == name).unwrap().1;
        let mut doc = samples::document(name, html);
        assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
        let app = samples::app(name, &mut doc).expect("the library's app");
        let view = Viewport {
            width,
            height,
            auto_height: false,
        };
        let mut page = Page {
            doc,
            app,
            time: 1.0,
            view,
        };
        page.frame();
        page
    }

    /// Runs a frame as the playground does: the app, then the update.
    fn frame(&mut self) {
        self.time += 1.0 / 60.0;
        self.doc.set_time(self.time);
        self.app.frame(&mut self.doc, self.time);
        self.doc.update(self.view);
    }

    fn settle(&mut self) {
        for _ in 0..240 {
            self.frame();
        }
    }

    fn at(&self) -> f32 {
        self.doc.scroll_offset(self.doc.element_by_id("shelf").unwrap()).0
    }

    fn picked(&self) -> &'static str {
        let checked = |g: &&&str| {
            let cover = self.doc.element_by_id(g).unwrap();
            self.doc
                .tree()
                .descendants(cover)
                .any(|n| self.doc.checked(n) == Some(true))
        };
        GAMES.iter().find(checked).unwrap()
    }

    /// The shelf at rest on the picked game, `game`, with its details showing.
    fn rests_on(&self, game: &str) {
        let k = GAMES.iter().position(|g| *g == game).unwrap();
        assert_eq!((self.picked(), self.at()), (game, k as f32 * STEP));
    }

    /// The game whose cover is drawn at a point.
    fn cover_at(&self, x: f32, y: f32) -> Option<&'static str> {
        let hit = self.doc.hit_test(x, y)?;
        let over = |g: &&&str| self.doc.tree().is_inside(hit, self.doc.element_by_id(g).unwrap());
        GAMES.iter().find(over).copied()
    }

    /// A finger across the shelf from `x`, by `dx` (and `dy`, as fingers drift) in `frames` frames.
    fn swipe(&mut self, x: f32, dx: f32, dy: f32, frames: u32) {
        let touch = |page: &Page, k: u32| {
            let part = k as f32 / frames as f32;
            Pointer::touch(1, x + dx * part, 190.0 + dy * part).at_time(page.time)
        };
        let (pointer, button) = (touch(self, 0), Button::Primary);
        self.doc.input(User::FIRST, Input::PointerDown { pointer, button });
        for k in 1..=frames {
            self.frame();
            let p = touch(self, k);
            self.doc.input(User::FIRST, Input::PointerMove(p));
        }
        let pointer = touch(self, frames);
        self.doc.input(User::FIRST, Input::PointerUp { pointer, button });
    }

    fn click(&mut self, x: f32, y: f32) {
        let (pointer, button) = (Pointer::mouse(x, y).at_time(self.time), Button::Primary);
        self.doc.input(User::FIRST, Input::PointerMove(pointer));
        self.doc.input(User::FIRST, Input::PointerDown { pointer, button });
        self.doc.input(User::FIRST, Input::PointerUp { pointer, button });
    }
}

#[test]
fn it_opens_on_the_picked_game_in_the_middle() {
    for (w, h) in [(1280.0, 720.0), (390.0, 760.0)] {
        let page = Page::new(w, h);
        page.rests_on("pines");
        assert_eq!(page.cover_at(w / 2.0, 190.0), Some("pines"));
        // Its neighbors are to its sides, in order.
        assert_eq!(page.cover_at(w / 2.0 + 150.0, 190.0), Some("drift"));
        assert_eq!(page.cover_at(w / 2.0 - 150.0, 190.0), Some("starfold"));
    }
}

#[test]
fn a_swipe_carries_on_and_settles_on_a_game() {
    let mut page = Page::new(390.0, 760.0);
    // A flick of less than half a step goes on to the next game.
    page.swipe(250.0, -70.0, 9.0, 6);
    let released = page.at();
    page.frame();
    page.frame();
    assert!(page.at() > released + 5.0, "it carries on");
    page.settle();
    page.rests_on("drift");
    // A long fast one goes past several, to the last.
    page.swipe(330.0, -280.0, -20.0, 6);
    page.settle();
    page.rests_on("sandsea");
    // Dragged back slowly and held, it goes to the nearest; the game picked follows the finger.
    page.swipe(60.0, 200.0, 12.0, 60);
    assert_eq!(page.picked(), "frost");
    for _ in 0..12 {
        page.frame();
    }
    page.settle();
    page.rests_on("frost");
    // Down the page from the shelf, it stays.
    page.swipe(200.0, 14.0, -120.0, 8);
    page.settle();
    page.rests_on("frost");
}

#[test]
fn a_click_a_tap_and_the_keys_send_the_shelf_to_a_game() {
    let mut page = Page::new(1280.0, 720.0);
    page.click(640.0 + 330.0 * 0.8, 190.0);
    page.frame();
    assert_eq!(page.picked(), "frost");
    assert!(page.at() < 4.0 * STEP, "it glides there");
    for _ in 0..60 {
        page.frame();
        assert_eq!(page.picked(), "frost", "and picks nothing it passes");
    }
    page.rests_on("frost");
    // The arrow keys, from the picked game.
    let radio = {
        let cover = page.doc.element_by_id("frost").unwrap();
        let mut all = page.doc.tree().descendants(cover);
        all.find(|&n| page.doc.checked(n).is_some()).unwrap()
    };
    page.doc.focus(User::FIRST, Some(radio), FocusFrom::Keyboard);
    for _ in 0..3 {
        page.doc.key_down(User::FIRST, Key::Left, Modifiers::NONE);
        page.frame();
    }
    page.settle();
    page.rests_on("starfold");
    // Swiped on, they go on from there.
    page.swipe(700.0, -100.0, 5.0, 12);
    page.settle();
    page.rests_on("pines");
    page.doc.key_down(User::FIRST, Key::Right, Modifiers::NONE);
    page.settle();
    page.rests_on("drift");
    // A finger that stops it on the way picks the game it's let go by.
    page.doc.key_down(User::FIRST, Key::Home, Modifiers::NONE);
    page.click(640.0 - 430.0 * 0.75, 190.0);
    for _ in 0..8 {
        page.frame();
    }
    page.swipe(640.0, 0.0, 0.0, 10);
    page.settle();
    let k = (page.at() / STEP).round() as usize;
    page.rests_on(GAMES[k]);
}
