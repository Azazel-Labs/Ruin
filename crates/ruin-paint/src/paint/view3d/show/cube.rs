//! The cube in a view's corner that shows which way the camera looks, and turns it.

use super::super::math::{add, dot, scale};
use super::super::render3d::Frame3d;
use super::super::{Camera, Color, Draw3d, Orbit, Rect, Stroke, Vec3, View3d, World};
use crate::paint::vector::Point;

/// One of the 26 ways a [`ViewCube`] can be looked at: a face, an edge or a corner.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CubeSide([i8; 3]);

impl CubeSide {
    /// From +x, looking at what's to the right.
    pub const RIGHT: CubeSide = CubeSide([1, 0, 0]);
    pub const LEFT: CubeSide = CubeSide([-1, 0, 0]);
    /// From straight above.
    pub const TOP: CubeSide = CubeSide([0, 1, 0]);
    pub const BOTTOM: CubeSide = CubeSide([0, -1, 0]);
    /// From +z, as an unturned camera looks.
    pub const FRONT: CubeSide = CubeSide([0, 0, 1]);
    pub const BACK: CubeSide = CubeSide([0, 0, -1]);

    /// The side the way `way` goes, each of x, y and z taken as less than, equal to or more than 0; `None` for all 0.
    pub fn new(way: Vec3) -> Option<CubeSide> {
        let sign = way.map(|v| if v > 0.0 { 1 } else { -i8::from(v < 0.0) });
        (sign != [0; 3]).then_some(CubeSide(sign))
    }

    /// The way to it from the cube's middle: 1, 0 or -1 along each axis.
    pub fn way(self) -> Vec3 {
        self.0.map(f32::from)
    }

    /// The `yaw_deg` and `pitch_deg` of an [`Orbit`] that looks at it straight on. From above and below it's turned as `now`
    /// is, to the nearest quarter.
    pub fn angles(self, now: &Orbit) -> [f32; 2] {
        let [x, y, z] = self.way();
        let flat = x.hypot(z);
        let yaw = if flat == 0.0 {
            (now.yaw_deg / 90.0).round() * 90.0
        } else {
            x.atan2(z).to_degrees()
        };
        [yaw, y.atan2(flat).to_degrees()]
    }
}

/// How much of a face's side its edges and corners take each end.
const RIM: f32 = 0.24;

/// Which way a camera looks, as a cube to put in a corner of its view: a small view of its own, whose camera is
/// [`ViewCube::camera`], drawn with [`Draw3d::view_cube`]. A click on [`ViewCube::side`] looks from there
/// ([`Orbit::look_from`]). If a drag on the cube turns the view as well, through `Document::orbit3d` on the cube's
/// element with the view's orbit, set the cube's camera after that call, which gives the element the view's.
///
/// ```
/// # extern crate ruin_paint as ruin;
/// use ruin::layout::Rect;
/// use ruin::paint::view3d::{Orbit, View3d, show::{CubeSide, ViewCube}};
///
/// let mut look = Orbit::new([0.0; 3], 0.0, 0.0, 12.0);
/// let cube = ViewCube::new(&look.camera());
/// let mut corner = View3d::new(cube.camera());
/// // Where its element is, and where the pointer is.
/// let area = Rect { x: 0.0, y: 0.0, w: 96.0, h: 96.0 };
/// let over = cube.side(area, [48.0, 48.0]);
/// assert_eq!(over, Some(CubeSide::FRONT));
/// corner.record(|d| {
///     d.view_cube(over);
/// });
/// // On a click, and then each frame until it's there.
/// let to = CubeSide::TOP;
/// while look.look_from(to, 1.0 / 60.0).changed() {}
/// assert_eq!(look.pitch_deg, 90.0);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ViewCube {
    camera: Camera,
}

impl ViewCube {
    /// The cube as `camera` would see it.
    pub fn new(camera: &Camera) -> ViewCube {
        let [_, up, forward] = Frame3d::axes(camera).unwrap_or([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, -1.0]]);
        ViewCube {
            // Far enough that its corners stay in the view whichever way it's turned.
            camera: Camera::look_at(scale(forward, -7.2), [0.0; 3]).up(up).fov_deg(30.0),
        }
    }

    /// The camera its own view is drawn with.
    pub fn camera(&self) -> Camera {
        self.camera
    }

    /// The side at point `at` in its view, whose content box is `content`.
    pub fn side(&self, content: Rect, at: Point) -> Option<CubeSide> {
        let [from, way] = View3d::new(self.camera).ray(content, at)?;
        // Into the box, on the last of the three sides it passes.
        let (mut near, mut far) = (f32::NEG_INFINITY, f32::INFINITY);
        for k in 0..3 {
            if way[k] == 0.0 {
                if from[k].abs() > 1.0 {
                    return None;
                }
                continue;
            }
            let [a, b] = [-1.0, 1.0].map(|s| (s - from[k]) / way[k]);
            near = near.max(a.min(b));
            far = far.min(a.max(b));
        }
        if near > far || !near.is_finite() {
            return None;
        }
        let on = add(from, scale(way, near));
        CubeSide::new(on.map(|v| if v.abs() > 1.0 - 2.0 * RIM { v } else { 0.0 }))
    }
}

/// Each face: the way it is, the way its name runs and the way that stands.
const FACES: [(CubeSide, &str, Vec3, Vec3); 6] = [
    (CubeSide::RIGHT, "Right", [0.0, 0.0, -1.0], [0.0, 1.0, 0.0]),
    (CubeSide::LEFT, "Left", [0.0, 0.0, 1.0], [0.0, 1.0, 0.0]),
    (CubeSide::TOP, "Top", [1.0, 0.0, 0.0], [0.0, 0.0, -1.0]),
    (CubeSide::BOTTOM, "Bottom", [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
    (CubeSide::FRONT, "Front", [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
    (CubeSide::BACK, "Back", [-1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
];

impl Draw3d<'_> {
    /// The cube of a [`ViewCube`]'s own view, in the fill (a dark gray with none), its edges and its sides' names in the
    /// stroke's color, with the side `hot` lit: the one under the pointer. The names take a view that's drawn with a font.
    pub fn view_cube(&mut self, hot: Option<CubeSide>) -> &mut Self {
        let plain = Color::rgba(0.2, 0.23, 0.28, 1.0);
        let line = self.stroke.unwrap_or(Stroke::px(1.0)).color;
        let light = Color::rgba(1.0, 0.82, 0.25, 0.85);
        self.apart(|d| {
            d.fill(d.fill.unwrap_or(plain).with_alpha(1.0));
            d.stroke(Stroke::px(1.2).color(line.with_alpha(0.55 * line.a)));
            d.block([0.0; 3], [2.0; 3]);
            for (face, name, across, up) in FACES {
                // A hair off the face, so that it's in front of it.
                let out = scale(face.way(), 1.004);
                if let Some(hot) = hot
                    && dot(hot.way(), face.way()) > 0.0
                {
                    let ends = |way: Vec3| match dot(hot.way(), way) {
                        s if s > 0.0 => [1.0 - 2.0 * RIM, 1.0],
                        s if s < 0.0 => [-1.0, 2.0 * RIM - 1.0],
                        _ => [2.0 * RIM - 1.0, 1.0 - 2.0 * RIM],
                    };
                    let ([l, r], [b, t]) = (ends(across), ends(up));
                    let at = |x: f32, y: f32| add(out, add(scale(across, x), scale(up, y)));
                    d.no_stroke().fill(light);
                    d.polygon(&[at(l, b), at(r, b), at(r, t), at(l, t)]);
                }
                let lit = hot == Some(face);
                d.no_stroke()
                    .fill(if lit { Color::rgba(0.08, 0.09, 0.11, 1.0) } else { line });
                let at = add(scale(face.way(), 1.008), scale(up, -0.19));
                d.text(at, name, World(0.52)).along(across, up);
            }
        })
    }
}
