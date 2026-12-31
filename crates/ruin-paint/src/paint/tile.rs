//! Shared repeating image/gradient geometry and gap coverage.

use crate::paint::Rect;

/// A tile a gradient is drawn in, as a background layer's: from `origin`, `size` big, repeated on each axis
/// whose `repeat` is set and drawn once on the others, with nothing past it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tile {
    pub origin: [f32; 2],
    pub size: [f32; 2],
    pub repeat: [bool; 2],
    /// Empty distance between copies on each repeating axis; zero for touching tiles. Ignored
    /// on axes that do not repeat. Like size/origin, measured in the command's local coordinates.
    pub gap: [f32; 2],
}

impl Tile {
    /// Whether repeating copies are separated on either axis.
    pub fn has_gaps(&self) -> bool {
        (0..2).any(|k| self.repeat[k] && self.gap[k] > 0.0)
    }

    /// Coverage of the repeating gaps over a local pixel footprint. Each axis integrates its
    /// periodic mask, so even gaps/tiles smaller than a pixel have stable coverage, with no loop
    /// over copies. Clipping the footprint to the shape avoids antialiasing a shared edge twice.
    /// Axis-aligned footprints are exact; affine transforms use their projected pixel extents.
    /// Ported in paint.wgsl `gap_axis` / `tile_gaps`.
    pub fn gap_coverage(&self, shape: Rect, p: [f32; 2], footprint: [f32; 2]) -> f32 {
        let mut coverage = 1.0;
        for k in 0..2 {
            if !self.repeat[k] || self.gap[k] <= 0.0 {
                continue;
            }
            let a = (p[k] - footprint[k] * 0.5).max([shape.x, shape.y][k]);
            let b = (p[k] + footprint[k] * 0.5).min([shape.right(), shape.bottom()][k]);
            let len = b - a;
            if len <= 0.0 {
                continue;
            }
            let size = self.size[k];
            let gap = self.gap[k];
            let period = size + gap;
            let d = a - self.origin[k];
            let start = d - period * (d / period).floor();
            let full = (len / period).floor();
            let tail = len - full * period;
            let integral = |at: f32| {
                let n = (at / period).floor();
                n * gap + (at - n * period - size).clamp(0.0, gap)
            };
            let empty = full * gap + integral(start + tail) - integral(start);
            coverage *= (1.0 - empty / len).clamp(0.0, 1.0);
        }
        coverage
    }

    /// Weighted sample positions for the painted intervals in a pixel footprint. A periodic
    /// interval consists of whole copies and at most two partial copies, independent of its
    /// length. Sample their centroids; this integrates linear color exactly and approximates
    /// nonlinear gradients without selecting an arbitrary neighbor at the middle of a gap.
    /// The weights exclude empty space; `gap_coverage` applies that separately.
    pub(crate) fn samples(&self, shape: Rect, p: [f32; 2], footprint: [f32; 2]) -> [[(f32, f32); 3]; 2] {
        let placed = self.place(p);
        std::array::from_fn(|k| {
            if !self.repeat[k] || self.gap[k] <= 0.0 {
                return [(placed[k], 1.0), (0.0, 0.0), (0.0, 0.0)];
            }
            let a = (p[k] - footprint[k] * 0.5).max([shape.x, shape.y][k]);
            let b = (p[k] + footprint[k] * 0.5).min([shape.right(), shape.bottom()][k]);
            let len = (b - a).max(0.0);
            let size = self.size[k];
            let period = size + self.gap[k];
            let d = a - self.origin[k];
            let start = d - period * (d / period).floor();
            let full = (len / period).floor();
            let end = start + len - full * period;
            let first = (end.min(size) - start).max(0.0);
            let second = (end - period).clamp(0.0, size);
            let weights = [full * size, first, second];
            let sum = weights.iter().sum::<f32>();
            let points = [size * 0.5, start + first * 0.5, second * 0.5];
            std::array::from_fn(|i| {
                (
                    self.origin[k] + points[i],
                    if sum > 0.0 { weights[i] / sum } else { 0.0 },
                )
            })
        })
    }

    /// The part of `shape` reached by the tile on axes that do not repeat.
    pub fn bounds(&self, shape: Rect) -> Rect {
        let mut lo = [shape.x, shape.y];
        let mut hi = [shape.right(), shape.bottom()];
        for k in 0..2 {
            if !self.repeat[k] {
                lo[k] = lo[k].max(self.origin[k]);
                hi[k] = hi[k].min(self.origin[k] + self.size[k]);
            }
        }
        Rect::new(lo[0], lo[1], (hi[0] - lo[0]).max(0.0), (hi[1] - lo[1]).max(0.0))
    }

    /// Point `p` brought into the first tile on each axis that repeats (paint.wgsl `tiled`). Where the paint
    /// ends, past the tile on an axis that doesn't, is [`Tile::cut`]'s.
    pub fn place(&self, p: [f32; 2]) -> [f32; 2] {
        let mut q = p;
        for k in 0..2 {
            if self.repeat[k] {
                let d = p[k] - self.origin[k];
                let period = self.size[k] + self.gap[k];
                // Choose the nearest copy across a gap so antialiased edges sample that copy's
                // edge color, not the opposite edge of its neighbor.
                q[k] = self.origin[k] + d - period * ((d + self.gap[k] * 0.5) / period).floor();
            }
        }
        q
    }

    /// The rectangle the paint ends at, antialiased as a shape's edges are, in a fill of `shape`: the tile's
    /// sides on the axes it doesn't repeat on, those that end inside `shape`; the others reach past it, so the
    /// shape's own edge is the only one there (two edges on one line would each half cover its pixels).
    /// `None` when nothing ends inside it (paint.wgsl `tile_cut`).
    pub fn cut(&self, shape: Rect) -> Option<Rect> {
        const PAST: f32 = 2.0;
        const ON: f32 = 1e-3;
        let (lo, hi) = ([shape.x, shape.y], [shape.right(), shape.bottom()]);
        let (mut a, mut b) = ([lo[0] - PAST, lo[1] - PAST], [hi[0] + PAST, hi[1] + PAST]);
        let mut cuts = false;
        for k in 0..2 {
            if self.repeat[k] {
                continue;
            }
            let (start, end) = (self.origin[k], self.origin[k] + self.size[k]);
            if start > lo[k] + ON {
                (a[k], cuts) = (start, true);
            }
            if end < hi[k] - ON {
                (b[k], cuts) = (end, true);
            }
        }
        cuts.then(|| Rect::new(a[0], a[1], (b[0] - a[0]).max(0.0), (b[1] - a[1]).max(0.0)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gaps_filter_subpixel_widths_many_copies_and_shared_edges() {
        let mut tile = Tile {
            origin: [0.0; 2],
            size: [3.0, 10.0],
            repeat: [true, false],
            gap: [0.25, 0.0],
        };
        let shape = Rect::new(0.0, 0.0, 100.0, 10.0);
        let cov = tile.gap_coverage(shape, [3.125, 5.0], [1.0; 2]);
        assert!((cov - 0.75).abs() < 1e-6, "{cov}");
        assert_eq!(
            tile.gap_coverage(shape, [0.0, 5.0], [1.0; 2]),
            1.0,
            "the shape alone antialiases the first edge"
        );
        tile.size[0] = 0.001;
        tile.gap[0] = 0.001;
        let cov = tile.gap_coverage(shape, [50.0, 5.0], [100.0, 1.0]);
        assert!((cov - 0.5).abs() < 1e-5, "{cov}");
        tile.origin[0] = -10.0;
        let cov = tile.gap_coverage(shape, [0.0, 5.0], [1.0; 2]);
        assert!((cov - 0.5).abs() < 0.001, "negative phase: {cov}");
    }

    #[test]
    fn gaps_choose_the_nearest_copy_and_move_and_scale_with_it() {
        let tile = Tile {
            origin: [4.0, 5.0],
            size: [10.0, 8.0],
            repeat: [true, true],
            gap: [4.0, 2.0],
        };
        assert_eq!(tile.place([15.0, 14.5]), [15.0, 4.5]);
        assert_eq!(tile.place([17.0, 16.0]), [3.0, 6.0]);
        let list = crate::paint::DisplayList {
            cmds: vec![crate::paint::Cmd::Fill {
                joins: [false; 4],
                shape: crate::paint::RRect::new(Rect::new(0.0, 0.0, 100.0, 100.0), [0.0; 4]),
                paint: crate::paint::Paint::Linear {
                    start: [0.0; 2],
                    end: [10.0, 0.0],
                    stops: vec![].into(),
                    repeat: false,
                    tile: Some(std::sync::Arc::new(tile)),
                },
            }],
            ..Default::default()
        };
        let scaled = list.scaled(2.0);
        let crate::paint::Cmd::Fill {
            paint: crate::paint::Paint::Linear { tile: Some(t), .. },
            ..
        } = &scaled.cmds[0]
        else {
            panic!("tile")
        };
        assert_eq!(t.gap, [8.0, 4.0]);
        assert_eq!(t.origin, [8.0, 10.0]);
    }
}
