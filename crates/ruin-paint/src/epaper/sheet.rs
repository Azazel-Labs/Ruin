//! A picture in a panel's inks.
use super::{Inks, Mix};
use core::ops::Range;
use std::vec::Vec;

/// Part of a panel, in pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Area {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

/// As [`Renderer::redrawn`](crate::paint::cpu::Renderer::redrawn) gives them.
impl From<(u32, u32, u32, u32)> for Area {
    fn from((x, y, width, height): (u32, u32, u32, u32)) -> Area {
        Area { x, y, width, height }
    }
}

/// A picture for a panel: an ink for each pixel, packed as most panels take them, with the leftmost in a byte's highest
/// bits, and each row starting on a byte.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sheet {
    pub(super) width: u32,
    pub(super) height: u32,
    pub(super) bits: u32,
    /// Bytes in a row.
    pub(super) stride: usize,
    pub(super) bytes: Vec<u8>,
}

/// How far two pixels beside each other may differ, of 255, and still be one surface: a gradient or a photo.
const EDGE: i32 = 48;

impl Sheet {
    /// A blank one, in the ink nearest white.
    pub fn new(width: u32, height: u32, inks: Inks) -> Sheet {
        let (bits, blank) = (inks.bits(), inks.nearest([255; 3]));
        let stride = (width * bits).div_ceil(8) as usize;
        let mut byte = 0;
        for _ in 0..8 / bits {
            byte = byte << bits | blank;
        }
        Sheet {
            width,
            height,
            bits,
            stride,
            bytes: std::vec![byte; stride * height as usize],
        }
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    /// All of it.
    pub fn area(&self) -> Area {
        Area::from((0, 0, self.width, self.height))
    }

    /// Its rows, one after another.
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// The rows of an area, to send to a panel. It starts and ends on whole bytes, as [`Planner`](super::Planner)'s do:
    /// one that doesn't is widened until it does.
    pub fn rows(&self, area: Area) -> impl Iterator<Item = &[u8]> {
        let from = (area.x * self.bits / 8) as usize;
        let to = ((area.x + area.width) * self.bits).div_ceil(8) as usize;
        let rows = self.bytes.chunks_exact(self.stride.max(1));
        rows.skip(area.y as usize)
            .take(area.height as usize)
            .map(move |row| &row[from..to.min(row.len())])
    }

    fn place(&self, x: u32, y: u32) -> (usize, u32) {
        let per = 8 / self.bits;
        let shift = (per - 1 - x % per) * self.bits;
        (y as usize * self.stride + (x / per) as usize, shift)
    }

    /// The ink at a pixel.
    ///
    /// # Panics
    /// Panics if it isn't on the sheet, as [`Sheet::set`] does.
    pub fn get(&self, x: u32, y: u32) -> u8 {
        assert!(x < self.width && y < self.height, "a pixel off the sheet");
        let (at, shift) = self.place(x, y);
        self.bytes[at] >> shift & ((1 << self.bits) - 1) as u8
    }

    pub fn set(&mut self, x: u32, y: u32, ink: u8) {
        assert!(x < self.width && y < self.height, "a pixel off the sheet");
        let (at, shift) = self.place(x, y);
        let mask = ((1 << self.bits) - 1) as u8;
        self.bytes[at] = self.bytes[at] & !(mask << shift) | (ink & mask) << shift;
    }

    /// Fills part of a row with a pattern, whole bytes at a time.
    ///
    /// # Panics
    /// Panics if part of it isn't on the sheet.
    pub fn fill(&mut self, x: Range<u32>, y: u32, mix: Mix) {
        assert!(x.end <= self.width && y < self.height, "a row off the sheet");
        // A pattern repeats every 8 pixels, which are as many bytes as an ink has bits.
        let from = x.start.next_multiple_of(8).min(x.end);
        let to = (x.end / 8 * 8).max(from);
        for x in (x.start..from).chain(to..x.end) {
            self.set(x, y, mix.at(x, y));
        }
        let mut eight = [0; 4];
        for x in 0..8 {
            let shift = 8 - self.bits - x * self.bits % 8;
            eight[(x * self.bits / 8) as usize] |= mix.at(x, y) << shift;
        }
        let wide = self.bits as usize;
        let [from, to] = [from, to].map(|x| y as usize * self.stride + x as usize / 8 * wide);
        for bytes in self.bytes[from..to].chunks_exact_mut(wide) {
            bytes.copy_from_slice(&eight[..wide]);
        }
    }

    /// Puts an area of a picture on the sheet. `rgba` is the whole picture, as big as the sheet, four bytes a pixel:
    /// [`Image::pixels`](crate::paint::cpu::Image). Where it's see-through, the paper is white.
    ///
    /// A pixel's ink depends on the pixels beside it too, so the pixels around the area are put there again as well.
    /// Give it what [`Renderer::redrawn`](crate::paint::cpu::Renderer::redrawn) says, and the sheet is what drawing all
    /// of it would make.
    ///
    /// # Panics
    /// Panics if the picture isn't as big as the sheet.
    pub fn draw(&mut self, rgba: &[u8], inks: Inks, area: Area) {
        let (w, h) = (self.width, self.height);
        assert_eq!(
            rgba.len(),
            (w * h * 4) as usize,
            "a picture that isn't as big as the sheet"
        );
        let color = |x: u32, y: u32| {
            let i = ((y * w + x) * 4) as usize;
            let a = u32::from(rgba[i + 3]);
            let over = |c: u8| match a {
                255 => c,
                _ => ((u32::from(c) * a + 255 * (255 - a) + 127) / 255) as u8,
            };
            [over(rgba[i]), over(rgba[i + 1]), over(rgba[i + 2])]
        };
        // The last flat color, as the next pixel most often has the same one.
        let mut last: Option<([u8; 3], Mix)> = None;
        for y in area.y.saturating_sub(1)..(area.y + area.height + 1).min(h) {
            for x in area.x.saturating_sub(1)..(area.x + area.width + 1).min(w) {
                let me = color(x, y);
                let beside = [
                    color(x.saturating_sub(1), y),
                    color((x + 1).min(w - 1), y),
                    color(x, y.saturating_sub(1)),
                    color(x, (y + 1).min(h - 1)),
                ];
                let ink = match sharpened(me, beside) {
                    Some(color) => inks.nearest(color),
                    None => {
                        let mix = match last {
                            Some((color, mix)) if color == me => mix,
                            _ => inks.mix(me),
                        };
                        last = Some((me, mix));
                        mix.at(x, y)
                    }
                };
                self.set(x, y, ink);
            }
        }
    }
}

/// How bright a color is, of 255.
fn luma([r, g, b]: [u8; 3]) -> i32 {
    (i32::from(r) * 54 + i32::from(g) * 183 + i32::from(b) * 19) >> 8
}

/// The color to find an ink for at the edge of something, or `None` on a surface, whose colors are mixed from dots: dots
/// would fray a letter. `beside` is left, right, above and below.
///
/// A line or a stroke so thin that it's lighter or darker than both its sides stands out from them more than the picture
/// has it, or a gray one would be gone in black and white.
fn sharpened(me: [u8; 3], beside: [[u8; 3]; 4]) -> Option<[u8; 3]> {
    let far = |o: [u8; 3]| (0..3).any(|i| (i32::from(o[i]) - i32::from(me[i])).abs() > EDGE);
    if !beside.iter().any(|o| far(*o)) {
        return None;
    }
    let mine = luma(me);
    // The side that's nearer in brightness, across and down, where both are lighter or both darker.
    let thin = |a: [u8; 3], b: [u8; 3]| {
        let (by_a, by_b) = (luma(a) - mine, luma(b) - mine);
        let same = by_a.signum() == by_b.signum() && by_a.abs().min(by_b.abs()) > EDGE;
        same.then_some(if by_a.abs() < by_b.abs() { a } else { b })
    };
    let [left, right, above, below] = beside;
    let Some(side) = thin(left, right).or_else(|| thin(above, below)) else {
        return Some(me);
    };
    let mut away = me;
    for i in 0..3 {
        away[i] = (2 * i32::from(me[i]) - i32::from(side[i])).clamp(0, 255) as u8;
    }
    Some(away)
}
