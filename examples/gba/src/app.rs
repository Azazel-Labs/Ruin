//! What the menu does: the D-pad moves the focus and changes settings, A picks, L and R go to the ends of the list, and
//! Select shows how long the slowest frame took.
use crate::page::*;
use crate::paint::{Band, Layer, Palette};
use crate::start::START;
use crate::tiles::{Memory, Tiles};
use alloc::string::String;
use ruin_small::{Area, NONE, Page};

// As the console numbers its buttons.
pub const A: u32 = 1;
pub const SELECT: u32 = 4;
pub const RIGHT: u32 = 16;
pub const LEFT: u32 = 32;
pub const UP: u32 = 64;
pub const DOWN: u32 = 128;
pub const R: u32 = 256;
pub const L: u32 = 512;

const LEVELS: [&str; 3] = ["Easy", "Normal", "Hard"];

/// How many frames nothing has moved for before Select's number is written.
const STILL: u32 = 30;

pub struct App {
    page: Page<Ui>,
    /// Where the list is scrolling to.
    target: i32,
    level: usize,
    volumes: [usize; 2],
    /// How many frames the D-pad has been held.
    held: u32,
    palette: Palette,
    pub tiles: Tiles,
    /// What the hint is to say, once there's time to lay it out.
    hint: &'static str,
    stats: bool,
    /// The longest frame since a button was last pushed, in hundredths of a millisecond.
    longest: u32,
    /// Whether the frame being timed writes that down, which takes longer than what it's there to time.
    writing: bool,
    /// How many frames nothing has moved for.
    still: u32,
    /// How many times the page has been laid out.
    pub layouts: u32,
}

impl App {
    pub fn new() -> App {
        App::starting_from(&START)
    }

    /// Starts with a layout worked out before, or works one out if that's empty.
    pub fn starting_from(places: &[[f32; 4]]) -> App {
        let mut page = Page::new();
        page.focus = CONTINUE;
        let mut app = App {
            page,
            target: 0,
            level: 1,
            volumes: [6, 4],
            held: 0,
            palette: Palette::new(),
            tiles: Tiles::new(),
            hint: "Continue",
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
        if !places.is_empty() {
            app.page.start_from(places);
        }
        app.layout();
        app
    }

    /// Where everything is in what it's in, for `examples/start.rs` to write down.
    pub fn places(&self) -> &[[f32; 4]] {
        &self.page.local
    }

    /// How far the list has scrolled, and how far it can.
    pub fn scrolled(&self) -> (i32, i32) {
        (self.page.scroll, self.page.most)
    }

    /// Where the focused row is on the screen.
    pub fn focused(&self) -> Area {
        self.page.area(self.page.focus).down(-self.page.scroll)
    }

    /// What the corner that Select changes says.
    pub fn corner(&self) -> &str {
        self.page.text(NODES[RIGHT_SIDE].first as usize)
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
        self.redraw_around(node, 0);
    }

    /// Has an element drawn again, and `more` pixels above and under it.
    fn redraw_around(&mut self, node: usize, more: i32) {
        let Area([_, t, _, b]) = self.page.area(node);
        let (layer, up) = if self.page.in_list[node] {
            (Layer::List, self.view().0[1])
        } else {
            (Layer::Rest, 0)
        };
        self.tiles.stale(layer, t - up - more, b - up + more);
    }

    fn set_text(&mut self, node: usize, text: &str) {
        if self.page.text(NODES[node].first as usize) == text {
            return;
        }
        let parent = self.page.owner[node] as usize;
        // The edges of letters can reach out of their boxes.
        self.redraw_around(parent, 2);
        self.page.set_text(node, String::from(text));
        self.layout();
        self.redraw_around(parent, 2);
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
        self.hint = match row {
            CONTINUE => "Continue",
            NEW => "Start",
            LOAD | CREDITS => "Open",
            DIFFICULTY | MUSIC | EFFECTS => "Change",
            _ => "Turn on or off",
        };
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
        let (low, high) = (b + 6 - bottom, t - 5 - top);
        self.target = self.target.max(low).min(high).clamp(0, self.page.most);
    }

    /// One frame's input.
    pub fn input(&mut self, held: u32, pushed: u32) {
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
        if pushed & (L | R) != 0 {
            let to = if pushed & L != 0 { ROWS[0] } else { ROWS[ROWS.len() - 1] } as usize;
            self.focus(to);
            self.reveal(to);
        }
        if pushed & LEFT != 0 {
            self.change(-1);
        }
        if pushed & (RIGHT | A) != 0 {
            self.change(1);
        }

        // A quarter of the way each frame.
        let left = self.target - self.page.scroll;
        self.still = if held == 0 && left == 0 { self.still + 1 } else { 0 };
        // Words wait for a frame with nothing pressed, so that none has too much to do.
        if press == 0 && pushed == 0 {
            if self.stats && self.still == STILL {
                self.show_longest();
            }
            // This may lay out more.
            if left.abs() < 48 {
                self.set_text(HINT, self.hint);
            }
        }
        let (from, mut step) = (self.page.scroll, (left + 3 * left.signum()) / 4);
        self.page.scroll = from + step;
        // Less, if more would come into view than there's room to draw.
        while step.abs() > 8 && !self.tiles.has_room(&self.page) {
            step -= 8 * step.signum();
            self.page.scroll = from + step;
        }
    }

    /// Says how long a frame took, in hundredths of a millisecond, for the longest to show once Select asks for it.
    pub fn took(&mut self, hundredths: u32) {
        if !core::mem::take(&mut self.writing) {
            self.longest = self.longest.max(hundredths.min(9_999));
        }
    }

    /// Writes down the longest frame. That's a whole layout, which may take longer than a frame has, so it waits until
    /// nothing moves.
    fn show_longest(&mut self) {
        self.writing = true;
        let mut n = self.longest;
        let mut text = *b"00.00 ms";
        for i in [4, 3, 1, 0] {
            text[i] = b'0' + (n % 10) as u8;
            n /= 10;
        }
        let text = core::str::from_utf8(&text).unwrap_or("");
        self.set_text(RIGHT_SIDE, text.strip_prefix('0').unwrap_or(text));
    }

    /// Draws what changed since the last time, off the screen. Then it's for the console to make `tiles.changes`, move the
    /// list to where it's `scrolled`, and put the `bar` in its place, all between two pictures, and say it's `shown`.
    pub fn draw(&mut self, band: &mut Band, memory: &mut impl Memory) {
        self.tiles.draw(&self.page, &mut self.palette, band, memory);
    }

    pub fn shown(&mut self) {
        self.tiles.show(&self.page);
    }

    /// The bar that shows how far the list has scrolled.
    pub fn bar(&self) -> Option<Area> {
        self.page.thumb()
    }

    /// How many colors have been needed so far.
    pub fn colors(&self) -> usize {
        self.palette.colors.len()
    }

    /// The same page with nothing drawn yet: for tests.
    pub fn draw_afresh(&mut self, band: &mut Band, memory: &mut impl Memory) -> Tiles {
        let mut tiles = Tiles::new();
        tiles.draw(&self.page, &mut self.palette, band, memory);
        tiles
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
