//! Paths: from a mask of what they cover, kept from drawing to drawing, or from their edges ([`super::edge_path`]).

use super::edge_path::ProgramKey;
use super::ink::Ink;
use super::kept::{Holds, Kept};
use super::mask_runs::{MaskRuns, Stretch, path_runs_with};
use super::*;

/// A path's mask, as it's drawn: in runs where it lands on whole pixels, with a texel for every pixel where it's filtered.
#[derive(Clone)]
pub(crate) enum PathMask {
    Runs(MaskRuns),
    /// A clip path's too.
    Texels(GlyphMask),
}

/// Paths' masks, and clip paths'.
pub(crate) type PathMasks = Kept<vector::MaskKey, PathMask>;

impl Holds for PathMask {
    fn holds(&self) -> usize {
        match self {
            PathMask::Runs(m) => m.holds(),
            PathMask::Texels(m) => size_of_val(&m.cov[..]),
        }
    }
}

impl PathMask {
    /// The mask of `path`, drawn through `t`, to draw on `whole` pixels or to filter, made in `room`.
    pub(super) fn new(path: &Path, t: &Transform, style: &PathStyle, whole: bool, room: &mut MaskScratch) -> PathMask {
        let sub = snap_path(t).2;
        match whole {
            true => PathMask::Runs(path_runs_with(path, t, style, sub, room).clone()),
            false => PathMask::Texels(path_mask(path, t, style, sub)),
        }
    }

    /// Whether it can be drawn on `whole` pixels, or filtered.
    fn draws(&self, whole: bool) -> bool {
        whole || matches!(self, PathMask::Texels(_))
    }
}

/// What a path is drawn from, by the key it's kept by.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Way {
    /// Its edges; or its mask, when it makes no program.
    Edges(ProgramKey),
    /// Its mask, and whether that lands on whole pixels.
    Mask(vector::MaskKey, bool),
}

impl Way {
    /// What `path`, drawn through `t` inside `xf`, is drawn from.
    pub(super) fn of(path: &Path, t: &Transform, style: &PathStyle, xf: &Xf) -> Way {
        match edge_path::key(path, t, style, xf) {
            Some(key) => Way::Edges(key),
            None => Way::mask(path, t, style, xf),
        }
    }

    fn mask(path: &Path, t: &Transform, style: &PathStyle, xf: &Xf) -> Way {
        Way::Mask(vector::mask_key(path, t, snap_path(t).2, style), xf.whole_pixels())
    }
}

impl Raster {
    /// Whether what a path is drawn from is kept.
    pub(super) fn has(&self, way: &Way) -> bool {
        match way {
            Way::Edges(key) => self.programs.get(key).is_some(),
            Way::Mask(key, whole) => self.paths.get(key).is_some_and(|m| m.draws(*whole)),
        }
    }

    /// Lets go of what's kept for paths and wasn't used lately when it's a lot, before a drawing.
    pub(super) fn trim_paths(&mut self) {
        Arc::make_mut(&mut self.paths).trim();
        Arc::make_mut(&mut self.programs).trim();
    }

    /// The mask of the clip path `c`, kept by `key`: taken out while it's open, but by a band's raster, which copies it.
    pub(super) fn take_clip(&mut self, c: &ClipPath, sub: [u8; 2], key: &vector::MaskKey) -> GlyphMask {
        let mask = match self.shared {
            true => self.paths.get(key).cloned(),
            false => Arc::make_mut(&mut self.paths).remove(key),
        };
        match mask {
            Some(PathMask::Texels(mask)) => mask,
            _ => clip_mask(c, sub),
        }
    }

    pub(crate) fn path(&mut self, path: &Path, t: &Transform, style: &PathStyle, brush: &Brush) {
        let gradient;
        let ink = match brush {
            Brush::Solid(c) => Ink::solid(self.space.ink(premul(*c))),
            Brush::Gradient(g) => {
                let Some(to_unit) = g.to_unit_through(t) else {
                    // It draws nothing.
                    return;
                };
                gradient = PathGradient {
                    to_unit,
                    ..(**g).clone()
                };
                Ink::gradient(&gradient)
            }
        };
        let mut way = Way::of(path, t, style, &self.xf());
        if let Way::Edges(key) = way {
            if self.edge_path(path, t, style, key, &ink) {
                return;
            }
            way = Way::mask(path, t, style, &self.xf());
        }
        let Way::Mask(key, whole) = way else {
            return;
        };
        let (ox, oy, _) = snap_path(t);
        let cache = Arc::clone(&self.paths);
        let kept = cache.get(&key).filter(|m| m.draws(whole));
        let fresh = match kept {
            Some(_) => None,
            None => Some(PathMask::new(path, t, style, whole, &mut self.masks)),
        };
        let at = |x: i32, y: i32| ((ox as i32).saturating_add(x), (oy as i32).saturating_add(y));
        match fresh.as_ref().or(kept).expect("a path's mask") {
            PathMask::Runs(m) => self.mask_runs(m, at(m.x, m.y), &ink),
            PathMask::Texels(m) => self.texels(m, at(m.x, m.y), &ink),
        }
        if let Some(fresh) = fresh
            && !self.shared
        {
            drop(cache);
            Arc::make_mut(&mut self.paths).insert(key, fresh);
        }
    }

    /// Blends `ink` through `mask`, its top-left pixel at `at` in local coordinates, through a transform that moves it by
    /// whole pixels.
    fn mask_runs(&mut self, mask: &MaskRuns, at: (i32, i32), ink: &Ink<'_>) {
        let Some((reg, [mx, my])) = self.whole_region(at, (mask.w, mask.h)) else {
            return;
        };
        for y in reg.y0..reg.y1 {
            let inside = self.inside(y, reg);
            for (texels, has) in mask.row((y as i32 - my) as usize) {
                let [from, to] = [texels.start, texels.end].map(|x| mx.saturating_add(x as i32).max(0) as usize);
                let (a, b) = (from.max(reg.x0), to.min(reg.x1));
                if a >= b {
                    continue;
                }
                match has {
                    Stretch::Flat(v) => self.ink_flat(y, a..b, v, ink, inside),
                    Stretch::Each(cov) => {
                        let first = (a as i32 - mx) as usize - texels.start;
                        self.ink_each(y, a, &cov[first..][..b - a], ink, inside);
                    }
                }
            }
        }
    }

    /// [`Raster::mask_runs`] of a mask with a texel for every pixel, filtered bilinearly through a transform that doesn't
    /// land it on whole pixels.
    pub(crate) fn texels(&mut self, mask: &GlyphMask, at: (i32, i32), ink: &Ink<'_>) {
        if self.xf().whole_pixels() {
            let Some((reg, [mx, my])) = self.whole_region(at, (mask.w, mask.h)) else {
                return;
            };
            for y in reg.y0..reg.y1 {
                let inside = self.inside(y, reg);
                let row = (y as i32 - my) as usize * mask.w;
                let [a, b] = [reg.x0, reg.x1].map(|x| row + (x as i32 - mx) as usize);
                self.ink_each(y, reg.x0, &mask.cov[a..b], ink, inside);
            }
            return;
        }
        let end = |from: i32, by: usize| from.saturating_add(by as i32) as f32;
        let (mx, my) = (at.0 as f32, at.1 as f32);
        let Some(reg) = self.region([mx, my, end(at.0, mask.w), end(at.1, mask.h)]) else {
            return;
        };
        let xf = self.xf();
        let mut cov = [0.0; ink::CHUNK];
        for y in reg.y0..reg.y1 {
            let inside = self.inside(y, reg);
            for x0 in (reg.x0..reg.x1).step_by(ink::CHUNK) {
                let cov = &mut cov[..ink::CHUNK.min(reg.x1 - x0)];
                for (i, v) in cov.iter_mut().enumerate() {
                    let [lx, ly] = local(&xf, x0 + i, y);
                    *v = bilinear(mask, lx - mx - 0.5, ly - my - 0.5);
                }
                self.ink_each(y, x0, cov, ink, inside);
            }
        }
    }
}
