//! What the menu does: the D-pad moves the focus and changes settings, A picks, B times the drawing, and the crank
//! scrolls.
use crate::page::*;
use crate::paint::{ALL, Screen, draw};
use alloc::string::String;
#[cfg(feature = "inspect")]
pub use ruin_small::inspect::Inspect;
use ruin_small::{Area, NONE, Page};

pub const LEFT: u32 = 1;
pub const RIGHT: u32 = 2;
pub const UP: u32 = 4;
pub const DOWN: u32 = 8;
pub const B: u32 = 16;
pub const A: u32 = 32;

const LEVELS: [&str; 3] = ["Easy", "Normal", "Hard"];

pub struct App {
    page: Page<Ui>,
    /// Where the list is scrolling to, and the part of a pixel the crank has turned past.
    target: i32,
    part: f32,
    level: usize,
    volumes: [usize; 2],
    /// How many frames the D-pad has been held.
    held: u32,
    stale: Area,
    stats: bool,
    /// How many times the page has been laid out.
    pub layouts: u32,
    /// What was drawn last, and how many layouts there were when that was told.
    #[cfg(feature = "inspect")]
    drawn: Area,
    #[cfg(feature = "inspect")]
    told: u32,
}

impl App {
    pub fn new() -> App {
        let mut page = Page::new();
        page.focus = CONTINUE;
        let mut app = App {
            page,
            target: 0,
            part: 0.0,
            level: 1,
            volumes: [6, 4],
            held: 0,
            stale: ALL,
            stats: false,
            layouts: 0,
            #[cfg(feature = "inspect")]
            drawn: Area::EMPTY,
            #[cfg(feature = "inspect")]
            told: 0,
        };
        for row in [TIPS, SHAKE] {
            app.page.alt[value(row)] = true;
        }
        app.show_volume(0);
        app.show_volume(1);
        app.layout();
        app
    }

    /// Whether the screen's colors should be swapped.
    pub fn inverted(&self) -> bool {
        self.page.alt[value(INVERT)]
    }

    /// How far the list has scrolled, and how far it can.
    pub fn scrolled(&self) -> (i32, i32) {
        (self.page.scroll, self.page.most)
    }

    /// Where the focused row is on the screen.
    pub fn focused(&self) -> Area {
        self.page.shown(self.page.focus, ALL).0
    }

    /// Where the list is on the screen.
    pub fn view(&self) -> Area {
        self.page.area(LIST)
    }

    fn layout(&mut self) {
        self.page.layout();
        self.layouts += 1;
    }

    /// Whether laying out only what changed gave what laying out everything does: for tests.
    pub fn layout_is_fresh(&mut self) -> bool {
        let kept = self.page.local.clone();
        self.page.forget();
        self.page.layout();
        kept == self.page.local
    }

    fn redraw(&mut self, node: usize) {
        let (area, clip) = self.page.shown(node, ALL);
        self.stale = self.stale.with(area.and(clip));
    }

    fn set_text(&mut self, node: usize, text: &str) {
        if self.page.text(NODES[node].first as usize) == text {
            return;
        }
        let parent = self.page.owner[node] as usize;
        self.redraw(parent);
        self.page.set_text(node, String::from(text));
        self.layout();
        self.redraw(parent);
    }

    fn show_volume(&mut self, which: usize) {
        let mut pip = NODES[value([MUSIC, EFFECTS][which])].first;
        let mut n = 0;
        while pip != NONE {
            self.page.alt[pip as usize] = n < self.volumes[which];
            pip = NODES[pip as usize].next;
            n += 1;
        }
    }

    fn focus(&mut self, row: usize) {
        if row == self.page.focus {
            return;
        }
        self.redraw(self.page.focus);
        self.page.focus = row;
        self.redraw(row);
        let hint = match row {
            CONTINUE => "Continue",
            NEW => "Start",
            LOAD | CREDITS => "Open",
            DIFFICULTY | MUSIC | EFFECTS => "Change",
            _ => "Turn on or off",
        };
        self.set_text(HINT, hint);
    }

    fn change(&mut self, by: isize) {
        let row = self.page.focus;
        match row {
            DIFFICULTY => {
                self.level = (self.level as isize + by).rem_euclid(3) as usize;
                self.set_text(LEVEL, LEVELS[self.level]);
            }
            MUSIC | EFFECTS => {
                let which = usize::from(row == EFFECTS);
                self.volumes[which] = (self.volumes[which] as isize + by).clamp(0, 8) as usize;
                self.show_volume(which);
            }
            TIPS | SHAKE | REVERSE | INVERT => {
                self.page.alt[value(row)] ^= true;
                self.page.changed(value(row));
                self.layout();
            }
            _ => return,
        }
        self.redraw(row);
    }

    /// Scrolls the list so a row shows, with a little room around it.
    fn reveal(&mut self, row: usize) {
        let ([_, t, _, b], [_, top, _, bottom]) = (self.page.area(row).0, self.view().0);
        let (low, high) = (b + 8 - bottom, t - 8 - top);
        self.target = self.target.max(low).min(high).clamp(0, self.page.most);
    }

    /// One frame's input. `crank` is how far it turned, in degrees.
    pub fn input(&mut self, held: u32, pushed: u32, crank: f32) {
        if pushed & B != 0 {
            self.stats ^= true;
            if !self.stats {
                self.set_text(RIGHT_SIDE, "Crank to scroll");
            }
        }
        // Up and down repeat when held.
        self.held = if held & (UP | DOWN) != 0 && pushed == 0 {
            self.held + 1
        } else {
            0
        };
        let again = self.held >= 12 && self.held.is_multiple_of(4);
        let press = if again { held } else { pushed };
        if press & (UP | DOWN) != 0 {
            let at = ROWS.iter().position(|r| *r as usize == self.page.focus).unwrap_or(0);
            let to = if press & UP != 0 {
                at.saturating_sub(1)
            } else {
                (at + 1).min(ROWS.len() - 1)
            };
            self.focus(ROWS[to] as usize);
            self.reveal(ROWS[to] as usize);
        }
        if pushed & LEFT != 0 {
            self.change(-1);
        }
        if pushed & (RIGHT | A) != 0 {
            self.change(1);
        }

        let mut scroll = self.page.scroll;
        if crank != 0.0 {
            let turned = if self.page.alt[value(REVERSE)] { -crank } else { crank };
            self.part += turned * 0.75;
            let whole = self.part as i32;
            self.part -= whole as f32;
            scroll = (scroll + whole).clamp(0, self.page.most);
            self.target = scroll;
        } else if scroll != self.target {
            // A third of the way each frame.
            let left = self.target - scroll;
            scroll += (left + 2 * left.signum()) / 3;
        }
        if scroll != self.page.scroll {
            self.page.scroll = scroll;
            self.stale = self.stale.with(self.view());
        }
        if crank != 0.0 {
            self.keep_focus_shown();
        }
    }

    /// Moves the focus to the nearest row in view, when the crank takes its row out of it.
    fn keep_focus_shown(&mut self) {
        let [_, top, _, bottom] = self.view().0;
        let page = &self.page;
        // Above the view, whole in it, or below it.
        let side = |row: usize| {
            let [_, t, _, b] = page.shown(row, ALL).0.0;
            if t < top {
                -1
            } else if b > bottom {
                1
            } else {
                0
            }
        };
        let mut rows = ROWS.iter().map(|r| *r as usize).filter(|r| side(*r) == 0);
        let to = match side(page.focus) {
            -1 => rows.next(),
            1 => rows.next_back(),
            _ => None,
        };
        if let Some(row) = to {
            self.focus(row);
        }
    }

    /// Shows how long the last frame took, once B asks for it.
    pub fn took(&mut self, seconds: f32) {
        if !self.stats {
            return;
        }
        // In hundredths of a millisecond, up to 99.99.
        let mut n = ((seconds * 100_000.0) as u32).min(9_999);
        let mut text = *b"00.00 ms";
        for i in [4, 3, 1, 0] {
            text[i] = b'0' + (n % 10) as u8;
            n /= 10;
        }
        let text = core::str::from_utf8(&text).unwrap_or("");
        self.set_text(RIGHT_SIDE, text.strip_prefix('0').unwrap_or(text));
    }

    /// Draws what changed since the last time, and says which rows of the screen that was.
    pub fn draw(&mut self, screen: &mut Screen) -> Option<(i32, i32)> {
        let stale = self.stale.and(ALL);
        self.stale = Area::EMPTY;
        #[cfg(feature = "inspect")]
        {
            self.drawn = stale;
        }
        if stale.is_empty() {
            return None;
        }
        draw(&self.page, screen, stale);
        Some((stale.0[1], stale.0[3]))
    }

    /// Tells `inspect` what the last frame did, and that its input, its drawing and all of it `took` so many microseconds:
    /// once a frame, after drawing.
    #[cfg(feature = "inspect")]
    pub fn tell(&mut self, inspect: &mut Inspect, took: [u32; 3], screen: &Screen) {
        let did = ruin_small::inspect::Did {
            drawn: self.drawn,
            laid_out: self.layouts != self.told,
            took,
        };
        self.told = self.layouts;
        let inverted = self.inverted();
        inspect.frame(&self.page, did, || ruin_small::inspect::Screen {
            bytes: screen,
            inverted,
        });
    }

    pub fn draw_all(&self, screen: &mut Screen) {
        draw(&self.page, screen, ALL);
    }
}

/// The menu's end of `ruin-small-inspect`, which knows the page by its `SUM`.
#[cfg(feature = "inspect")]
pub fn inspect() -> Inspect {
    Inspect::new(SUM)
}

impl Default for App {
    fn default() -> App {
        App::new()
    }
}

/// A row's second child: its switch, or its value.
fn value(row: usize) -> usize {
    NODES[NODES[row].first as usize].next as usize
}
