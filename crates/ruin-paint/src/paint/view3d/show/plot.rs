//! A value over time, beside what has it.

use super::super::math::{add, along, scale};
use super::super::render3d::Frame3d;
use super::super::{Camera, Color, Draw3d, Stroke, Vec3};
use super::{EDGE, faint};

/// A small graph that floats in a scene ([`Draw3d::plot`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plot<'a> {
    /// The values, oldest first.
    pub values: &'a [f32],
    /// The amounts at its bottom and its top.
    pub between: [f32; 2],
    /// How wide and how high it is, in scene units.
    pub size: [f32; 2],
}

impl<'a> Plot<'a> {
    /// `values`, oldest first, on a graph from their least to their most, `size` scene units wide and high.
    pub fn new(values: &'a [f32], size: [f32; 2]) -> Plot<'a> {
        let [a, b] = [f32::min as fn(f32, f32) -> f32, f32::max].map(|f| {
            values
                .iter()
                .copied()
                .filter(|v| v.is_finite())
                .reduce(f)
                .unwrap_or(0.0)
        });
        Plot {
            values,
            between: if a < b { [a, b] } else { [a - 1.0, a + 1.0] },
            size,
        }
    }

    /// The graph from `least` at its bottom to `most` at its top.
    pub fn between(self, least: f32, most: f32) -> Plot<'a> {
        Plot {
            between: [least, most],
            ..self
        }
    }
}

impl Draw3d<'_> {
    /// `plot` with the middle of its bottom at `at`, facing `camera`: the line in the stroke on a dark panel, with a dot at
    /// the last value and a line at 0 when that's on it. Above what has the value, it goes where that goes.
    pub fn plot(&mut self, at: Vec3, plot: &Plot<'_>, camera: &Camera) -> &mut Self {
        let Some([right, up, _]) = Frame3d::axes(camera) else {
            return self;
        };
        let [w, h] = plot.size;
        let [lo, hi] = plot.between;
        let fine = [w, h, lo, hi, 1.0 / (hi - lo)].iter().all(|v| v.is_finite()) && w > 0.0 && h > 0.0;
        if !fine {
            return self;
        }
        let on = |x: f32, y: f32| add(along(at, right, (x - 0.5) * w), scale(up, y * h));
        let line = self.line();
        self.apart(|d| {
            let edge = Stroke::px(1.0).color(Color::WHITE.with_alpha(0.25));
            d.fill(d.fill.unwrap_or(EDGE.with_alpha(0.72))).stroke(edge);
            d.polygon(&[on(0.0, 0.0), on(1.0, 0.0), on(1.0, 1.0), on(0.0, 1.0)]);
            d.no_fill();
            // Clear of the panel's edges.
            let [px, py] = [0.05, 0.1];
            let up_it = |v: f32| py + (1.0 - 2.0 * py) * ((v - lo) / (hi - lo)).clamp(0.0, 1.0);
            if lo < 0.0 && hi > 0.0 {
                d.stroke(faint(line, 0.35));
                d.segment(on(px, up_it(0.0)), on(1.0 - px, up_it(0.0)));
            }
            let last = plot.values.len().saturating_sub(1).max(1) as f32;
            let place = |i: usize, v: f32| on(px + (1.0 - 2.0 * px) * i as f32 / last, up_it(v));
            d.stroke(line);
            // A value that isn't a number leaves a gap.
            let mut from = 0;
            for run in plot.values.split(|v| !v.is_finite()) {
                let points: Vec<Vec3> = run.iter().enumerate().map(|(i, v)| place(from + i, *v)).collect();
                if points.len() > 1 {
                    d.polyline(&points);
                }
                from += run.len() + 1;
            }
            if let Some(v) = plot.values.last().filter(|v| v.is_finite()) {
                d.dot(place(plot.values.len() - 1, *v), 3.5, line.color);
            }
        })
    }
}
