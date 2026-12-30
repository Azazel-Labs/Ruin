//! What the page does: up and down go from mark to mark, digits type one, + and − change how much it counts, and left and
//! right pick the grade you want. The panel says what you need on whatever has no mark yet.
use crate::page::*;
use crate::paint::{SCREEN, strips};
use alloc::string::String;
use alloc::vec::Vec;
use ruin_small::{Area, Page};

/// Each mark's row, number, weight and bar.
const ROWS_OF_MARKS: [(usize, usize, usize, [usize; 10]); 4] = [
    (
        WORK,
        WORK_MARK,
        WORK_PART,
        [WORK1, WORK2, WORK3, WORK4, WORK5, WORK6, WORK7, WORK8, WORK9, WORK10],
    ),
    (
        QUIZ,
        QUIZ_MARK,
        QUIZ_PART,
        [QUIZ1, QUIZ2, QUIZ3, QUIZ4, QUIZ5, QUIZ6, QUIZ7, QUIZ8, QUIZ9, QUIZ10],
    ),
    (
        HALF,
        HALF_MARK,
        HALF_PART,
        [HALF1, HALF2, HALF3, HALF4, HALF5, HALF6, HALF7, HALF8, HALF9, HALF10],
    ),
    (
        LAST,
        LAST_MARK,
        LAST_PART,
        [LAST1, LAST2, LAST3, LAST4, LAST5, LAST6, LAST7, LAST8, LAST9, LAST10],
    ),
];
/// The final is what's left of 100 % after the others, and at least this much.
const FINAL: usize = 3;
const STEP: u32 = 5;
/// The grades, and the marks they start at.
const GRADES: [(&str, u32); 5] = [("A", 90), ("B", 80), ("C", 70), ("D", 60), ("F", 0)];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Key {
    Up,
    Down,
    Left,
    Right,
    Plus,
    Minus,
    Delete,
    Digit(u8),
}

/// What the panel says.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Answer {
    /// The mark needed on everything that has none yet, which may be more than anybody can get.
    Need(u32),
    /// With all the marks in, what they come to.
    Total(u32),
}

pub struct App {
    page: Page<Ui>,
    marks: [Option<u32>; 4],
    parts: [u32; 4],
    row: usize,
    /// The place of the grade you want in [`GRADES`].
    goal: usize,
    /// Whether the next digit goes on with the mark there, or starts another.
    typing: bool,
    /// The parts of the screen to draw again.
    stale: Vec<Area>,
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

/// The answer to these marks, each with how much it counts, for a grade that starts at `goal`.
pub fn answer(marks: [Option<u32>; 4], parts: [u32; 4], goal: u32) -> Answer {
    let both = || marks.into_iter().zip(parts);
    // In hundredths of a mark.
    let have: u32 = both().map(|(mark, part)| mark.unwrap_or(0) * part).sum();
    let open: u32 = both().filter(|(mark, _)| mark.is_none()).map(|(_, part)| part).sum();
    if open == 0 {
        return Answer::Total((have + 50) / 100);
    }
    // What's rounded up at the end is enough.
    Answer::Need((goal * 100).saturating_sub(have + 50).div_ceil(open))
}

impl App {
    pub fn new() -> App {
        let mut page = Page::new();
        page.focus = WORK;
        page.layout();
        let mut stale = Vec::with_capacity(16);
        stale.push(SCREEN);
        let mut app = App {
            page,
            marks: [None; 4],
            parts: [20, 20, 25, 35],
            row: 0,
            goal: 1,
            typing: false,
            stale,
            layouts: 1,
        };
        app.show();
        app
    }

    /// Whether laying out only what changed gave what laying out everything does: for tests.
    pub fn layout_is_fresh(&mut self) -> bool {
        let kept = self.page.areas.clone();
        self.page.forget();
        self.page.layout();
        kept == self.page.areas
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
        self.redraw(self.page.area(node));
        self.page.set_text(node, String::from(text));
        self.page.layout();
        self.layouts += 1;
    }

    fn go(&mut self, row: usize) {
        self.redraw(self.page.area(ROWS_OF_MARKS[self.row].0));
        self.row = row;
        self.typing = false;
        self.page.focus = ROWS_OF_MARKS[row].0;
        self.redraw(self.page.area(self.page.focus));
    }

    pub fn press(&mut self, key: Key) {
        let mark = self.marks[self.row];
        match key {
            Key::Up => self.go((self.row + 3) % 4),
            Key::Down => self.go((self.row + 1) % 4),
            // The better grades are on the left, as in the alphabet. Nobody wants an F.
            Key::Left => self.goal = self.goal.saturating_sub(1),
            Key::Right => self.goal = (self.goal + 1).min(GRADES.len() - 2),
            Key::Plus if self.row != FINAL && self.parts[FINAL] > STEP => {
                self.parts[self.row] += STEP;
                self.parts[FINAL] -= STEP;
            }
            Key::Minus if self.row != FINAL && self.parts[self.row] > STEP => {
                self.parts[self.row] -= STEP;
                self.parts[FINAL] += STEP;
            }
            Key::Plus | Key::Minus => {}
            Key::Delete => {
                self.typing = true;
                self.marks[self.row] = mark.map(|m| m / 10).filter(|m| *m > 0);
            }
            Key::Digit(digit) => {
                let before = mark.filter(|_| self.typing).unwrap_or(0);
                // More than 100 starts another.
                let longer = Some(before * 10 + digit as u32).filter(|m| *m <= 100);
                self.marks[self.row] = longer.or(Some(digit as u32));
                self.typing = true;
            }
        }
        self.show();
    }

    /// The marks, and what the panel says: for tests.
    pub fn state(&self) -> ([Option<u32>; 4], [u32; 4], Answer) {
        let said = answer(self.marks, self.parts, GRADES[self.goal].1);
        (self.marks, self.parts, said)
    }

    /// Makes the page say how things are.
    fn show(&mut self) {
        for (i, (_, mark, part, bar)) in ROWS_OF_MARKS.into_iter().enumerate() {
            let mut says = String::new();
            match self.marks[i] {
                Some(m) => number(&mut says, m),
                None => says.push('–'),
            }
            self.set_text(mark, &says);
            let mut says = String::new();
            number(&mut says, self.parts[i]);
            says.push('%');
            self.set_text(part, &says);
            let full = (self.marks[i].unwrap_or(0) as usize + 5) / 10;
            for (n, cell) in bar.into_iter().enumerate() {
                self.set_alt(cell, n < full);
            }
        }
        let open = self.marks.iter().filter(|m| m.is_none()).count();
        let mut says = String::new();
        let (grade, with, on, verdict) = match self.state().2 {
            Answer::Total(total) => {
                number(&mut says, total);
                let grade = GRADES.iter().position(|g| total >= g.1).unwrap_or(GRADES.len() - 1);
                let verdict = if grade <= self.goal { "Got it!" } else { "Done" };
                (grade, "with", "overall", verdict)
            }
            Answer::Need(need) => {
                number(&mut says, need);
                let on = match open {
                    4 => "on each",
                    1 if self.marks[FINAL].is_none() => "on the final",
                    _ => "on the rest",
                };
                let verdict = match need {
                    0 => "Got it!",
                    1..=60 => "Easy",
                    61..=85 => "Doable",
                    86..=100 => "Study!",
                    _ => "Too late",
                };
                (self.goal, "you need", on, verdict)
            }
        };
        let an = matches!(GRADES[grade].0, "A" | "F");
        self.set_text(
            SAYS,
            match (open, an) {
                (0, true) => "That's an",
                (0, false) => "That's a",
                (_, true) => "For an",
                (_, false) => "For a",
            },
        );
        self.set_text(LETTER, GRADES[grade].0);
        self.set_text(WITH, with);
        self.set_text(NUMBER, &says);
        self.set_text(ON, on);
        self.set_text(VERDICT, verdict);
        self.set_alt(VERDICT, matches!(verdict, "Too late" | "Done"));
    }

    /// Draws a part of what changed since the last time, as much as `pixels` has room for, and says where it goes. After
    /// the last there's none.
    pub fn draw(&mut self, pixels: &mut [u16]) -> Option<Area> {
        let Area([l, t, r, b]) = self.stale.pop()?;
        let end = b.min(t + pixels.len() as i32 / (r - l));
        if end < b {
            self.stale.push(Area([l, end, r, b]));
        }
        let part = Area([l, t, r, end]);
        strips(&self.page, part, pixels, &mut |_, _| {});
        Some(part)
    }

    pub fn draw_all(&self, pixels: &mut [u16], mut show: impl FnMut(Area, &[u16])) {
        strips(&self.page, SCREEN, pixels, &mut show);
    }
}

impl Default for App {
    fn default() -> App {
        App::new()
    }
}
