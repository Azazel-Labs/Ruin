//! A camera that a drag turns round a point, as in a level editor or a model viewer ([`Orbit`]).

use ruin_css::Change;

use super::math::along;
use super::render3d::Frame3d;
use super::show::CubeSide;
use super::{Camera, Vec3};

/// A camera turned round `target` by hand: [`Orbit::camera`] is what it sees now, and [`Orbit::turn`], [`Orbit::pan`]
/// and [`Orbit::zoom`] move it by how far a pointer moved. `Document::orbit3d` does all of it in a page's view, by
/// mouse, touch and keys. Its fields can be set at any time: `yaw_deg` and `pitch_deg` to look from a side, `target` and
/// `distance` to go to something.
///
/// ```
/// # extern crate ruin_paint as ruin;
/// use ruin::paint::view3d::Orbit;
///
/// let mut look = Orbit::new([0.0, 1.0, 0.0], 30.0, 25.0, 12.0);
/// look.turn([40.0, 0.0]);
/// assert_eq!(look.yaw_deg, 18.0);
/// // From above, without perspective, as big on the screen as it was.
/// (look.yaw_deg, look.pitch_deg, look.flat) = (0.0, 90.0, true);
/// let camera = look.camera();
/// # assert!(camera.valid() && camera.height.is_some());
/// ```
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Orbit {
    /// What it looks at, and turns round.
    pub target: Vec3,
    /// How far round the target it is: 0 looks along -z, 90 from +x ([`Camera::orbit`]).
    pub yaw_deg: f32,
    /// How far above the target it is: 90 looks straight down.
    pub pitch_deg: f32,
    /// How far from the target it is, in scene units.
    pub distance: f32,
    /// Degrees from the top of the view to its bottom ([`Camera::fov_deg`]).
    pub fov_deg: f32,
    /// Whether it has no perspective ([`Camera::orthographic`]). What's at the target stays as big.
    pub flat: bool,
    /// The least and the most `pitch_deg` that turning goes to: -90 and 90 unless set.
    pub pitches: [f32; 2],
    /// The least and the most `distance` that zooming goes to: any unless set.
    pub distances: [f32; 2],
    /// Degrees it turns for each pixel dragged: 0.3 unless set.
    pub speed: f32,
}

impl Orbit {
    /// A camera `distance` from `target`, `yaw_deg` degrees round it and `pitch_deg` above it, as [`Camera::orbit`] has
    /// them, seeing 45 degrees from top to bottom.
    pub fn new(target: Vec3, yaw_deg: f32, pitch_deg: f32, distance: f32) -> Orbit {
        Orbit {
            target,
            yaw_deg,
            pitch_deg,
            distance,
            fov_deg: 45.0,
            flat: false,
            pitches: [-90.0, 90.0],
            distances: [1e-3, 1e6],
            speed: 0.3,
        }
    }

    /// The camera seeing `fov_deg` degrees from the top of the view to its bottom.
    pub fn fov_deg(self, fov_deg: f32) -> Orbit {
        Orbit { fov_deg, ..self }
    }

    /// The camera held between `least` and `most` degrees above the target: `(3.0, 88.0)` stays above the ground.
    pub fn pitches(self, least: f32, most: f32) -> Orbit {
        Orbit {
            pitches: [least, most],
            ..self
        }
    }

    /// The camera held between `least` and `most` scene units from the target.
    pub fn distances(self, least: f32, most: f32) -> Orbit {
        Orbit {
            distances: [least, most],
            ..self
        }
    }

    /// What it sees now.
    pub fn camera(&self) -> Camera {
        let mut c = Camera::orbit(self.target, self.yaw_deg, self.pitch_deg, self.distance).fov_deg(self.fov_deg);
        // From straight above or below, the top of the view is where the camera was turned from.
        if self.pitch_deg.abs() > 89.0 {
            let (s, c0) = self.yaw_deg.to_radians().sin_cos();
            let k = -self.pitch_deg.signum();
            c = c.up([s * k, 0.0, c0 * k]);
        }
        if self.flat { c.orthographic(self.high()) } else { c }
    }

    /// How many scene units high the view is at the target.
    fn high(&self) -> f32 {
        2.0 * self.distance * (self.fov_deg.to_radians() / 2.0).tan()
    }

    /// Scene units a pixel is at the target, in a view `height` pixels high.
    fn unit(&self, height: f32) -> f32 {
        self.high() / height.max(1.0)
    }

    /// The camera's right and up.
    fn axes(&self) -> [Vec3; 2] {
        let [right, up, _] = Frame3d::axes(&self.camera()).unwrap_or([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0; 3]]);
        [right, up]
    }

    /// Changes it by `f`, taken back if that leaves it nowhere.
    fn by(&mut self, f: impl FnOnce(&mut Orbit)) -> Change {
        let mut to = self.clone();
        f(&mut to);
        if !to.camera().valid() || to == *self {
            return Change::Unchanged;
        }
        *self = to;
        Change::Changed
    }

    /// Turns it as a drag by `by` pixels (right and down) does: what's under the pointer goes with it.
    pub fn turn(&mut self, by: [f32; 2]) -> Change {
        self.by(|o| {
            o.yaw_deg = (o.yaw_deg - by[0] * o.speed) % 360.0;
            o.pitch_deg = held(o.pitch_deg + by[1] * o.speed, o.pitches);
        })
    }

    /// Moves it across what it looks at as a drag by `by` pixels does, in a view `height` pixels high: what's at the
    /// target's depth stays under the pointer.
    pub fn pan(&mut self, by: [f32; 2], height: f32) -> Change {
        let ([right, up], u) = (self.axes(), self.unit(height));
        self.by(|o| o.target = along(along(o.target, right, -by[0] * u), up, by[1] * u))
    }

    /// Goes `times` nearer (less than 1 goes farther), toward what's `at` pixels right of the middle of a view
    /// `height` pixels high and down from it: that stays where it is on the screen. `[0.0, 0.0]` goes straight on.
    pub fn zoom(&mut self, times: f32, at: [f32; 2], height: f32) -> Change {
        if !(times > 0.0 && times.is_finite()) {
            return Change::Unchanged;
        }
        let ([right, up], u) = (self.axes(), self.unit(height));
        self.by(|o| {
            let was = o.distance;
            o.distance = held(was / times, o.distances);
            // The point under the pointer is as many pixels from the middle after as before.
            let k = u * (1.0 - o.distance / was);
            o.target = along(along(o.target, right, at[0] * k), up, -at[1] * k);
        })
    }

    /// Turns it toward looking straight at `side` of a [`ViewCube`](super::show::ViewCube), as far as it gets in `seconds`:
    /// quickly at first and slower as it comes there, in about a third of a second. Called each frame after a click on the
    /// cube until it answers that nothing changed, when it's there. A `seconds` of `f32::INFINITY` goes at once.
    pub fn look_from(&mut self, side: CubeSide, seconds: f32) -> Change {
        let [yaw, pitch] = side.angles(self);
        let share = 1.0 - (-14.0 * seconds.max(0.0)).exp();
        self.by(|o| {
            let pitch = held(pitch, o.pitches);
            // The short way round.
            let left = (yaw - o.yaw_deg + 180.0).rem_euclid(360.0) - 180.0;
            let up = pitch - o.pitch_deg;
            if left.hypot(up) < 1e-3 {
                // There, but for rounding.
            } else if left.hypot(up) * (1.0 - share) < 0.05 {
                (o.yaw_deg, o.pitch_deg) = (o.yaw_deg + left, pitch);
            } else {
                o.yaw_deg += left * share;
                o.pitch_deg += up * share;
            }
        })
    }
}

/// `v` between the two of `limits`, whichever way round they are.
fn held(v: f32, [a, b]: [f32; 2]) -> f32 {
    v.max(a.min(b)).min(a.max(b))
}
