//! Handles for what [`show`](super::super::show) draws: a light's cone, a camera's planes, a curve's tangents, a dial, a
//! joint's limits, a slice. Each is several handles that change one value, and draws no more than those: draw what they
//! change after them, through [`GizmoFrame::draw`], and it's as this frame's drag left it.

use super::super::math::{add, along, cross, dot, scale, sub, unit};
use super::super::render3d::Frame3d;
use super::super::show::{Dial, Frustum, JointLimits, LightCone, Slice, Spline};
use super::super::{Stroke, Vec3};
use super::handles::{Grip, Held, degrees_of, moved, still};
use super::math::{beside, on_plane};
use super::transform::{Part, Step};
use super::{Edit, GizmoFrame, Handle, HandleStyle, Phase, TargetKind};

/// The least degrees that what's brightest in a light, and a joint's twist, are dragged to: at none, they and their handles
/// are gone, and there's no dragging them back.
const LEAST_DEG: f32 = 1.0;

/// A handle that turns one number, or slides it along a line.
#[derive(Clone, Copy)]
struct One {
    id: u64,
    part: u32,
    value: f32,
}

/// What a handle that isn't idle did to one number of `now`: `put` puts one there, and `to` is the new one.
fn edited<T: Clone + PartialEq>(held: &Held, now: &mut T, to: f32, put: impl Fn(&mut T, f32)) -> Option<Edit<T>> {
    if held.phase == Phase::Idle {
        return None;
    }
    let (mut was, mut next) = (now.clone(), now.clone());
    if !matches!(held.phase, Phase::Hovered) {
        put(&mut was, held.was[0][0]);
        put(&mut next, to);
    }
    Some(held.set(now, was, next))
}

/// `way` turned `deg` degrees toward `side`, both a unit long and square to each other.
fn toward(way: Vec3, side: Vec3, deg: f32) -> Vec3 {
    let (s, c) = deg.to_radians().sin_cos();
    add(scale(way, c), scale(side, s))
}

impl GizmoFrame<'_, '_, '_> {
    /// A number that grows as its handle at `at` slides the unit way `out`.
    fn slides(&mut self, one: One, at: Vec3, out: Vec3, style: &HandleStyle) -> Held {
        let grip = Grip {
            like: Part::MoveAxis(0),
            at,
            axes: [out; 3],
            value: [[one.value, 0.0, 0.0], [0.0; 3]],
            reach: None,
        };
        self.hold(one.id, one.part, style, grip)
    }

    /// A number that grows as its handle goes round `center`, `reach` off it: counterclockwise as seen from the tip of
    /// `axis`.
    fn turns(&mut self, one: One, center: Vec3, axis: Vec3, reach: f32, style: &HandleStyle) -> Held {
        let grip = Grip {
            like: Part::TurnAxis(0),
            at: center,
            axes: [axis; 3],
            value: [[one.value, 0.0, 0.0], [0.0; 3]],
            reach: Some(reach),
        };
        self.hold(one.id, one.part, style, grip)
    }

    /// Whether handle `part` of `id` is being dragged.
    fn takes(&self, id: u64, part: u32) -> bool {
        self.kit.grab.as_ref().is_some_and(|g| g.handle == Handle { id, part })
    }

    /// Handles on a light's cone ([`LightCone`]): one in the middle of its mouth for how far it reaches, four round its edge
    /// for how wide it is, and four more round its brightest part when it has one, which stays inside the rest.
    ///
    /// ```
    /// # extern crate ruin_paint as ruin;
    /// # use ruin::paint::view3d::gizmo::{GizmoInput, Gizmos, HandleStyle};
    /// # use ruin::paint::view3d::{Camera, Color, Stroke, View3d, show::LightCone};
    /// # let camera = Camera::orbit([0.0; 3], 30.0, 25.0, 12.0);
    /// # let (mut gizmos, mut view, input) = (Gizmos::default(), View3d::new(camera), GizmoInput::new(camera, [800.0, 600.0]));
    /// let mut lamp = LightCone::new([0.0, 3.0, 0.0], [0.0, -1.0, 0.0], 4.0, 52.0).inner(30.0);
    /// // Each frame:
    /// view.record(|d| {
    ///     let mut g = gizmos.frame(d, &input);
    ///     let edit = g.light_cone(1, &mut lamp, &HandleStyle::default());
    ///     g.draw().no_fill().stroke(Stroke::px(1.5).color(Color::from_hex(0xffc857))).light_cone(&lamp);
    ///     if let Some(before) = edit.finished(lamp) {
    ///         // One undo step: from `before` to `lamp`.
    ///     }
    /// });
    /// ```
    pub fn light_cone(&mut self, id: u64, light: &mut LightCone, style: &HandleStyle) -> Edit<LightCone> {
        let mut edit = still(*light);
        let Some(way) = light.aim() else { return edit };
        let at = light.at;
        // Two of its handles are level with it.
        let u = beside(way);
        let v = cross(way, u);

        let one = One {
            id,
            part: 0,
            value: light.range,
        };
        let held = self.slides(one, along(at, way, light.range), way, style);
        let was = held.was[0][0];
        // A light that reaches nowhere has no way to be dragged back from.
        let least = (was * 0.01).max(1e-4);
        let to = (was + held.by(style.step, was, dot(held.amount, way))).max(least);
        edit = edited(&held, light, to, |l, v| l.range = v).unwrap_or(edit);
        let tip = along(at, way, light.range);
        self.knob(id, 0, tip, way, style);
        self.told(&held, tip, style, || format!("{:.2}", light.range));

        let has_inner = light.inner_deg > 0.0;
        for inner in [false, true] {
            if inner && !has_inner {
                break;
            }
            for i in 0..4 {
                let part = 1 + i + if inner { 4 } else { 0 };
                // Those of the brightest part are between the others, so that they're apart when it's as wide.
                let (s, c) = ((i as f32 + if inner { 0.5 } else { 0.0 }) * std::f32::consts::FRAC_PI_2).sin_cos();
                let side = add(scale(u, c), scale(v, s));
                let one = One {
                    id,
                    part,
                    value: if inner { light.inner_deg } else { light.angle_deg },
                };
                let held = self.turns(one, at, cross(way, side), light.range, style);
                let was = held.was[0][0];
                let to = was + held.by(style.turn_step, was, 2.0 * held.amount[0].to_degrees());
                let (least, most) = if inner {
                    (LEAST_DEG, light.angle_deg.max(LEAST_DEG))
                } else {
                    (light.inner_deg.clamp(LEAST_DEG, 360.0), 360.0)
                };
                let put = |l: &mut LightCone, v: f32| *(if inner { &mut l.inner_deg } else { &mut l.angle_deg }) = v;
                edit = edited(&held, light, to.clamp(least, most), put).unwrap_or(edit);
                let now = if inner { light.inner_deg } else { light.angle_deg };
                let out = toward(way, side, now.clamp(0.0, 360.0) / 2.0);
                let rim = along(at, out, light.range);
                self.knob(id, part, rim, cross(cross(way, side), out), style);
                self.told(&held, rim, style, || degrees_of(now));
            }
        }
        edit
    }

    /// Handles on what a camera sees ([`Frustum`]): in the middle of its nearest and its farthest picture, and of what's in
    /// focus when it has that, which slide to and fro and stop at each other, and on the four sides of the farthest, which
    /// change how high it sees (its degrees, or an orthographic one's height) and how wide its picture is for that.
    pub fn frustum(&mut self, id: u64, seen: &mut Frustum, style: &HandleStyle) -> Edit<Frustum> {
        let mut edit = still(*seen);
        let near = seen.camera.near;
        let ok = seen.far > near && seen.picture(seen.far).is_some();
        let Some([right, up, forward]) = Frame3d::axes(&seen.camera).filter(|_| ok) else {
            return edit;
        };
        let eye = seen.camera.eye;
        for part in 0..3 {
            let depth = |s: &Frustum| match part {
                0 => Some(s.camera.near),
                1 => Some(s.far),
                _ => s.focus,
            };
            let Some(value) = depth(seen) else { continue };
            let held = self.slides(One { id, part, value }, along(eye, forward, value), forward, style);
            let was = held.was[0][0];
            let to = was + held.by(style.step, was, dot(held.amount, forward));
            let (focus, near, far) = (seen.focus, seen.camera.near, seen.far);
            let to = match part {
                0 => to.min(focus.unwrap_or(far)).min(far * 0.99).max(was.min(far * 1e-3)),
                1 => to.max(focus.unwrap_or(near)).max(near * 1.01),
                _ => to.min(far).max(near),
            };
            edit = edited(&held, seen, to, |s, v| match part {
                0 => s.camera.near = v,
                1 => s.far = v,
                _ => s.focus = Some(v),
            })
            .unwrap_or(edit);
            let now = depth(seen).unwrap_or(value);
            let at = along(eye, forward, now);
            self.knob(id, part, at, forward, style);
            self.told(&held, at, style, || format!("{now:.2}"));
        }
        // Its height, or its degrees with none, and half as high as its farthest picture is for that.
        let tall = |s: &Frustum| s.camera.height.unwrap_or(s.camera.fov_deg);
        let far = seen.far;
        let flat = seen.camera.height.is_some();
        let half = |tall: f32| match flat {
            true => tall / 2.0,
            false => far * (tall.to_radians() / 2.0).tan(),
        };
        let middle = along(eye, forward, seen.far);
        for (i, out) in [up, scale(up, -1.0), right, scale(right, -1.0)].into_iter().enumerate() {
            let (part, wide) = (3 + i as u32, i > 1);
            let high = half(tall(seen));
            let one = One {
                id,
                part,
                value: if wide { seen.aspect } else { tall(seen) },
            };
            let off = |value: f32| if wide { high * value } else { half(value) };
            let held = self.slides(one, along(middle, out, off(one.value)), out, style);
            let was = off(held.was[0][0]);
            // No flatter than a hundredth of how far it sees, or of its height.
            let least = if wide { high * 0.01 } else { seen.far * 0.01 };
            let to = (was + held.by(style.step, was, dot(held.amount, out))).max(least);
            let to = match (wide, flat) {
                (true, _) => to / high,
                (_, true) => to * 2.0,
                _ => 2.0 * to.atan2(far).to_degrees(),
            };
            edit = edited(&held, seen, to, |s, v| match (wide, flat) {
                (true, _) => s.aspect = v,
                (_, true) => s.camera.height = Some(v),
                _ => s.camera.fov_deg = v,
            })
            .unwrap_or(edit);
            let at = along(middle, out, if wide { high * seen.aspect } else { half(tall(seen)) });
            self.knob(id, part, at, out, style);
            self.told(&held, at, style, || match (wide, seen.camera.height) {
                (true, _) => format!("{:.2} : 1", seen.aspect),
                (_, Some(h)) => format!("{h:.2}"),
                _ => degrees_of(seen.camera.fov_deg),
            });
        }
        edit
    }

    /// Handles on a curve ([`Spline`]): one on each of its points, and smaller ones on the tangents either side, with a line
    /// to them, which keep to each other as the point's [`Tangents`](super::super::show::Tangents) say. They're dragged on
    /// the plane with normal `on` (the ground's, for a road), or, with `None`, across the screen. A corner's tangents, which
    /// have no length, have no handles.
    pub fn spline(&mut self, id: u64, spline: &mut Spline, on: Option<Vec3>, style: &HandleStyle) -> Edit<Spline> {
        let mut edit = None;
        let small = HandleStyle {
            size: style.size * 0.7,
            ..*style
        };
        let normal = on.and_then(unit);
        let count = spline.knots.len();
        for i in 0..count {
            for (side, style) in [(1, &small), (2, &small), (0, style)] {
                let part = i as u32 * 3 + side;
                let knot = spline.knots[i];
                let off = match side {
                    0 => [0.0; 3],
                    1 => knot.before,
                    _ => knot.after,
                };
                // The ends of an open one have nothing beyond them for a tangent to pull.
                let past = !spline.closed && (side == 1 && i == 0 || side == 2 && i + 1 == count);
                let gone = side != 0 && off == [0.0; 3] && !self.takes(id, part);
                if past || gone {
                    continue;
                }
                let at = add(knot.at, off);
                let grip = Grip {
                    like: if normal.is_some() {
                        Part::MovePlane(0)
                    } else {
                        Part::MoveView
                    },
                    at,
                    axes: [normal.unwrap_or([0.0; 3]); 3],
                    value: if side == 0 {
                        [knot.at, [0.0; 3]]
                    } else {
                        [knot.before, knot.after]
                    },
                    reach: None,
                };
                let held = self.hold(id, part, style, grip);
                let (mut was, mut to) = (knot, knot);
                if side == 0 {
                    was.at = held.was[0];
                    to.at = self.shifted(&held, was.at, normal, style.step);
                } else {
                    [was.before, was.after] = held.was;
                    let from = held.was[side as usize - 1];
                    // Steps are the scene's, as the point's are, not steps from the point.
                    let there = self.shifted(&held, add(knot.at, from), normal, style.step);
                    let pull = sub(there, knot.at);
                    to = if side == 1 {
                        was.pull_before(pull)
                    } else {
                        was.pull_after(pull)
                    };
                }
                if held.phase != Phase::Idle {
                    let one = held.set(&mut spline.knots[i], was, to);
                    let mut before = spline.clone();
                    before.knots[i] = one.before;
                    edit = Some(Edit {
                        phase: one.phase,
                        changed: one.changed,
                        before,
                    });
                }
                let knot = spline.knots[i];
                let now = match side {
                    0 => knot.at,
                    1 => add(knot.at, knot.before),
                    _ => add(knot.at, knot.after),
                };
                if side != 0
                    && let Some((_, color)) = self.lit(id, part, style)
                {
                    self.on_top(|d| {
                        d.stroke(Stroke::px(1.2).color(color.with_alpha(color.a * 0.7)));
                        d.segment(knot.at, now);
                    });
                }
                self.knob(id, part, now, normal.unwrap_or([0.0, 1.0, 0.0]), style);
                let first = match side {
                    0 => held.was[0],
                    _ => add(knot.at, held.was[side as usize - 1]),
                };
                self.told(&held, now, style, || moved(sub(now, first)));
            }
        }
        edit.unwrap_or_else(|| still(spline.clone()))
    }

    /// Where a drag on the plane with unit normal `normal`, or across the screen, takes what was at `was`.
    fn shifted(&self, held: &Held, was: Vec3, normal: Option<Vec3>, step: Step) -> Vec3 {
        match normal {
            Some(n) => {
                let u = beside(n);
                [u, cross(n, u)].iter().fold(was, |to, &a| {
                    along(to, a, held.by(step, dot(was, a), dot(held.amount, a)))
                })
            }
            None => [0, 1, 2].map(|k| was[k] + held.by(step, was[k], held.amount[k])),
        }
    }

    /// Handles at both ends of a turn ([`Dial`]): the one at its far end turns on past a whole turn, and the one at its
    /// start leaves the far end where it is.
    pub fn dial(&mut self, id: u64, dial: &mut Dial, style: &HandleStyle) -> Edit<Dial> {
        let mut edit = still(*dial);
        let Some([axis, zero, quarter]) = dial.axes() else {
            return edit;
        };
        let (center, r) = (dial.center, dial.radius);
        for part in [1, 0] {
            let start = part == 1;
            let value = if start { dial.start_deg } else { dial.turn_deg };
            let held = self.turns(One { id, part, value }, center, axis, r, style);
            let was = held.was[0][0];
            let to = was + held.by(style.turn_step, was, held.amount[0].to_degrees());
            edit = edited(&held, dial, to, |d, v| {
                if start {
                    d.turn_deg += d.start_deg - v;
                    d.start_deg = v;
                } else {
                    d.turn_deg = v;
                }
            })
            .unwrap_or(edit);
            // The start's is nearer in, so that neither hides the other when there's no turn, or a whole one.
            let deg = dial.start_deg + if start { 0.0 } else { dial.turn_deg };
            let at = along(center, toward(zero, quarter, deg), if start { r } else { r * 1.15 });
            self.knob(id, part, at, toward(zero, quarter, deg + 90.0), style);
            let now = if start { dial.start_deg } else { dial.turn_deg };
            self.told(&held, at, style, || degrees_of(now));
        }
        edit
    }

    /// Handles on how far a joint may turn ([`JointLimits`]): four round the cone it swings in, those across from each other
    /// changing the same of its two `swing_deg`, and two on the slice of its twist, when it has any. `pose` is where its
    /// bone is, as for [`Draw3d::joint`](super::super::Draw3d::joint), which has that slice there.
    pub fn joint(
        &mut self,
        id: u64,
        joint: &mut JointLimits,
        pose: Option<(Vec3, f32)>,
        style: &HandleStyle,
    ) -> Edit<JointLimits> {
        let mut edit = still(*joint);
        let Some([way, u, v]) = joint.axes() else { return edit };
        let (at, long) = (joint.at, joint.length);
        for i in 0..4u32 {
            let k = (i % 2) as usize;
            let side = scale([u, v][k], if i < 2 { 1.0 } else { -1.0 });
            let one = One {
                id,
                part: i,
                value: joint.swing_deg[k],
            };
            let held = self.turns(one, at, cross(way, side), long, style);
            let was = held.was[0][0];
            let to = was + held.by(style.turn_step, was, held.amount[0].to_degrees());
            edit = edited(&held, joint, to.clamp(0.0, 180.0), |j, v| j.swing_deg[k] = v).unwrap_or(edit);
            let now = joint.swing_deg[k];
            let out = toward(way, side, now.clamp(0.0, 180.0));
            let rim = along(at, out, long);
            self.knob(id, i, rim, cross(cross(way, side), out), style);
            self.told(&held, rim, style, || degrees_of(now));
        }
        if joint.twist_deg[1] > joint.twist_deg[0] {
            let ([bone, zero], mid, r) = joint.twisted(pose.map(|p| p.0), [way, u]);
            let quarter = cross(bone, zero);
            for k in 0..2usize {
                let part = 4 + k as u32;
                let [least, most] = joint.twist_deg;
                let one = One {
                    id,
                    part,
                    value: joint.twist_deg[k],
                };
                let held = self.turns(one, mid, bone, r, style);
                let was = held.was[0][0];
                let to = was + held.by(style.turn_step, was, held.amount[0].to_degrees());
                // Neither past the other, nor more than once round from it.
                let to = match k {
                    0 => to.min(most - LEAST_DEG).max(most - 360.0),
                    _ => to.max(least + LEAST_DEG).min(least + 360.0),
                };
                edit = edited(&held, joint, to, |j, v| j.twist_deg[k] = v).unwrap_or(edit);
                let now = joint.twist_deg[k];
                let end = along(mid, toward(zero, quarter, now), r);
                self.knob(id, part, end, toward(zero, quarter, now + 90.0), style);
                self.told(&held, end, style, || degrees_of(now));
            }
        }
        edit
    }

    /// A cut through a box ([`Slice`]) that's dragged along its axis by any of its edge, or by the knob in the middle of one,
    /// from one side of the box to the other.
    pub fn slice(&mut self, id: u64, slice: &mut Slice, style: &HandleStyle) -> Edit<Slice> {
        let edit = still(*slice);
        let k = slice.axis.min(2);
        let [lo, hi] = [0, 1].map(|i| slice.bounds[i][k]);
        if !(slice.at.is_finite() && slice.bounds.iter().flatten().all(|v| v.is_finite())) {
            return edit;
        }
        let mut out = [0.0; 3];
        out[k] = 1.0;
        let knob = |s: &Slice| {
            let [corner, u, _] = s.sheet();
            add(corner, scale(u, 0.5))
        };
        let value = slice.at.clamp(lo.min(hi), lo.max(hi));
        // It goes as far as the pointer does where it was taken, which may be nearer than the knob or farther off.
        let [corner, u, v] = slice.sheet();
        let grab = (self.kit.grab.as_ref()).filter(|g| g.handle == Handle { id, part: 0 });
        let taken = match grab.and_then(|g| g.start.as_ref()) {
            Some(start) => Some(start.pivot),
            None => (self.view.zip(grab.map(|g| g.at).or(self.input.at)))
                .and_then(|(view, at)| on_plane(&view, at, corner, out))
                .map(|p| {
                    let on = |s: Vec3| (dot(p, s) / dot(s, s)).clamp(0.0, 1.0);
                    add(corner, add(scale(u, on(u)), scale(v, on(v))))
                })
                .filter(|p| p.iter().all(|c| c.is_finite())),
        };
        let held = self.slides(
            One { id, part: 0, value },
            taken.unwrap_or_else(|| knob(slice)),
            out,
            style,
        );
        let was = held.was[0][0];
        let to = was + held.by(style.step, was, held.amount[k]);
        let edit = edited(&held, slice, to.clamp(lo.min(hi), lo.max(hi)), |s, v| s.at = v).unwrap_or(edit);
        let [corner, u, v] = slice.sheet();
        let round = [corner, add(corner, u), add(add(corner, u), v), add(corner, v), corner];
        if let Some((handle, color)) = self.lit(id, 0, style) {
            self.on_top(|d| {
                d.no_fill().stroke(Stroke::px(1.5).color(color));
                d.polygon(&round[..4]);
            });
            for i in 0..4 {
                self.target(handle, 1, TargetKind::Line(1.5), [round[i], round[i + 1]]);
            }
        }
        let at = knob(slice);
        self.knob(id, 0, at, out, style);
        self.told(&held, at, style, || format!("{:.2}", slice.at));
        edit
    }
}
