//! A gradient fill's pixels that aren't drawn in runs, worked out one by one ([`Raster::fill`]) in a loop of their
//! own, made for each gradient shape (and a tile with gaps), so what each pixel takes fits in it whole and its speed
//! doesn't hang on what the compiler inlines into a long function. A solid color keeps [`Raster::fill`]'s loop.

use super::gradient::{self, Gradient, Shape};
use super::*;

/// What a fill not seen in perspective works its pixels out from, the same for all of them.
pub(crate) struct Fill<'a> {
    pub(crate) shape: &'a RRect,
    pub(crate) joins: [bool; 4],
    pub(crate) xf: &'a Xf,
    /// The paint's tile, where it has gaps.
    pub(crate) spaced: Option<Tile>,
    /// Where the paint's tile ends inside the shape: an edge of its own.
    pub(crate) cut: Option<&'a RRect>,
    /// The tile's size in device pixels ([`tile_footprint`]).
    pub(crate) footprint: [f32; 2],
}

/// Row `y`, the pixels its shape covers whole (`inner`) and those the clips do (`whole`).
type Row = (usize, (usize, usize), (usize, usize));

impl Raster {
    /// Draws pixels `gaps` of a fill's row, each covered as [`Raster::fill`] covers it and taking `color(x, y)`.
    fn fill_pixels(
        &mut self,
        (y, inner, whole): Row,
        gaps: impl Iterator<Item = usize>,
        f: &Fill<'_>,
        color: impl Fn(usize, usize) -> [f32; 4],
    ) {
        for x in gaps {
            let mut cov = match inner.0 <= x && x < inner.1 {
                true => 1.0,
                false => joined_coverage(f.shape, f.joins, f.xf, x, y),
            };
            if let Some(t) = f.spaced {
                cov *= t.gap_coverage(f.shape.rect, local(f.xf, x, y), f.footprint);
            }
            if let Some(c) = f.cut {
                cov *= coverage(c, f.xf, x, y);
            }
            if cov <= 0.0 {
                continue;
            }
            let c = color(x, y);
            match whole.0 <= x && x < whole.1 {
                true => self.put_inside(x, y, c, cov),
                false => self.put(x, y, c, cov),
            }
        }
    }

    /// [`Raster::fill_pixels`] in `paint`, gradient `g` made ready, a pixel `width` long along a repeating linear
    /// gradient: each shape, and a tile with gaps, in a loop of its own.
    pub(crate) fn paint_pixels(
        &mut self,
        at: Row,
        gaps: impl Iterator<Item = usize>,
        f: &Fill<'_>,
        (paint, g, width): (&Paint, &Gradient<'_>, f32),
    ) {
        let xf = f.xf;
        if let Some(t) = f.spaced {
            let (r, footprint) = (f.shape.rect, f.footprint);
            return self.fill_pixels(at, gaps, f, |x, y| {
                spaced_paint(paint, &t, r, local(xf, x, y), footprint)
            });
        }
        match g.shape {
            Shape::Linear { start, k } => self.fill_pixels(at, gaps, f, |x, y| {
                g.color(local(xf, x, y), width, |x, y| gradient::linear_t(start, k, x, y))
            }),
            Shape::Radial { center, inverse } => self.fill_pixels(at, gaps, f, |x, y| {
                g.color(local(xf, x, y), width, |x, y| gradient::radial_t(center, inverse, x, y))
            }),
            Shape::Conic { center, from, aspect } => self.fill_pixels(at, gaps, f, |x, y| {
                g.color(local(xf, x, y), width, |x, y| {
                    gradient::conic_t(center, from, aspect, x, y)
                })
            }),
        }
    }
}
