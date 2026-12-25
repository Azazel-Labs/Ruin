//! Draws the page in black and white, straight into the screen's memory: a bit a pixel, 1 for white, the leftmost
//! pixel in a byte's top bit, and 52 bytes a row. Grays are patterns of dots.
use crate::page::{CLEAR, Color, FACES, GLYPHS, NODES, Ui};
use ruin_small::{Area, Compiled, Face, St, lines};

pub const W: i32 = Ui::WIDTH;
pub const H: i32 = Ui::HEIGHT;
pub const ALL: Area = Area([0, 0, W, H]);
pub const STRIDE: usize = 52;
pub type Screen = [u8; STRIDE * H as usize];
type Page = ruin_small::Page<Ui>;

fn sqrt(x: f32) -> f32 {
    if x <= 0.0 {
        return 0.0;
    }
    let mut r = f32::from_bits((x.to_bits() >> 1) + 0x1fbd_1df5);
    for _ in 0..3 {
        r = 0.5 * (r + x / r);
    }
    r
}

/// The dots of a gray in a row: `dark` of 16 are black.
fn dots(dark: u8, y: i32) -> u8 {
    const ORDER: [[u8; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];
    let mut bits = 0;
    for (x, order) in ORDER[(y & 3) as usize].iter().enumerate() {
        if *order >= dark {
            bits |= 0x88 >> x;
        }
    }
    bits
}

/// Fills pixels `a` to `b` of a row with a pattern.
fn span(row: &mut [u8], a: i32, b: i32, dots: u8) {
    if a >= b {
        return;
    }
    let (first, last) = (a as usize / 8, (b as usize - 1) / 8);
    let start = 0xffu8 >> (a & 7);
    let end = 0xffu8 << (7 - ((b - 1) & 7));
    let mut put = |i: usize, mask: u8| row[i] = row[i] & !mask | dots & mask;
    if first == last {
        return put(first, start & end);
    }
    put(first, start);
    put(last, end);
    row[first + 1..last].fill(dots);
}

/// How far in a rounded corner's row starts, `y` rows from the box's nearer edge.
fn inset(radius: i32, y: i32) -> i32 {
    if y >= radius {
        return 0;
    }
    let (r, dy) = (radius as f32, radius as f32 - y as f32 - 0.5);
    (r - sqrt(r * r - dy * dy) + 0.5) as i32
}

/// A box with a border and rounded corners. The dots of a gray stay with the box as it scrolls.
fn rect(screen: &mut Screen, clip: Area, Area([l, t, r, b]): Area, st: &St<Color>) {
    let [x0, y0, x1, y1] = clip.0;
    let [top, right, bottom, left] = st.border.map(i32::from);
    let radius = (st.radius as i32).min((r - l) / 2).min((b - t) / 2);
    let within = |x: i32| x.clamp(x0, x1);
    for y in t.max(y0)..b.min(y1) {
        let row = &mut screen[y as usize * STRIDE..][..STRIDE];
        let i = inset(radius, (y - t).min(b - 1 - y));
        // The border's outer edges, then its inner ones.
        let (a, d) = (within(l + i), within(r - i));
        let (c, e) = if y < t + top || y >= b - bottom {
            (d, d)
        } else {
            let i = inset(radius - left, (y - t - top).min(b - bottom - 1 - y));
            (within(l + left + i), within(r - right - i))
        };
        if st.border != [0; 4] {
            let dots = dots(st.border_color, y - t);
            span(row, a, c, dots);
            span(row, e, d, dots);
        }
        if st.bg != CLEAR {
            span(row, c, e, dots(st.bg, y - t));
        }
    }
}

fn letter(screen: &mut Screen, clip: Area, face: &Face, c: char, x: i32, base: i32, ink: bool) {
    let Some(at) = face.index(c).map(|i| face.starts[i] as usize) else {
        return;
    };
    let [left, top, w, h] = [GLYPHS[at], GLYPHS[at + 1], GLYPHS[at + 2], GLYPHS[at + 3]];
    let (x, y) = (x + (left as i8) as i32, base + (top as i8) as i32);
    let (w, bytes) = (w as i32, (w as usize).div_ceil(8));
    let [x0, y0, x1, y1] = clip.0;
    if x >= x1 || x + w <= x0 {
        return;
    }
    // A bit for each of the 32 pixels from the byte the letter starts in.
    let start = x & !7;
    let mut mask = u32::MAX;
    if x0 > start {
        mask &= u32::MAX >> (x0 - start).min(31);
    }
    if x1 < start + 32 {
        mask &= !(u32::MAX >> (x1 - start).max(0));
    }
    for i in (y0 - y).max(0)..(h as i32).min(y1 - y) {
        let from = &GLYPHS[at + 4 + i as usize * bytes..][..bytes];
        let mut bits = 0u32;
        for (k, b) in from.iter().enumerate() {
            bits |= (*b as u32) << (24 - 8 * k);
        }
        bits = bits >> (x & 7) & mask;
        for (k, b) in bits.to_be_bytes().into_iter().enumerate() {
            let to = start / 8 + k as i32;
            if b != 0 && (0..STRIDE as i32).contains(&to) {
                let p = &mut screen[(y + i) as usize * STRIDE + to as usize];
                *p = if ink { *p & !b } else { *p | b };
            }
        }
    }
}

/// Draws what's in `clip`.
pub fn draw(page: &Page, screen: &mut Screen, clip: Area) {
    for i in 0..NODES.len() {
        let (area, clip) = page.shown(i, clip);
        if area.and(clip).is_empty() {
            continue;
        }
        if let Some(st) = page.style(i) {
            if st.bg != CLEAR || st.border != [0; 4] {
                rect(screen, clip, area, st);
            }
            continue;
        }
        let st = page.style(page.owner[i] as usize).unwrap();
        let face = &FACES[st.face as usize];
        let (ascent, descent, line) = (face.ascent as i32, face.descent as i32, st.line as i32);
        let mut base = area.0[1] + (line - ascent - descent) / 2 + ascent;
        lines::<Ui>(page.text(i), st, area.0[2] - area.0[0], |text, _| {
            let mut x = area.0[0];
            for c in text.chars() {
                letter(screen, clip, face, c, x, base, st.color > 8);
                x += face.advance(c);
            }
            base += line;
        });
    }
    // Where the list has scrolled to.
    if let Some(thumb) = page.thumb() {
        let [a, top, b, bottom] = clip.and(thumb).0;
        for y in top..bottom {
            span(&mut screen[y as usize * STRIDE..][..STRIDE], a, b, 0);
        }
    }
}
