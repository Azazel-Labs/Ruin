//! A path made into a program once, for each transform it's drawn through.

use super::{H_MATRIX, PathProgram, Stops};
use crate::paint::vector::{self, Transform};

#[cfg(test)]
thread_local! {
    /// How many paths were cut into programs, on this thread.
    pub(crate) static CUT: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// A path made into a program but for the transform it's drawn through: its stops, with none of it in them yet, and
/// what its tiles span, in its units.
#[derive(Debug)]
pub struct Cut {
    pub(super) stops: Stops,
    pub(super) grid: [f32; 4],
}

impl Cut {
    /// How many stops it has.
    pub(crate) fn len(&self) -> usize {
        self.stops.len()
    }

    /// The program, drawn through `t`: an empty one when `t` flattens it.
    pub fn through(&self, t: &Transform) -> PathProgram {
        let Some(m) = vector::invert(t).filter(|_| !self.stops.is_empty()) else {
            return PathProgram::EMPTY;
        };
        let mut stops = self.stops.clone();
        stops[H_MATRIX..H_MATRIX + 3].copy_from_slice(&[[m[0], m[1]], [m[2], m[3]], [m[4], m[5]]]);
        let [x0, y0, x1, y1] = self.grid;
        let corners = [[x0, y0], [x1, y0], [x0, y1], [x1, y1]].map(|p| vector::apply(t, p));
        let bounds = corners
            .map(|[x, y]| [x, y, x, y])
            .into_iter()
            .reduce(|a, b| [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])]);
        PathProgram {
            stops,
            bounds: bounds.expect("four corners"),
        }
    }
}
