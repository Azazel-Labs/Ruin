//! The views of examples/visualizers.html: a picture for each of what Ruin can show in a scene, from a light's reach to the
//! heat in a surface.
//!
//! Each is a function that takes a [`Draw3d`] and draws with a call or two of `ruin::view3d::show`, over blocks that stand in
//! for a level. `Document::orbit3d` turns each view's camera, and the corner cube of the ground's turns that one. In eight of
//! them a [`Gizmos`] draws the handles of what's shown, such as `GizmoFrame::light_cone` for a light's.

use std::sync::Arc;

use ruin::fx::Polyline;
use ruin::layout::Rect;
use ruin::view3d::gizmo::{
    BoxHandles, GizmoFrame, Gizmos, HandleShape, HandleStyle, Locked, Prism, PrismGizmo, Rod, Step,
};
use ruin::view3d::math::{add, along, length, scale, sub, unit};
use ruin::view3d::show::{
    ColorScale, CubeSide, Dial, Frustum, Ground, JointLimits, Knot, LightCone, Plot, Ramp, Slice, Spline, SplineFit,
    Trail, ViewCube, lattice,
};
use ruin::view3d::{Camera, Color, Draw3d, Mesh, Orbit, Px, Stroke, Torus, Transform, Vec3, Wedge, World};
use ruin::{Document, NodeId, User};

#[path = "visualizers_charts.rs"]
mod charts;
use charts::Charts;

const INK: u32 = 0xe8edf5;
const BLUE: u32 = 0x5aa9ff;
const GOLD: u32 = 0xffc857;
const RED: u32 = 0xff6b5e;
const GREEN: u32 = 0x5fd38a;
const VIOLET: u32 = 0xb690ff;
/// Blocks that stand in for a level.
const SLATE: u32 = 0x56647a;
const DARK: u32 = 0x434f61;

const UP: Vec3 = [0.0, 1.0, 0.0];

/// How many views there are, and which has the cube.
const VIEWS: usize = SOLIDS + 7;
const CUBE: usize = 14;
const CART: usize = 15;
/// The cones and pyramids, after the charts, and after those what a guard sees, round solids, a room with a
/// collider, the kinds of curve, throws and springs, and shapes to resize.
const SOLIDS: usize = CART + 1 + charts::VIEWS;
const GUARD: usize = SOLIDS + 1;
const ROUND: usize = SOLIDS + 2;
const ROOM: usize = SOLIDS + 3;
const CURVES: usize = SOLIDS + 4;
const THROWS: usize = SOLIDS + 5;
const SIZED: usize = SOLIDS + 6;
/// Those with handles: the light, the camera, the road, the dial, the joint, the cloud, the room and the shapes to resize.
const HANDLED: [usize; 8] = [0, 1, 3, 4, 5, 12, ROOM, SIZED];

fn hex(c: u32) -> Color {
    Color::from_hex(c)
}

fn line(c: u32, px: f32) -> Stroke {
    Stroke::px(px).color(hex(c))
}

pub struct VisualizersDemo {
    views: [Option<NodeId>; VIEWS],
    looks: [Orbit; VIEWS],
    gizmos: [Gizmos; VIEWS],
    cube: Option<NodeId>,
    /// The side of the cube that was clicked, until the camera is there.
    toward: Option<CubeSide>,
    last: f64,
    show: Shown,
}

/// What the views show.
struct Shown {
    light: LightCone,
    camera: Frustum,
    road: Spline,
    dial: Dial,
    /// Whether someone has turned it: it goes to and fro by itself till then.
    dialed: bool,
    joint: JointLimits,
    wind: ColorScale,
    ball: Trail,
    speeds: ColorScale,
    heat: ColorScale,
    hill: Arc<Mesh>,
    heats: Vec<f32>,
    cuts: [Slice; 3],
    cart: Vec<f32>,
    room: Prism,
    /// A cylinder, a cone and a capsule.
    rods: [Rod; 3],
    crate_: [Vec3; 2],
    charts: Charts,
}

/// The surface of the heat map, and how hot it is at each place.
fn hill(x: f32, z: f32) -> f32 {
    let bump = |a: f32, b: f32, wide: f32| (-((x - a).powi(2) + (z - b).powi(2)) / wide).exp();
    1.5 * bump(-1.1, -0.4, 1.4) + bump(1.5, 0.3, 1.1) - 0.35 * bump(0.3, 1.5, 0.9) + 0.35
}

/// Where a bouncing ball is at `t` seconds of its run.
fn bounce(t: f32) -> Vec3 {
    let hop = (t * 1.4).fract();
    let high = 2.0 * 0.66f32.powi((t * 1.4) as i32);
    [
        -3.0 + 1.7 * t,
        0.25 + 4.0 * high * hop * (1.0 - hop),
        0.8 * (t * 1.3).sin(),
    ]
}
/// How long a run of the ball is, and the rest before the next.
const RUN: f32 = 3.5;
const REST: f32 = 1.5;

/// How fast the cart goes at `t` seconds.
fn speed(t: f32) -> f32 {
    9.0 + 5.0 * (t * 0.9).sin() + 1.6 * (t * 2.7).sin()
}

/// The wind at `p`: round two whirls that turn against each other.
fn wind(p: Vec3, t: f32) -> Vec3 {
    let mut v = [0.0; 3];
    let sway = 0.35 * (t * 0.6).sin();
    for (x, z, way) in [(-1.6, 0.2 + sway, 1.0), (1.7, -0.3 - sway, -1.0)] {
        let (dx, dz) = (p[0] - x, p[2] - z);
        let q = dx * dx + dz * dz + 0.35;
        v = add(v, [-dz * way / q, 0.0, dx * way / q]);
    }
    v
}

/// How thick the cloud is at `p`.
fn cloud(p: Vec3) -> f32 {
    let puff = |at: Vec3, wide: f32| (-length(sub(p, at)).powi(2) / wide).exp();
    (puff([-0.5, 1.3, 0.2], 0.55) + 0.8 * puff([0.7, 1.0, -0.3], 0.4)).min(1.0)
}

impl Shown {
    fn new() -> Shown {
        let heat = ColorScale::new([20.0, 90.0]);
        let sheet = Mesh::sheet([64, 48], |u, v| {
            let (x, z) = (u * 6.0 - 3.0, v * 4.4 - 2.2);
            [x, hill(x, z), z]
        });
        let heats: Vec<f32> = sheet.points().iter().map(|p| 18.0 + 38.0 * p[1]).collect();
        let eye = [-2.8, 1.9, 0.6];
        let seeing = Camera::look_at(eye, [2.4, 0.75, 0.3]).fov_deg(27.0).near(0.9);
        let space = [[-1.6, 0.2, -1.2], [1.6, 2.4, 1.2]];
        Shown {
            light: LightCone::new([-2.0, 3.4, 0.0], [0.8, -1.0, 0.1], 4.6, 52.0).inner(30.0),
            camera: Frustum::new(seeing, 1.7, 5.4).focus(3.3),
            road: Spline::new([
                Knot::new([-3.0, 0.4, 1.2], [0.5, 0.2, -1.4]),
                Knot::new([-1.0, 1.5, -1.0], [1.1, 0.0, 0.3]),
                Knot::new([1.0, 0.7, 1.2], [1.0, 0.0, -0.3]),
                Knot::new([2.9, 1.8, -0.6], [0.1, 0.4, -0.9]),
            ]),
            dial: Dial::new([0.0, 0.02, 0.0], UP, [1.0, 0.0, 0.0], 2.2, 75.0),
            dialed: false,
            joint: JointLimits::new([0.0, 2.4, 0.0], [0.0, -1.0, 0.0], 1.9, 52.0)
                .swing([1.0, 0.0, 0.0], 52.0, 26.0)
                .twist(-50.0, 50.0),
            wind: ColorScale::lines([0.0, 1.6]),
            ball: Trail::new(RUN),
            speeds: ColorScale::lines([2.0, 12.0]),
            hill: Arc::new(sheet.by_value(&heats, &heat)),
            heats,
            heat,
            cuts: [0, 1, 2].map(|k| Slice::new(space, k).at([-0.5, 1.0, -0.3][k])),
            cart: Vec::new(),
            room: Prism::new(
                [
                    [-3.0, -1.8],
                    [0.9, -1.8],
                    [0.9, -0.2],
                    [-0.9, 0.4],
                    [-0.9, 1.8],
                    [-3.0, 1.8],
                ]
                .map(|[x, z]| [x, 0.0, z]),
                1.5,
            ),
            rods: [
                Rod::new([-2.7, 0.0, 0.5], [-2.7, 1.4, 0.5], 0.55),
                Rod::cone([-1.0, 1.7, -0.3], [-1.0, 0.0, -0.3], 0.7),
                Rod::new([0.75, 0.45, 0.5], [0.75, 1.35, 0.5], 0.45),
            ],
            crate_: [[1.9, 0.0, -0.8], [3.2, 1.2, 0.5]],
            charts: Charts::new(),
        }
    }

    /// Moves on by a frame, to `t` seconds.
    fn step(&mut self, t: f32) {
        let run = (t % (RUN + REST)).min(RUN);
        // Every sixtieth of a second since the last frame, so that a slow frame leaves no corner in the path.
        let had = self.ball.span().map_or(0.0, |s| s[1]);
        let from = if had > run { 0 } else { (had * 60.0) as i32 };
        for i in from..=(run * 60.0) as i32 {
            let at = i as f32 / 60.0;
            self.ball.add(at, Transform::translate(bounce(at)));
        }
        if !self.dialed {
            self.dial.turn_deg = 75.0 + 40.0 * (t * 0.7).sin();
        }
        // The last four seconds, twenty a second.
        self.cart.clear();
        let now = (t * 20.0) as i32;
        self.cart.extend((now - 80..=now).map(|i| speed(i as f32 / 20.0)));
    }

    /// The handles of what view `view` shows. They come first, so that what they changed is drawn as it is now.
    fn handles(&mut self, view: usize, t: f32, g: &mut GizmoFrame<'_, '_, '_>) {
        let mut style = HandleStyle {
            step: Step::By(0.25),
            turn_step: Step::By(5.0),
            ..HandleStyle::default()
        };
        match view {
            0 => {
                let _ = g.light_cone(0, &mut self.light, &style);
                let _ = g.point(1, &mut self.light.at, &style);
            }
            1 => {
                let _ = g.frustum(0, &mut self.camera, &style);
            }
            3 => {
                let _ = g.spline(0, &mut self.road, None, &style);
            }
            4 => self.dialed |= g.dial(0, &mut self.dial, &style).changed,
            5 => {
                let pose = self.pose(t);
                let _ = g.joint(0, &mut self.joint, Some(pose), &style);
            }
            ROOM => {
                style.shape = HandleShape::Dot;
                let gizmo = PrismGizmo {
                    style,
                    ..PrismGizmo::default()
                };
                let _ = g.prism(0, &Transform::IDENTITY, &mut self.room, &gizmo);
            }
            SIZED => {
                style.shape = HandleShape::Dot;
                style.size *= 0.8;
                let [post, cone, pill] = &mut self.rods;
                let _ = g.cylinder(0, post, &style);
                let _ = g.cut_cone(1, cone, &style);
                let _ = g.capsule(2, pill, &style);
                // It stays on the ground, so its lower corners move the other two sides.
                style.locked = Locked::Y_LOW;
                let _ = g.bounds_by(3, &Transform::IDENTITY, &mut self.crate_, BoxHandles::Corners, &style);
            }
            _ => {
                style.size *= 0.8;
                for (id, cut) in (0..).zip(&mut self.cuts) {
                    let _ = g.slice(id, cut, &style);
                }
            }
        }
    }

    fn draw(&self, view: usize, t: f32, camera: &Camera, d: &mut Draw3d<'_>) {
        if !(CART + 1..SOLIDS).contains(&view) || charts::on_ground(view - CART - 1) {
            d.stroke(line(0xb7c4d8, 1.0).color(hex(0xb7c4d8).with_alpha(0.32)));
            d.ground(&Ground::new([0.0; 3], if view == CUBE { 1.0 } else { 0.5 }));
        }
        match view {
            0 => self.light(d),
            1 => self.camera(d),
            2 => shapes(d),
            3 => self.road(d),
            4 => self.dial(d),
            5 => self.joint(t, d),
            6 => rig(t, d),
            7 => self.wind(t, d),
            8 => contacts(t, d),
            9 => self.ball(d),
            10 => sizes(d),
            11 => self.heat(t, d),
            12 => self.cloud(d),
            13 => casts(t, d),
            14 => blocks(
                d,
                &[
                    (SLATE, [0.0, 0.5, 0.0], [1.0, 1.0, 1.0]),
                    (DARK, [-1.9, 0.3, 0.9], [0.8, 0.6, 1.4]),
                ],
            ),
            CART => self.cart(t, camera, d),
            SOLIDS => solids(d),
            GUARD => guard(t, d),
            ROUND => round(d),
            ROOM => self.room(d),
            CURVES => curves(t, d),
            THROWS => throws(t, d),
            SIZED => self.sized(d),
            _ => self.charts.draw(view - CART - 1, camera, d),
        }
    }

    /// A room drawn as its floor's corners, and a rock as its collider's triangles.
    fn room(&self, d: &mut Draw3d<'_>) {
        let rock = Mesh::sheet([14, 8], |u, v| {
            let ((s, c), (y, r)) = (
                (u * std::f32::consts::TAU).sin_cos(),
                (v * std::f32::consts::PI).sin_cos(),
            );
            // Lumps, the same at both ends of the sheet so that it closes.
            let lump = 1.0 + 0.16 * (s * 3.0 + v * 5.0).sin() * y;
            [
                2.3 + c * y * 0.95 * lump,
                0.8 - r * 0.8 * lump,
                0.9 + s * y * 0.95 * lump,
            ]
        });
        d.stroke(line(GREEN, 1.2).hidden(0.2))
            .wire_mesh(&rock, &Transform::IDENTITY, 0.0);
        d.fill(hex(BLUE).with_alpha(0.18))
            .prism(&self.room.points, self.room.lifted());
        d.stroke(line(BLUE, 2.0).hidden(0.35))
            .wire_prism(&self.room.points, self.room.lifted());
    }

    /// Shapes that are dragged to size.
    fn sized(&self, d: &mut Draw3d<'_>) {
        let [post, cone, pill] = self.rods;
        d.no_stroke().fill(hex(BLUE)).cut_cone(post.a, post.b, post.radii);
        d.fill(hex(GOLD)).cut_cone(cone.a, cone.b, cone.radii);
        d.fill(hex(VIOLET)).capsule(pill.a, pill.b, World(pill.radii[0]));
        let [low, high] = self.crate_;
        let size = sub(high, low);
        d.fill(hex(SLATE)).block(add(low, scale(size, 0.5)), size);
    }

    fn light(&self, d: &mut Draw3d<'_>) {
        blocks(d, &[(SLATE, [0.9, 0.4, 0.4], [0.8, 0.8, 0.8])]);
        d.fill(hex(GOLD).with_alpha(0.25)).stroke(line(GOLD, 1.5));
        d.light_cone(&self.light);
        d.no_stroke().fill(hex(0xfff0c8)).sphere(self.light.at, World(0.14));
        d.label(
            add(self.light.at, [0.0, 0.35, 0.0]),
            &format!("{:.0}°", self.light.angle_deg),
            13.0,
        );
    }

    fn camera(&self, d: &mut Draw3d<'_>) {
        blocks(
            d,
            &[
                (SLATE, [0.6, 0.5, -0.2], [0.7, 1.0, 0.7]),
                (DARK, [1.7, 0.3, 0.9], [0.6, 0.6, 0.6]),
            ],
        );
        d.no_stroke()
            .fill(hex(BLUE))
            .sphere(self.camera.camera.eye, World(0.12));
        d.fill(hex(BLUE).with_alpha(0.07)).stroke(line(BLUE, 1.5));
        d.frustum(&self.camera);
    }

    fn road(&self, d: &mut Draw3d<'_>) {
        d.no_fill().stroke(line(VIOLET, 1.0).color(hex(VIOLET).with_alpha(0.4)));
        d.ribs(&self.road, 0.44, 0.2);
        d.stroke(line(VIOLET, 3.0)).spline(&self.road);
        for k in &self.road.knots {
            d.stroke(line(INK, 1.0).color(hex(INK).with_alpha(0.25)).dash(Px(3.0), Px(3.0)));
            d.segment(k.at, [k.at[0], 0.0, k.at[2]]);
        }
    }

    fn dial(&self, d: &mut Draw3d<'_>) {
        let turned = Transform::translate([0.0, 0.3, 0.0]).rotate(UP, self.dial.turn_deg);
        d.no_stroke().fill(hex(SLATE));
        d.block(turned.translate, [0.9, 0.6, 0.6])
            .along(turned.way([1.0, 0.0, 0.0]), UP);
        d.fill(hex(GOLD).with_alpha(0.25)).stroke(line(GOLD, 2.0));
        d.dial(&self.dial);
    }

    fn joint(&self, t: f32, d: &mut Draw3d<'_>) {
        blocks(d, &[(SLATE, [0.0, 2.75, 0.0], [1.1, 0.35, 0.8])]);
        let (way, twist) = self.pose(t);
        let fine = self.joint.allows(way);
        d.no_stroke().fill(hex(if fine { INK } else { RED }));
        d.capsule(self.joint.at, along(self.joint.at, way, 2.1), World(0.07));
        d.fill(hex(GREEN).with_alpha(0.25)).stroke(line(GREEN, 1.6));
        d.joint(&self.joint, Some((way, twist)));
    }

    /// The way the joint's bone points, and how far it's twisted. It goes round and round, and out past its limit now and
    /// then.
    fn pose(&self, t: f32) -> (Vec3, f32) {
        let out = 0.75 + 0.35 * (t * 0.5).sin();
        let edge = sub(self.joint.edge(t * 0.13), self.joint.at);
        let way = unit(add(
            scale(self.joint.way, 1.0 - out),
            scale(edge, out / self.joint.length),
        ))
        .unwrap_or(self.joint.way);
        (way, 35.0 * (t * 0.8).sin())
    }

    fn wind(&self, t: f32, d: &mut Draw3d<'_>) {
        d.stroke(Stroke::px(1.8));
        let places = lattice([[-3.3, 0.3, -2.75], [3.3, 0.3, 2.75]], [13, 1, 11]);
        d.field(places.map(|p| (p, wind(p, t))), &self.wind, 0.46);
    }

    fn ball(&self, d: &mut Draw3d<'_>) {
        d.trail(&self.ball, 3.0, &self.speeds);
        let last = self.ball.span().map_or(0.0, |s| s[1]);
        d.no_stroke();
        for at in self.ball.times(0.5) {
            let Some(was) = self.ball.at(at) else { continue };
            d.fill(hex(BLUE).with_alpha(0.12 + 0.2 * at / RUN));
            d.sphere(was.translate, World(0.25));
        }
        if let Some(now) = self.ball.at(last) {
            d.fill(hex(BLUE)).sphere(now.translate, World(0.25));
            d.fill(hex(INK));
            d.label(along(now.translate, UP, 0.5), &format!("{last:.1} s"), 13.0);
        }
    }

    fn heat(&self, t: f32, d: &mut Draw3d<'_>) {
        d.no_stroke().no_fill().mesh(&self.hill);
        d.stroke(Stroke::px(1.0).color(Color::BLACK.with_alpha(0.6)));
        d.contours(&self.hill, &self.heats, &self.heat.ticks(8));
        // The probe goes round it, straight down onto it.
        let (z, x) = (t * 0.35).sin_cos();
        if let Some(on) = self.hill.hit([[x * 1.9, 9.0, z * 1.3], [0.0, -1.0, 0.0]])
            && let Some(hot) = on.value(&self.heats)
        {
            d.fill(hex(INK)).stroke(line(INK, 1.5));
            d.probe(on.at, UP, 0.9, &format!("{hot:.1} °C"));
        }
    }

    fn cloud(&self, d: &mut Draw3d<'_>) {
        let scale = ColorScale::new([0.0, 1.0]).ramp(Ramp::BLACKBODY.clearing(0.2));
        d.no_fill().stroke(line(INK, 1.0).color(hex(INK).with_alpha(0.45)));
        d.wire_bounds(self.cuts[0].bounds, &Transform::IDENTITY);
        d.stroke(line(INK, 1.2).color(hex(INK).with_alpha(0.8)));
        for cut in &self.cuts {
            d.slice(cut, &scale, cloud);
        }
    }

    fn cart(&self, t: f32, camera: &Camera, d: &mut Draw3d<'_>) {
        let x = 0.9 * (t * 0.45).sin();
        blocks(
            d,
            &[
                (0x7b4a4a, [x, 0.4, 0.2], [1.6, 0.4, 0.9]),
                (SLATE, [x - 0.15, 0.75, 0.2], [0.8, 0.35, 0.75]),
            ],
        );
        d.fill(hex(0x2a3240));
        for (dx, z) in [(-0.55, -0.25), (-0.55, 0.65), (0.55, -0.25), (0.55, 0.65)] {
            d.capsule([x + dx, 0.2, z - 0.06], [x + dx, 0.2, z + 0.06], World(0.2));
        }
        let now = speed(t);
        let over = [x, 1.5, 0.2];
        d.stroke(line(INK, 1.0).color(hex(INK).with_alpha(0.4)));
        d.segment([x, 0.95, 0.2], over);
        d.on_top().no_fill().stroke(line(GREEN, 2.0));
        d.plot(over, &Plot::new(&self.cart, [2.4, 1.0]).between(0.0, 16.0), camera);
        d.fill(hex(GREEN)).label([x, 2.72, 0.2], &format!("{now:.1} m/s"), 14.0);
        d.in_scene();
    }
}

/// Plain blocks: each one's color, middle and size.
fn blocks(d: &mut Draw3d<'_>, all: &[(u32, Vec3, Vec3)]) {
    d.no_stroke();
    for &(color, at, size) in all {
        d.fill(hex(color)).block(at, size);
    }
}

fn shapes(d: &mut Draw3d<'_>) {
    // What a shape has behind it shows faintly.
    d.no_fill().stroke(line(GREEN, 1.5).hidden(0.25));
    d.wire_block([-2.4, 0.7, 0.4], [1.3, 1.4, 1.1]);
    d.wire_capsule([-0.6, 0.5, -0.6], [-0.6, 1.7, -0.6], 0.5);
    d.wire_sphere([0.75, 0.7, 0.9], 0.7);
    d.stroke(line(BLUE, 1.5).hidden(0.25));
    d.wire_cylinder([1.6, 0.0, -1.0], [1.6, 1.8, -1.0], 0.55);
    d.wire_cone([3.0, 1.7, 0.5], [3.0, 0.0, 0.5], 0.65);
}

/// Whole, and with their tops cut off: solid in front, in lines behind.
fn solids(d: &mut Draw3d<'_>) {
    const WIDE: [f32; 2] = [1.2, 1.2];
    let kinds = [
        (-2.55, BLUE, [0.65, 0.0], WIDE),
        (-0.85, BLUE, [0.65, 0.38], WIDE),
        (0.85, GOLD, [0.0; 2], [0.7, 0.7]),
        (2.55, GOLD, [0.0; 2], [0.0, 0.0]),
    ];
    for (x, color, radii, top) in kinds {
        let ends = |z: f32| ([x, 0.0, z], [x, 1.3, z]);
        let ((a, b), (c, e)) = (ends(0.9), ends(-1.2));
        d.fill(hex(color)).stroke(line(color, 1.5).hidden(0.25));
        if radii[0] > 0.0 {
            d.cut_cone(a, b, radii);
            d.no_fill().wire_cut_cone(c, e, radii);
        } else {
            d.cut_pyramid(a, b, [WIDE, top], [1.0, 0.0, 0.0]);
            d.no_fill().wire_cut_pyramid(c, e, [WIDE, top], [1.0, 0.0, 0.0]);
        }
    }
}

/// A guard that looks round, and what it sees in red.
fn guard(t: f32, d: &mut Draw3d<'_>) {
    let (s, c) = (0.9 * (t * 0.7).sin()).sin_cos();
    let at = [-2.4, 1.3, 0.0];
    let sees = Wedge::ball(at, [c, -0.12, s], 4.6, 56.0, 26.0).near(0.4);
    d.no_stroke()
        .fill(hex(BLUE))
        .capsule([-2.4, 0.3, 0.0], [-2.4, 1.2, 0.0], World(0.3));
    for place in [[1.4, 0.0, -1.7], [0.4, 0.0, 0.3], [1.7, 0.0, 1.5], [-1.0, 0.0, 1.9]] {
        let head = add(place, [0.0, 0.85, 0.0]);
        d.fill(hex(if sees.holds(head) { RED } else { SLATE }));
        d.capsule(add(place, [0.0, 0.25, 0.0]), head, World(0.25));
    }
    d.fill(hex(GOLD).with_alpha(0.22)).wedge(&sees);
    d.stroke(line(GOLD, 1.5).hidden(0.3)).wire_wedge(&sees);
}

/// Each round solid, and its lines behind it.
fn round(d: &mut Draw3d<'_>) {
    let back = |p: Vec3| add(p, [0.0, 0.0, -2.0]);
    let away = [0.0, 0.35, 1.0];
    let ring = |x: f32, z: f32| Torus::new([x, 0.95, z], away, 0.62, 0.2);
    let kinds: [(f32, u32); 5] = [(-3.0, GOLD), (-1.45, GOLD), (0.0, GREEN), (1.5, VIOLET), (2.9, RED)];
    for (i, (x, color)) in kinds.into_iter().enumerate() {
        d.fill(hex(color)).stroke(line(color, 1.5).hidden(0.3));
        match i {
            0 => {
                d.torus(&ring(x, 0.9));
                d.wire_torus(&ring(x, -1.1));
            }
            1 => {
                d.torus(&ring(x, 0.9).part([1.0, 0.0, 0.0], 210.0));
                d.wire_torus(&ring(x, -1.1).part([1.0, 0.0, 0.0], 210.0));
            }
            2 => {
                let egg = |z: f32| {
                    Transform::translate([x, 0.95, z])
                        .rotate([0.0, 0.0, 1.0], 25.0)
                        .scale3([0.45, 0.8, 0.45])
                };
                d.ellipsoid(&egg(0.9));
                d.wire_ellipsoid(&egg(-1.1));
            }
            3 => {
                let at = [x, 0.0, 0.9];
                d.half_sphere(at, UP, 0.7);
                d.wire_half_sphere(back(at), UP, 0.7);
            }
            _ => {
                let (from, to) = ([x, 0.1, 0.9], [x, 1.8, 0.9]);
                d.solid_arrow(from, to, 0.16);
                d.wire_arrow(back(from), back(to), 0.16);
            }
        }
    }
}

/// The same points four times, with a curve of each kind by them, and a ball that rides the smoothest.
fn curves(t: f32, d: &mut Draw3d<'_>) {
    // Two are close together, where the kinds differ most.
    let points = [[-1.6, 0.6], [0.2, -0.7], [0.5, -0.65], [1.7, 0.6], [3.4, -0.5]];
    let tight = SplineFit::Tcb {
        tension: 0.7,
        continuity: 0.0,
        bias: 0.0,
    };
    let kinds = [
        ("Usual", SplineFit::Through, GOLD),
        ("Centripetal", SplineFit::Centripetal, GREEN),
        ("Tight", tight, VIOLET),
        ("B-spline", SplineFit::BSpline, BLUE),
    ];
    for (i, (name, fit, color)) in kinds.into_iter().enumerate() {
        let row = -2.7 + 1.8 * i as f32;
        let points = points.map(|[x, z]| [x, 0.06, row + z]);
        let curve = Spline::fit(&points, fit, Polyline::Open);
        d.no_fill().stroke(line(color, 2.5)).spline(&curve);
        d.no_stroke().fill(hex(INK));
        for p in points {
            d.sphere(p, World(0.06));
        }
        d.fill(hex(color)).label([-2.9, 0.06, row + 0.5], name, 13.0);
        if fit == SplineFit::BSpline {
            // There and back.
            let on = (0.5 - 0.5 * (t * 0.8).cos()) * curve.spans() as f32;
            d.sphere(curve.at(on), World(0.14));
        }
    }
}

/// A ball's throw, a spring that a weight pulls, and a curve bent by one point as fonts are.
fn throws(t: f32, d: &mut Draw3d<'_>) {
    let throw = Spline::thrown([-3.0, 0.1, 1.4], [3.1, 6.6, 0.0], [0.0, -9.81, 0.0], 1.35);
    d.no_fill()
        .stroke(line(GOLD, 2.0).dash(Px(6.0), Px(5.0)))
        .spline(&throw);
    let at = throw.at((t / 1.35).fract());
    d.no_stroke().fill(hex(GOLD)).sphere(at, World(0.15));

    let low = 1.1 + 0.35 * (t * 3.0).sin();
    let spring = Spline::helix([[2.2, 2.9, -0.6], [2.2, low, -0.6]], [1.0, 0.0, 0.0], 0.32, 6.0);
    d.no_fill().stroke(line(GREEN, 2.5)).spline(&spring);
    blocks(d, &[(SLATE, [2.2, low - 0.25, -0.6], [0.8, 0.5, 0.8])]);

    let pull = [[-2.6, 0.06, -1.6], [-0.9, 2.4, -1.6], [0.8, 0.06, -1.6]];
    d.stroke(line(INK, 1.0).color(hex(INK).with_alpha(0.3)).dash(Px(3.0), Px(3.0)));
    d.segment(pull[0], pull[1]);
    d.segment(pull[1], pull[2]);
    d.no_fill().stroke(line(VIOLET, 2.5)).spline(&Spline::quadratic(&pull));
    d.no_stroke().fill(hex(INK)).sphere(pull[1], World(0.07));
}

fn rig(t: f32, d: &mut Draw3d<'_>) {
    let wave = 0.25 * (t * 4.0).sin();
    let joints = [
        ([0.0, 1.55, 0.0], None),
        ([0.05, 2.35, -0.05], Some(0)),
        ([0.0, 2.75, 0.0], Some(1)),
        ([0.0, 3.25, 0.1], Some(2)),
        // The arm that waves.
        ([0.42, 2.62, 0.0], Some(1)),
        ([1.0, 2.4, 0.15], Some(4)),
        ([1.3 + wave, 2.95, 0.4], Some(5)),
        ([-0.42, 2.62, 0.0], Some(1)),
        ([-0.75, 2.0, 0.05], Some(7)),
        ([-0.8, 1.45, 0.4], Some(8)),
        ([0.22, 1.45, 0.0], Some(0)),
        ([0.3, 0.85, 0.35], Some(10)),
        ([0.34, 0.12, -0.1], Some(11)),
        ([0.34, 0.05, 0.3], Some(12)),
        ([-0.22, 1.45, 0.0], Some(0)),
        ([-0.3, 0.8, -0.05], Some(14)),
        ([-0.34, 0.12, -0.3], Some(15)),
        ([-0.34, 0.05, 0.1], Some(16)),
    ];
    let (at, parents): (Vec<Vec3>, Vec<Option<usize>>) = joints.into_iter().unzip();
    d.fill(hex(0xc8d2e0)).stroke(line(0x10151e, 0.8));
    d.skeleton(&at, &parents);
    d.axes(&Transform::translate(at[6]).rotate([0.0, 0.0, 1.0], -60.0 * wave), 0.4);
}

fn contacts(t: f32, d: &mut Draw3d<'_>) {
    blocks(
        d,
        &[
            (SLATE, [-0.9, 0.5, 0.0], [1.6, 1.0, 1.2]),
            (DARK, [1.3, 0.5, 0.3], [1.1, 1.0, 1.1]),
            (0x6b7a92, [0.15, 1.2, 0.05], [2.8, 0.4, 0.8]),
        ],
    );
    // The top block's weight goes from one side to the other.
    let lean = 0.5 + 0.35 * (t * 0.8).sin();
    let (left, right) = (420.0 * (1.0 - lean), 420.0 * lean);
    let scale = ColorScale::lines([0.0, 500.0]);
    d.on_top();
    for (at, newtons) in [
        ([-1.2, 1.0, 0.45], left),
        ([-0.15, 1.0, 0.45], left * 0.6),
        ([1.5, 1.0, 0.45], right),
        ([-1.6, 0.0, 0.6], left + 60.0),
        ([-0.2, 0.0, 0.6], left * 0.6 + 60.0),
        ([0.8, 0.0, 0.85], right * 0.5 + 40.0),
        ([1.8, 0.0, 0.85], right * 0.5 + 40.0),
    ] {
        d.contact(at, UP, newtons, &scale, 0.0035);
    }
    let push = [380.0 * (lean - 0.5), 0.0, 0.0];
    d.force([0.15, 1.2, 0.05], push, &scale, 0.006);
    d.fill(hex(INK));
    d.label([-1.2, 1.25 + left * 0.0035, 0.45], &format!("{left:.0} N"), 13.0);
    d.in_scene();
}

fn sizes(d: &mut Draw3d<'_>) {
    blocks(d, &[(SLATE, [-0.5, 0.7, 0.0], [2.4, 1.4, 1.2])]);
    d.no_fill().stroke(line(GOLD, 1.6));
    d.measure([-1.7, 0.0, 0.6], [0.7, 0.0, 0.6], [0.0, 0.0, 0.7], "2.40 m");
    d.measure([0.7, 0.0, 0.6], [0.7, 0.0, -0.6], [0.6, 0.0, 0.0], "1.20 m");
    d.measure([-1.7, 0.0, 0.6], [-1.7, 1.4, 0.6], [-0.6, 0.0, 0.0], "1.40 m");
    d.stroke(line(BLUE, 1.6));
    d.measure_angle([0.7, 1.4, 0.6], [2.7, 0.0, 0.6], [2.7, 0.0, -1.3], 0.55);
}

fn casts(t: f32, d: &mut Draw3d<'_>) {
    let wall = [[1.1, 0.0, -1.8], [2.1, 2.0, 0.7]];
    let mid = |k: usize| (wall[0][k] + wall[1][k]) / 2.0;
    let wide = |k: usize| wall[1][k] - wall[0][k];
    blocks(d, &[(SLATE, [mid(0), mid(1), mid(2)], [wide(0), wide(1), wide(2)])]);
    let from = [-2.9, 1.2, 1.0];
    d.stroke(line(GREEN, 1.6));
    for i in 0..7 {
        // A fan that turns up and down, till each ray meets the wall's near side, the ground or nothing.
        let (out, down) = (-0.36 + 0.14 * i as f32, 0.12 * (t * 0.8 + i as f32).sin() - 0.1);
        let way = [1.0, down, out];
        let to_wall = along(from, way, wall[0][0] - from[0]);
        let hits = to_wall[1] > 0.0 && to_wall[1] < wall[1][1] && to_wall[2] > wall[0][2] && to_wall[2] < wall[1][2];
        let to_ground = if down < 0.0 { -from[1] / down } else { f32::INFINITY };
        if hits {
            d.cast(from, to_wall, Some((to_wall, [-1.0, 0.0, 0.0])));
        } else if to_ground < 6.0 {
            let at = along(from, way, to_ground);
            d.cast(from, at, Some((at, UP)));
        } else {
            d.cast(from, along(from, way, 6.0), None);
        }
    }
    d.fill(hex(INK)).no_stroke().disc(from, Px(4.5)).facing_camera();
    // A ball swept over the ground till it meets the wall.
    d.fill(hex(BLUE).with_alpha(0.35)).stroke(line(BLUE, 1.4));
    d.sweep([-2.2, 0.35, -1.2], [2.6, 0.35, -1.2], 0.35, 2.95 / 4.8);
}

impl VisualizersDemo {
    pub fn new(doc: &mut Document) -> VisualizersDemo {
        // Where each view looks from: its height, yaw, pitch and distance.
        let looks = [
            (1.6, -34.0, 14.0, 12.0),
            (0.9, 28.0, 24.0, 13.0),
            (0.8, 16.0, 20.0, 11.0),
            (0.8, 18.0, 26.0, 12.0),
            (0.2, 24.0, 40.0, 10.0),
            (1.5, 20.0, 14.0, 8.6),
            (1.7, 24.0, 10.0, 8.4),
            (0.0, 18.0, 42.0, 11.0),
            (1.2, 24.0, 18.0, 9.0),
            (1.0, 14.0, 18.0, 12.0),
            (0.5, 30.0, 28.0, 10.0),
            (0.7, 24.0, 32.0, 10.5),
            (1.2, 30.0, 24.0, 9.0),
            (0.8, -30.0, 30.0, 11.0),
            (0.6, 30.0, 24.0, 12.0),
            (1.5, 28.0, 14.0, 9.0),
            (0.95, 24.0, 30.0, 9.6),
            (1.3, 18.0, 14.0, 10.6),
            (1.0, 24.0, 34.0, 13.5),
            (1.05, 28.0, 20.0, 10.8),
            (0.2, 24.0, 38.0, 12.2),
            (0.75, 28.0, 34.0, 10.0),
            (0.55, 20.0, 22.0, 10.0),
            (0.5, 24.0, 30.0, 12.5),
            (0.6, 8.0, 26.0, 11.5),
            (0.5, 24.0, 34.0, 11.0),
            (0.0, 0.0, 58.0, 13.0),
            (1.2, 18.0, 16.0, 11.5),
            (0.6, 14.0, 24.0, 10.6),
        ];
        let looks = looks.map(|(y, yaw, pitch, far)| {
            Orbit::new([0.0, y, 0.0], yaw, pitch, far)
                .fov_deg(32.0)
                .pitches(-89.9, 89.9)
                .distances(3.0, 40.0)
        });
        // Smooth edges: these pictures are mostly thin lines.
        doc.set_samples3d(4);
        let show = Shown::new();
        let views = std::array::from_fn(|i| doc.element_by_id(&format!("v{i}")));
        for (view, look) in views.iter().zip(&looks) {
            if let Some(view) = *view {
                doc.set_camera3d(view, look.camera());
            }
        }
        key(doc, "k7", &show.wind, "m/s");
        key(doc, "k9", &show.speeds, "m/s");
        key(doc, "k11", &show.heat, "°C");
        key(doc, "k18", &show.charts.wind, "m/s");
        VisualizersDemo {
            views,
            looks,
            gizmos: std::array::from_fn(|_| Gizmos::default()),
            cube: doc.element_by_id("cube"),
            toward: None,
            last: 0.0,
            show,
        }
    }

    /// Draws the corner cube, and turns its view toward the side that's clicked.
    fn cube(&mut self, doc: &mut Document, seconds: f32) {
        let Some(node) = self.cube else { return };
        let look = &mut self.looks[CUBE];
        let cube = ViewCube::new(&look.camera());
        let over = doc.gizmo_input(node, User::FIRST).and_then(|i| {
            let area = Rect::new(0.0, 0.0, i.size[0], i.size[1]);
            cube.side(area, i.at?)
        });
        // It turns its view as a drag on the view does.
        if doc.orbit3d(node, User::FIRST, look).click.is_some() {
            self.toward = over;
        }
        if let Some(side) = self.toward
            && !look.look_from(side, seconds).changed()
        {
            self.toward = None;
        }
        // Its own camera, over the one `orbit3d` gave it.
        doc.set_camera3d(node, ViewCube::new(&look.camera()).camera());
        doc.draw3d(node, |d| {
            d.stroke(line(INK, 1.0)).view_cube(over);
        });
    }
}

/// Fills element `id` with a key to `scale`: a bar of its colors, and its round amounts under it.
fn key(doc: &mut Document, id: &str, scale: &ColorScale, unit: &str) {
    let Some(node) = doc.element_by_id(id) else { return };
    let bar = format!("background: {}", scale.ramp.css("to right"));
    let _ = doc.create_element(node, None, "div", &[("class", "bar"), ("style", &bar)]);
    let Ok(row) = doc.create_element(node, None, "div", &[("class", "ticks")]) else {
        return;
    };
    let ticks = scale.ticks(4);
    for (i, v) in ticks.iter().enumerate() {
        let at = format!("left: {:.1}%", scale.share(*v) * 100.0);
        let Ok(tick) = doc.create_element(row, None, "span", &[("style", &at)]) else {
            return;
        };
        let last = i + 1 == ticks.len();
        let _ = doc.create_text(tick, None, &if last { format!("{v} {unit}") } else { v.to_string() });
    }
}

impl crate::samples::App for VisualizersDemo {
    fn frame(&mut self, doc: &mut Document, time: f64) {
        let seconds = (time - self.last).clamp(0.0, 0.1) as f32;
        self.last = time;
        let t = time as f32;
        self.show.step(t);
        self.cube(doc, seconds);
        for i in 0..VIEWS {
            let Some(view) = self.views[i] else { continue };
            let (look, show, gizmos) = (&mut self.looks[i], &mut self.show, &mut self.gizmos[i]);
            if HANDLED.contains(&i) {
                let input = doc.gizmo_input(view, User::FIRST);
                doc.draw3d(view, |d| {
                    if let Some(input) = input {
                        show.handles(i, t, &mut gizmos.frame(d, &input));
                    }
                    show.draw(i, t, &look.camera(), d);
                });
                doc.set_class(view, "over", gizmos.busy() || gizmos.hovered().is_some());
                // The view turns with the drags that no handle took.
                if gizmos.busy() {
                    doc.leave_orbit3d(view, User::FIRST);
                } else {
                    doc.orbit3d(view, User::FIRST, look);
                }
                continue;
            }
            if doc.orbit3d(view, User::FIRST, look).moved && i == CUBE {
                self.toward = None;
            }
            let camera = look.camera();
            doc.set_camera3d(view, camera);
            doc.draw3d(view, |d| show.draw(i, t, &camera, d));
        }
    }
}
