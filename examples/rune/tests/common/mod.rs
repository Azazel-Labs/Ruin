//! Low Tide in a page without a window.
#![allow(dead_code, reason = "each test file uses some of it")]

use ruin::Document;
use ruin::Role;
use ruin::test::Page;
use ruin_rune::game::{self, Game};
use ruin_rune::ui::Ui;
use rune::Value;

pub struct Player {
    pub page: Page,
    pub ui: Ui,
    pub game: Value,
}

impl Player {
    pub fn new() -> Player {
        Player::with(concat!(env!("CARGO_MANIFEST_DIR"), "/ui/main.rnx"))
    }

    pub fn with(main: impl Into<std::path::PathBuf>) -> Player {
        let main = main.into();
        let page = main.with_file_name("page.html");
        let mut doc = if page.is_file() {
            Document::open(page).unwrap()
        } else {
            Document::from_html("page.html", "<div id='ui'></div><pre id='problems' hidden></pre>")
        };
        let game = rune::to_value(Game::new(7)).unwrap();
        let ui = Ui::open(&mut doc, main, game.clone(), game::types);
        let page = Page::from_document(doc).with_size(1100.0, 720.0);
        let mut player = Player { page, ui, game };
        player.step();
        player
    }

    /// Gives the page's events to the UI and shows what came of it, as a frame does.
    pub fn step(&mut self) {
        let events = self.page.take_events();
        let doc = self.page.document_mut();
        self.ui.handle(doc, &events);
        self.ui.build(doc);
        self.page.settle();
    }

    /// [`Player::step`], when nothing should go wrong: in the page neither, such as a property that Ruin doesn't know.
    pub fn follow(&mut self) {
        self.step();
        assert_eq!(self.ui.problems(), "");
    }

    pub fn click(&mut self, button: &str) {
        let node = self.page.get(Role::Button, button);
        self.page.click(node);
        self.follow();
    }

    pub fn type_text(&mut self, text: &str) {
        for (i, line) in text.split('\n').enumerate() {
            if i > 0 {
                self.page.press("Enter");
                self.follow();
            }
            self.page.type_text(line);
            self.follow();
        }
    }

    /// Lets the game's clock run, in frames.
    pub fn wait(&mut self, seconds: f64) {
        for _ in 0..(seconds * 10.0) as usize {
            if self.game.borrow_mut::<Game>().unwrap().tick(0.1) {
                self.ui.refresh();
            }
            self.page.advance(0.1);
            self.follow();
        }
    }

    pub fn has(&self, text: &str) -> bool {
        self.page.snapshot().contains(text)
    }
}
