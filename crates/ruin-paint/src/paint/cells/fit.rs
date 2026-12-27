//! A cell's pixels, and the block character that comes nearest to them.

use super::{H, W};
use crate::paint::cpu::Image;

/// The pixels of a cell, in sRGB: two rows of them taken as one, as no character tells them apart.
pub(crate) struct Pixels {
    of: [[f32; 3]; 64],
}

/// Which of a cell's 64 pixels a character covers, the first bit its top left.
const fn covers(columns: (u32, u32), rows: (u32, u32)) -> u64 {
    let mut bits = 0u64;
    let mut y = rows.0;
    while y < rows.1 {
        let mut x = columns.0;
        while x < columns.1 {
            bits |= 1 << (y * 8 + x);
            x += 1;
        }
        y += 1;
    }
    bits
}

const TL: u64 = covers((0, 4), (0, 4));
const TR: u64 = covers((4, 8), (0, 4));
const BL: u64 = covers((0, 4), (4, 8));
const BR: u64 = covers((4, 8), (4, 8));

/// The characters a picture is made of, the plainer first: one has to be better than those before it to be used.
/// Every terminal draws these; the sixths and eighths of a cell that newer ones know are missing from too many fonts.
const BLOCKS: &[(char, u64)] = &[
    ('▀', TL | TR),
    ('▌', TL | BL),
    ('▁', covers((0, 8), (7, 8))),
    ('▂', covers((0, 8), (6, 8))),
    ('▃', covers((0, 8), (5, 8))),
    ('▅', covers((0, 8), (3, 8))),
    ('▆', covers((0, 8), (2, 8))),
    ('▇', covers((0, 8), (1, 8))),
    ('▏', covers((0, 1), (0, 8))),
    ('▎', covers((0, 2), (0, 8))),
    ('▍', covers((0, 3), (0, 8))),
    ('▋', covers((0, 5), (0, 8))),
    ('▊', covers((0, 6), (0, 8))),
    ('▉', covers((0, 7), (0, 8))),
    ('▘', TL),
    ('▝', TR),
    ('▖', BL),
    ('▗', BR),
    ('▚', TL | BR),
];

impl Pixels {
    /// The pixels of the cell at `column`, `row` of `image`.
    pub fn of(image: &Image, column: usize, row: usize) -> Pixels {
        let stride = image.width as usize * 4;
        let start = row * H * stride + column * W * 4;
        let mut of = [[0.0; 3]; 64];
        for (k, p) in of.iter_mut().enumerate() {
            let (x, y) = (k % 8, k / 8 * 2);
            let at = start + y * stride + x * 4;
            for (c, p) in p.iter_mut().enumerate() {
                *p = 0.5 * (f32::from(image.pixels[at + c]) + f32::from(image.pixels[at + stride + c]));
            }
        }
        Pixels { of }
    }

    fn mean(&self, bits: u64) -> [f32; 3] {
        let mut sum = [0.0; 3];
        for (k, p) in self.of.iter().enumerate() {
            if bits >> k & 1 == 1 {
                for c in 0..3 {
                    sum[c] += p[c];
                }
            }
        }
        sum.map(|s| s / bits.count_ones().max(1) as f32)
    }

    /// The color of what's marked in the cell's middle.
    pub fn center(&self) -> [u8; 3] {
        bytes(self.mean(covers((3, 5), (3, 5))))
    }

    /// The color in the cell's corners, which no line through its middle reaches.
    pub fn corners(&self) -> [u8; 3] {
        const ROWS: [(u32, u32); 2] = [(0, 2), (6, 8)];
        bytes(self.mean(
            covers((0, 2), ROWS[0]) | covers((6, 8), ROWS[0]) | covers((0, 2), ROWS[1]) | covers((6, 8), ROWS[1]),
        ))
    }

    /// The color above and under it.
    pub fn around(&self) -> [u8; 3] {
        bytes(self.mean(covers((0, 8), (0, 2)) | covers((0, 8), (6, 8))))
    }

    /// The quarters of the cell that letters in `color` cover more than half of, their color and the one behind them.
    /// A mix of the two on a letter's edge, which is what smooth text is made of, would be a smudge as big as a cell.
    /// `None` when it's not those two colors alone.
    pub fn fit_letters(&self, color: [u8; 3]) -> Option<(char, [u8; 3], [u8; 3])> {
        let front = color.map(f32::from);
        let apart = |a: [f32; 3], b: [f32; 3]| (0..3).map(|c| (a[c] - b[c]) * (a[c] - b[c])).sum::<f32>();
        let back = *self
            .of
            .iter()
            .max_by(|a, b| apart(**a, front).total_cmp(&apart(**b, front)))?;
        let way: [f32; 3] = std::array::from_fn(|c| front[c] - back[c]);
        let long = apart(front, back);
        if long < 16.0 {
            return Some((' ', color, color));
        }
        let mut bits = 0;
        for quarter in [TL, TR, BL, BR] {
            let mut covered = 0.0;
            for (_, p) in self.of.iter().enumerate().filter(|(k, _)| quarter >> k & 1 == 1) {
                let off: [f32; 3] = std::array::from_fn(|c| p[c] - back[c]);
                let along = (0..3).map(|c| off[c] * way[c]).sum::<f32>() / long;
                let beside = apart(off, way.map(|w| w * along));
                if beside > 300.0 {
                    return None;
                }
                covered += along / 16.0;
            }
            if covered > 0.5 {
                bits |= quarter;
            }
        }
        let back = bytes(back);
        let whole = TL | TR | BL | BR;
        Some(match bits {
            0 => (' ', back, back),
            b if b == whole => (' ', color, color),
            b => match BLOCKS.iter().find(|(_, of)| *of == b) {
                Some((char, _)) => (*char, color, back),
                None => {
                    let (char, _) = BLOCKS.iter().find(|(_, of)| *of == whole & !b)?;
                    (*char, back, color)
                }
            },
        })
    }

    /// The character nearest to the pixels, its color and the one behind it. One color all over is a space.
    pub fn fit(&self) -> (char, [u8; 3], [u8; 3]) {
        let first = self.of[0];
        if self.of.iter().all(|p| *p == first) {
            return (' ', bytes(first), bytes(first));
        }
        // The pixels as near to a character's two colors as they get is where those are its two parts' means, so
        // how far off it is comes from their sums alone.
        let mut sum = [0.0f32; 3];
        let mut squares = 0.0f32;
        for p in &self.of {
            for c in 0..3 {
                sum[c] += p[c];
                squares += p[c] * p[c];
            }
        }
        let square = |v: [f32; 3]| v.iter().map(|v| v * v).sum::<f32>();
        let plain = squares - square(sum) / 64.0;
        // A little off all over isn't worth a character: a gradient's cells are each one color.
        let mut best = (' ', plain - 64.0 * 30.0, 0u64);
        for &(char, bits) in BLOCKS {
            let n = bits.count_ones() as f32;
            let on = self.mean(bits).map(|v| v * n);
            let off = [sum[0] - on[0], sum[1] - on[1], sum[2] - on[2]];
            let error = squares - square(on) / n - square(off) / (64.0 - n);
            if error < best.1 - 64.0 {
                best = (char, error, bits);
            }
        }
        match best {
            (' ', ..) => {
                let c = bytes(sum.map(|s| s / 64.0));
                (' ', c, c)
            }
            (char, _, bits) => (char, bytes(self.mean(bits)), bytes(self.mean(!bits))),
        }
    }
}

fn bytes(c: [f32; 3]) -> [u8; 3] {
    c.map(|v| v.round().clamp(0.0, 255.0) as u8)
}
