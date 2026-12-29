//! Drawing a scene: each node's values worked out from its layers and its parent's, its shape placed in the
//! scene by its transforms, and the result added to a [`Draw3d`] as an app's own shapes are.

use std::sync::Arc;

use super::super::model::turned;
use super::super::{
    Added, Color, Draw3d, Geometry, HIDDEN, Length, LineCap, LineJoin, Placement, Px, Round, Stroke, Vec3, World,
};
use super::{Kind, Node, Paint, Scene, SceneNode, Style, Transform};

/// A transform as a matrix: `m` (rows) times a point, plus `t`; `s` the scale it gives lengths, the cube root of
/// how it scales volumes, exactly 1 for one that only turns and moves; `turn` how it turns, a unit quaternion;
/// `identity` whether it only moves.
#[derive(Clone, Copy, Debug)]
pub(super) struct Affine {
    m: [Vec3; 3],
    t: Vec3,
    s: f32,
    turn: [f32; 4],
    identity: bool,
}

impl Affine {
    const IDENTITY: Affine = Affine {
        m: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        t: [0.0; 3],
        s: 1.0,
        turn: [0.0, 0.0, 0.0, 1.0],
        identity: true,
    };

    pub(super) fn of(t: &Transform) -> Affine {
        let [x, y, z, w] = t.rotate;
        let l2 = x * x + y * y + z * z + w * w;
        let k = 2.0 / l2;
        let r = [
            [1.0 - k * (y * y + z * z), k * (x * y - z * w), k * (x * z + y * w)],
            [k * (x * y + z * w), 1.0 - k * (x * x + z * z), k * (y * z - x * w)],
            [k * (x * z - y * w), k * (y * z + x * w), 1.0 - k * (x * x + y * y)],
        ];
        let sc = t.scale;
        let m = r.map(|row| [row[0] * sc[0], row[1] * sc[1], row[2] * sc[2]]);
        let s = if sc[0] == sc[1] && sc[1] == sc[2] {
            sc[0].abs()
        } else {
            (sc[0] * sc[1] * sc[2]).abs().cbrt()
        };
        let turned = x != 0.0 || y != 0.0 || z != 0.0;
        Affine {
            m,
            t: t.translate,
            s,
            turn: t.rotate.map(|v| v / l2.sqrt()),
            identity: !turned && sc == [1.0; 3],
        }
    }

    pub(super) fn point(&self, p: Vec3) -> Vec3 {
        let d = self.dir(p);
        [d[0] + self.t[0], d[1] + self.t[1], d[2] + self.t[2]]
    }

    pub(super) fn dir(&self, v: Vec3) -> Vec3 {
        self.m.map(|r| r[0] * v[0] + r[1] * v[1] + r[2] * v[2])
    }

    fn length(&self, l: Length) -> Length {
        match l {
            World(v) => World(v * self.s),
            other => other,
        }
    }

    /// This one after `inner`: what places a node whose own transform is `inner` in a group placed by this.
    fn then(&self, inner: &Affine) -> Affine {
        if inner.identity {
            return Affine {
                t: self.point(inner.t),
                ..*self
            };
        }
        let col = |j: usize| [inner.m[0][j], inner.m[1][j], inner.m[2][j]];
        let cols = [self.dir(col(0)), self.dir(col(1)), self.dir(col(2))];
        Affine {
            m: [0, 1, 2].map(|i| [cols[0][i], cols[1][i], cols[2][i]]),
            t: self.point(inner.t),
            s: self.s * inner.s,
            turn: turned(self.turn, inner.turn),
            identity: false,
        }
    }

    fn round(&self, r: &Round) -> Round {
        Round {
            center: self.point(r.center),
            normal: r.normal.map(|n| self.dir(n)),
            radius: self.length(r.radius),
            from: self.dir(r.from),
            sweep: r.sweep,
        }
    }

    /// `g` placed in the scene, lit by `light`.
    fn place(&self, g: &Geometry, light: Vec3) -> Geometry {
        let p = |v: Vec3| self.point(v);
        match g {
            Geometry::Segment([a, b]) => Geometry::Segment([p(*a), p(*b)]),
            Geometry::Polyline { points, closed } => Geometry::Polyline {
                points: if self.identity {
                    points.clone()
                } else {
                    points.iter().map(|v| p(*v)).collect()
                },
                closed: *closed,
            },
            Geometry::Ring(r) => Geometry::Ring(self.round(r)),
            Geometry::Disc(r) => Geometry::Disc(self.round(r)),
            Geometry::Grid { origin, u, v, cells } => Geometry::Grid {
                origin: p(*origin),
                u: self.dir(*u),
                v: self.dir(*v),
                cells: *cells,
            },
            Geometry::Arrow { ends: [a, b], head } => Geometry::Arrow {
                ends: [p(*a), p(*b)],
                head: self.length(*head),
            },
            Geometry::Sphere { center, radius, .. } => Geometry::Sphere {
                center: p(*center),
                radius: self.length(*radius),
                light,
            },
            Geometry::Capsule {
                ends: [a, b], radius, ..
            } => Geometry::Capsule {
                ends: [p(*a), p(*b)],
                radius: self.length(*radius),
                light,
            },
            Geometry::Block {
                center, axes, taper, ..
            } => Geometry::Block {
                center: p(*center),
                axes: axes.map(|a| self.dir(a)),
                taper: *taper,
                light,
            },
            Geometry::Flat { path, at, size, plane } => Geometry::Flat {
                path: path.clone(),
                at: p(*at),
                size: self.length(*size),
                plane: match plane {
                    Some([a, b]) if !self.identity => Added::plane(self.dir(*a), self.dir(*b)).or(*plane),
                    _ => *plane,
                },
            },
            Geometry::Mesh { mesh, .. } => Geometry::Mesh {
                mesh: if self.identity {
                    mesh.clone()
                } else {
                    Arc::new(mesh.placed(p, |n| self.dir(n)))
                },
                light,
            },
            Geometry::Model { model, place } => Geometry::Model {
                model: model.clone(),
                place: Placement::new(self.t, self.m, self.turn).then(place),
            },
        }
    }
}

/// Where a model is drawn that a node placed by `t` holds: a scale that mirrors it leaves it unmirrored.
impl From<Transform> for Placement {
    fn from(t: Transform) -> Placement {
        let a = Affine::of(&t);
        Placement::new(a.t, a.m, a.turn)
    }
}

/// A node's values, worked out: what its shape is drawn with, and what what it holds inherits.
#[derive(Clone, Copy, Debug)]
struct Computed {
    fill: Option<Color>,
    stroke: Option<Color>,
    width: Length,
    dash: Option<[Length; 2]>,
    cap: LineCap,
    join: LineJoin,
    /// `None` where nothing says: [`HIDDEN`], and 0 for a grid.
    hidden: Option<f32>,
    /// Its opacity times its groups'.
    opacity: f32,
    visible: bool,
    pickable: bool,
}

impl Computed {
    /// What the top of the scene inherits: [`Draw3d`]'s defaults.
    const TOP: Computed = Computed {
        fill: None,
        stroke: Some(Color::WHITE),
        width: Px(1.0),
        dash: None,
        cap: LineCap::Round,
        join: LineJoin::Round,
        hidden: None,
        opacity: 1.0,
        visible: true,
        pickable: true,
    };

    /// `node`'s values, inheriting from `parent`.
    fn of(
        node: &Node,
        states: u8,
        material: Option<&Style>,
        parent: &Computed,
        var: &dyn Fn(&str) -> Option<Color>,
    ) -> Computed {
        let layers = [
            Some(&node.overrides),
            Some(&node.tracks),
            (states & ACTIVE != 0).then_some(&node.active),
            (states & HOVER != 0).then_some(&node.hover),
            Some(&node.own),
            Some(&node.styled),
            material,
        ];
        macro_rules! pick {
            ($field:ident, $inherit:expr) => {
                layers
                    .iter()
                    .flatten()
                    .find_map(|s| s.$field.clone())
                    .unwrap_or($inherit)
            };
        }
        let paint = |p: Option<&Paint>, inherit: Option<Color>| match p {
            None => inherit,
            Some(Paint::None) => None,
            Some(Paint::Color(c)) => Some(*c),
            Some(Paint::Var { name, fallback }) => match var(name).or(*fallback) {
                Some(c) => Some(c),
                None => inherit,
            },
        };
        let fill = layers.iter().flatten().find_map(|s| s.fill.as_ref());
        let stroke = layers.iter().flatten().find_map(|s| s.stroke.as_ref());
        let opacity = layers.iter().flatten().find_map(|s| s.opacity).unwrap_or(1.0);
        Computed {
            fill: paint(fill, parent.fill),
            stroke: paint(stroke, parent.stroke),
            width: pick!(stroke_width, parent.width),
            dash: pick!(stroke_dasharray, parent.dash),
            cap: pick!(stroke_linecap, parent.cap),
            join: pick!(stroke_linejoin, parent.join),
            hidden: layers
                .iter()
                .flatten()
                .find_map(|s| s.hidden_line_opacity)
                .or(parent.hidden),
            opacity: parent.opacity * opacity,
            visible: pick!(visible, parent.visible),
            pickable: pick!(pickable, parent.pickable),
        }
    }

    fn fade(&self, c: Color) -> Color {
        if self.opacity < 1.0 {
            c.with_alpha(c.a * self.opacity)
        } else {
            c
        }
    }
}

/// The states a node is in, as bits.
const HOVER: u8 = 1;
const ACTIVE: u8 = 2;

impl Scene {
    /// Each node's states, by its index: each hovered or pressed node's, and its groups'.
    fn states(&self) -> Vec<u8> {
        let mut states = Vec::new();
        for (list, bit) in [(&self.hovered, HOVER), (&self.pressed, ACTIVE)] {
            for &n in list {
                if self.node(n).is_none() {
                    continue;
                }
                if states.is_empty() {
                    states = vec![0; self.nodes.len()];
                }
                let mut at = Some(n.index);
                while let Some(i) = at {
                    states[i as usize] |= bit;
                    at = self.nodes[i as usize].parent;
                }
            }
        }
        states
    }

    /// Draws the scene into `d`, after what's there: each node in turn, each group before what it holds, each
    /// shape with its node's values ([module docs](super)) and picked as its node. `var` gives the color a custom
    /// property names (`var("--accent")`), or `None` where it isn't set; [`Scene::vars`] lists those it asks for.
    /// What `d`'s fill, stroke, pick and light were is as it was after.
    pub fn record(&self, d: &mut Draw3d<'_>, var: &dyn Fn(&str) -> Option<Color>) {
        self.record_in(None, d, var);
    }

    /// Draws `node` and what it holds into `d` as [`Scene::record`] draws them, where they are in the scene and
    /// with what they inherit, and nothing else of the scene: for the room it takes ([`Camera::fitted`]). Nothing
    /// for a node that isn't in the scene.
    ///
    /// [`Camera::fitted`]: super::super::Camera::fitted
    pub fn record_node(&self, node: SceneNode, d: &mut Draw3d<'_>, var: &dyn Fn(&str) -> Option<Color>) {
        if self.contains(node) {
            self.record_in(Some(node.index), d, var);
        }
    }

    /// [`Scene::record`], or only `only` and what it holds.
    fn record_in(&self, only: Option<u32>, d: &mut Draw3d<'_>, var: &dyn Fn(&str) -> Option<Color>) {
        let saved = (d.fill, d.stroke, d.pick, d.light);
        let light = self.light();
        let states = self.states();
        // Each node with its group's place and values, and whether it's drawn: in `only`, or anywhere without one.
        let mut stack: Vec<(u32, Affine, Computed, bool)> = self
            .roots
            .iter()
            .rev()
            .map(|i| (*i, Affine::IDENTITY, Computed::TOP, only.is_none()))
            .collect();
        while let Some((i, outer, inherited, within)) = stack.pop() {
            let drawn = within || only == Some(i);
            let node = &self.nodes[i as usize];
            let material = node.material.as_deref().and_then(|m| self.material(m));
            let state = states.get(i as usize).copied().unwrap_or(0);
            let values = Computed::of(node, state, material, &inherited, var);
            let at = outer.then(&Affine::of(&node.transform));
            for c in node.children.iter().rev() {
                stack.push((*c, at, values, drawn));
            }
            if !values.visible || !drawn {
                continue;
            }
            d.fill = values.fill.map(|c| values.fade(c));
            d.stroke = values.stroke.map(|c| Stroke {
                width: values.width,
                color: values.fade(c),
                dash: values.dash,
                cap: values.cap,
                join: values.join,
                hidden: values.hidden.unwrap_or(match node.shape.kind {
                    Kind::Geometry(Geometry::Grid { .. }) => 0.0,
                    _ => HIDDEN,
                }),
                least_px: 0.0,
            });
            d.pick = values.pickable.then(|| self.handle(i).pick_id());
            match &node.shape.kind {
                Kind::Group | Kind::Empty => {}
                Kind::Geometry(g) => {
                    let mut g = at.place(g, light);
                    if let Geometry::Model { place, .. } = &mut g {
                        place.opacity *= values.opacity;
                    }
                    d.add(g);
                }
                Kind::Text(text, g) => {
                    let Geometry::Flat { at: p, size, plane, .. } = at.place(g, light) else {
                        continue;
                    };
                    // Laid in its plane as it was worked out when the shape was made, not worked out again.
                    if let Some(Geometry::Flat { plane: to, .. }) = d.text(p, text, size).shape.map(|s| &mut s.geometry)
                    {
                        *to = plane;
                    }
                }
            }
        }
        (d.fill, d.stroke, d.pick, d.light) = saved;
    }
}
