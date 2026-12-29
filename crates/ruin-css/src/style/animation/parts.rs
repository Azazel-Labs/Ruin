//! A transform's keyframes when more than one of `translate`, `rotate`, `scale` and `transform` is in them. Ruin
//! animates the four as one value, but each has keyframes of its own: one that leaves `translate` out doesn't stop
//! the box there, it moves on between the keyframes that have it. So each is worked out alone, and then the four are
//! put together at every offset where one of them has a keyframe.

use super::*;
use crate::sort::Sort as _;
use crate::style::transition::TransformValue;

/// The four, in the order they compose.
const PARTS: [&str; 4] = ["translate", "rotate", "scale", "transform"];

/// Whether `d` sets the `part`th of [`PARTS`].
fn sets(part: usize, d: &Decl) -> bool {
    match d {
        Decl::Translate(_) => part == 0,
        Decl::Rotate(_) => part == 1,
        Decl::Scale(_) => part == 2,
        Decl::Transform(_) => part == 3,
        Decl::Pending { name, .. } | Decl::Wide(name, _) => *name == PARTS[part],
        _ => false,
    }
}

/// The `part`th of [`PARTS`] in `s`.
fn of(s: &ComputedStyle, part: usize) -> &[TransformFn] {
    let own = s.individual_transforms.as_deref();
    match part {
        0 => own.map_or(&[], |i| &i.translate),
        1 => own.map_or(&[], |i| &i.rotate),
        2 => own.map_or(&[], |i| &i.scale),
        _ => &s.transform,
    }
}

/// Whether `keyframes` set more than one of the four.
pub(super) fn several(keyframes: &Keyframes) -> bool {
    let set = |part: &usize| {
        let mut all = keyframes.frames.iter().flat_map(|f| f.declarations.iter());
        all.any(|d| !d.important && sets(*part, &d.decl))
    };
    (0..PARTS.len()).filter(set).count() > 1
}

/// Which value a part has at an offset, where it may jump: a keyframe's own (`On`), or the one it comes from or goes
/// on with.
#[derive(Clone, Copy, PartialEq)]
enum Side {
    Before,
    On,
    After,
}

/// One part's keyframes, from 0 to 1.
struct Part(Vec<(f32, TransformValue, Easing)>);

impl Part {
    /// The keyframes around the stretch that ends (`Side::Before`) or starts at `x`: the index of the first.
    fn around(&self, x: f32, side: Side) -> usize {
        let after = match side {
            Side::After => self.0.partition_point(|s| s.0 <= x),
            _ => self.0.partition_point(|s| s.0 < x),
        };
        after.clamp(1, self.0.len() - 1) - 1
    }

    fn at(&self, x: f32, side: Side) -> TransformValue {
        if side == Side::On
            && let Some(own) = self.0.iter().find(|s| s.0 == x)
        {
            return own.1;
        }
        let k = self.around(x, side);
        let ((from, a, easing), (to, b, _)) = (&self.0[k], &self.0[k + 1]);
        let mut t = (x - from) / (to - from);
        // To one side of where a curve jumps, by more than rounding puts `t` off.
        if !matches!(easing, Easing::CubicBezier(_)) {
            t += if side == Side::After { 1e-4 } else { -1e-4 };
        }
        match easing.at(t) {
            0.0 => *a,
            1.0 => *b,
            e => a.mix(*b, e),
        }
    }
}

/// Where in 0 to 1 `easing` jumps or turns, for straight lines between them to draw it. A curve turns all along: 32
/// lines keep within a thousandth of the way of the usual ones.
fn corners(easing: &Easing) -> Vec<f32> {
    const LINES: u32 = 32;
    match easing {
        Easing::CubicBezier([x1, y1, x2, y2]) if x1 == y1 && x2 == y2 => Vec::new(),
        Easing::CubicBezier([x1, _, x2, _]) => (1..LINES)
            .map(|k| {
                let s = k as f32 / LINES as f32;
                let r = 1.0 - s;
                3.0 * r * r * s * x1 + 3.0 * r * s * s * x2 + s * s * s
            })
            .collect(),
        Easing::Steps(n, _) => {
            let n = (*n).clamp(1, 256);
            (1..n).map(|k| k as f32 / n as f32).collect()
        }
        Easing::Linear(curve) => curve.points().iter().map(|p| p[0]).collect(),
    }
}

/// [`stops`] of [`Animatable::Transform`], each of the four by its own keyframes. Between two offsets where every part
/// that moves goes from one of its keyframes to its next by the same easing, that's the stop's easing. Elsewhere one
/// easing can't move them all, so the stretch is cut where theirs turn, and goes straight between.
#[allow(clippy::too_many_arguments)]
pub(super) fn stops(
    keyframes: &Keyframes,
    easing: Easing,
    composite: Composite,
    style: &ComputedStyle,
    parent: &ComputedStyle,
    (root, viewport): (Root, (f32, f32)),
    environment: &crate::style::media::Environment,
    size: (f32, f32),
) -> Option<(Arc<[Stop]>, bool)> {
    let (mut relative, mut any) = (false, false);
    let parts: [Part; 4] = std::array::from_fn(|part| {
        let mut value = |s: &ComputedStyle| {
            let list = of(s, part);
            relative |= percentages(list);
            Ops::of(list, size, &s.length_ctx(root, viewport))
        };
        let found = frames(
            keyframes,
            Animatable::Transform,
            |d| sets(part, d),
            easing.clone(),
            style,
            parent,
            (root, viewport),
            environment,
            |s| Some(value(s)),
        );
        let Some((own, lists)) = found else {
            let own = transform_stops(&[value(style)])[0];
            return Part(vec![(0.0, own, Easing::LINEAR), (1.0, own, Easing::LINEAR)]);
        };
        any = true;
        let values = transform_stops(
            &lists
                .iter()
                .map(|(_, ops, _, set)| composed(&own, ops, composite, *set))
                .collect::<Vec<_>>(),
        );
        let stops = lists.into_iter().zip(values);
        Part(stops.map(|((offset, _, easing, _), v)| (offset, v, easing)).collect())
    });
    if !any {
        return None;
    }
    let mut offsets: Vec<f32> = parts.iter().flat_map(|p| p.0.iter().map(|s| s.0)).collect();
    offsets.order_by(f32::total_cmp);
    offsets.dedup();
    let mut all: Vec<(f32, [TransformValue; 4], Easing)> = Vec::new();
    // A stop where the last one is, with its value, takes its place.
    let mut push = |x: f32, side: Side, easing: Easing| {
        let value = std::array::from_fn(|k| parts[k].at(x, side));
        all.pop_if(|last| last.0 == x && last.1 == value);
        all.push((x, value, easing));
    };
    for pair in offsets.windows(2) {
        let (from, to) = (pair[0], pair[1]);
        let moving: Vec<_> = parts
            .iter()
            .map(|p| {
                let k = p.around(from, Side::After);
                (&p.0[k], &p.0[k + 1])
            })
            .filter(|(a, b)| a.1 != b.1)
            .collect();
        let easing = moving.first().map_or(&Easing::LINEAR, |(a, _)| &a.2);
        if moving.iter().all(|(a, b)| (a.0, b.0) == (from, to) && a.2 == *easing) {
            push(from, Side::On, easing.clone());
            continue;
        }
        push(from, Side::On, Easing::LINEAR);
        push(from, Side::After, Easing::LINEAR);
        let mut cuts: Vec<f32> = moving
            .iter()
            .flat_map(|(a, b)| corners(&a.2).into_iter().map(|t| a.0 + (b.0 - a.0) * t))
            .filter(|x| *x > from + 1e-6 && *x < to - 1e-6)
            .collect();
        cuts.order_by(f32::total_cmp);
        cuts.dedup_by(|b, a| *b - *a < 1e-6);
        for x in cuts {
            push(x, Side::Before, Easing::LINEAR);
            push(x, Side::After, Easing::LINEAR);
        }
        push(to, Side::Before, Easing::LINEAR);
    }
    push(1.0, Side::On, Easing::LINEAR);
    let lists: Vec<Ops> = all
        .iter()
        .map(|(_, v, _)| {
            v[1..]
                .iter()
                .fold(Ops::from_value(&v[0]), |ops, v| ops.added(&Ops::from_value(v)))
        })
        .collect();
    let stops = all
        .into_iter()
        .zip(transform_stops(&lists))
        .map(|((offset, _, easing), v)| Stop {
            offset,
            value: AnimatedValue::Transform(v),
            easing,
        })
        .collect();
    Some((stops, relative))
}

#[cfg(test)]
mod tests;
