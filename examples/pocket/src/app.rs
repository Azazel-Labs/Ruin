//! What the menu does: the D-pad moves the focus and changes settings, A picks, L and R go to the ends of the list, and
//! Select shows how long the longest frame took.
use crate::page::*;
use crate::paint::{Canvas, Processor, SCREEN, W, draw, shape};
use alloc::string::String;
use alloc::vec::Vec;
use ruin_small::{Area, NONE, Page};

// As openfpgaOS numbers the buttons.
pub const UP: u32 = 1;
pub const DOWN: u32 = 1 << 1;
pub const LEFT: u32 = 1 << 2;
pub const RIGHT: u32 = 1 << 3;
pub const A: u32 = 1 << 4;
pub const L: u32 = 1 << 8;
pub const R: u32 = 1 << 9;
pub const SELECT: u32 = 1 << 14;

/// How many pictures the console has in memory: one on the screen, one that's next, and one to draw in.
pub const PICTURES: usize = 3;

const LEVELS: [&str; 3] = ["Easy", "Normal", "Hard"];
/// The bar that shows how far the list has scrolled.
const BAR: Color = 0x5aee;
/// How many frames the lighthouse's light takes to come round, and how many of them it shows for.
const TURN: u32 = 150;
const SHINES: u32 = 36;
/// How many frames with nothing pressed it takes for the menu to be still.
const STILL: u32 = 30;

pub struct App {
    page: Page<Ui>,
    /// Where the list is scrolling to.
    target: i32,
    level: usize,
    volumes: [usize; 2],
    /// How many frames the D-pad has been held.
    held: u32,
    frames: u32,
    /// The parts of each picture in memory that are old. None of a picture's reach into one another.
    behind: [Vec<Area>; PICTURES],
    stats: bool,
    /// The longest frame since a button was last pushed, in microseconds.
    longest: u32,
    /// Whether the frame being timed writes that down, which isn't what it's there to time.
    writing: bool,
    /// How many frames nothing has moved for.
    still: u32,
    /// How many times the page has been laid out.
    pub layouts: u32,
}

impl App {
    pub fn new() -> App {
        let mut page = Page::new();
        page.focus = CONTINUE;
        let mut app = App {
            page,
            target: 0,
            level: 1,
            volumes: [6, 4],
            held: 0,
            frames: 0,
            behind: core::array::from_fn(|_| Vec::from([SCREEN])),
            stats: false,
            longest: 0,
            writing: false,
            still: 0,
            layouts: 0,
        };
        for row in [TIPS, SUBTITLES] {
            app.page.alt[value(row)] = true;
        }
        app.show_volume(0);
        app.show_volume(1);
        app.layout();
        app
    }

    /// How far the list has scrolled, and how far it can.
    pub fn scrolled(&self) -> (i32, i32) {
        (self.page.scroll, self.page.most)
    }

    /// Where the focused row is on the screen.
    pub fn focused(&self) -> Area {
        self.page.shown(self.page.focus, SCREEN).0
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

    fn stale(&mut self, area: Area) {
        for old in &mut self.behind {
            let mut area = area.and(SCREEN);
            while let Some(i) = old.iter().position(|o| !o.and(area).is_empty()) {
                area = area.with(old.swap_remove(i));
            }
            if !area.is_empty() {
                old.push(area);
            }
        }
    }

    fn redraw(&mut self, node: usize) {
        let (Area([l, t, r, b]), clip) = self.page.shown(node, SCREEN);
        // The edges of letters can reach out of their boxes.
        self.stale(Area([l, t - 2, r, b + 2]).and(clip));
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
        let (hint, about) = match row {
            CONTINUE => ("Continue", "Back to the lighthouse, where you left off."),
            NEW => ("Start", "Row out from the harbor for the first time."),
            LOAD => ("Open", "Four nights to go back to."),
            DIFFICULTY => ("Change", "How soon the oil runs out."),
            TIPS => ("Turn on or off", "A word from the keeper now and then."),
            SHAKE => ("Turn on or off", "Feel the waves hit the rocks."),
            MUSIC => ("Change", "The fiddle, and the sea under it."),
            EFFECTS => ("Change", "Gulls, bells and footsteps."),
            SUBTITLES => ("Turn on or off", "What everyone says, in words."),
            _ => ("Open", "Who kept the light on."),
        };
        self.set_text(HINT, hint);
        self.set_text(ABOUT, about);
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
            TIPS | SHAKE | SUBTITLES => {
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

    /// Moves the menu by a 60th of a second, given the buttons that are down and those that just went down.
    pub fn frame(&mut self, held: u32, pushed: u32) {
        self.frames += 1;
        let shines = self.frames % TURN < SHINES;
        if self.page.alt[BEAM] != shines {
            self.page.alt[BEAM] = shines;
            self.redraw(BEAM);
        }
        if pushed != 0 {
            self.longest = 0;
        }
        if pushed & SELECT != 0 {
            self.stats ^= true;
            if !self.stats {
                self.set_text(RIGHT_SIDE, "Select: speed");
            }
        }
        // Up and down repeat when held.
        self.held = if held & (UP | DOWN) != 0 && pushed == 0 {
            self.held + 1
        } else {
            0
        };
        let again = self.held >= 16 && self.held.is_multiple_of(5);
        let press = if again { held } else { pushed };
        let at = ROWS.iter().position(|r| *r as usize == self.page.focus).unwrap_or(0);
        let last = ROWS.len() - 1;
        let to = if press & UP != 0 {
            at.saturating_sub(1)
        } else if press & DOWN != 0 {
            (at + 1).min(last)
        } else if pushed & L != 0 {
            0
        } else if pushed & R != 0 {
            last
        } else {
            at
        };
        if to != at {
            self.focus(ROWS[to] as usize);
            self.reveal(ROWS[to] as usize);
        }
        if pushed & LEFT != 0 {
            self.change(-1);
        }
        if pushed & (RIGHT | A) != 0 {
            self.change(1);
        }

        // A quarter of the way each frame.
        let left = self.target - self.page.scroll;
        if left != 0 {
            self.page.scroll += (left + 3 * left.signum()) / 4;
            self.stale(self.view());
        }
        self.still = if held == 0 && left == 0 { self.still + 1 } else { 0 };
        if self.stats && self.still == STILL {
            self.show_longest();
        }
    }

    /// Says how many microseconds a frame took, for the longest to show once Select asks for it.
    pub fn took(&mut self, us: u32) {
        if !core::mem::take(&mut self.writing) {
            self.longest = self.longest.max(us.min(99_990));
        }
    }

    fn show_longest(&mut self) {
        self.writing = true;
        // In hundredths of a millisecond.
        let mut n = self.longest / 10;
        let mut text = *b"00.00 ms";
        for i in [4, 3, 1, 0] {
            text[i] = b'0' + (n % 10) as u8;
            n /= 10;
        }
        let text = core::str::from_utf8(&text).unwrap_or("");
        self.set_text(RIGHT_SIDE, text.strip_prefix('0').unwrap_or(text));
    }

    /// Draws what's old in one of the pictures in memory, which has the screen's rows one after the other.
    pub fn draw(&mut self, picture: &mut [u16], which: usize) {
        while let Some(area) = self.behind[which].pop() {
            self.draw_area(picture, area);
        }
    }

    pub fn draw_all(&self, picture: &mut [u16]) {
        self.draw_area(picture, SCREEN);
    }

    fn draw_area(&self, picture: &mut [u16], area: Area) {
        let wide = W as usize;
        let pixels = &mut picture[area.0[1] as usize * wide + area.0[0] as usize..];
        let mut canvas = Canvas { pixels, wide, area };
        draw(&self.page, &mut canvas, &mut Processor);
        if let Some(bar) = self.page.thumb() {
            shape(&mut canvas, area, bar, 2, BAR);
        }
    }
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
