//! Draws the page in the display's colors, 16 bits of them, a strip at a time. It uses whole numbers only, as the ESP32-C3
//! has no floating point of its own. The samples for the Raspberry Pi Pico, the Analogue Pocket and the Nintendo DS draw
//! with it too.
use super::page::{CLEAR, CORNERS, Color, FACES, GLYPHS, NODES, Ui};
use ruin_small::{Area, Compiled, Page, St, lines};

pub const W: i32 = Ui::WIDTH;
pub const H: i32 = Ui::HEIGHT;
pub const SCREEN: Area = Area([0, 0, W, H]);

/// Whether the page has the Nintendo DS's colors: five bits each of blue, green and red, and above them one that's 1 where
/// a pixel shows. Else they're what most displays take: red, green and blue, with six bits of green.
const BGR: bool = CLEAR as i64 == 0x8000;
const SHOWN: u16 = if BGR { 0x8000 } else { 0 };

/// `color` over `p`, covering `part` of 15.
fn blend(p: &mut u16, color: Color, part: u8) {
    // Green moves up out of the way, so that the three are mixed at once, in 32 parts.
    const SPREAD: u32 = if BGR { 0x03e0_7c1f } else { 0x07e0_f81f };
    let spread = |c: u32| (c | c << 16) & SPREAD;
    let part = (part as u32 * 34 + 8) >> 4;
    let under = spread(*p as u32);
    let mixed = under.wrapping_add(spread(color as u32).wrapping_sub(under).wrapping_mul(part) >> 5) & SPREAD;
    *p = (mixed | mixed >> 16) as u16 | SHOWN;
}

/// Colors a pixel that's covered by `part` of 15.
fn put(p: &mut u16, color: Color, part: u8) {
    match part {
        0 => {}
        15 => *p = color as u16 | SHOWN,
        _ => blend(p, color, part),
    }
}

/// Pixels to draw in: `area` of the screen, in rows that start `wide` pixels from one another.
pub struct Canvas<'a> {
    pub pixels: &'a mut [u16],
    pub wide: usize,
    pub area: Area,
}

impl Canvas<'_> {
    /// The pixels of a row, from one side of `clip` to the other.
    fn row(&mut self, clip: Area, y: i32) -> &mut [u16] {
        let ([l, t, _, _], [from, _, to, _]) = (self.area.0, clip.0);
        &mut self.pixels[(y - t) as usize * self.wide + (from - l) as usize..][..(to - from) as usize]
    }
}

/// The slice's own `fill` takes a RISC-V chip four instructions a pixel. This takes little more than one.
fn fill(pixels: &mut [u16], color: u16) {
    let (blocks, rest) = pixels.as_chunks_mut::<16>();
    for block in blocks {
        *block = [color; 16];
    }
    rest.fill(color);
}

/// A box with rounded corners, or the part of it in `clip`.
pub fn shape(canvas: &mut Canvas, clip: Area, Area([l, t, r, b]): Area, radius: i32, color: Color) {
    let [x0, y0, x1, y1] = clip.0;
    let corner = CORNERS[radius as usize];
    for y in t.max(y0)..b.min(y1) {
        let row = canvas.row(clip, y);
        // How many rows it is from the box's nearer edge.
        let down = (y - t).min(b - 1 - y);
        let inset = if down < radius { radius } else { 0 };
        for x in 0..inset {
            let part = corner[(down * radius + x) as usize];
            for x in [l + x, r - 1 - x] {
                if (x0..x1).contains(&x) {
                    put(&mut row[(x - x0) as usize], color, part);
                }
            }
        }
        let (a, b) = ((l + inset).max(x0), (r - inset).min(x1));
        if a < b {
            fill(&mut row[(a - x0) as usize..(b - x0) as usize], color as u16 | SHOWN);
        }
    }
}

fn rect(canvas: &mut Canvas, clip: Area, area: Area, st: &St<Color>) {
    let [top, right, bottom, left] = st.border.map(i32::from);
    let (mut inside, mut radius) = (area, st.radius as i32);
    if st.border != [0; 4] {
        shape(canvas, clip, area, radius, st.border_color);
        let [l, t, r, b] = area.0;
        inside = Area([l + left, t + top, r - right, b - bottom]);
        radius = (radius - left).max(0);
    }
    if st.bg != CLEAR {
        shape(canvas, clip, inside, radius, st.bg);
    }
}

/// Draws the letter whose picture starts at `start`.
fn letter(canvas: &mut Canvas, clip: Area, start: usize, x: i32, base: i32, color: Color) {
    let [left, top, w, h] = [0, 1, 2, 3].map(|i| GLYPHS[start + i]);
    let (x, y) = (x + left as i8 as i32, base + top as i8 as i32);
    let (w, h, bytes) = (w as i32, h as i32, (w as usize).div_ceil(2));
    let [x0, y0, x1, y1] = clip.0;
    let (from, to) = ((x0 - x).max(0), (x1 - x).min(w));
    if from >= to {
        return;
    }
    for i in (y0 - y).max(0)..(y1 - y).min(h) {
        let bits = &GLYPHS[start + 4 + i as usize * bytes..][..bytes];
        let row = canvas.row(clip, y + i);
        for j in from..to {
            let two = bits[j as usize / 2];
            let part = if j & 1 == 0 { two >> 4 } else { two & 15 };
            put(&mut row[(x + j - x0) as usize], color, part);
        }
    }
}

/// Draws what's in the canvas's area of the screen.
pub fn draw(page: &Page<Ui>, canvas: &mut Canvas) {
    for i in 0..NODES.len() {
        let (area, clip) = page.shown(i, canvas.area);
        if clip.is_empty() {
            continue;
        }
        // Letters may reach a little past their line.
        let Area([l, t, r, b]) = area;
        if Area([l - 4, t - 8, r + 4, b + 8]).and(clip).is_empty() {
            continue;
        }
        if let Some(st) = page.style(i) {
            if (st.bg != CLEAR || st.border != [0; 4]) && !area.and(clip).is_empty() {
                rect(canvas, clip, area, st);
            }
            continue;
        }
        let st = page.style(page.owner[i] as usize).unwrap();
        let face = &FACES[st.face as usize];
        let (ascent, descent, line) = (face.ascent as i32, face.descent as i32, st.line as i32);
        let mut base = t + (line - ascent - descent) / 2 + ascent;
        lines::<Ui>(page.text(i), st, r - l, |text, _| {
            for (start, x) in face.place(text.chars().filter_map(|c| face.index(c))) {
                letter(canvas, clip, start, l + x, base, st.color);
            }
            base += line;
        });
    }
}

/// Draws an area a strip at a time, giving each to `show`. `pixels` holds one strip.
pub fn strips(page: &Page<Ui>, area: Area, pixels: &mut [u16], show: &mut impl FnMut(Area, &[u16])) {
    let [l, t, r, b] = area.0;
    let wide = (r - l) as usize;
    let tall = (pixels.len() / wide) as i32;
    let mut y = t;
    while y < b {
        let strip = Area([l, y, r, (y + tall).min(b)]);
        let part = &mut pixels[..wide * (strip.0[3] - y) as usize];
        let (pixels, area) = (&mut *part, strip);
        draw(page, &mut Canvas { pixels, wide, area });
        show(strip, part);
        y += tall;
    }
}
