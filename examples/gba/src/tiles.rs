//! The screen as tiles of 8 by 8 pixels, of which the console's memory has room for 31 lines of 30, 9 more than show. A
//! line that changed is drawn in one that isn't on the screen, and takes the old one's place between two pictures, so
//! nothing half drawn is ever seen. The console moves the list's layer by itself, so scrolling draws only the lines that
//! came into view.
use crate::page::{LIST, Ui};
use crate::paint::{Band, H, Layer, Palette, TOGETHER, draw};
use alloc::vec::Vec;
use core::ops::Range;
use ruin_small::{Area, Page};

pub const COLUMNS: usize = 30;
pub const LINES: usize = 31;
/// How many lines a layer has before it starts again from its first.
pub const AROUND: usize = 32;

/// The console's memory for tiles and colors, or a test's.
pub trait Memory {
    /// Writes a line of 30 tiles, the first of them the `first`: 8 rows of pixels, four to a number, the leftmost in its
    /// lowest bits. A tile has its own rows one after another. Tile 0 is never written, and is to be empty.
    fn line(&mut self, first: usize, rows: &[[u32; 60]; 8]);
    fn color(&mut self, n: usize, color: u16);
}

/// A line of a layer's to show, by where its tiles are.
pub struct Change {
    pub layer: Layer,
    /// Of the layer's 32.
    pub line: usize,
    /// The first of its 30 tiles, which are in order.
    pub tile: usize,
}

pub struct Tiles {
    /// What each line of tiles has, if it's still good.
    held: [Option<(Layer, i32)>; LINES],
    /// For each layer's 32 lines, which line of tiles was last drawn for it.
    places: [[u8; AROUND]; 2],
    /// Whether it's on the screen now.
    shown: [bool; LINES],
    /// How many colors the console has.
    colors: usize,
    /// What to change between this picture and the next.
    pub changes: Vec<Change>,
    /// How many lines were drawn while they were on the screen, as there was no other: none, on a page with room.
    pub torn: u32,
}

/// The lines of the list that show.
fn in_view(page: &Page<Ui>) -> Range<i32> {
    let Area([_, top, _, bottom]) = page.area(LIST);
    page.scroll >> 3..(page.scroll + bottom - top + 7) >> 3
}

/// The lines of a layer that show.
fn lines(page: &Page<Ui>, layer: Layer) -> impl Iterator<Item = i32> + use<> {
    let Area([_, top, _, bottom]) = page.area(LIST);
    let all = if layer == Layer::List { in_view(page) } else { 0..H / 8 };
    // The rest of the page is empty where the list is.
    all.filter(move |i| layer == Layer::List || i * 8 < top || i * 8 + 8 > bottom)
}

/// Whether what a line of tiles has is still to show.
fn is_wanted(page: &Page<Ui>, held: Option<(Layer, i32)>) -> bool {
    held.is_some_and(|(layer, i)| layer == Layer::Rest || in_view(page).contains(&i))
}

impl Tiles {
    pub fn new() -> Tiles {
        Tiles {
            held: [None; LINES],
            places: [[0; AROUND]; 2],
            shown: [false; LINES],
            colors: 0,
            changes: Vec::new(),
            torn: 0,
        }
    }

    /// Has rows of a layer drawn again.
    pub fn stale(&mut self, layer: Layer, from: i32, to: i32) {
        for held in &mut self.held {
            if held.is_some_and(|(l, i)| l == layer && i * 8 < to && i * 8 + 8 > from) {
                *held = None;
            }
        }
    }

    /// Which line of tiles has a line of a layer's.
    fn place(&self, layer: Layer, line: i32) -> Option<usize> {
        let i = self.places[layer as usize][line as usize % AROUND] as usize;
        (self.held[i] == Some((layer, line))).then_some(i)
    }

    /// Whether a line can be drawn in: it isn't on the screen, and won't be next.
    fn is_free(&self, page: &Page<Ui>, i: usize) -> bool {
        !self.shown[i] && !is_wanted(page, self.held[i])
    }

    /// Whether there's room off the screen for all there is to draw.
    pub fn has_room(&self, page: &Page<Ui>) -> bool {
        let layers = [Layer::Rest, Layer::List].into_iter();
        let new = layers
            .map(|l| lines(page, l).filter(|&i| self.place(l, i).is_none()).count())
            .sum::<usize>();
        new <= (0..LINES).filter(|&i| self.is_free(page, i)).count()
    }

    /// Draws the lines that show and aren't held, in ones that aren't on the screen.
    pub fn draw(&mut self, page: &Page<Ui>, palette: &mut Palette, band: &mut Band, memory: &mut impl Memory) {
        self.changes.clear();
        for layer in [Layer::Rest, Layer::List] {
            let mut wanted = lines(page, layer)
                .filter(|&i| self.place(layer, i).is_none())
                .collect::<Vec<_>>();
            wanted.reverse();
            while let Some(line) = wanted.pop() {
                let mut n = 1;
                while n < TOGETHER && wanted.pop_if(|next| *next == line + n as i32).is_some() {
                    n += 1;
                }
                draw(page, palette, band, layer, line * 8, 8 * n as i32);
                for (line, rows) in (line..).zip(band.as_chunks().0).take(n) {
                    self.keep(page, layer, line, rows, memory);
                }
            }
        }
        for (i, color) in palette.colors.iter().enumerate().skip(self.colors) {
            memory.color(i, *color);
        }
        self.colors = palette.colors.len();
    }

    fn keep(&mut self, page: &Page<Ui>, layer: Layer, line: i32, rows: &[[u32; 60]; 8], memory: &mut impl Memory) {
        let to = (0..LINES).find(|&i| self.is_free(page, i)).unwrap_or_else(|| {
            self.torn += 1;
            (0..LINES).find(|&i| !is_wanted(page, self.held[i])).unwrap_or(0)
        });
        self.held[to] = Some((layer, line));
        self.places[layer as usize][line as usize % AROUND] = to as u8;
        let first = 1 + to * COLUMNS;
        memory.line(first, rows);
        self.changes.push(Change {
            layer,
            line: line as usize % AROUND,
            tile: first,
        });
    }

    /// Says that the changes have been made, so that the lines they replaced can be drawn in.
    #[inline(never)]
    pub fn show(&mut self, page: &Page<Ui>) {
        self.shown = [false; LINES];
        for layer in [Layer::Rest, Layer::List] {
            for line in lines(page, layer) {
                if let Some(i) = self.place(layer, line) {
                    self.shown[i] = true;
                }
            }
        }
    }
}

impl Default for Tiles {
    fn default() -> Tiles {
        Tiles::new()
    }
}
