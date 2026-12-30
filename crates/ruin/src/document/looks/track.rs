//! How a control the app draws in its own world moves: along a line, about a hinge, or over a flat pad. It turns the
//! ray an app points with into the control's fraction, for [`Document::point_on`](super::Document::point_on).

/// How many places along a track are looked at before the nearest is refined.
const STEPS: usize = 64;

/// The path a control's handle takes, in the app's own units and axes, at 0 when the control is at its lowest and 1 at
/// its highest.
///
/// ```
/// use ruin::document::ControlTrack;
///
/// // A lever hinged at the origin, whose knob swings 90 degrees from pointing along x to pointing along y.
/// let lever = ControlTrack::Arc { pivot: [0.0; 3], axis: [0.0, 0.0, 1.0], start: [10.0, 0.0, 0.0], degrees: 90.0 };
/// // Seen from above, the pointer over the middle of the swing.
/// let (at, _) = lever.at([7.07, 7.07, 50.0], [0.0, 0.0, -1.0], (0.0, 0.0));
/// assert!((at - 0.5).abs() < 0.001);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub enum ControlTrack {
    /// Straight from one point to another: a fader.
    Line { from: [f64; 3], to: [f64; 3] },
    /// About a hinge: a lever, a dial. `start` goes from `pivot` to the handle at 0, and it turns `degrees` about
    /// `axis` to where it is at 1, the way `start` turns toward `axis` × `start`; negative turns the other way.
    Arc {
        pivot: [f64; 3],
        axis: [f64; 3],
        start: [f64; 3],
        degrees: f64,
    },
    /// Over a flat face: a pad, a joystick, a button's or a screen's face. `corner` is its top left, and `across` and
    /// `down` its edges from there.
    Pad {
        corner: [f64; 3],
        across: [f64; 3],
        down: [f64; 3],
    },
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// `a + b * s`.
fn add(a: [f64; 3], b: [f64; 3], s: f64) -> [f64; 3] {
    [a[0] + b[0] * s, a[1] + b[1] * s, a[2] + b[2] * s]
}

/// `v` at length 1; `None` when it has none.
fn unit(v: [f64; 3]) -> Option<[f64; 3]> {
    let len = dot(v, v).sqrt();
    (len > 0.0 && len.is_finite()).then(|| v.map(|c| c / len))
}

/// How far off a ray from `origin` along unit `dir` a point is seen, as the tangent of the angle: what's seen under a
/// pointer is what's nearest it by this. Infinite behind the ray's start.
fn off(origin: [f64; 3], dir: [f64; 3], point: [f64; 3]) -> f64 {
    let to = add(point, origin, -1.0);
    let ahead = dot(to, dir);
    if ahead <= 0.0 {
        return f64::INFINITY;
    }
    let side = add(to, dir, -ahead);
    dot(side, side).sqrt() / ahead
}

impl ControlTrack {
    /// Where the handle is at fraction `at`: `(across, down)`, of which only a pad uses the second.
    pub fn point(&self, at: (f32, f32)) -> [f64; 3] {
        let (x, y) = (f64::from(at.0), f64::from(at.1));
        match *self {
            ControlTrack::Line { from, to } => add(from, add(to, from, -1.0), x),
            ControlTrack::Arc {
                pivot,
                axis,
                start,
                degrees,
            } => {
                let Some(k) = unit(axis) else {
                    return add(pivot, start, 1.0);
                };
                let (sin, cos) = (degrees.to_radians() * x).sin_cos();
                // Rodrigues' rotation of `start` about the axis.
                let turned = add(
                    add(start.map(|c| c * cos), cross(k, start), sin),
                    k,
                    dot(k, start) * (1.0 - cos),
                );
                add(pivot, turned, 1.0)
            }
            ControlTrack::Pad { corner, across, down } => add(add(corner, across, x), down, y),
        }
    }

    /// The fraction, `(across, down)`, a ray from `origin` along `dir` points at: the place on the track seen
    /// nearest the ray, so a drag past an end stays at it, and one that strays off the control still moves it. `now`
    /// is where the control is: a track seen edge on is under the ray twice, and it stays on the side it's on. It's
    /// also the answer when the ray can't say (it's along a pad, or everything is behind it).
    ///
    /// The second is 0.5 but for a pad.
    pub fn at(&self, origin: [f64; 3], dir: [f64; 3], now: (f32, f32)) -> (f32, f32) {
        let Some(dir) = unit(dir) else { return now };
        if let ControlTrack::Pad { corner, across, down } = *self {
            let normal = cross(across, down);
            let toward = dot(normal, dir);
            let far = dot(normal, add(corner, origin, -1.0)) / toward;
            if !(far.is_finite() && far > 0.0) {
                return now;
            }
            let on = add(add(origin, dir, far), corner, -1.0);
            // The edges needn't be square: each fraction is measured square to the other edge.
            let share = |edge: [f64; 3], other: [f64; 3]| {
                let square = cross(other, normal);
                (dot(on, square) / dot(edge, square)).clamp(0.0, 1.0) as f32
            };
            let (x, y) = (share(across, down), share(down, across));
            return if x.is_finite() && y.is_finite() { (x, y) } else { now };
        }
        let seen = |t: f64| off(origin, dir, self.point((t as f32, 0.5)));
        let step = 1.0 / STEPS as f64;
        let mut looked = [0.0; STEPS + 1];
        for (i, v) in looked.iter_mut().enumerate() {
            *v = seen(i as f64 * step);
        }
        let ahead = looked.iter().copied().filter(|v| v.is_finite());
        let (least, most) = ahead.fold((f64::INFINITY, 0.0f64), |(a, b), v| (a.min(v), b.max(v)));
        if !least.is_finite() {
            return now;
        }
        // Each place nearer than those beside it, refined, and of those as near as the nearest, the one by `now`.
        let near = least + 0.02 * (most - least);
        let mut best: Option<f64> = None;
        for i in 0..=STEPS {
            let v = looked[i];
            let beside = |j: Option<usize>| j.and_then(|j| looked.get(j)).is_none_or(|&w| v <= w);
            if v > near || !beside(i.checked_sub(1)) || !beside(Some(i + 1)) {
                continue;
            }
            let (mut a, mut b) = ((i as f64 - 1.0).max(0.0) * step, ((i + 1) as f64 * step).min(1.0));
            for _ in 0..40 {
                let (l, r) = (a + (b - a) / 3.0, b - (b - a) / 3.0);
                if seen(l) <= seen(r) { b = r } else { a = l }
            }
            let t = 0.5 * (a + b);
            let gap = |t: f64| (t - f64::from(now.0)).abs();
            if best.is_none_or(|b| gap(t) < gap(b)) {
                best = Some(t);
            }
        }
        (best.map_or(now.0, |t| t as f32), 0.5)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 0.001
    }

    #[test]
    fn a_line_is_read_from_any_side_and_held_at_its_ends() {
        let t = ControlTrack::Line {
            from: [0.0, 0.0, 0.0],
            to: [100.0, 0.0, 0.0],
        };
        let from = |x: f64, y: f64| [x, y, 200.0];
        assert!(close(t.at(from(25.0, 0.0), [0.0, 0.0, -1.0], (0.0, 0.5)).0, 0.25));
        // Off to the side of it, past its end, and at an angle.
        assert!(close(t.at(from(25.0, 40.0), [0.0, 0.0, -1.0], (0.0, 0.5)).0, 0.25));
        assert!(close(t.at(from(500.0, 0.0), [0.0, 0.0, -1.0], (0.0, 0.5)).0, 1.0));
        assert!(close(t.at([75.0, -300.0, 300.0], [0.0, 1.0, -1.0], (0.0, 0.5)).0, 0.75));
        // Looking away from it says nothing.
        assert_eq!(t.at(from(25.0, 0.0), [0.0, 0.0, 1.0], (0.4, 0.5)), (0.4, 0.5));
        assert_eq!(t.at(from(25.0, 0.0), [0.0; 3], (0.4, 0.5)), (0.4, 0.5));
    }

    #[test]
    fn an_arc_seen_edge_on_stays_on_the_side_it_is_on() {
        // Half a turn from +x over the top to -x, seen along x: 0.25 and 0.75 are the same height.
        let t = ControlTrack::Arc {
            pivot: [0.0; 3],
            axis: [0.0, 0.0, 1.0],
            start: [10.0, 0.0, 0.0],
            degrees: 180.0,
        };
        let h = 10.0 * std::f64::consts::FRAC_1_SQRT_2;
        let look = |now: f32| t.at([10_000.0, h, 0.0], [-1.0, 0.0, 0.0], (now, 0.5)).0;
        assert!((look(0.1) - 0.25).abs() < 0.01, "{}", look(0.1));
        assert!((look(0.9) - 0.75).abs() < 0.01, "{}", look(0.9));
    }

    #[test]
    fn an_arc_turns_the_other_way_for_negative_degrees() {
        let t = ControlTrack::Arc {
            pivot: [5.0, 5.0, 0.0],
            axis: [0.0, 0.0, 2.0],
            start: [10.0, 0.0, 0.0],
            degrees: -90.0,
        };
        let [x, y, z] = t.point((1.0, 0.5));
        assert!((x - 5.0).abs() < 1e-9 && (y + 5.0).abs() < 1e-9 && z == 0.0);
        // The ray through each place on it reads that place back.
        for i in 0..=10 {
            let at = i as f32 / 10.0;
            let [x, y, _] = t.point((at, 0.5));
            assert!(close(t.at([x, y, 90.0], [0.0, 0.0, -1.0], (0.0, 0.5)).0, at), "{at}");
        }
    }

    #[test]
    fn a_pad_is_read_across_and_down_even_when_it_is_skewed() {
        let t = ControlTrack::Pad {
            corner: [0.0, 10.0, 0.0],
            across: [20.0, 0.0, 0.0],
            down: [5.0, -10.0, 0.0],
        };
        for at in [(0.0, 0.0), (0.3, 0.8), (1.0, 1.0)] {
            let [x, y, _] = t.point(at);
            let got = t.at([x, y, 30.0], [0.0, 0.0, -1.0], (0.5, 0.5));
            assert!(close(got.0, at.0) && close(got.1, at.1), "{got:?} for {at:?}");
        }
        // Along it, the ray never lands.
        assert_eq!(t.at([-50.0, 5.0, 0.0], [1.0, 0.0, 0.0], (0.5, 0.2)), (0.5, 0.2));
    }
}
