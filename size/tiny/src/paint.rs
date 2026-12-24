//! Draws the page a band of rows at a time: rounded boxes with borders, and glyphs from their outlines.
use crate::page::{FACES, GLYPHS, H, NODES, W};
use crate::tree::{Page, St, lines, px};
use alloc::vec::Vec;

/// Rows drawn at a time.
pub const BAND: usize = 16;
type Band = [[u8; 3]];

pub struct Face {
    /// Above and below the baseline, in 2048ths of the font size.
    pub ascent: i16,
    pub descent: i16,
    pub advances: &'static [u16],
    /// Where each glyph starts in `GLYPHS`.
    pub starts: &'static [u16],
}

/// The place of a character in the tables: printable ASCII, then the degree sign.
pub fn index(c: char) -> usize {
    match c {
        ' '..='~' => c as usize - 32,
        '°' => 95,
        _ => '?' as usize - 32,
    }
}

fn floor(x: f32) -> f32 {
    let t = x as i32 as f32;
    if t > x { t - 1.0 } else { t }
}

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

fn blend(p: &mut [u8; 3], color: u32, cov: f32) {
    let a = cov * (color >> 24) as f32 / 255.0;
    for (i, p) in p.iter_mut().enumerate() {
        let c = (color >> (16 - 8 * i)) as u8 as f32;
        *p = (*p as f32 + (c - *p as f32) * a + 0.5) as u8;
    }
}

/// How much of a pixel, by its center, a rounded rectangle covers.
fn covered(r: [f32; 4], radius: f32, x: f32, y: f32) -> f32 {
    let (hw, hh) = (r[2] / 2.0, r[3] / 2.0);
    let dx = (x - r[0] - hw).abs() - hw + radius;
    let dy = (y - r[1] - hh).abs() - hh + radius;
    let (ox, oy) = (dx.max(0.0), dy.max(0.0));
    let d = sqrt(ox * ox + oy * oy) + dx.max(dy).min(0.0) - radius;
    (0.5 - d).clamp(0.0, 1.0)
}

fn rect(band: &mut Band, y0: usize, r: [f32; 4], st: &St) {
    let (b, radius) = (px(st.border), px(st.radius));
    let inner = [r[0] + b, r[1] + b, r[2] - 2.0 * b, r[3] - 2.0 * b];
    let top = (r[1].max(0.0) as usize).max(y0);
    let bottom = ((r[1] + r[3] + 1.0) as usize).min(y0 + BAND).min(H);
    let left = r[0].max(0.0) as usize;
    let right = ((r[0] + r[2] + 1.0) as usize).min(W);
    for y in top..bottom {
        for x in left..right {
            let p = &mut band[(y - y0) * W + x];
            let (cx, cy) = (x as f32 + 0.5, y as f32 + 0.5);
            let outer = covered(r, radius, cx, cy);
            blend(p, st.bg, outer);
            if b > 0.0 {
                blend(p, st.border_color, outer - covered(inner, radius - b, cx, cy));
            }
        }
    }
}

/// A line's part of the area to its right, in each pixel it passes: summed along a row, what's covered.
fn edge(acc: &mut [f32], w: usize, h: usize, a: [f32; 2], b: [f32; 2]) {
    let (dir, a, b) = if a[1] < b[1] { (1.0, a, b) } else { (-1.0, b, a) };
    if b[1] <= 0.0 || a[1] == b[1] {
        return;
    }
    let slope = (b[0] - a[0]) / (b[1] - a[1]);
    let mut x = if a[1] < 0.0 { a[0] - a[1] * slope } else { a[0] };
    let mut y = a[1].max(0.0) as usize;
    while y < h && (y as f32) < b[1] {
        let dy = (y as f32 + 1.0).min(b[1]) - (y as f32).max(a[1]);
        let end = x + slope * dy;
        let (x0, x1) = if x < end { (x, end) } else { (end, x) };
        let row = &mut acc[y * w..][..w];
        // The line's share of each pixel it crosses, by how far across it is.
        let mut i = x0 as usize;
        loop {
            let (l, r) = (x0.max(i as f32), x1.min(i as f32 + 1.0));
            let part = if x1 > x0 { (r - l) / (x1 - x0) } else { 1.0 } * dy * dir;
            let past = (l + r) * 0.5 - i as f32;
            row[i] += part * (1.0 - past);
            row[i + 1] += part * past;
            i += 1;
            if i as f32 >= x1 {
                break;
            }
        }
        x = end;
        y += 1;
    }
}

struct Reader(usize);
impl Reader {
    fn byte(&mut self) -> u8 {
        self.0 += 1;
        GLYPHS[self.0 - 1]
    }
    /// A number written seven bits a byte, its sign last.
    fn number(&mut self) -> f32 {
        let (mut v, mut s) = (0u32, 0);
        loop {
            let b = self.byte() as u32;
            v |= (b & 127) << s;
            s += 7;
            if b < 128 {
                return ((v >> 1) as i32 ^ -((v & 1) as i32)) as f32;
            }
        }
    }
}

fn glyph(band: &mut Band, y0: usize, face: &Face, c: char, [x, base]: [f32; 2], size: f32, color: u32) {
    if base + size * 0.5 < y0 as f32 || base - size * 1.25 > (y0 + BAND) as f32 {
        return;
    }
    // To the nearest quarter pixel across.
    let quarters = floor(x * 4.0 + 0.5);
    let left = floor(quarters / 4.0);
    let w = (size * 1.25) as usize + 6;
    let (ox, oy) = (quarters / 4.0 - left + 2.0, base - y0 as f32);
    let k = size / 1024.0;
    let at = |p: [f32; 2]| [ox + p[0] * k, oy - p[1] * k];
    let mut acc: Vec<f32> = alloc::vec![0.0; w * BAND];
    let mut r = Reader(face.starts[index(c)] as usize);
    for _ in 0..r.byte() {
        let n = r.byte();
        let mut p = [r.number(), r.number()];
        let mut kinds = 0;
        for i in 0..n {
            if i % 8 == 0 {
                kinds = r.byte();
            }
            let c = [p[0] + r.number(), p[1] + r.number()];
            if kinds >> (i % 8) & 1 == 0 {
                edge(&mut acc, w, BAND, at(p), at(c));
                p = c;
                continue;
            }
            let q = [c[0] + r.number(), c[1] + r.number()];
            let mut from = at(p);
            for s in 1..=6 {
                let t = s as f32 / 6.0;
                let on = |i: usize| (1.0 - t) * (1.0 - t) * p[i] + 2.0 * t * (1.0 - t) * c[i] + t * t * q[i];
                let to = at([on(0), on(1)]);
                edge(&mut acc, w, BAND, from, to);
                from = to;
            }
            p = q;
        }
    }
    for (row, out) in acc.chunks(w).zip(band.chunks_mut(W)) {
        let mut sum = 0.0f32;
        for (i, a) in row.iter().enumerate() {
            sum += a;
            let x = left as i32 + i as i32 - 2;
            if sum.abs() > 0.002 && x >= 0 && (x as usize) < W {
                blend(&mut out[x as usize], color, sum.abs().min(1.0));
            }
        }
    }
}

pub fn draw(page: &Page, y0: usize, band: &mut Band) {
    for i in 0..NODES.len() {
        let r = page.rects[i];
        if let Some(st) = page.style(i) {
            rect(band, y0, r, st);
            continue;
        }
        let st = page.style(page.owner[i] as usize).unwrap();
        let face = &FACES[st.face as usize];
        let (size, line) = (px(st.font), px(st.line));
        let em = |v: i16| v as f32 / 2048.0 * size;
        let mut base = (line - em(face.ascent) - em(face.descent)) / 2.0 + em(face.ascent);
        lines(page.text(i), st, r[2], |text, w| {
            let shift = st.align as f32 * 0.5 * (r[2] - w);
            let mut x = floor(r[0] + 0.5) + shift;
            let y = floor(r[1] + 0.5) + floor(base + 0.5);
            for c in text.chars() {
                glyph(band, y0, face, c, [x, y], size, st.color);
                x += crate::tree::advance(c, st);
            }
            base += line;
        });
    }
}
