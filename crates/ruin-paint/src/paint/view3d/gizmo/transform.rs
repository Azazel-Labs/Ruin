//! The move, rotate and scale gizmo.

use super::super::model::{spun, turn_round, turned};
use super::super::piece::{add, cross, dot, scale, sub, unit};
use super::math::{angle, beside, distance, on_axis, on_plane};
use super::*;
use crate::paint::view3d::len;

/// What a [`TransformGizmo`] does.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Tool {
    /// Arrows along the axes, squares on the planes between them, and a dot that moves it across the screen.
    #[default]
    Move,
    /// A ring round each axis, one round the direction looked in, and the ball between them, which turns it freely.
    Rotate,
    /// A box on each axis, squares that scale two, and a box in the middle that scales all three.
    Scale,
    /// Moving, turning and scaling at once.
    All,
}

/// Which way a gizmo's axes point.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[non_exhaustive]
pub enum Space {
    /// The scene's x, y and z.
    #[default]
    World,
    /// Those of what it moves; of several, the last one's.
    Local,
    /// Turned by a unit quaternion (x, y, z then w): a parent's, or a surface's.
    Turned([f32; 4]),
}

/// What several things turn and scale about.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Pivot {
    /// The middle of their places.
    #[default]
    Middle,
    /// The last of them: the one picked last, as editors have it.
    Last,
    /// Each about its own place. The gizmo is drawn in the middle.
    Own,
}

/// How moves are held to steps.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub enum Step {
    /// By so many scene units from where it was.
    By(f32),
    /// To the lines of a grid with cells so big.
    Grid(f32),
}

/// When drags are held to their steps.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum StepsWhen {
    /// While the key for it is held ([`GizmoInput::step_key`]).
    #[default]
    Held,
    /// Unless it is.
    NotHeld,
}

/// The steps drags are held to, and when.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Steps {
    pub moved: Step,
    /// Degrees.
    pub turned: f32,
    /// Shares of the size it was: 0.1 goes by tenths.
    pub scaled: f32,
    pub when: StepsWhen,
}

impl Default for Steps {
    fn default() -> Steps {
        Steps {
            moved: Step::By(0.5),
            turned: 15.0,
            scaled: 0.1,
            when: StepsWhen::Held,
        }
    }
}

/// How a transform gizmo looks and drags ([`GizmoFrame::transform`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TransformGizmo {
    pub tool: Tool,
    /// Which way it moves and turns. It scales along the axes of what it scales.
    pub space: Space,
    pub pivot: Pivot,
    pub steps: Steps,
    /// How long its arms are, in pixels, at any distance.
    pub size: f32,
    pub colors: GizmoColors,
    /// How big the amount dragged is written beside it, in pixels, or 0 for not at all.
    pub readout: f32,
    /// The axes nothing is moved along, turned round or scaled along, of those the gizmo is lined up with. The handles
    /// that would are left out, and with any locked so are those of no one axis: the middle, the ring facing the camera.
    /// An axis is locked when both its sides are.
    pub locked: Locked,
}

impl TransformGizmo {
    /// Whether `part` changes only what may be.
    fn allows(&self, part: Part) -> bool {
        match part {
            Part::MoveAxis(k) | Part::TurnAxis(k) | Part::ScaleAxis(k) => !self.locked.axis(k),
            Part::MovePlane(k) | Part::ScalePlane(k) => others(k).iter().all(|&k| !self.locked.axis(k)),
            Part::MoveView | Part::TurnView | Part::TurnFree | Part::ScaleAll => (0..3).all(|k| !self.locked.axis(k)),
        }
    }
}

impl Default for TransformGizmo {
    fn default() -> TransformGizmo {
        TransformGizmo {
            tool: Tool::Move,
            space: Space::World,
            pivot: Pivot::Middle,
            steps: Steps::default(),
            size: 90.0,
            colors: GizmoColors::default(),
            readout: 13.0,
            locked: Locked::NONE,
        }
    }
}

/// A transform gizmo's handles. Those of an axis or a plane have the axis, or the plane's normal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Part {
    MoveAxis(usize),
    MovePlane(usize),
    MoveView,
    TurnAxis(usize),
    TurnView,
    TurnFree,
    ScaleAxis(usize),
    ScalePlane(usize),
    ScaleAll,
}

impl Part {
    const ALL: [Part; 19] = [
        Part::MoveAxis(0),
        Part::MoveAxis(1),
        Part::MoveAxis(2),
        Part::MovePlane(0),
        Part::MovePlane(1),
        Part::MovePlane(2),
        Part::MoveView,
        Part::TurnAxis(0),
        Part::TurnAxis(1),
        Part::TurnAxis(2),
        Part::TurnView,
        Part::TurnFree,
        Part::ScaleAxis(0),
        Part::ScaleAxis(1),
        Part::ScaleAxis(2),
        Part::ScalePlane(0),
        Part::ScalePlane(1),
        Part::ScalePlane(2),
        Part::ScaleAll,
    ];

    fn code(self) -> u32 {
        Part::ALL.iter().position(|p| *p == self).unwrap_or(0) as u32
    }
}

/// Where a gizmo is this frame.
#[derive(Clone, Copy)]
pub(super) struct Place {
    id: u64,
    pivot: Vec3,
    axes: [Vec3; 3],
    /// Those of what it moves, which it scales along, and the turn that makes them.
    own: [Vec3; 3],
    turn: [f32; 4],
    /// Its size, and a pixel, in scene units.
    pub(super) size: f32,
    pixel: f32,
    /// From the pivot toward the eye.
    eye: Vec3,
}

/// The two axes beside `k`.
fn others(k: usize) -> [usize; 2] {
    [(k + 1) % 3, (k + 2) % 3]
}

/// How much of a handle shows at `c`, from none at `from` to all of it at `to`.
fn shows(c: f32, from: f32, to: f32) -> f32 {
    ((c - from) / (to - from)).clamp(0.0, 1.0)
}

/// Turn `q` as a unit quaternion.
fn even(q: [f32; 4]) -> [f32; 4] {
    let l = q.iter().map(|v| v * v).sum::<f32>().sqrt();
    if l > 0.0 {
        q.map(|v| v / l)
    } else {
        [0.0, 0.0, 0.0, 1.0]
    }
}

fn faded(c: Color, by: f32) -> Color {
    c.with_alpha(c.a * by)
}

/// `by` from `at`, held to `step`.
pub(super) fn stepped(step: Step, at: f32, by: f32) -> f32 {
    match step {
        Step::By(s) if s > 0.0 => (by / s).round() * s,
        Step::Grid(s) if s > 0.0 => ((at + by) / s).round() * s - at,
        _ => by,
    }
}

impl GizmoFrame<'_, '_, '_> {
    /// A gizmo that moves, turns or scales `item`, whose drags change it. `id` is the app's own, another for each gizmo
    /// drawn in the view and the same from frame to frame.
    pub fn transform(&mut self, id: u64, item: &mut Transform, gizmo: &TransformGizmo) -> Edit<Transform> {
        let edit = self.transforms(id, std::slice::from_mut(item), gizmo);
        let before = match edit.phase {
            Phase::Idle | Phase::Hovered => *item,
            _ => self.kit.before.first().copied().unwrap_or(*item),
        };
        Edit {
            phase: edit.phase,
            changed: edit.changed,
            before,
        }
    }

    /// A gizmo that moves, turns or scales all of `items` together. The last is the one [`Space::Local`] and
    /// [`Pivot::Last`] go by. When a drag that changed them ends, [`GizmoFrame::before`] has what they were.
    pub fn transforms(&mut self, id: u64, items: &mut [Transform], gizmo: &TransformGizmo) -> Edit<()> {
        let mut edit = Edit::default();
        let (Some(view), Some(last)) = (self.view, items.last().copied()) else {
            return edit;
        };
        if !items.iter().all(Transform::valid) || !(gizmo.size > 0.0 && gizmo.size.is_finite()) {
            return edit;
        }
        let pivot = match gizmo.pivot {
            Pivot::Last => last.translate,
            // From the last, so it holds far from the scene's origin.
            _ => add(
                last.translate,
                scale(
                    (items.iter()).fold([0.0; 3], |s, i| add(s, sub(i.translate, last.translate))),
                    1.0 / items.len() as f32,
                ),
            ),
        };
        let turned_by = |q| [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]].map(|a| spun(even(q), a));
        let own = turned_by(last.rotate);
        let axes = match gizmo.space {
            Space::World => turned_by([0.0, 0.0, 0.0, 1.0]),
            Space::Local => own,
            Space::Turned(q) => turned_by(q),
        };
        let Some(mut place) = place(&view, id, pivot, axes, own, gizmo) else {
            return edit;
        };

        place.turn = even(last.rotate);
        let held = (self.kit.grab.as_ref())
            .filter(|g| g.handle.id == id)
            .and_then(|g| Part::ALL.get(g.handle.part as usize).copied())
            .filter(|part| gizmo.allows(*part));
        let mut amount = None;
        if let Some(part) = held {
            let fresh = self.kit.grab.as_ref().is_some_and(|g| g.start.is_none());
            if fresh {
                self.kit.before.clear();
                self.kit.before.extend_from_slice(items);
            } else if self.kit.before.len() != items.len() {
                // What's dragged changed under it: the drag is over.
                return edit;
            }
            let before = std::mem::take(&mut self.kit.before);
            let steps = (gizmo.steps.when == StepsWhen::Held) == self.input.step_key;
            if let Some(grab) = &mut self.kit.grab {
                grab.seen = true;
                if fresh {
                    grab.start = Some(begin(&view, part, grab.at, &place, gizmo));
                    edit.phase = Phase::Began;
                }
                if let Some(start) = &mut grab.start {
                    if self.kit.called_off {
                        edit.phase = Phase::Cancelled;
                        start.amount = still(part);
                    } else if !fresh {
                        edit.phase = if self.ended { Phase::Ended } else { Phase::Dragging };
                        if grab.moved {
                            drag(&view, part, grab.from, grab.at, start, gizmo);
                        }
                    }
                    let by = match steps {
                        true => held_to(part, start, gizmo),
                        false => start.amount,
                    };
                    if !fresh {
                        for (item, was) in items.iter_mut().zip(&before) {
                            let to = match edit.phase {
                                Phase::Cancelled => *was,
                                _ => applied(part, start, by, gizmo.pivot, *was),
                            };
                            edit.changed |= *item != to;
                            *item = to;
                        }
                    }
                    place.axes = start.axes;
                    place.own = start.own;
                    place.pivot = match part {
                        Part::MoveAxis(_) | Part::MovePlane(_) | Part::MoveView => add(start.pivot, by),
                        _ => start.pivot,
                    };
                    amount = Some((part, by, start.clone()));
                }
            }
            self.kit.before = before;
            if matches!(edit.phase, Phase::Ended | Phase::Cancelled) {
                amount = None;
            }
        } else if self.kit.grab.is_none() && self.kit.hot.is_some_and(|h| h.id == id) {
            edit.phase = Phase::Hovered;
        }

        if let Some(mut p) = self::place(&view, id, place.pivot, place.axes, place.own, gizmo) {
            p.turn = place.turn;
            match gizmo.tool {
                Tool::Move => self.movers(&p, gizmo, false),
                Tool::Rotate => self.turners(&p, gizmo, 1.0, amount.as_ref()),
                Tool::Scale => self.scalers(&p, gizmo, false, amount.as_ref()),
                Tool::All => {
                    self.turners(&p, gizmo, 0.8, amount.as_ref());
                    self.movers(&p, gizmo, true);
                    self.scalers(&p, gizmo, true, amount.as_ref());
                }
            }
            if let Some((part, by, start)) = &amount {
                self.dragged(&p, gizmo, *part, *by, start);
            }
        }
        edit
    }

    /// The transforms as they were when the last drag began, in the order they were given: what an undo step keeps when
    /// it ends.
    pub fn before(&self) -> &[Transform] {
        &self.kit.before
    }

    /// How `part` is drawn, and in what color: `None` for left out.
    fn shade(&self, p: &Place, part: Part, plain: Color, gizmo: &TransformGizmo) -> Option<(Handle, Color)> {
        if !gizmo.allows(part) {
            return None;
        }
        let handle = Handle {
            id: p.id,
            part: part.code(),
        };
        match self.look(handle) {
            Look::Idle => Some((handle, plain)),
            Look::Hot => Some((handle, gizmo.colors.hot)),
            Look::Gone => None,
        }
    }

    /// Arrows, squares and the dot. `outer` puts the arrows outside the rings of [`Tool::All`].
    fn movers(&mut self, p: &Place, gizmo: &TransformGizmo, outer: bool) {
        let c = &gizmo.colors;
        let s = p.size;
        for k in 0..3 {
            let a = p.axes[k];
            // An arrow pointing at the eye is a dot over the middle: it can't be dragged along, so it's left out.
            let show = shows(-dot(a, p.eye).abs(), -0.995, -0.97);
            let Some((h, color)) = self.shade(p, Part::MoveAxis(k), c.axes[k], gizmo) else {
                continue;
            };
            if show <= 0.0 {
                continue;
            }
            let at = |t: f32| add(p.pivot, scale(a, t * s));
            let (from, neck, tip) = if outer { (0.92, 1.0, 1.24) } else { (0.14, 0.84, 1.08) };
            self.on_top(|d| {
                d.stroke(Stroke::px(3.0).color(faded(color, show)));
                d.segment(at(from), at(neck));
            });
            self.cone(at(neck), at(tip), 0.075 * s, faded(color, show));
            self.target(h, 2, TargetKind::Line(4.0), [at(from), at(tip)]);
        }
        for k in 0..3 {
            let span = if outer { [0.26, 0.42] } else { [0.3, 0.5] };
            self.square(p, Part::MovePlane(k), p.axes, k, span, gizmo);
        }
        if outer {
            return;
        }
        if let Some((h, color)) = self.shade(p, Part::MoveView, c.plain, gizmo) {
            let r = 0.09 * s;
            self.on_top(|d| {
                d.fill(faded(color, 0.25)).stroke(Stroke::px(2.0).color(color));
                d.disc(p.pivot, World(r)).facing_camera();
            });
            self.target(h, 0, TargetKind::Line(r / p.pixel), [p.pivot]);
        }
    }

    /// The square of the plane whose normal is axis `k` of `axes`, from `span[0]` to `span[1]` along the other two.
    fn square(&mut self, p: &Place, part: Part, axes: [Vec3; 3], k: usize, span: [f32; 2], gizmo: &TransformGizmo) {
        let c = &gizmo.colors;
        // Seen edge on, there's nothing to press, and a pixel would go miles.
        let show = shows(dot(axes[k], p.eye).abs(), 0.08, 0.2);
        let Some((h, color)) = self.shade(p, part, c.axes[k], gizmo) else {
            return;
        };
        if show <= 0.0 {
            return;
        }
        let [u, v] = others(k).map(|i| axes[i]);
        let at = |a: f32, b: f32| add(p.pivot, add(scale(u, a * p.size), scale(v, b * p.size)));
        let [lo, hi] = span;
        let corners = [at(lo, lo), at(hi, lo), at(hi, hi), at(lo, hi)];
        self.on_top(|d| {
            d.fill(faded(color, 0.4 * show));
            d.stroke(Stroke::px(1.5).color(faded(color, show)));
            d.polygon(&corners);
        });
        self.target(h, 1, TargetKind::Fill, corners);
    }

    /// The rings, `r` of the gizmo's size round.
    fn turners(&mut self, p: &Place, gizmo: &TransformGizmo, r: f32, drag: Option<&(Part, Vec3, Start)>) {
        let c = &gizmo.colors;
        let radius = r * p.size;
        let whole = gizmo.tool == Tool::Rotate;
        if whole && let Some((h, color)) = self.shade(p, Part::TurnFree, c.plain, gizmo) {
            let hot = self.look(h) == Look::Hot;
            self.on_top(|d| {
                d.fill(faded(color, if hot { 0.12 } else { 0.05 })).no_stroke();
                d.disc(p.pivot, World(radius)).facing_camera();
            });
            self.target(h, 4, TargetKind::Line(radius / p.pixel), [p.pivot]);
        }
        for k in 0..3 {
            let part = Part::TurnAxis(k);
            let Some((h, color)) = self.shade(p, part, c.axes[k], gizmo) else {
                continue;
            };
            let n = p.axes[k];
            // The half toward the eye, or all of one that faces it.
            let near = unit(sub(p.eye, scale(n, dot(n, p.eye)))).filter(|_| dot(n, p.eye).abs() < 0.985);
            let full = near.is_none() || drag.is_some_and(|d| d.0 == part);
            let from = match near {
                Some(near) if !full => cross(near, n),
                _ => beside(n),
            };
            let sweep: f32 = if full { 360.0 } else { 180.0 };
            self.on_top(|d| {
                d.stroke(Stroke::px(3.0).color(color));
                d.arc(p.pivot, World(radius), 0.0, sweep).normal(n).from(from);
            });
            let side = cross(n, from);
            let points = (0..=32).map(|i| {
                let (s, c) = (sweep * i as f32 / 32.0).to_radians().sin_cos();
                add(p.pivot, scale(add(scale(from, c), scale(side, s)), radius))
            });
            self.target(h, 2, TargetKind::Line(3.0), points);
        }
        if whole && let Some((h, color)) = self.shade(p, Part::TurnView, c.plain, gizmo) {
            let r = radius * 1.18;
            self.on_top(|d| {
                d.stroke(Stroke::px(2.0).color(faded(color, 0.85)));
                d.ring(p.pivot, World(r)).facing_camera();
            });
            let (u, v) = (beside(p.eye), cross(p.eye, beside(p.eye)));
            let points = (0..=32).map(|i| {
                let (s, c) = (i as f32 / 32.0 * std::f32::consts::TAU).sin_cos();
                add(p.pivot, scale(add(scale(u, c), scale(v, s)), r))
            });
            self.target(h, 3, TargetKind::Line(2.0), points);
        }
    }

    /// The boxes. `inner` puts them inside the rings of [`Tool::All`].
    fn scalers(&mut self, p: &Place, gizmo: &TransformGizmo, inner: bool, drag: Option<&(Part, Vec3, Start)>) {
        let c = &gizmo.colors;
        let s = p.size;
        let by = match drag {
            Some((Part::ScaleAxis(_) | Part::ScalePlane(_) | Part::ScaleAll, by, _)) => *by,
            _ => [1.0; 3],
        };
        for (k, &by) in by.iter().enumerate() {
            let a = p.own[k];
            let show = shows(-dot(a, p.eye).abs(), -0.995, -0.97);
            let part = Part::ScaleAxis(k);
            let Some((h, color)) = self.shade(p, part, c.axes[k], gizmo) else {
                continue;
            };
            if show <= 0.0 {
                continue;
            }
            let at = |t: f32| add(p.pivot, scale(a, t * s));
            let end = if inner { 0.58 } else { 0.95 } * by;
            let half = if inner { 0.045 } else { 0.06 };
            let color = faded(color, show);
            self.on_top(|d| {
                d.stroke(Stroke::px(3.0).color(color)).segment(at(0.12), at(end));
            });
            self.cube(p, at(end), 2.0 * half * s, color);
            self.target(h, 2, TargetKind::Line(5.0), [at(0.12), at(end + half)]);
        }
        if !inner {
            for k in 0..3 {
                self.square(p, Part::ScalePlane(k), p.own, k, [0.3, 0.46], gizmo);
            }
        }
        if let Some((h, color)) = self.shade(p, Part::ScaleAll, c.plain, gizmo) {
            let half = 0.075;
            self.cube(p, p.pivot, 2.0 * half * s, color);
            self.target(h, 0, TargetKind::Line(1.3 * half * s / p.pixel), [p.pivot]);
        }
    }

    /// A cube turned as what it scales is.
    fn cube(&mut self, p: &Place, at: Vec3, wide: f32, color: Color) {
        let place = Transform {
            translate: at,
            rotate: p.turn,
            scale: [wide; 3],
        };
        self.solid(Solid::Cube, place, color);
    }

    /// What a drag under way shows: the line or the angle it goes by, where it began, and how far it went.
    fn dragged(&mut self, p: &Place, gizmo: &TransformGizmo, part: Part, by: Vec3, start: &Start) {
        let c = &gizmo.colors;
        let color = |k: usize| faded(c.axes[k], 0.55);
        let far = 40.0 * p.size;
        let mut lines = |axes: [Vec3; 3], which: &[usize]| {
            for &k in which {
                let a = scale(axes[k], far);
                self.on_top(|d| {
                    d.stroke(Stroke::px(1.0).color(color(k)));
                    d.segment(sub(start.pivot, a), add(start.pivot, a));
                });
            }
        };
        let text = match part {
            Part::MoveAxis(k) => {
                lines(p.axes, &[k]);
                format!("{:.2}", dot(by, p.axes[k]))
            }
            Part::MovePlane(k) => {
                let [u, v] = others(k);
                lines(p.axes, &[u, v]);
                format!("{:.2}, {:.2}", dot(by, p.axes[u.min(v)]), dot(by, p.axes[u.max(v)]))
            }
            Part::MoveView => {
                let [x, y, z] = p.axes.map(|a| dot(by, a));
                format!("{x:.2}, {y:.2}, {z:.2}")
            }
            Part::TurnAxis(_) | Part::TurnView => {
                if let Part::TurnAxis(k) = part {
                    lines(p.axes, &[k]);
                }
                let r = match (part, gizmo.tool) {
                    (Part::TurnView, _) => 1.18 * p.size,
                    (_, Tool::All) => 0.8 * p.size,
                    _ => p.size,
                };
                let (n, from) = (start.axis, start.grip);
                self.on_top(|d| {
                    d.fill(faded(c.hot, 0.28)).no_stroke();
                    d.sector(start.pivot, World(r), 0.0, by[0].to_degrees())
                        .normal(n)
                        .from(from);
                    d.stroke(Stroke::px(1.5).color(c.hot));
                    let to = add(scale(from, by[0].cos()), scale(cross(n, from), by[0].sin()));
                    for way in [from, to] {
                        d.segment(start.pivot, add(start.pivot, scale(way, r)));
                    }
                });
                format!("{:.1}°", by[0].to_degrees())
            }
            Part::TurnFree => format!("{:.1}°", len(by).to_degrees()),
            Part::ScaleAxis(k) => {
                lines(p.own, &[k]);
                format!("×{:.2}", by[k])
            }
            Part::ScalePlane(k) => {
                let [u, v] = others(k);
                lines(p.own, &[u, v]);
                format!("×{:.2}", by[u])
            }
            Part::ScaleAll => format!("×{:.2}", by[0]),
        };
        if matches!(part, Part::MoveAxis(_) | Part::MovePlane(_) | Part::MoveView) {
            self.on_top(|d| {
                d.stroke(Stroke::px(1.5).color(c.hot).dash(Px(4.0), Px(4.0)));
                d.segment(start.pivot, p.pivot);
                d.no_stroke().fill(c.hot).disc(start.pivot, Px(3.0)).facing_camera();
            });
        }
        if gizmo.readout > 0.0
            && let Some(view) = &self.view
        {
            let below = 0.22 * p.size + 1.2 * gizmo.readout * p.pixel;
            let at = sub(p.pivot, scale(view.up, below));
            self.label(at, &text, gizmo.readout);
        }
    }
}

/// The gizmo at `pivot`, or `None` where it's behind the camera.
pub(super) fn place(
    view: &Frame3d,
    id: u64,
    pivot: Vec3,
    axes: [Vec3; 3],
    own: [Vec3; 3],
    gizmo: &TransformGizmo,
) -> Option<Place> {
    let z = view.view(pivot)[2];
    let pixel = 1.0 / view.px_per_unit(z);
    (z > view.near).then_some(Place {
        id,
        pivot,
        axes,
        own,
        turn: [0.0, 0.0, 0.0, 1.0],
        size: gizmo.size * pixel,
        pixel,
        eye: unit(view.toward_eye(pivot))?,
    })
}

/// A drag of nothing.
fn still(part: Part) -> Vec3 {
    match part {
        Part::ScaleAxis(_) | Part::ScalePlane(_) | Part::ScaleAll => [1.0; 3],
        _ => [0.0; 3],
    }
}

/// `part` pressed at `at`.
pub(super) fn begin(view: &Frame3d, part: Part, at: [f32; 2], p: &Place, gizmo: &TransformGizmo) -> Start {
    let mut start = Start {
        was: [[0.0; 3]; 2],
        pivot: p.pivot,
        axes: p.axes,
        own: p.own,
        axis: p.eye,
        grip: [0.0; 3],
        amount: still(part),
        size: p.size,
        pull: None,
    };
    match part {
        Part::TurnAxis(k) => {
            start.axis = p.axes[k];
            let r = p.size * if gizmo.tool == Tool::All { 0.8 } else { 1.0 };
            (start.grip, start.pull) = gripped(view, at, p, start.axis, r);
        }
        Part::MoveView => {
            // Square to the way the camera looks, not to the eye: off the view's middle, it stays as deep as it was too.
            start.axis = view.forward;
            start.grip = pointed(view, part, at, &start).unwrap_or([0.0; 3]);
        }
        Part::TurnView => (start.grip, _) = gripped(view, at, p, p.eye, 1.18 * p.size),
        _ => start.grip = pointed(view, part, at, &start).unwrap_or([0.0; 3]),
    }
    start
}

/// Where a ring round `axis` is taken at `at`, as a unit direction from its middle, and how the pointer pulls it when it's
/// too near edge on to be followed round: the way on the screen that turns it, a radian's pixels long.
fn gripped(view: &Frame3d, at: [f32; 2], p: &Place, axis: Vec3, r: f32) -> (Vec3, Option<[f32; 2]>) {
    if dot(axis, p.eye).abs() > 0.3
        && let Some(way) = on_plane(view, at, p.pivot, axis).and_then(unit)
    {
        return (way, None);
    }
    let (u, v) = (beside(axis), cross(axis, beside(axis)));
    let on = |i: i32| {
        let (s, c) = (i as f32 / 180.0 * std::f32::consts::PI).sin_cos();
        add(scale(u, c), scale(v, s))
    };
    let seen = |way: Vec3| view.screen(view.view(add(p.pivot, scale(way, r))));
    let near = (0..360)
        .map(on)
        .filter(|way| dot(*way, p.eye) >= 0.0)
        .min_by(|a, b| distance(seen(*a), at).total_cmp(&distance(seen(*b), at)))
        .unwrap_or(u);
    // How it's seen to move for a hundredth of a radian each way, no slower than on a ring seen flat.
    let step = scale(cross(axis, near), 0.01);
    let (a, b) = (seen(sub(near, step)), seen(add(near, step)));
    let d = [b[0] - a[0], b[1] - a[1]];
    let l = d[0].hypot(d[1]);
    let px = r / p.pixel;
    let pull = if l > 0.0 { d.map(|v| v / l * px) } else { [px, 0.0] };
    (near, Some(pull))
}

/// What a move or a scale is dragged by at `at`: how far along its axis, or where on its plane.
fn pointed(view: &Frame3d, part: Part, at: [f32; 2], s: &Start) -> Option<Vec3> {
    match part {
        Part::MoveAxis(k) => Some([on_axis(view, at, s.pivot, s.axes[k])?, 0.0, 0.0]),
        Part::ScaleAxis(k) => Some([on_axis(view, at, s.pivot, s.own[k])?, 0.0, 0.0]),
        Part::MovePlane(k) => on_plane(view, at, s.pivot, s.axes[k]),
        Part::ScalePlane(k) => {
            let [u, v] = others(k).map(|i| s.own[i]);
            let on = on_plane(view, at, s.pivot, s.own[k])?;
            Some([(dot(on, u) + dot(on, v)) / 2.0, 0.0, 0.0])
        }
        Part::MoveView => on_plane(view, at, s.pivot, s.axis),
        _ => None,
    }
}

/// Drags `part` from `from` to `at`: the amount in `s`, left as it was where the pointer points at nothing.
pub(super) fn drag(view: &Frame3d, part: Part, from: [f32; 2], at: [f32; 2], s: &mut Start, gizmo: &TransformGizmo) {
    let [dx, dy] = [at[0] - from[0], at[1] - from[1]];
    // How many times as big, from how far the grip went from the middle.
    let grown = |to: f32| (1.0 + (to - s.grip[0]) / s.grip[0].max(0.5 * s.size)).max(LEAST);
    match part {
        Part::MoveAxis(k) => {
            if let Some(to) = pointed(view, part, at, s) {
                s.amount = scale(s.axes[k], to[0] - s.grip[0]);
            }
        }
        Part::MovePlane(_) | Part::MoveView => {
            if let Some(to) = pointed(view, part, at, s) {
                s.amount = sub(to, s.grip);
            }
        }
        Part::TurnAxis(_) | Part::TurnView => {
            let to = match s.pull {
                Some([x, y]) => (dx * x + dy * y) / (x * x + y * y),
                None => match on_plane(view, at, s.pivot, s.axis).and_then(unit) {
                    // On from the angle it had, so it can go round more than once.
                    Some(to) => {
                        let turn = std::f32::consts::TAU;
                        let off = angle(s.axis, s.grip, to) - s.amount[0];
                        s.amount[0] + off - (off / turn).round() * turn
                    }
                    None => s.amount[0],
                },
            };
            s.amount = [to, 0.0, 0.0];
        }
        Part::TurnFree => {
            // The ball's near side goes with the pointer.
            let turn = add(scale(view.right, dy), scale(view.up, dx));
            s.amount = scale(turn, 1.0 / gizmo.size);
        }
        Part::ScaleAxis(k) => {
            if let Some(to) = pointed(view, part, at, s) {
                s.amount = [1.0; 3];
                s.amount[k] = grown(to[0]);
            }
        }
        Part::ScalePlane(k) => {
            if let Some(to) = pointed(view, part, at, s) {
                s.amount = [grown(to[0]); 3];
                s.amount[k] = 1.0;
            }
        }
        Part::ScaleAll => s.amount = [(1.0 + (dx - dy) / gizmo.size).max(LEAST); 3],
    }
}

/// The least a drag scales by: nothing scaled away to nothing can be scaled back.
const LEAST: f32 = 0.01;

/// `s`'s amount held to the gizmo's steps.
fn held_to(part: Part, s: &Start, gizmo: &TransformGizmo) -> Vec3 {
    let steps = &gizmo.steps;
    let along = |axes: &[Vec3]| {
        axes.iter().fold([0.0; 3], |sum, &a| {
            add(sum, scale(a, stepped(steps.moved, dot(s.pivot, a), dot(s.amount, a))))
        })
    };
    let turn = stepped(Step::By(steps.turned.to_radians()), 0.0, len(s.amount));
    match part {
        Part::MoveAxis(k) => along(&[s.axes[k]]),
        Part::MovePlane(k) => along(&others(k).map(|i| s.axes[i])),
        Part::MoveView => along(&s.axes),
        Part::TurnAxis(_) | Part::TurnView => [turn * s.amount[0].signum(), 0.0, 0.0],
        Part::TurnFree => unit(s.amount).map_or([0.0; 3], |a| scale(a, turn)),
        _ => s.amount.map(|f| {
            let least = if steps.scaled > 0.0 { steps.scaled } else { LEAST };
            (1.0 + stepped(Step::By(steps.scaled), 0.0, f - 1.0)).max(least)
        }),
    }
}

/// `was` with `by` of `part` done to it.
fn applied(part: Part, s: &Start, by: Vec3, pivot: Pivot, was: Transform) -> Transform {
    let off = sub(was.translate, s.pivot);
    // One thing at the pivot stays just where it is.
    let stays = pivot == Pivot::Own || off == [0.0; 3];
    match part {
        Part::MoveAxis(_) | Part::MovePlane(_) | Part::MoveView => was.at(add(was.translate, by)),
        Part::TurnAxis(_) | Part::TurnView | Part::TurnFree => {
            let (axis, rad) = match part {
                Part::TurnFree => (by, len(by)),
                _ => (s.axis, by[0]),
            };
            let Some(q) = turn_round(axis, rad.to_degrees()).filter(|_| rad != 0.0) else {
                return was;
            };
            Transform {
                translate: if stays {
                    was.translate
                } else {
                    add(s.pivot, spun(q, off))
                },
                rotate: even(turned(q, was.rotate)),
                ..was
            }
        }
        _ => {
            let to = [0, 1, 2].map(|k| scale(s.own[k], dot(off, s.own[k]) * by[k]));
            Transform {
                translate: if stays {
                    was.translate
                } else {
                    add(s.pivot, add(to[0], add(to[1], to[2])))
                },
                ..was.scale3(by)
            }
        }
    }
}
