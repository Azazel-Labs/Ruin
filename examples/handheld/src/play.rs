//! The games built in, each on a board of squares that are elements of one page.

mod bricks;
mod fifteen;
mod lamps;
mod merge;
mod snake;

use std::path::{Path, PathBuf};

use ruin::{Document, NodeId, PadButton};

use crate::menu::{add, say};
use crate::show::{App, show};

/// What a square shows: its class, and its text.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Square {
    class: String,
    text: String,
}

/// A game on a board of squares.
pub trait Game: Send + 'static {
    fn size(&self) -> (usize, usize);
    fn press(&mut self, button: PadButton);
    fn release(&mut self, _button: PadButton) {}
    /// `seconds` passed, in a game that doesn't wait for the player.
    fn pass(&mut self, _seconds: f64) {}
    fn runs(&self) -> bool {
        false
    }
    fn square(&self, x: usize, y: usize) -> Square;
    fn score(&self) -> u32;
    /// What there's to say once it's over.
    fn over(&self) -> Option<&'static str>;
    fn again(&mut self);
}

/// Plays the game called `name`, with its best score kept in `home`.
pub fn run(name: &str, home: &Path) -> Result<(), String> {
    let seed = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(1, |d| d.as_nanos() as u64);
    let (doc, table) = table(name, home, seed)?;
    show(name, doc, table).map(drop)
}

/// The game called `name` and its page.
pub fn table(name: &str, home: &Path, seed: u64) -> Result<(Document, Table), String> {
    let game: Box<dyn Game> = match name {
        "snake" => Box::new(snake::Snake::new(seed)),
        "bricks" => Box::new(bricks::Bricks::new(seed)),
        "fifteen" => Box::new(fifteen::Fifteen::new(seed)),
        "merge" => Box::new(merge::Merge::new(seed)),
        "lamps" => Box::new(lamps::Lamps::new(seed)),
        _ => return Err(format!("there's no game called \"{name}\" built in")),
    };
    let doc = Document::from_html("play.html", include_str!("../play.html"));
    let table = Table {
        name: name.to_owned(),
        file: home.join(format!("handheld.{name}")),
        game,
        squares: Vec::new(),
        shown: Vec::new(),
        best: 0,
        over: false,
        done: false,
    };
    Ok((doc, table))
}

/// Splitmix64: enough chance for a game.
pub struct Chance(u64);

impl Chance {
    /// A number below `n`.
    pub fn below(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) % n as u64) as usize
    }
}

/// A game and the page it's on.
pub struct Table {
    name: String,
    file: PathBuf,
    game: Box<dyn Game>,
    squares: Vec<NodeId>,
    /// What each square shows now: only what's different is changed.
    shown: Vec<Square>,
    best: u32,
    over: bool,
    done: bool,
}

impl Table {
    fn show(&mut self, doc: &mut Document) {
        let (w, _) = self.game.size();
        for (i, (&node, shown)) in self.squares.iter().zip(&mut self.shown).enumerate() {
            let now = self.game.square(i % w, i / w);
            if now.class != shown.class {
                doc.set_attr(node, "class", Some(&format!("cell {}", now.class)));
            }
            if now.text != shown.text {
                match doc.tree().children(node).next() {
                    Some(_) => _ = doc.set_text(node, &now.text),
                    None => _ = doc.create_text(node, None, &now.text),
                }
            }
            *shown = now;
        }
        say(doc, "score", &self.game.score().to_string());
    }

    fn end(&mut self, doc: &mut Document) {
        let over = self.game.over();
        if over.is_some() == self.over {
            return;
        }
        self.over = over.is_some();
        if let Some(over) = over {
            say(doc, "said", over);
            if self.game.score() > self.best {
                self.best = self.game.score();
                if let Err(e) = std::fs::write(&self.file, self.best.to_string()) {
                    eprintln!("can't keep the score: {e}");
                }
            }
            self.say_best(doc);
        }
        if let Some(panel) = doc.element_by_id("over") {
            doc.set_class(panel, "open", self.over);
        }
    }

    fn say_best(&self, doc: &mut Document) {
        if self.best > 0 {
            say(doc, "best", &format!("Best {}", self.best));
        }
    }
}

impl App for Table {
    fn start(&mut self, doc: &mut Document) {
        let kept = std::fs::read_to_string(&self.file).ok();
        self.best = kept.and_then(|k| k.trim().parse().ok()).unwrap_or(0);
        self.say_best(doc);
        if let Some(body) = doc.body() {
            doc.set_class(body, &self.name, true);
        }
        let (w, h) = self.game.size();
        if let Some(board) = doc.element_by_id("board") {
            let grid = format!("grid-template: repeat({h}, 1fr) / repeat({w}, 1fr)");
            doc.set_attr(board, "style", Some(&grid));
            let squares = (0..w * h).filter_map(|_| add(doc, board, "<div class=\"cell\"></div>"));
            self.squares = squares.collect();
        }
        self.shown = vec![Square::default(); self.squares.len()];
        self.show(doc);
    }

    fn press(&mut self, doc: &mut Document, button: PadButton) -> bool {
        match button {
            PadButton::East | PadButton::Start => self.done = true,
            PadButton::South if self.over => self.game.again(),
            _ if self.over => {}
            button => self.game.press(button),
        }
        self.show(doc);
        true
    }

    fn release(&mut self, button: PadButton) {
        self.game.release(button);
    }

    fn frame(&mut self, doc: &mut Document, seconds: f64) -> bool {
        if self.game.runs() {
            // After a pause of the whole machine's, the game isn't to catch up.
            self.game.pass(seconds.min(0.25));
            self.show(doc);
        }
        self.end(doc);
        !self.done
    }

    fn is_running(&self) -> bool {
        self.game.runs()
    }
}

/// The square next to (`x`, `y`) in the direction of a button of the d-pad.
fn toward(button: PadButton) -> Option<(isize, isize)> {
    match button {
        PadButton::Up => Some((0, -1)),
        PadButton::Down => Some((0, 1)),
        PadButton::Left => Some((-1, 0)),
        PadButton::Right => Some((1, 0)),
        _ => None,
    }
}
