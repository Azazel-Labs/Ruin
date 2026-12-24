//! `filter` on the CPU ([`Cmd::PushFilter`]): what's inside draws into a layer, which the steps run over and the
//! result composites through the clips and fades around it. `backdrop-filter` ([`Cmd::Backdrop`]) runs them over
//! a copy of what's under it. The GPU renderer runs the same steps as passes; this
//! is what they're held to. Blurs run on what the layers hold (linear light, when the page blends in it); what
//! changes colors is worked out in sRGB, as CSS says.

use std::sync::Arc;

use super::*;
use crate::paint::filter::{
    FilterStep, apply_matrix, apply_tritone, blur_reach, blur_weight, mul_matrix, scaled_filter_reach, shadow_matrix,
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
        let mut top = self.layers.pop().expect("a filter's layer");
        let f = top.filter.take().expect("a filter");
        self.clips = f.clips;
        self.alpha = f.alpha;
        // Where what the steps so far made isn't transparent, inside the limit: they run only there, growing it as
        // far as they reach, and read transparent pixels everywhere else, as they would running everywhere.
        let Some(area) = self.drawn.replace(f.drawn) else {
            self.keep(top);
            return;
        };
        let memory = (std::mem::take(&mut top.px), top.written.get());
        let ((cur, written), area, m) = self.run_steps(memory, area, &f.steps, f.scale);
        self.drawn.set(Region::union(self.drawn.get(), Some(area)));
        self.composite(&cur, area, m);
        top.px = cur;
        top.written.set(written);
        self.keep(top);
    }

    /// Draws what's under `rect` so far in this layer, run through `steps`, over itself in `rect` through the
    /// clips and fade ([`Cmd::Backdrop`]). The steps read as far around it as they reach, inside the limit and,
    /// outside every filter, the page: past the page's edges they read transparent pixels, as the GPU's copy of
    /// its target has, whatever the page's canvas is or what's drawn there for filters to read. Faded to nothing
    /// (a hover card kept drawn at opacity 0 for its fade), it composites nothing, so it reads and filters nothing.
    pub(crate) fn backdrop(&mut self, rect: &crate::paint::Rect, steps: &[FilterStep]) {
        if self.alpha <= 0.0 {
            return;
        }
        let Some(out) = self.region([rect.x, rect.y, rect.right(), rect.bottom()]) else {
            return;
        };
        let scale = self.xf().scale;
        let (w, h, l) = (self.w, self.h, self.limit);
        let l = match self.layers.iter().any(|l| l.filter.is_some()) {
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
        let src = copy_region(src, &self.layers.last().expect("base layer").px, w, read);
        let (cur, _, m) = self.run_steps((src, spare::add(written, read)), read, steps, scale);
        self.composite(&cur.0, out, m);
        self.give(cur);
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
    /// it isn't transparent, and the matrix still to apply to it (as the GPU's composite does).
    fn run_steps(
        &mut self,
        (mut cur, mut written): spare::Memory,
        mut area: Region,
        steps: &[FilterStep],
        scale: f32,
    ) -> (spare::Memory, Region, Option<[f32; 16]>) {
        let (w, h, l, space) = (self.w, self.h, self.limit, self.space);
        let within = |r: Region| Region {
            x0: r.x0.max(l.x0),
            y0: r.y0.max(l.y0),
            x1: r.x1.min(l.x1),
            y1: r.y1.min(l.y1),
        };
        let mut m: Option<[f32; 16]> = None;
        for step in steps {
            match *step {
                FilterStep::Blur(sigma) => {
                    area = within(area.grown(blur_reach(sigma * scale) as f32, w, h));
                    (cur, written) = self.blurred::<0>((cur, written), sigma * scale, area);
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
                    let blur_area = within(area.grown(reach, w, h));
                    // The shadow's color is the source's alpha times its own unless a matrix before it mixes the
                    // source's color in: then only alpha is blurred, the rest left transparent.
                    source = match m {
                        None => self.blurred::<3>(source, sigma * scale, blur_area),
                        Some(_) => self.blurred::<0>(source, sigma * scale, blur_area),
                    };
                    let shadow = mul_matrix(
                        &shadow_matrix(color),
                        &m.unwrap_or(crate::paint::filter::IDENTITY_MATRIX),
                    );
                    // Moved by whole pixels, as the GPU moves it.
                    let [dx, dy] = offset.map(|v| (v * scale).round());
                    area = within(area.grown(dx.abs().max(dy.abs()) + reach, w, h));
                    let (mut out, rest) = self.new_layer();
                    for y in area.y0..area.y1 {
                        let sy = y as f32 - dy;
                        for x in area.x0..area.x1 {
                            let sx = x as f32 - dx;
                            let mut d = [0.0; 4];
                            if sx >= l.x0 as f32 && sy >= l.y0 as f32 && sx < l.x1 as f32 && sy < l.y1 as f32 {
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

    /// `px` blurred by `sigma` inside the limit, along x then y, reading transparent outside it (as the GPU's two
    /// passes do), in a layer of its own; `px`'s memory is kept for the next. Only `area` is worked out: it holds
    /// every pixel the blur makes that isn't transparent. Only channels from `FIRST` on are blurred; the rest
    /// come out transparent.
    fn blurred<const FIRST: usize>(&mut self, (px, written): spare::Memory, sigma: f32, area: Region) -> spare::Memory {
        let r = blur_reach(sigma) as i32;
        if r == 0 {
            return (px, written);
        }
        let weights: Vec<f32> = (-r..=r).map(|i| blur_weight(i, sigma)).collect();
        let total: f32 = weights.iter().sum();
        let (w, l) = (self.w, self.limit);
        if area.x0 >= area.x1 || area.y0 >= area.y1 {
            return (px, written);
        }
        // Each pass writes every pixel of `area` it reads after, so `across` needn't be cleared first.
        let (mut across, across_written) = self.scratch();
        // Each pixel takes the taps inside the limit, in order; a column's are rows of `across` added a row at
        // a time, which reads it in order. Rows outside `area` are transparent and add nothing, so a column takes
        // only those inside it.
        let taps = |at: usize, lo: usize, hi: usize| {
            let first = (at as i32 - r).max(lo as i32);
            let end = (at as i32 + r + 1).min(hi as i32);
            let k = (first - (at as i32 - r)) as usize;
            (first.max(0) as usize..end.max(first) as usize, k)
        };
        // Rows are blurred apart from one another, on the renderer's threads when there's enough to share: each
        // row's sums are the same however they're split. A small blur (a badge's shadow) stays on this thread, as
        // handing it out costs more than it saves.
        let row = (area.x1 - area.x0) * weights.len();
        let pool = self.jobs.clone().filter(|_| row * (area.y1 - area.y0) >= BLUR_SPLIT);
        let jobs: &dyn crate::jobs::Jobs = match &pool {
            Some(p) => &**p,
            None => &crate::jobs::Serial,
        };
        let least = (BLUR_RUN / row).max(1);
        let mut workers = vec![(); jobs.threads().max(1)];
        let mut rows: Vec<&mut [[f32; 4]]> = across[area.y0 * w..area.y1 * w].chunks_mut(w).collect();
        crate::jobs::split(jobs, &mut rows, &mut workers, least, |_, start, run| {
            for (j, out) in run.iter_mut().enumerate() {
                let y = area.y0 + start + j;
                let row = &px[y * w..(y + 1) * w];
                for x in area.x0..area.x1 {
                    let (from, k) = taps(x, l.x0, l.x1);
                    let mut acc = [0.0f32; 4];
                    for (wt, s) in weights.get(k..).unwrap_or_default().iter().zip(&row[from]) {
                        for c in FIRST..4 {
                            acc[c] += wt * s[c];
                        }
                    }
                    out[x] = acc.map(|v| v / total);
                }
            }
        });
        drop(rows);
        let mut down = px;
        let mut rows: Vec<&mut [[f32; 4]]> = down[area.y0 * w..area.y1 * w].chunks_mut(w).collect();
        crate::jobs::split(jobs, &mut rows, &mut workers, least, |_, start, run| {
            for (j, row) in run.iter_mut().enumerate() {
                let (from, k) = taps(area.y0 + start + j, area.y0, area.y1);
                let out = &mut row[area.x0..area.x1];
                out.fill([0.0; 4]);
                for (wt, sy) in weights.get(k..).unwrap_or_default().iter().zip(from) {
                    let src = &across[sy * w + area.x0..sy * w + area.x1];
                    for (d, s) in out.iter_mut().zip(src) {
                        for c in FIRST..4 {
                            d[c] += wt * s[c];
                        }
                    }
                }
                for d in out {
                    *d = d.map(|v| v / total);
                }
            }
        });
        drop(rows);
        self.give((across, spare::add(across_written, area)));
        (down, spare::add(written, area))
    }
}

/// How many taps' sums a blur's pass takes, at the least, to be shared across threads: a card's shadow (heroes'
/// at 1x, from 11 million) or a page's backdrop, not a small badge's (decoration's, all under 7 million), which
/// waking the threads costs more than it saves.
const BLUR_SPLIT: usize = 1 << 23;

/// About how many taps' sums a thread is given of a shared blur's pass, at the least.
const BLUR_RUN: usize = 1 << 20;

/// `src`'s pixels inside `l` copied into `dst`.
fn copy_region(mut dst: Vec<[f32; 4]>, src: &[[f32; 4]], w: usize, l: Region) -> Vec<[f32; 4]> {
    for y in l.y0..l.y1 {
        dst[y * w + l.x0..y * w + l.x1].copy_from_slice(&src[y * w + l.x0..y * w + l.x1]);
    }
    dst
}
