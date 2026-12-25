//! Draws the page on a sheet of black and white dots, a part of it at a time, and turns that part on its side for the
//! panel. A gray is a pattern of dots, the same one Ruin itself makes.
use crate::ink::{ROWS, WORDS, Wanted};
use crate::page::{CLEAR, CORNERS, Color, FACES, GLYPHS, NODES, Ui};
use alloc::vec;
use alloc::vec::Vec;
use ruin_small::epaper::is_lit;
use ruin_small::{Area, Compiled, Face, Page, St, lines};

pub const SCREEN: Area = Area([0, 0, Ui::WIDTH, Ui::HEIGHT]);

/// The bytes of a row of the page.
const STRIDE: usize = (Ui::WIDTH as usize).div_ceil(8);

/// The page in black and white, a bit for each dot, 1 for white, with the leftmost in a byte's highest bit. All of the
/// list is drawn again for each step it scrolls, so this works on eight dots at a time.
pub struct Sheet(Vec<u8>);

impl Sheet {
    /// All white.
    pub fn new() -> Sheet {
        Sheet(vec![0xff; STRIDE * Ui::HEIGHT as usize])
    }

    pub fn bytes(&self) -> &[u8] {
        &self.0
    }

    pub fn get(&self, x: usize, y: usize) -> u8 {
        self.0[y * STRIDE + x / 8] >> (7 - x % 8) & 1
    }

    /// Gives the dots from one to before another in a row the dots of a color.
    pub fn fill(&mut self, [from, to]: [i32; 2], y: i32, color: Color) {
        let dots = pattern(color, y);
        let row = &mut self.0[y as usize * STRIDE..][..STRIDE];
        let (first, last) = (from as usize / 8, (to as usize - 1) / 8);
        // Which dots of the first byte and the last are in it.
        let (head, tail) = (0xff >> (from % 8), 0xff << (7 - (to - 1) % 8));
        if first == last {
            put(&mut row[first], head & tail, dots);
            return;
        }
        put(&mut row[first], head, dots);
        row[first + 1..last].fill(dots);
        put(&mut row[last], tail, dots);
    }

    /// Gives the dots that are set in `shape`, from `x` on in a row, the dots of a color, if they're between `from` and `to`.
    fn stamp(&mut self, x: i32, y: i32, shape: &[u8], [from, to]: [i32; 2], color: Color) {
        let dots = pattern(color, y);
        let row = &mut self.0[y as usize * STRIDE..][..STRIDE];
        for (x, &eight) in (x..).step_by(8).zip(shape) {
            let (before, after) = ((from - x).clamp(0, 8), (x + 8 - to).clamp(0, 8));
            let eight = u32::from(eight) & 0xff >> before & 0xff << after;
            // They're in two bytes, unless they happen to start on one.
            let [.., left, right] = (eight << (8 - (x & 7))).to_be_bytes();
            let at = x >> 3;
            if left != 0 {
                put(&mut row[at as usize], left, dots);
            }
            if right != 0 {
                put(&mut row[(at + 1) as usize], right, dots);
            }
        }
    }
}

impl Default for Sheet {
    fn default() -> Sheet {
        Sheet::new()
    }
}

/// Changes some dots of a byte.
fn put(byte: &mut u8, which: u8, dots: u8) {
    *byte = *byte & !which | dots & which;
}

/// Eight dots of a color in a row, which repeat all along it.
fn pattern(color: Color, y: i32) -> u8 {
    match color {
        0 => 0,
        64 => 0xff,
        _ => (0..8).fold(0, |dots, x| dots << 1 | u8::from(is_lit(color, x, y as u32))),
    }
}

fn fill(sheet: &mut Sheet, [from, to]: [i32; 2], y: i32, clip: Area, color: Color) {
    let (from, to) = (from.max(clip.0[0]), to.min(clip.0[2]));
    if from < to && color != CLEAR {
        sheet.fill([from, to], y, color);
    }
}

/// The dots of a box with rounded corners that are on a row: from the first to past the last.
fn across(Area([l, t, r, b]): Area, radius: i32, y: i32) -> [i32; 2] {
    if y < t || y >= b {
        return [r, r];
    }
    // How many rows it is from the box's nearer edge.
    let down = (y - t).min(b - 1 - y);
    // The dots at each end that the corner covers less than half of.
    let inset = if down < radius {
        let row = &CORNERS[radius as usize][(down * radius) as usize..][..radius as usize];
        row.iter().take_while(|c| **c < 8).count() as i32
    } else {
        0
    };
    [l + inset, (r - inset).max(l + inset)]
}

fn rect(sheet: &mut Sheet, area: Area, clip: Area, st: &St<Color>) {
    let [l, t, r, b] = area.0;
    let [top, right, bottom, left] = st.border.map(i32::from);
    let radius = st.radius as i32;
    let inside = Area([l + left, t + top, r - right, b - bottom]);
    for y in t.max(clip.0[1])..b.min(clip.0[3]) {
        let [from, to] = across(area, radius, y);
        let [in_from, in_to] = across(inside, (radius - left).max(0), y);
        // With nothing inside on this row, all of it is border.
        let [in_from, in_to] = if in_from < in_to { [in_from, in_to] } else { [to; 2] };
        fill(sheet, [from, in_from], y, clip, st.border_color);
        fill(sheet, [in_from, in_to], y, clip, st.bg);
        fill(sheet, [in_to, to], y, clip, st.border_color);
    }
}

fn letter(sheet: &mut Sheet, face: &Face, letter: usize, [x, base]: [i32; 2], clip: Area, color: Color) {
    let start = face.starts[letter] as usize;
    let [left, top, w, h] = [0, 1, 2, 3].map(|i| GLYPHS[start + i]);
    let (x, y) = (x + left as i8 as i32, base + top as i8 as i32);
    let wide = (w as usize).div_ceil(8);
    let [l, t, r, b] = clip.0;
    if x >= r || x + w as i32 <= l {
        return;
    }
    for i in (t - y).max(0)..(h as i32).min(b - y) {
        let row = &GLYPHS[start + 4 + i as usize * wide..][..wide];
        sheet.stamp(x, y + i, row, [l, r], color);
    }
}

/// Draws what's in a part of the screen. Its body covers the sheet, so nothing of what was there is left. `shaped` says
/// where an element is while it's on its way from one shape to another.
pub fn draw(page: &Page<Ui>, sheet: &mut Sheet, part: Area, shaped: impl Fn(usize, Area) -> Area) {
    let part = part.and(SCREEN);
    for i in 0..NODES.len() {
        let (area, clip) = page.shown(i, part);
        if clip.is_empty() {
            continue;
        }
        if let Some(st) = page.style(i) {
            let area = shaped(i, area);
            if (st.bg != CLEAR || st.border != [0; 4]) && !area.and(clip).is_empty() {
                rect(sheet, area, clip, st);
            }
            continue;
        }
        // Letters may reach a little past their line.
        let Area([l, t, r, b]) = area;
        if Area([l - 4, t - 8, r + 4, b + 8]).and(clip).is_empty() {
            continue;
        }
        let st = page.style(page.owner[i] as usize).unwrap();
        let face = &FACES[st.face as usize];
        let (ascent, descent, line) = (face.ascent as i32, face.descent as i32, st.line as i32);
        // The half of a dot that's left over goes above the letters, which is where Ruin's own rounding puts it.
        let mut base = t + (line - ascent - descent + 1).div_euclid(2) + ascent;
        lines::<Ui>(page.text(i), st, r - l, |text, _| {
            let mut x = l;
            for at in text.chars().filter_map(|c| face.index(c)) {
                letter(sheet, face, at, [x, base], clip, st.color);
                x += face.advances[at] as i32;
            }
            base += line;
        });
    }
}

/// The bar that shows how far the list has scrolled.
pub fn thumb(sheet: &mut Sheet, area: Area, part: Area) {
    let clip = part.and(SCREEN);
    for y in area.0[1].max(clip.0[1])..area.0[3].min(clip.0[3]) {
        fill(sheet, [area.0[0], area.0[2]], y, clip, 0);
    }
}

/// Eight rows of eight dots, on their side: what was the leftmost column, from the top down, is the first row.
fn turn([a, b, c, d, e, f, g, h]: [u8; 8]) -> [u8; 8] {
    // First in squares of four, two halves apart, as the chip has registers of 32 bits.
    let half = |four: [u8; 4]| {
        let mut x = u32::from_be_bytes(four);
        for (by, mask) in [(7, 0x00aa_00aa), (14, 0x0000_cccc)] {
            let swap = (x ^ x >> by) & mask;
            x ^= swap ^ swap << by;
        }
        x
    };
    let (top, bottom) = (half([a, b, c, d]), half([e, f, g, h]));
    let left = top & 0xf0f0_f0f0 | bottom >> 4 & 0x0f0f_0f0f;
    let right = top << 4 & 0xf0f0_f0f0 | bottom & 0x0f0f_0f0f;
    let ([a, b, c, d], [e, f, g, h]) = (left.to_be_bytes(), right.to_be_bytes());
    [a, b, c, d, e, f, g, h]
}

/// Has the panel show a part of the sheet. The page stands upright and the panel lies on its left side, so the page's
/// leftmost column is the panel's last row, and the page's top is where the panel's rows start.
pub fn show(sheet: &Sheet, part: Area, wanted: &Wanted) {
    let [l, t, r, b] = part.and(SCREEN).0;
    if l >= r || t >= b {
        return;
    }
    let (first, last) = (t as usize / 32, (b as usize).div_ceil(32));
    for column in l as usize / 8..(r as usize).div_ceil(8) {
        let mut rows = [[0u32; WORDS]; 8];
        for word in first..last {
            for quarter in 0..4 {
                let top = word * 32 + quarter * 8;
                let block = core::array::from_fn(|i| sheet.0[(top + i) * STRIDE + column]);
                for (row, byte) in rows.iter_mut().zip(turn(block)) {
                    row[word] = row[word] << 8 | u32::from(byte);
                }
            }
        }
        for (i, row) in rows.iter().enumerate() {
            if let Some(y) = (ROWS - 1).checked_sub(column * 8 + i) {
                wanted.set(y, first, &row[first..last]);
            }
        }
    }
}
