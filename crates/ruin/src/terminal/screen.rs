//! What's written to a terminal to show a screen of cells: only what changed, in as few bytes as it takes, as they
//! may have a long way to go.

use std::io::Write as _;

use crate::paint::cells::{Cell, Cells, Underline};

/// The colors a terminal has.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Colors {
    /// All of them.
    #[default]
    Full,
    /// The 256 that xterm numbers: a cube of 216, 24 grays, and the terminal's own 16, which aren't used.
    Indexed,
    /// The terminal's own 16, whatever they look like.
    Sixteen,
}

/// How a character looks.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Pen {
    color: Option<[u8; 3]>,
    background: Option<[u8; 3]>,
    bold: bool,
    italic: bool,
    strike: bool,
    underline: Underline,
    underline_color: Option<[u8; 3]>,
}

const PLAIN: Pen = Pen {
    color: None,
    background: None,
    bold: false,
    italic: false,
    strike: false,
    underline: Underline::None,
    underline_color: None,
};

impl Pen {
    fn of(cell: &Cell) -> Pen {
        Pen {
            color: Some(cell.color),
            background: cell.background,
            bold: cell.bold,
            italic: cell.italic,
            strike: cell.strike,
            underline: cell.underline,
            underline_color: cell.underline_color,
        }
    }
}

/// Whether nothing of a cell shows but its background.
fn blank(cell: &Cell) -> bool {
    cell.char == ' ' && cell.marks.is_none() && !cell.strike && cell.underline == Underline::None
}

/// Whether two cells look the same.
fn same(a: &Cell, b: &Cell) -> bool {
    a == b || (blank(a) && blank(b) && a.width == b.width && a.background == b.background)
}

/// Whether every terminal moves on by a character's width after it: they disagree about emoji and joined characters.
fn sure(cell: &Cell) -> bool {
    cell.marks.is_none() && (cell.width == 1 || matches!(cell.char, '\u{1100}'..='\u{FFFF}'))
}

/// A terminal's screen as it is, which the next one is written against.
pub(crate) struct Screen {
    colors: Colors,
    /// What it shows; `None` when that isn't known.
    shown: Option<Cells>,
    pen: Pen,
    /// Where the next character goes, when that's known.
    at: Option<(usize, usize)>,
    caret: Option<(usize, usize)>,
}

impl Screen {
    pub(crate) fn new(colors: Colors) -> Screen {
        Screen {
            colors,
            shown: None,
            pen: PLAIN,
            at: None,
            caret: None,
        }
    }

    pub(crate) fn set_colors(&mut self, colors: Colors) {
        if self.colors != colors {
            self.colors = colors;
            self.forget();
        }
    }

    /// The screen isn't what was written to it any more: the next is written whole.
    pub(crate) fn forget(&mut self) {
        self.shown = None;
        self.caret = None;
    }

    /// Writes what turns the screen into `cells`, with the text cursor in the cell `caret`.
    pub(crate) fn show(&mut self, cells: &Cells, caret: Option<(usize, usize)>, out: &mut Vec<u8>) {
        let start = out.len();
        // Shown at once, by terminals that can hold a frame back until it's whole.
        out.extend_from_slice(b"\x1b[?2026h");
        let begun = out.len();
        let mut shown = self
            .shown
            .take()
            .filter(|s| (s.columns, s.rows) == (cells.columns, cells.rows))
            .unwrap_or_else(|| {
                out.extend_from_slice(b"\x1b[0m\x1b[2J");
                self.pen = PLAIN;
                self.at = None;
                Cells {
                    columns: cells.columns,
                    rows: cells.rows,
                    cells: vec![Cell::default(); cells.cells.len()],
                }
            });
        for row in 0..cells.rows {
            self.row(row, shown.row(row), cells.row(row), out);
        }
        shown.clone_from(cells);
        self.shown = Some(shown);
        let caret = caret.filter(|&(x, y)| x < cells.columns && y < cells.rows);
        if out.len() == begun && caret == self.caret {
            // Nothing to show.
            out.truncate(start);
            return;
        }
        match caret {
            Some(to) => {
                self.go(to, out);
                if self.caret.is_none() {
                    out.extend_from_slice(b"\x1b[?25h");
                }
            }
            None if self.caret.is_some() => out.extend_from_slice(b"\x1b[?25l"),
            None => {}
        }
        self.caret = caret;
        out.extend_from_slice(b"\x1b[?2026l");
    }

    fn row(&mut self, row: usize, shown: &[Cell], cells: &[Cell], out: &mut Vec<u8>) {
        let mut x = 0;
        // Everything from here on is the terminal's own background.
        let bare = cells
            .iter()
            .rposition(|c| !blank(c) || c.background.is_some())
            .map_or(0, |i| i + 1);
        while x < cells.len() {
            // The second half of a wide character is written with the first, and it changes with it.
            let width = usize::from(cells[x].width.max(1)).min(cells.len() - x);
            if (x..x + width).all(|i| same(&shown[i], &cells[i])) {
                x += width;
                continue;
            }
            if x >= bare && cells.len() - x > 3 {
                self.go((x, row), out);
                self.dip(
                    Pen {
                        background: None,
                        ..self.pen
                    },
                    out,
                );
                out.extend_from_slice(b"\x1b[K");
                return;
            }
            self.go_on((x, row), cells, out);
            self.write(&cells[x], out);
            self.at = (sure(&cells[x]) && x + width < cells.len()).then_some((x + width, row));
            x += width;
        }
    }

    /// Goes to a cell of `row`: over a few that stay as they are by writing them again, if that takes no other pen.
    fn go_on(&mut self, (x, row): (usize, usize), cells: &[Cell], out: &mut Vec<u8>) {
        if let Some((from, r)) = self.at
            && r == row
            && from < x
            && x - from <= 4
            && cells[from..x]
                .iter()
                .all(|c| c.width == 1 && sure(c) && self.as_drawn(c) == self.pen)
        {
            for c in &cells[from..x] {
                self.write(c, out);
            }
            self.at = Some((x, row));
        }
        self.go((x, row), out);
    }

    fn go(&mut self, (x, y): (usize, usize), out: &mut Vec<u8>) {
        if self.at == Some((x, y)) {
            return;
        }
        _ = match self.at {
            Some((from, row)) if row == y && from < x => write!(out, "\x1b[{}C", x - from),
            _ if x == 0 => write!(out, "\x1b[{}H", y + 1),
            _ => write!(out, "\x1b[{};{}H", y + 1, x + 1),
        };
        self.at = Some((x, y));
    }

    /// The pen a cell is drawn with: a blank one leaves what doesn't show as it is.
    fn as_drawn(&self, cell: &Cell) -> Pen {
        if blank(cell) {
            Pen {
                background: cell.background,
                underline: Underline::None,
                strike: false,
                ..self.pen
            }
        } else {
            Pen::of(cell)
        }
    }

    fn write(&mut self, cell: &Cell, out: &mut Vec<u8>) {
        self.dip(self.as_drawn(cell), out);
        out.extend_from_slice(cell.char.encode_utf8(&mut [0; 4]).as_bytes());
        out.extend_from_slice(cell.marks.as_deref().unwrap_or("").as_bytes());
    }

    /// Changes the pen to `to`.
    fn dip(&mut self, to: Pen, out: &mut Vec<u8>) {
        let was = std::mem::replace(&mut self.pen, to);
        if was == to {
            return;
        }
        let mut sgr = Sgr { out, first: true };
        let flag = |sgr: &mut Sgr<'_>, was: bool, now: bool, on: &str, off: &str| {
            if was != now {
                sgr.push(if now { on } else { off });
            }
        };
        flag(&mut sgr, was.bold, to.bold, "1", "22");
        flag(&mut sgr, was.italic, to.italic, "3", "23");
        flag(&mut sgr, was.strike, to.strike, "9", "29");
        if was.underline != to.underline {
            sgr.push(match to.underline {
                Underline::None => "24",
                Underline::Single => "4",
                Underline::Double => "4:2",
                Underline::Curly => "4:3",
                Underline::Dotted => "4:4",
                Underline::Dashed => "4:5",
            });
        }
        if was.underline_color != to.underline_color {
            match to.underline_color {
                None => sgr.push("59"),
                Some([r, g, b]) => sgr.push(&format!("58:2::{r}:{g}:{b}")),
            }
        }
        if was.color != to.color {
            sgr.color(to.color, self.colors, 30);
        }
        if was.background != to.background {
            sgr.color(to.background, self.colors, 40);
        }
        out.push(b'm');
    }
}

/// One sequence of what changes about the pen.
struct Sgr<'a> {
    out: &'a mut Vec<u8>,
    first: bool,
}

impl Sgr<'_> {
    fn push(&mut self, what: &str) {
        self.out.extend_from_slice(if std::mem::take(&mut self.first) {
            b"\x1b["
        } else {
            b";"
        });
        self.out.extend_from_slice(what.as_bytes());
    }

    /// The color of characters (`base` 30) or their background (40).
    fn color(&mut self, color: Option<[u8; 3]>, colors: Colors, base: u32) {
        let Some(c @ [r, g, b]) = color else {
            return self.push(&(base + 9).to_string());
        };
        match colors {
            Colors::Full => self.push(&format!("{};2;{r};{g};{b}", base + 8)),
            Colors::Indexed => self.push(&format!("{};5;{}", base + 8, indexed(c))),
            Colors::Sixteen => {
                let n = sixteen(c);
                self.push(&(if n < 8 { base + n } else { base + 60 + n - 8 }).to_string());
            }
        }
    }
}

fn distance(a: [u8; 3], b: [u8; 3]) -> i32 {
    let d = |i: usize| i32::from(a[i]) - i32::from(b[i]);
    d(0) * d(0) + d(1) * d(1) + d(2) * d(2)
}

/// The nearest of xterm's 256 colors.
fn indexed(c: [u8; 3]) -> u32 {
    const STEPS: [u8; 6] = [0, 95, 135, 175, 215, 255];
    let step = |v: u8| (0..6).min_by_key(|&i| STEPS[i].abs_diff(v)).unwrap_or(0);
    let [r, g, b] = c.map(step);
    let cube = [STEPS[r], STEPS[g], STEPS[b]];
    let mean = (u32::from(c[0]) + u32::from(c[1]) + u32::from(c[2])) / 3;
    let gray = ((mean.max(8) - 8 + 5) / 10).min(23);
    if distance(c, [(8 + gray * 10) as u8; 3]) < distance(c, cube) {
        232 + gray
    } else {
        (16 + 36 * r + 6 * g + b) as u32
    }
}

/// The nearest of the 16 colors, as terminals mostly have them.
fn sixteen(c: [u8; 3]) -> u32 {
    const COLORS: [[u8; 3]; 16] = [
        [0, 0, 0],
        [170, 0, 0],
        [0, 170, 0],
        [170, 85, 0],
        [0, 0, 170],
        [170, 0, 170],
        [0, 170, 170],
        [170, 170, 170],
        [85, 85, 85],
        [255, 85, 85],
        [85, 255, 85],
        [255, 255, 85],
        [85, 85, 255],
        [255, 85, 255],
        [85, 255, 255],
        [255, 255, 255],
    ];
    (0..16).min_by_key(|&i| distance(c, COLORS[i as usize])).unwrap_or(7)
}
