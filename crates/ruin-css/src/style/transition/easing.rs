//! The easing functions: `cubic-bezier()`, `steps()` and `linear()`.

use super::LinearEasing;

/// An easing function: how far along a transition is, from how far through its duration it is.
#[derive(Clone, Debug, PartialEq)]
pub enum Easing {
    /// `cubic-bezier(x1, y1, x2, y2)`; `linear` and the named curves are ones too.
    CubicBezier([f32; 4]),
    /// `steps(count, position)`.
    Steps(u32, StepPosition),
    /// `linear()` with canonical input/output points.
    Linear(LinearEasing),
}

/// Where `steps()` jumps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepPosition {
    /// `jump-start` (`start`): at the start of each step.
    Start,
    /// `jump-end` (`end`): at the end of each step.
    End,
    /// `jump-none`: at neither end of the whole.
    None,
    /// `jump-both`: at both ends.
    Both,
}

impl Easing {
    pub const LINEAR: Easing = Easing::CubicBezier([0.0, 0.0, 1.0, 1.0]);
    pub const EASE: Easing = Easing::CubicBezier([0.25, 0.1, 0.25, 1.0]);
    pub const EASE_IN: Easing = Easing::CubicBezier([0.42, 0.0, 1.0, 1.0]);
    pub const EASE_OUT: Easing = Easing::CubicBezier([0.0, 0.0, 0.58, 1.0]);
    pub const EASE_IN_OUT: Easing = Easing::CubicBezier([0.42, 0.0, 0.58, 1.0]);

    /// Conservative output range for input progress in [0, 1].
    pub fn bounds(&self) -> [f32; 2] {
        match self {
            Self::CubicBezier([_, a, _, b]) => [a.min(*b).min(0.0), a.max(*b).max(1.0)],
            Self::Steps(..) => [0.0, 1.0],
            Self::Linear(curve) => curve.bounds(),
        }
    }

    /// The named easing `name` (lowercase), if it's one.
    pub fn named(name: &str) -> Option<Easing> {
        Some(match name {
            "linear" => Easing::LINEAR,
            "ease" => Easing::EASE,
            "ease-in" => Easing::EASE_IN,
            "ease-out" => Easing::EASE_OUT,
            "ease-in-out" => Easing::EASE_IN_OUT,
            "step-start" => Easing::Steps(1, StepPosition::Start),
            "step-end" => Easing::Steps(1, StepPosition::End),
            _ => return None,
        })
    }

    /// How far along at `t` of the way through, `t` clamped to 0 to 1 (a transition holds its ends). As
    /// `ease` in paint.wgsl: a curve is solved for `t` by bisection, a fixed number of halvings, so the two
    /// agree to within rounding.
    pub fn at(&self, t: f32) -> f32 {
        self.at_with_before(t, false)
    }

    /// As `at`, selecting the pre-jump value at discontinuities when filling before a forward
    /// animation or after a reverse animation.
    pub fn at_with_before(&self, t: f32, before: bool) -> f32 {
        let t = if t.is_nan() { 0.0 } else { t.clamp(0.0, 1.0) };
        match *self {
            Easing::CubicBezier([x1, y1, x2, y2]) => {
                // The ends are exact, whatever the curve.
                if (x1 == y1 && x2 == y2) || t == 0.0 || t == 1.0 {
                    return t;
                }
                let bezier = |a: f32, b: f32, s: f32| {
                    let r = 1.0 - s;
                    3.0 * r * r * s * a + 3.0 * r * s * s * b + s * s * s
                };
                let (mut lo, mut hi) = (0.0f32, 1.0f32);
                for _ in 0..BISECTIONS {
                    let mid = 0.5 * (lo + hi);
                    if bezier(x1, x2, mid) < t {
                        lo = mid;
                    } else {
                        hi = mid;
                    }
                }
                bezier(y1, y2, 0.5 * (lo + hi))
            }
            Easing::Linear(ref curve) => curve.at(t, before),
            Easing::Steps(count, position) => {
                let n = count.max(1) as f32;
                let mut step = (t * n).floor();
                if matches!(position, StepPosition::Start | StepPosition::Both) {
                    step += 1.0;
                }
                let jumps = match position {
                    StepPosition::Start | StepPosition::End => n,
                    StepPosition::None => (n - 1.0).max(1.0),
                    StepPosition::Both => n + 1.0,
                };
                if before && (t * n).fract() == 0.0 {
                    step -= 1.0;
                }
                step.clamp(0.0, jumps) / jumps
            }
        }
    }
}

/// How many halvings [`Easing::at`] solves a curve with: past a millionth of the way through.
pub const BISECTIONS: u32 = 20;
