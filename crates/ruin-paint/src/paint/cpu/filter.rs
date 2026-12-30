//! `filter` on the CPU ([`Cmd::PushFilter`]): what's inside draws into a layer, which the steps run over and the
//! result composites through the clips and fades around it. `backdrop-filter` ([`Cmd::Backdrop`]) runs them over
//! a copy of what's under it. The GPU renderer runs the same steps as passes; this
//! is what they're held to. Blurs run on what the layers hold (linear light, when the page blends in it); what
//! changes colors is worked out in sRGB, as CSS says.

use std::sync::Arc;

use super::*;
use crate::paint::filter::{
    FilterStep, apply_matrix, apply_tritone, blur_reach, mul_matrix, scaled_filter_reach, shadow_matrix,
};

/// What a filter's layer set aside while it's open: the clips and fade around it, which its result composites
/// through (what's inside is clipped only to as far as the steps reach past them).
pub(crate) struct FilterLayer {
    steps: Arc<[FilterStep]>,
    /// How much the transform it opened in scales distances: its steps' lengths grow with it.
    scale: f32,
    clips: Vec<Clip>,
    alpha: f32,
    /// What was drawn around it before it opened.
    drawn: Option<Region>,
}

impl Raster {
    pub(crate) fn push_filter(&mut self, steps: &Arc<[FilterStep]>) {
        let scale = self.xf().scale;
        let reach = scaled_filter_reach(steps, scale);
        let clips = std::mem::take(&mut self.clips);
        if let Some(outer) = clips.last() {
            let b = outer.bounds;
            let e = [b[0] - reach, b[1] - reach, b[2] + reach, b[3] + reach];
            let shape = ClipShape::Rect(RRect::new(
                crate::paint::Rect::new(e[0], e[1], e[2] - e[0], e[3] - e[1]),
                [0.0; 4],
            ));
            self.clips.push(Clip::new(shape, Xf::IDENTITY, e, (self.w, self.h)));
        }
        let alpha = std::mem::replace(&mut self.alpha, 1.0);
        let drawn = self.drawn.replace(None);
        let (px, written) = self.new_layer();
        self.layers.push(Layer {
            px,
            written: std::cell::Cell::new(written),
            opacity: 1.0,
            blend: BlendMode::Normal,
            mask: LayerMask::None,
            filter: Some(Box::new(FilterLayer {
                steps: steps.clone(),
                scale,
                clips,
                alpha,
                drawn,
            })),
            projection: None,
        });
    }

    /// Closes the innermost filter: runs its steps over its layer and composites the result.
    pub(crate) fn pop_filter(&mut self) {
        if self.layers.len() < 2 || !matches!(self.layers.last(), Some(l) if l.filter.is_some()) {
            return;
        }
        self.draw_over_glass();
        let mut top = self.layers.pop().expect("a filter's layer");
        let f = top.filter.take().expect("a filter");
        self.clips = f.clips;
        self.alpha = f.alpha;
        // Where what the steps so far made isn't transparent, inside the limit: they run only there, growing it as
        // far as they reach, and read transparent pixels everywhere else, as they would running everywhere.
        let (Some(area), Some(out)) = (self.drawn.replace(f.drawn), self.shown()) else {
            self.keep(top);
            return;
        };
        let memory = (std::mem::take(&mut top.px), top.written.get());
        let ((cur, written), area, m) = self.run_steps(memory, area, out, &f.steps, f.scale);
        self.drawn.set(spare::add(self.drawn.get(), area));
        self.composite(&cur, area, m);
        top.px = cur;
        top.written.set(written);
        self.keep(top);
    }

    /// Where what a filter's steps make shows: inside the clips and the limit, and on the page alone, but for what's in
    /// another filter, which carries what's past the page's edges onto it, or in a projection. None when none of it does.
    fn shown(&self) -> Option<Region> {
        let mut shown = self.limit;
        if !self.layers.iter().any(|l| l.filter.is_some() || l.projection.is_some()) {
            shown = shown.meet(self.page)?;
        }
        let Some(clip) = self.clips.last() else {
            return Some(shown);
        };
        let [x0, y0, x1, y1] = clip.bounds;
        shown.meet(Region {
            x0: x0.floor().max(0.0) as usize,
            y0: y0.floor().max(0.0) as usize,
            x1: x1.ceil().max(0.0) as usize,
            y1: y1.ceil().max(0.0) as usize,
        })
    }

    /// Draws what's under `rect` so far in this layer, run through `steps`, over itself in `rect` through the
    /// clips and fade ([`Cmd::Backdrop`]). The steps read as far around it as they reach, inside the limit and,
    /// outside every filter, the page: past the page's edges they read transparent pixels, as the GPU's copy of
    /// its target has, whatever the page's canvas is or what's drawn there for filters to read. Faded to nothing
    /// (a hover card kept drawn at opacity 0 for its fade), it composites nothing, so it reads and filters nothing.
    /// In `own` layers of its element's it reads what's under them all, and what the innermost holds then is drawn over
    /// it once that's all drawn ([`Self::draw_over_glass`]), as the GPU has it.
    pub(crate) fn backdrop(&mut self, rect: &crate::paint::Rect, steps: &[FilterStep], own: u8) {
        if self.alpha <= 0.0 {
            return;
        }
        let Some(out) = self.region([rect.x, rect.y, rect.right(), rect.bottom()]) else {
            return;
        };
        let scale = self.xf().scale;
        let (w, h, l) = (self.w, self.h, self.limit);
        let under = (self.layers.len() - 1).saturating_sub(own.into());
        let l = match self.layers[..=under].iter().any(|l| l.filter.is_some()) {
            true => l,
            false => l.meet(self.page).unwrap_or(Region::NONE),
        };
        let read = out.grown(scaled_filter_reach(steps, scale), w, h);
        let read = Region {
            x0: read.x0.max(l.x0),
            y0: read.y0.max(l.y0),
            x1: read.x1.min(l.x1),
            y1: read.y1.min(l.y1),
        };
        // Reading nothing, it filters transparent pixels.
        let read = if read.x0 < read.x1 && read.y0 < read.y1 {
            read
        } else {
            Region::NONE
        };
        let (src, written) = self.new_layer();
        let src = copy_region(src, &self.layers[under].px, w, read);
        let (cur, _, m) = self.run_steps((src, spare::add(written, read)), read, out, steps, scale);
        self.composite(&cur.0, out, m);
        self.give(cur);
        if own > 0 && self.layers.len() > 1 {
            let (px, written) = self.new_layer();
            let depth = self.layers.len();
            let top = self.layers.last_mut().expect("the element's own layer");
            let glass = (std::mem::replace(&mut top.px, px), top.written.replace(written));
            self.glass.push((depth, glass));
        }
    }

    /// Puts the glass of the element whose layer closes, if that's what the layer began with, under what it holds.
    pub(crate) fn draw_over_glass(&mut self) {
        let Some((_, (mut px, written))) = self.glass.pop_if(|(depth, _)| *depth == self.layers.len()) else {
            return;
        };
        let (w, l) = (self.w, self.limit);
        let top = self.layers.last_mut().expect("the element's own layer");
        let over = top.written.get().and_then(|r| r.meet(l));
        for y in over.map_or(0..0, |r| r.y0..r.y1) {
            let r = over.unwrap_or(Region::NONE);
            let row = y * w + r.x0..y * w + r.x1;
            for (d, s) in px[row.clone()].iter_mut().zip(&top.px[row]) {
                if s[3] > 0.0 {
                    blend(d, *s, 1.0);
                }
            }
        }
        let written = over.map_or(written, |r| spare::add(written, r));
        let drawn = (std::mem::replace(&mut top.px, px), top.written.replace(written));
        self.give(drawn);
    }

    /// `px`, run through `color` steps first and `m` last, over the layer below in `area`, through the clips
    /// and fade.
    fn composite(&mut self, px: &[[f32; 4]], area: Region, m: Option<[f32; 16]>) {
        let (w, alpha, space) = (self.w, self.alpha, self.space);
        self.wrote(area);
        for y in area.y0..area.y1 {
            // Where the clips cover the row whole, their coverage is 1 and isn't worked out.
            let (a, b) = self.inside(y, area);
            for x in area.x0..area.x1 {
                let c = px[y * w + x];
                let c = m.map_or(c, |m| space.in_srgb(c, |c| apply_matrix(&m, c)));
                if c[3] > 0.0 {
                    let cov = match a <= x && x < b {
                        true => alpha,
                        false => alpha * self.clip_coverage(x, y),
                    };
                    if cov > 0.0 {
                        blend(&mut self.layers.last_mut().expect("base layer").px[y * w + x], c, cov);
                    }
                }
            }
        }
    }

    /// Runs `steps` (their lengths times `scale`) over `cur`, transparent outside `area`: what they made, where
    /// it isn't transparent in `out`, and the matrix still to apply to it (as the GPU's composite does). Each step works
    /// out only what comes to show in `out`, so outside that a layer may hold what an earlier step made.
    fn run_steps(
        &mut self,
        (mut cur, mut written): spare::Memory,
        mut area: Region,
        out: Region,
        steps: &[FilterStep],
        scale: f32,
    ) -> (spare::Memory, Region, Option<[f32; 16]>) {
        let (w, h, l, space) = (self.w, self.h, self.limit, self.space);
        // What of `r` the steps from `i` on carry into `out`.
        let shows = |r: Region, i: usize| {
            let near = out.grown(scaled_filter_reach(&steps[i..], scale), w, h);
            near.meet(l).and_then(|n| n.meet(r)).unwrap_or(Region::NONE)
        };
        let grown = |r: Region, by: f32| match r.area() {
            0 => r,
            _ => r.grown(by, w, h),
        };
        let mut m: Option<[f32; 16]> = None;
        for (i, step) in steps.iter().enumerate() {
            area = shows(area, i);
            match *step {
                FilterStep::Blur(sigma) => {
                    let from = area;
                    area = shows(grown(from, blur_reach(sigma * scale) as f32), i + 1);
                    (cur, written) = self.blurred::<0>((cur, written), sigma * scale, from, area);
                }
                FilterStep::Matrix(n) => m = Some(m.map_or(n, |m| mul_matrix(&n, &m))),
                FilterStep::Tritone {
                    dark,
                    midtone,
                    bright,
                    blend,
                } => {
                    // In place, after the matrix so far (the GPU composites into a pass of its own).
                    for y in area.y0..area.y1 {
                        for x in area.x0..area.x1 {
                            cur[y * w + x] = space.in_srgb(cur[y * w + x], |c| {
                                let c = m.map_or(c, |m| apply_matrix(&m, c));
                                apply_tritone(dark, midtone, bright, blend, c)
                            });
                        }
                    }
                    (m, written) = (None, spare::add(written, area));
                }
                FilterStep::Shadow { offset, sigma, color } | FilterStep::ShadowOnly { offset, sigma, color } => {
                    let only = matches!(step, FilterStep::ShadowOnly { .. });
                    let (source, rest) = self.new_layer();
                    let mut source = (copy_region(source, &cur, w, area), spare::add(rest, area));
                    let reach = blur_reach(sigma * scale) as f32;
                    let blur_area = shows(grown(area, reach), i);
                    // The shadow's color is the source's alpha times its own unless a matrix before it mixes the
                    // source's color in: then only alpha is blurred, the rest left transparent.
                    source = match m {
                        None => self.blurred::<3>(source, sigma * scale, area, blur_area),
                        Some(_) => self.blurred::<0>(source, sigma * scale, area, blur_area),
                    };
                    let shadow = mul_matrix(
                        &shadow_matrix(color),
                        &m.unwrap_or(crate::paint::filter::IDENTITY_MATRIX),
                    );
                    // Moved by whole pixels, as the GPU moves it.
                    let [dx, dy] = offset.map(|v| (v * scale).round());
                    area = shows(grown(area, dx.abs().max(dy.abs()) + reach), i + 1);
                    let b = blur_area;
                    let (mut out, rest) = self.new_layer();
                    for y in area.y0..area.y1 {
                        let sy = y as f32 - dy;
                        for x in area.x0..area.x1 {
                            let sx = x as f32 - dx;
                            let mut d = [0.0; 4];
                            if sx >= b.x0 as f32 && sy >= b.y0 as f32 && sx < b.x1 as f32 && sy < b.y1 as f32 {
                                let s = source.0[sy as usize * w + sx as usize];
                                if s[3] > 0.0 {
                                    blend(&mut d, space.in_srgb(s, |s| apply_matrix(&shadow, s)), 1.0);
                                }
                            }
                            let c = cur[y * w + x];
                            let c = m.map_or(c, |m| space.in_srgb(c, |c| apply_matrix(&m, c)));
                            if !only {
                                blend(&mut d, c, 1.0);
                            }
                            out[y * w + x] = d;
                        }
                    }
                    self.give(source);
                    let out_written = spare::add(rest, area);
                    self.give((
                        std::mem::replace(&mut cur, out),
                        std::mem::replace(&mut written, out_written),
                    ));
                    m = None;
                }
            }
        }
        ((cur, written), area, m)
    }
}

/// `src`'s pixels inside `l` copied into `dst`.
fn copy_region(mut dst: Vec<[f32; 4]>, src: &[[f32; 4]], w: usize, l: Region) -> Vec<[f32; 4]> {
    for y in l.y0..l.y1 {
        dst[y * w + l.x0..y * w + l.x1].copy_from_slice(&src[y * w + l.x0..y * w + l.x1]);
    }
    dst
}
