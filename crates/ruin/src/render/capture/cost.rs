//! What a draw is estimated to cost the GPU, counted rather than timed: the fragments it shades, weighed by
//! what the fragment shader does for its kind, its clips, its gradient stops and its blur taps.
//!
//! The unit is a plain fill's fragment. The weights are relative, from the work each branch of `paint.wgsl`
//! does per fragment; they rank draws within a frame, they don't predict milliseconds. Timing a capture on a
//! GPU ([`crate::render::capture`] on a host that measures) is what says how long it takes.

use super::*;
use ruin_css::sort::Sort as _;

/// The weight of a fragment of each kind (by [`KIND_NAMES`] index), against a plain fill's.
pub const KIND_WEIGHTS: [f64; KIND_NAMES.len()] = [
    1.0, // fill
    1.5, // linear
    1.6, // radial
    1.3, // border
    2.0, // shadow
    2.0, // inset
    1.0, // glyph
    1.1, // layer
    1.0, // host
    1.3, // masked
    1.7, // conic
    1.2, // image
    1.0, // blur: its taps are counted apart
    1.2, // field
    3.0, // path: the edges near it, each a closest point and a crossing
];

/// What each clip record a fragment tests adds, each gradient stop it may read, and each blur tap.
pub const CLIP_TEST_WEIGHT: f64 = 0.3;
pub const STOP_WEIGHT: f64 = 0.05;
pub const TAP_WEIGHT: f64 = 0.15;

impl Draw {
    /// Its estimated cost, in plain fill fragments (plain fills count one each, other kinds weigh what their branch of `paint.wgsl` does): none when the renderer leaves it
    /// out ([`Draw::left_out`]).
    pub fn cost(&self) -> f64 {
        if !self.drawn() {
            return 0.0;
        }
        self.fragments as f64 * self.cost_per_fragment()
    }

    /// What each of its fragments costs, against a plain fill's.
    pub fn cost_per_fragment(&self) -> f64 {
        KIND_WEIGHTS.get(self.kind as usize).copied().unwrap_or(1.0)
            + f64::from(self.clip_depth) * CLIP_TEST_WEIGHT
            + f64::from(self.stops) * STOP_WEIGHT
            + f64::from(self.taps) * TAP_WEIGHT
    }

    /// What its clips that trim nothing cost: tests every fragment pays for no pixel's sake.
    pub fn idle_clip_cost(&self) -> f64 {
        if !self.drawn() {
            return 0.0;
        }
        self.fragments as f64 * f64::from(self.clip_depth.saturating_sub(self.trimming)) * CLIP_TEST_WEIGHT
    }
}

impl DrawTable {
    /// The frame's estimated cost: all its draws'.
    pub fn cost(&self) -> f64 {
        self.draws.iter().map(Draw::cost).sum()
    }

    /// The draws' indices, costliest first.
    pub fn by_cost(&self) -> Vec<usize> {
        let mut order: Vec<usize> = (0..self.draws.len()).collect();
        order.order_by(|&a, &b| self.draws[b].cost().total_cmp(&self.draws[a].cost()).then(a.cmp(&b)));
        order
    }
}
