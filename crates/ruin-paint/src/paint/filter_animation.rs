//! Fixed-order filter segments for retained animated passes. Color functions interpolate before folding.

use super::filter::{MOST_MOVED, MOST_SHADOWS};
use super::*;
use crate::style::transition::{AnimatedValue, filter::FilterValue};
use crate::style::values::FilterFn;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FilterShadow {
    pub only: bool,
    pub offset: [f32; 2],
    pub sigma: f32,
    pub color: Color,
}

/// Linear functions followed by one optional drop shadow. There is always a final segment without a shadow.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FilterSegment {
    pub sigma: f32,
    pub matrix: [f32; 16],
    pub shadow: Option<FilterShadow>,
}

impl Default for FilterSegment {
    fn default() -> Self {
        Self {
            sigma: 0.0,
            matrix: IDENTITY_MATRIX,
            shadow: None,
        }
    }
}

/// Folds a computed list into reusable segment storage, preserving each drop shadow's position.
pub fn filter_segments(values: impl IntoIterator<Item = FilterValue>, out: &mut Vec<FilterSegment>) {
    out.clear();
    let mut segment = FilterSegment::default();
    let mut variance = 0.0;
    let mut shadows = 0;
    for value in values {
        let function = match value {
            FilterValue::DropShadow { .. } | FilterValue::ShadowOnly { .. } if shadows == MOST_SHADOWS => continue,
            FilterValue::Blur(sigma) => {
                variance += sigma * sigma;
                continue;
            }
            FilterValue::DropShadow { offset, sigma, color } | FilterValue::ShadowOnly { offset, sigma, color } => {
                shadows += 1;
                segment.sigma = f32::sqrt(variance);
                segment.shadow = Some(FilterShadow {
                    only: matches!(value, FilterValue::ShadowOnly { .. }),
                    offset: offset.map(|v| v.clamp(-MOST_MOVED, MOST_MOVED)),
                    sigma,
                    color,
                });
                out.push(segment);
                segment = FilterSegment::default();
                variance = 0.0;
                continue;
            }
            FilterValue::Brightness(v) => FilterFn::Brightness(v),
            FilterValue::Contrast(v) => FilterFn::Contrast(v),
            FilterValue::Grayscale(v) => FilterFn::Grayscale(v),
            FilterValue::HueRotate(v) => FilterFn::HueRotate(v),
            FilterValue::Invert(v) => FilterFn::Invert(v),
            FilterValue::Opacity(v) => FilterFn::Opacity(v),
            FilterValue::Saturate(v) => FilterFn::Saturate(v),
            FilterValue::Sepia(v) => FilterFn::Sepia(v),
        };
        if let Some(m) = matrix(&function) {
            segment.matrix = mul_matrix(&m, &segment.matrix);
        }
    }
    segment.sigma = f32::sqrt(variance);
    out.push(segment);
}

pub fn computed_filter_steps(values: &[FilterValue]) -> Arc<[FilterStep]> {
    let mut segments = Vec::new();
    filter_segments(values.iter().copied(), &mut segments);
    let mut steps = Vec::new();
    for segment in segments {
        if segment.sigma > 0.0 {
            steps.push(FilterStep::Blur(segment.sigma));
        }
        if segment.matrix != IDENTITY_MATRIX {
            steps.push(FilterStep::Matrix(segment.matrix));
        }
        if let Some(s) = segment.shadow {
            steps.push(if s.only {
                FilterStep::ShadowOnly {
                    offset: s.offset,
                    sigma: s.sigma,
                    color: s.color,
                }
            } else {
                FilterStep::Shadow {
                    offset: s.offset,
                    sigma: s.sigma,
                    color: s.color,
                }
            });
        }
    }
    steps.into()
}

/// Conservative geometric maxima across every segment, including cubic Bézier overshoot. Matrices do not
/// expand bounds. The envelope includes underlying values for delayed, unfilled and paused animations.
pub fn filter_envelope(track: &Track) -> Vec<FilterSegment> {
    let mut out: Vec<FilterSegment> = Vec::new();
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
        out.resize(out.len().max(scratch.len()), FilterSegment::default());
        for (max, s) in out.iter_mut().zip(&scratch) {
            max.sigma = max.sigma.max(s.sigma);
            if let Some(s) = s.shadow {
                let m = max.shadow.get_or_insert(FilterShadow {
                    only: s.only,
                    offset: [0.0; 2],
                    sigma: 0.0,
                    color: Color::TRANSPARENT,
                });
                m.sigma = m.sigma.max(s.sigma);
                for (m, s) in m.offset.iter_mut().zip(s.offset) {
                    *m = m.max(s.abs());
                }
            }
        }
    }
    let mut overshoot = 0.0f32;
    for easing in
        std::iter::once(&track.easing).chain(track.animation.iter().flat_map(|a| a.stops.iter().map(|s| &s.easing)))
    {
        let [lo, hi] = easing.bounds();
        overshoot = overshoot.max(-lo).max(hi - 1.0);
    }
    let factor = 1.0 + 2.0 * overshoot;
    for segment in &mut out {
        segment.sigma *= factor;
        if let Some(s) = &mut segment.shadow {
            s.sigma *= factor;
            s.offset = s.offset.map(|v| v * factor);
        }
    }
    out
}

/// Which blur of a filter's segment [`filter_geometry_track`] lowers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FilterPart {
    Content,
    Shadow,
}

ruin_css::when!(FilterPart: Shadow else Content);

/// Lowers one segment's geometric arguments for the shader. Combining several Gaussian blurs requires a
/// square root of summed variances after interpolation, so that segment is evaluated by the render core.
pub fn filter_geometry_track(track: &Track, segment: usize, of: FilterPart) -> Option<Track> {
    let shadow = of == FilterPart::Shadow;
    use crate::style::transition::filter::{FilterData, compatible};
    let data = |value: &AnimatedValue, discrete: bool| {
        let AnimatedValue::Filters(values) = value else {
            return None;
        };
        let (mut at, mut blur_count, mut variance) = (0, 0, 0.0f32);
        let mut result = [0.0; 3];
        let mut color = None;
        for value in values.iter().copied() {
            match value {
                FilterValue::Blur(sigma) if at == segment && !shadow => {
                    variance += sigma * sigma;
                    blur_count += 1;
                }
                FilterValue::DropShadow { sigma, offset, .. } | FilterValue::ShadowOnly { sigma, offset, .. } => {
                    if at == segment && shadow {
                        result = [sigma, offset[0], offset[1]];
                        if let FilterValue::ShadowOnly { color: tint, .. } = value {
                            color = Some(tint);
                        }
                    }
                    at += 1;
                }
                _ => {}
            }
        }
        if !shadow {
            if blur_count > 1 {
                return None;
            }
            result[0] = variance.sqrt();
        }
        Some(AnimatedValue::FilterData(FilterData {
            values: result,
            color,
            discrete,
        }))
    };
    let discrete = |a: &AnimatedValue, b: &AnimatedValue| match (a, b) {
        (AnimatedValue::Filters(a), AnimatedValue::Filters(b)) => !compatible(a, b),
        _ => false,
    };
    let mut result = track.clone();
    result.from = data(&track.from, discrete(&track.from, &track.to))?;
    result.to = data(&track.to, false)?;
    if let Some(a) = &track.animation {
        let mut animation = (**a).clone();
        animation.stops = a
            .stops
            .iter()
            .enumerate()
            .map(|(i, s)| {
                let next = a.stops.get(i + 1).unwrap_or(s);
                Some(crate::style::animation::Stop {
                    value: data(&s.value, discrete(&s.value, &next.value))?,
                    ..s.clone()
                })
            })
            .collect::<Option<Arc<[_]>>>()?;
        result.animation = Some(Arc::new(animation));
    }
    Some(result)
}
