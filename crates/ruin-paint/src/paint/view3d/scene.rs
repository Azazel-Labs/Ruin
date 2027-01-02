//! Scenes: what a 3D view shows, kept from frame to frame as a tree of nodes rather than drawn again by the app
//! each frame ([`Draw3d`]).
//!
//! A node is a group or one of the shapes [`Draw3d`] draws ([`Shape`]), placed by its own [`Transform`] inside
//! its parent's. It can have a name and classes, so an app (and one day a style sheet) can find it, and its look
//! comes from its properties ([`Style`]): a fill, a stroke and the stroke's width, dashes, caps and joins, how
//! faded its lines are behind solids, its opacity, whether it's drawn and whether a click picks it. They're
//! named and written as CSS names and writes them (`stroke-width: 2px`, `fill: var(--accent)`).
//!
//! Each property's value comes from the first of these layers that sets it, from the top:
//!
//! 1. the app's overrides ([`Scene::set_override`]): a selection, say, over everything else;
//! 2. timeline tracks (nothing fills this layer yet);
//! 3. its values while it's pressed, then while it's hovered ([`Scene::set_state_style`]), as `:active` and
//!    `:hover` rules would set them: a node is hovered while a pointer is on it or on a node in it
//!    ([`Scene::set_hovered`]), and pressed the same way ([`Scene::set_pressed`]);
//! 4. the node's own values ([`Scene::set_style`], [`Scene::set_property`]);
//! 5. style rules (nothing fills this layer yet: it's where a style sheet's rules will go);
//! 6. its material ([`Scene::set_material`]): a named set of values that many nodes share;
//!
//! and failing all of them, from its parent (every property but `opacity`, which multiplies down the tree
//! instead), and at the top from the defaults, which are [`Draw3d`]'s: no fill, a 1px white stroke with round
//! caps and joins, lines faded to [`HIDDEN`](super::HIDDEN) behind solids. A `var()` reads a custom property of the page's
//! element the scene is drawn in, so a theme colors the scene as it does the page; one that isn't set there,
//! with no fallback, leaves the property to its parent, as CSS does.
//!
//! [`Scene::record`] draws it into a [`Draw3d`], each shape picked as its node ([`SceneNode::from_pick`]).

mod file;
mod record;
mod style;

#[cfg(test)]
mod tests;

use ruin_css::{Change, SetError};
use std::sync::Arc;

pub use file::SceneFile;
pub use style::{PROPERTIES, Paint, Style, StyleError, parse_color};

use super::{Added, Draw3d, Geometry, LIGHT, Length, Mesh, Model3d, Placement, Shape3d, Vec3};

/// Sets one property of `style` from text, when there's a style to set it in.
fn put(style: Option<&mut Style>, property: &str, value: &str) -> Change<StyleError> {
    let Some(style) = style else {
        return Change::Failed(StyleError::Gone);
    };
    let mut to = style.clone();
    match to.set(property, value) {
        Ok(()) => Change::set(style, to),
        Err(why) => Change::Failed(why),
    }
}

/// A node of a [`Scene`]: a handle that stays the same while the node is there, and never names another node
/// after it's removed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SceneNode {
    index: u32,
    generation: u32,
}

/// The bit set in the pick ids of scene nodes, so a view's picks tell them from the ids an app gives the shapes
/// it draws itself ([`Draw3d::pick`]).
pub const SCENE_PICK: u64 = 1 << 63;

impl SceneNode {
    /// The node as a number, never 0: for a C API or a map key.
    pub fn to_bits(self) -> u64 {
        ((self.generation as u64) << 32) | (self.index as u64 + 1)
    }

    /// The node [`SceneNode::to_bits`] gave `bits`; `None` for 0 or a number it can't have given.
    pub fn from_bits(bits: u64) -> Option<SceneNode> {
        let index = (bits & 0xffff_ffff).checked_sub(1)?;
        let generation = bits >> 32;
        (generation < 1 << 31).then_some(SceneNode {
            index: index as u32,
            generation: generation as u32,
        })
    }

    /// The id a view's pick gives a shape of this node.
    pub fn pick_id(self) -> u64 {
        self.to_bits() | SCENE_PICK
    }

    /// The node a view's pick id names; `None` for an id an app gave a shape it drew itself.
    pub fn from_pick(id: u64) -> Option<SceneNode> {
        if id & SCENE_PICK == 0 {
            return None;
        }
        SceneNode::from_bits(id & !SCENE_PICK)
    }
}

/// What a scene node is: a group, which draws nothing of its own, or a shape as [`Draw3d`] draws it, in its
/// node's own space. Its constructors and modifiers are [`Draw3d`]'s, taking the same values.
#[derive(Clone, Debug, PartialEq)]
pub struct Shape {
    kind: Kind,
}

#[derive(Clone, Debug, PartialEq)]
enum Kind {
    Group,
    /// A shape its values left nothing of (a block with no size, a ring with no radius): drawn as nothing.
    Empty,
    Geometry(Geometry),
    /// Text, its path set when it's drawn: [`Geometry::Flat`] with an empty path.
    Text(Arc<str>, Geometry),
}

impl Shape {
    /// A group: nothing of its own, a place and a look for what it holds.
    pub fn group() -> Shape {
        Shape { kind: Kind::Group }
    }

    fn of(geometry: Option<Geometry>) -> Shape {
        Shape {
            kind: geometry.map_or(Kind::Empty, Kind::Geometry),
        }
    }

    /// [`Draw3d::segment`].
    pub fn segment(a: Vec3, b: Vec3) -> Shape {
        Shape::of(Some(Geometry::Segment([a, b])))
    }

    /// [`Draw3d::polyline`].
    pub fn polyline(points: &[Vec3]) -> Shape {
        Shape::of(Some(Geometry::Polyline {
            points: points.into(),
            closed: false,
        }))
    }

    /// [`Draw3d::polygon`].
    pub fn polygon(points: &[Vec3]) -> Shape {
        Shape::of(Some(Geometry::Polyline {
            points: points.into(),
            closed: true,
        }))
    }

    /// [`Draw3d::ring`].
    pub fn ring(center: Vec3, radius: Length) -> Shape {
        Shape::of(Draw3d::round(center, radius, 0.0, 360.0).map(Geometry::Ring))
    }

    /// [`Draw3d::arc`].
    pub fn arc(center: Vec3, radius: Length, from_deg: f32, sweep_deg: f32) -> Shape {
        Shape::of(Draw3d::round(center, radius, from_deg, sweep_deg).map(Geometry::Ring))
    }

    /// [`Draw3d::disc`].
    pub fn disc(center: Vec3, radius: Length) -> Shape {
        Shape::of(Draw3d::round(center, radius, 0.0, 360.0).map(Geometry::Disc))
    }

    /// [`Draw3d::sector`].
    pub fn sector(center: Vec3, radius: Length, from_deg: f32, sweep_deg: f32) -> Shape {
        Shape::of(Draw3d::round(center, radius, from_deg, sweep_deg).map(Geometry::Disc))
    }

    /// [`Draw3d::grid`].
    pub fn grid(origin: Vec3, u: Vec3, v: Vec3, cells: [u16; 2]) -> Shape {
        Shape::of(Some(Geometry::Grid { origin, u, v, cells }))
    }

    /// [`Draw3d::arrow`].
    pub fn arrow(from: Vec3, to: Vec3, head: Length) -> Shape {
        Shape::of(Some(Geometry::Arrow { ends: [from, to], head }))
    }

    /// [`Draw3d::sphere`], lit by the scene's light ([`Scene::set_light`]).
    pub fn sphere(center: Vec3, radius: Length) -> Shape {
        Shape::of(Some(Geometry::Sphere {
            center,
            radius,
            light: LIGHT,
        }))
    }

    /// [`Draw3d::capsule`], lit by the scene's light.
    pub fn capsule(a: Vec3, b: Vec3, radius: Length) -> Shape {
        Shape::of(Some(Geometry::Capsule {
            ends: [a, b],
            radius,
            light: LIGHT,
        }))
    }

    /// [`Draw3d::block`], lit by the scene's light.
    pub fn block(center: Vec3, size: Vec3) -> Shape {
        let ok = size.iter().all(|v| *v > 0.0 && v.is_finite()) && center.iter().all(|v| v.is_finite());
        let h = size.map(|v| v / 2.0);
        Shape::of(ok.then_some(Geometry::Block {
            center,
            axes: [[h[0], 0.0, 0.0], [0.0, h[1], 0.0], [0.0, 0.0, h[2]]],
            taper: 0.0,
            light: LIGHT,
        }))
    }

    /// [`Draw3d::mesh`], lit by the scene's light.
    pub fn mesh(mesh: &Arc<Mesh>) -> Shape {
        Shape::of(Some(Geometry::Mesh {
            mesh: mesh.clone(),
            light: LIGHT,
        }))
    }

    /// [`Draw3d::model`], in its own colors and light. It's picked whole, as its node. A scale that
    /// mirrors other shapes leaves it as it is.
    pub fn model(model: &Model3d) -> Shape {
        Shape::of(Some(Geometry::Model {
            model: model.clone(),
            place: Placement::HERE,
        }))
    }

    /// [`Draw3d::text`]: set in the font of the view's element when it's drawn.
    pub fn text(at: Vec3, text: &str, size: Length) -> Shape {
        Shape {
            kind: Kind::Text(
                text.into(),
                Geometry::Flat {
                    path: Arc::default(),
                    at,
                    size,
                    plane: None,
                },
            ),
        }
    }

    /// Its geometry: `None` for a group or an empty shape. Text's has no letters until it's drawn.
    pub(super) fn geometry(&self) -> Option<&Geometry> {
        match &self.kind {
            Kind::Group | Kind::Empty => None,
            Kind::Geometry(g) | Kind::Text(_, g) => Some(g),
        }
    }

    /// Applies one of [`Added`]'s modifiers to the geometry.
    fn modify(mut self, f: impl FnOnce(Added<'_>) -> Added<'_>) -> Shape {
        if let Kind::Geometry(g) | Kind::Text(_, g) = &mut self.kind {
            let mut shape = Shape3d {
                geometry: g.clone(),
                fill: None,
                stroke: None,
                pick: None,
                on_top: false,
            };
            f(Added {
                shape: Some(&mut shape),
            });
            *g = shape.geometry;
        }
        self
    }

    /// [`Added::normal`].
    pub fn normal(self, normal: Vec3) -> Shape {
        self.modify(|a| a.normal(normal))
    }

    /// [`Added::facing_camera`].
    pub fn facing_camera(self) -> Shape {
        self.modify(|a| a.facing_camera())
    }

    /// [`Added::along`].
    pub fn along(self, across: Vec3, up: Vec3) -> Shape {
        self.modify(|a| a.along(across, up))
    }

    /// [`Added::taper`].
    pub fn taper(self, share: f32) -> Shape {
        self.modify(|a| a.taper(share))
    }

    /// [`Added::turn`].
    pub fn turn(self, axis: Vec3, deg: f32) -> Shape {
        self.modify(|a| a.turn(axis, deg))
    }

    /// [`Added::stretch`].
    pub fn stretch(self, by: Vec3) -> Shape {
        self.modify(|a| a.stretch(by))
    }

    /// [`Added::fade`].
    pub fn fade(self, opacity: f32) -> Shape {
        self.modify(|a| a.fade(opacity))
    }

    /// [`Added::from`].
    pub fn from(self, from: Vec3) -> Shape {
        self.modify(|a| a.from(from))
    }

    /// Its type's name, as a style rule would match it: `group`, `segment`, `polyline`, `ring`, `disc`, `grid`,
    /// `arrow`, `sphere`, `capsule`, `block`, `text`, `mesh`, `model`, or `empty` for one its values left nothing of.
    pub fn kind(&self) -> &'static str {
        match &self.kind {
            Kind::Group => "group",
            Kind::Empty => "empty",
            Kind::Text(..) => "text",
            Kind::Geometry(g) => match g {
                Geometry::Segment(_) => "segment",
                Geometry::Polyline { .. } => "polyline",
                Geometry::Ring(_) => "ring",
                Geometry::Disc(_) => "disc",
                Geometry::Grid { .. } => "grid",
                Geometry::Arrow { .. } => "arrow",
                Geometry::Sphere { .. } => "sphere",
                Geometry::Capsule { .. } => "capsule",
                Geometry::Block { .. } => "block",
                Geometry::Flat { .. } => "text",
                Geometry::Mesh { .. } => "mesh",
                Geometry::Model { .. } => "model",
            },
        }
    }
}

/// Where a node is in its parent's space: scaled by `scale` (on each axis), then turned by `rotate` (a unit
/// quaternion, x, y, z then w), then moved by `translate`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transform {
    pub translate: Vec3,
    pub rotate: [f32; 4],
    pub scale: Vec3,
}

impl Default for Transform {
    fn default() -> Transform {
        Transform::IDENTITY
    }
}

impl Transform {
    /// Leaves a node where its parent is.
    pub const IDENTITY: Transform = Transform {
        translate: [0.0; 3],
        rotate: [0.0, 0.0, 0.0, 1.0],
        scale: [1.0; 3],
    };

    /// Moved by `by`.
    pub fn translate(by: Vec3) -> Transform {
        Transform {
            translate: by,
            ..Transform::IDENTITY
        }
    }

    /// The transform moved to `to`, keeping its turn and scale.
    pub fn at(self, to: Vec3) -> Transform {
        Transform { translate: to, ..self }
    }

    /// The transform turned a further `deg` degrees round `axis` (counterclockwise looking down it toward the
    /// origin, as the right hand turns). An axis that isn't a direction leaves it as it was.
    pub fn rotate(self, axis: Vec3, deg: f32) -> Transform {
        match super::model::turn_round(axis, deg) {
            Some(q) => Transform {
                rotate: super::model::turned(q, self.rotate),
                ..self
            },
            None => self,
        }
    }

    /// The transform scaled by `by` on every axis.
    pub fn scale(self, by: f32) -> Transform {
        self.scale3([by; 3])
    }

    /// The transform scaled by `by`, axis by axis.
    pub fn scale3(self, by: Vec3) -> Transform {
        Transform {
            scale: [self.scale[0] * by[0], self.scale[1] * by[1], self.scale[2] * by[2]],
            ..self
        }
    }

    /// Where point `p` of what it places goes: scaled, turned, then moved.
    pub fn put(&self, p: Vec3) -> Vec3 {
        record::Affine::of(self).point(p)
    }

    /// Where direction `v` of what it places points: scaled and turned.
    pub fn way(&self, v: Vec3) -> Vec3 {
        record::Affine::of(self).dir(v)
    }

    /// Its turn as degrees round x, y and z, for an editor's fields: turned round z, then x, then y, each round the
    /// scene's own axis, it's turned the same.
    pub fn degrees(&self) -> Vec3 {
        let l = self.rotate.iter().map(|v| v * v).sum::<f32>().sqrt();
        let [x, y, z, w] = self.rotate.map(|v| v / l);
        let sin = (2.0 * (w * x - y * z)).clamp(-1.0, 1.0);
        let round = if sin.abs() > 0.99999 {
            // Straight up or down, y and z turn it the same way: it's all y's.
            [sin.asin(), 2.0 * y.atan2(w), 0.0]
        } else {
            [
                sin.asin(),
                (2.0 * (x * z + w * y)).atan2(1.0 - 2.0 * (x * x + y * y)),
                (2.0 * (x * y + w * z)).atan2(1.0 - 2.0 * (x * x + z * z)),
            ]
        };
        round.map(f32::to_degrees)
    }

    /// Whether every value is finite and the quaternion isn't zero.
    pub fn valid(&self) -> bool {
        let q = self.rotate;
        self.translate
            .iter()
            .chain(&q)
            .chain(&self.scale)
            .all(|v| v.is_finite())
            && q.iter().map(|v| v * v).sum::<f32>() > 0.0
    }
}

#[derive(Clone, Debug, PartialEq)]
struct Node {
    generation: u32,
    alive: bool,
    parent: Option<u32>,
    children: Vec<u32>,
    shape: Shape,
    transform: Transform,
    name: Option<Arc<str>>,
    classes: Vec<Arc<str>>,
    material: Option<Arc<str>>,
    /// The layers this node sets, from the bottom: style rules, its own values, its hovered and pressed values,
    /// timeline tracks, overrides.
    styled: Style,
    own: Style,
    hover: Style,
    active: Style,
    tracks: Style,
    overrides: Style,
}

/// A state a node is in while a pointer is on it ([`Scene::set_hovered`]) or pressing it
/// ([`Scene::set_pressed`]), with values of its own while it is ([`Scene::set_state_style`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NodeState {
    /// `:hover`: a pointer is on it, or on a node in it.
    Hover,
    /// `:active`: it's being pressed, or a node in it is.
    Active,
}

/// What a 3D view shows, kept between frames ([module docs](self)).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Scene {
    nodes: Vec<Node>,
    free: Vec<u32>,
    roots: Vec<u32>,
    materials: Vec<(Arc<str>, Style)>,
    light: Option<Vec3>,
    /// The nodes pointers are on, and the ones being pressed.
    hovered: Vec<SceneNode>,
    pressed: Vec<SceneNode>,
}

impl Scene {
    pub fn new() -> Scene {
        Scene::default()
    }

    fn node(&self, n: SceneNode) -> Option<&Node> {
        self.nodes
            .get(n.index as usize)
            .filter(|x| x.alive && x.generation == n.generation)
    }

    fn node_mut(&mut self, n: SceneNode) -> Option<&mut Node> {
        self.nodes
            .get_mut(n.index as usize)
            .filter(|x| x.alive && x.generation == n.generation)
    }

    fn handle(&self, index: u32) -> SceneNode {
        SceneNode {
            index,
            generation: self.nodes[index as usize].generation,
        }
    }

    /// Adds `shape` at the top of the scene, drawn after (over) what's there.
    pub fn add(&mut self, shape: Shape) -> SceneNode {
        self.insert(None, shape)
    }

    /// Adds `shape` in `parent`, after its other children; `None` when `parent` isn't in the scene.
    pub fn add_to(&mut self, parent: SceneNode, shape: Shape) -> Option<SceneNode> {
        self.node(parent)?;
        Some(self.insert(Some(parent.index), shape))
    }

    fn insert(&mut self, parent: Option<u32>, shape: Shape) -> SceneNode {
        let node = |generation| Node {
            generation,
            alive: true,
            parent,
            children: Vec::new(),
            shape,
            transform: Transform::IDENTITY,
            name: None,
            classes: Vec::new(),
            material: None,
            styled: Style::default(),
            own: Style::default(),
            hover: Style::default(),
            active: Style::default(),
            tracks: Style::default(),
            overrides: Style::default(),
        };
        let index = match self.free.pop() {
            Some(i) => {
                let g = (self.nodes[i as usize].generation + 1) % (1 << 31);
                self.nodes[i as usize] = node(g);
                i
            }
            None => {
                self.nodes.push(node(0));
                (self.nodes.len() - 1) as u32
            }
        };
        match parent {
            Some(p) => self.nodes[p as usize].children.push(index),
            None => self.roots.push(index),
        }
        self.handle(index)
    }

    /// Removes `node` and everything in it. Returns whether it was there.
    pub fn remove(&mut self, node: SceneNode) -> bool {
        let Some(parent) = self.node(node).map(|n| n.parent) else {
            return false;
        };
        self.detach(node.index, parent);
        let mut stack = vec![node.index];
        while let Some(i) = stack.pop() {
            let n = &mut self.nodes[i as usize];
            n.alive = false;
            stack.append(&mut n.children);
            n.shape = Shape::group();
            n.name = None;
            n.classes.clear();
            self.free.push(i);
        }
        true
    }

    fn detach(&mut self, index: u32, parent: Option<u32>) {
        let list = match parent {
            Some(p) => &mut self.nodes[p as usize].children,
            None => &mut self.roots,
        };
        list.retain(|c| *c != index);
    }

    /// Removes every node and material, and puts the light back.
    pub fn clear(&mut self) {
        *self = Scene::default();
    }

    /// Moves `node` into `parent` (the top of the scene for `None`), after what's there, so it's drawn over it:
    /// moving a node to where it already is moves it to the end. Returns false, moving nothing, when either isn't
    /// in the scene or `parent` is `node` or in it.
    pub fn move_to(&mut self, node: SceneNode, parent: Option<SceneNode>) -> bool {
        let Some(old) = self.node(node).map(|n| n.parent) else {
            return false;
        };
        if let Some(p) = parent {
            if self.node(p).is_none() {
                return false;
            }
            let mut up = Some(p.index);
            while let Some(i) = up {
                if i == node.index {
                    return false;
                }
                up = self.nodes[i as usize].parent;
            }
        }
        self.detach(node.index, old);
        let parent = parent.map(|p| p.index);
        self.nodes[node.index as usize].parent = parent;
        match parent {
            Some(p) => self.nodes[p as usize].children.push(node.index),
            None => self.roots.push(node.index),
        }
        true
    }

    /// Whether `node` is in the scene.
    pub fn contains(&self, node: SceneNode) -> bool {
        self.node(node).is_some()
    }

    /// How many nodes it has.
    pub fn len(&self) -> usize {
        self.nodes.len() - self.free.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The group `node` is in; `None` at the top of the scene.
    pub fn parent(&self, node: SceneNode) -> Option<SceneNode> {
        self.node(node)?.parent.map(|p| self.handle(p))
    }

    /// What `node` holds, in the order it's drawn; the top of the scene's nodes for `None`.
    pub fn children(&self, node: Option<SceneNode>) -> Vec<SceneNode> {
        let list = match node {
            Some(n) => match self.node(n) {
                Some(n) => &n.children,
                None => return Vec::new(),
            },
            None => &self.roots,
        };
        list.iter().map(|i| self.handle(*i)).collect()
    }

    /// What `node` is.
    pub fn shape(&self, node: SceneNode) -> Option<&Shape> {
        self.node(node).map(|n| &n.shape)
    }

    /// Makes `node` `shape`, keeping what it holds, where it is and how it looks.
    pub fn set_shape(&mut self, node: SceneNode, shape: Shape) -> Change {
        let Some(n) = self.node_mut(node) else {
            return Change::Failed(SetError::Gone);
        };
        Change::set(&mut n.shape, shape)
    }

    /// Where `node` is in its parent's space.
    pub fn transform(&self, node: SceneNode) -> Option<Transform> {
        self.node(node).map(|n| n.transform)
    }

    /// Places `node` in its parent's space. One that isn't [`Transform::valid`] is refused.
    pub fn set_transform(&mut self, node: SceneNode, transform: Transform) -> Change {
        let Some(n) = self.node_mut(node) else {
            return Change::Failed(SetError::Gone);
        };
        if !transform.valid() {
            return Change::Failed(SetError::Invalid);
        }
        Change::set(&mut n.transform, transform)
    }

    /// Where the point `local`, in `node`'s own space, is in the scene: where to pin a label to it.
    pub fn world_point(&self, node: SceneNode, local: Vec3) -> Option<Vec3> {
        self.node(node)?;
        let mut p = local;
        let mut at = Some(node.index);
        while let Some(i) = at {
            let n = &self.nodes[i as usize];
            p = record::Affine::of(&n.transform).point(p);
            at = n.parent;
        }
        Some(p)
    }

    /// `node`'s name.
    pub fn name(&self, node: SceneNode) -> Option<&str> {
        self.node(node)?.name.as_deref()
    }

    /// Names `node` (or takes its name away). Names needn't be unique: [`Scene::find`] finds the first.
    pub fn set_name(&mut self, node: SceneNode, name: Option<&str>) -> Change {
        let Some(n) = self.node_mut(node) else {
            return Change::Failed(SetError::Gone);
        };
        Change::set(&mut n.name, name.map(Into::into))
    }

    /// The first node, in the order they're drawn, named `name`.
    pub fn find(&self, name: &str) -> Option<SceneNode> {
        self.walk().find(|n| self.name(*n) == Some(name))
    }

    /// Every node in the order they're drawn: each before what it holds.
    pub fn walk(&self) -> impl Iterator<Item = SceneNode> + '_ {
        let mut stack: Vec<u32> = self.roots.iter().rev().copied().collect();
        std::iter::from_fn(move || {
            let i = stack.pop()?;
            stack.extend(self.nodes[i as usize].children.iter().rev());
            Some(self.handle(i))
        })
    }

    /// Whether `node` has class `class`.
    pub fn has_class(&self, node: SceneNode, class: &str) -> bool {
        self.node(node).is_some_and(|n| n.classes.iter().any(|c| &**c == class))
    }

    /// Gives `node` class `class`, or takes it away.
    pub fn set_class(&mut self, node: SceneNode, class: &str, on: bool) -> Change {
        let Some(n) = self.node_mut(node) else {
            return Change::Failed(SetError::Gone);
        };
        let at = n.classes.iter().position(|c| &**c == class);
        match (at, on) {
            (None, true) => n.classes.push(class.into()),
            (Some(i), false) => {
                n.classes.remove(i);
            }
            _ => return Change::Unchanged,
        }
        Change::Changed
    }

    /// `node`'s classes.
    pub fn classes(&self, node: SceneNode) -> &[Arc<str>] {
        self.node(node).map_or(&[], |n| &n.classes)
    }

    /// The nodes with class `class`, in the order they're drawn.
    pub fn with_class(&self, class: &str) -> Vec<SceneNode> {
        self.walk().filter(|n| self.has_class(*n, class)).collect()
    }

    /// The values of material `name`.
    pub fn material(&self, name: &str) -> Option<&Style> {
        self.materials.iter().find(|(n, _)| &**n == name).map(|(_, s)| s)
    }

    /// Sets material `name`'s values, making it if it's new: every node using it changes with it.
    pub fn set_material(&mut self, name: &str, style: Style) -> Change {
        if let Some((_, s)) = self.materials.iter_mut().find(|(n, _)| &**n == name) {
            return Change::set(s, style);
        }
        self.materials.push((name.into(), style));
        Change::Changed
    }

    /// Sets one property of material `name` from text ([`Style::set`]), making the material if it's new.
    pub fn set_material_property(&mut self, name: &str, property: &str, value: &str) -> Change<StyleError> {
        let mut style = self.material(name).cloned().unwrap_or_default();
        match style.set(property, value) {
            Ok(()) => Change::when(self.set_material(name, style).changed()),
            Err(why) => Change::Failed(why),
        }
    }

    /// The material `node` uses.
    pub fn material_of(&self, node: SceneNode) -> Option<&str> {
        self.node(node)?.material.as_deref()
    }

    /// Makes `node` use material `name` (one not made yet sets nothing until it is), or none. Fails when the scene
    /// has no `node`.
    pub fn use_material(&mut self, node: SceneNode, name: Option<&str>) -> Change {
        let Some(n) = self.node_mut(node) else {
            return Change::Failed(SetError::Gone);
        };
        let name: Option<Arc<str>> = name.map(Into::into);
        Change::set(&mut n.material, name)
    }

    /// `node`'s own values.
    pub fn style(&self, node: SceneNode) -> Option<&Style> {
        self.node(node).map(|n| &n.own)
    }

    /// `node`'s own values, to change.
    pub fn style_mut(&mut self, node: SceneNode) -> Option<&mut Style> {
        self.node_mut(node).map(|n| &mut n.own)
    }

    /// Sets `node`'s own values.
    pub fn set_style(&mut self, node: SceneNode, style: Style) -> Change {
        let Some(n) = self.node_mut(node) else {
            return Change::Failed(SetError::Gone);
        };
        Change::set(&mut n.own, style)
    }

    /// Sets one of `node`'s own values from text, as CSS writes it ([`Style::set`]): `scene.set_property(moon,
    /// "stroke", "var(--accent)")`.
    pub fn set_property(&mut self, node: SceneNode, property: &str, value: &str) -> Change<StyleError> {
        put(self.style_mut(node), property, value)
    }

    /// `node`'s overrides: values the app sets over everything else, as a hover or a selection.
    pub fn overrides(&self, node: SceneNode) -> Option<&Style> {
        self.node(node).map(|n| &n.overrides)
    }

    /// Sets `node`'s overrides ([`Scene::overrides`]); `Style::default()` takes them away.
    pub fn set_override(&mut self, node: SceneNode, style: Style) -> Change {
        let Some(n) = self.node_mut(node) else {
            return Change::Failed(SetError::Gone);
        };
        Change::set(&mut n.overrides, style)
    }

    /// Sets one of `node`'s overrides from text ([`Style::set`]).
    pub fn set_override_property(&mut self, node: SceneNode, property: &str, value: &str) -> Change<StyleError> {
        put(self.node_mut(node).map(|n| &mut n.overrides), property, value)
    }

    /// `node`'s values while it's in `state`, over its own: what `:hover` or `:active` would set.
    pub fn state_style(&self, node: SceneNode, state: NodeState) -> Option<&Style> {
        self.node(node).map(|n| match state {
            NodeState::Hover => &n.hover,
            NodeState::Active => &n.active,
        })
    }

    /// Sets `node`'s values while it's in `state` ([`Scene::state_style`]).
    pub fn set_state_style(&mut self, node: SceneNode, state: NodeState, style: Style) -> Change {
        let Some(n) = self.node_mut(node) else {
            return Change::Failed(SetError::Gone);
        };
        let to = match state {
            NodeState::Hover => &mut n.hover,
            NodeState::Active => &mut n.active,
        };
        Change::set(to, style)
    }

    /// Sets one of `node`'s values while it's in `state` from text ([`Style::set`]): `scene.set_state_property(moon,
    /// NodeState::Hover, "stroke", "white")`.
    pub fn set_state_property(
        &mut self,
        node: SceneNode,
        state: NodeState,
        property: &str,
        value: &str,
    ) -> Change<StyleError> {
        let style = self.node_mut(node).map(|n| match state {
            NodeState::Hover => &mut n.hover,
            NodeState::Active => &mut n.active,
        });
        put(style, property, value)
    }

    /// The nodes pointers are on: each, and the groups it's in, is hovered ([`NodeState::Hover`]). A page sets
    /// them from its pointers before each update; an engine drawing a scene itself sets them from its own.
    pub fn hovered(&self) -> &[SceneNode] {
        &self.hovered
    }

    /// Sets the nodes pointers are on ([`Scene::hovered`]).
    pub fn set_hovered(&mut self, nodes: &[SceneNode]) -> Change {
        if self.hovered == nodes {
            return Change::Unchanged;
        }
        self.hovered = nodes.to_vec();
        Change::Changed
    }

    /// The nodes being pressed: each, and the groups it's in, is pressed ([`NodeState::Active`]).
    pub fn pressed(&self) -> &[SceneNode] {
        &self.pressed
    }

    /// Sets the nodes being pressed ([`Scene::pressed`]).
    pub fn set_pressed(&mut self, nodes: &[SceneNode]) -> Change {
        if self.pressed == nodes {
            return Change::Unchanged;
        }
        self.pressed = nodes.to_vec();
        Change::Changed
    }

    /// Whether `node` is in `state`: a pointer is on it or on a node in it, or presses it or a node in it.
    pub fn is(&self, node: SceneNode, state: NodeState) -> bool {
        let list = match state {
            NodeState::Hover => &self.hovered,
            NodeState::Active => &self.pressed,
        };
        self.node(node).is_some()
            && list.iter().any(|&on| {
                let mut at = self.node(on).map(|_| on.index);
                while let Some(i) = at {
                    if i == node.index {
                        return true;
                    }
                    at = self.nodes[i as usize].parent;
                }
                false
            })
    }

    /// Where the scene's one light is, as [`Draw3d::light`] takes it: the direction from the scene toward it.
    pub fn light(&self) -> Vec3 {
        self.light.unwrap_or(LIGHT)
    }

    /// Lights the scene's spheres, capsules and blocks from direction `toward` (see [`Draw3d::light`]). A zero
    /// direction leaves the light as it was.
    pub fn set_light(&mut self, toward: Vec3) -> Change {
        if !(super::len(toward) > 0.0 && toward.iter().all(|v| v.is_finite())) {
            return Change::Failed(SetError::Invalid);
        }
        if self.light() == toward {
            return Change::Unchanged;
        }
        self.light = Some(toward);
        Change::Changed
    }

    /// The custom properties its `var()`s read, each once.
    pub fn vars(&self) -> Vec<Arc<str>> {
        let mut out = Vec::new();
        for (_, m) in &self.materials {
            m.vars(&mut out);
        }
        for n in self.nodes.iter().filter(|n| n.alive) {
            for s in [&n.styled, &n.own, &n.hover, &n.active, &n.tracks, &n.overrides] {
                s.vars(&mut out);
            }
        }
        out
    }
}
