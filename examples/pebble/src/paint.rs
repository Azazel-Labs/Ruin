//! Draws the page in the Pebble Time 2's 64 colors, straight into the screen's memory: a byte a pixel, two bits each of
//! alpha, red, green and blue. Edges and letters are softened in the three steps those colors allow.
use crate::page::{CLEAR, CORNERS, Color, FACES, GLYPHS, NODES, Ui};
use ruin_small::{Area, Compiled, Face, Page, St, lines};

pub const W: i32 = Ui::WIDTH;
pub const H: i32 = Ui::HEIGHT;
pub const SCREEN: Area = Area([0, 0, W, H]);
const WHITE: Color = 0xff;

/// `cover` thirds of the way from one color to another.
fn mix(under: Color, over: Color, cover: u8) -> Color {
    let part = |shift: u8| {
        let (u, o) = (under >> shift & 3, over >> shift & 3);
        ((u * (3 - cover) + o * cover + 1) / 3) << shift
    };
    match cover {
        0 => under,
        1 | 2 => 0xc0 | part(4) | part(2) | part(0),
        _ => over,
    }
}

struct Screen<'a> {
    pixels: &'a mut [u8],
    stride: usize,
}

impl Screen<'_> {
    fn row(&mut self, y: i32) -> &mut [u8] {
        &mut self.pixels[y as usize * self.stride..][..W as usize]
    }
}

/// How much of a pixel a rounded corner covers, in thirds. The pixel is `x` and `y` from the corner of the box.
fn corner(radius: i32, x: i32, y: i32) -> u8 {
    if x < 0 || y < 0 {
        return 0;
    }
    if x >= radius || y >= radius {
        return 3;
    }
    // Without the table's corner, a square one.
    CORNERS[radius as usize]
        .get((y * radius + x) as usize)
        .map_or(3, |c| (c * 3 + 7) / 15)
}

/// A box with a border of one width and rounded corners.
fn rect(screen: &mut Screen<'_>, clip: Area, Area([l, t, r, b]): Area, st: &St<Color>) {
    let [x0, y0, x1, y1] = clip.0;
    let border = st.border[3] as i32;
    let radius = (st.radius as i32).min((r - l) / 2).min((b - t) / 2);
    let edge = radius.max(border);
    for y in t.max(y0)..b.min(y1) {
        let row = screen.row(y);
        // From the nearer end of the box, both ways.
        let v = (y - t).min(b - 1 - y);
        let mut pixel = |x: i32| {
            let h = (x - l).min(r - 1 - x);
            let p = &mut row[x as usize];
            let outer = corner(radius, h, v);
            if border > 0 {
                let inner = corner(radius - border, h - border, v - border);
                *p = mix(*p, st.border_color, outer);
                if st.bg != CLEAR {
                    *p = mix(*p, st.bg, inner);
                }
            } else {
                *p = mix(*p, st.bg, outer);
            }
        };
        let (from, to) = (l.max(x0), r.min(x1));
        if v < border {
            (from..to).for_each(pixel);
            continue;
        }
        let (a, z) = (
            (l + edge).clamp(from, to.max(from)),
            (r - edge).clamp(from, to.max(from)),
        );
        (from..a).for_each(&mut pixel);
        (z.max(a)..to).for_each(&mut pixel);
        if st.bg != CLEAR && a < z {
            row[a as usize..z as usize].fill(st.bg);
        }
    }
}

fn letter(screen: &mut Screen<'_>, clip: Area, face: &Face, c: char, x: i32, base: i32, ink: Color) {
    let Some(i) = face.index(c) else { return };
    let at = face.starts[i] as usize;
    let [left, top, w, h] = [GLYPHS[at], GLYPHS[at + 1], GLYPHS[at + 2], GLYPHS[at + 3]];
    let (x, y) = (x + (left as i8) as i32, base + (top as i8) as i32);
    let (w, h, bytes) = (w as i32, h as i32, (w as usize).div_ceil(4));
    let [x0, y0, x1, y1] = clip.0;
    for i in (y0 - y).max(0)..h.min(y1 - y) {
        let from = &GLYPHS[at + 4 + i as usize * bytes..][..bytes];
        let row = screen.row(y + i);
        for k in (x0 - x).max(0)..w.min(x1 - x) {
            let cover = from[k as usize / 4] >> (6 - 2 * (k & 3)) & 3;
            if cover != 0 {
                let p = &mut row[(x + k) as usize];
                *p = mix(*p, ink, cover);
            }
        }
    }
}

/// Draws the whole page, and how far the list has scrolled if `bar` says to.
pub fn draw(page: &Page<Ui>, pixels: &mut [u8], stride: usize, bar: bool) {
    let mut screen = Screen { pixels, stride };
    for i in 0..NODES.len() {
        let (area, clip) = page.shown(i, SCREEN);
        if area.and(clip).is_empty() {
            continue;
        }
        if let Some(st) = page.style(i) {
            if st.bg != CLEAR || st.border != [0; 4] {
                rect(&mut screen, clip, area, st);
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
                letter(&mut screen, clip, face, c, x, base, st.color);
                x += face.advance(c);
            }
            base += line;
        });
    }
    if bar && let Some(Area([_, top, _, bottom])) = page.thumb() {
        for y in top..bottom {
            screen.row(y)[W as usize - 4..W as usize - 1].fill(WHITE);
        }
    }
}
