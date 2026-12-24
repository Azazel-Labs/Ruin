//! Draws rows of the page as numbers of colors, as the console's screen shows up to 255 at once. Soft edges need colors
//! between the page's own, which get numbers as they turn up.
use crate::page::*;
use alloc::vec::Vec;
use ruin_small::{Area, NONE, Page, lines};

pub const W: i32 = 240;
pub const H: i32 = 160;

/// The bar that shows how far the list has scrolled.
pub const BAR: Color = 0x59cb;

/// How many lines of tiles are drawn at once, where they're together: more are quicker, and take more of the console's
/// quick memory.
pub const TOGETHER: usize = 3;

/// Their rows of pixels, four to a number, as the screen keeps them.
pub type Band = [[u32; 60]; 8 * TOGETHER];

/// The part of the page with everything but the list, and the list, which the console scrolls. In the list's, rows count
/// from its top.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Layer {
    Rest,
    List,
}

/// The colors on the screen, by number. The first is for pixels that show what's behind.
pub struct Palette {
    pub colors: Vec<Color>,
    /// The number of each color there is, or 0 for one that has none.
    numbers: Vec<u8>,
    /// Each style's background, border and text.
    styles: Vec<[u8; 3]>,
    /// The colors drawn with soft edges, and for each, by the color it's drawn over, its row of `mixes`.
    soft: Vec<(u8, [u16; 256])>,
    /// For how many parts of 15 of a color over another, the number of what that makes, or 0 before it's needed.
    mixes: Vec<Mixes>,
}

type Mixes = [u8; 16];

impl Palette {
    pub fn new() -> Palette {
        let mut p = Palette {
            colors: alloc::vec![0],
            numbers: alloc::vec![0; 1 << 15],
            styles: Vec::new(),
            soft: Vec::new(),
            mixes: alloc::vec![[0; 16]],
        };
        for s in &STYLES {
            let numbers = [s.bg, s.border_color, s.color].map(|c| if c == CLEAR { 0 } else { p.number(c) });
            p.styles.push(numbers);
        }
        p
    }

    /// A color's number, a new one if it's new. Once there's no room, that of the color nearest to it.
    fn number(&mut self, color: Color) -> u8 {
        let color = color & 0x7fff;
        let has = self.numbers[color as usize];
        if has != 0 {
            return has;
        }
        let n = if self.colors.len() < 256 {
            self.colors.push(color);
            (self.colors.len() - 1) as u8
        } else {
            let apart = |c: Color| {
                let part = |at: u32| (c >> at & 31).abs_diff(color >> at & 31) as u32;
                part(0) + 2 * part(5) + part(10)
            };
            (1..256).min_by_key(|&i| apart(self.colors[i])).unwrap_or(1) as u8
        };
        self.numbers[color as usize] = n;
        n
    }

    /// Where a color's rows of `mixes` are.
    fn soft(&mut self, color: u8) -> usize {
        self.soft.iter().position(|s| s.0 == color).unwrap_or_else(|| {
            self.soft.push((color, [0; 256]));
            self.soft.len() - 1
        })
    }

    /// What a soft color makes over another, as far as that's been needed.
    fn mixes(&self, soft: usize, under: u8) -> Mixes {
        self.mixes[self.soft[soft].1[under as usize] as usize]
    }

    /// `a` of 15 parts of a soft color over another.
    #[cold]
    #[inline(never)]
    fn mix(&mut self, soft: usize, under: u8, a: u8) -> u8 {
        let mut row = self.soft[soft].1[under as usize] as usize;
        if row == 0 {
            row = self.mixes.len();
            self.mixes.push([0; 16]);
            self.soft[soft].1[under as usize] = row as u16;
        }
        let (top, below) = (self.colors[self.soft[soft].0 as usize], self.colors[under as usize]);
        // Sixteenths, which divide quicker.
        let a16 = u16::from(a + (a >> 3));
        let part = |at: u32| ((below >> at & 31) * (16 - a16) + (top >> at & 31) * a16) >> 4 << at;
        let made = self.number(part(0) | part(5) | part(10));
        self.mixes[row][a as usize & 15] = made;
        made
    }
}

/// Draws a soft color over what's there. It keeps what that makes over the last color it was drawn over, as that's mostly
/// the next one too.
struct Brush {
    soft: usize,
    under: u8,
    mixes: Mixes,
}

impl Brush {
    fn new(palette: &mut Palette, color: u8) -> Brush {
        let soft = palette.soft(color);
        Brush {
            soft,
            under: 0,
            mixes: palette.mixes(soft, 0),
        }
    }

    /// `a` of 15 parts, over a pixel.
    #[inline(always)]
    fn draw(&mut self, palette: &mut Palette, pixel: &mut u8, a: u8) {
        if a == 0 {
            return;
        }
        if *pixel != self.under {
            self.under = *pixel;
            self.mixes = palette.mixes(self.soft, *pixel);
        }
        let made = &mut self.mixes[a as usize & 15];
        if *made == 0 {
            *made = palette.mix(self.soft, self.under, a);
        }
        *pixel = *made;
    }
}

impl Default for Palette {
    fn default() -> Palette {
        Palette::new()
    }
}

/// Which of each face's letters the first 128 characters are, plus one, worked out as this is compiled.
static ASCII: [[u8; 128]; FACES.len()] = {
    let mut all = [[0; 128]; FACES.len()];
    let mut face = 0;
    while face < all.len() {
        let mut i = 0;
        while i < FACES[face].letters.len() {
            let c = FACES[face].letters[i] as usize;
            if c < 128 {
                all[face][c] = i as u8 + 1;
            }
            i += 1;
        }
        face += 1;
    }
    all
};

fn letter(face: usize, c: char) -> Option<usize> {
    match ASCII[face].get(c as usize) {
        Some(0) | None => FACES[face].index(c),
        Some(i) => Some(*i as usize - 1),
    }
}

const WIDE: usize = W as usize;

struct Target<'a> {
    pixels: &'a mut [u8],
    palette: &'a mut Palette,
    /// The layer's rows it is.
    top: i32,
    bottom: i32,
}

impl Target<'_> {
    fn row(&mut self, y: i32) -> &mut [u8] {
        let at = (y - self.top) as usize * WIDE;
        &mut self.pixels[at..at + WIDE]
    }

    fn fill(&mut self, area: Area, color: u8) {
        let [l, t, r, b] = area.and(Area([0, self.top, W, self.bottom])).0;
        if l < r {
            for y in t..b {
                self.row(y)[l as usize..r as usize].fill(color);
            }
        }
    }

    /// A box with rounded corners.
    fn rounded(&mut self, area: Area, radius: i32, color: u8) {
        let [l, t, r, b] = area.0;
        let radius = radius.min((r - l) / 2).min((b - t) / 2).max(0);
        let corner = CORNERS.get(radius as usize).copied().unwrap_or(&[]);
        if corner.is_empty() || l < 0 || r > W {
            return self.fill(area, color);
        }
        self.fill(Area([l, t + radius, r, b - radius]), color);
        let mut brush = Brush::new(self.palette, color);
        for (i, parts) in corner.chunks_exact(radius as usize).enumerate() {
            for y in [t + i as i32, b - 1 - i as i32] {
                if y < self.top || y >= self.bottom {
                    continue;
                }
                self.fill(Area([l + radius, y, r - radius, y + 1]), color);
                let at = (y - self.top) as usize * WIDE;
                let row = &mut self.pixels[at + l as usize..at + r as usize];
                let last = row.len() - 1;
                for (x, a) in parts.iter().enumerate() {
                    for x in [x, last - x] {
                        brush.draw(self.palette, &mut row[x], *a);
                    }
                }
            }
        }
    }

    fn rect(&mut self, area: Area, style: usize) {
        let (st, [bg, border, _]) = (&STYLES[style], self.palette.styles[style]);
        let mut inside = (area, st.radius as i32);
        if border != 0 {
            self.rounded(area, st.radius as i32, border);
            let ([l, t, r, b], w) = (area.0, st.border.map(i32::from));
            inside = (
                Area([l + w[3], t + w[0], r - w[1], b - w[2]]),
                (st.radius - st.border[3]) as i32,
            );
        }
        if bg != 0 {
            self.rounded(inside.0, inside.1, bg);
        }
    }

    fn text(&mut self, text: &str, style: usize, area: Area) {
        let st = &STYLES[style];
        let face = &FACES[st.face as usize];
        let (ascent, descent, line) = (face.ascent as i32, face.descent as i32, st.line as i32);
        let mut base = area.0[1] + (line - ascent - descent) / 2 + ascent;
        // One line needn't be broken into any.
        if area.0[3] - area.0[1] <= line {
            return self.line(text, style, area.0[0], base);
        }
        lines::<Ui>(text, st, area.0[2] - area.0[0], |text, _| {
            self.line(text, style, area.0[0], base);
            base += line;
        });
    }

    fn line(&mut self, text: &str, style: usize, mut x: i32, base: i32) {
        let face = STYLES[style].face as usize;
        let color = self.palette.styles[style][2];
        let mut brush = Brush::new(self.palette, color);
        for c in text.chars() {
            let Some(n) = letter(face, c) else { continue };
            let glyph = &GLYPHS[FACES[face].starts[n] as usize..];
            let (gx, gy) = (x + glyph[0] as i8 as i32, base + glyph[1] as i8 as i32);
            let (w, h) = (glyph[2] as i32, glyph[3] as i32);
            x += FACES[face].advances[n] as i32;
            let (from, to) = (gy.max(self.top), (gy + h).min(self.bottom));
            if from >= to || w == 0 || gx < 0 || gx + w > W {
                continue;
            }
            let bytes = (w as usize).div_ceil(2);
            let mut bits = &glyph[4 + (from - gy) as usize * bytes..];
            for y in from..to {
                let at = (y - self.top) as usize * WIDE + gx as usize;
                let row = &mut self.pixels[at..at + w as usize];
                let (these, rest) = bits.split_at(bytes);
                bits = rest;
                // Two pixels to a byte.
                for (pair, b) in row.chunks_mut(2).zip(these) {
                    if *b == 0 {
                        continue;
                    }
                    for (pixel, a) in pair.iter_mut().zip([b >> 4, b & 15]) {
                        brush.draw(self.palette, pixel, a);
                    }
                }
            }
        }
    }
}

/// The first node after everything in one. Parents come right before what's in them.
fn after(page: &Page<Ui>, mut i: usize) -> usize {
    while i != 0 {
        if NODES[i].next != NONE {
            return NODES[i].next as usize;
        }
        i = page.owner[i] as usize;
    }
    NODES.len()
}

/// Draws `rows` rows of a layer, from `top`, over whatever the band had.
pub fn draw(page: &Page<Ui>, palette: &mut Palette, band: &mut Band, layer: Layer, top: i32, rows: i32) {
    let view = page.area(LIST);
    let mut target = Target {
        pixels: bytemuck::cast_slice_mut(band),
        palette,
        top,
        bottom: top + rows,
    };
    let bottom = target.bottom;
    let up = if layer == Layer::List { view.0[1] } else { 0 };
    let mut next = 0;
    while next < NODES.len() {
        let i = next;
        next += 1;
        if page.in_list[i] != (layer == Layer::List) {
            // The list's own background and those it's on are behind what's in it, all of it.
            if layer == Layer::List && i <= LIST && after(page, i) > LIST {
                let bg = page.style_number(i).map_or(0, |s| target.palette.styles[s][0]);
                if bg != 0 {
                    target.fill(Area([0, top, W, bottom]), bg);
                }
            }
            continue;
        }
        let area = page.area(i).down(-up);
        // The edges of letters can reach out of their boxes.
        if area.0[1] >= bottom + 2 || area.0[3] <= top - 2 {
            // What's in a row of the list is inside it.
            if page.owner[i] as usize == LIST {
                next = after(page, i);
            }
            continue;
        }
        match page.style_number(i) {
            Some(s) => target.rect(area, s),
            None => {
                let s = page.style_number(page.owner[i] as usize).unwrap_or(0);
                target.text(page.text(i), s, area);
            }
        }
    }
    if layer == Layer::Rest {
        target.fill(view, 0);
    }
}
