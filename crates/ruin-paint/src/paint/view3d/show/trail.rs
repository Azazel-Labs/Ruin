//! Where something has been.

use std::collections::VecDeque;

use super::super::math::{distance, mix};
use super::super::{Draw3d, LineCap, Stroke, Transform, Vec3};
use super::{ColorScale, thin};

/// Where something has been, and when ([`Draw3d::trail`]): add where it is each frame, and what's older than it keeps
/// goes. [`Trail::at`] is where it was at any time since, for a ghost of it there.
///
/// ```
/// # extern crate ruin_paint as ruin;
/// use ruin::paint::view3d::{Camera, Transform, View3d, show::{ColorScale, Trail}};
///
/// let mut trail = Trail::new(3.0);
/// // Each frame: now, and where it is.
/// for i in 0..60 {
///     let now = i as f32 / 20.0;
///     trail.add(now, Transform::translate([now * now, 0.0, 0.0]));
/// }
/// let mut view = View3d::new(Camera::orbit([4.0, 0.0, 0.0], 0.0, 30.0, 12.0));
/// view.record(|d| {
///     d.trail(&trail, 3.0, &ColorScale::lines([0.0, 6.0]));
///     // Where it was each half second.
///     for t in trail.times(0.5) {
///         let was = trail.at(t).unwrap();
///         d.sphere(was.translate, ruin::paint::view3d::World(0.1));
///     }
/// });
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct Trail {
    been: VecDeque<(f32, Transform)>,
    /// How many seconds of it are kept.
    pub keep: f32,
}

/// How many colors and how many fades a trail is cut into.
const SHADES: [f32; 2] = [24.0, 10.0];

impl Trail {
    /// A trail that keeps the last `seconds`.
    pub fn new(seconds: f32) -> Trail {
        Trail {
            been: VecDeque::new(),
            keep: seconds,
        }
    }

    /// Adds that it was at `place` at `time`, in seconds, and forgets what's older than it keeps. A time before the last one,
    /// as when a replay is wound back, forgets all that came after it.
    pub fn add(&mut self, time: f32, place: Transform) {
        if !time.is_finite() || !place.valid() {
            return;
        }
        while self.been.back().is_some_and(|(t, _)| *t >= time) {
            self.been.pop_back();
        }
        self.been.push_back((time, place));
        // One older than that is kept, so that the trail reaches as far as it should.
        while self.been.len() > 2 && self.been[1].0 <= time - self.keep {
            self.been.pop_front();
        }
    }

    /// Forgets where it's been.
    pub fn clear(&mut self) {
        self.been.clear();
    }

    /// The first and the last time it has, or `None` with nothing added.
    pub fn span(&self) -> Option<[f32; 2]> {
        Some([self.been.front()?.0, self.been.back()?.0])
    }

    /// Where it was at `time`, between the places added either side; at its ends for a time before or after them.
    pub fn at(&self, time: f32) -> Option<Transform> {
        let i = self.been.partition_point(|(t, _)| *t < time);
        let Some(&(t1, b)) = self.been.get(i) else {
            return self.been.back().map(|p| p.1);
        };
        let Some(&(t0, a)) = i.checked_sub(1).and_then(|i| self.been.get(i)) else {
            return Some(b);
        };
        let k = (time - t0) / (t1 - t0);
        // The two quaternions of a turn: the nearer one.
        let near: f32 = (0..4).map(|i| a.rotate[i] * b.rotate[i]).sum();
        let to = if near < 0.0 { b.rotate.map(|v| -v) } else { b.rotate };
        Some(Transform {
            translate: mix(a.translate, b.translate, k),
            rotate: [0, 1, 2, 3].map(|i| a.rotate[i] + (to[i] - a.rotate[i]) * k),
            scale: mix(a.scale, b.scale, k),
        })
    }

    /// The times it has that are whole numbers of `every` seconds, oldest first: marks or ghosts there stay where they are as
    /// the trail grows.
    pub fn times(&self, every: f32) -> Vec<f32> {
        let Some([from, to]) = self.span().filter(|_| every > 0.0) else {
            return Vec::new();
        };
        let (a, b) = ((from / every).ceil() as i64, (to / every).floor() as i64);
        (a..=b.min(a.saturating_add(9_999))).map(|i| i as f32 * every).collect()
    }
}

impl Draw3d<'_> {
    /// Where something has been, `width` pixels wide, in the color `scale` has for how fast it went, in scene units a second,
    /// and fading out toward the oldest.
    pub fn trail(&mut self, trail: &Trail, width: f32, scale: &ColorScale) -> &mut Self {
        let Some([from, to]) = trail.span() else { return self };
        // Runs that look the same are one line.
        let mut runs: Vec<([i32; 2], Vec<Vec3>)> = Vec::new();
        for (a, b) in trail.been.iter().zip(trail.been.iter().skip(1)) {
            let (p, q) = (a.1.translate, b.1.translate);
            let speed = distance(p, q) / (b.0 - a.0);
            let age = (b.0 - from) / (to - from).max(1e-6);
            let shade = [scale.share(speed) * SHADES[0], age * SHADES[1]].map(|s| s.round() as i32);
            match runs.last_mut() {
                Some((s, points)) if *s == shade => points.push(q),
                _ => runs.push((shade, vec![p, q])),
            }
        }
        self.apart(|d| {
            for ([speed, age], points) in runs {
                let color = scale.ramp.at(speed as f32 / SHADES[0]);
                let color = thin(color, 0.1 + 0.9 * age as f32 / SHADES[1]);
                // Flat ends, so that one's end doesn't show through the next's start.
                d.stroke(Stroke::px(width).color(color).cap(LineCap::Butt));
                d.polyline(&points);
            }
        })
    }
}
