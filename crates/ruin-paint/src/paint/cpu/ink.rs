//! A path's color put down a stretch of a row at a time: one color, or a gradient's.

use super::*;

/// How many pixels are worked out together.
pub(super) const CHUNK: usize = 64;

/// What a path is drawn in, made ready for all its pixels.
pub(crate) struct Ink<'a> {
    /// Its color, when it's of one.
    solid: [f32; 4],
    gradient: Option<Ramp<'a>>,
}

/// A gradient with its stops as [`sample`] works each out.
struct Ramp<'a> {
    gradient: &'a PathGradient,
    stops: smallvec::SmallVec<[RampStop; 4]>,
}

/// A stop's place and premultiplied color, and how far off the next one's are.
struct RampStop {
    offset: f32,
    color: [f32; 4],
    span: f32,
    more: [f32; 4],
}

impl<'a> Ink<'a> {
    pub(crate) fn solid(c: [f32; 4]) -> Ink<'a> {
        Ink {
            solid: c,
            gradient: None,
        }
    }

    /// `gradient` is in the coordinates of the command it's drawn by.
    pub(crate) fn gradient(gradient: &'a PathGradient) -> Ink<'a> {
        let s = &gradient.stops;
        let stop = |(i, a): (usize, &Stop)| {
            let b = s.get(i + 1).unwrap_or(a);
            let (color, next) = (premul(a.color), premul(b.color));
            RampStop {
                offset: a.offset,
                color,
                span: b.offset - a.offset,
                more: std::array::from_fn(|k| next[k] - color[k]),
            }
        };
        Ink {
            solid: [0.0; 4],
            gradient: Some(Ramp {
                gradient,
                stops: s.iter().enumerate().map(stop).collect(),
            }),
        }
    }
}

impl Ramp<'_> {
    /// The color at `t`, bit for bit [`sample`]'s.
    #[inline]
    fn at(&self, t: f32) -> [f32; 4] {
        let Some((last, rest)) = self.stops.split_last() else {
            return [0.0; 4];
        };
        let first = &self.stops[0];
        if t <= first.offset {
            return first.color;
        }
        for (a, b) in rest.iter().zip(&self.stops[1..]) {
            if t <= b.offset {
                let f = if a.span > 0.0 { (t - a.offset) / a.span } else { 1.0 };
                return std::array::from_fn(|k| a.color[k] + a.more[k] * f);
            }
        }
        last.color
    }

    /// The colors of the pixels from `x0` of row `y`, seen through `xf`, for a layer that blends as `space` says.
    fn row(&self, xf: &Xf, (x0, y): (usize, usize), space: Blend, out: &mut [[f32; 4]]) {
        let mut ts = [0.0; CHUNK];
        let ts = &mut ts[..out.len()];
        match xf.moves_only() {
            true => {
                let (py, e) = (y as f32 + 0.5 - xf.fwd[5], xf.fwd[4]);
                self.gradient.ts(ts, |i| [(x0 + i) as f32 + 0.5 - e, py]);
            }
            false => self.gradient.ts(ts, |i| local(xf, x0 + i, y)),
        }
        for (c, &t) in out.iter_mut().zip(&*ts) {
            *c = space.ink(self.at(t));
        }
    }
}

impl Raster {
    /// Blends `ink` over pixels `run` of row `y`, each covered `cov`, as [`Raster::put`] would each. `inside` is the
    /// row's [`Raster::inside`].
    pub(crate) fn ink_flat(&mut self, y: usize, run: Range<usize>, cov: f32, ink: &Ink<'_>, inside: (usize, usize)) {
        // Nothing, or not a number.
        if cov.is_nan() || cov <= 0.0 {
            return;
        }
        if ink.gradient.is_some() {
            let same = [cov; CHUNK];
            for x in run.clone().step_by(CHUNK) {
                self.ink_each(y, x, &same[..CHUNK.min(run.end - x)], ink, inside);
            }
            return;
        }
        let (a, b) = (inside.0.clamp(run.start, run.end), inside.1.clamp(run.start, run.end));
        let (a, b) = if a < b { (a, b) } else { (run.end, run.end) };
        for x in (run.start..a).chain(b..run.end) {
            self.put(x, y, ink.solid, cov);
        }
        self.put_run(y, a, b, ink.solid, cov);
    }

    /// Blends `ink` over the pixels of row `y` from `x0`, covered as `cov` has each, as [`Raster::put`] would each.
    /// `inside` is the row's [`Raster::inside`].
    pub(crate) fn ink_each(&mut self, y: usize, x0: usize, cov: &[f32], ink: &Ink<'_>, inside: (usize, usize)) {
        let Some(ramp) = &ink.gradient else {
            return self.put_mask_row(y, x0, cov, ink.solid, inside);
        };
        let xf = self.xf();
        let mut colors = [[0.0; 4]; CHUNK];
        for (k, cov) in cov.chunks(CHUNK).enumerate() {
            if cov.iter().all(|v| *v <= 0.0) {
                continue;
            }
            let x0 = x0 + k * CHUNK;
            let colors = &mut colors[..cov.len()];
            ramp.row(&xf, (x0, y), self.space, colors);
            if inside.0 <= x0 && x0 + cov.len() <= inside.1 {
                let (at, alpha) = (self.at(x0, y), self.alpha);
                let row = &mut self.layers.last_mut().expect("layer").px[at..][..cov.len()];
                for ((d, c), v) in row.iter_mut().zip(&*colors).zip(cov) {
                    // `put`'s coverage, the clips' being 1.
                    let v = v * alpha;
                    if v > 0.0 {
                        blend(d, *c, v);
                    }
                }
                continue;
            }
            for (i, (c, &v)) in colors.iter().zip(cov).enumerate() {
                if v > 0.0 {
                    self.put_within(x0 + i, y, *c, v, inside);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
