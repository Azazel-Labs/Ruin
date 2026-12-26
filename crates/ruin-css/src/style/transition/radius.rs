//! Corner lengths retained until paint knows each border box, including inline fragments.

use super::{AnimatedValue, Track};
use crate::style::corner;
use crate::style::values::{Length, LengthCtx};
use std::sync::Arc;

/// A corner value with its font and viewport units frozen, but percentages still box-relative.
/// Interrupted transitions keep their interpolation expression until each fragment resolves it.
#[derive(Clone, Debug, PartialEq)]
pub enum RadiusValue {
    Pixels([f32; 4]),
    Lengths {
        /// Each corner's radii, across and down.
        lengths: [[Length; 2]; 4],
        context: LengthCtx,
    },
    Mix {
        from: Arc<RadiusValue>,
        to: Arc<RadiusValue>,
        progress: f32,
    },
}

impl RadiusValue {
    /// The corners of a box `w` by `h`, an ellipse's two radii in one number ([`corner`]).
    pub fn resolve(&self, (w, h): (f32, f32)) -> [f32; 4] {
        match self {
            Self::Pixels(r) => *r,
            Self::Lengths { lengths, context } => {
                lengths.map(|[x, y]| corner::animated([x.resolve(w, context), y.resolve(h, context)]))
            }
            Self::Mix { from, to, progress } => {
                let (a, b) = (from.resolve((w, h)), to.resolve((w, h)));
                std::array::from_fn(|i| corner::mix(a[i], b[i], *progress))
            }
        }
    }

    pub fn mix(from: &Arc<Self>, to: &Arc<Self>, progress: f32) -> Arc<Self> {
        if progress == 0.0 || from == to {
            from.clone()
        } else if progress == 1.0 {
            to.clone()
        } else {
            Arc::new(Self::Mix {
                from: from.clone(),
                to: to.clone(),
                progress,
            })
        }
    }
}

/// A GPU-ready track for one border box. Sliced inline corners are masked after overlap reduction.
/// `baseline` contains the current, unreduced radii for the other corners, in this box's CSS pixels.
pub fn for_box(track: &Track, rect: [f32; 4], mask: u8, baseline: [f32; 4]) -> Track {
    let lower = |v: &AnimatedValue| {
        let values = match v {
            AnimatedValue::RadiusLengths(r) => r.resolve((rect[2], rect[3])),
            AnimatedValue::Radii(r) => *r,
            _ => return v.clone(),
        };
        // Other corners retain their current computed value. All animated corner
        // samples are combined by the command binding before overlap reduction.
        let mut radii = baseline;
        if let Some(corner) = track.property.radius_corner() {
            radii[corner] = values[corner];
        } else {
            radii = values;
        }
        AnimatedValue::Radii(radii)
    };
    let mut out = track.clone();
    out.pivot = rect;
    out.radii_mask = mask;
    out.from = lower(&track.from);
    out.to = lower(&track.to);
    if let Some(a) = &track.animation {
        let mut a = (**a).clone();
        a.stops = a
            .stops
            .iter()
            .map(|s| crate::style::animation::Stop {
                value: lower(&s.value),
                ..s.clone()
            })
            .collect();
        out.animation = Some(Arc::new(a));
    }
    out
}
