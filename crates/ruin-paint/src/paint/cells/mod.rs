//! A frame as a terminal's cells: each a character in a color on a color.
//!
//! A page on a character grid ([`crate::style::cells`]) is laid out in whole cells, so its text is already where a
//! terminal puts it. What's left is what a terminal has no other way to draw. Borders become box-drawing characters,
//! joined where they meet; underlines become the terminal's own; and everything else, images, gradients, charts and
//! text too big for a cell, becomes the block characters that come nearest to it.
//!
//! Its colors are Ruin's: a list like the page's, with a mark in place of each character and line, is drawn by the CPU
//! renderer at 8 by 16 pixels a cell, and each cell reads its colors back. Opacity, clips, blending, filters and what
//! covers what are then as on any screen, and only the cells under what changed are read again.

mod fit;
mod lines;
mod walk;

use ruin_css::Change;
use std::ops::Range;

use super::*;
use crate::style::cells::CELL;

/// A cell's size in pixels, as whole numbers.
pub(crate) const W: usize = CELL.0 as usize;
pub(crate) const H: usize = CELL.1 as usize;

/// A line under a cell's character, as terminals number them (`SGR 4:n`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Underline {
    #[default]
    None,
    Single,
    Double,
    Curly,
    Dotted,
    Dashed,
}

/// What a terminal draws in one cell.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cell {
    pub char: char,
    /// The marks drawn over [`Cell::char`] (accents it has no letter of its own with), in order; mostly none.
    pub marks: Option<Box<str>>,
    /// How many cells it takes: 2 for a wide character, whose next cell is 0 and drawn by it.
    pub width: u8,
    pub color: [u8; 3],
    /// `None` where the page drew nothing over the terminal's own background.
    pub background: Option<[u8; 3]>,
    pub bold: bool,
    pub italic: bool,
    pub strike: bool,
    pub underline: Underline,
    /// The underline's color, where it isn't the character's.
    pub underline_color: Option<[u8; 3]>,
}

impl Default for Cell {
    fn default() -> Cell {
        Cell {
            char: ' ',
            marks: None,
            width: 1,
            color: [0; 3],
            background: None,
            bold: false,
            italic: false,
            strike: false,
            underline: Underline::None,
            underline_color: None,
        }
    }
}

/// A terminal's screen: its cells, row by row.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Cells {
    pub columns: usize,
    pub rows: usize,
    pub cells: Vec<Cell>,
}

impl Cells {
    pub fn row(&self, row: usize) -> &[Cell] {
        &self.cells[row * self.columns..][..self.columns]
    }

    /// The characters of a row, as they'd be read off the screen, with no spaces after the last.
    pub fn text(&self, row: usize) -> String {
        let mut out = String::new();
        for c in self.row(row).iter().filter(|c| c.width > 0) {
            out.push(c.char);
            out.push_str(c.marks.as_deref().unwrap_or(""));
        }
        out.truncate(out.trim_end().len());
        out
    }
}

/// What the page's list puts in a cell besides color.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) enum Mark {
    #[default]
    None,
    Char {
        char: char,
        marks: Option<Box<str>>,
        width: u8,
        bold: bool,
        italic: bool,
        /// Its color, when no mark was drawn to read it from (text in a transform).
        color: Option<[u8; 3]>,
    },
    /// The second cell of a wide character.
    Rest,
    Line(lines::Joint),
    /// Text in this color that's bigger than a cell, whose letters are drawn sharp.
    Letters([u8; 3]),
}

/// The lines through a cell's text.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Lines {
    pub under: Underline,
    pub under_color: Option<[u8; 3]>,
    pub strike: bool,
}

/// Draws display lists into a terminal's cells, one after another, keeping what it drew.
#[derive(Default)]
pub struct Painter {
    renderer: cpu::Renderer,
    /// The list the colors were read from last, and the marks and lines of its cells.
    drawn: DisplayList,
    marks: Vec<Mark>,
    lines: Vec<Lines>,
    cells: Cells,
    /// The terminal's own background, or black.
    under: [u8; 3],
    /// Whether the next frame is drawn whole.
    stale: bool,
}

impl Painter {
    pub fn new() -> Painter {
        Painter {
            stale: true,
            ..Painter::default()
        }
    }

    /// The terminal's own background, which shows where the page is see-through.
    pub fn set_backdrop(&mut self, color: [u8; 3]) -> Change {
        let change = Change::set(&mut self.under, color);
        self.stale |= change.changed();
        change
    }

    /// The last frame's cells.
    pub fn cells(&self) -> &Cells {
        &self.cells
    }

    /// Draws `list`, a frame of a page laid out on the grid with `engine`, on a screen of `columns` by `rows` that's
    /// scrolled `scroll` rows down it.
    pub fn paint(
        &mut self,
        list: &DisplayList,
        engine: &mut TextEngine,
        (columns, rows): (usize, usize),
        scroll: usize,
    ) -> &Cells {
        profiling::scope!("ruin draw in cells");
        let (columns, rows) = (columns.max(1), rows.max(1));
        let walked = walk::walk(list, engine, (columns, rows), scroll);
        let resized = (self.cells.columns, self.cells.rows) != (columns, rows);
        if resized {
            self.cells = Cells {
                columns,
                rows,
                cells: vec![Cell::default(); columns * rows],
            };
        }
        let whole = resized || self.stale;
        let changed = (!whole).then(|| changes(&self.drawn, &walked.list)).flatten();
        let color = |c: [u8; 3]| {
            Color::rgba(
                f32::from(c[0]) / 255.0,
                f32::from(c[1]) / 255.0,
                f32::from(c[2]) / 255.0,
                1.0,
            )
        };
        self.renderer.set_backdrop(color(self.under));
        self.renderer
            .set_view(((columns * W) as u32, (rows * H) as u32), (0.0, 0.0));
        self.renderer.render(&walked.list, engine, changed.as_deref());

        // The cells to read again: under what was drawn, or with another character.
        let mut again: Vec<bool> = match whole {
            true => vec![true; columns * rows],
            false => (0..columns * rows)
                .map(|i| self.marks[i] != walked.marks[i] || self.lines[i] != walked.lines[i])
                .collect(),
        };
        if !whole {
            for (x, y, w, h) in self.renderer.redrawn() {
                let (x, y, w, h) = (x as usize, y as usize, w as usize, h as usize);
                for row in y / H..(y + h).div_ceil(H).min(rows) {
                    again[row * columns..][x / W..(x + w).div_ceil(W).min(columns)].fill(true);
                }
            }
        }
        let image = self.renderer.image();
        for (i, _) in again.iter().enumerate().filter(|(_, again)| **again) {
            let pixels = fit::Pixels::of(image, i % columns, i / columns);
            self.cells.cells[i] = read(&pixels, &walked.marks[i], &walked.lines[i], self.under);
        }
        // The second half of a wide character is the color of the first.
        for i in 1..self.cells.cells.len() {
            if walked.marks[i] == Mark::Rest {
                let first = self.cells.cells[i - 1].clone();
                let shown = first.width == 2;
                self.cells.cells[i] = Cell {
                    char: ' ',
                    marks: None,
                    width: u8::from(!shown),
                    ..first
                };
            }
        }
        self.drawn = walked.list;
        self.marks = walked.marks;
        self.lines = walked.lines;
        self.stale = false;
        &self.cells
    }
}

/// The cell `pixels` show, with `mark` in it.
fn read(pixels: &fit::Pixels, mark: &Mark, lines: &Lines, under: [u8; 3]) -> Cell {
    let see_through = |c: [u8; 3]| (c != under).then_some(c);
    let line = |cell: Cell| Cell {
        underline: lines.under,
        underline_color: lines.under_color.filter(|c| *c != cell.color),
        strike: lines.strike,
        ..cell
    };
    match mark {
        Mark::Char {
            char,
            marks,
            width,
            bold,
            italic,
            color,
        } if *char != ' ' => {
            let back = pixels.around();
            let front = color.unwrap_or_else(|| pixels.center());
            if !alike(front, back) {
                return line(Cell {
                    char: *char,
                    marks: marks.clone(),
                    width: *width,
                    color: front,
                    background: see_through(back),
                    bold: *bold,
                    italic: *italic,
                    ..Cell::default()
                });
            }
        }
        Mark::Line(joint) => {
            let (front, back) = (pixels.center(), pixels.corners());
            if !alike(front, back) {
                return Cell {
                    char: joint.char(),
                    color: front,
                    background: see_through(back),
                    ..Cell::default()
                };
            }
        }
        Mark::Letters(color) => {
            if let Some((char, front, back)) = pixels.fit_letters(*color) {
                return Cell {
                    char,
                    color: front,
                    background: see_through(back),
                    ..Cell::default()
                };
            }
        }
        _ => {}
    }
    let (char, front, back) = pixels.fit();
    let cell = Cell {
        char,
        color: front,
        background: see_through(back),
        ..Cell::default()
    };
    match mark {
        // A space in underlined text is underlined.
        Mark::Char { .. } if cell.char == ' ' => line(Cell {
            color: lines.under_color.unwrap_or(cell.color),
            ..cell
        }),
        _ => cell,
    }
}

/// Whether two colors can't be told apart: a character in one on the other is hidden, by what's over it.
fn alike(a: [u8; 3], b: [u8; 3]) -> bool {
    a.iter().zip(b).all(|(&a, b)| a.abs_diff(b) < 4)
}

/// Which of `now`'s commands differ from `before`'s, for the renderer to draw again: `None` for all, when there
/// are more or fewer.
fn changes(before: &DisplayList, now: &DisplayList) -> Option<Vec<Range<usize>>> {
    if before.cmds.len() != now.cmds.len() || before.size != now.size || before.canvas != now.canvas {
        return None;
    }
    let mut out: Vec<Range<usize>> = Vec::new();
    for (i, (a, b)) in before.cmds.iter().zip(&now.cmds).enumerate() {
        let same = a == b
            && match (a, b) {
                (Cmd::Glyphs { glyphs: a, .. }, Cmd::Glyphs { glyphs: b, .. }) => before.run(*a) == now.run(*b),
                _ => true,
            };
        if !same {
            match out.last_mut() {
                Some(r) if r.end == i => r.end = i + 1,
                _ => out.push(i..i + 1),
            }
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests;
