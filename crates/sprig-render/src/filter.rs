//! `filter` ([`Cmd::PushFilter`]) as passes: what's inside draws into a pass of its own; a blur is two more, along
//! x then y ([`BLUR`]); a drop shadow is a pass that composites the shadow and then what it's under; the result
//! composites into the pass the filter is in, through the clips and fades around it. Color matrices aren't passes:
//! the composite that reads a pass applies the matrix still to come ([`LAYER_MATRIX`]), as linear steps commute.
//! A tritone is a pass that composites what came so far through it ([`LAYER_TRITONE`]).
//! Each pass covers what it draws, and no more than what can still reach the clips the result shows in.
//! `backdrop-filter` ([`Cmd::Backdrop`]) runs the steps over a copy of what its pass's target holds under it.
//! A big blur runs at a fraction of the size ([`shrink_factor`]): shrunk through a tent filter, blurred, grown back.

use super::*;
use sprig_paint::{FilterStep, MAX_BLUR_REACH, blur_reach, mul_matrix, scaled_filter_reach, shadow_matrix};

/// A filter open while building: its steps, how much the transform it opened in scales distances, and the clip
/// it opened in (what its result composites through).
pub(crate) struct FilterOpen {
    pub(crate) steps: Arc<[FilterStep]>,
    pub(crate) scale: f32,
    pub(crate) clip: u32,
    pub(crate) animation: Option<FilterAnimationOpen>,
}

/// What a blur leaves: its pass and the whole page pixels it covers, and for a big blur run shrunk
/// ([`Build::shrunk_blur`]), the factor it grows back by and the shrunk pixels its pass holds.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Blurred {
    pass: usize,
    bounds: [i32; 4],
    shrunk: Option<(i32, [i32; 4])>,
}

impl Blurred {
    /// Pass `pass`, at full size over `bounds`.
    fn whole(pass: usize, bounds: [i32; 4]) -> Blurred {
        Blurred {
            pass,
            bounds,
            shrunk: None,
        }
    }
}

/// Whole page pixels grown by `by` each way.
pub(crate) fn grow(b: [i32; 4], by: i32) -> [i32; 4] {
    [
        b[0].saturating_sub(by),
        b[1].saturating_sub(by),
        b[2].saturating_add(by),
        b[3].saturating_add(by),
    ]
}

/// How much a blur of `sigma` shrinks what it blurs, each way, to run at a fraction of the size (see
/// [`Build::shrunk_blur`]), or `None` to run at full size. The factor for each `sigma` keeps the result within
/// three quarters of a level of 8 bits of the full-size blur on text, hairlines, stripes and noise: what
/// shrinking loses, the blur would have spread out anyway. Never past [`MAX_BLUR_REACH`]'s cap, where the full-size blur leaves out its tails.
pub(crate) fn shrink_factor(sigma: f32) -> Option<i32> {
    if !(4.0..=MAX_BLUR_REACH as f32 / 3.0).contains(&sigma) {
        return None;
    }
    Some(if sigma >= 32.0 {
        8
    } else if sigma >= 14.0 {
        4
    } else {
        2
    })
}

/// The blur that, in pixels shrunk by `f`, makes a blur of `sigma`: the tent shrinking and the bilinear growing
/// each spread as much as a blur of variance `f² / 6 + 1 / 12`, so it's what's left of `sigma²`, scaled.
pub(crate) fn shrunk_sigma(sigma: f32, f: i32) -> f32 {
    let f = f as f32;
    (sigma * sigma / (f * f) - 1.0 / 3.0 - 1.0 / (6.0 * f * f))
        .max(0.0)
        .sqrt()
}

/// The pixels shrunk by `f` that whole page pixels `b` need: those their pixels are between, and one more each way.
pub(crate) fn shrunk(b: [i32; 4], f: i32) -> [i32; 4] {
    [
        b[0].div_euclid(f) - 1,
        b[1].div_euclid(f) - 1,
        -(-b[2]).div_euclid(f) + 1,
        -(-b[3]).div_euclid(f) + 1,
    ]
}

/// The taps a fragment of a [`BLUR`] reads, by its cold record: twice its reach and one, `2f` shrinking by `f`
/// along one axis, and four growing.
pub(crate) fn blur_taps(cold: &Cold) -> u64 {
    let param = gated_blur(cold).unwrap_or(0.0);
    if cold.flags & BLUR_SHRINK != 0 {
        2 * param.max(0.0) as u64
    } else if cold.flags & BLUR_GROW != 0 {
        4
    } else {
        2 * u64::from(blur_reach(param)) + 1
    }
}

/// The param a [`BLUR`] draws with: its own, or for one in an animated blur's chain ([`BLUR_GATED`]) what its
/// sigma makes it, `None` while that sigma's level isn't its chain's (`gated_blur` in paint.wgsl).
pub(crate) fn gated_blur(cold: &Cold) -> Option<f32> {
    if cold.flags & BLUR_GATED == 0 {
        return Some(cold.param);
    }
    let sigma = cold.param;
    let f = (cold.flags >> BLUR_LEVEL_SHIFT & 0xff) as i32;
    let level = shrink_factor(sigma).unwrap_or(1);
    let open = level == f || (level < f && cold.flags & BLUR_FLOOR != 0) || (level > f && cold.flags & BLUR_CEIL != 0);
    if !open {
        None
    } else if f == 1 {
        Some(sigma)
    } else if cold.flags & (BLUR_SHRINK | BLUR_GROW) != 0 {
        Some(f as f32)
    } else {
        Some(shrunk_sigma(sigma, f))
    }
}

/// How far `steps` reach, in whole pixels, their lengths times `scale`: the sum of each one's.
fn steps_reach(steps: &[FilterStep], scale: f32) -> i32 {
    scaled_filter_reach(steps, scale).ceil() as i32
}

pub(crate) fn rect_of(b: [i32; 4]) -> [f32; 4] {
    [b[0] as f32, b[1] as f32, (b[2] - b[0]) as f32, (b[3] - b[1]) as f32]
}

pub(crate) fn empty_px(b: [i32; 4]) -> bool {
    b[2] <= b[0] || b[3] <= b[1]
}

/// A matrix as the cold record a [`LAYER_MATRIX`] composite names: its rows in `radii`, `aux0`, `aux1` and the
/// four words after (f32 bits where they're words).
pub(crate) fn matrix_cold(m: &[f32; 16]) -> Cold {
    Cold {
        radii: [m[0], m[1], m[2], m[3]],
        aux0: [m[4], m[5], m[6], m[7]],
        aux1: [m[8].to_bits(), m[9].to_bits(), m[10].to_bits(), m[11].to_bits()],
        param: m[12],
        stops: m[13].to_bits(),
        tracks: m[14].to_bits(),
        flags: m[15].to_bits(),
    }
}

/// A tritone as the cold record a [`LAYER_TRITONE`] composite names: its dark color and blend in `radii`, its
/// midtone in `aux0` and its bright color in `aux1` (f32 bits).
pub(crate) fn tritone_cold(dark: Color, midtone: Color, bright: Color, blend: f32) -> Cold {
    Cold {
        radii: [dark.r, dark.g, dark.b, blend.clamp(0.0, 1.0)],
        aux0: [midtone.r, midtone.g, midtone.b, 0.0],
        aux1: [bright.r.to_bits(), bright.g.to_bits(), bright.b.to_bits(), 0],
        ..Cold::default()
    }
}

impl Build {
    /// Opens a filter: a pass for what's inside, which is clipped only to as far as the steps reach past the
    /// clips around (they clip the result), and isn't faded by the fades around (they fade the result).
    pub(crate) fn push_filter(&mut self, steps: &Arc<[FilterStep]>) {
        // Its passes are where it is now: a transition can't move what's inside alone.
        self.pin_motions();
        self.bounds_through_transforms();
        let scale = self.xf().scale;
        let reach = scaled_filter_reach(steps, scale);
        let parent = self.passes[self.open.last().expect("the root pass is open").0].bounds;
        let c = intersect(self.clip_bounds(), parent.map(|v| v as f32));
        let e = [c[0] - reach, c[1] - reach, c[2] + reach, c[3] + reach];
        let outer = self.clip;
        self.clips.push(ClipRecord {
            rect: [e[0], e[1], (e[2] - e[0]).max(0.0), (e[3] - e[1]).max(0.0)],
            radii: [0.0; 4],
            bounds: e,
            parent: 0,
            xform: 0,
            alpha: 0,
            flags: 0,
        });
        self.clip = self.clips.len() as u32 - 1;
        let index = self.passes.len();
        let items = self.item_pool.pop().unwrap_or_default();
        self.passes.push(Pass {
            // While building, nested filters may contribute anywhere in the input envelope. Closing
            // this filter tightens the pass to its actual content; the parent only clips the result.
            bounds: [
                e[0].floor() as i32,
                e[1].floor() as i32,
                e[2].ceil() as i32,
                e[3].ceil() as i32,
            ],
            items,
            composited: false,
            target: 0,
            offset: [0; 2],
            late: false,
        });
        self.open.push((index, 1.0, [0.0; 4], self.records.len()));
        self.filters.push(FilterOpen {
            steps: steps.clone(),
            scale,
            clip: outer,
            animation: None,
        });
    }

    /// Closes the innermost filter: runs its steps as passes and composites the result.
    pub(crate) fn pop_filter(&mut self) {
        let Some(f) = self.filters.pop() else { return };
        let (index, _, drawn, _) = self.open.pop().expect("a filter's pass is open");
        self.clip = f.clip;
        if is_empty(drawn) {
            return;
        }
        // Where the result can show.
        let Some(view) = self.clip_pass_bounds() else { return };
        if let Some(animation) = f.animation {
            self.animated_filter_passes(index, drawn, view, f.scale, animation);
            return;
        }
        let content = [
            drawn[0].floor() as i32,
            drawn[1].floor() as i32,
            drawn[2].ceil() as i32,
            drawn[3].ceil() as i32,
        ];
        let b = intersect_px(content, grow(view, steps_reach(&f.steps, f.scale)));
        if empty_px(b) {
            return;
        }
        self.passes[index].bounds = b;
        self.passes[index].composited = true;
        self.layer_texels += texels(b);
        if let Some((cur, m)) = self.run_steps(index, b, &f.steps, f.scale, view) {
            self.layer_composite(cur, rect_of(cur.bounds), m);
        }
    }

    /// Draws what's under it, run through `steps`, over itself in the current clip ([`Cmd::Backdrop`]): what the
    /// current pass's target holds over the clip, as far as the steps reach, is copied into a pass of its own
    /// when it's drawn ([`PassItem::Backdrop`]), the steps run over that as late passes, and the result
    /// composites into the pass. So it's everything drawn under it: the page, canvases, effects, and in the root
    /// pass what was in the target before the page (an engine's frame, or the backdrop it was cleared to).
    pub(crate) fn backdrop(&mut self, steps: &Arc<[FilterStep]>, animation: Option<FilterAnimationOpen>) {
        if self.patch.is_some() {
            return;
        }
        // Its passes are where it is now.
        self.pin_motions();
        self.bounds_through_transforms();
        let Some(view) = self.clip_pass_bounds() else { return };
        let scale = self.xf().scale;
        let (parent, ..) = *self.open.last().expect("the root pass is open");
        let reach = animation
            .as_ref()
            .map_or_else(|| steps_reach(steps, scale), |a| a.reach(scale));
        let b = intersect_px(grow(view, reach), self.passes[parent].bounds);
        if empty_px(b) {
            return;
        }
        let copy = self.passes.len();
        let items = self.item_pool.pop().unwrap_or_default();
        self.passes.push(Pass {
            bounds: b,
            items,
            composited: true,
            target: 0,
            offset: [0; 2],
            late: true,
        });
        let backdrop = self.backdrops.len();
        self.passes[parent].items.push(PassItem::Backdrop(backdrop));
        self.backdrops.push(BackdropPasses { copy, end: copy + 1 });
        if let Some(animation) = animation {
            self.animated_filter_passes(copy, b.map(|v| v as f32), view, scale, animation);
        } else {
            self.layer_texels += texels(b);
            if let Some((cur, m)) = self.run_steps(copy, b, steps, scale, view) {
                self.layer_composite(cur, rect_of(cur.bounds), m);
            }
        }
        let end = self.passes.len();
        for p in &mut self.passes[copy..end] {
            p.late = true;
        }
        self.backdrops[backdrop].end = end;
    }

    /// Runs `steps` (their lengths times `scale`) as passes over pass `src`, whose whole page pixels are
    /// `src_b`, for a result that shows in `view`: the last pass, and the matrix still to apply to it, or `None`
    /// when it's nothing.
    fn run_steps(
        &mut self,
        src: usize,
        src_b: [i32; 4],
        steps: &[FilterStep],
        s: f32,
        view: [i32; 4],
    ) -> Option<(Blurred, Option<[f32; 16]>)> {
        // How far each step and those after it reach.
        let reaches: Vec<i32> = steps
            .iter()
            .map(|step| steps_reach(std::slice::from_ref(step), s))
            .collect();
        let after = |k: usize| reaches[k..].iter().sum::<i32>();
        let mut cur = Blurred::whole(src, src_b);
        let mut m: Option<[f32; 16]> = None;
        for (k, step) in steps.iter().enumerate() {
            match *step {
                FilterStep::Blur(sigma) => {
                    let (pass, b) = self.grown(cur);
                    cur = self.blur(pass, b, sigma * s, grow(view, after(k)), grow(view, after(k + 1)))?;
                }
                FilterStep::Matrix(n) => m = Some(m.map_or(n, |m| mul_matrix(&n, &m))),
                FilterStep::Tritone {
                    dark,
                    midtone,
                    bright,
                    blend,
                } => {
                    // What came so far, through the matrix so far and the tritone, into a pass of its own.
                    let d_b = intersect_px(cur.bounds, grow(view, after(k + 1)));
                    if empty_px(d_b) {
                        return None;
                    }
                    let d = self.open_pass(Some(d_b));
                    self.passes[d].composited = true;
                    self.layer_texels += texels(d_b);
                    let saved = self.clip;
                    self.clip = 0;
                    let tritone = tritone_cold(dark, midtone, bright, blend);
                    self.layer_composite_through(cur, rect_of(cur.bounds), m, Some(tritone));
                    self.clip = saved;
                    self.open.pop();
                    (cur, m) = (Blurred::whole(d, d_b), None);
                }
                FilterStep::Shadow { offset, sigma, color } | FilterStep::ShadowOnly { offset, sigma, color } => {
                    let only = matches!(step, FilterStep::ShadowOnly { .. });
                    let limit = grow(view, after(k));
                    let (pass, cur_b) = self.grown(cur);
                    let blurred = self.blur(pass, cur_b, sigma * s, limit, limit)?;
                    // Moved by whole pixels, so it reads its pass texel for texel (as cpu.rs does).
                    let [dx, dy] = offset.map(|v| (v * s).round());
                    let r = rect_of(blurred.bounds);
                    let shifted = [r[0] + dx, r[1] + dy, r[2], r[3]];
                    let moved = [
                        shifted[0].floor() as i32,
                        shifted[1].floor() as i32,
                        (shifted[0] + shifted[2]).ceil() as i32,
                        (shifted[1] + shifted[3]).ceil() as i32,
                    ];
                    let both = [
                        cur_b[0].min(moved[0]),
                        cur_b[1].min(moved[1]),
                        cur_b[2].max(moved[2]),
                        cur_b[3].max(moved[3]),
                    ];
                    let d_b = intersect_px(both, grow(view, after(k + 1)));
                    if empty_px(d_b) {
                        return None;
                    }
                    let d = self.open_pass(Some(d_b));
                    self.passes[d].composited = true;
                    self.layer_texels += texels(d_b);
                    let saved = self.clip;
                    self.clip = 0;
                    let shadow = mul_matrix(&shadow_matrix(color), &m.unwrap_or(sprig_paint::IDENTITY_MATRIX));
                    self.layer_composite(blurred, shifted, Some(shadow));
                    if !only {
                        self.layer_composite(Blurred::whole(pass, cur_b), rect_of(cur_b), m);
                    }
                    self.clip = saved;
                    self.open.pop();
                    (cur, m) = (Blurred::whole(d, d_b), None);
                }
            }
        }
        Some((cur, m))
    }

    /// Pass `src`, whose whole page pixels are `src_b`, blurred by `sigma`: along x into a pass inside `across`,
    /// then along y into one inside `down`. `None` when that's nothing.
    fn blur(&mut self, src: usize, src_b: [i32; 4], sigma: f32, across: [i32; 4], down: [i32; 4]) -> Option<Blurred> {
        let r = blur_reach(sigma) as i32;
        if r == 0 {
            return Some(Blurred::whole(src, src_b));
        }
        if let Some(f) = shrink_factor(sigma) {
            return self.shrunk_blur(src, src_b, sigma, f, down);
        }
        let a_b = intersect_px([src_b[0] - r, src_b[1], src_b[2] + r, src_b[3]], across);
        if empty_px(a_b) {
            return None;
        }
        let a = self.blur_pass(src, src_b, a_b, sigma, false);
        let d_b = intersect_px([a_b[0], a_b[1] - r, a_b[2], a_b[3] + r], down);
        if empty_px(d_b) {
            return None;
        }
        Some(Blurred::whole(self.blur_pass(a, a_b, d_b, sigma, true), d_b))
    }

    /// [`Build::blur`] run at `1 / f` of the size: pass `src` shrunk by `f` through a tent filter
    /// ([`BLUR_SHRINK`]), along x into a pass whose bounds are shrunk across (pixel `i` covers page pixels `f i` to
    /// `f (i + 1)`), then along y, blurred along x and y there by [`shrunk_sigma`], and left to grow back
    /// bilinearly ([`BLUR_GROW`]) over page pixels inside `down`: by the composite that reads it, or by a pass of
    /// its own ([`Build::grown`]). The blur's spread is what each step adds up to, so it's the one asked for.
    fn shrunk_blur(&mut self, src: usize, src_b: [i32; 4], sigma: f32, f: i32, down: [i32; 4]) -> Option<Blurred> {
        let r = blur_reach(sigma) as i32;
        let out_b = intersect_px([src_b[0] - r, src_b[1] - r, src_b[2] + r, src_b[3] + r], down);
        if empty_px(out_b) {
            return None;
        }
        let low = shrunk_sigma(sigma, f);
        let rl = blur_reach(low) as i32;
        // The shrunk pixels growing back reads: those around each of its pixels.
        let need = shrunk(out_b, f);
        // A shrunk pixel's tent reaches half of `f` past its own pixels each way.
        let s_b = intersect_px(shrunk(src_b, f), grow(need, rl));
        if empty_px(s_b) {
            return None;
        }
        // Shrunk across, the rows shrinking down reads: from half of `f` before its first pixel's to as far after
        // its last's.
        let x_b = [
            s_b[0],
            src_b[1].max(s_b[1] * f - f / 2),
            s_b[2],
            src_b[3].min(s_b[3] * f + f / 2),
        ];
        let x = self.blur_pass_of(src, src_b, x_b, f as f32, BLUR_SHRINK);
        let s = self.blur_pass_of(x, x_b, s_b, f as f32, BLUR_SHRINK | BLUR_DOWN);
        let a_b = intersect_px(
            [s_b[0] - rl, s_b[1], s_b[2] + rl, s_b[3]],
            [need[0], need[1] - rl, need[2], need[3] + rl],
        );
        if empty_px(a_b) {
            return None;
        }
        let a = self.blur_pass(s, s_b, a_b, low, false);
        let d_b = intersect_px([a_b[0], a_b[1] - rl, a_b[2], a_b[3] + rl], need);
        if empty_px(d_b) {
            return None;
        }
        let d = self.blur_pass(a, a_b, d_b, low, true);
        Some(Blurred {
            pass: d,
            bounds: out_b,
            shrunk: Some((f, d_b)),
        })
    }

    /// A blurred pass grown back to full size, when it's still shrunk: in a pass of its own, for what can't read
    /// it shrunk (another blur, or what a shadow is drawn under). The pass and its whole page pixels.
    fn grown(&mut self, b: Blurred) -> (usize, [i32; 4]) {
        match b.shrunk {
            Some((f, low)) => (self.blur_pass_of(b.pass, low, b.bounds, f as f32, BLUR_GROW), b.bounds),
            None => (b.pass, b.bounds),
        }
    }

    /// A pass over `bounds` holding one [`BLUR`] of pass `src` (over `src_b`) along x, or y when `down`.
    pub(crate) fn blur_pass(&mut self, src: usize, src_b: [i32; 4], bounds: [i32; 4], sigma: f32, down: bool) -> usize {
        self.blur_pass_of(src, src_b, bounds, sigma, if down { BLUR_DOWN } else { 0 })
    }

    /// A pass over `bounds` holding one [`BLUR`] of pass `src` (over `src_b`) with `param` and `flags`.
    pub(crate) fn blur_pass_of(
        &mut self,
        src: usize,
        src_b: [i32; 4],
        bounds: [i32; 4],
        param: f32,
        flags: u32,
    ) -> usize {
        let pass = self.open_pass(Some(bounds));
        self.passes[pass].composited = true;
        self.layer_texels += texels(bounds);
        let saved = self.clip;
        self.clip = 0;
        let rect = rect_of(bounds);
        let instance = self.hot.len() as u32;
        self.push(
            Instance {
                kind: BLUR,
                rect,
                aux0: rect_of(src_b),
                param,
                flags,
                ..Instance::default()
            },
            [rect[0], rect[1], rect[0] + rect[2], rect[1] + rect[3]],
        );
        self.composite(PassItem::Layer(src, instance), instance);
        self.clip = saved;
        self.open.pop();
        pass
    }

    /// Composites `b` over page rectangle `rect` (x, y, width, height; `b`'s bounds, or those moved) into the
    /// current pass, through matrix `m` when there's one, in the current clip. One still shrunk grows back as it's
    /// read ([`LAYER_GROW`]).
    fn layer_composite(&mut self, b: Blurred, rect: [f32; 4], m: Option<[f32; 16]>) {
        self.layer_composite_through(b, rect, m, None);
    }

    /// [`Self::layer_composite`], and through `tritone` after the matrix: its cold record follows the matrix's,
    /// or is the one `stops` names when there's no matrix.
    fn layer_composite_through(&mut self, b: Blurred, rect: [f32; 4], m: Option<[f32; 16]>, tritone: Option<Cold>) {
        let at = self.colds.len() as u32;
        let mut flags = 0;
        if let Some(m) = m {
            self.colds.push(matrix_cold(&m));
            flags |= LAYER_MATRIX;
        }
        if let Some(t) = tritone {
            self.colds.push(t);
            flags |= LAYER_TRITONE;
        }
        let stops = if flags == 0 { 0 } else { at };
        let (mut aux0, mut aux1) = ([0.0; 4], [0; 4]);
        if let Some((f, low)) = b.shrunk {
            flags |= LAYER_GROW;
            aux0 = rect_of(low);
            aux1 = [
                f as u32,
                (b.bounds[0] as f32).to_bits(),
                (b.bounds[1] as f32).to_bits(),
                0,
            ];
        }
        let instance = self.hot.len() as u32;
        self.push(
            Instance {
                kind: LAYER,
                rect,
                aux0,
                aux1,
                param: 1.0,
                flags,
                stops,
                ..Instance::default()
            },
            [rect[0], rect[1], rect[0] + rect[2], rect[1] + rect[3]],
        );
        self.composite(PassItem::Layer(b.pass, instance), instance);
    }
}
