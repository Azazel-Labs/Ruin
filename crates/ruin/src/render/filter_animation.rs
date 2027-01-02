//! Retained filter passes: textures cover the animation's envelope; clock ticks rewrite parameters only.

use super::*;
use crate::paint::{
    FilterPart, FilterSegment, FilterShadow, FilterStep, IDENTITY_MATRIX, MAX_BLUR_REACH, blur_reach, filter_envelope,
    filter_geometry_track, filter_segments, mul_matrix, shadow_matrix,
};
use crate::style::transition::filter::{FilterValue, sample};

pub(crate) struct FilterAnimationOpen {
    track: usize,
    envelope: Vec<FilterSegment>,
    /// Parallel to `envelope`: the least sigma each segment's blur and its shadow's blur take.
    floor: Vec<[f32; 2]>,
    values: Vec<FilterValue>,
    sampled: Vec<FilterSegment>,
}

pub(crate) struct AnimatedFilter {
    track: usize,
    scale: f32,
    bindings: Vec<SegmentBinding>,
    values: Vec<FilterValue>,
    sampled: Vec<FilterSegment>,
    cpu: bool,
}

struct SegmentBinding {
    /// The blur's instances, and its shadow's: each set to the sigma now (see [`Build::retained_blur`]).
    blur: Vec<u32>,
    shadow_blur: Vec<u32>,
    matrix: u32,
    shadow: Option<(u32, u32, [f32; 4])>,
    gpu: [bool; 2],
}

pub(crate) fn filter_of(list: &DisplayList, cmd: usize) -> Option<usize> {
    if !matches!(list.cmds.get(cmd), Some(Cmd::PushFilter(_) | Cmd::Backdrop { .. })) {
        return None;
    }
    let at = list.animated.binary_search_by_key(&(cmd as u32), |a| a.0).ok()?;
    let track = list.animated[at].1 as usize;
    matches!(list.tracks[track].to, AnimatedValue::Filters(_)).then_some(track)
}

fn empty_shadow() -> FilterShadow {
    FilterShadow {
        only: false,
        offset: [0.0; 2],
        sigma: 0.0,
        color: Color::TRANSPARENT,
    }
}

/// The least sigma each of `len` segments' blur and its shadow's blur take over `track`'s values: 0 where a
/// value has no such segment, and for all of them when an easing overshoots (it may undershoot the least).
fn filter_floor(track: &Track, len: usize) -> Vec<[f32; 2]> {
    let mut floor = vec![[f32::INFINITY; 2]; len];
    let overshoots = std::iter::once(&track.easing)
        .chain(track.animation.iter().flat_map(|a| a.stops.iter().map(|s| &s.easing)))
        .any(|e| e.bounds() != [0.0, 1.0]);
    let mut scratch = Vec::new();
    let values = std::iter::once((&track.from, 1.0))
        .chain(std::iter::once((&track.to, 1.0)))
        .chain(
            track
                .animation
                .iter()
                .flat_map(|a| a.stops.iter().map(|s| (&s.value, track.scale))),
        );
    for (value, scale) in values {
        let AnimatedValue::Filters(values) = value else {
            continue;
        };
        filter_segments(values.iter().map(|v| v.scaled(scale)), &mut scratch);
        for (k, f) in floor.iter_mut().enumerate() {
            let s = scratch.get(k);
            f[0] = f[0].min(s.map_or(0.0, |s| s.sigma));
            f[1] = f[1].min(s.and_then(|s| s.shadow).map_or(0.0, |s| s.sigma));
        }
    }
    for f in &mut floor {
        for v in f.iter_mut() {
            if overshoots || !v.is_finite() {
                *v = 0.0;
            }
        }
    }
    floor
}

impl Build {
    pub(crate) fn push_animated_filter(&mut self, track: usize, value: &Track, time: f64) {
        let open = FilterAnimationOpen::new(track, value, time);
        let mut steps = Vec::new();
        for s in &open.envelope {
            steps.push(FilterStep::Blur(s.sigma));
            if let Some(s) = s.shadow {
                steps.push(FilterStep::Shadow {
                    offset: s.offset,
                    sigma: s.sigma,
                    color: s.color,
                });
            }
        }
        self.push_filter(&steps.into());
        self.filters.last_mut().expect("filter just opened").animation = Some(open);
    }
}

impl FilterAnimationOpen {
    pub(crate) fn new(track: usize, value: &Track, time: f64) -> Self {
        let envelope = filter_envelope(value);
        let mut values = Vec::new();
        let longest = std::iter::once(&value.from)
            .chain(std::iter::once(&value.to))
            .chain(value.animation.iter().flat_map(|a| a.stops.iter().map(|s| &s.value)))
            .filter_map(|v| match v {
                AnimatedValue::Filters(v) => Some(v.len()),
                _ => None,
            })
            .max()
            .unwrap_or(0);
        values.reserve(longest);
        sample(value, time, &mut values);
        let mut sampled = Vec::with_capacity(envelope.len());
        filter_segments(values.iter().copied(), &mut sampled);
        let floor = filter_floor(value, envelope.len());
        Self {
            track,
            envelope,
            floor,
            values,
            sampled,
        }
    }

    pub(crate) fn reach(&self, scale: f32) -> i32 {
        self.envelope
            .iter()
            .map(|s| {
                blur_reach(s.sigma * scale) as i32
                    + s.shadow.map_or(0, |s| {
                        blur_reach(s.sigma * scale) as i32 + (s.offset[0].max(s.offset[1]) * scale).ceil() as i32
                    })
            })
            .sum()
    }
}

impl Build {
    pub(crate) fn animated_filter_passes(
        &mut self,
        content: usize,
        drawn: Bounds,
        view: [i32; 4],
        scale: f32,
        open: FilterAnimationOpen,
    ) {
        let reach = open.reach(scale);
        let limit = grow(view, reach);
        let bounds = self.fit(intersect_px(
            [
                drawn[0].floor() as i32,
                drawn[1].floor() as i32,
                drawn[2].ceil() as i32,
                drawn[3].ceil() as i32,
            ],
            limit,
        ));
        if empty_px(bounds) {
            return;
        }
        self.passes[content].bounds = bounds;
        self.passes[content].composited = true;
        self.layer_texels += texels(bounds);
        let (mut current, mut bounds) = (content, bounds);
        let mut bindings = Vec::with_capacity(open.envelope.len());
        for (i, max) in open.envelope.iter().enumerate() {
            let now = open.sampled.get(i).copied().unwrap_or_default();
            let [least, least_shadow] = open.floor.get(i).copied().unwrap_or_default();
            let (next, next_bounds, blur) = self.retained_blur(
                current,
                bounds,
                [least, max.sigma].map(|v| v * scale),
                now.sigma * scale,
                limit,
            );
            (current, bounds) = (next, next_bounds);
            if let Some(max_shadow) = max.shadow {
                let s = now.shadow.unwrap_or_else(empty_shadow);
                let (shadow_pass, shadow_bounds, shadow_blur) = self.retained_blur(
                    current,
                    bounds,
                    [least_shadow, max_shadow.sigma].map(|v| v * scale),
                    s.sigma * scale,
                    limit,
                );
                let extent = (max_shadow.offset[0].max(max_shadow.offset[1]) * scale).ceil() as i32;
                let expanded = grow(shadow_bounds, extent);
                let both = [
                    bounds[0].min(expanded[0]),
                    bounds[1].min(expanded[1]),
                    bounds[2].max(expanded[2]),
                    bounds[3].max(expanded[3]),
                ];
                let output_bounds = self.fit(intersect_px(both, limit));
                let output = self.open_pass(Some(output_bounds), PassKind::FilterStep);
                self.passes[output].composited = true;
                self.layer_texels += texels(output_bounds);
                let saved = self.clip;
                self.clip = 0;
                let base = rect_of(shadow_bounds);
                let mut shifted = base;
                for j in 0..2 {
                    shifted[j] += (s.offset[j] * scale).round();
                }
                let shadow_m = mul_matrix(&shadow_matrix(s.color), &now.matrix);
                let (shadow_hot, shadow_cold) = self.retained_composite(shadow_pass, shifted, output_bounds, &shadow_m);
                let matrix = if max_shadow.only {
                    0
                } else {
                    self.retained_composite(current, rect_of(bounds), bounds, &now.matrix).1
                };
                self.clip = saved;
                self.open.pop();
                bindings.push(SegmentBinding {
                    blur,
                    shadow_blur,
                    matrix,
                    shadow: Some((shadow_hot, shadow_cold, base)),
                    gpu: [false; 2],
                });
                (current, bounds) = (output, output_bounds);
            } else {
                // The final segment composites directly through the surrounding clips and fades.
                let (_, matrix) = self.retained_composite(current, rect_of(bounds), bounds, &now.matrix);
                bindings.push(SegmentBinding {
                    blur,
                    shadow_blur: Vec::new(),
                    matrix,
                    shadow: None,
                    gpu: [false; 2],
                });
            }
        }
        self.animated_filters.push(AnimatedFilter {
            track: open.track,
            scale,
            bindings,
            values: open.values,
            sampled: open.sampled,
            cpu: true,
        });
    }

    /// Keeps blur passes even when the sampled sigma is zero; their size is fixed by the largest sigma, of the
    /// least and largest in `range`. A blur that may be big runs in a chain of passes for each level of shrinking
    /// ([`shrink_factor`]) the sigmas in `range` take, each as [`Build::blur`] would run it, all ending in one pass
    /// at full size: each instance has the sigma now, and draws only while its chain's level is the sigma's
    /// ([`BLUR_GATED`]), so a clock tick that moves the sigma to another level moves the blur to another chain, as
    /// a frame built at that sigma would. The levels' passes keep the result as near the full-size blur as a still
    /// one's, so moving between them doesn't show. The pass, its pixels, and the instances that take the sigma.
    fn retained_blur(
        &mut self,
        src: usize,
        bounds: [i32; 4],
        range: [f32; 2],
        sigma: f32,
        limit: [i32; 4],
    ) -> (usize, [i32; 4], Vec<u32>) {
        let [least, maximum] = range;
        let r = blur_reach(maximum) as i32;
        if r == 0 {
            return (src, bounds, Vec::new());
        }
        let out = intersect_px(grow(bounds, r), limit);
        // The levels: none past the cap a shrunk blur runs to.
        let level = |s: f32| shrink_factor(s).unwrap_or(1);
        let mut levels: Vec<i32> = if maximum > MAX_BLUR_REACH as f32 / 3.0 {
            vec![1]
        } else {
            [1, 2, 4, 8]
                .into_iter()
                .filter(|&f| f >= level(least) && f <= level(maximum))
                .collect()
        };
        // The largest sigma each chain runs: up to where the next level starts.
        let top = |levels: &[i32], k: usize| {
            match levels.get(k + 1) {
                Some(&next) => [4.0, 14.0, 32.0][next.trailing_zeros() as usize - 1],
                None => maximum,
            }
            .min(maximum)
        };
        // Each shrunk chain's pixels: across, shrunk, blurred across, and down. One with none runs at full size.
        let shrunk_chain = |f: i32, top: f32| {
            let rl = blur_reach(shrunk_sigma(top, f)) as i32;
            let need = shrunk(out, f);
            let s_b = intersect_px(shrunk(bounds, f), grow(need, rl));
            let x_b = [
                s_b[0],
                bounds[1].max(s_b[1] * f - f / 2),
                s_b[2],
                bounds[3].min(s_b[3] * f + f / 2),
            ];
            let a_b = intersect_px(
                [s_b[0] - rl, s_b[1], s_b[2] + rl, s_b[3]],
                [need[0], need[1] - rl, need[2], need[3] + rl],
            );
            let d_b = intersect_px([a_b[0], a_b[1] - rl, a_b[2], a_b[3] + rl], need);
            [x_b, s_b, a_b, d_b]
        };
        if levels
            .iter()
            .enumerate()
            .any(|(k, &f)| f > 1 && shrunk_chain(f, top(&levels, k)).into_iter().any(empty_px))
        {
            levels = vec![1];
        }
        let gated = levels.len() > 1 || levels[0] != 1;
        let mut instances = Vec::new();
        // Each chain's last pass, its pixels, and how it's read into the pass at full size.
        let mut ends = Vec::with_capacity(levels.len());
        for (k, &f) in levels.iter().enumerate() {
            let mut gate = 0;
            if gated {
                gate = BLUR_GATED | (f as u32) << BLUR_LEVEL_SHIFT;
                gate |= if k == 0 { BLUR_FLOOR } else { 0 };
                gate |= if k + 1 == levels.len() { BLUR_CEIL } else { 0 };
            }
            let top = top(&levels, k);
            if f == 1 {
                let rf = blur_reach(top) as i32;
                let a_b = intersect_px([bounds[0] - rf, bounds[1], bounds[2] + rf, bounds[3]], limit);
                instances.push(self.hot.len() as u32);
                let a = self.blur_pass_of(src, bounds, a_b, sigma, gate);
                let d_b = intersect_px([a_b[0], a_b[1] - rf, a_b[2], a_b[3] + rf], out);
                ends.push((a, a_b, d_b, gate | BLUR_DOWN));
                continue;
            }
            let [x_b, s_b, a_b, d_b] = shrunk_chain(f, top);
            let mut pass = |b: &mut Build, src, src_b, at, flags| {
                instances.push(b.hot.len() as u32);
                b.blur_pass_of(src, src_b, at, sigma, flags)
            };
            let x = pass(self, src, bounds, x_b, gate | BLUR_SHRINK);
            let s = pass(self, x, x_b, s_b, gate | BLUR_SHRINK | BLUR_DOWN);
            let a = pass(self, s, s_b, a_b, gate);
            let d = pass(self, a, a_b, d_b, gate | BLUR_DOWN);
            ends.push((d, d_b, out, gate | BLUR_GROW));
        }
        // The pass at full size: each chain's last step draws into it.
        let pass = self.open_pass(Some(out), PassKind::Blur);
        self.passes[pass].composited = true;
        self.layer_texels += texels(out);
        let saved = self.clip;
        self.clip = 0;
        for (src, src_b, at, flags) in ends {
            let rect = rect_of(at);
            let instance = self.hot.len() as u32;
            instances.push(instance);
            self.push(
                Instance {
                    kind: BLUR,
                    rect,
                    aux0: rect_of(src_b),
                    param: sigma,
                    flags,
                    ..Instance::default()
                },
                [rect[0], rect[1], rect[0] + rect[2], rect[1] + rect[3]],
            );
            self.composite(PassItem::Layer(src, instance), instance);
        }
        self.clip = saved;
        self.open.pop();
        (pass, out, instances)
    }

    /// Retains a composite even when its current offset or color would make it invisible.
    fn retained_composite(&mut self, pass: usize, rect: [f32; 4], bounds: [i32; 4], matrix: &[f32; 16]) -> (u32, u32) {
        let cold = self.colds.len() as u32;
        self.colds.push(matrix_cold(matrix));
        let instance = self.hot.len() as u32;
        let value = Instance {
            kind: LAYER,
            rect,
            param: 1.0,
            flags: LAYER_MATRIX,
            stops: cold,
            ..Instance::default()
        };
        let (hot, more) = value.split(self.clip, 0);
        self.place(hot, more, None, 0, bounds.map(|v| v as f32));
        self.composite(PassItem::Layer(pass, instance), instance);
        (instance, cold)
    }
}

impl RenderCore {
    /// Appends lowered geometry tracks after the document's tracks, bindings and stops. Generated pass
    /// instances bind these directly; their addresses never change on clock-only frames.
    pub(crate) fn filter_track_records(&mut self, list: &DisplayList, hot: &mut [Hot]) {
        let mut stops = Vec::new();
        for program in &mut self.animated_filters {
            let track = &list.tracks[program.track];
            let shader_only = std::iter::once(&track.from)
                .chain(std::iter::once(&track.to))
                .chain(track.animation.iter().flat_map(|a| a.stops.iter().map(|s| &s.value)))
                .all(|v| matches!(v, AnimatedValue::Filters(v) if v.iter().all(|f| matches!(f, FilterValue::Blur(_) | FilterValue::ShadowOnly {..}))));
            for (segment, binding) in program.bindings.iter_mut().enumerate() {
                for shadow in [false, true] {
                    let instances = if shadow { &binding.shadow_blur } else { &binding.blur };
                    if instances.is_empty() && (!shadow || binding.shadow.is_none()) {
                        continue;
                    }
                    let Some(value) = filter_geometry_track(track, segment, FilterPart::when(shadow)) else {
                        continue;
                    };
                    let index = self.track_records.len() as u32;
                    if index > KIND {
                        continue;
                    }
                    stops.clear();
                    let value = value.scaled(program.scale);
                    let record = TrackRecord::of(&value, self.track_base, index + 1, &mut stops);
                    self.track_records.push(record);
                    self.track_records.extend_from_slice(&stops);
                    for &at in instances {
                        tag(&mut hot[at as usize..at as usize + 1], index);
                    }
                    if shadow && let Some((at, _, base)) = binding.shadow {
                        hot[at as usize].rect = base;
                        tag(&mut hot[at as usize..at as usize + 1], index);
                    }
                    binding.gpu[usize::from(shadow)] = true;
                }
            }
            program.cpu = !shader_only
                || program
                    .bindings
                    .iter()
                    .any(|b| !b.blur.is_empty() && !b.gpu[0] || b.shadow.is_some() && !b.gpu[1]);
        }
    }

    pub(crate) fn animate_filters(&mut self, time: f64) {
        if self.animated_filters.is_empty() {
            return;
        }
        let mut colds = std::mem::take(&mut self.patch_colds);
        let mut hot = std::mem::take(&mut self.patch_writes);
        colds.clear();
        hot.clear();
        for program in &mut self.animated_filters {
            if !program.cpu {
                continue;
            }
            let Some(track) = self.cpu_tracks.get(program.track) else {
                continue;
            };
            sample(track, time, &mut program.values);
            filter_segments(program.values.iter().copied(), &mut program.sampled);
            for (i, binding) in program.bindings.iter().enumerate() {
                let value = program.sampled.get(i).copied().unwrap_or_default();
                let shadow = value.shadow.unwrap_or_else(empty_shadow);
                for (records, sigma, gpu) in [
                    (&binding.blur, value.sigma, binding.gpu[0]),
                    (&binding.shadow_blur, shadow.sigma, binding.gpu[1]),
                ] {
                    if gpu {
                        continue;
                    }
                    for &k in records {
                        let k = self.cpu_hot[k as usize].more;
                        let record = &mut self.cpu_colds[k as usize];
                        if record.param != sigma * program.scale {
                            record.param = sigma * program.scale;
                            colds.push(k..k + 1);
                        }
                    }
                }
                let mut matrices = [(binding.matrix, value.matrix), (0, IDENTITY_MATRIX)];
                if let Some((at, matrix, base)) = binding.shadow {
                    matrices[1] = (matrix, mul_matrix(&shadow_matrix(shadow.color), &value.matrix));
                    let mut rect = base;
                    for j in 0..2 {
                        rect[j] += (shadow.offset[j] * program.scale).round();
                    }
                    if !binding.gpu[1] && self.cpu_hot[at as usize].rect != rect {
                        self.cpu_hot[at as usize].rect = rect;
                        hot.push(at..at + 1);
                    }
                }
                for (at, matrix) in matrices {
                    if at == 0 {
                        continue;
                    }
                    let next = matrix_cold(&matrix);
                    if bytemuck::bytes_of(&self.cpu_colds[at as usize]) != bytemuck::bytes_of(&next) {
                        self.cpu_colds[at as usize] = next;
                        colds.push(at..at + 1);
                    }
                }
            }
        }
        merge_ranges(&mut colds, 0);
        merge_ranges(&mut hot, 0);
        for range in &colds {
            self.write(Src::Colds, range.start as usize..range.end as usize);
            self.uploaded += u64::from(range.end - range.start) * size_of::<Cold>() as u64;
        }
        for range in &hot {
            self.write(Src::Hot, range.start as usize..range.end as usize);
            self.uploaded += u64::from(range.end - range.start) * size_of::<Hot>() as u64;
        }
        self.patch_colds = colds;
        self.patch_writes = hot;
    }
}
