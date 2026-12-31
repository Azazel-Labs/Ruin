//! A night market on the PSP's screen. This part knows nothing of the console, so it's tested on a computer; `game/`
//! connects it to the screen and the buttons.

mod goods;
mod screen;

pub use goods::{Good, STALLS};
pub use ruin::document::PadButton;
pub use screen::{Area, Screen};

use ruin::document::{FocusFrom, Input};
use ruin::{Document, NodeId, User};

/// The console's screen, in pixels.
pub const SIZE: (u32, u32) = (480, 272);
const GOODS: usize = STALLS[0].1.len();

/// The page, and what the player has bought.
pub struct Market {
    pub doc: Document,
    pub screen: Screen,
    coins: u32,
    /// The coins on the screen, which count down to those there are.
    shown: u32,
    bought: [[bool; GOODS]; STALLS.len()],
    stall: usize,
    picked: usize,
    rows: [NodeId; GOODS],
}

impl Default for Market {
    fn default() -> Market {
        Market::new()
    }
}

impl Market {
    pub fn new() -> Market {
        let mut art = String::new();
        for (stall, (_, goods)) in STALLS.iter().enumerate() {
            for (i, good) in goods.iter().enumerate() {
                art += &format!(
                    "<svg class='art' id='art{stall}{i}' viewBox='0 0 48 48'>{}</svg>",
                    good.art
                );
            }
        }
        let doc = Document::from_html("page.html", &include_str!("../page.html").replace("{{art}}", &art));
        let rows = std::array::from_fn(|i| node(&doc, &format!("row{i}")));
        let mut market = Market {
            doc,
            screen: Screen::new(SIZE),
            coins: 200,
            shown: 200,
            bought: Default::default(),
            stall: 0,
            picked: 0,
            rows,
        };
        market.open(0);
        market
    }

    /// A button went down or up. Cross, below, is what accepts here.
    pub fn button(&mut self, button: PadButton, down: bool) {
        match (button, down) {
            (PadButton::South, true) => self.buy(),
            (PadButton::LeftBumper, true) => self.open((self.stall + STALLS.len() - 1) % STALLS.len()),
            (PadButton::RightBumper, true) => self.open((self.stall + 1) % STALLS.len()),
            (PadButton::Up | PadButton::Down, _) => {
                self.doc.input(User::FIRST, Input::Pad { button, down });
                let on = self.doc.focused(User::FIRST);
                if let Some(i) = self.rows.iter().position(|row| on == Some(*row))
                    && i != self.picked
                {
                    self.pick(self.stall, i);
                }
            }
            _ => {}
        }
    }

    /// Lays out and draws what changed, `time` seconds after the start, and says where.
    pub fn update(&mut self, time: f64) -> Vec<Area> {
        if self.shown > self.coins {
            self.shown -= (self.shown - self.coins).div_ceil(8);
            self.say("coins", &self.shown.to_string());
        }
        self.screen.draw(&mut self.doc, time)
    }

    /// Goes to another stall, and to the first of its things.
    fn open(&mut self, stall: usize) {
        for i in 0..STALLS.len() {
            self.class(&format!("tab{i}"), "on", i == stall);
            self.class("body", &format!("at{i}"), i == stall);
        }
        self.pick(stall, 0);
        for (i, good) in STALLS[stall].1.iter().enumerate() {
            self.say(&format!("name{i}"), good.name);
            self.show(i);
        }
        self.doc.focus(User::FIRST, Some(self.rows[0]), FocusFrom::Keyboard);
    }

    fn pick(&mut self, stall: usize, i: usize) {
        let before = format!("art{}{}", self.stall, self.picked);
        self.class(&before, "on", false);
        self.class(&before, "got", false);
        self.class(&format!("art{stall}{i}"), "on", true);
        (self.stall, self.picked) = (stall, i);
        self.say("about", self.picked().about);
        self.show(i);
    }

    fn buy(&mut self) {
        let (i, good) = (self.picked, self.picked());
        if self.bought[self.stall][i] {
            return self.say("says", "It's yours already.");
        }
        if good.price > self.coins {
            return self.say("says", &format!("That's {} coins too many.", good.price - self.coins));
        }
        self.coins -= good.price;
        self.bought[self.stall][i] = true;
        self.class(&format!("art{}{i}", self.stall), "got", true);
        self.say("says", &format!("{}: bought, and wrapped in newspaper.", good.name));
        self.show(i);
    }

    /// Shows what a thing costs, or that it's bought.
    fn show(&mut self, i: usize) {
        let yours = self.bought[self.stall][i];
        self.class(&format!("row{i}"), "yours", yours);
        let price = if yours {
            "Yours".into()
        } else {
            STALLS[self.stall].1[i].price.to_string()
        };
        self.say(&format!("price{i}"), &price);
        if i == self.picked {
            self.class("buy", "done", yours);
        }
    }

    fn say(&mut self, id: &str, text: &str) {
        let node = node(&self.doc, id);
        self.doc.set_text(node, text);
    }

    fn class(&mut self, id: &str, class: &str, on: bool) {
        let node = node(&self.doc, id);
        self.doc.set_class(node, class, on);
    }

    pub fn picked(&self) -> &'static Good {
        &STALLS[self.stall].1[self.picked]
    }

    pub fn coins(&self) -> u32 {
        self.coins
    }
}

fn node(doc: &Document, id: &str) -> NodeId {
    doc.element_by_id(id).unwrap_or_else(|| panic!("no element {id}"))
}
