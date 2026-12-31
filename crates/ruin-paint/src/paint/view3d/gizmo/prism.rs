//! A perimeter volume: a floor's outline and how high it stands, with handles on its corners, walls, top and bottom.

use ruin_css::sort::Sort as _;
use ruin_css::{Change, SetError};

use super::super::math::{add, along, cross, dot, length, mix, scale, sub, unit};
use super::super::model::Placement;
use super::super::outline;
use super::super::render3d::Frame3d;
use super::super::scene::Transform;
use super::super::{Color, Px, Stroke, Vec3};
use super::handles::{Grip, Held, moved, still};
use super::math::{distance as pixels, on_axis};
use super::transform::Part;
use super::{Edit, GizmoFrame, Handle, HandleShape, HandleStyle, Locked, Look, Phase, TargetKind};

/// A volume over an outline on the floor: a trigger, a room, a zone, where a road isn't to go.
/// [`GizmoFrame::prism`] has handles for one, and [`Draw3d::prism`](super::super::Draw3d::prism) draws one from its `points`
/// and [`Prism::lifted`].
#[derive(Clone, Debug, PartialEq)]
pub struct Prism {
    /// The outline's corners in turn, either way round.
    pub points: Vec<Vec3>,
    /// The way it stands up from them, however long.
    pub up: Vec3,
    /// How high it stands, 0 for flat.
    pub height: f32,
}

impl Prism {
    /// `height` high over `points`, up y.
    pub fn new(points: impl Into<Vec<Vec3>>, height: f32) -> Prism {
        Prism {
            points: points.into(),
            up: [0.0, 1.0, 0.0],
            height,
        }
    }

    /// From its bottom to its top.
    pub fn lifted(&self) -> Vec3 {
        unit(self.up).map_or([0.0; 3], |up| scale(up, self.height))
    }

    /// Takes corner `i` out, for an editor's Delete key ([`Gizmos::picked_corner`](super::Gizmos::picked_corner)). It fails
    /// where there's no such corner, and for one of the last three, which an outline needs.
    pub fn remove(&mut self, i: usize) -> Change {
        if i >= self.points.len() {
            return Change::Failed(SetError::Gone);
        }
        if self.points.len() <= LEAST {
            return Change::Failed(SetError::Invalid);
        }
        self.points.remove(i);
        Change::Changed
    }

    /// Whether its outline crosses itself, so that it has no inside to speak of. One that only touches itself doesn't.
    pub fn crosses(&self) -> bool {
        if self.points.len() <= LEAST || unit(self.up).is_none() || !self.points.iter().flatten().all(|v| v.is_finite())
        {
            return false;
        }
        let (flat, _) = outline::seen(&self.points, self.up);
        let mut flat: Vec<[f64; 2]> = flat.iter().map(|p| p.map(f64::from)).collect();
        // A wall of no length is no wall.
        flat.dedup();
        while flat.len() > 1 && flat.first() == flat.last() {
            flat.pop();
        }
        let n = flat.len();
        let at = |i: usize| flat[i % n];
        let mut walls: Vec<(f64, f64, usize)> = (0..n)
            .map(|i| (at(i)[0].min(at(i + 1)[0]), at(i)[0].max(at(i + 1)[0]), i))
            .collect();
        walls.order_by(|a, b| a.0.total_cmp(&b.0));
        walls.iter().enumerate().any(|(k, &(_, end, i))| {
            // Those that begin before this one ends, from left to right.
            (walls[k + 1..].iter().take_while(|w| w.0 <= end)).any(|&(_, _, j)| {
                let beside = (i + 1) % n == j || (j + 1) % n == i;
                !beside && (cut(at(i), at(i + 1), at(j), at(j + 1)) || through(at, n, i, j) || through(at, n, j, i))
            })
        })
    }
}

/// The fewest corners an outline has.
const LEAST: usize = 3;

/// Which side of the line from `a` to `b` `c` is on: over 0 on its left.
fn turn(a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> f64 {
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}

/// Whether two numbers are on opposite sides of 0, neither on it.
fn apart(a: f64, b: f64) -> bool {
    (a > 0.0 && b < 0.0) || (a < 0.0 && b > 0.0)
}

/// Whether the walls from `a` to `b` and from `c` to `d` cross, each with its ends off the other.
fn cut(a: [f64; 2], b: [f64; 2], c: [f64; 2], d: [f64; 2]) -> bool {
    apart(turn(a, b, c), turn(a, b, d)) && apart(turn(c, d, a), turn(c, d, b))
}

/// Whether the outline goes through wall `i` right at corner `j`.
fn through(at: impl Fn(usize) -> [f64; 2], n: usize, i: usize, j: usize) -> bool {
    let (a, b, c) = (at(i), at(i + 1), at(j));
    // Between the wall's ends, not on one.
    let inside = |p: [f64; 2], q: [f64; 2]| (q[0] - p[0]) * (c[0] - p[0]) + (q[1] - p[1]) * (c[1] - p[1]) > 0.0;
    turn(a, b, c) == 0.0 && inside(a, b) && inside(b, a) && apart(turn(a, b, at(j + n - 1)), turn(a, b, at(j + 1)))
}

/// Which handles a perimeter volume has, and how they look ([`GizmoFrame::prism`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PrismGizmo {
    /// How its handles look and step. `shape` is its corners'. What's locked is of the volume's own axes: a corner keeps
    /// where it is along an axis whose two sides both are, and a wall, the top or the bottom that faces a locked side stays.
    pub style: HandleStyle,
    /// Its outline's color while that crosses itself.
    pub crossed: Color,
    /// Whether its corners can be dragged along the floor.
    pub corners: bool,
    /// Whether its walls can be, in and out.
    pub walls: bool,
    /// Whether a drag from anywhere on an edge of its floor puts a new corner there.
    pub adds: bool,
    /// Whether a corner dragged onto the one beside it is taken out. Three always stay.
    pub removes: bool,
    /// Whether its top can be dragged up and down.
    pub top: bool,
    /// Whether its bottom can.
    pub bottom: bool,
}

impl Default for PrismGizmo {
    fn default() -> PrismGizmo {
        PrismGizmo {
            style: HandleStyle::default(),
            crossed: Color::from_hex(0xf2495c),
            corners: true,
            walls: true,
            adds: true,
            removes: true,
            top: true,
            bottom: true,
        }
    }
}

/// One of its handles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum On {
    Top,
    Bottom,
    /// Corner `i`.
    Corner(usize),
    /// The wall from corner `i` to the next.
    Wall(usize),
    /// The floor's edge there, for a new corner.
    Edge(usize),
}

impl On {
    fn code(self) -> u32 {
        let of = |i: usize, k: u32| (i as u32).wrapping_mul(3).wrapping_add(2 + k);
        match self {
            On::Top => 0,
            On::Bottom => 1,
            On::Corner(i) => of(i, 0),
            On::Wall(i) => of(i, 1),
            On::Edge(i) => of(i, 2),
        }
    }

    fn from_code(code: u32) -> On {
        let i = (code.max(2) as usize - 2) / 3;
        match code {
            0 => On::Top,
            1 => On::Bottom,
            _ => match (code - 2) % 3 {
                0 => On::Corner(i),
                1 => On::Wall(i),
                _ => On::Edge(i),
            },
        }
    }
}

/// A volume whose handles are looked at: as it was when a drag began, or as it is.
struct Shown<'a> {
    prism: &'a Prism,
    gizmo: &'a PrismGizmo,
    put: Placement,
    up: Vec3,
    /// What a corner can go along.
    free: [Vec3; 2],
    /// 1 when it goes round counterclockwise seen from its top, or else -1.
    round: f32,
}

impl Shown<'_> {
    fn point(&self, i: usize) -> Vec3 {
        self.prism.points[i % self.prism.points.len()]
    }

    /// The way wall `i` faces.
    fn out(&self, i: usize) -> Option<Vec3> {
        unit(scale(cross(sub(self.point(i + 1), self.point(i)), self.up), self.round))
    }

    /// The middle of wall `i`.
    fn wall(&self, i: usize) -> Vec3 {
        along(
            mix(self.point(i), self.point(i + 1), 0.5),
            self.up,
            self.prism.height / 2.0,
        )
    }

    /// The middle of its outline, by how long its edges are.
    fn middle(&self) -> Vec3 {
        let from = self.point(0);
        let (mut sum, mut all) = ([0.0; 3], 0.0);
        for i in 0..self.prism.points.len() {
            let [a, b] = [i, i + 1].map(|i| sub(self.point(i), from));
            let long = length(sub(b, a));
            sum = add(sum, scale(mix(a, b, 0.5), long));
            all += long;
        }
        if all > 0.0 {
            add(from, scale(sum, 1.0 / all))
        } else {
            from
        }
    }

    /// Whether handle `on` is there and may change anything.
    fn has(&self, on: On) -> bool {
        let (g, locked) = (self.gizmo, self.gizmo.style.locked);
        let there = |i: usize| i < self.prism.points.len();
        locked != Locked::ALL
            && match on {
                On::Top => g.top && !locked.stops(self.up),
                On::Bottom => g.bottom && !locked.stops(scale(self.up, -1.0)),
                On::Corner(i) => g.corners && there(i) && self.free[0] != [0.0; 3],
                On::Edge(i) => g.adds && there(i) && self.free[0] != [0.0; 3],
                On::Wall(i) => g.walls && there(i) && self.out(i).is_some_and(|out| !locked.stops(out)),
            }
    }

    /// How a corner at `at` is dragged.
    fn grip(&self, at: Vec3) -> Option<Grip> {
        let [a, b] = self.free.map(|a| self.put.way(a));
        let (like, axis) = if self.free[1] == [0.0; 3] {
            (Part::MoveAxis(0), unit(a)?)
        } else {
            (Part::MovePlane(0), unit(cross(a, b))?)
        };
        Some(Grip {
            like,
            at: self.put.put(at),
            axes: [axis; 3],
            value: [at, [0.0; 3]],
            reach: None,
        })
    }

    /// How a wall, the top or the bottom at `at` is dragged along `out`.
    fn slide(&self, at: Vec3, out: Vec3) -> Option<Grip> {
        Some(Grip {
            like: Part::MoveAxis(0),
            at: self.put.put(at),
            axes: [unit(self.put.way(out))?; 3],
            value: [at, [0.0; 3]],
            reach: None,
        })
    }

    /// How far along `out` a drag went, in the volume's own units.
    fn slid(&self, held: &Held, out: Vec3) -> f32 {
        let out = self.put.way(out);
        dot(held.amount, out) / dot(out, out)
    }

    /// Where a drag took a corner that was at `was`.
    fn went(&self, held: &Held, was: Vec3) -> Vec3 {
        let [a, b] = self.free.map(|a| self.put.way(a));
        let d = held.amount;
        // The two aren't square to each other when it's stretched.
        let (aa, ab, bb) = (dot(a, a), dot(a, b), dot(b, b));
        let (x, y) = match aa * bb - ab * ab {
            det if det > 0.0 => (
                (dot(d, a) * bb - dot(d, b) * ab) / det,
                (dot(d, b) * aa - dot(d, a) * ab) / det,
            ),
            _ => (dot(d, a) / aa, 0.0),
        };
        (self.free.into_iter().zip([x, y])).fold(was, |to, (a, by)| {
            along(to, a, held.by(self.gizmo.style.step, dot(was, a), by))
        })
    }
}

/// How far apart two points are on the screen, in pixels, when both are in front of the camera.
fn seen_apart(view: &Frame3d, a: Vec3, b: Vec3) -> Option<f32> {
    let [a, b] = [a, b].map(|p| view.view(p));
    (a[2] > view.near && b[2] > view.near).then(|| pixels(view.screen(a), view.screen(b)))
}

/// What a drag made of a volume.
struct Made {
    prism: Prism,
    /// Where the corner that's dragged is in it, if it's not on one beside it.
    corner: Option<usize>,
    /// Where its handle is.
    at: Vec3,
}

impl GizmoFrame<'_, '_, '_> {
    /// A perimeter volume, moved, turned and scaled by `place`, with handles that shape it ([`PrismGizmo`] turns each kind
    /// off):
    ///
    /// - its corners go along the floor, and one dragged onto the corner beside it is taken out;
    /// - its walls go in and out;
    /// - a drag from anywhere on an edge of its floor puts a new corner there;
    /// - its top and its bottom go up and down, and with [`GizmoInput::from_middle`](super::GizmoInput::from_middle) both at
    ///   once.
    ///
    /// Its outline is drawn in [`PrismGizmo::crossed`] while it crosses itself. Each frame of a drag makes it anew from how it
    /// was when the drag began, so an app that won't have that puts the last one back that didn't ([`Prism::crosses`]), and
    /// the drag goes on.
    ///
    /// ```
    /// # extern crate ruin_paint as ruin;
    /// # use ruin::paint::view3d::gizmo::{GizmoInput, Gizmos, Prism, PrismGizmo};
    /// # use ruin::paint::view3d::scene::Transform;
    /// # use ruin::paint::view3d::{Camera, Color, View3d};
    /// # let camera = Camera::orbit([0.0; 3], 30.0, 25.0, 12.0);
    /// # let (mut gizmos, mut view, input) = (Gizmos::default(), View3d::new(camera), GizmoInput::new(camera, [800.0, 600.0]));
    /// let outline = [[0.0; 3], [4.0, 0.0, 0.0], [4.0, 0.0, 3.0], [0.0, 0.0, 3.0]];
    /// let mut zone = Prism::new(outline, 2.0);
    /// # let delete_pressed = false;
    /// // Each frame:
    /// view.record(|d| {
    ///     let mut g = gizmos.frame(d, &input);
    ///     let edit = g.prism(1, &Transform::IDENTITY, &mut zone, &PrismGizmo::default());
    ///     g.draw().no_stroke().fill(Color::from_hex(0x4a90ff).with_alpha(0.2)).prism(&zone.points, zone.lifted());
    ///     if let Some(before) = edit.finished(zone.clone()) {
    ///         // One undo step: from `before` to `zone`.
    ///     }
    /// });
    /// if delete_pressed && let Some(corner) = gizmos.picked_corner(1) {
    ///     zone.remove(corner);
    /// }
    /// ```
    pub fn prism(&mut self, id: u64, place: &Transform, prism: &mut Prism, gizmo: &PrismGizmo) -> Edit<Prism> {
        let idle = |p: &Prism| still(p.clone());
        let fit =
            |p: &Prism| p.points.len() >= LEAST && p.points.iter().flatten().chain([&p.height]).all(|v| v.is_finite());
        let (Some(up), Some(view), true) = (unit(prism.up), self.view, place.valid() && fit(prism)) else {
            return idle(prism);
        };
        if prism.height < 0.0 {
            return idle(prism);
        }

        let grabbed = self.kit.grab.as_ref().filter(|g| g.handle.id == id);
        let Some((on, start)) = grabbed.map(|g| (On::from_code(g.handle.part), g.start.as_ref().map(|s| s.was[0])))
        else {
            let hot = self.kit.hot.filter(|h| self.kit.grab.is_none() && h.id == id);
            let now = Shown::of(prism, gizmo, place, up);
            let over = hot.map(|h| On::from_code(h.part)).filter(|on| now.has(*on));
            self.outline(&now, over.is_some());
            self.handles(id, &now, &view);
            return Edit {
                phase: if over.is_some() { Phase::Hovered } else { Phase::Idle },
                ..idle(prism)
            };
        };

        // What's dragged is made anew each frame from how it was.
        let was = match (&self.kit.outline, start) {
            (Some(was), Some(_)) => was.clone(),
            _ => prism.clone(),
        };
        let from = Shown::of(&was, gizmo, place, up);
        let grip = Some(()).filter(|()| from.has(on)).and_then(|()| match on {
            On::Top => from.slide(along(from.middle(), up, was.height), up),
            On::Bottom => from.slide(from.middle(), up),
            On::Corner(i) => from.grip(from.point(i)),
            On::Wall(i) => from.slide(from.wall(i), from.out(i)?),
            On::Edge(i) => {
                let at = start.or_else(|| self.taken(&from, i, &view));
                from.grip(at?)
            }
        });
        let Some(grip) = grip else {
            self.outline(&Shown::of(prism, gizmo, place, up), false);
            return idle(prism);
        };
        let grabbed_at = grip.value[0];
        let held = self.hold(id, on.code(), &gizmo.style, grip);
        if held.phase == Phase::Began {
            self.kit.outline = Some(was.clone());
        }
        let made = match held.phase {
            Phase::Dragging | Phase::Ended => self.made(&from, on, &held, &view),
            _ => Made {
                prism: was.clone(),
                corner: match on {
                    On::Corner(i) => Some(i),
                    _ => None,
                },
                at: grabbed_at,
            },
        };
        if matches!(on, On::Corner(_) | On::Edge(_)) && !held.phase.idle() {
            self.kit.picked = made.corner.map(|i| (id, i));
        }
        let edit = held.set(prism, was.clone(), made.prism);

        let now = Shown::of(prism, gizmo, place, up);
        self.outline(&now, true);
        self.dragged_part(id, on, &now, &made.at, &view);
        let n = prism.points.len();
        if let (Some(i), Phase::Dragging, true) = (made.corner, held.phase, gizmo.removes && n > LEAST) {
            // Where it can be dropped to be taken out.
            for beside in [i + n - 1, i + 1] {
                self.spot(
                    now.put.put(now.point(beside)),
                    0.6 * gizmo.style.size,
                    gizmo.style.color,
                );
            }
        }
        let at = now.put.put(made.at);
        let grows = |out: Vec3| length(now.put.way(out));
        match on {
            On::Top | On::Bottom => self.told(&held, at, &gizmo.style, || format!("{:.2}", prism.height * grows(up))),
            On::Wall(i) => {
                let out = from.out(i).unwrap_or(up);
                let by = dot(sub(prism.points[i], was.points[i]), out);
                self.told(&held, at, &gizmo.style, || format!("{:.2}", by * grows(out)));
            }
            On::Corner(_) | On::Edge(_) if made.corner.is_some() => {
                let by = now.put.way(sub(made.at, grabbed_at));
                self.told(&held, at, &gizmo.style, || moved(by));
            }
            On::Corner(_) | On::Edge(_) => {}
        }
        if self.ended {
            self.renamed(id, on, made.corner);
        }
        edit
    }

    /// Where edge `i` of `from` was taken: the nearest of it to the pointer.
    fn taken(&self, from: &Shown<'_>, i: usize, view: &Frame3d) -> Option<Vec3> {
        let at = self.kit.grab.as_ref().map(|g| g.at).or(self.input.at)?;
        let [a, b] = [i, i + 1].map(|i| from.point(i));
        let pivot = from.put.put(a);
        let edge = sub(from.put.put(b), pivot);
        let t = on_axis(view, at, pivot, unit(edge)?)? / length(edge);
        Some(mix(a, b, t.clamp(0.0, 1.0)))
    }

    /// What dragging `on` made of `from`.
    fn made(&self, from: &Shown<'_>, on: On, held: &Held, view: &Frame3d) -> Made {
        let (g, up) = (from.gizmo, from.up);
        let mut prism = from.prism.clone();
        let both = self.input.from_middle && from.has(On::Top) && from.has(On::Bottom);
        match on {
            On::Top | On::Bottom => {
                let by = from.slid(held, up);
                let high = from.prism.height;
                let (sunk, rose) = if on == On::Top {
                    let by = held
                        .by(g.style.step, high, by)
                        .max(if both { -high / 2.0 } else { -high });
                    (if both { -by } else { 0.0 }, by)
                } else {
                    let floor = dot(from.point(0), up);
                    let by = held
                        .by(g.style.step, floor, by)
                        .min(if both { high / 2.0 } else { high });
                    (by, if both { -by } else { 0.0 })
                };
                if sunk != 0.0 {
                    for p in &mut prism.points {
                        *p = along(*p, up, sunk);
                    }
                }
                prism.height = (high + rose - sunk).max(0.0);
                let middle = along(from.middle(), up, sunk);
                Made {
                    at: match on {
                        On::Top => along(middle, up, prism.height),
                        _ => middle,
                    },
                    prism,
                    corner: None,
                }
            }
            On::Wall(i) => {
                let out = from.out(i).unwrap_or(up);
                let by = held.by(g.style.step, dot(from.point(i), out), from.slid(held, out));
                let n = prism.points.len();
                for k in [i, (i + 1) % n] {
                    prism.points[k] = along(prism.points[k], out, by);
                }
                Made {
                    at: along(from.wall(i), out, by),
                    prism,
                    corner: None,
                }
            }
            On::Corner(_) | On::Edge(_) => {
                let was = held.was[0];
                let still = held.amount == [0.0; 3];
                let (at, i) = match on {
                    On::Edge(_) if still => {
                        // Pressed, and nowhere to go yet.
                        return Made {
                            prism,
                            corner: None,
                            at: was,
                        };
                    }
                    On::Edge(i) => {
                        let at = from.went(held, was);
                        prism.points.insert(i + 1, at);
                        (at, i + 1)
                    }
                    On::Corner(i) | On::Wall(i) => {
                        let at = if still { was } else { from.went(held, was) };
                        prism.points[i] = at;
                        (at, i)
                    }
                    On::Top | On::Bottom => (was, 0),
                };
                let n = prism.points.len();
                let near = |a: Vec3, b: Vec3| {
                    seen_apart(view, from.put.put(a), from.put.put(b)).is_some_and(|px| px < g.style.size)
                };
                // Onto a corner beside it that it wasn't on to begin with.
                let onto = [(i + n - 1) % n, (i + 1) % n]
                    .map(|k| prism.points[k])
                    .into_iter()
                    .find(|p| g.removes && !still && n > LEAST && near(at, *p) && !near(was, *p));
                match onto {
                    Some(beside) => {
                        prism.points.remove(i);
                        Made {
                            prism,
                            corner: None,
                            at: beside,
                        }
                    }
                    None => Made {
                        prism,
                        corner: Some(i),
                        at,
                    },
                }
            }
        }
    }

    /// Draws the edges of `now`, `hot` or not, or in red when they cross.
    fn outline(&mut self, now: &Shown<'_>, hot: bool) {
        let g = now.gizmo;
        let color = match hot {
            _ if now.prism.crosses() => g.crossed,
            true => g.style.hot,
            false => g.style.color,
        };
        let floor: Vec<Vec3> = now.prism.points.iter().map(|p| now.put.put(*p)).collect();
        let lift = now.put.way(scale(now.up, now.prism.height));
        self.on_top(|d| {
            d.no_fill()
                .stroke(Stroke::px(1.5).color(color.with_alpha(color.a * 0.7)));
            d.polygon(&floor);
            if now.prism.height > 0.0 {
                let top: Vec<Vec3> = floor.iter().map(|p| add(*p, lift)).collect();
                d.polygon(&top);
                for (a, b) in floor.iter().zip(&top) {
                    d.segment(*a, *b);
                }
            }
        });
    }

    /// Draws every handle of `now`, with none of them dragged.
    fn handles(&mut self, id: u64, now: &Shown<'_>, view: &Frame3d) {
        let style = now.gizmo.style;
        let n = now.prism.points.len();
        let cone = HandleStyle {
            shape: HandleShape::Cone,
            ..style
        };
        let picked = self.kit.picked_corner(id);
        for on in [On::Bottom, On::Top] {
            if now.has(on) {
                let at = match on {
                    On::Top => along(now.middle(), now.up, now.prism.height),
                    _ => now.middle(),
                };
                self.pointer(id, on, now, at, view);
            }
        }
        for i in 0..n {
            let [a, b] = [i, i + 1].map(|i| now.put.put(now.point(i)));
            // One that's short on the screen has no room for more than its corners.
            let long = seen_apart(view, a, b).is_some_and(|px| px > 4.0 * style.size);
            let wall = now.put.put(now.wall(i));
            let walls = long && now.has(On::Wall(i));
            if walls && let Some(out) = now.out(i) {
                self.knob(id, On::Wall(i).code(), wall, now.put.way(out), &cone);
            }
            if !now.has(On::Edge(i)) || style.size.is_nan() || style.size <= 0.0 {
                continue;
            }
            let Some((handle, color)) = self.lit(id, On::Edge(i).code(), &style) else {
                continue;
            };
            self.target(handle, 1, TargetKind::Line(1.5), [a, b]);
            let small = 0.6 * style.size;
            if self.look(handle) == Look::Hot {
                // Where a new corner would be.
                if let Some(at) = self.taken(now, i, view) {
                    self.spot(now.put.put(at), small, color);
                }
            } else {
                let middle = mix(a, b, 0.5);
                let clear = !walls || seen_apart(view, middle, wall).is_some_and(|px| px > 1.5 * style.size);
                if long && clear {
                    self.spot(middle, small, color.with_alpha(color.a * 0.7));
                }
            }
        }
        for i in (0..n).filter(|i| now.has(On::Corner(*i))) {
            let at = now.put.put(now.point(i));
            let style = match picked == Some(i) {
                true => HandleStyle {
                    size: 1.3 * style.size,
                    color: style.hot,
                    ..style
                },
                false => style,
            };
            self.knob(id, On::Corner(i).code(), at, now.put.way(now.up), &style);
        }
    }

    /// Draws handle `on` of `now`, which is dragged, at `at`.
    fn dragged_part(&mut self, id: u64, on: On, now: &Shown<'_>, at: &Vec3, view: &Frame3d) {
        let style = now.gizmo.style;
        match on {
            On::Top | On::Bottom => self.pointer(id, on, now, *at, view),
            On::Wall(i) => {
                let cone = HandleStyle {
                    shape: HandleShape::Cone,
                    ..style
                };
                let out = now.out(i).unwrap_or(now.up);
                self.knob(id, on.code(), now.put.put(*at), now.put.way(out), &cone);
            }
            On::Corner(_) | On::Edge(_) => self.knob(id, on.code(), now.put.put(*at), now.put.way(now.up), &style),
        }
    }

    /// Draws the handle of the top or the bottom, `at` the middle of it: a cone just past it, so that a flat volume's two are
    /// apart.
    fn pointer(&mut self, id: u64, on: On, now: &Shown<'_>, at: Vec3, view: &Frame3d) {
        let style = HandleStyle {
            shape: HandleShape::Cone,
            ..now.gizmo.style
        };
        let at = now.put.put(at);
        let up = now.put.way(now.up);
        let out = if on == On::Top { up } else { scale(up, -1.0) };
        let z = view.view(at)[2];
        if z > view.near
            && let Some(way) = unit(out)
        {
            self.knob(
                id,
                on.code(),
                along(at, way, style.size / view.px_per_unit(z)),
                out,
                &style,
            );
        }
    }

    /// A dot `wide` pixels wide that takes no pointer.
    fn spot(&mut self, at: Vec3, wide: f32, color: Color) {
        self.on_top(|d| {
            let edge = Color::rgba(0.04, 0.05, 0.07, 0.8 * color.a);
            d.fill(color).stroke(Stroke::px(1.5).color(edge));
            d.disc(at, Px(wide / 2.0)).facing_camera();
        });
    }

    /// Once `on` is let go, what's under the pointer is the corner that it's now, at `corner`, or none when it was taken out.
    fn renamed(&mut self, id: u64, on: On, corner: Option<usize>) {
        if !matches!(on, On::Corner(_) | On::Edge(_)) {
            return;
        }
        let was = Handle { id, part: on.code() };
        match corner {
            Some(i) => {
                for t in self.kit.next.iter_mut().filter(|t| t.handle == was) {
                    t.handle.part = On::Corner(i).code();
                }
            }
            None => self.kit.next.retain(|t| t.handle != was),
        }
    }
}

impl<'a> Shown<'a> {
    fn of(prism: &'a Prism, gizmo: &'a PrismGizmo, place: &Transform, up: Vec3) -> Shown<'a> {
        let round = if outline::seen(&prism.points, up).1 < 0.0 {
            -1.0
        } else {
            1.0
        };
        Shown {
            prism,
            gizmo,
            put: Placement::from(*place),
            up,
            free: gizmo.style.locked.freed(up),
            round,
        }
    }
}
