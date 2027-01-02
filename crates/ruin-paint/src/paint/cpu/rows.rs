//! What a gradient, an image or a shadow covers of a row, drawn a row at a time ([`wide`]) where nothing but moving it
//! is needed to find it, and the shape and the clips cover its pixels whole. The rest is drawn one pixel at a time, and
//! both ways make the same pixels.

use super::gradient::{Gradient, Shape};
use super::wide::Between;
use super::*;

/// How many pixels of a shadow are worked out together.
const CHUNK: usize = 64;

impl Raster {
    /// Blends `c` over the pixels of row `y`, within `reg`, outside `runs`, each covered as [`coverage`] has it of `shape`
    /// through `xf`, which turns or scales.
    pub(crate) fn put_turned(
        &mut self,
        (y, reg): (usize, Region),
        runs: &flat::Runs,
        shape: &RRect,
        xf: &Xf,
        c: [f32; 4],
    ) {
        let whole = self.clip_interior(y, reg);
        let mut cov = [0.0; CHUNK];
        for gap in runs.gap_ranges(reg.x0, reg.x1) {
            for x in gap.clone().step_by(CHUNK) {
                let cov = &mut cov[..(gap.end - x).min(CHUNK)];
                wide::turned_row(shape, xf, y, x, cov);
                self.put_mask_row(y, x, cov, c, whole);
            }
        }
    }

    /// Whether what `xf` places may be drawn a row at a time.
    fn by_row(&self, xf: &Xf) -> bool {
        xf.moves_only() && self.reach.get().is_none() && !self.per_pixel
    }

    /// Pixels `a..b` of row `y`, to blend over.
    fn row_mut(&mut self, y: usize, (a, b): (usize, usize)) -> &mut [[f32; 4]] {
        let i = self.at(a, y);
        &mut self.layers.last_mut().expect("layer").px[i..i + b - a]
    }

    /// Draws `color` over pixels `run` of row `y` as strong as `cover` makes it of how much of a shadow each has
    /// ([`shadow_value`], of `shadow` blurred by `sigma`) and how much of it `edge` covers. False when it has to be done a
    /// pixel at a time.
    pub(crate) fn shadow_run(
        &mut self,
        (y, run, reg): (usize, Range<usize>, Region),
        (shadow, sigma, edge): (&RRect, f32, &RRect),
        color: [f32; 4],
        cover: impl Fn(f32, f32) -> f32,
    ) -> bool {
        let xf = self.xf();
        if sigma < 0.05 || !self.by_row(&xf) {
            return false;
        }
        let whole = self.clip_interior(y, reg);
        let (mut value, mut edges) = ([0.0; CHUNK], [0.0; CHUNK]);
        for x in run.clone().step_by(CHUNK) {
            let n = (run.end - x).min(CHUNK);
            let (value, edges) = (&mut value[..n], &mut edges[..n]);
            wide::shadow_row(shadow, sigma, [xf.fwd[4], xf.fwd[5]], y, x, value);
            coverage_row(edge, &xf, y, x, edges);
            for (v, e) in value.iter_mut().zip(edges) {
                *v = cover(*v, *e);
            }
            self.put_mask_row(y, x, value, color, whole);
        }
        true
    }

    /// Draws the pixels `run` of row `y`, which the shape and the clips cover whole, of gradient `g`, and says which it drew:
    /// all of them, or none (at `end`) when they have to be drawn one by one.
    pub(crate) fn gradient_run(
        &mut self,
        y: usize,
        run: (usize, usize),
        (g, f): (&Gradient<'_>, &pixels::Fill<'_>),
        end: usize,
    ) -> (usize, usize) {
        let plain = f.spaced.is_none() && f.cut.is_none() && g.is_plain() && self.space != Blend::Linear;
        if run.0 >= run.1 || !plain || matches!(g.shape, Shape::Conic { .. }) || !self.by_row(f.xf) {
            return (end, end);
        }
        let alpha = self.alpha;
        if alpha > 0.0 {
            let e = [f.xf.fwd[4], f.xf.fwd[5]];
            wide::mix_gradient(self.row_mut(y, run), g, (run.0, y), e, alpha);
        }
        run
    }
}

/// An image that's drawn a row at a time where its shape and the clips cover whole.
pub(crate) struct ImageRows<'a> {
    rgba: &'a [u8],
    sampling: &'a ImageSampling,
    tile: &'a Tile,
    tint: [f32; 4],
    /// From a pixel to its texel, where each has its own ([`texel_for_pixel`]), or between which texels they are.
    from: Result<[i64; 2], Between>,
}

impl<'a> ImageRows<'a> {
    /// `None` when it has to be drawn one pixel at a time.
    pub(crate) fn new(
        r: &Raster,
        xf: &Xf,
        (rgba, sampling, tile, tint): (&'a [u8], &'a ImageSampling, &'a Tile, [f32; 4]),
        direct: Option<[i64; 2]>,
        reg: Region,
    ) -> Option<ImageRows<'a>> {
        let blends = !sampling.nearest && sampling.pixelated == [1; 2];
        if !blends || tile.has_gaps() || r.space == Blend::Linear || !r.by_row(xf) {
            return None;
        }
        let along = |x| (local(xf, x, 0)[0] - tile.origin[0]) * sampling.texels[0] - 0.5;
        let from = match direct {
            Some(d) => Ok(d),
            None => Err(Between::new((reg.x0..reg.x1).map(along))?),
        };
        Some(ImageRows {
            rgba,
            sampling,
            tile,
            tint,
            from,
        })
    }

    /// Draws the pixels `run` of row `y`, which the shape and the clips cover whole, and says which it drew: none is at the
    /// end of `reg`, whose pixels it was made for.
    pub(crate) fn draw(
        &mut self,
        r: &mut Raster,
        xf: &Xf,
        y: usize,
        run: (usize, usize),
        reg: Region,
    ) -> (usize, usize) {
        let (mut a, mut b) = run;
        let s = self.sampling;
        if let Ok(d) = &self.from {
            // Those with a texel of their own, not one past the image's ends.
            a = a.max(d[0].max(0) as usize);
            b = b.min((d[0] + i64::from(s.size.0)).max(0) as usize);
        }
        if a >= b {
            return (reg.x1, reg.x1);
        }
        let alpha = r.alpha;
        if alpha <= 0.0 {
            return (a, b);
        }
        let row = r.row_mut(y, (a, b));
        match &mut self.from {
            Ok(d) => {
                let (down, h) = (y as i64 - d[1], i64::from(s.size.1));
                let down = match self.tile.repeat[1] {
                    true => down.rem_euclid(h),
                    false => down.clamp(0, h - 1),
                };
                let at = |along: i64| {
                    let row = (down as usize + s.offset.1 as usize) * s.pitch as usize;
                    (row + along as usize + s.offset.0 as usize) * 4
                };
                let texels = &self.rgba[at(a as i64 - d[0])..at(b as i64 - d[0])];
                wide::mix_texels(row, texels, self.tint, alpha);
            }
            Err(between) => {
                let v = (local(xf, 0, y)[1] - self.tile.origin[1]) * s.texels[1] - 0.5;
                let fetch = |x, y| image_texel(self.rgba, s, self.tile, x, y);
                let (at, rows) = between.rows(a - reg.x0..b - reg.x0, v.floor() as i64, fetch);
                wide::mix_between(row, at, rows, v - v.floor(), self.tint, alpha);
            }
        }
        (a, b)
    }
}
