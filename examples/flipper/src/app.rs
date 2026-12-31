//! The game: roll five dice, keep the ones you like, and roll the others twice more. Left and right go from die to die,
//! up and down between the dice and the button, and OK keeps a die or presses the button.
use crate::page::*;
use crate::paint::{ALL, Screen, draw};
use alloc::string::String;
use ruin_small::Page;

const DICE: [usize; 5] = [DIE1, DIE2, DIE3, DIE4, DIE5];
const ROLLS: [usize; 3] = [ROLL1, ROLL2, ROLL3];
/// Each die's pips, from its top left.
const PIPS: [[usize; 9]; 5] = [
    [A1, A2, A3, A4, A5, A6, A7, A8, A9],
    [B1, B2, B3, B4, B5, B6, B7, B8, B9],
    [C1, C2, C3, C4, C5, C6, C7, C8, C9],
    [D1, D2, D3, D4, D5, D6, D7, D8, D9],
    [E1, E2, E3, E4, E5, E6, E7, E8, E9],
];
/// Which pips each face shows, the top left one in the lowest bit.
const FACES_OF_DICE: [u16; 7] = [
    0,
    0b000_010_000,
    0b100_000_001,
    0b100_010_001,
    0b101_000_101,
    0b101_010_101,
    0b101_101_101,
];
/// How long the dice tumble, and each face shows meanwhile, in milliseconds.
const TUMBLE: u32 = 640;
const TURN: u32 = 80;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Key {
    Up,
    Down,
    Left,
    Right,
    Ok,
}

pub struct App {
    page: Page<Ui>,
    dice: [u8; 5],
    kept: [bool; 5],
    /// How many rolls are left.
    left: usize,
    best: u32,
    /// Since when they've been tumbling, and which turn of them shows.
    tumbling: Option<(u32, u32)>,
    /// The die that had the focus last.
    die: usize,
    chance: u32,
    stale: bool,
    /// How many times the page has been laid out.
    pub layouts: u32,
}

/// Adds a whole number.
fn number(s: &mut String, n: u32) {
    if n >= 10 {
        number(s, n / 10);
    }
    s.push((b'0' + (n % 10) as u8) as char);
}

/// What five dice are worth.
pub fn hand(dice: [u8; 5]) -> (&'static str, u32) {
    let mut of = [0; 7];
    for d in dice {
        of[d as usize] += 1;
    }
    let alike = of.iter().copied().max().unwrap_or(0);
    let pairs = of.iter().filter(|n| **n == 2).count();
    let straight = of[2..6].iter().all(|n| *n == 1);
    match (alike, pairs) {
        (5, _) => ("Five alike!", 50),
        (4, _) => ("Four alike", 40),
        (3, 1) => ("Full house", 30),
        (3, _) => ("Three alike", 20),
        (_, 2) => ("Two pairs", 10),
        (2, _) => ("Pair", 5),
        _ if straight => ("Straight", 35),
        _ => ("Nothing", 0),
    }
}

impl App {
    /// `chance` is what the dice fall by: the same number, the same falls.
    pub fn new(chance: u32) -> App {
        let mut page = Page::new();
        page.focus = BUTTON;
        for roll in ROLLS {
            page.alt[roll] = true;
        }
        let mut app = App {
            page,
            dice: [1, 2, 3, 4, 5],
            kept: [false; 5],
            left: 3,
            best: 0,
            tumbling: None,
            die: 0,
            chance,
            stale: true,
            layouts: 1,
        };
        app.show_dice();
        app.page.layout();
        app
    }

    /// Whether laying out only what changed gave what laying out everything does: for tests.
    pub fn layout_is_fresh(&mut self) -> bool {
        let kept = self.page.areas.clone();
        self.page.forget();
        self.page.layout();
        kept == self.page.areas
    }

    /// Has the dice fall by when something happened too.
    pub fn stir(&mut self, now: u32) {
        self.chance = (self.chance ^ now.wrapping_mul(0x9e37_79b1)).max(1);
    }

    fn fall(&mut self) -> u8 {
        // xorshift: enough for dice.
        self.chance ^= self.chance << 13;
        self.chance ^= self.chance >> 17;
        self.chance ^= self.chance << 5;
        (self.chance >> 8) as u8 % 6 + 1
    }

    /// The dice, and which are kept: for tests.
    pub fn dice(&self) -> ([u8; 5], [bool; 5]) {
        (self.dice, self.kept)
    }

    fn show_dice(&mut self) {
        for (pips, face) in PIPS.iter().zip(self.dice) {
            for (i, pip) in pips.iter().enumerate() {
                self.page.alt[*pip] = FACES_OF_DICE[face as usize] >> i & 1 == 1;
            }
        }
        self.stale = true;
    }

    fn set_text(&mut self, node: usize, text: String) {
        self.page.set_text(node, text);
        self.stale = true;
    }

    fn keep(&mut self, die: usize, kept: bool) {
        self.kept[die] = kept;
        self.page.alt[DICE[die]] = kept;
        // It moves: only the row of dice is laid out again.
        self.page.changed(DICE[die]);
        self.stale = true;
    }

    fn focus(&mut self, node: usize) {
        self.stale |= core::mem::replace(&mut self.page.focus, node) != node;
    }

    fn roll(&mut self, now: u32) {
        if self.left == 0 {
            // Another game.
            self.left = 3;
            for die in 0..5 {
                self.keep(die, false);
            }
        }
        if self.kept == [true; 5] {
            return;
        }
        self.left -= 1;
        for (i, roll) in ROLLS.into_iter().enumerate() {
            self.page.alt[roll] = i < self.left;
        }
        self.set_text(HAND, String::new());
        self.tumbling = Some((now, 0));
        self.turn();
    }

    /// Shows another face of each die that isn't kept.
    fn turn(&mut self) {
        for die in 0..5 {
            if !self.kept[die] {
                let before = self.dice[die];
                while self.dice[die] == before {
                    self.dice[die] = self.fall();
                }
            }
        }
        self.show_dice();
    }

    /// The dice come to rest, on a hand worth this much.
    fn land(&mut self) -> u32 {
        self.tumbling = None;
        let (name, worth) = hand(self.dice);
        let mut says = String::from(name);
        if worth > 0 {
            says.push(' ');
            number(&mut says, worth);
        }
        self.set_text(HAND, says);
        if self.left == 0 {
            self.set_text(SAYS, String::from("Again"));
            if worth > self.best {
                self.best = worth;
                let mut best = String::from("Best ");
                number(&mut best, worth);
                self.set_text(BEST, best);
            }
        } else {
            self.set_text(SAYS, String::from("Roll"));
        }
        worth
    }

    pub fn press(&mut self, now: u32, key: Key) {
        let on_button = self.page.focus == BUTTON;
        match key {
            _ if self.tumbling.is_some() => {}
            Key::Up if on_button => self.focus(DICE[self.die]),
            Key::Down => self.focus(BUTTON),
            Key::Left | Key::Right if !on_button => {
                self.die = (self.die + if key == Key::Left { 4 } else { 1 }) % 5;
                self.focus(DICE[self.die]);
            }
            Key::Ok if on_button => self.roll(now),
            // Between the first roll and the last.
            Key::Ok if self.left == 1 || self.left == 2 => self.keep(self.die, !self.kept[self.die]),
            _ => {}
        }
        self.lay_out();
    }

    /// What goes by the clock, in milliseconds: call it often. When the dice come to rest, it says what they're worth.
    pub fn tick(&mut self, now: u32) -> Option<u32> {
        let (since, turn) = self.tumbling?;
        let gone = now.wrapping_sub(since);
        let mut landed = None;
        // Each turn that's due, so that how often this is called doesn't change how the dice fall.
        let turns = gone.min(TUMBLE) / TURN;
        for _ in turn..turns {
            self.turn();
        }
        self.tumbling = Some((since, turns));
        if gone >= TUMBLE {
            landed = Some(self.land());
        }
        self.lay_out();
        landed
    }

    /// Whether something goes by the clock now. Otherwise only a button changes anything.
    pub fn is_moving(&self) -> bool {
        self.tumbling.is_some()
    }

    fn lay_out(&mut self) {
        if self.stale {
            self.page.layout();
            self.layouts += 1;
        }
    }

    /// Draws the page if something in it changed, and says whether it did.
    pub fn draw(&mut self, screen: &mut Screen) -> bool {
        let stale = core::mem::take(&mut self.stale);
        if stale {
            draw(&self.page, screen, ALL);
        }
        stale
    }
}
