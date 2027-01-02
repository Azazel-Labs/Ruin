//! Films the sample for its README, when it's asked to: see there.

mod common;

use std::path::{Path, PathBuf};

use common::Player;
use ruin_rune::game::Game;

const FPS: f64 = 15.0;

struct Film {
    player: Player,
    /// The files it plays from, a copy to make mistakes in.
    ui: PathBuf,
    /// Where the pictures go. What happens without one isn't in the film.
    folder: Option<PathBuf>,
    frames: usize,
}

impl Film {
    fn new(name: &str) -> Film {
        let sample = Path::new(env!("CARGO_MANIFEST_DIR"));
        let folder = sample.join("target/film").join(name);
        let _ = std::fs::remove_dir_all(&folder);
        let ui = folder.join("ui");
        std::fs::create_dir_all(&ui).unwrap();
        for file in std::fs::read_dir(sample.join("ui")).unwrap() {
            let file = file.unwrap().path();
            std::fs::copy(&file, ui.join(file.file_name().unwrap())).unwrap();
        }
        let mut player = Player::with(ui.join("main.rnx"));
        player.page.document_mut().set_system_fonts(true);
        Film {
            player,
            ui,
            folder: Some(folder),
            frames: 0,
        }
    }

    /// The game's hours in a second: those at sea go by faster than anyone would play it.
    fn speed(&mut self, speed: f64) {
        self.player.game.borrow_mut::<Game>().unwrap().speed = speed;
    }

    fn run(&mut self, seconds: f64) {
        for _ in 0..(seconds * FPS) as usize {
            let p = &mut self.player;
            if p.game.borrow_mut::<Game>().unwrap().tick(1.0 / FPS) {
                p.ui.refresh();
            }
            p.page.advance(1.0 / FPS);
            p.step();
            let Some(folder) = &self.folder else { continue };
            let image = p.page.render();
            let mut ppm = format!("P6 {} {} 255\n", image.width, image.height).into_bytes();
            ppm.extend(image.pixels.chunks(4).flat_map(|p| &p[..3]));
            std::fs::write(folder.join(format!("{:04}.ppm", self.frames)), ppm).unwrap();
            self.frames += 1;
        }
    }

    fn click(&mut self, button: &str, then: f64) {
        self.player.click(button);
        self.run(then);
    }

    fn type_slowly(&mut self, text: &str) {
        for c in text.chars() {
            self.player.type_text(&c.to_string());
            self.run(0.14);
        }
    }

    fn save(&mut self, file: &Path, text: &str, then: f64) {
        std::fs::write(file, text).unwrap();
        let later = std::time::SystemTime::now() + std::time::Duration::from_secs(1 + self.frames as u64);
        std::fs::File::options()
            .write(true)
            .open(file)
            .unwrap()
            .set_modified(later)
            .unwrap();
        let p = &mut self.player;
        p.ui.reload_if_changed(p.page.document_mut());
        self.run(then);
    }
}

/// The game, played: nothing goes wrong in it.
#[test]
#[ignore = "it writes the README's pictures"]
fn game() {
    let mut f = Film::new("game");
    f.run(0.8);
    f.type_slowly("Ada");
    f.click("Take the keys", 1.0);
    f.click("Send out", 1.0);
    f.click("Marguerite 8 m, 14 left, 1 h", 0.2);
    f.speed(8.0);
    f.run(2.8);
    f.speed(0.5);
    f.click("Store 2", 1.2);
    f.click("Sell for 36", 1.4);
    f.click("Boatyard", 1.2);
    f.click("Buy a skiff", 0.6);
    f.type_slowly("Petrel");
    f.click("Launch", 1.2);
    f.click("Harbour", 2.0);
    assert_eq!(f.player.ui.problems(), "");
}

/// A mistake in the store's file, saved while it's open, and then what was meant.
#[test]
#[ignore = "it writes the README's pictures"]
fn mistake() {
    let mut f = Film::new("mistake");
    let folder = f.folder.take();
    f.type_slowly("Ada");
    f.click("Take the keys", 0.1);
    f.click("Send out", 0.1);
    f.click("Marguerite 8 m, 14 left, 1 h", 0.2);
    f.speed(8.0);
    f.run(2.8);
    f.speed(0.5);
    f.click("Store 2", 1.0);

    f.folder = folder;
    f.frames = 0;
    let store = f.ui.join("store.rnx");
    let good = std::fs::read_to_string(&store).unwrap();
    let wrong = good.replace("for {f.price}", "for {f.prize}");
    let right = good.replace("In the store", "Up from the deep");
    assert!(wrong != good && right != good);
    f.run(1.2);
    f.save(&store, &wrong, 3.0);
    assert!(f.player.ui.problems().contains("`f` has no `prize`"));
    f.save(&store, &right, 2.4);
    assert_eq!(f.player.ui.problems(), "");
}
