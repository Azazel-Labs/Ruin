//! Handles on what goes along a line: a cylinder, a cone, a cut-off cone, a capsule.

use super::super::math::{add, along, cross, dot, length, scale, sub, unit};
use super::super::{Draw3d, Stroke, Vec3};
use super::handles::{Grip, still};
use super::math::beside;
use super::transform::Part;
use super::{Edit, GizmoFrame, HandleStyle, Phase};

/// A shape round the line from `a` to `b`, that far off it at each end: a cylinder, a cone, a capsule.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rod {
    pub a: Vec3,
    pub b: Vec3,
    /// How far round it is at `a` and at `b`. A cylinder and a capsule go by the first, and are as far round at both.
    pub radii: [f32; 2],
}

impl Rod {
    /// As far round at both ends.
    pub fn new(a: Vec3, b: Vec3, radius: f32) -> Rod {
        Rod {
            a,
            b,
            radii: [radius; 2],
        }
    }

    /// A cone, from its tip to the middle of its base.
    pub fn cone(tip: Vec3, base: Vec3, radius: f32) -> Rod {
        Rod {
            a: tip,
            b: base,
            radii: [0.0, radius],
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Cylinder,
    Capsule,
    CutCone,
}

/// The least part of itself that a length or a radius is dragged to: at none, it and its handles are gone, and there's no
/// dragging it back.
const LEAST: f32 = 0.01;

/// `was` and `by` more, but never none.
fn more(was: f32, by: f32) -> f32 {
    (was + by).max((was * LEAST).max(1e-4))
}

/// Which side of a box round the rod, its `y` along it, each of the four handles round it is on: z, x and the ones across.
const ROUND: [u32; 4] = [4, 0, 5, 1];

impl GizmoFrame<'_, '_, '_> {
    /// Handles on a cylinder: one at each end that moves that end, and four round its middle for how far round it is.
    ///
    /// What's locked is of the cylinder's own axes: y goes along it, `a` low and `b` high, and each of the four has a side
    /// of x or z. For one that stands up they're the scene's. With
    /// [`GizmoInput::from_middle`](super::GizmoInput::from_middle) the other end goes as far the other way.
    ///
    /// ```
    /// # extern crate ruin_paint as ruin;
    /// # use ruin::paint::view3d::gizmo::{GizmoInput, Gizmos, HandleStyle, Locked, Rod};
    /// # use ruin::paint::view3d::{Camera, View3d};
    /// # let camera = Camera::orbit([0.0; 3], 30.0, 25.0, 12.0);
    /// # let (mut gizmos, mut view, input) = (Gizmos::default(), View3d::new(camera), GizmoInput::new(camera, [800.0, 600.0]));
    /// let mut pillar = Rod::new([0.0; 3], [0.0, 3.0, 0.0], 0.5);
    /// // Its foot stays on the floor.
    /// let style = HandleStyle { locked: Locked::Y_LOW, ..HandleStyle::default() };
    /// // Each frame:
    /// view.record(|d| {
    ///     let mut g = gizmos.frame(d, &input);
    ///     if let Some(before) = g.cylinder(1, &mut pillar, &style).finished(pillar) {
    ///         // One undo step: from `before` to `pillar`.
    ///     }
    /// });
    /// ```
    pub fn cylinder(&mut self, id: u64, rod: &mut Rod, style: &HandleStyle) -> Edit<Rod> {
        self.rod(id, rod, Kind::Cylinder, style)
    }

    /// Handles on a capsule, as [`GizmoFrame::cylinder`] has them, those of its ends on its round tips. `a` and `b` are the
    /// middles of its round ends, as [`Draw3d::capsule`] takes them.
    pub fn capsule(&mut self, id: u64, rod: &mut Rod, style: &HandleStyle) -> Edit<Rod> {
        self.rod(id, rod, Kind::Capsule, style)
    }

    /// Handles on a cone that may be cut off ([`Draw3d::cut_cone`]): one at each end, as [`GizmoFrame::cylinder`] has them,
    /// and four round each end for how far round it is there. A tip has none, so a cone keeps its tip.
    pub fn cut_cone(&mut self, id: u64, rod: &mut Rod, style: &HandleStyle) -> Edit<Rod> {
        self.rod(id, rod, Kind::CutCone, style)
    }

    fn rod(&mut self, id: u64, rod: &mut Rod, kind: Kind, style: &HandleStyle) -> Edit<Rod> {
        let mut edit = still(*rod);
        let fit = |r: &f32| *r >= 0.0 && r.is_finite();
        if !rod.a.iter().chain(&rod.b).all(|v| v.is_finite()) || !rod.radii.iter().all(fit) {
            return edit;
        }
        // One of no length can be pulled up.
        let way = unit(sub(rod.b, rod.a)).unwrap_or([0.0, 1.0, 0.0]);
        let u = beside(way);
        let sides = [u, cross(way, u)];
        let sides = [sides[0], sides[1], scale(sides[0], -1.0), scale(sides[1], -1.0)];
        // Where its ends' handles are: past a capsule's round ends.
        let past = |r: &Rod| if kind == Kind::Capsule { r.radii[0] } else { 0.0 };
        let end_at = |r: &Rod, end: usize| match end {
            0 => along(r.a, way, -past(r)),
            _ => along(r.b, way, past(r)),
        };

        // Its ends, `a` at the low side of y.
        let ends = || {
            [0usize, 1]
                .into_iter()
                .filter(|end| !style.locked.side(3 - *end as u32))
        };
        for end in ends() {
            let out = if end == 1 { way } else { scale(way, -1.0) };
            let at = end_at(rod, end);
            let held = self.hold(
                id,
                end as u32,
                style,
                Grip {
                    like: Part::MoveAxis(0),
                    at,
                    axes: [out; 3],
                    value: [rod.a, rod.b],
                    reach: None,
                },
            );
            let [a, b] = held.was;
            let was = Rod { a, b, ..*rod };
            let long = length(sub(b, a));
            let by = held.by(style.step, long, dot(held.amount, out));
            let both = self.input.from_middle && !style.locked.side(2 + end as u32);
            let by = match both {
                true => (more(long, 2.0 * by) - long) / 2.0,
                false => more(long, by) - long,
            };
            let mut to = was;
            for (i, p) in [&mut to.a, &mut to.b].into_iter().enumerate() {
                if i == end || both {
                    *p = along(*p, way, if i == 1 { by } else { -by });
                }
            }
            let one = held.set(rod, was, to);
            self.told(&held, end_at(rod, end), style, || {
                format!("{:.2}", length(sub(rod.b, rod.a)))
            });
            if one.phase != Phase::Idle {
                edit = one;
            }
        }

        // The four round it, or round each of a cone's ends: at which end, on which side.
        let round = |r: &Rod| {
            let radii = r.radii;
            let ends = if kind == Kind::CutCone { 2 } else { 1 };
            (0..ends * 4usize)
                .map(|i| (i / 4, i % 4))
                .filter(move |(end, _)| kind != Kind::CutCone || radii[*end] > 0.0)
                .filter(|(_, side)| !style.locked.side(ROUND[*side]))
        };
        let round_at = |r: &Rod, end: usize, side: usize| {
            let middle = match (kind, end) {
                (Kind::CutCone, 0) => r.a,
                (Kind::CutCone, _) => r.b,
                _ => scale(add(r.a, r.b), 0.5),
            };
            along(middle, sides[side], r.radii[end])
        };
        let part = |end: usize, side: usize| (2 + end * 4 + side) as u32;
        let now = *rod;
        for (end, side) in round(&now) {
            let held = self.hold(
                id,
                part(end, side),
                style,
                Grip {
                    like: Part::MoveAxis(0),
                    at: round_at(rod, end, side),
                    axes: [sides[side]; 3],
                    value: [[rod.radii[end], 0.0, 0.0], [0.0; 3]],
                    reach: None,
                },
            );
            let with = |radius: f32| {
                let mut r = now;
                match kind {
                    Kind::CutCone => r.radii[end] = radius,
                    _ => r.radii = [radius; 2],
                }
                r
            };
            let was = held.was[0][0];
            let to = more(was, held.by(style.step, was, dot(held.amount, sides[side])));
            let one = held.set(rod, with(was), with(to));
            self.told(&held, round_at(rod, end, side), style, || {
                format!("{:.2}", rod.radii[end])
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
        let shown = *rod;
        self.on_top(|d| {
            d.no_fill()
                .stroke(Stroke::px(1.5).color(color.with_alpha(color.a * 0.7)));
            wires(d, &shown, kind);
        });
        for end in ends() {
            let out = if end == 1 { way } else { scale(way, -1.0) };
            self.knob(id, end as u32, end_at(&shown, end), out, style);
        }
        for (end, side) in round(&shown) {
            self.knob(id, part(end, side), round_at(&shown, end, side), sides[side], style);
        }
        edit
    }
}

fn wires(d: &mut Draw3d<'_>, r: &Rod, kind: Kind) {
    match kind {
        Kind::Cylinder => d.wire_cylinder(r.a, r.b, r.radii[0]),
        Kind::Capsule => d.wire_capsule(r.a, r.b, r.radii[0]),
        Kind::CutCone => d.wire_cut_cone(r.a, r.b, r.radii),
    };
}
