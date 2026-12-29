//! The ground under a scene.

use super::super::gizmo::GizmoColors;
use super::super::{Color, Draw3d, Stroke, Vec3};
use super::{faint, thin};

/// Lines on the ground that fade out with distance ([`Draw3d::ground`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ground {
    /// What's in the middle of what's seen of it: its lines stay where they are in the scene as this moves. They lie at its
    /// height.
    pub around: Vec3,
    /// How far apart its lines are. Every tenth is stronger.
    pub step: f32,
    /// How strong the lines between those are, from 0 to 1.
    pub minor: f32,
}

/// How many lines out from the middle are drawn, and how many pieces each is cut into to fade.
const OUT: i64 = 16;
const PIECES: i64 = 8;

impl Ground {
    /// The ground round `around` with lines `step` apart.
    pub fn new(around: Vec3, step: f32) -> Ground {
        Ground {
            around,
            step,
            minor: 0.5,
        }
    }

    /// The ground as it's best seen from `distance` away: its lines 1, 10 or 100 apart (or 0.1, or whatever power of ten),
    /// the closer ones fading as the camera goes away, so that it never fills with lines or jumps.
    pub fn seen_from(around: Vec3, distance: f32) -> Ground {
        let far = distance.clamp(1e-4, 1e7);
        let power = (far / 8.0).log10();
        Ground {
            around,
            step: 10f32.powf(power.floor()),
            minor: 0.5 * (1.0 - (power - power.floor())),
        }
    }
}

impl Draw3d<'_> {
    /// The ground, in the stroke, with the lines through the scene's middle in the colors of their axes: red along x, blue
    /// along z.
    ///
    /// ```
    /// # extern crate ruin_paint as ruin;
    /// use ruin::paint::view3d::{Color, Orbit, Stroke, View3d, show::Ground};
    ///
    /// let look = Orbit::new([0.0; 3], 30.0, 25.0, 12.0);
    /// let mut view = View3d::new(look.camera());
    /// view.record(|d| {
    ///     d.stroke(Stroke::px(1.0).color(Color::from_hex(0xb7c4d8).with_alpha(0.4)));
    ///     d.ground(&Ground::seen_from(look.target, look.distance));
    /// });
    /// ```
    pub fn ground(&mut self, ground: &Ground) -> &mut Self {
        let ok = ground.step > 0.0 && ground.around.iter().chain([&ground.step]).all(|v| v.is_finite());
        if !ok {
            return self;
        }
        let line = self.line().hidden(0.0);
        self.apart(|d| {
            d.no_fill();
            d.lines(ground, ground.step, faint(line, ground.minor.clamp(0.0, 1.0)), Some(10));
            d.lines(ground, ground.step * 10.0, line, None);
        })
    }

    /// Lines each `step`, but each `skip`th and those through the scene's middle, fading out from round `ground`'s middle.
    fn lines(&mut self, ground: &Ground, step: f32, line: Stroke, skip: Option<i64>) {
        let [x, y, z] = ground.around;
        // Which lines are nearest: they're drawn from there out, so they stay put as the middle moves.
        // Past a million million steps they're all in one place, and as many as an `i64` holds leave no room to count on from.
        let near = [x, z].map(|v| (v / step).round().clamp(-1e12, 1e12) as i64);
        let far = (OUT as f32 + 0.5) * step;
        let axes = GizmoColors::default().axes;
        for (along, across) in [(0, 1), (1, 0)] {
            for i in near[across] - OUT..=near[across] + OUT {
                let middle = i == 0;
                if skip.is_some_and(|n| i % n == 0) {
                    continue;
                }
                let color = if middle {
                    thin(axes[along * 2], line.color.a.sqrt())
                } else {
                    line.color
                };
                self.line_out(ground, step, near, far, [along as i64, i], line.color(color), y);
            }
        }
    }

    #[expect(clippy::too_many_arguments, reason = "one line of the two loops above")]
    fn line_out(
        &mut self,
        ground: &Ground,
        step: f32,
        near: [i64; 2],
        far: f32,
        [along, i]: [i64; 2],
        line: Stroke,
        y: f32,
    ) {
        let along = along as usize;
        let piece = OUT * 2 / PIECES;
        let middle = [ground.around[0], ground.around[2]];
        let at = |k: i64| {
            let mut p = [0.0; 2];
            p[along] = k as f32 * step;
            p[1 - along] = i as f32 * step;
            p
        };
        for k in 0..PIECES {
            let from = near[along] - OUT + k * piece;
            let (a, b) = (at(from), at(from + piece));
            let mid = [(a[0] + b[0]) / 2.0 - middle[0], (a[1] + b[1]) / 2.0 - middle[1]];
            let share = 1.0 - mid[0].hypot(mid[1]) / far;
            let color: Color = thin(line.color, share.max(0.0));
            if color.a >= 0.012 {
                self.stroke(line.color(color)).segment([a[0], y, a[1]], [b[0], y, b[1]]);
            }
        }
    }
}
