//! The page in real pixels, in a terminal that shows pictures: Kitty's graphics protocol
//! (<https://sw.kovidgoyal.net/kitty/graphics-protocol/>), or the Sixel of DEC's terminals, which many have again.
//!
//! The screen is tiles of a few cells each. A frame is drawn by the CPU renderer, which says what it drew again, and the
//! tiles that look different from what the terminal has are sent, each a picture of its own.

use ruin_css::sort::Sort as _;
use std::collections::HashMap;
use std::io::Write as _;
use std::ops::Range;

use super::base64;
use crate::document::{Damage, DisplayList, ListChange, ScaledList};
use crate::paint::cpu;
use crate::style::values::Color;
use crate::text::TextEngine;

/// How a terminal takes pictures.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    Kitty,
    Sixel,
}

/// The columns of a tile.
const COLUMNS: usize = 12;

/// Kitty takes its pictures in pieces this long.
const PIECE: usize = 4096;

/// The numbers of the pictures on Kitty's screen start here, so another program's aren't taken for them.
const FIRST: usize = 0x52_7500;

/// How the screen is measured.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Grid {
    pub columns: usize,
    pub rows: usize,
    /// A cell in pixels.
    pub cell: (u32, u32),
    /// Device pixels to a CSS pixel.
    pub scale: f32,
}

impl Grid {
    /// The page's part of a screen of so many columns and rows. Sixels leave its last row free: many terminals scroll
    /// when a picture reaches it.
    pub(crate) fn new(kind: Kind, (columns, rows): (usize, usize), cell: (u32, u32)) -> Grid {
        let rows = match kind {
            Kind::Sixel => rows.saturating_sub(1).max(1),
            Kind::Kitty => rows,
        };
        Grid {
            columns,
            rows,
            cell,
            // As big as the terminal's own text, which its user picked the size of.
            scale: (cell.1 as f32 / 16.0).max(0.5),
        }
    }

    fn pixels(&self) -> (u32, u32) {
        (self.columns as u32 * self.cell.0, self.rows as u32 * self.cell.1)
    }
}

pub(crate) struct Pixels {
    pub kind: Kind,
    grid: Grid,
    renderer: cpu::Renderer,
    list: ScaledList,
    /// The next frame is drawn whole.
    whole: bool,
    /// What the terminal shows; empty when that isn't known.
    shown: Vec<u8>,
    /// The color of the row under the page.
    below: [u8; 3],
    /// How many rows a tile has.
    rows: usize,
    /// Which of its two numbers each tile's picture has: the next goes over it with the other, and then it's deleted.
    turns: Vec<bool>,
}

impl Pixels {
    pub(crate) fn new(kind: Kind, grid: Grid) -> Pixels {
        // Sixels are six pixels high: a tile is a whole number of them, so none reaches into the next.
        let rows = (3..=6).find(|r| (*r * grid.cell.1).is_multiple_of(6)).unwrap_or(6) as usize;
        Pixels {
            kind,
            grid,
            renderer: cpu::Renderer::new(),
            list: ScaledList::new(),
            whole: true,
            shown: Vec::new(),
            below: [0; 3],
            rows,
            turns: vec![false; grid.columns.div_ceil(COLUMNS) * grid.rows.div_ceil(rows)],
        }
    }

    /// The page's fonts are others now.
    pub(crate) fn forget_page(&mut self) {
        self.renderer = cpu::Renderer::new();
        self.list.forget();
        self.whole = true;
    }

    /// The screen isn't what was sent to it any more.
    pub(crate) fn forget(&mut self) {
        self.shown.clear();
    }

    /// Takes the pictures off the terminal, and lets it forget them.
    pub(crate) fn clear(&mut self, out: &mut Vec<u8>) {
        if self.kind == Kind::Kitty {
            out.extend_from_slice(b"\x1b_Ga=d,d=A,q=2\x1b\\");
        }
        self.forget();
    }

    /// Writes what turns the screen into the frame `list`, scrolled by `scroll` CSS pixels, over `under`.
    pub(crate) fn show(
        &mut self,
        (list, damage): (&DisplayList, &Damage),
        engine: &mut TextEngine,
        scroll: f32,
        under: [u8; 3],
        out: &mut Vec<u8>,
    ) {
        profiling::scope!("ruin draw for a terminal");
        let scale = self.grid.scale;
        let ranges: Option<Vec<Range<usize>>> = match self.list.update(list, damage, scale) {
            ListChange::Time(_) => Some(Vec::new()),
            ListChange::Patch(_, ranges) => Some(ranges.to_vec()),
            ListChange::Full(_) | ListChange::Splice(..) => None,
        };
        let Some((list, _)) = self.list.get() else { return };
        let [r, g, b] = under.map(|c| f32::from(c) / 255.0);
        self.renderer.set_backdrop(Color::rgba(r, g, b, 1.0));
        let size = self.grid.pixels();
        self.renderer.set_view(size, (0.0, (scroll * scale).round()));
        let ranges = ranges.filter(|_| !std::mem::take(&mut self.whole));
        self.renderer.render(list, engine, ranges.as_deref());

        let (across, down) = (self.grid.columns.div_ceil(COLUMNS), self.grid.rows.div_ceil(self.rows));
        let fresh = self.shown.is_empty();
        let mut again = vec![fresh; across * down];
        let (tw, th) = (COLUMNS as u32 * self.grid.cell.0, self.rows as u32 * self.grid.cell.1);
        for (x, y, w, h) in self.renderer.redrawn() {
            for row in y / th..(y + h).div_ceil(th).min(down as u32) {
                for column in x / tw..(x + w).div_ceil(tw).min(across as u32) {
                    again[row as usize * across + column as usize] = true;
                }
            }
        }
        let image = &self.renderer.image().pixels;
        if fresh {
            self.shown = vec![0; image.len()];
        }
        let stride = size.0 as usize * 4;
        let start = out.len();
        out.extend_from_slice(b"\x1b[?2026h");
        let begun = out.len();
        let corner = (size.1 as usize - 1) * stride;
        let below = [image[corner], image[corner + 1], image[corner + 2]];
        if self.kind == Kind::Sixel && (fresh || below != self.below) {
            // What the last sixels don't reach goes on in the page's color, and the last tiles over it again.
            self.below = below;
            let [r, g, b] = below;
            for row in [self.grid.rows, self.grid.rows + 1] {
                _ = write!(out, "\x1b[{row};1H\x1b[48;2;{r};{g};{b}m\x1b[2K\x1b[0m");
            }
            again[across * (down - 1)..].fill(true);
        }
        let covered = out.len() > begun;
        let mut tile = Vec::new();
        for i in (0..again.len()).filter(|&i| again[i]) {
            let (column, mut row) = (i % across * COLUMNS, i / across * self.rows);
            let columns = COLUMNS.min(self.grid.columns - column);
            let mut rows = self.rows.min(self.grid.rows - row);
            if self.kind == Kind::Sixel && rows < self.rows {
                // One that isn't whole sixels high goes past the last row, and the terminal scrolls to show it: the
                // last tiles go over part of those above instead.
                (row, rows) = (self.grid.rows.saturating_sub(self.rows), self.rows.min(self.grid.rows));
            }
            let (x, y) = (column * self.grid.cell.0 as usize, row * self.grid.cell.1 as usize);
            let (w, h) = (columns * self.grid.cell.0 as usize, rows * self.grid.cell.1 as usize);
            let h = match self.kind {
                Kind::Sixel if row + rows == self.grid.rows => h / 6 * 6,
                _ => h,
            };
            let line = |line: usize| (y + line) * stride + x * 4..(y + line) * stride + (x + w) * 4;
            let erased = covered && row + rows == self.grid.rows;
            if !fresh && !erased && (0..h).all(|l| image[line(l)] == self.shown[line(l)]) {
                continue;
            }
            tile.clear();
            for l in 0..h {
                let pixels = &image[line(l)];
                self.shown[line(l)].copy_from_slice(pixels);
                tile.extend(pixels.as_chunks::<4>().0.iter().map(|p| [p[0], p[1], p[2]]));
            }
            _ = write!(out, "\x1b[{};{}H", row + 1, column + 1);
            match self.kind {
                Kind::Sixel => sixel(&tile, w, out),
                Kind::Kitty => {
                    let turn = &mut self.turns[i];
                    let id = |turn: bool| FIRST + 2 * i + usize::from(turn);
                    let was = id(*turn);
                    *turn = !*turn;
                    kitty(&tile, (w, h), (columns, rows), id(*turn), out);
                    if !fresh {
                        _ = write!(out, "\x1b_Ga=d,d=I,i={was},q=2\x1b\\");
                    }
                }
            }
        }
        match out.len() == begun {
            true => out.truncate(start),
            false => out.extend_from_slice(b"\x1b[?2026l"),
        }
    }
}

/// A picture of `w` by `h` pixels as Kitty takes it, at the cursor, over so many cells.
fn kitty(pixels: &[[u8; 3]], (w, h): (usize, usize), cells: (usize, usize), id: usize, out: &mut Vec<u8>) {
    let mut png = Vec::new();
    let mut encoder = png::Encoder::new(&mut png, w as u32, h as u32);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_compression(png::Compression::Fast);
    // Writing to memory doesn't fail.
    if let Ok(mut writer) = encoder.write_header() {
        _ = writer.write_image_data(pixels.as_flattened());
    }
    let mut text = Vec::new();
    base64(&png, &mut text);
    let last = text.len().div_ceil(PIECE).saturating_sub(1);
    for (i, piece) in text.chunks(PIECE).enumerate() {
        let more = u8::from(i < last);
        _ = match i {
            0 => write!(
                out,
                "\x1b_Ga=T,f=100,i={id},p=1,q=2,C=1,c={},r={},m={more};",
                cells.0, cells.1
            ),
            _ => write!(out, "\x1b_Gm={more};"),
        };
        out.extend_from_slice(piece);
        out.extend_from_slice(b"\x1b\\");
    }
}

/// A picture `w` pixels wide as Sixel, at the cursor.
fn sixel(pixels: &[[u8; 3]], w: usize, out: &mut Vec<u8>) {
    let (palette, indices) = palette(pixels);
    // What isn't drawn stays as it was; the pixels are square.
    _ = write!(out, "\x1bP0;1;0q\"1;1;{w};{}", pixels.len() / w);
    for (i, [r, g, b]) in palette.iter().enumerate() {
        _ = write!(out, "#{i};2;{r};{g};{b}");
    }
    let mut masks: Vec<Vec<u8>> = vec![Vec::new(); palette.len()];
    for (n, band) in indices.chunks(w * 6).enumerate() {
        if n > 0 {
            out.push(b'-');
        }
        let mut used = Vec::new();
        for (at, &i) in band.iter().enumerate() {
            let mask = &mut masks[usize::from(i)];
            if mask.is_empty() {
                mask.resize(w, 0);
                used.push(i);
            }
            mask[at % w] |= 1 << (at / w);
        }
        for (n, &i) in used.iter().enumerate() {
            if n > 0 {
                out.push(b'$');
            }
            _ = write!(out, "#{i}");
            let mask = &mut masks[usize::from(i)];
            let end = mask.iter().rposition(|m| *m != 0).map_or(0, |i| i + 1);
            for run in mask[..end].chunk_by(|a, b| a == b) {
                let letter = run[0] + b'?';
                match run.len() {
                    n @ 4.. => {
                        _ = write!(out, "!{n}");
                        out.push(letter);
                    }
                    n => out.resize(out.len() + n, letter),
                }
            }
            mask.clear();
        }
    }
    out.extend_from_slice(b"\x1b\\");
}

/// The colors of a picture, at most 256, in hundredths as Sixel has them, and which each pixel has.
fn palette(pixels: &[[u8; 3]]) -> (Vec<[u8; 3]>, Vec<u8>) {
    let hundredths = |c: [u8; 3]| c.map(|c| ((u32::from(c) * 100 + 127) / 255) as u8);
    let mut counts: HashMap<[u8; 3], u32> = HashMap::new();
    for p in pixels {
        *counts.entry(hundredths(*p)).or_default() += 1;
    }
    let mut colors: Vec<([u8; 3], u32)> = counts.into_iter().collect();
    colors.sort_unstable();
    // Boxes of colors, the one that says most about the picture halved until there are enough.
    let mut boxes: Vec<Vec<([u8; 3], u32)>> = Vec::new();
    if colors.len() <= 256 {
        boxes.extend(colors.into_iter().map(|c| vec![c]));
    } else {
        boxes.push(colors);
        while boxes.len() < 256 {
            let widest = |b: &[([u8; 3], u32)]| {
                (0..3)
                    .map(|c| {
                        let most = b.iter().map(|(p, _)| p[c]).max().unwrap_or(0);
                        let least = b.iter().map(|(p, _)| p[c]).min().unwrap_or(0);
                        (most - least, c)
                    })
                    .max()
                    .unwrap_or((0, 0))
            };
            let weigh = |b: &Vec<([u8; 3], u32)>| {
                let wide = u64::from(widest(b).0);
                let many: u64 = b.iter().map(|(_, n)| u64::from(*n)).sum();
                wide * wide * (many.isqrt() + 1)
            };
            let Some(i) = (0..boxes.len())
                .filter(|&i| boxes[i].len() > 1)
                .max_by_key(|&i| weigh(&boxes[i]))
            else {
                break;
            };
            let mut one = boxes.swap_remove(i);
            let channel = widest(&one).1;
            one.order_by_key(|(c, _)| (c[channel], *c));
            let all: u64 = one.iter().map(|(_, n)| u64::from(*n)).sum();
            let mut so_far = 0;
            let half = one
                .iter()
                .position(|(_, n)| {
                    so_far += u64::from(*n);
                    so_far * 2 >= all
                })
                .unwrap_or(0);
            let other = one.split_off((half + 1).min(one.len() - 1));
            boxes.extend([one, other]);
        }
    }
    let mut which: HashMap<[u8; 3], u8> = HashMap::new();
    let mut palette = Vec::with_capacity(boxes.len());
    for (i, one) in boxes.iter().enumerate() {
        let all: u32 = one.iter().map(|(_, n)| n).sum::<u32>().max(1);
        palette.push([0, 1, 2].map(|c| {
            let sum: u32 = one.iter().map(|(p, n)| u32::from(p[c]) * n).sum();
            ((sum + all / 2) / all) as u8
        }));
        which.extend(one.iter().map(|(p, _)| (*p, i as u8)));
    }
    let indices = pixels.iter().map(|p| which[&hundredths(*p)]).collect();
    (palette, indices)
}

#[cfg(test)]
mod tests;
