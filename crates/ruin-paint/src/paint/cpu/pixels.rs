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
    /// Draws pixels `gaps` of a fill's row, each covered as [`Raster::fill`] covers it and taking `color(x, y)`, in sRGB.
    fn fill_pixels(
        &mut self,
        (y, inner, whole): Row,
        gaps: impl Iterator<Item = usize>,
        f: &Fill<'_>,
        color: impl Fn(usize, usize) -> [f32; 4],
    ) {
        // Pixels a clip path cut exactly doesn't cover whole take their coverage a run at a time
        // ([`exact_coverage_run`]).
        let by_run = self.reach.get().is_none() && self.clips.iter().any(|c| matches!(c.shape, ClipShape::Exact(_)));
        let mut run = Run::default();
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
            let c = self.space.ink(color(x, y));
            match (whole.0 <= x && x < whole.1, by_run) {
                (true, _) => self.put_inside(x, y, c, cov),
                (false, false) => self.put(x, y, c, cov),
                (false, true) => {
                    run.pixels[run.len] = (x, c, cov);
                    run.len += 1;
                    if run.len == RUN {
                        self.put_waiting(y, &mut run);
                    }
                }
            }
        }
        self.put_waiting(y, &mut run);
    }

    /// [`Raster::put`]s run's pixels of row `y`, their clip coverage worked out together, and empties it.
    fn put_waiting(&mut self, y: usize, run: &mut Run) {
        let pixels = &run.pixels[..run.len];
        let (mut xs, mut clip) = ([0; RUN], [0.0; RUN]);
        for (x, p) in xs.iter_mut().zip(pixels) {
            *x = p.0;
        }
        self.clip_coverage_run(y, &xs[..run.len], &mut clip[..run.len]);
        for (&(x, color, cov), clip) in pixels.iter().zip(clip) {
            let cov = cov * self.alpha * clip;
            if cov > 0.0 {
                let i = self.at(x, y);
                blend(&mut self.layers.last_mut().expect("layer").px[i], color, cov);
            }
        }
        run.len = 0;
    }

    /// [`Raster::clip_coverage`] at pixels `xs` (at most [`RUN`]) of row `y`, into `out`: clip by clip, each over
    /// all the pixels, a pixel left alone once it's covered by none.
    fn clip_coverage_run(&self, y: usize, xs: &[usize], out: &mut [f32]) {
        out.fill(1.0);
        let mut v = [0.0; RUN];
        let v = &mut v[..xs.len()];
        for clip in &self.clips {
            match &clip.shape {
                ClipShape::Exact(parts) => exact_coverage_run(parts, &clip.xf, y, xs, v),
                _ => {
                    for (v, &x) in v.iter_mut().zip(xs) {
                        *v = clip.coverage(x, y);
                    }
                }
            }
            let mut any = false;
            for (c, &v) in out.iter_mut().zip(v.iter()) {
                if *c > 0.0 {
                    *c *= v;
                    any |= *c > 0.0;
                }
            }
            if !any {
                break;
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

/// Pixels of a row waiting for their clip coverage: each one's x, color and coverage.
#[derive(Default)]
struct Run {
    pixels: [(usize, [f32; 4], f32); RUN],
    len: usize,
}

impl Clip {
    /// How much of device pixel (x, y) the clip covers.
    #[inline]
    pub(crate) fn coverage(&self, x: usize, y: usize) -> f32 {
        match &self.shape {
            ClipShape::Rect(r) => coverage(r, &self.xf, x, y),
            ClipShape::Exact(parts) => exact_coverage(parts, &self.xf, x, y),
            ClipShape::Mask { mask, at, .. } => {
                let [lx, ly] = local(&self.xf, x, y);
                bilinear(mask, lx - at[0] - 0.5, ly - at[1] - 0.5)
            }
        }
    }
}
