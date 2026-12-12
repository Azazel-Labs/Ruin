//! Retained filter passes: textures cover the animation's envelope; clock ticks rewrite parameters only.

use super::*;
use sprig_paint::{
    FilterSegment, FilterShadow, FilterStep, IDENTITY_MATRIX, blur_reach, filter_envelope, filter_geometry_track,
    filter_segments, mul_matrix, shadow_matrix,
};
use sprig_style::transition::filter::{FilterValue, sample};

pub(crate) struct FilterAnimationOpen {
    track: usize,
    envelope: Vec<FilterSegment>,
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
    blur: Option<[u32; 2]>,
    shadow_blur: Option<[u32; 2]>,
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
        Self {
            track,
            envelope,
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
        let bounds = intersect_px(
            [
                drawn[0].floor() as i32,
                drawn[1].floor() as i32,
                drawn[2].ceil() as i32,
                drawn[3].ceil() as i32,
            ],
            limit,
        );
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
            let (next, next_bounds, blur) =
                self.retained_blur(current, bounds, max.sigma * scale, now.sigma * scale, limit);
            (current, bounds) = (next, next_bounds);
            if let Some(max_shadow) = max.shadow {
                let s = now.shadow.unwrap_or_else(empty_shadow);
                let (shadow_pass, shadow_bounds, shadow_blur) =
                    self.retained_blur(current, bounds, max_shadow.sigma * scale, s.sigma * scale, limit);
                let extent = (max_shadow.offset[0].max(max_shadow.offset[1]) * scale).ceil() as i32;
                let expanded = grow(shadow_bounds, extent);
                let both = [
                    bounds[0].min(expanded[0]),
                    bounds[1].min(expanded[1]),
                    bounds[2].max(expanded[2]),
                    bounds[3].max(expanded[3]),
                ];
                let output_bounds = intersect_px(both, limit);
                let output = self.open_pass(Some(output_bounds));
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
                    shadow_blur: None,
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

    /// Keeps blur passes even when the sampled sigma is zero; their size is fixed by the largest sigma.
    fn retained_blur(
        &mut self,
        src: usize,
        bounds: [i32; 4],
        maximum: f32,
        sigma: f32,
        limit: [i32; 4],
    ) -> (usize, [i32; 4], Option<[u32; 2]>) {
        let r = blur_reach(maximum) as i32;
        if r == 0 {
            return (src, bounds, None);
        }
        let across = intersect_px([bounds[0] - r, bounds[1], bounds[2] + r, bounds[3]], limit);
        let first = self.hot.len();
        let a = self.blur_pass(src, bounds, across, sigma, false);
        let hot_a = first as u32;
        let down = intersect_px([across[0], across[1] - r, across[2], across[3] + r], limit);
        let first = self.hot.len();
        let b = self.blur_pass(a, across, down, sigma, true);
        (b, down, Some([hot_a, first as u32]))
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
                    let instances = if shadow { binding.shadow_blur } else { binding.blur };
                    if instances.is_none() && (!shadow || binding.shadow.is_none()) {
                        continue;
                    }
                    let Some(value) = filter_geometry_track(track, segment, shadow) else {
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
                    for at in instances.into_iter().flatten() {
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
                    .any(|b| b.blur.is_some() && !b.gpu[0] || b.shadow.is_some() && !b.gpu[1]);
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
                    (binding.blur, value.sigma, binding.gpu[0]),
                    (binding.shadow_blur, shadow.sigma, binding.gpu[1]),
                ] {
                    if gpu {
                        continue;
                    }
                    for k in records.into_iter().flatten() {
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
