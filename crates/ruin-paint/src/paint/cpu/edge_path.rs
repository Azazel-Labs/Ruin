//! Paths covered exactly from their edges, as the GPU renderer covers them (paths.wgsl): the same program
//! ([`crate::paint::edges::program`]), made at the same scale, read per pixel by [`crate::paint::edges::coverage`].

use super::*;
use crate::paint::edges;

impl Raster {
    /// Draws `path` covered from its edges; `false`, having drawn nothing, when a mask is as sharp and not too
    /// big nor nearly empty, and the path isn't live ([`edges::covers`], [`edges::sparse`]), or it makes no program
    /// (it's drawn from a mask then, as the GPU renderer draws it).
    pub(crate) fn edge_path(&mut self, path: &Path, t: &Transform, style: &PathStyle, brush: &Brush) -> bool {
        let xf = self.xf();
        let Some(bounds) = edges::bounds_through(path, t) else {
            return false;
        };
        if !edges::covers(path, t, style, &xf, bounds) && !edges::sparse(path, t, style, bounds) {
            return false;
        }
        let Some(prog) = edges::unit_of(&xf, t, bounds).and_then(|unit| edges::program(path, t, style, unit)) else {
            return false;
        };
        if prog.is_empty() {
            return true;
        }
        let gradient = match brush {
            Brush::Solid(_) => None,
            Brush::Gradient(g) => match g.to_unit_through(t) {
                Some(to_unit) => Some(PathGradient {
                    to_unit,
                    ..(**g).clone()
                }),
                // A gradient that draws nothing.
                None => return true,
            },
        };
        let c = match brush {
            Brush::Solid(c) => self.space.ink(premul(*c)),
            Brush::Gradient(_) => [0.0; 4],
        };
        let Some(reg) = self.region(prog.bounds) else {
            return true;
        };
        let reached = Reached::new(&prog, &xf);
        for y in reg.y0..reg.y1 {
            let mut x = reg.x0;
            while let Some((from, to)) = reached.as_ref().map_or(Some((x, reg.x1)), |r| r.next(x, y)) {
                let (from, to) = (from.max(x), to.min(reg.x1));
                for x in from..to {
                    let l = local(&xf, x, y);
                    let a = edges::coverage(&prog.stops, l, xf.axes(x, y));
                    if a > 0.0 {
                        let color = match &gradient {
                            None => c,
                            Some(g) => self.space.ink(sample(&g.stops, g.t(l))),
                        };
                        self.put(x, y, color, a);
                    }
                }
                x = to.max(from);
                if x >= reg.x1 {
                    break;
                }
            }
        }
        true
    }
}

/// The device pixels a program's tiles cover anything in, seen upright: a chart's line reaches few of the tiles it's
/// drawn over, and the pixels of the rest needn't be read. An edge is a pixel or more from a tile it doesn't reach, so
/// a pixel taken for its neighbor's tile, at their border, covers nothing either way.
struct Reached {
    /// Where each row of tiles ends, in device pixels.
    ends: Vec<f32>,
    /// Each row's stretches of tiles that cover something, as device pixels, in order and apart.
    spans: Vec<Vec<(usize, usize)>>,
}

impl Reached {
    /// `None` through a transform that turns or mirrors the tiles, or in perspective.
    fn new(prog: &edges::PathProgram, xf: &Xf) -> Option<Reached> {
        let [a, b, c, d, e, f] = xf.fwd;
        if xf.persp.is_some() || b != 0.0 || c != 0.0 || !(a > 0.0 && d > 0.0) {
            return None;
        }
        let g = prog.tiles()?;
        let spans = g.covers.chunks(g.cols).map(|row| {
            let mut spans: Vec<(usize, usize)> = Vec::new();
            for (i, _) in row.iter().enumerate().filter(|(_, c)| **c != edges::TileCover::Outside) {
                let from = (a * g.xs[i] + e).floor().max(0.0) as usize;
                let to = (a * g.xs[i + 1] + e).ceil().max(0.0) as usize;
                match spans.last_mut() {
                    Some(last) if from <= last.1 => last.1 = to,
                    _ => spans.push((from, to)),
                }
            }
            spans
        });
        Some(Reached {
            spans: spans.collect(),
            ends: g.ys[1..].iter().map(|y| d * y + f).collect(),
        })
    }

    /// The first stretch of row `y` that ends past pixel `x`.
    fn next(&self, x: usize, y: usize) -> Option<(usize, usize)> {
        let row = self.ends.partition_point(|&end| end <= y as f32 + 0.5);
        self.spans.get(row)?.iter().copied().find(|s| s.1 > x)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::paint::vector::{IDENTITY, Stroke, parse_path_data};

    /// The stretches a program's tiles reach hold every pixel it covers, moved and scaled, and leave most of a
    /// chart's line's box out; through a turn there are none to skip by.
    #[test]
    fn the_pixels_skipped_are_those_nothing_covers() {
        let line = PathStyle::Stroke(Stroke {
            width: 3.0,
            ..Stroke::default()
        });
        let fill = PathStyle::Fill(FillRule::EvenOdd);
        let chart = "M10 200C100 -100 200 400 300 90S380 300 390 20";
        for (name, d, style, most) in [
            ("line", chart, &line, 30_000),
            ("ring", "M20 20H380V280H20ZM60 60H340V240H60Z", &fill, 80_000),
        ] {
            let (path, _) = parse_path_data(d);
            for fwd in [
                IDENTITY,
                [1.0, 0.0, 0.0, 1.0, 7.4, -3.6],
                [0.8, 0.0, 0.0, 1.0, 12.3, 20.7],
            ] {
                let xf = Xf::new(fwd);
                let bounds = edges::bounds_through(&path, &IDENTITY).unwrap();
                let unit = edges::unit_of(&xf, &IDENTITY, bounds).unwrap();
                let prog = edges::program(&path, &IDENTITY, style, unit).unwrap();
                let reached = Reached::new(&prog, &xf).expect("upright");
                let mut read = 0;
                for y in 0..320 {
                    let mut held = vec![false; 420];
                    let mut x = 0;
                    while let Some((from, to)) = reached.next(x, y) {
                        let (from, to) = (from.max(x), to.min(420));
                        held.get_mut(from..to).into_iter().flatten().for_each(|h| *h = true);
                        x = to.max(from);
                        if x >= 420 {
                            break;
                        }
                    }
                    for (x, held) in held.into_iter().enumerate() {
                        read += usize::from(held);
                        let a = edges::coverage(&prog.stops, local(&xf, x, y), xf.axes(x, y));
                        assert!(held || a == 0.0, "{name}: pixel ({x}, {y}) through {fwd:?} is covered");
                    }
                }
                assert!(read < most, "{name}: {read} pixels read through {fwd:?}");
                assert!(Reached::new(&prog, &Xf::new([0.9, 0.1, -0.1, 0.9, 0.0, 0.0])).is_none());
            }
        }
    }
}
