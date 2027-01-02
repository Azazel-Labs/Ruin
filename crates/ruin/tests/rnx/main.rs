//! `ruin::rnx`, as an app uses it: pages of `.rnx` files, what people do with them, and what's said of a mistake.
//!
//! What compiling does to a file by itself is tested beside it, in `src/rnx/markup/tests.rs`.
#![allow(unused_crate_dependencies, reason = "the package's other tests have them")]

mod boundaries;
mod components;
mod events;
mod hooks;
mod keys;
mod mistakes;
mod portals;
mod refs;
mod reload;
mod styles;
mod templates;
mod time;
mod types;

use std::path::PathBuf;
use std::time::{Duration, SystemTime};

use ruin::rnx::{App, Files, Ui};
use ruin::test::Page;
use ruin::{NodeId, Role};

/// An app in a page without a window, and someone who uses it.
pub struct Player {
    pub page: Page,
    pub ui: Ui,
}

/// An app of one file, `text`.
pub fn app(text: &str) -> App {
    App::new(Files::new("ui/main.rnx", text)).overlay(false)
}

/// [`app`] in a page, with nothing wrong.
#[track_caller]
pub fn play(text: &str) -> Player {
    let p = Player::new(app(text));
    assert_eq!(p.ui.problems(), "");
    p
}

/// What's wrong with [`app`].
pub fn problems_of(text: &str) -> String {
    Player::new(app(text)).ui.problems().to_owned()
}

impl Player {
    pub fn new(app: App) -> Player {
        let (doc, ui) = app.open().unwrap();
        let page = Page::from_document(doc).with_size(800.0, 600.0);
        let mut player = Player { page, ui };
        player.step();
        player
    }

    /// A frame: the page's events go to the UI, and it shows what came of them.
    pub fn step(&mut self) {
        self.page.frame(|doc, events| {
            self.ui.handle(doc, events);
            self.ui.update(doc);
        });
    }

    /// [`Player::step`], when nothing should go wrong.
    #[track_caller]
    pub fn follow(&mut self) {
        self.step();
        assert_eq!(self.ui.problems(), "");
    }

    /// Reads a file that was just saved.
    pub fn reload(&mut self) {
        self.page.frame(|doc, events| {
            self.ui.handle(doc, events);
            self.ui.reload_if_changed(doc);
            self.ui.update(doc);
        });
    }

    #[track_caller]
    pub fn button(&self, name: &str) -> NodeId {
        self.page.get(Role::Button, name)
    }

    #[track_caller]
    pub fn click(&mut self, button: &str) {
        let node = self.button(button);
        self.page.click(node);
        self.follow();
    }

    /// [`Player::click`], and what's wrong after it.
    #[track_caller]
    pub fn click_wrong(&mut self, button: &str) -> String {
        let node = self.button(button);
        self.page.click(node);
        self.step();
        self.ui.problems().to_owned()
    }

    #[track_caller]
    pub fn by_id(&self, id: &str) -> NodeId {
        let node = self.page.document().element_by_id(id);
        node.unwrap_or_else(|| panic!("no `{id}` in\n{}", self.page.snapshot()))
    }

    #[track_caller]
    pub fn type_in(&mut self, id: &str, text: &str) {
        let node = self.by_id(id);
        self.page.click(node);
        self.page.type_text(text);
        self.follow();
    }

    pub fn press(&mut self, key: &str) {
        self.page.press(key);
        self.step();
    }

    pub fn wait(&mut self, seconds: f32) {
        for _ in 0..(seconds * 10.0).round() as usize {
            self.page.advance(0.1);
            self.step();
        }
    }

    pub fn has(&self, text: &str) -> bool {
        self.page.snapshot().contains(text)
    }

    /// The text of what has this id.
    #[track_caller]
    pub fn text(&self, id: &str) -> String {
        let node = self.by_id(id);
        self.page.document().text_content(node)
    }

    #[track_caller]
    pub fn shows(&self, text: &str) {
        assert!(self.has(text), "no `{text}` in\n{}", self.page.snapshot());
    }
}

/// Files of an app on disk, for a test that saves one while it runs.
pub struct Disk {
    folder: PathBuf,
    /// Each save is later than the last, however fast they come.
    saves: u64,
}

impl Disk {
    pub fn new(name: &str, main: &str) -> Disk {
        let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name).join("ui");
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        let mut files = Disk { folder, saves: 0 };
        files.save("main.rnx", main);
        files
    }

    /// With a page that has components of its own, in `components.html`.
    pub fn with_page(name: &str, main: &str, components: &str) -> Disk {
        let mut files = Disk::new(name, main);
        files.save("page.html", PAGE);
        files.save("components.html", components);
        files
    }

    pub fn save(&mut self, name: &str, text: &str) {
        self.saves += 1;
        let path = self.folder.join(name);
        std::fs::write(&path, text).unwrap();
        let file = std::fs::File::options().write(true).open(path).unwrap();
        file.set_modified(SystemTime::now() + Duration::from_secs(self.saves))
            .unwrap();
    }

    pub fn open(&self) -> Player {
        let app = App::new(self.folder.join("main.rnx")).overlay(false);
        let page = self.folder.join("page.html");
        Player::new(if page.is_file() { app.page(page) } else { app })
    }
}

pub const PAGE: &str = r#"<!DOCTYPE html>
<link rel="components" href="components.html">
<body><div id="app"></div></body>
"#;

/// That what's `said` starts at `place` and has `message`.
#[track_caller]
pub fn assert_said(said: &str, place: &str, message: &str) {
    assert!(
        said.starts_with(place) && said.contains(message),
        "expected {place} {message}, got:\n{said}"
    );
}
