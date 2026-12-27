//! The table: the arrows go from element to element, and typing a number goes to that one.
use crate::page::*;
use crate::paint::{ALL, Screen, draw};
use alloc::string::String;
use ruin_small::Page;

/// A line for each element: its symbol, name, mass and kind.
const ELEMENTS: &str = include_str!("elements.txt");

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Key {
    Up,
    Down,
    Left,
    Right,
    Digit(u8),
}

pub struct App {
    pub page: Page<Ui>,
    /// The element shown, from 1.
    pub element: usize,
    /// The number typed so far.
    typed: usize,
    /// What the screen shows: the element drawn last, or 0 before the first.
    drawn: usize,
}

/// An element's symbol, name, mass and kind.
pub fn about(element: usize) -> [&'static str; 4] {
    let line = ELEMENTS.lines().nth(element - 1).unwrap_or_default();
    let mut words = line.split(' ');
    let [symbol, name, mass, kind] = [(); 4].map(|_| words.next().unwrap_or_default());
    let kind = match kind {
        "a" => "Alkali metal",
        "e" => "Alkaline earth metal",
        "t" => "Transition metal",
        "p" => "Metal",
        "m" => "Metalloid",
        "n" => "Nonmetal",
        "h" => "Halogen",
        "g" => "Noble gas",
        "l" => "Lanthanide",
        _ => "Actinide",
    };
    [symbol, name, mass, kind]
}

impl Default for App {
    fn default() -> App {
        App::new()
    }
}

impl App {
    pub fn new() -> App {
        App::starting_from(&[])
    }

    /// Starts with a layout worked out before, or works one out if that's empty.
    pub fn starting_from(places: &[[f32; 4]]) -> App {
        let mut page = Page::new();
        page.focus = CELLS[0];
        if !places.is_empty() {
            page.start_from(places);
        }
        page.layout();
        App {
            page,
            element: 1,
            typed: 0,
            drawn: 0,
        }
    }

    /// Where everything is in what it's in, for a computer to write down for `starting_from`.
    pub fn places(&self) -> &[[f32; 4]] {
        &self.page.local
    }

    /// Whether laying out only what changed gave what laying out everything does: for tests.
    pub fn layout_is_fresh(&mut self) -> bool {
        let kept = self.page.areas.clone();
        self.page.forget();
        self.page.layout();
        kept == self.page.areas
    }

    fn go(&mut self, element: usize) {
        if element == self.element {
            return;
        }
        self.element = element;
        self.page.focus = CELLS[element - 1];
        let [symbol, name, mass, kind] = about(element);
        let mut number = String::new();
        for (over, unit) in [(100, 100), (10, 10), (1, 1)] {
            if element >= over {
                number.push((b'0' + (element / unit % 10) as u8) as char);
            }
        }
        self.page.set_text(NUMBER, number);
        self.page.set_text(SYMBOL, symbol.into());
        self.page.set_text(NAME, name.into());
        self.page.set_text(MASS, mass.into());
        self.page.set_text(KIND, kind.into());
        self.page.layout();
    }

    /// The next element above or below in the same column, if there's one.
    fn beside(&self, up: bool) -> Option<usize> {
        let place = |element: usize| self.page.area(CELLS[element - 1]).0;
        let [x, y, ..] = place(self.element);
        let far = |element: &usize| {
            let [_, other, ..] = place(*element);
            if up { y - other } else { other - y }
        };
        (1..=CELLS.len())
            .filter(|element| place(*element)[0] == x && far(element) > 0)
            .min_by_key(far)
    }

    pub fn press(&mut self, key: Key) {
        let typed = core::mem::take(&mut self.typed);
        let to = match key {
            Key::Left if self.element == 1 => CELLS.len(),
            Key::Left => self.element - 1,
            Key::Right => self.element % CELLS.len() + 1,
            Key::Up | Key::Down => self.beside(key == Key::Up).unwrap_or(self.element),
            Key::Digit(digit) => {
                let digit = digit as usize;
                // A number that no element has starts another.
                self.typed = Some(typed * 10 + digit).filter(|n| *n <= CELLS.len()).unwrap_or(digit);
                if self.typed == 0 { self.element } else { self.typed }
            }
        };
        self.go(to);
    }

    /// Draws what's changed since the last time, and says whether anything had.
    pub fn draw(&mut self, screen: &mut Screen) -> bool {
        let before = core::mem::replace(&mut self.drawn, self.element);
        if before == self.element {
            return false;
        }
        if before == 0 {
            draw(&self.page, screen, ALL);
            return true;
        }
        for node in [CELLS[before - 1], CELLS[self.element - 1], MIDDLE, FOOT, KIND] {
            let area = self.page.area(node).and(ALL);
            if !area.is_empty() {
                draw(&self.page, screen, area);
            }
        }
        true
    }
}
