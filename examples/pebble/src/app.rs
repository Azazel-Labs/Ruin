//! What the screen does: the time and today's numbers, a glass counter and a tea timer, moved through with a finger or
//! the watch's buttons.
use crate::page::*;
use crate::paint::{SCREEN, draw};
use alloc::string::String;
use ruin_small::{Area, NONE, Page};

#[derive(Clone, Copy, PartialEq)]
pub enum Button {
    Up,
    Select,
    Down,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Touch {
    Down,
    Move,
    Up,
}

/// How far a finger goes, in pixels, before it scrolls instead of tapping.
const SLOP: i32 = 8;
const GLASSES: usize = 8;
/// Four minutes, in seconds.
const TEA: u32 = 240;
const CARDS: [usize; 4] = [STEPS, HEART, WATER, TEA_CARD];

pub struct App {
    page: Page<Ui>,
    /// Where the list is scrolling to, when it's on its way somewhere.
    target: Option<i32>,
    /// Pixels a second, in 16ths a frame, after a finger lets go.
    speed: i32,
    finger: Option<Finger>,
    /// Frames until the bar that shows how far the list has scrolled goes away.
    bar: u8,
    pub glasses: usize,
    /// Seconds of tea left, while it brews.
    tea: Option<u32>,
    stale: bool,
    /// Text has changed since the last layout.
    unlaid: bool,
    /// The focused card should scroll into view after the next layout.
    reveal: bool,
}

struct Finger {
    start: i32,
    last: i32,
    scrolled: i32,
    dragging: bool,
}

/// Text of a few letters, written with no memory from the heap.
struct Short([u8; 16], usize);

impl Short {
    fn new() -> Short {
        Short([0; 16], 0)
    }
    fn str(&self) -> &str {
        core::str::from_utf8(&self.0[..self.1]).unwrap_or("")
    }
    /// A number with commas.
    fn number(&mut self, n: u32) {
        if n >= 1000 {
            self.number(n / 1000);
            self.push(b',');
        }
        let (n, all) = (n % 1000, n >= 1000);
        if all || n >= 100 {
            self.push(b'0' + (n / 100) as u8);
        }
        if all || n >= 10 {
            self.push(b'0' + (n / 10 % 10) as u8);
        }
        self.push(b'0' + (n % 10) as u8);
    }
    fn two(&mut self, n: u32) {
        self.push(b'0' + (n / 10 % 10) as u8);
        self.push(b'0' + (n % 10) as u8);
    }
    fn push(&mut self, b: u8) {
        if self.1 < self.0.len() {
            self.0[self.1] = b;
            self.1 += 1;
        }
    }
}

impl App {
    pub fn new(glasses: usize) -> App {
        let mut page = Page::new();
        page.focus = STEPS;
        let mut app = App {
            page,
            target: None,
            speed: 0,
            finger: None,
            bar: 0,
            glasses: glasses.min(GLASSES),
            tea: None,
            stale: true,
            unlaid: true,
            reveal: false,
        };
        app.show_glasses();
        app
    }

    /// Lays the page out again if text has changed, once for all of what did. For after any of what's below. It's the
    /// only part that goes deep, and a watch's app has little stack, so the watch calls it on a bigger one.
    pub fn settle(&mut self) {
        if self.unlaid {
            self.page.layout();
            (self.unlaid, self.stale) = (false, true);
        }
        if core::mem::take(&mut self.reveal) {
            self.reveal_focused();
        }
    }

    fn set_text(&mut self, node: usize, text: &str) {
        if self.page.text(NODES[node].first as usize) != text {
            self.page.set_text(node, String::from(text));
            self.unlaid = true;
        }
    }

    /// Lights the first `n` parts of a bar.
    fn fill(&mut self, bar: usize, n: usize) {
        let (mut part, mut i) = (NODES[bar].first, 0);
        while part != NONE {
            let lit = i < n;
            self.stale |= self.page.alt[part as usize] != lit;
            self.page.alt[part as usize] = lit;
            part = NODES[part as usize].next;
            i += 1;
        }
    }

    /// `wide` gives the hour two digits.
    pub fn time(&mut self, hour: u32, minute: u32, wide: bool, day: &str, date: &str) {
        let mut t = Short::new();
        if wide {
            t.two(hour)
        } else {
            t.number(hour)
        }
        t.push(b':');
        t.two(minute);
        self.set_text(TIME, t.str());
        self.set_text(DAY, day);
        self.set_text(DATE, date);
    }

    /// Today's steps, and the heart's beats a minute or 0 when they aren't known.
    pub fn health(&mut self, steps: u32, bpm: u32) {
        let mut t = Short::new();
        t.number(steps.min(999_999));
        self.set_text(WALKED, t.str());
        self.fill(STEPS_BAR, (steps / 800) as usize);
        self.set_text(GOAL, if steps < 8_000 { "of 8,000" } else { "Goal met" });

        let mut t = Short::new();
        if bpm == 0 {
            t.push(b'-');
            t.push(b'-');
        } else {
            t.number(bpm.min(999));
        }
        self.set_text(BPM, t.str());
        let (zone, n) = match bpm {
            0 => ("No reading", 0),
            1..90 => ("Resting", 1),
            90..115 => ("Light", 2),
            115..135 => ("Moderate", 3),
            135..160 => ("Hard", 4),
            _ => ("Peak", 5),
        };
        self.set_text(ZONE, zone);
        self.fill(HEART_BAR, n);
    }

    fn show_glasses(&mut self) {
        let mut t = Short::new();
        t.number(self.glasses as u32);
        self.set_text(DRUNK, t.str());
        self.fill(WATER_BAR, self.glasses);
        self.set_text(
            GLASSES_LABEL,
            if self.glasses < GLASSES {
                "of 8 glasses"
            } else {
                "All done"
            },
        );
    }

    fn show_tea(&mut self, does: &str) {
        let left = self.tea.unwrap_or(TEA);
        let mut t = Short::new();
        t.number(left / 60);
        t.push(b':');
        t.two(left % 60);
        self.set_text(LEFT, t.str());
        self.set_text(TEA_DOES, does);
        self.fill(
            TEA_BAR,
            if self.tea.is_some() {
                ((TEA - left) * 10 / TEA) as usize
            } else {
                0
            },
        );
    }

    /// This many seconds have gone by. Says whether the tea is ready.
    pub fn seconds(&mut self, passed: u32) -> bool {
        let Some(left) = self.tea else { return false };
        if left > passed {
            self.tea = Some(left - passed);
            self.show_tea("Brewing");
            return false;
        }
        self.tea = None;
        self.show_tea("Ready!");
        self.set_text(LEFT, "0:00");
        self.fill(TEA_BAR, 10);
        self.focus(TEA_CARD);
        self.reveal = true;
        true
    }

    /// Whether `seconds` has anything to do.
    pub fn brewing(&self) -> bool {
        self.tea.is_some()
    }

    fn focus(&mut self, card: usize) {
        self.stale |= self.page.focus != card;
        self.page.focus = card;
    }

    fn activate(&mut self) {
        match self.page.focus {
            WATER => {
                self.glasses = if self.glasses < GLASSES { self.glasses + 1 } else { 0 };
                self.show_glasses();
            }
            TEA_CARD => {
                self.tea = if self.tea.is_some() { None } else { Some(TEA) };
                self.show_tea(if self.tea.is_some() { "Brewing" } else { "Tap to start" });
            }
            _ => {}
        }
    }

    /// Scrolls the list so the focused card shows.
    fn reveal_focused(&mut self) {
        let ([_, t, _, b], [_, top, _, bottom]) = (self.page.area(self.page.focus).0, self.page.area(LIST).0);
        let to = self
            .page
            .scroll
            .max(b + 8 - bottom)
            .min(t - 2 - top)
            .clamp(0, self.page.most);
        self.speed = 0;
        self.target = (to != self.page.scroll).then_some(to);
    }

    pub fn button(&mut self, button: Button) {
        let at = CARDS.iter().position(|c| *c == self.page.focus).unwrap_or(0);
        match button {
            Button::Up => self.focus(CARDS[at.saturating_sub(1)]),
            Button::Down => self.focus(CARDS[(at + 1).min(CARDS.len() - 1)]),
            Button::Select => self.activate(),
        }
        self.reveal = true;
    }

    pub fn touch(&mut self, what: Touch, x: i32, y: i32) {
        match what {
            Touch::Down => {
                // A finger stops a list that's moving, and isn't a tap.
                let dragging = self.speed != 0 || self.target.is_some();
                (self.speed, self.target) = (0, None);
                self.finger = Some(Finger {
                    start: y,
                    last: y,
                    scrolled: self.page.scroll,
                    dragging,
                });
            }
            Touch::Move | Touch::Up => {
                let Some(mut f) = self.finger.take() else { return };
                f.dragging |= (y - f.start).abs() > SLOP;
                if f.dragging {
                    self.scroll_to(self.page.scroll + f.last - y);
                    f.last = y;
                }
                if what == Touch::Move {
                    self.finger = Some(f);
                } else if !f.dragging {
                    self.tap(x, y);
                }
            }
        }
    }

    fn tap(&mut self, x: i32, y: i32) {
        let at = Area([x, y, x + 1, y + 1]);
        let hit = CARDS.into_iter().find(|&c| {
            let (area, clip) = self.page.shown(c, SCREEN);
            !area.and(clip).and(at).is_empty()
        });
        if let Some(card) = hit {
            self.focus(card);
            self.activate();
            self.reveal = true;
        }
    }

    fn scroll_to(&mut self, to: i32) {
        let to = to.clamp(0, self.page.most);
        if to != self.page.scroll {
            self.page.scroll = to;
            self.bar = 24;
            self.stale = true;
        }
    }

    /// Moves what's moving by a frame. Says whether there's more to come.
    pub fn frame(&mut self) -> bool {
        if let Some(f) = &mut self.finger {
            // How fast the finger goes, half of it new each frame, for when it lets go.
            self.speed = (self.speed + (self.page.scroll - f.scrolled) * 16) / 2;
            f.scrolled = self.page.scroll;
        } else if let Some(target) = self.target {
            // A third of the way each frame.
            let left = target - self.page.scroll;
            self.scroll_to(self.page.scroll + (left + 2 * left.signum()) / 3);
            if self.page.scroll == target {
                self.target = None;
            }
        } else if self.speed != 0 {
            let before = self.page.scroll;
            self.scroll_to(before + self.speed / 16);
            self.speed = self.speed * 15 / 16;
            if self.page.scroll == before {
                self.speed = 0;
            }
        }
        if self.bar > 0 {
            self.bar -= 1;
            self.stale |= self.bar == 0;
        }
        self.finger.is_some() || self.target.is_some() || self.speed != 0 || self.bar > 0
    }

    /// Whether the screen shows something old.
    pub fn stale(&self) -> bool {
        self.stale
    }

    /// Draws the whole screen: a byte a pixel, `stride` bytes a row.
    pub fn draw(&mut self, screen: &mut [u8], stride: usize) {
        self.stale = false;
        draw(&self.page, screen, stride, self.bar > 0);
    }

    pub fn scrolled(&self) -> (i32, i32) {
        (self.page.scroll, self.page.most)
    }

    /// For tests: whether laying out only what changed gave what laying out everything does.
    pub fn layout_is_fresh(&mut self) -> bool {
        let kept = self.page.local.clone();
        self.page.forget();
        self.page.layout();
        kept == self.page.local
    }
}
