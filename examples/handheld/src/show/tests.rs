//! The pages with a handheld's buttons, as a player uses them.

use ruin::{PadKind, Viewport};

use super::*;
use crate::library::Library;
use crate::menu::{self, Menu};
use crate::play;

struct Player<A> {
    doc: Document,
    shown: Shown<A>,
    size: (f32, f32),
    on: bool,
}

impl<A: App> Player<A> {
    fn new(mut doc: Document, app: A, size: (f32, f32)) -> Player<A> {
        let mut shown = Shown::new(app, &mut doc);
        shown.hear(&mut doc, Press::Now(Some(PadKind::Switch)));
        let mut player = Player {
            doc,
            shown,
            size,
            on: true,
        };
        player.wait(1.0);
        player
    }

    fn wait(&mut self, seconds: f64) {
        for _ in 0..(seconds * 60.0) as u32 {
            self.doc.set_time(self.doc.time() + 1.0 / 60.0);
            self.on &= self.shown.app.frame(&mut self.doc, 1.0 / 60.0);
            self.doc.update(Viewport {
                width: self.size.0,
                height: self.size.1,
                auto_height: false,
            });
        }
    }

    /// Presses the button in that place on the handheld.
    fn press(&mut self, button: PadButton) {
        self.shown.hear(&mut self.doc, Press::Button(button, true));
        self.wait(0.05);
        self.shown.hear(&mut self.doc, Press::Button(button, false));
        self.wait(0.5);
    }

    /// Keeps the picture in the folder PICTURES names, to look at.
    fn look(&mut self, name: &str) {
        let wrong = self.doc.diagnostics();
        assert!(wrong.is_empty(), "{wrong:#?}");
        let Some(folder) = std::env::var_os("PICTURES") else {
            return;
        };
        let mut painter = crate::fb::Painter::default();
        let damage = self.doc.update(Viewport {
            width: self.size.0,
            height: self.size.1,
            auto_height: false,
        });
        painter.paint(&mut self.doc, damage, 1.0, (self.size.0 as u32, self.size.1 as u32));
        let image = painter.renderer.image();
        let rgb = image.pixels.as_chunks::<4>().0.iter().flat_map(|p| [p[0], p[1], p[2]]);
        let mut ppm = format!("P6\n{} {}\n255\n", image.width, image.height).into_bytes();
        ppm.extend(rgb);
        std::fs::write(std::path::Path::new(&folder).join(format!("{name}.ppm")), ppm).unwrap();
    }

    /// The game with the focus is in the middle of the screen.
    fn is_centered(&self) {
        let game = self
            .doc
            .focused(User::FIRST)
            .and_then(|m| self.doc.element_rect(m))
            .unwrap();
        assert!(
            (game.x + game.w / 2.0 - self.size.0 / 2.0).abs() < 2.0,
            "{game:?} of {}",
            self.size.0
        );
    }

    fn text(&self, id: &str) -> String {
        let node = self.doc.element_by_id(id).unwrap();
        self.doc
            .tree()
            .children(node)
            .filter_map(|n| self.doc.tree().get(n)?.text())
            .collect()
    }
}

#[test]
fn a_game_is_found_and_picked_with_the_buttons() {
    let mut player = Player::new(menu::page(), Menu::new(Library::read(None), ""), (640.0, 480.0));
    assert_eq!(player.text("name"), "Snake");
    player.look("menu");
    player.press(PadButton::Right);
    player.press(PadButton::Right);
    assert_eq!(player.text("name"), "Bricks", "there's nothing past the last");
    player.press(PadButton::RightBumper);
    assert_eq!(player.text("name"), "Merge");
    player.press(PadButton::Right);
    player.look("menu-puzzles");
    assert_eq!(player.text("name"), "Lamps");
    // What says yes on a handheld is the button to the right, which is called A there.
    player.press(PadButton::South);
    assert!(player.on);
    player.press(PadButton::East);
    assert!(!player.on);
    assert_eq!(player.shown.app.picked.as_deref(), Some("lamps"));

    for w in [480.0, 1024.0] {
        let mut again = Player::new(menu::page(), Menu::new(Library::read(None), "merge"), (w, w * 0.7));
        assert_eq!(again.text("name"), "Merge", "it opens where it was");
        again.is_centered();
        again.press(PadButton::Right);
        again.wait(0.5);
        again.is_centered();
    }
}

#[test]
fn the_pages_fit_every_handhelds_screen() {
    for (w, h) in [
        (640.0, 480.0),
        (720.0, 720.0),
        (720.0, 480.0),
        (480.0, 320.0),
        (1024.0, 768.0),
        (854.0, 480.0),
    ] {
        let menu = Menu::new(Library::read(None), "merge");
        let mut player = Player::new(menu::page(), menu, (w, h));
        player.look(&format!("menu-{w}x{h}"));
        let footer = player
            .doc
            .element_by_id("ok")
            .and_then(|ok| player.doc.element_rect(ok))
            .unwrap();
        assert!(
            footer.y + footer.h <= h,
            "the foot of the page is at {footer:?} of {w}x{h}"
        );
        for game in ["snake", "bricks", "merge", "lamps", "fifteen"] {
            let (doc, table) = play::table(game, &std::env::temp_dir().join("no-such-folder"), 5).unwrap();
            let mut player = Player::new(doc, table, (w, h));
            player.look(&format!("{game}-{w}x{h}"));
            let board = player
                .doc
                .element_by_id("board")
                .and_then(|b| player.doc.element_rect(b))
                .unwrap();
            assert!(
                board.x >= 0.0 && board.x + board.w <= w && board.y + board.h <= h,
                "{game}: {board:?} in {w}x{h}"
            );
        }
    }
}

#[test]
fn a_game_ends_and_starts_again() {
    let (doc, table) = play::table("snake", &std::env::temp_dir().join("no-such-folder"), 5).unwrap();
    let mut player = Player::new(doc, table, (640.0, 480.0));
    player.wait(0.2);
    assert_eq!(player.text("score"), "1", "the first bite is straight ahead");
    player.wait(4.0);
    assert!(!player.shown.app.is_running());
    player.look("snake-over");
    player.press(PadButton::East);
    assert!(player.on && player.shown.app.is_running());
    player.press(PadButton::South);
    assert!(!player.on, "the other button goes back");
}
