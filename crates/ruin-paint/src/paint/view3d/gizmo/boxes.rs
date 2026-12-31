//! Handles on a box: on its sides, its corners, or both.

use super::super::model::Placement;
use super::super::piece::{add, cross, dot, scale, unit};
use super::super::scene::Transform;
use super::super::{Stroke, Vec3, len};
use super::handles::{EDGES, Grip, corners, still, way};
use super::transform::Part;
use super::{Edit, GizmoFrame, HandleStyle, Phase};

/// Which handles a box has ([`GizmoFrame::bounds_by`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum BoxHandles {
    /// One on each side, which moves that side.
    #[default]
    Sides,
    /// One on each corner, which moves two of the sides that meet there: the two that move along the plane the camera
    /// faces most.
    Corners,
    /// Both.
    All,
}

/// A handle's part for corner 0: those before it are the sides'.
const CORNERS: u32 = 6;

/// Where a box's sides across axis `k` are once the high one, or the low one, is dragged `by`: up to the one across from
/// it, or with `both` moving apart or together, up to the middle.
fn resized(was: &[Vec3; 2], k: usize, high: bool, by: f32, both: bool) -> [f32; 2] {
    let [lo, hi] = [was[0][k], was[1][k]];
    match (both, high) {
        (true, _) => {
            let out = if high { by } else { -by };
            let out = out.max(-((hi - lo) / 2.0).max(0.0));
            [lo - out, hi + out]
        }
        (_, true) => [lo, (hi + by).max(lo)],
        (_, false) => [(lo + by).min(hi), hi],
    }
}

/// The side of a box across axis `k`: its high one or its low one.
fn side_of(k: usize, high: bool) -> u32 {
    2 * k as u32 + u32::from(!high)
}

impl GizmoFrame<'_, '_, '_> {
    /// A box from `bounds[0]` to `bounds[1]`, moved, turned and scaled by `place`, with a handle on each side that
    /// moves that side: a trigger, a collider, a room. A side stops at the one across from it, and with
    /// [`GizmoInput::from_middle`](super::GizmoInput::from_middle) that one goes as far the other way. What's locked is of
    /// the box's own axes, and a locked side stays where it is. [`GizmoFrame::bounds_by`] has handles on the corners.
    pub fn bounds(
        &mut self,
        id: u64,
        place: &Transform,
        bounds: &mut [Vec3; 2],
        style: &HandleStyle,
    ) -> Edit<[Vec3; 2]> {
        self.bounds_by(id, place, bounds, BoxHandles::Sides, style)
    }

    /// [`GizmoFrame::bounds`] with the handles that `handles` says: on the sides, on the corners, or both.
    pub fn bounds_by(
        &mut self,
        id: u64,
        place: &Transform,
        bounds: &mut [Vec3; 2],
        handles: BoxHandles,
        style: &HandleStyle,
    ) -> Edit<[Vec3; 2]> {
        let mut edit = still(*bounds);
        if !place.valid() || !bounds.iter().flatten().all(|v| v.is_finite()) {
            return edit;
        }
        let put = Placement::from(*place);
        // The box's axes in the scene. A scene unit along one is that many of the box's own.
        let axes = [0, 1, 2].map(|k| put.way(way(2 * k)));
        let grows = axes.map(len);
        let axes = axes.map(unit);
        let side_at = |b: &[Vec3; 2], side: u32| {
            let mut p = scale(add(b[0], b[1]), 0.5);
            let k = (side / 2) as usize;
            p[k] = b[usize::from(side.is_multiple_of(2))][k];
            put.put(p)
        };
        let sides = || {
            (0..6u32)
                .filter(|_| handles != BoxHandles::Corners)
                .filter(|side| !style.locked.side(*side))
                .filter_map(|side| Some((side, axes[(side / 2) as usize]?)))
        };
        // Whether the side across from `side` goes the other way.
        let middle = self.input.from_middle;
        let both = |side: u32| middle && !style.locked.side(side ^ 1);
        for (side, axis) in sides() {
            let (k, high) = ((side / 2) as usize, side.is_multiple_of(2));
            let held = self.hold(
                id,
                side,
                style,
                Grip {
                    like: Part::MoveAxis(0),
                    at: side_at(bounds, side),
                    axes: [axis; 3],
                    value: *bounds,
                    reach: None,
                },
            );
            let was = held.was;
            let by = dot(held.amount, axis) / grows[k];
            let by = held.by(style.step, was[usize::from(high)][k], by);
            let mut to = was;
            [to[0][k], to[1][k]] = resized(&was, k, high, by, both(side));
            let one = held.set(bounds, was, to);
            self.told(&held, side_at(bounds, side), style, || {
                format!("{:.2}", (bounds[1][k] - bounds[0][k]) * grows[k])
            });
            if one.phase != Phase::Idle {
                edit = one;
            }
        }

        // What corner `i` can be dragged along.
        let free = |i: usize| [0, 1, 2].map(|k| axes[k].filter(|_| !style.locked.side(side_of(k, i >> k & 1 == 1))));
        let corner_at = |b: &[Vec3; 2], i: usize| put.put(corners(b)[i]);
        let cornered = || {
            (0..8usize)
                .filter(|_| handles != BoxHandles::Sides)
                .filter(|i| free(*i).iter().any(Option::is_some))
        };
        for i in cornered() {
            let Some(view) = self.view else { break };
            let (free, at) = (free(i), corner_at(bounds, i));
            let ways: Vec<Vec3> = free.iter().flatten().copied().collect();
            let (like, way) = match ways[..] {
                [a] => (Part::MoveAxis(0), a),
                [a, b] => match unit(cross(a, b)) {
                    Some(n) => (Part::MovePlane(0), n),
                    None => continue,
                },
                _ => {
                    // Along the two axes that are seen best: on the plane that faces the eye most.
                    let eye = view.toward_eye(at);
                    let facing = |a: &&Vec3| dot(**a, eye).abs();
                    let n = ways.iter().max_by(|a, b| facing(a).total_cmp(&facing(b)));
                    (Part::MovePlane(0), n.copied().unwrap_or([0.0, 1.0, 0.0]))
                }
            };
            let held = self.hold(
                id,
                CORNERS + i as u32,
                style,
                Grip {
                    like,
                    at,
                    axes: [way; 3],
                    value: *bounds,
                    reach: None,
                },
            );
            let was = held.was;
            let mut to = was;
            let mut moved = Vec::new();
            for k in 0..3 {
                // The one square to the plane it was taken on stays, whatever its steps are.
                let Some(axis) = free[k].filter(|a| ways.len() == 1 || dot(*a, held.way).abs() < 0.5) else {
                    continue;
                };
                let high = i >> k & 1 == 1;
                let by = dot(held.amount, axis) / grows[k];
                let by = held.by(style.step, was[usize::from(high)][k], by);
                [to[0][k], to[1][k]] = resized(&was, k, high, by, both(side_of(k, high)));
                moved.push(k);
            }
            let one = held.set(bounds, was, to);
            self.told(&held, corner_at(bounds, i), style, || {
                let sizes = moved
                    .iter()
                    .map(|&k| format!("{:.2}", (bounds[1][k] - bounds[0][k]) * grows[k]));
                sizes.collect::<Vec<_>>().join(", ")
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
        for (side, axis) in sides() {
            let out = if side.is_multiple_of(2) {
                axis
            } else {
                scale(axis, -1.0)
            };
            self.knob(id, side, side_at(bounds, side), out, style);
        }
        for i in cornered() {
            let out = (0..3).fold([0.0; 3], |sum, k| {
                let toward = if i >> k & 1 == 1 { 1.0 } else { -1.0 };
                add(sum, scale(axes[k].unwrap_or([0.0; 3]), toward))
            });
            self.knob(id, CORNERS + i as u32, corners[i], out, style);
        }
        edit
    }
}
