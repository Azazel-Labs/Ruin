//! Even blocks: stretches of a band's row whose pixels all hold one color, kept as that color instead of as pixels. Most of a
//! page is such, and of a picture too. A shape's middle blends into a block once rather than into each of its pixels, and a
//! block is stored as one color. Its pixels are written out once something draws in part of it: near an edge, or under a
//! letter, a gradient or an image. Each ends up as it would had it been blended by itself, bit for bit, as the same
//! arithmetic goes into both.

use super::span::blend_all;
use super::*;

/// How many pixels a block has: the fewest that are worth looking up together.
const BLOCK: usize = 16;

/// A piece's rows in blocks, from the left. A block that's even has its color here, and its pixels in the layer hold whatever
/// they did; another's are in the layer. Places are in the piece's own pixels, from its top-left.
#[derive(Default)]
pub(crate) struct Even {
    even: Vec<bool>,
    colors: Vec<[f32; 4]>,
    /// How many pixels a row has, and how many blocks, the last perhaps narrower: no pixels when each is in the layer.
    wide: usize,
    blocks: usize,
}

/// The narrowest a shape is for blending its middle into blocks to be worth it.
const WIDE: usize = 128;

/// Whether `piece` is worth keeping in blocks: big shapes of one color are drawn over more of it than it has, `cmds` of
/// `list` being what's drawn there and `bounds` where each draws. Elsewhere, as under text and small boxes, most blocks
/// would only be written out again.
pub(super) fn worth(list: &DisplayList, cmds: &[u32], bounds: &[Option<Region>], piece: Region) -> bool {
    let mut left = piece.area();
    for &i in cmds {
        let Cmd::Path {
            style: PathStyle::Fill(_),
            brush: Brush::Solid(_),
            ..
        } = &list.cmds[i as usize]
        else {
            continue;
        };
        if let Some(at) = bounds[i as usize].and_then(|b| b.meet(piece))
            && at.x1 - at.x0 >= WIDE
        {
            match left.checked_sub(at.area()) {
                Some(l) => left = l,
                None => return true,
            }
        }
    }
    false
}

impl Even {
    /// Makes every pixel of a piece `wide` by `high` the color `c`, `px` being the layer's pixels: in those, when it isn't
    /// `worth` blocks.
    pub(super) fn start(&mut self, px: &mut Vec<[f32; 4]>, (wide, high): (usize, usize), c: [f32; 4], worth: bool) {
        self.wide = 0;
        if worth {
            self.start_blocks(px, (wide, high), c);
        } else {
            px.clear();
            px.resize(wide * high, c);
        }
    }

    /// Makes every pixel of a piece `wide` by `high` the color `c`, `px` being the layer's pixels.
    fn start_blocks(&mut self, px: &mut Vec<[f32; 4]>, (wide, high): (usize, usize), c: [f32; 4]) {
        // Tests find what reads a pixel of an even block.
        #[cfg(test)]
        px.fill([f32::NAN; 4]);
        px.resize(wide * high, c);
        (self.wide, self.blocks) = (wide, wide.div_ceil(BLOCK));
        self.even.clear();
        self.even.resize(self.blocks * high, true);
        self.colors.clear();
        self.colors.resize(self.blocks * high, c);
    }

    /// Writes out the even blocks of row `y` with any of pixels `a..b`, `px` being the layer's pixels.
    #[inline]
    fn write_out(&mut self, px: &mut [[f32; 4]], y: usize, (a, b): (usize, usize)) {
        if a >= b {
            return;
        }
        let row = y * self.blocks;
        for k in a / BLOCK..(b - 1) / BLOCK + 1 {
            if self.even[row + k] {
                self.write_block(px, y, k);
            }
        }
    }

    fn write_block(&mut self, px: &mut [[f32; 4]], y: usize, k: usize) {
        let (at, end) = (y * self.wide + k * BLOCK, (k * BLOCK + BLOCK).min(self.wide));
        px[at..y * self.wide + end].fill(self.colors[y * self.blocks + k]);
        self.even[y * self.blocks + k] = false;
    }

    /// Blends `c`, covering each `cov`, over pixels `a..b` of row `y`.
    fn blend(&mut self, px: &mut [[f32; 4]], y: usize, (a, b): (usize, usize), (c, cov): ([f32; 4], f32)) {
        let row = y * self.wide;
        // The blocks it has all of.
        let first = a.div_ceil(BLOCK);
        let last = if b == self.wide { self.blocks } else { b / BLOCK };
        if first >= last {
            self.write_out(px, y, (a, b));
            return blend_same(&mut px[row + a..row + b], c, cov);
        }
        for (a, b) in [(a, first * BLOCK), (last * BLOCK, b)] {
            if a < b {
                self.write_out(px, y, (a, b));
                blend_same(&mut px[row + a..row + b], c, cov);
            }
        }
        let blocks = y * self.blocks + first..y * self.blocks + last;
        let (even, colors) = (&mut self.even[blocks.clone()], &mut self.colors[blocks]);
        // All of them the color itself, whatever was there.
        if cov == 1.0 && c[3] == 1.0 {
            even.fill(true);
            colors.fill(c);
            return;
        }
        let px = &mut px[row + first * BLOCK..row + b.max(first * BLOCK)];
        for ((even, color), px) in even.iter().zip(colors).zip(px.chunks_mut(BLOCK)) {
            match even {
                true => blend_all(std::slice::from_mut(color), c, cov),
                false => blend_all(px, c, cov),
            }
        }
    }

    /// Stores pixels `a..b` of row `y`, which has `wide`, `px` being the layer's pixels, which blend as `space` says, into `dst`.
    pub(super) fn store(
        &self,
        (px, space): (&[[f32; 4]], Blend),
        (y, wide): (usize, usize),
        (a, b): (usize, usize),
        dst: &mut [u8],
    ) {
        if a >= b {
            return;
        }
        let px = &px[y * wide..][..wide];
        if self.wide == 0 {
            return store_row(space, &px[a..b], dst);
        }
        let blocks = y * self.blocks..(y + 1) * self.blocks;
        let (even, colors) = (&self.even[blocks.clone()], &self.colors[blocks]);
        let (mut k, last) = (a / BLOCK, (b - 1) / BLOCK);
        while k <= last {
            // Those after it that are as it is go with it.
            let alike = |n: &usize| match even[k] {
                true => even[*n] && colors[*n].map(f32::to_bits) == colors[k].map(f32::to_bits),
                false => !even[*n],
            };
            let next = k + 1 + (k + 1..last + 1).take_while(alike).count();
            let (from, to) = ((k * BLOCK).max(a), (next * BLOCK).min(b));
            let dst = &mut dst[(from - a) * 4..(to - a) * 4];
            match even[k] {
                true => dst.as_chunks_mut::<4>().0.fill(straight8(&space.encoded(colors[k]))),
                false => store_row(space, &px[from..to], dst),
            }
            k = next;
        }
    }
}

/// Blends `c`, covering `cov`, over each of `row`.
fn blend_same(row: &mut [[f32; 4]], c: [f32; 4], cov: f32) {
    if cov == 1.0 && c[3] == 1.0 {
        // What `blend` leaves: `c * 1 + d * 0`.
        row.fill(c);
    } else {
        blend_all(row, c, cov);
    }
}

impl Raster {
    /// Pixels `a..b` of row `y`, to blend over.
    #[inline]
    pub(crate) fn row_mut(&mut self, y: usize, (a, b): (usize, usize)) -> &mut [[f32; 4]] {
        let i = self.at(a, y);
        let px = &mut self.layers.last_mut().expect("layer").px;
        if self.even.wide > 0 {
            self.even.write_out(px, y - self.top, (a - self.left, b - self.left));
        }
        &mut px[i..i + b - a]
    }

    /// Pixel (`x`, `y`), to blend over.
    #[inline]
    pub(crate) fn pixel_mut(&mut self, x: usize, y: usize) -> &mut [f32; 4] {
        let i = self.at(x, y);
        let px = &mut self.layers.last_mut().expect("layer").px;
        if self.even.wide > 0 {
            let (x, y) = (x - self.left, y - self.top);
            if self.even.even[y * self.even.blocks + x / BLOCK] {
                self.even.write_block(px, y, x / BLOCK);
            }
        }
        &mut px[i]
    }

    /// Blends `c`, covering each `cov`, over pixels `a..b` of row `y`.
    pub(crate) fn blend_run(&mut self, y: usize, (a, b): (usize, usize), c: [f32; 4], cov: f32) {
        let i = self.at(a, y);
        let px = &mut self.layers.last_mut().expect("layer").px;
        if self.even.wide > 0 {
            let at = (a - self.left, b - self.left);
            return self.even.blend(px, y - self.top, at, (c, cov));
        }
        blend_same(&mut px[i..i + b - a], c, cov);
    }
}

#[cfg(test)]
mod tests;
