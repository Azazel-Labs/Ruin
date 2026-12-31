//! Draws a page in colors of 16 bits, in memory, a part of the screen at a time. It uses whole numbers only, as many small
//! chips have no floating point of their own.
//!
//! What a device can do better than its processor goes in a [`Brush`]. Sending the pixels to the screen isn't in here, as
//! that's more than a step that one device does quicker than another: a device cuts what changed into strips that suit it,
//! with [`Area::rows`] or [`Area::columns`], draws each in memory of its choice, and can send one while it draws the next.
use crate::{Area, Compiled, Page, St, lines};

/// A page's kind of color, where it has 16 bits.
pub trait Color: Copy + PartialEq + 'static {
    /// Its bits, moved apart so that there's room above each of the three: green goes up, out of the way.
    const SPREAD: u32;
    /// What a pixel has besides its color.
    const SHOWN: u16;
    fn bits(self) -> u16;
}

/// What most displays take: five bits of red, six of green and five of blue.
impl Color for i32 {
    const SPREAD: u32 = 0x07e0_f81f;
    const SHOWN: u16 = 0;

    fn bits(self) -> u16 {
        self as u16
    }
}

/// The Nintendo DS's: five bits each of blue, green and red, and above them one that's 1 where a pixel shows.
impl Color for u16 {
    const SPREAD: u32 = 0x03e0_7c1f;
    const SHOWN: u16 = 0x8000;

    fn bits(self) -> u16 {
        self | 0x8000
    }
}

/// `color` over `p`, covering `part` of 15.
fn blend<C: Color>(p: &mut u16, color: C, part: u8) {
    // The three are mixed at once, in 32 parts.
    let spread = |c: u32| (c | c << 16) & C::SPREAD;
    let part = (part as u32 * 34 + 8) >> 4;
    let under = spread(*p as u32);
    let mixed = under.wrapping_add(spread(color.bits() as u32).wrapping_sub(under).wrapping_mul(part) >> 5) & C::SPREAD;
    *p = (mixed | mixed >> 16) as u16 | C::SHOWN;
}

/// Colors a pixel that's covered by `part` of 15.
fn put<C: Color>(p: &mut u16, color: C, part: u8) {
    match part {
        0 => {}
        15 => *p = color.bits(),
        _ => blend(p, color, part),
    }
}

/// Pixels to draw in: `area` of the screen, in rows that start `wide` pixels from one another.
pub struct Canvas<'a> {
    pub pixels: &'a mut [u16],
    pub wide: usize,
    pub area: Area,
}

impl<'a> Canvas<'a> {
    /// The start of some memory, with an area's rows right after one another.
    pub fn new(pixels: &'a mut [u16], area: Area) -> Canvas<'a> {
        let [l, t, r, b] = area.0;
        let wide = (r - l) as usize;
        Canvas {
            pixels: &mut pixels[..wide * (b - t) as usize],
            wide,
            area,
        }
    }

    /// The pixels of a row, from one side of `clip` to the other.
    pub fn row(&mut self, clip: Area, y: i32) -> &mut [u16] {
        let ([l, t, _, _], [from, _, to, _]) = (self.area.0, clip.0);
        &mut self.pixels[(y - t) as usize * self.wide + (from - l) as usize..][..(to - from) as usize]
    }
}

/// The picture of a letter, and where it goes.
#[derive(Clone, Copy)]
pub struct Letter<'a> {
    pub area: Area,
    /// How much of each pixel it covers, of 15: two pixels to a byte, the left one first, and whole bytes to a row.
    pub parts: &'a [u8],
}

/// The steps that most of the drawing is made of. A device that has something quicker for one than its processor says so in
/// its own `Brush`, and leaves out the others. It has to make the same pixels.
pub trait Brush<C: Color> {
    /// Gives a part of the canvas a color. All of the part is in the canvas, and not empty.
    fn fill(&mut self, canvas: &mut Canvas, part: Area, color: C) {
        for y in part.0[1]..part.0[3] {
            fill(canvas.row(part, y), color.bits());
        }
    }

    /// Draws a letter over what's there, or as much of it as is in `clip`, which is in the canvas.
    fn letter(&mut self, canvas: &mut Canvas, clip: Area, letter: Letter, color: C) {
        let [x, y, r, b] = letter.area.0;
        let [x0, y0, x1, y1] = clip.0;
        let bytes = ((r - x) as usize).div_ceil(2);
        let (from, to) = (x0.max(x), x1.min(r));
        if from >= to {
            return;
        }
        for y in y0.max(y)..y1.min(b) {
            let parts = &letter.parts[(y - letter.area.0[1]) as usize * bytes..][..bytes];
            let row = canvas.row(clip, y);
            for at in from..to {
                let j = at - x;
                let two = parts[j as usize / 2];
                let part = if j & 1 == 0 { two >> 4 } else { two & 15 };
                put(&mut row[(at - x0) as usize], color, part);
            }
        }
    }
}

/// The brush of a device that has nothing quicker.
pub struct Processor;

impl<C: Color> Brush<C> for Processor {}

/// The slice's own `fill` takes a RISC-V chip four instructions a pixel. This takes little more than one.
fn fill(pixels: &mut [u16], color: u16) {
    let (blocks, rest) = pixels.as_chunks_mut::<16>();
    for block in blocks {
        *block = [color; 16];
    }
    rest.fill(color);
}

/// A box with rounded corners, or the part of it in `clip`.
pub fn shape<U: Compiled<Color: Color>>(
    brush: &mut impl Brush<U::Color>,
    canvas: &mut Canvas,
    clip: Area,
    area: Area,
    radius: i32,
    color: U::Color,
) {
    let (Area([l, t, r, b]), [x0, y0, x1, y1]) = (area, clip.0);
    let corner = U::CORNERS[radius as usize];
    let mut y = t.max(y0);
    while y < b.min(y1) {
        // The rows with no corners in them are one part.
        let (mut inset, mut next) = (0, (b - radius).min(y1));
        // How many rows it is from the box's nearer edge.
        let down = (y - t).min(b - 1 - y);
        if down < radius {
            (inset, next) = (radius, y + 1);
            let row = canvas.row(clip, y);
            for x in 0..radius {
                let part = corner[(down * radius + x) as usize];
                for x in [l + x, r - 1 - x] {
                    if (x0..x1).contains(&x) {
                        put(&mut row[(x - x0) as usize], color, part);
                    }
                }
            }
        }
        let part = Area([(l + inset).max(x0), y, (r - inset).min(x1), next]);
        if part.0[0] < part.0[2] {
            brush.fill(canvas, part, color);
        }
        y = next;
    }
}

fn rect<U: Compiled<Color: Color>>(
    brush: &mut impl Brush<U::Color>,
    canvas: &mut Canvas,
    clip: Area,
    area: Area,
    st: &St<U::Color>,
) {
    let [top, right, bottom, left] = st.border.map(i32::from);
    let (mut inside, mut radius) = (area, st.radius as i32);
    if st.border != [0; 4] {
        shape::<U>(brush, canvas, clip, area, radius, st.border_color);
        let [l, t, r, b] = area.0;
        inside = Area([l + left, t + top, r - right, b - bottom]);
        radius = (radius - left).max(0);
    }
    if st.bg != U::CLEAR {
        shape::<U>(brush, canvas, clip, inside, radius, st.bg);
    }
}

/// Draws what's in the canvas's area of the screen.
pub fn draw<U: Compiled<Color: Color>>(page: &Page<U>, canvas: &mut Canvas, brush: &mut impl Brush<U::Color>) {
    for i in 0..U::NODES.len() {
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
            if (st.bg != U::CLEAR || st.border != [0; 4]) && !area.and(clip).is_empty() {
                rect::<U>(brush, canvas, clip, area, st);
            }
            continue;
        }
        let st = page.style(page.owner[i] as usize).unwrap();
        let face = &U::FACES[st.face as usize];
        let (ascent, descent, line) = (face.ascent as i32, face.descent as i32, st.line as i32);
        let mut base = t + (line - ascent - descent) / 2 + ascent;
        lines::<U>(page.text(i), st, r - l, |text, _| {
            for (start, x) in face.place(text.chars().filter_map(|c| face.index(c))) {
                let [left, top, w, h] = [0, 1, 2, 3].map(|i| U::GLYPHS[start + i]);
                let (x, y) = (l + x + left as i8 as i32, base + top as i8 as i32);
                let letter = Letter {
                    area: Area([x, y, x + w as i32, y + h as i32]),
                    parts: &U::GLYPHS[start + 4..],
                };
                brush.letter(canvas, clip, letter, st.color);
            }
            base += line;
        });
    }
}

/// Draws an area in strips of as many rows as `pixels` has room for, giving each to `show`.
pub fn strips<U: Compiled<Color: Color>>(
    page: &Page<U>,
    area: Area,
    pixels: &mut [u16],
    brush: &mut impl Brush<U::Color>,
    show: &mut impl FnMut(Area, &[u16]),
) {
    let wide = (area.0[2] - area.0[0]) as usize;
    for strip in area.rows((pixels.len() / wide) as i32) {
        let mut canvas = Canvas::new(pixels, strip);
        draw(page, &mut canvas, brush);
        show(strip, canvas.pixels);
    }
}
