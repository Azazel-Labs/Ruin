//! CSS Easing 2 linear() canonicalization and evaluation.
use std::sync::Arc;

/// A canonical piecewise-linear easing. Points are shared by styles and running tracks.
#[derive(Clone, Debug)]
pub struct LinearEasing(Arc<[[f32; 2]]>);

impl PartialEq for LinearEasing {
    fn eq(&self, other: &Self) -> bool {
        // Constructor validation excludes NaN, so shared points are reflexively equal. Retained
        // track/style comparisons should not walk long curves that share the same allocation.
        Arc::ptr_eq(&self.0, &other.0) || self.0 == other.0
    }
}

impl LinearEasing {
    /// Build from (output, optional input) pairs. Inputs use progress units (1 is 100%).
    /// Missing endpoints default to 0/1, descending inputs are clamped, and omitted inputs
    /// are distributed evenly. Empty or non-finite input is rejected.
    pub fn new(stops: &[(f32, Option<f32>)]) -> Option<Self> {
        if stops.is_empty()
            || stops
                .iter()
                .any(|(y, x)| !y.is_finite() || x.is_some_and(|x| !x.is_finite()))
        {
            return None;
        }
        let mut points: Vec<_> = stops.iter().map(|&(y, x)| [x.unwrap_or(f32::NAN), y]).collect();
        if points[0][0].is_nan() {
            points[0][0] = 0.0;
        }
        let last = points.len() - 1;
        if points[last][0].is_nan() {
            points[last][0] = 1.0;
        }
        let mut previous = points[0][0];
        for p in &mut points[1..] {
            if !p[0].is_nan() {
                p[0] = p[0].max(previous);
                previous = p[0];
            }
        }
        let mut left = 0;
        while left < last {
            let right = (left + 1..=last).find(|&i| !points[i][0].is_nan())?;
            for i in left + 1..right {
                let t = (i - left) as f32 / (right - left) as f32;
                // Weighted endpoints avoid overflowing the subtraction for finite extremes.
                points[i][0] = points[left][0] * (1.0 - t) + points[right][0] * t;
            }
            left = right;
        }
        Some(Self(points.into()))
    }

    /// Canonical [input, output] points, ordered by non-decreasing input.
    pub fn points(&self) -> &[[f32; 2]] {
        &self.0
    }

    /// Evaluate without clamping input or output. At duplicate inputs the last point wins;
    /// before the animation starts, the first point wins at its exact input instead.
    pub fn at(&self, input: f32, before: bool) -> f32 {
        let p = self.points();
        if p.len() == 1 || (before && input == p[0][0]) {
            return p[0][1];
        }
        let right = p.partition_point(|p| p[0] <= input);
        if right > 0 && p[right - 1][0] == input {
            return p[right - 1][1];
        }
        let (a, b) = if right == 0 {
            (p[0], p[1])
        } else if right == p.len() {
            (p[right - 2], p[right - 1])
        } else {
            (p[right - 1], p[right])
        };
        if a[0] == b[0] {
            return if right == 0 { a[1] } else { b[1] };
        }
        let t = (input - a[0]) / (b[0] - a[0]);
        a[1] + (b[1] - a[1]) * t
    }

    /// Conservative output range over input [0, 1], used to retain filter/shadow bounds.
    pub(crate) fn bounds(&self) -> [f32; 2] {
        let a = self.at(0.0, true);
        let b = self.at(1.0, false);
        let mut range = [a.min(b), a.max(b)];
        for &[x, y] in self.points() {
            if (0.0..=1.0).contains(&x) {
                range[0] = range[0].min(y);
                range[1] = range[1].max(y);
            }
        }
        range
    }
}

crate::style::compiled::wire::wire! { struct LinearEasing(a) }

#[cfg(test)]
mod tests {
    use super::*;
    use crate::style::{
        animation::{Animation, Direction, Fill, Stop},
        props::{self, Decl},
        token::tokenize,
        transition::{AnimatedValue, Easing},
    };

    fn easing(css: &str) -> Option<Easing> {
        let declarations = props::parse("animation-timing-function", &tokenize(css)).ok()?;
        match &declarations[0] {
            Decl::AnimationTimingFunction(e) => e.first().cloned(),
            _ => None,
        }
    }

    #[test]
    fn canonicalization_extrapolation_and_bounds() {
        let curve = LinearEasing::new(&[
            (0.0, None),
            (0.5, None),
            (1.5, Some(0.8)),
            (-1.0, Some(0.4)),
            (1.0, None),
        ])
        .unwrap();
        assert_eq!(
            curve.points(),
            &[[0.0, 0.0], [0.4, 0.5], [0.8, 1.5], [0.8, -1.0], [1.0, 1.0]]
        );
        assert_eq!(curve.at(0.8, false), -1.0);
        assert_eq!(curve.bounds(), [-1.0, 1.5]);
        let outside = LinearEasing::new(&[(0.0, Some(0.4)), (1.0, Some(0.6))]).unwrap();
        assert!((outside.at(0.0, false) + 2.0).abs() < 1e-5);
        assert!((outside.at(1.0, false) - 3.0).abs() < 1e-5);
        assert!(LinearEasing::new(&[]).is_none());
        assert!(LinearEasing::new(&[(f32::INFINITY, None)]).is_none());
        assert!(LinearEasing::new(&[(0.0, Some(f32::NAN))]).is_none());
        assert_eq!(easing("linear(.4)").unwrap().at(0.7), 0.4);
    }

    #[test]
    fn syntax_and_sampled_curves_match_the_browser_oracle() {
        let mut checked = 0;
        let mut mismatches = Vec::new();
        for line in include_str!("../../../../../docs/fixtures/linear-easing-oracle.txt")
            .lines()
            .filter(|l| !l.starts_with('#'))
        {
            let row: Vec<_> = line.split('|').collect();
            let parsed = easing(row[1]);
            if row[0] == "syntax" {
                // CSS Easing 2's current draft permits a single constant point. Chrome 158 still
                // requires two; this explicit standards difference is preserved in the capture.
                let valid = row[2] == "1" || row[1] == "linear(.4)";
                assert_eq!(parsed.is_some(), valid, "{line}");
                continue;
            }
            let ease = parsed.unwrap();
            let actual = if row[0] == "curve" {
                ease.at(row[2].parse().unwrap())
            } else {
                let animation = Animation {
                    name: Arc::from("test"),
                    delay: 0.0,
                    size: None,
                    iterations: row[3].parse().unwrap(),
                    direction: Direction::named(row[2]).unwrap(),
                    fill: Fill::Both,
                    held: None,
                    stops: Arc::from([
                        Stop {
                            offset: 0.0,
                            value: AnimatedValue::Opacity(0.0),
                            easing: ease,
                        },
                        Stop {
                            offset: 1.0,
                            value: AnimatedValue::Opacity(1.0),
                            easing: Easing::LINEAR,
                        },
                    ]),
                };
                animation.segment_at(row[4].parse().unwrap(), 1.0).unwrap().2
            };
            let expected: f32 = row.last().unwrap().parse().unwrap();
            let draft_before = if row[0] == "animation" && row[1] == "linear(0 0%, .5 0%, 1)" {
                let iterations: f32 = row[3].parse().unwrap();
                let elapsed: f32 = row[4].parse().unwrap();
                (elapsed < 0.0 && matches!(row[2], "normal" | "alternate"))
                    || (elapsed >= iterations
                        && iterations.fract() == 0.0
                        && (row[2] == "reverse"
                            || (row[2] == "alternate" && iterations == 2.0)
                            || (row[2] == "alternate-reverse" && iterations == 1.0)))
            } else {
                false
            };
            if draft_before {
                // The current draft gives linear() a before flag. Chrome 158 uses the last
                // coincident point even during these fill phases; keep the exception explicit.
                assert_eq!((actual, expected), (0.0, 0.5), "{line}");
            } else if row[0] == "animation"
                && row[1] == "steps(2, jump-start)"
                && row[4] == "0"
                && matches!(row[2], "normal" | "alternate")
            {
                // Chrome's paused exact-start boundary keeps the pre-jump value. Ruin treats
                // elapsed == 0 as active, as in the Web Animations phase algorithm.
                assert_eq!((actual, expected), (0.5, 0.0), "{line}");
            } else {
                if (actual - expected).abs() >= 0.00002 {
                    mismatches.push(format!("{line}: {actual}"));
                }
            }
            checked += 1;
        }
        assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
        assert_eq!(checked, 453);
    }

    #[test]
    fn linear_easing_parses_in_shorthands_and_rejects_malformed_groups() {
        for name in ["animation-timing-function", "transition-timing-function"] {
            for css in ["linear(0, .5 30% 70%, 1)", "linear(0% 0, 80% 100% 1)", "linear(.4)"] {
                assert!(props::parse(name, &tokenize(css)).is_ok(), "{name}: {css}");
            }
            for css in [
                "linear(0% 0 20%, 1)",
                "linear(0 20% 30% 40%, 1)",
                "linear(0,,1)",
                "linear(0,)",
                "linear()",
                "linear(1e999, 1)",
                "linear(0 1e999%, 1)",
            ] {
                assert!(props::parse(name, &tokenize(css)).is_err(), "{name}: {css}");
            }
        }
        assert!(props::parse("animation", &tokenize("move 1s linear(0, 1.3 60%, 1) both")).is_ok());
        assert!(props::parse("transition", &tokenize("opacity 1s linear(0, .5 50%, 1)")).is_ok());
    }
}
