//! Computed shadow lists and CSS interpolation, shared by box and text shadows.

use std::sync::Arc;

use crate::values::{Color, LengthCtx, Shadow};

/// One shadow in CSS pixels. Blur is the CSS blur radius, twice the Gaussian standard deviation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShadowValue {
    pub inset: bool,
    pub x: f32,
    pub y: f32,
    pub blur: f32,
    pub spread: f32,
    pub color: Color,
}

/// One list entry lowered to a drawing track. Absence is retained so a padded entry adopts its neighbor's
/// inset mode. `discrete` belongs to the segment starting here, when any entry of the whole list mismatches.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Item {
    pub value: ShadowValue,
    pub present: bool,
    pub discrete: bool,
}

impl Item {
    pub fn of(list: &[ShadowValue], index: usize, next: &[ShadowValue]) -> Self {
        Self {
            value: list
                .get(index)
                .copied()
                .unwrap_or_else(|| ShadowValue::transparent(false)),
            present: index < list.len(),
            discrete: !compatible(list, next),
        }
    }

    pub fn mix(self, to: Self, e: f32) -> Self {
        if self.discrete {
            return if e < 0.5 { self } else { to };
        }
        let a = if self.present {
            self.value
        } else {
            ShadowValue::transparent(to.value.inset)
        };
        let b = if to.present {
            to.value
        } else {
            ShadowValue::transparent(a.inset)
        };
        Self {
            value: a.mix(b, e),
            present: self.present || to.present,
            discrete: false,
        }
    }

    pub fn scaled(self, scale: f32) -> Self {
        Self {
            value: self.value.scaled(scale),
            ..self
        }
    }
}

/// Lowers one list slot without losing whole-list discrete interpolation or missing-entry padding.
pub fn item_track(track: &super::Track, index: usize) -> super::Track {
    use super::AnimatedValue as V;
    let item = |value: &V, next: &V| match (value, next) {
        (V::Shadows(a), V::Shadows(b)) => V::ShadowItem(Item::of(a, index, b)),
        _ => unreachable!("a shadow list track"),
    };
    let animation = track.animation.as_ref().map(|a| {
        let mut a = (**a).clone();
        a.stops = a
            .stops
            .iter()
            .enumerate()
            .map(|(k, s)| crate::animation::Stop {
                value: item(&s.value, &a.stops.get(k + 1).unwrap_or(s).value),
                ..s.clone()
            })
            .collect();
        Arc::new(a)
    });
    super::Track {
        from: item(&track.from, &track.to),
        to: item(&track.to, &track.to),
        animation,
        ..track.clone()
    }
}

/// All lists a track may draw, including its underlying value outside an animation's active interval.
pub fn lists(track: &super::Track) -> impl Iterator<Item = &[ShadowValue]> {
    [&track.from, &track.to]
        .into_iter()
        .chain(track.animation.iter().flat_map(|a| a.stops.iter().map(|s| &s.value)))
        .filter_map(|v| match v {
            super::AnimatedValue::Shadows(s) => Some(s.as_ref()),
            _ => None,
        })
}

/// Conservative reach around the unshadowed box, including cubic-bezier overshoot. A curve's y coordinate
/// stays inside its control points' convex hull. Using the largest endpoint magnitude also covers padding
/// and discrete segments; this runs when recording a changed scene, never on the frame clock.
pub fn reach(track: &super::Track) -> f32 {
    let mut overshoot = 1.0f32;
    for easing in
        std::iter::once(track.easing).chain(track.animation.iter().flat_map(|a| a.stops.iter().map(|s| s.easing)))
    {
        if let super::Easing::CubicBezier([_, a, _, b]) = easing {
            for e in [a.min(b).min(0.0), a.max(b).max(1.0)] {
                overshoot = overshoot.max((1.0 - e).abs() + e.abs());
            }
        }
    }
    let mut magnitude = [0.0f32; 3];
    for shadow in lists(track).flatten() {
        magnitude[0] = magnitude[0].max(shadow.x.abs().max(shadow.y.abs()));
        magnitude[1] = magnitude[1].max(shadow.blur);
        magnitude[2] = magnitude[2].max(shadow.spread.abs());
    }
    overshoot * (magnitude[0] + 1.5 * magnitude[1] + magnitude[2]) + 1.0
}

impl ShadowValue {
    /// A list's missing entry: transparent, zero-sized, with the matching entry's inset mode.
    pub fn transparent(inset: bool) -> Self {
        Self {
            inset,
            x: 0.0,
            y: 0.0,
            blur: 0.0,
            spread: 0.0,
            color: Color::TRANSPARENT,
        }
    }

    pub fn scaled(self, scale: f32) -> Self {
        Self {
            x: self.x * scale,
            y: self.y * scale,
            blur: self.blur * scale,
            spread: self.spread * scale,
            ..self
        }
    }

    pub fn mix(self, to: Self, e: f32) -> Self {
        if self.inset != to.inset {
            return if e < 0.5 { self } else { to };
        }
        let lerp = |a: f32, b: f32| a + (b - a) * e;
        Self {
            inset: self.inset,
            x: lerp(self.x, to.x),
            y: lerp(self.y, to.y),
            blur: lerp(self.blur, to.blur).max(0.0),
            spread: lerp(self.spread, to.spread),
            color: super::mix_color(self.color, to.color, e),
        }
    }
}

pub fn resolve(shadows: &[Shadow], current: Color, ctx: &LengthCtx) -> Arc<[ShadowValue]> {
    shadows
        .iter()
        .map(|s| ShadowValue {
            inset: s.inset,
            x: s.x.to_px(ctx).unwrap_or(0.0),
            y: s.y.to_px(ctx).unwrap_or(0.0),
            blur: s.blur.to_px(ctx).unwrap_or(0.0).max(0.0),
            spread: s.spread.to_px(ctx).unwrap_or(0.0),
            color: s.color.resolve(current),
        })
        .collect()
}

/// One inset/outset mismatch makes the whole list discrete, including its otherwise compatible entries.
pub fn compatible(a: &[ShadowValue], b: &[ShadowValue]) -> bool {
    a.iter().zip(b).all(|(a, b)| a.inset == b.inset)
}

pub fn mix(a: &Arc<[ShadowValue]>, b: &Arc<[ShadowValue]>, e: f32) -> Arc<[ShadowValue]> {
    if !compatible(a, b) {
        return if e < 0.5 { a.clone() } else { b.clone() };
    }
    if e == 0.0 {
        return a.clone();
    }
    if e == 1.0 {
        return b.clone();
    }
    (0..a.len().max(b.len()))
        .map(|i| {
            let left = a
                .get(i)
                .copied()
                .unwrap_or_else(|| ShadowValue::transparent(b[i].inset));
            let right = b
                .get(i)
                .copied()
                .unwrap_or_else(|| ShadowValue::transparent(a[i].inset));
            left.mix(right, e)
        })
        .collect()
}

pub fn scaled(shadows: &Arc<[ShadowValue]>, scale: f32) -> Arc<[ShadowValue]> {
    if scale == 1.0 {
        shadows.clone()
    } else {
        shadows.iter().map(|s| s.scaled(scale)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_pad_with_transparent_matching_inset_shadows() {
        let a: Arc<[ShadowValue]> = Arc::from([]);
        let b: Arc<[ShadowValue]> = Arc::from([ShadowValue {
            x: 10.0,
            y: -4.0,
            blur: 8.0,
            spread: 2.0,
            color: Color::rgba(1.0, 0.0, 0.0, 1.0),
            inset: true,
        }]);
        let m = mix(&a, &b, 0.5);
        assert_eq!((m[0].x, m[0].y, m[0].blur, m[0].spread), (5.0, -2.0, 4.0, 1.0));
        assert!(m[0].inset);
        assert_eq!(m[0].color, Color::rgba(1.0, 0.0, 0.0, 0.5));
        assert_eq!(scaled(&m, 2.0)[0].blur, 8.0);
        assert_eq!(mix(&a, &b, -0.5)[0].blur, 0.0);
    }

    #[test]
    fn inset_mismatches_switch_the_whole_list() {
        let zero = ShadowValue::transparent(false);
        let a: Arc<[ShadowValue]> = Arc::from([zero, zero]);
        let b: Arc<[ShadowValue]> = Arc::from([ShadowValue { x: 20.0, ..zero }, ShadowValue { inset: true, ..zero }]);
        assert_eq!(mix(&a, &b, 0.49), a);
        assert_eq!(mix(&a, &b, 0.5), b);
    }

    #[test]
    fn lowered_slots_match_list_interpolation_including_discrete_segments() {
        let red = ShadowValue {
            x: 8.0,
            y: -4.0,
            blur: 12.0,
            spread: 3.0,
            color: Color::rgba(1.0, 0.0, 0.0, 0.6),
            inset: false,
        };
        let inner = ShadowValue {
            inset: true,
            x: -5.0,
            color: Color::rgba(0.0, 0.0, 1.0, 0.8),
            ..red
        };
        let lists: [Arc<[ShadowValue]>; 4] = [
            Arc::from([]),
            Arc::from([red]),
            Arc::from([red, inner]),
            Arc::from([inner, red, inner]),
        ];
        for a in &lists {
            for b in &lists {
                for e in [-0.3, 0.0, 0.25, 0.5, 0.75, 1.0, 1.2] {
                    let whole = mix(a, b, e);
                    for i in 0..a.len().max(b.len()) {
                        let slot = Item::of(a, i, b).mix(Item::of(b, i, b), e);
                        if let Some(expected) = whole.get(i) {
                            assert_eq!(slot.value, *expected, "slot {i}, progress {e}");
                        } else {
                            assert!(slot.value.color.is_transparent(), "missing slot {i}, progress {e}");
                        }
                    }
                }
            }
        }
    }
}
