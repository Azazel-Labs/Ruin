//! `filter` ([`Cmd::PushFilter`]) as passes: what's inside draws into a pass of its own; a blur is two more, along
//! x then y ([`BLUR`]); a drop shadow is a pass that composites the shadow and then what it's under; the result
//! composites into the pass the filter is in, through the clips and fades around it. Color matrices aren't passes:
//! the composite that reads a pass applies the matrix still to come ([`LAYER_MATRIX`]), as linear steps commute.
//! A tritone is a pass that composites what came so far through it ([`LAYER_TRITONE`]).
//! Each pass covers what it draws, and no more than what can still reach the clips the result shows in.
//! `backdrop-filter` ([`Cmd::Backdrop`]) runs the steps over a copy of what its pass's target holds under it.
//! A big blur runs at a fraction of the size ([`shrink_factor`]): shrunk through a tent filter, blurred, grown back.
//! What a filter leaves is logged ([`FilterLog`]), so a tick that only changes its steps' parameters (a Lottie
//! effect animating) rewrites the records that hold them in place, as a patch, instead of building again.

use super::*;
use crate::paint::{FilterStep, MAX_BLUR_REACH, blur_reach, mul_matrix, scaled_filter_reach, shadow_matrix};

/// A filter open while building: its steps, how much the transform it opened in scales distances, and the clip
/// it opened in (what its result composites through).
pub(crate) struct FilterOpen {
    pub(crate) steps: Arc<[FilterStep]>,
    pub(crate) scale: f32,
    pub(crate) clip: u32,
    pub(crate) animation: Option<FilterAnimationOpen>,
    /// Its `PushFilter`, and how far its passes reach, as a multiple of what its steps reach now (see
    /// [`FILTER_ROOM`]).
    pub(crate) cmd: usize,
    pub(crate) room: f32,
}

/// How much farther than its steps reach a filter that changed before reaches: its passes are sized for blurs
/// this many times as large and [`ROOM_SIGMA`] more, and shadows moved this many times as far and [`ROOM_MOVE`]
/// more, so a blur that grows or a shadow that moves is patched in place, frame after frame, and built again only
/// now and then.
pub(crate) const FILTER_ROOM: f32 = 2.0;
const ROOM_SIGMA: f32 = 2.0;
const ROOM_MOVE: i32 = 4;

/// The sigma (in device pixels) a blur of `sigma` is given room for.
fn roomy_sigma(sigma: f32, room: f32) -> f32 {
    if room > 1.0 { sigma * room + ROOM_SIGMA } else { sigma }
}

/// How much farther, each way, a shadow moved by `offset` (in device pixels) is given room to move.
fn roomy_move(offset: [f32; 2], room: f32) -> i32 {
    if room > 1.0 {
        (offset[0].abs().max(offset[1].abs()) * (room - 1.0)).ceil() as i32 + ROOM_MOVE
    } else {
        0
    }
}

/// How far `steps` reach, in whole pixels, their lengths times `scale`, with room (see [`FILTER_ROOM`]).
fn roomy_reach(steps: &[FilterStep], scale: f32, room: f32) -> i32 {
    if room <= 1.0 {
        return steps_reach(steps, scale);
    }
    steps
        .iter()
        .map(|step| match *step {
            FilterStep::Blur(sigma) => blur_reach(roomy_sigma(sigma * scale, room)) as i32,
            FilterStep::Matrix(_) | FilterStep::Tritone { .. } => 0,
            FilterStep::Shadow { offset, sigma, .. } | FilterStep::ShadowOnly { offset, sigma, .. } => {
                let offset = offset.map(|v| v * scale);
                offset[0].abs().max(offset[1].abs()).ceil() as i32
                    + roomy_move(offset, room)
                    + blur_reach(roomy_sigma(sigma * scale, room)) as i32
            }
        })
        .sum()
}

/// What a filter built into passes left ([`Build::pop_filter`]): the steps it was built with, how far its passes
/// reach, and the records that hold its steps' parameters, for [`FilterLog::rewrite`].
pub(crate) struct FilterLog {
    /// Its `PushFilter`.
    pub(crate) cmd: usize,
    steps: Arc<[FilterStep]>,
    scale: f32,
    slots: Vec<FilterSlot>,
    /// The first step whose matrix the next composite applies (those before went into passes).
    matrix_from: usize,
    /// Whether every record it made is in `slots`: one left out (culled) can't be rewritten.
    whole: bool,
}

/// A record of a filter's that holds parameters of its steps.
enum FilterSlot {
    /// A composite's cold records, from `cold`: the matrix of the steps `from..to` (when there's one, or a shadow),
    /// times step `shadow`'s shadow color; then step `tritone`'s tritone.
    Composite {
        cold: u32,
        from: usize,
        to: usize,
        shadow: Option<usize>,
        tritone: Option<usize>,
    },
    /// The instances of step `step`'s blur whose param is its sigma (or, shrunk by `shrink`, what that makes it):
    /// none when it reached nothing. Its passes are sized for a sigma of `room` (the step's times the scale), so it
    /// can take one up to that, at the same level of shrinking.
    Blur {
        step: usize,
        instances: Option<[u32; 2]>,
        shrink: Option<i32>,
        room: f32,
    },
    /// Step `step`'s shadow's composite, over `base` moved by its offset: as much of that as is inside `limit`
    /// (what can still show) must stay inside `room`, its pass.
    Moved {
        step: usize,
        instance: u32,
        base: [f32; 4],
        limit: [i32; 4],
        room: [i32; 4],
    },
}

/// The matrix of the steps' color matrices, in order, as [`Build::run_steps`] makes it.
fn matrix_of(steps: &[FilterStep]) -> Option<[f32; 16]> {
    let mut m: Option<[f32; 16]> = None;
    for step in steps {
        if let FilterStep::Matrix(n) = step {
            m = Some(m.map_or(*n, |m| mul_matrix(n, &m)));
        }
    }
    m
}

/// A blur step's sigma, or a shadow step's.
fn sigma_of(step: &FilterStep) -> f32 {
    match *step {
        FilterStep::Blur(sigma) | FilterStep::Shadow { sigma, .. } | FilterStep::ShadowOnly { sigma, .. } => sigma,
        _ => 0.0,
    }
}

impl FilterLog {
    fn new(cmd: usize, steps: &Arc<[FilterStep]>, scale: f32) -> FilterLog {
        FilterLog {
            cmd,
            steps: steps.clone(),
            scale,
            slots: Vec::new(),
            matrix_from: 0,
            whole: true,
        }
    }

    /// Rewrites its records for `steps` in place, when they differ from the steps it was built with only in
    /// parameters its passes have room for: the same kinds of step in the same order, each blur's sigma at most the
    /// one its passes are sized for and at the same level of shrinking, each shadow moved inside its pass. Written
    /// records are added to `colds_written` and `writes`. Returns false, writing nothing, when they don't fit, so
    /// the filter is built again; true when it's drawn as a frame built with `steps` would draw it.
    pub(crate) fn rewrite(
        &mut self,
        steps: &Arc<[FilterStep]>,
        hot: &mut [Hot],
        colds: &mut [Cold],
        colds_written: &mut Vec<Range<u32>>,
        writes: &mut Vec<Range<u32>>,
    ) -> bool {
        if Arc::ptr_eq(steps, &self.steps) || **steps == *self.steps {
            self.steps = steps.clone();
            return true;
        }
        let same_kinds = steps.len() == self.steps.len()
            && steps
                .iter()
                .zip(self.steps.iter())
                .all(|(a, b)| std::mem::discriminant(a) == std::mem::discriminant(b));
        if !self.whole || !same_kinds {
            return false;
        }
        let s = self.scale;
        let shifted = |base: [f32; 4], step: &FilterStep| {
            let (FilterStep::Shadow { offset, .. } | FilterStep::ShadowOnly { offset, .. }) = *step else {
                return base;
            };
            let [dx, dy] = offset.map(|v| (v * s).round());
            [base[0] + dx, base[1] + dy, base[2], base[3]]
        };
        let fits = self.slots.iter().all(|slot| match *slot {
            FilterSlot::Blur {
                step,
                instances,
                shrink,
                room,
            } => {
                let sigma = sigma_of(&steps[step]) * s;
                let reaches = blur_reach(sigma) > 0;
                sigma <= room && reaches == instances.is_some() && (!reaches || shrink_factor(sigma) == shrink)
            }
            FilterSlot::Moved {
                step,
                base,
                limit,
                room,
                ..
            } => {
                let r = shifted(base, &steps[step]);
                let px = [
                    r[0].floor() as i32,
                    r[1].floor() as i32,
                    (r[0] + r[2]).ceil() as i32,
                    (r[1] + r[3]).ceil() as i32,
                ];
                let px = intersect_px(px, limit);
                empty_px(px) || (px[0] >= room[0] && px[1] >= room[1] && px[2] <= room[2] && px[3] <= room[3])
            }
            FilterSlot::Composite { .. } => true,
        });
        if !fits {
            return false;
        }
        let write_cold = |colds: &mut [Cold], written: &mut Vec<Range<u32>>, at: u32, cold: Cold| {
            if bytemuck::bytes_of(&colds[at as usize]) != bytemuck::bytes_of(&cold) {
                colds[at as usize] = cold;
                written.push(at..at + 1);
            }
        };
        for slot in &self.slots {
            match *slot {
                FilterSlot::Composite {
                    cold,
                    from,
                    to,
                    shadow,
                    tritone,
                } => {
                    let m = matrix_of(&steps[from..to]);
                    let m = match shadow.map(|k| &steps[k]) {
                        Some(FilterStep::Shadow { color, .. } | FilterStep::ShadowOnly { color, .. }) => Some(
                            mul_matrix(&shadow_matrix(*color), &m.unwrap_or(crate::paint::IDENTITY_MATRIX)),
                        ),
                        _ => m,
                    };
                    let mut at = cold;
                    if let Some(m) = m {
                        write_cold(colds, colds_written, at, matrix_cold(&m));
                        at += 1;
                    }
                    if let Some(FilterStep::Tritone {
                        dark,
                        midtone,
                        bright,
                        blend,
                    }) = tritone.map(|k| steps[k])
                    {
                        write_cold(colds, colds_written, at, tritone_cold(dark, midtone, bright, blend));
                    }
                }
                FilterSlot::Blur {
                    step,
                    instances: Some(instances),
                    shrink,
                    ..
                } => {
                    let sigma = sigma_of(&steps[step]) * s;
                    let param = shrink.map_or(sigma, |f| shrunk_sigma(sigma, f));
                    for k in instances {
                        let more = hot[k as usize].more;
                        if colds[more as usize].param != param {
                            colds[more as usize].param = param;
                            colds_written.push(more..more + 1);
                        }
                    }
                }
                FilterSlot::Blur { instances: None, .. } => {}
                FilterSlot::Moved {
                    step, instance, base, ..
                } => {
                    let rect = shifted(base, &steps[step]);
                    if hot[instance as usize].rect != rect {
                        hot[instance as usize].rect = rect;
                        writes.push(instance..instance + 1);
                    }
                }
            }
        }
        self.steps = steps.clone();
        true
    }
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

/// The most a backdrop's blurs of `steps`, their lengths times `scale`, shrink what they blur ([`shrink_factor`]), or
/// 1: a patch moves its passes by as many page pixels ([`backdrop_view`]), so its shrunk ones move by whole pixels.
/// (The factors are powers of two: each divides the most.)
pub(crate) fn backdrop_unit(steps: &[FilterStep], scale: f32) -> i32 {
    steps
        .iter()
        .filter_map(|step| shrink_factor(sigma_of(step) * scale))
        .max()
        .unwrap_or(1)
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

/// The factor a [`BLUR`] that shrinks ([`BLUR_SHRINK`]) does it by: its param, or its chain's in an animated blur's
/// ([`BLUR_GATED`]), drawn now or not.
pub(crate) fn shrinks_by(cold: &Cold) -> i32 {
    match cold.flags & BLUR_GATED {
        0 => cold.param as i32,
        _ => (cold.flags >> BLUR_LEVEL_SHIFT & 0xff) as i32,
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
        let room = if self.roomy { FILTER_ROOM } else { 1.0 };
        let reach = roomy_reach(steps, scale, room) as f32;
        let parent = self.pass_bounds();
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
            kind: PassKind::Filter,
        });
        self.open.push((index, 1.0, [0.0; 4], self.records.len()));
        self.filters.push(FilterOpen {
            steps: steps.clone(),
            scale,
            clip: outer,
            animation: None,
            cmd: self.index,
            room,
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
        let b = intersect_px(content, grow(view, roomy_reach(&f.steps, f.scale, f.room)));
        if empty_px(b) {
            return;
        }
        self.passes[index].bounds = b;
        self.passes[index].composited = true;
        self.layer_texels += texels(b);
        let mut log = FilterLog::new(f.cmd, &f.steps, f.scale);
        if let Some((cur, m)) = self.run_steps(index, b, &f.steps, f.scale, f.room, view, &mut log) {
            let cold = self.layer_composite(cur, rect_of(cur.bounds), m);
            log.slots.push(FilterSlot::Composite {
                cold,
                from: log.matrix_from,
                to: f.steps.len(),
                shadow: None,
                tritone: None,
            });
            if log.whole && self.patch.is_none() {
                self.filter_logs.push(log);
            }
        }
    }

    /// Draws what's under it, run through `steps`, over itself in the current clip ([`Cmd::Backdrop`]): what the
    /// current pass's target holds over the clip, as far as the steps reach, is copied into a pass of its own
    /// when it's drawn ([`PassItem::Backdrop`]), the steps run over that as late passes, and the result
    /// composites into the pass. So it's everything drawn under it: the page, canvases, effects, and in the root
    /// pass what was in the target before the page (an engine's frame, or the backdrop it was cleared to).
    /// The element's `own` layers around it are drawn with it as they close ([`Build::own_glass`]).
    pub(crate) fn backdrop(&mut self, steps: &Arc<[FilterStep]>, own: u8, animation: Option<FilterAnimationOpen>) {
        if self.patch.is_some() {
            return;
        }
        // Its passes are where it is now. Inside a loose transform, its clips are bounded by those around it, and so
        // are its passes, which hold wherever a patch moves it; its blur is as wide on the screen as when it was
        // built. Inside another that's flat, its passes cover its clip on the page ([`backdrop_view`]), keeping
        // their size wherever a patch moves it ([`BackdropPlace`]): a card that follows the pointer. One that changed
        // size before has room to grow ([`backdrop_room`]) where that stays inside its pass.
        self.pin_motions();
        let scale = self.xf().scale;
        let (parent, ..) = *self.open.last().expect("the root pass is open");
        let reach = animation
            .as_ref()
            .map_or_else(|| steps_reach(steps, scale), |a| a.reach(scale));
        if own > 0 && self.open.len() > usize::from(own) {
            self.own_glass(own.into(), steps, animation, reach);
            return;
        }
        let unit = backdrop_unit(steps, scale);
        let within = self.pass_bounds();
        let placed =
            (self.xform != 0 && !self.loose() && self.flat() && animation.is_none() && self.sheet_here().is_none())
                .then(|| {
                    let (c, shown) = mask_clip_box(&self.clips, &self.xf_info, self.clip);
                    let inside = |v: &[i32; 4]| inside_px(grow(*v, reach), within);
                    let tight = backdrop_view(c, shown, unit)?;
                    let roomy = self.roomy.then(|| backdrop_room(tight, unit)).filter(inside);
                    roomy.or_else(|| Some(tight).filter(inside))
                })
                .flatten();
        if self.loose() || placed.is_some() {
            self.keep_same_scale();
        } else {
            self.bounds_through_transforms();
        }
        let Some(view) = placed.or_else(|| self.clip_pass_bounds()) else {
            return;
        };
        let b = intersect_px(grow(view, reach), within);
        if empty_px(b) {
            return;
        }
        let first = self.hot.len() as u32;
        let copy = self.passes.len();
        let items = self.item_pool.pop().unwrap_or_default();
        self.passes.push(Pass {
            bounds: b,
            items,
            composited: true,
            target: 0,
            offset: [0; 2],
            late: true,
            kind: PassKind::BackdropCopy,
        });
        let backdrop = self.backdrops.len();
        self.passes[parent].items.push(PassItem::Backdrop(backdrop));
        let through = self.sheet_here().map_or(0, |s| s.composite);
        self.backdrops.push(BackdropPasses {
            copy,
            end: copy + 1,
            through,
        });
        self.backdrop_passes(copy, steps, animation, (b, view, scale));
        let end = self.passes.len();
        for p in &mut self.passes[copy..end] {
            p.late = true;
        }
        self.backdrops[backdrop].end = end;
        if let Some(view) = placed {
            self.place_backdrop(BackdropPlace {
                cmd: self.index,
                clip: self.clip,
                parent: parent as u32,
                backdrop: backdrop as u32,
                unit,
                reach,
                view,
                instances: first..self.hot.len() as u32,
                steps: steps.clone(),
                reshaped: false,
            });
        }
    }

    /// Runs `steps` over pass `copy`, what's under a backdrop in pixels `b`, for a result that shows in `view`, and
    /// composites it into the current pass. Their lengths are `scale` times theirs.
    pub(crate) fn backdrop_passes(
        &mut self,
        copy: usize,
        steps: &Arc<[FilterStep]>,
        animation: Option<FilterAnimationOpen>,
        (b, view, scale): ([i32; 4], [i32; 4], f32),
    ) {
        if let Some(animation) = animation {
            self.animated_filter_passes(copy, b.map(|v| v as f32), view, scale, animation);
            return;
        }
        self.layer_texels += texels(b);
        // A backdrop isn't patched: its log is left.
        let mut log = FilterLog::new(self.index, steps, scale);
        if let Some((cur, m)) = self.run_steps(copy, b, steps, scale, 1.0, view, &mut log) {
            self.layer_composite(cur, rect_of(cur.bounds), m);
        }
    }

    /// Keeps `place` for a patch to move ([`RenderCore::move_backdrops`]) when each of its passes after the copy
    /// draws, the result composites into its pass, and every instance they drew is composited where a move can
    /// find it; or else bounds the backdrop through the transforms around it, as one not placed is.
    fn place_backdrop(&mut self, place: BackdropPlace) {
        let BackdropPasses { copy, end, .. } = self.backdrops[place.backdrop as usize];
        let ours = |items: &[PassItem]| {
            items
                .iter()
                .filter(|item| matches!(item, PassItem::Layer(_, i) if place.instances.contains(i)))
                .count()
        };
        let drawn: Vec<usize> = (copy + 1..end).map(|p| ours(&self.passes[p].items)).collect();
        let composited = ours(&self.passes[place.parent as usize].items);
        let found = drawn.iter().sum::<usize>() + composited;
        if drawn.iter().all(|&n| n > 0) && composited > 0 && found == place.instances.len() {
            self.backdrops_through.push(place);
        } else {
            self.bounds_through_transforms();
        }
    }

    /// Runs `steps` (their lengths times `scale`) as passes over pass `src`, whose whole page pixels are
    /// `src_b`, for a result that shows in `view`: the last pass, and the matrix still to apply to it, or `None`
    /// when it's nothing. The passes have `room` (see [`FILTER_ROOM`]); what holds
    /// the steps' parameters goes in `log`.
    #[allow(clippy::too_many_arguments)]
    fn run_steps(
        &mut self,
        src: usize,
        src_b: [i32; 4],
        steps: &[FilterStep],
        s: f32,
        room: f32,
        view: [i32; 4],
        log: &mut FilterLog,
    ) -> Option<(Blurred, Option<[f32; 16]>)> {
        // How far each step and those after it reach.
        let reaches: Vec<i32> = steps
            .iter()
            .map(|step| roomy_reach(std::slice::from_ref(step), s, room))
            .collect();
        let after = |k: usize| reaches[k..].iter().sum::<i32>();
        let mut cur = Blurred::whole(src, src_b);
        let mut m: Option<[f32; 16]> = None;
        for (k, step) in steps.iter().enumerate() {
            match *step {
                FilterStep::Blur(sigma) => {
                    let (pass, b) = self.grown(cur);
                    let (across, down) = (grow(view, after(k)), grow(view, after(k + 1)));
                    cur = self.blur(
                        pass,
                        b,
                        [sigma * s, roomy_sigma(sigma * s, room)],
                        across,
                        down,
                        (log, k),
                    )?;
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
                    let d = self.open_pass(Some(d_b), PassKind::FilterStep);
                    self.passes[d].composited = true;
                    self.layer_texels += texels(d_b);
                    let saved = self.clip;
                    self.clip = 0;
                    let tritone = tritone_cold(dark, midtone, bright, blend);
                    let cold = self.layer_composite_through(cur, rect_of(cur.bounds), m, Some(tritone));
                    log.slots.push(FilterSlot::Composite {
                        cold,
                        from: log.matrix_from,
                        to: k,
                        shadow: None,
                        tritone: Some(k),
                    });
                    log.matrix_from = k + 1;
                    self.clip = saved;
                    self.open.pop();
                    (cur, m) = (Blurred::whole(d, d_b), None);
                }
                FilterStep::Shadow { offset, sigma, color } | FilterStep::ShadowOnly { offset, sigma, color } => {
                    let only = matches!(step, FilterStep::ShadowOnly { .. });
                    let limit = grow(view, after(k));
                    let (pass, cur_b) = self.grown(cur);
                    let blurred = self.blur(
                        pass,
                        cur_b,
                        [sigma * s, roomy_sigma(sigma * s, room)],
                        limit,
                        limit,
                        (log, k),
                    )?;
                    // Moved by whole pixels, so it reads its pass texel for texel (as cpu.rs does).
                    let [dx, dy] = offset.map(|v| (v * s).round());
                    let r = rect_of(blurred.bounds);
                    let shifted = [r[0] + dx, r[1] + dy, r[2], r[3]];
                    // With room, farther each way.
                    let more = roomy_move(offset.map(|v| v * s), room);
                    let moved = grow(
                        [
                            shifted[0].floor() as i32,
                            shifted[1].floor() as i32,
                            (shifted[0] + shifted[2]).ceil() as i32,
                            (shifted[1] + shifted[3]).ceil() as i32,
                        ],
                        more,
                    );
                    let both = [
                        cur_b[0].min(moved[0]),
                        cur_b[1].min(moved[1]),
                        cur_b[2].max(moved[2]),
                        cur_b[3].max(moved[3]),
                    ];
                    let shows = grow(view, after(k + 1));
                    let d_b = intersect_px(both, shows);
                    if empty_px(d_b) {
                        return None;
                    }
                    let d = self.open_pass(Some(d_b), PassKind::FilterStep);
                    self.passes[d].composited = true;
                    self.layer_texels += texels(d_b);
                    let saved = self.clip;
                    self.clip = 0;
                    let shadow = mul_matrix(&shadow_matrix(color), &m.unwrap_or(crate::paint::IDENTITY_MATRIX));
                    let instance = self.hot.len() as u32;
                    let cold = self.layer_composite(blurred, shifted, Some(shadow));
                    log.whole &= self.hot.len() as u32 > instance;
                    log.slots.push(FilterSlot::Composite {
                        cold,
                        from: log.matrix_from,
                        to: k,
                        shadow: Some(k),
                        tritone: None,
                    });
                    log.slots.push(FilterSlot::Moved {
                        step: k,
                        instance,
                        base: r,
                        limit: shows,
                        room: d_b,
                    });
                    if !only {
                        let cold = self.layer_composite(Blurred::whole(pass, cur_b), rect_of(cur_b), m);
                        log.slots.push(FilterSlot::Composite {
                            cold,
                            from: log.matrix_from,
                            to: k,
                            shadow: None,
                            tritone: None,
                        });
                    }
                    log.matrix_from = k + 1;
                    self.clip = saved;
                    self.open.pop();
                    (cur, m) = (Blurred::whole(d, d_b), None);
                }
            }
        }
        Some((cur, m))
    }

    /// Pass `src`, whose whole page pixels are `src_b`, blurred by `sigma`: along x into a pass inside `across`,
    /// then along y into one inside `down`, passes sized for a blur of `room` (`sigma` or more). `None` when that's
    /// nothing. The instances that take the sigma go in the log, as step `k`'s.
    fn blur(
        &mut self,
        src: usize,
        src_b: [i32; 4],
        [sigma, room]: [f32; 2],
        across: [i32; 4],
        down: [i32; 4],
        (log, k): (&mut FilterLog, usize),
    ) -> Option<Blurred> {
        let shrink = shrink_factor(sigma);
        let slot = |log: &mut FilterLog, instances: Option<[u32; 2]>, placed: bool| {
            log.whole &= placed;
            log.slots.push(FilterSlot::Blur {
                step: k,
                instances,
                shrink,
                room,
            });
        };
        let r = blur_reach(room) as i32;
        if blur_reach(sigma) == 0 {
            slot(log, None, true);
            return Some(Blurred::whole(src, src_b));
        }
        if let Some(f) = shrink {
            let (blurred, instances) = self.shrunk_blur(src, src_b, [sigma, room], f, down)?;
            slot(log, instances, instances.is_some());
            return Some(blurred);
        }
        let a_b = intersect_px([src_b[0] - r, src_b[1], src_b[2] + r, src_b[3]], across);
        if empty_px(a_b) {
            return None;
        }
        let first = self.hot.len() as u32;
        let a = self.blur_pass(src, src_b, a_b, sigma, false);
        let d_b = intersect_px([a_b[0], a_b[1] - r, a_b[2], a_b[3] + r], down);
        if empty_px(d_b) {
            return None;
        }
        let second = self.hot.len() as u32;
        let d = self.blur_pass(a, a_b, d_b, sigma, true);
        let placed = second == first + 1 && self.hot.len() as u32 == second + 1;
        slot(log, placed.then_some([first, second]), placed);
        Some(Blurred::whole(d, d_b))
    }

    /// [`Build::blur`] run at `1 / f` of the size: pass `src` shrunk by `f` through a tent filter
    /// ([`BLUR_SHRINK`]), along x into a pass whose bounds are shrunk across (pixel `i` covers page pixels `f i` to
    /// `f (i + 1)`), then along y, blurred along x and y there by [`shrunk_sigma`], and left to grow back
    /// bilinearly ([`BLUR_GROW`]) over page pixels inside `down`: by the composite that reads it, or by a pass of
    /// its own ([`Build::grown`]). The blur's spread is what each step adds up to, so it's the one asked for.
    /// Its passes are sized for a blur of `room`; returns too the two instances that take the sigma, when both
    /// were placed.
    #[allow(clippy::type_complexity)]
    fn shrunk_blur(
        &mut self,
        src: usize,
        src_b: [i32; 4],
        [sigma, room]: [f32; 2],
        f: i32,
        down: [i32; 4],
    ) -> Option<(Blurred, Option<[u32; 2]>)> {
        let r = blur_reach(room) as i32;
        let out_b = intersect_px([src_b[0] - r, src_b[1] - r, src_b[2] + r, src_b[3] + r], down);
        if empty_px(out_b) {
            return None;
        }
        let low = shrunk_sigma(sigma, f);
        let rl = blur_reach(shrunk_sigma(room, f)) as i32;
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
        let first = self.hot.len() as u32;
        let a = self.blur_pass(s, s_b, a_b, low, false);
        let d_b = intersect_px([a_b[0], a_b[1] - rl, a_b[2], a_b[3] + rl], need);
        if empty_px(d_b) {
            return None;
        }
        let second = self.hot.len() as u32;
        let d = self.blur_pass(a, a_b, d_b, low, true);
        let placed = second == first + 1 && self.hot.len() as u32 == second + 1;
        let blurred = Blurred {
            pass: d,
            bounds: out_b,
            shrunk: Some((f, d_b)),
        };
        Some((blurred, placed.then_some([first, second])))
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
        let pass = self.open_pass(Some(bounds), PassKind::Blur);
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
    /// Returns where its cold records start, as [`Self::layer_composite_through`] does.
    fn layer_composite(&mut self, b: Blurred, rect: [f32; 4], m: Option<[f32; 16]>) -> u32 {
        self.layer_composite_through(b, rect, m, None)
    }

    /// [`Self::layer_composite`], and through `tritone` after the matrix: its cold record follows the matrix's,
    /// or is the one `stops` names when there's no matrix. Returns where those cold records start.
    fn layer_composite_through(
        &mut self,
        b: Blurred,
        rect: [f32; 4],
        m: Option<[f32; 16]>,
        tritone: Option<Cold>,
    ) -> u32 {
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
        at
    }
}
