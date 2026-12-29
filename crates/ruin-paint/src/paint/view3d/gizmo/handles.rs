//! Handles for an app's own gizmos: a point dragged along a line, on a plane or across the screen, an angle round a ring,
//! a ball's radius, a box's sides, and a rectangle drawn over the view to pick what's in it.

use super::super::super::Color;
use super::super::piece::{add, cross, dot, scale, sub, unit};
use super::super::render3d::Frame3d;
use super::super::scene::Transform;
use super::super::{Px, Stroke, Vec3, World};
use super::math::{beside, inside};
use super::transform::{Part, Step, StepsWhen, TransformGizmo, begin, drag, place, stepped};
use super::{Edit, GizmoFrame, Handle, Look, Phase, Solid, TargetKind};

/// What a handle looks like.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HandleShape {
    /// A disc that faces the camera.
    #[default]
    Dot,
    Cube,
    /// Pointing the way it's dragged, or out of the plane it's dragged on.
    Cone,
}

/// How a handle of an app's own looks and steps.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HandleStyle {
    pub shape: HandleShape,
    /// How wide it is, in pixels, however far off.
    pub size: f32,
    pub color: Color,
    /// While it's hovered or dragged.
    pub hot: Color,
    /// What it's dragged by, in scene units: 0 for no steps.
    pub step: Step,
    /// What it's turned by, in degrees: 0 for no steps.
    pub turn_step: Step,
    pub when: StepsWhen,
    /// How high the amount is written under it as it's dragged, in pixels, or 0 for not at all.
    pub readout: f32,
}

impl Default for HandleStyle {
    fn default() -> HandleStyle {
        HandleStyle {
            shape: HandleShape::Dot,
            size: 10.0,
            color: Color::from_hex(0xe8ebf0),
            hot: Color::from_hex(0xffd23f),
            step: Step::By(0.0),
            turn_step: Step::By(0.0),
            when: StepsWhen::Held,
            readout: 13.0,
        }
    }
}

/// How a handle at `at` is dragged: as `like` is with `axes`.
pub(super) struct Grip {
    pub(super) like: Part,
    pub(super) at: Vec3,
    pub(super) axes: [Vec3; 3],
    /// What it holds.
    pub(super) value: [Vec3; 2],
    /// A ring's radius.
    pub(super) reach: Option<f32>,
}

/// A handle this frame.
pub(super) struct Held {
    pub(super) phase: Phase,
    /// What it had when its drag began.
    pub(super) was: [Vec3; 2],
    /// How far it was dragged, and whether in steps.
    pub(super) amount: Vec3,
    steps: bool,
}

impl Held {
    /// `by` from `at`, held to `step` if the drag goes in steps.
    pub(super) fn by(&self, step: Step, at: f32, by: f32) -> f32 {
        if self.steps { stepped(step, at, by) } else { by }
    }

    pub(super) fn drags(&self) -> bool {
        !matches!(self.phase, Phase::Idle | Phase::Hovered | Phase::Began)
    }

    /// Puts what the drag makes of a value into `now`.
    pub(super) fn set<T: Clone + PartialEq>(&self, now: &mut T, was: T, to: T) -> Edit<T> {
        let mut edit = Edit {
            phase: self.phase,
            changed: false,
            before: if self.phase.idle() { now.clone() } else { was.clone() },
        };
        if self.drags() {
            let to = if self.phase == Phase::Cancelled { was } else { to };
            edit.changed = *now != to;
            *now = to;
        }
        edit
    }
}

impl GizmoFrame<'_, '_, '_> {
    /// A handle at `at` that's dragged along the line that goes `along` through it.
    pub fn axis(&mut self, id: u64, at: &mut Vec3, along: Vec3, style: &HandleStyle) -> Edit<Vec3> {
        let Some(a) = unit(along) else { return still(*at) };
        let held = self.hold(
            id,
            0,
            style,
            Grip {
                like: Part::MoveAxis(0),
                at: *at,
                axes: [a; 3],
                value: [*at, a],
                reach: None,
            },
        );
        let [was, way] = held.was;
        let by = held.by(style.step, dot(was, way), dot(held.amount, way));
        let edit = held.set(at, was, add(was, scale(way, by)));
        self.knob(id, 0, *at, a, style);
        self.told(&held, *at, style, || format!("{by:.2}"));
        edit
    }

    /// A handle at `at` that's dragged on the plane through it with normal `normal`.
    pub fn plane(&mut self, id: u64, at: &mut Vec3, normal: Vec3, style: &HandleStyle) -> Edit<Vec3> {
        let Some(n) = unit(normal) else { return still(*at) };
        let held = self.hold(
            id,
            0,
            style,
            Grip {
                like: Part::MovePlane(0),
                at: *at,
                axes: [n; 3],
                value: [*at, n],
                reach: None,
            },
        );
        let [was, n0] = held.was;
        let u = beside(n0);
        let to = [u, cross(n0, u)].iter().fold(was, |to, &a| {
            add(to, scale(a, held.by(style.step, dot(was, a), dot(held.amount, a))))
        });
        let edit = held.set(at, was, to);
        self.knob(id, 0, *at, n, style);
        self.told(&held, *at, style, || moved(sub(to, was)));
        edit
    }

    /// A handle at `at` that's dragged across the screen, as far from the camera as it is.
    pub fn point(&mut self, id: u64, at: &mut Vec3, style: &HandleStyle) -> Edit<Vec3> {
        let held = self.hold(
            id,
            0,
            style,
            Grip {
                like: Part::MoveView,
                at: *at,
                axes: [[0.0; 3]; 3],
                value: [*at, [0.0; 3]],
                reach: None,
            },
        );
        let was = held.was[0];
        let to = [0, 1, 2].map(|k| was[k] + held.by(style.step, was[k], held.amount[k]));
        let edit = held.set(at, was, to);
        self.knob(id, 0, *at, [0.0, 1.0, 0.0], style);
        self.told(&held, *at, style, || moved(sub(to, was)));
        edit
    }

    /// A ring round `center`, square to `axis` and `radius` scene units round, that's dragged round to turn `degrees`:
    /// counterclockwise looking down the axis at it, and past a full turn. A knob on it is at the angle, from the
    /// direction [`Draw3d::arc`](super::super::Draw3d::arc) starts from.
    pub fn ring(
        &mut self,
        id: u64,
        center: Vec3,
        axis: Vec3,
        radius: f32,
        degrees: &mut f32,
        style: &HandleStyle,
    ) -> Edit<f32> {
        let (Some(n), true) = (unit(axis), radius > 0.0 && radius.is_finite() && degrees.is_finite()) else {
            return still(*degrees);
        };
        let value = [[*degrees, 0.0, 0.0], [0.0; 3]];
        let held = self.hold(
            id,
            0,
            style,
            Grip {
                like: Part::TurnAxis(0),
                at: center,
                axes: [n; 3],
                value,
                reach: Some(radius),
            },
        );
        let was = held.was[0][0];
        let edit = held.set(
            degrees,
            was,
            was + held.by(style.turn_step, was, held.amount[0].to_degrees()),
        );
        let from = beside(n);
        let side = cross(n, from);
        let at = |deg: f32| {
            let (s, c) = deg.to_radians().sin_cos();
            add(center, scale(add(scale(from, c), scale(side, s)), radius))
        };
        if let Some((handle, color)) = self.lit(id, 0, style) {
            self.on_top(|d| {
                d.no_fill().stroke(Stroke::px(2.5).color(color));
                d.arc(center, World(radius), 0.0, 360.0).normal(n).from(from);
            });
            for i in 0..RING {
                let [a, b] = [i, i + 1].map(|i| at(i as f32 * 360.0 / RING as f32));
                self.target(handle, 1, TargetKind::Line(1.5), [a, b]);
            }
        }
        self.knob(id, 0, at(*degrees), n, style);
        self.told(&held, at(*degrees), style, || degrees_of(*degrees));
        edit
    }

    /// A ball round `center`, with handles on its six sides that change its `radius`: how far a light or a sound
    /// reaches.
    pub fn radius(&mut self, id: u64, center: Vec3, radius: &mut f32, style: &HandleStyle) -> Edit<f32> {
        let mut edit = still(*radius);
        if !(*radius >= 0.0 && radius.is_finite()) {
            return edit;
        }
        for side in 0..6 {
            let out = way(side);
            let at = add(center, scale(out, *radius));
            let value = [[*radius, 0.0, 0.0], [0.0; 3]];
            let held = self.hold(
                id,
                side,
                style,
                Grip {
                    like: Part::MoveAxis(0),
                    at,
                    axes: [out; 3],
                    value,
                    reach: None,
                },
            );
            let was = held.was[0][0];
            let to = (was + held.by(style.step, was, dot(held.amount, out))).max(0.0);
            let one = held.set(radius, was, to);
            self.told(&held, add(center, scale(out, *radius)), style, || {
                format!("{:.2}", *radius)
            });
            if one.phase != Phase::Idle {
                edit = one;
            }
        }
        let color = if edit.phase == Phase::Idle {
            style.color
        } else {
            style.hot
        };
        let r = *radius;
        self.on_top(|d| {
            d.no_fill()
                .stroke(Stroke::px(1.5).color(color.with_alpha(color.a * 0.7)));
            for k in 0..3 {
                d.arc(center, World(r), 0.0, 360.0).normal(way(k * 2));
            }
        });
        for side in 0..6 {
            self.knob(id, side, add(center, scale(way(side), r)), way(side), style);
        }
        edit
    }

    /// A box from `bounds[0]` to `bounds[1]`, moved, turned and scaled by `place`, with a handle on each side that
    /// moves that side: a trigger, a collider, a room. A side stops at the one across from it.
    pub fn bounds(
        &mut self,
        id: u64,
        place: &Transform,
        bounds: &mut [Vec3; 2],
        style: &HandleStyle,
    ) -> Edit<[Vec3; 2]> {
        let mut edit = still(*bounds);
        if !place.valid() || !bounds.iter().flatten().all(|v| v.is_finite()) {
            return edit;
        }
        let put = super::super::Placement::from(*place);
        let side_at = |b: &[Vec3; 2], side: u32| {
            let mut p = scale(add(b[0], b[1]), 0.5);
            let k = (side / 2) as usize;
            p[k] = b[usize::from(side.is_multiple_of(2))][k];
            put.put(p)
        };
        for side in 0..6u32 {
            let (k, high) = ((side / 2) as usize, usize::from(side.is_multiple_of(2)));
            // A scene unit along the axis is this many of the box's own.
            let out = sub(put.put(way(side)), put.put([0.0; 3]));
            let grows = super::super::len(out);
            let Some(out) = unit(out) else { continue };
            let held = self.hold(
                id,
                side,
                style,
                Grip {
                    like: Part::MoveAxis(0),
                    at: side_at(bounds, side),
                    axes: [out; 3],
                    value: *bounds,
                    reach: None,
                },
            );
            let was = held.was;
            let sign = if high == 1 { 1.0 } else { -1.0 };
            let by = sign * dot(held.amount, out) / grows;
            let mut to = was;
            to[high][k] += held.by(style.step, was[high][k], by);
            to[high][k] = match high {
                1 => to[1][k].max(was[0][k]),
                _ => to[0][k].min(was[1][k]),
            };
            let one = held.set(bounds, was, to);
            self.told(&held, side_at(bounds, side), style, || {
                format!("{:.2}", (bounds[1][k] - bounds[0][k]) * grows)
            });
            if one.phase != Phase::Idle {
                edit = one;
            }
        }
        let color = if edit.phase == Phase::Idle {
            style.color
        } else {
            style.hot
        };
        let corners = corners(bounds).map(|p| put.put(p));
        self.on_top(|d| {
            d.stroke(Stroke::px(1.5).color(color.with_alpha(color.a * 0.7)));
            for [a, b] in EDGES {
                d.segment(corners[a], corners[b]);
            }
        });
        for side in 0..6 {
            let out = sub(put.put(way(side)), put.put([0.0; 3]));
            self.knob(id, side, side_at(bounds, side), out, style);
        }
        edit
    }

    /// A rectangle dragged over the view from where no handle is, to pick what's in it: `None` until a press. Ask it
    /// what it holds as it's dragged, or once it's [`Phase::Ended`]; a press let go where it was is a
    /// [click](Marquee::click). While there may be one, the view's empty parts take the pointer from the app's own
    /// drags, so call it only when a drag there isn't for the camera.
    pub fn marquee(&mut self, id: u64, color: Color) -> Option<Marquee> {
        let view = self.view?;
        let handle = Handle { id, part: 0 };
        let [w, h] = self.input.size;
        let start = self.kit.next_points.len();
        self.kit.next_points.extend([[0.0, 0.0], [w, 0.0], [w, h], [0.0, h]]);
        self.kit.next.push(super::Target {
            handle,
            rank: u8::MAX,
            depth: f32::INFINITY,
            points: start..start + 4,
            kind: TargetKind::Fill,
        });
        let called_off = self.kit.called_off;
        let ended = self.ended;
        let g = self.kit.grab.as_mut().filter(|g| g.handle == handle)?;
        g.seen = true;
        let fresh = g.start.is_none();
        if fresh {
            g.start = Some(super::Start::default());
        }
        let marquee = Marquee {
            phase: match (called_off, fresh, ended) {
                (true, ..) => Phase::Cancelled,
                (_, true, _) => Phase::Began,
                (_, _, true) => Phase::Ended,
                _ => Phase::Dragging,
            },
            from: g.from,
            to: g.last,
            click: !g.moved,
            view,
        };
        if marquee.phase == Phase::Dragging && g.moved {
            // On a plane just past the nearest the camera sees, where nothing is in front of it.
            let z = view.near * 2.0;
            let [lo, hi] = marquee.rect();
            let at = |x: f32, y: f32| {
                let [from, ray] = view.ray([x, y]);
                add(from, scale(ray, z / dot(ray, view.forward)))
            };
            let corners = [at(lo[0], lo[1]), at(hi[0], lo[1]), at(hi[0], hi[1]), at(lo[0], hi[1])];
            self.on_top(|d| {
                d.fill(color.with_alpha(color.a * 0.15))
                    .stroke(Stroke::px(1.0).color(color));
                d.polygon(&corners);
            });
        }
        Some(marquee)
    }

    /// The state of handle `part` of `id`, taken by `grip`.
    pub(super) fn hold(&mut self, id: u64, part: u32, style: &HandleStyle, grip: Grip) -> Held {
        let Grip {
            like,
            at,
            axes,
            value,
            reach,
        } = grip;
        let handle = Handle { id, part };
        let mut held = Held {
            phase: Phase::Idle,
            was: value,
            amount: [0.0; 3],
            steps: (style.when == StepsWhen::Held) == self.input.step_key,
        };
        if self.kit.grab.is_none() {
            if self.kit.hot == Some(handle) {
                held.phase = Phase::Hovered;
            }
            return held;
        }
        let gizmo = TransformGizmo::default();
        let Some(view) = self.view else { return held };
        let place = place(&view, id, at, axes, axes, &gizmo);
        let Some(grab) = self.kit.grab.as_mut().filter(|g| g.handle == handle) else {
            return held;
        };
        let Some(mut place) = place else { return held };
        grab.seen = true;
        if let Some(r) = reach {
            place.size = r;
        }
        let Some(start) = &mut grab.start else {
            let mut start = begin(
                &view,
                like,
                grab.at,
                &place,
                &TransformGizmo {
                    tool: super::Tool::Rotate,
                    ..gizmo
                },
            );
            start.was = value;
            grab.start = Some(start);
            held.phase = Phase::Began;
            return held;
        };
        if self.kit.called_off {
            held.phase = Phase::Cancelled;
        } else {
            held.phase = if self.ended { Phase::Ended } else { Phase::Dragging };
            if grab.moved {
                drag(&view, like, grab.from, grab.at, start, &gizmo);
            }
        }
        held.was = start.was;
        held.amount = start.amount;
        held
    }

    /// Writes `text` under the handle at `at` while it's dragged.
    pub(super) fn told(&mut self, held: &Held, at: Vec3, style: &HandleStyle, text: impl FnOnce() -> String) {
        let Some(view) = self.view.filter(|_| style.readout > 0.0 && style.readout.is_finite()) else {
            return;
        };
        let z = view.view(at)[2];
        if held.phase != Phase::Dragging || z <= view.near {
            return;
        }
        let below = (0.5 * style.size + 1.5 * style.readout) / view.px_per_unit(z);
        self.label(sub(at, scale(view.up, below)), &text(), style.readout);
    }

    /// The handle and its color, or `None` while another is dragged.
    pub(super) fn lit(&self, id: u64, part: u32, style: &HandleStyle) -> Option<(Handle, Color)> {
        let handle = Handle { id, part };
        match self.look(handle) {
            Look::Idle => Some((handle, style.color)),
            Look::Hot => Some((handle, style.hot)),
            Look::Gone => None,
        }
    }

    /// Draws a handle at `at`, which points `along`.
    pub(super) fn knob(&mut self, id: u64, part: u32, at: Vec3, along: Vec3, style: &HandleStyle) {
        let Some(view) = self.view.filter(|_| style.size > 0.0 && style.size.is_finite()) else {
            return;
        };
        let z = view.view(at)[2];
        let Some((handle, color)) = self.lit(id, part, style).filter(|_| z > view.near) else {
            return;
        };
        let wide = style.size / view.px_per_unit(z);
        match style.shape {
            HandleShape::Dot => self.on_top(|d| {
                let edge = Color::rgba(0.04, 0.05, 0.07, 0.8 * color.a);
                d.fill(color).stroke(Stroke::px(1.5).color(edge));
                d.disc(at, Px(style.size / 2.0)).facing_camera();
            }),
            HandleShape::Cube => {
                let place = Transform {
                    translate: at,
                    rotate: super::math::facing(along),
                    scale: [wide; 3],
                };
                self.solid(Solid::Cube, place, color);
            }
            HandleShape::Cone => {
                let up = scale(unit(along).unwrap_or([0.0, 1.0, 0.0]), wide * 0.75);
                self.cone(sub(at, up), add(at, up), wide / 2.0, color);
            }
        }
        self.target(handle, 0, TargetKind::Line(style.size / 2.0), [at]);
    }
}

/// How a move is written.
pub(super) fn moved([x, y, z]: Vec3) -> String {
    format!("{x:.2}, {y:.2}, {z:.2}")
}

/// How an angle is written.
pub(super) fn degrees_of(deg: f32) -> String {
    format!("{deg:.1}°")
}

/// Pieces of a ring the pointer finds it by.
const RING: usize = 48;

/// The direction of side `side` of a box: +x, -x, +y and so on.
pub(super) fn way(side: u32) -> Vec3 {
    let mut v = [0.0; 3];
    v[(side / 2) as usize] = if side.is_multiple_of(2) { 1.0 } else { -1.0 };
    v
}

pub(super) fn still<T>(now: T) -> Edit<T> {
    Edit {
        phase: Phase::Idle,
        changed: false,
        before: now,
    }
}

/// The corners of a box, corner `i` on its high side along axis `k` where bit `k` is set.
fn corners([lo, hi]: &[Vec3; 2]) -> [Vec3; 8] {
    std::array::from_fn(|i| [0, 1, 2].map(|k| if i >> k & 1 == 1 { hi[k] } else { lo[k] }))
}

const EDGES: [[usize; 2]; 12] = [
    [0, 1],
    [2, 3],
    [4, 5],
    [6, 7],
    [0, 2],
    [1, 3],
    [4, 6],
    [5, 7],
    [0, 4],
    [1, 5],
    [2, 6],
    [3, 7],
];
/// Each side's corners, in order round it.
const SIDES: [[usize; 4]; 6] = [
    [0, 2, 6, 4],
    [1, 3, 7, 5],
    [0, 1, 5, 4],
    [2, 3, 7, 6],
    [0, 1, 3, 2],
    [4, 5, 7, 6],
];

/// A rectangle dragged over the view ([`GizmoFrame::marquee`]).
#[derive(Clone, Copy, Debug)]
pub struct Marquee {
    pub phase: Phase,
    /// Where it was pressed and where the pointer is, in pixels from the view's top left.
    pub from: [f32; 2],
    pub to: [f32; 2],
    click: bool,
    view: Frame3d,
}

impl Marquee {
    /// Whether the pointer hasn't left where it was pressed: let go there, it's a click.
    pub fn click(&self) -> bool {
        self.click
    }

    /// Its top left and bottom right.
    pub fn rect(&self) -> [[f32; 2]; 2] {
        [
            [0, 1].map(|i| self.from[i].min(self.to[i])),
            [0, 1].map(|i| self.from[i].max(self.to[i])),
        ]
    }

    /// Whether `point` of the scene is in it.
    pub fn holds(&self, point: Vec3) -> bool {
        let q = self.view.view(point);
        let [lo, hi] = self.rect();
        q[2] > self.view.near && {
            let p = self.view.screen(q);
            (0..2).all(|i| (lo[i]..=hi[i]).contains(&p[i]))
        }
    }

    /// Whether any of the box `bounds`, moved, turned and scaled by `place`, is in it. A model's box is
    /// [`Model3d::bounds`](super::super::Model3d::bounds).
    pub fn touches(&self, bounds: [Vec3; 2], place: &Transform) -> bool {
        let put = super::super::Placement::from(*place);
        let seen = corners(&bounds).map(|p| self.view.view(put.put(p)));
        let near = self.view.near;
        let rect = self.rect();
        let crosses = EDGES.iter().any(|&[a, b]| {
            let (mut a, mut b) = (seen[a], seen[b]);
            if a[2] < b[2] {
                std::mem::swap(&mut a, &mut b);
            }
            if a[2] <= near {
                return false;
            }
            if b[2] < near {
                // The part in front of the camera.
                b = add(a, scale(sub(b, a), (a[2] - near) / (a[2] - b[2])));
            }
            enters(rect, self.view.screen(a), self.view.screen(b))
        });
        // It may be all inside one side of the box.
        crosses
            || SIDES.iter().any(|side| {
                let quad = side.map(|i| seen[i]);
                quad.iter().all(|q| q[2] > near) && inside(&quad.map(|q| self.view.screen(q)), rect[0])
            })
    }
}

/// Whether any of the line from `a` to `b` is in the rectangle.
fn enters([lo, hi]: [[f32; 2]; 2], a: [f32; 2], b: [f32; 2]) -> bool {
    let (mut from, mut to) = (0.0f32, 1.0f32);
    for i in 0..2 {
        let d = b[i] - a[i];
        if d == 0.0 {
            if a[i] < lo[i] || a[i] > hi[i] {
                return false;
            }
            continue;
        }
        let (t, u) = ((lo[i] - a[i]) / d, (hi[i] - a[i]) / d);
        from = from.max(t.min(u));
        to = to.min(t.max(u));
    }
    from <= to
}
