//! What the timer does: A and B pick a tea, X starts and stops it, and Y gives it half a minute more. The tea sinks in the
//! cup as it steeps.
use crate::page::*;
use crate::paint::{SCREEN, strips};
use alloc::string::String;
use alloc::vec::Vec;
use ruin_small::{Area, Page};

/// The buttons beside the screen, in the order [`App::update`] takes them.
pub const KEYS: [usize; 4] = [A, B, X, Y];
/// Each tea's name, how hot its water is in °C, and how long it steeps in seconds.
const TEAS: [(&str, u32, u32); 5] = [
    ("Sencha", 80, 120),
    ("Oolong", 90, 180),
    ("Assam", 95, 240),
    ("Rooibos", 100, 300),
    ("White", 85, 270),
];
const DOTS: [usize; 5] = [TEA1, TEA2, TEA3, TEA4, TEA5];
const WATER: [usize; 12] = [W1, W2, W3, W4, W5, W6, W7, W8, W9, W10, W11, W12];
const PUFFS: [usize; 3] = [PUFF1, PUFF2, PUFF3];
/// The longest a tea can be given, in seconds, so that the clock has room for it.
const LONGEST: u32 = 9 * 60 + 59;

#[derive(Clone, Copy, PartialEq)]
enum State {
    Ready,
    /// When it began, in milliseconds.
    Steeping(u32),
    /// When it was done.
    Done(u32),
}

pub struct App {
    page: Page<Ui>,
    tea: usize,
    /// How long this one steeps, in seconds.
    long: u32,
    state: State,
    was: [bool; 4],
    /// Until when the note says why a button did nothing.
    why: Option<u32>,
    /// The parts of the screen to draw again.
    stale: Vec<Area>,
    /// How many times the page has been laid out.
    pub layouts: u32,
}

/// Adds a whole number.
pub fn number(s: &mut String, n: u32) {
    if n >= 10 {
        number(s, n / 10);
    }
    s.push((b'0' + (n % 10) as u8) as char);
}

impl App {
    pub fn new() -> App {
        let mut page = Page::new();
        page.layout();
        let mut stale = Vec::with_capacity(16);
        stale.push(SCREEN);
        let mut app = App {
            page,
            tea: 0,
            long: 0,
            state: State::Ready,
            was: [false; 4],
            why: None,
            stale,
            layouts: 1,
        };
        app.pick(0);
        app.show(0);
        app
    }

    /// Whether laying out only what changed gave what laying out everything does: for tests.
    pub fn layout_is_fresh(&mut self) -> bool {
        let kept = self.page.areas.clone();
        self.page.forget();
        self.page.layout();
        kept == self.page.areas
    }

    /// The lights on the display's side: red, green and blue. Amber while it steeps, and a green that blinks when it's
    /// done.
    pub fn light(&self, now: u32) -> [bool; 3] {
        match self.state {
            State::Ready => [false; 3],
            State::Steeping(_) => [true, true, false],
            State::Done(at) => [false, now.wrapping_sub(at) % 1000 < 500, false],
        }
    }

    fn redraw(&mut self, mut area: Area) {
        area = area.and(SCREEN);
        // Areas that touch become one, so nothing is drawn twice.
        while let Some(i) = self.stale.iter().position(|s| !s.and(area).is_empty()) {
            area = area.with(self.stale.swap_remove(i));
        }
        if !area.is_empty() {
            self.stale.push(area);
        }
    }

    /// Gives an element its second set of classes, or takes them away.
    fn set_alt(&mut self, node: usize, on: bool) {
        if core::mem::replace(&mut self.page.alt[node], on) != on {
            self.redraw(self.page.area(node));
        }
    }

    fn set_text(&mut self, node: usize, text: &str) {
        let child = NODES[node].first as usize;
        if self.page.text(child) == text {
            return;
        }
        // Each text that changes is in a box with a size of its own, so nothing else moves.
        self.redraw(self.page.area(child));
        self.page.set_text(node, String::from(text));
        self.page.layout();
        self.layouts += 1;
        self.redraw(self.page.area(child));
    }

    fn pick(&mut self, tea: usize) {
        self.tea = tea;
        self.long = TEAS[tea].2;
        self.set_text(NAME, TEAS[tea].0);
        let mut heat = String::new();
        number(&mut heat, TEAS[tea].1);
        heat.push_str(" °C");
        self.set_text(HEAT, &heat);
        for (i, dot) in DOTS.into_iter().enumerate() {
            self.set_alt(dot, i == tea);
        }
    }

    /// What's happened since the last time: which of [`KEYS`] are down, and the time in milliseconds.
    pub fn update(&mut self, now: u32, down: [bool; 4]) {
        for (i, key) in KEYS.into_iter().enumerate() {
            self.set_alt(key, down[i]);
            if down[i] && !self.was[i] {
                self.press(now, key);
            }
        }
        self.was = down;
        if self.why.is_some_and(|until| now >= until) {
            self.why = None;
        }
        if let State::Steeping(began) = self.state
            && now.wrapping_sub(began) >= self.long * 1000
        {
            self.state = State::Done(now);
            self.why = None;
        }
        self.show(now);
    }

    fn press(&mut self, now: u32, key: usize) {
        let running = matches!(self.state, State::Steeping(_));
        match key {
            A | B if running => self.why = Some(now + 2500),
            A | B => {
                self.state = State::Ready;
                let step = if key == A { TEAS.len() - 1 } else { 1 };
                self.pick((self.tea + step) % TEAS.len());
            }
            X if self.state == State::Ready => self.state = State::Steeping(now),
            X => {
                self.state = State::Ready;
                self.why = None;
                self.long = TEAS[self.tea].2;
            }
            // Not strong enough yet: it goes on from where it was.
            _ => {
                if let State::Done(_) = self.state {
                    self.state = State::Steeping(now.wrapping_sub(self.long * 1000));
                }
                self.long = (self.long + 30).min(LONGEST);
            }
        }
    }

    /// Makes the page say how things are.
    fn show(&mut self, now: u32) {
        let (gone, says, note) = match self.state {
            State::Ready => (0, "Start", "Pour, then press Start."),
            State::Steeping(began) => (now.wrapping_sub(began), "Stop", "Steeping."),
            State::Done(_) => (self.long * 1000, "Done", "Take the leaves out!"),
        };
        let left = self.long - gone / 1000;
        let mut clock = String::new();
        number(&mut clock, left / 60);
        clock.push(':');
        number(&mut clock, left % 60 / 10);
        number(&mut clock, left % 10);
        self.set_text(CLOCK, &clock);
        self.set_text(X_SAYS, says);
        let why = "Stop it to pick another tea.";
        self.set_text(NOTE, if self.why.is_some() { why } else { note });
        // The first of it is there at once.
        let steeped = gone as usize * WATER.len() / (self.long as usize * 1000);
        for (i, water) in WATER.into_iter().enumerate() {
            self.set_alt(water, gone > 0 && i <= steeped);
        }
        // It steams while it's hot, a puff at a time.
        for (i, puff) in PUFFS.into_iter().enumerate() {
            self.set_alt(puff, gone > 0 && (now / 400) as usize % 4 != i);
        }
    }

    /// Draws what changed since the last time, giving each strip of it to the display. `pixels` holds one strip.
    pub fn draw(&mut self, pixels: &mut [u16], mut show: impl FnMut(Area, &[u16])) {
        while let Some((page, area)) = self.next_stale() {
            strips(page, area, pixels, &mut show);
        }
    }

    /// An area that changed since the last time, and the page to draw it from, for a program that draws in its own way.
    pub fn next_stale(&mut self) -> Option<(&Page<Ui>, Area)> {
        self.stale.pop().map(|area| (&self.page, area))
    }

    pub fn draw_all(&self, pixels: &mut [u16], mut show: impl FnMut(Area, &[u16])) {
        strips(&self.page, SCREEN, pixels, &mut show);
    }

    pub fn is_stale(&self) -> bool {
        !self.stale.is_empty()
    }
}

impl Default for App {
    fn default() -> App {
        App::new()
    }
}
