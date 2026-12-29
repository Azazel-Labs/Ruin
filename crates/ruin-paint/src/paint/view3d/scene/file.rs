//! Scene files: a [`Scene`] written down as markup, and its camera ([`SceneFile::read`]).
//!
//! An element is a node: a group or a shape by the name [`Shape`]'s constructor has, holding the nodes in it. Its
//! attributes are the constructor's arguments, by their names, then where the node is (`translate`, `rotate` and `scale`,
//! written as CSS writes them, their lengths the scene's own), what it's called (`name`, `class`), its `material`, and
//! its properties as [`Style::set`] takes them, with `hover:` or `active:` before one for the value it has then.
//! `<material>` names a look, `<camera>` says where the view looks from, and `<scene>` holds it all:
//!
//! ```
//! use ruin_paint::paint::view3d::scene::SceneFile;
//!
//! let file = SceneFile::read(
//!     "planet.scene",
//!     r#"<scene light="1 1 0.5">
//!          <camera eye="0 6 12" target="0 0 0" fov="40" />
//!          <material name="rock" fill="slategray" />
//!          <group name="orbit" rotate="y 40deg">
//!            <sphere name="moon" center="4 0 0" radius="0.4" material="rock" hover:fill="white" />
//!          </group>
//!        </scene>"#,
//! );
//! assert!(file.diagnostics.is_empty());
//! let moon = file.scene.find("moon").unwrap();
//! assert_eq!(file.scene.parent(moon), file.scene.find("orbit"));
//! ```
//!
//! What's wrong is said where it's wrong, as in a page, and the rest is read.

use crate::dom::diag::suggest;
use crate::dom::{Atoms, Diagnostic, Element, NodeId, NodeKind, Source, SourceId, Span, Tree};
use ruin_css::sort::Sort as _;

use super::super::css::token::{Tok, tokenize};
use super::super::css::values::Input;
use super::super::{Camera, Length, Vec3};
use super::style::length;
use super::{NodeState, PROPERTIES, Scene, SceneNode, Shape, Style, StyleError, Transform};

/// What a scene file holds.
#[derive(Debug, Default)]
pub struct SceneFile {
    pub scene: Scene,
    /// Where its `<camera>` looks from, when it has one.
    pub camera: Option<Camera>,
    /// What's wrong in it.
    pub diagnostics: Vec<Diagnostic>,
}

/// The shapes, with the attributes each needs and those it may have.
const SHAPES: &[(&str, &[&str], &[&str])] = &[
    ("group", &[], &[]),
    ("segment", &["a", "b"], &[]),
    ("polyline", &["points"], &[]),
    ("polygon", &["points"], &[]),
    ("ring", &["center", "radius"], ROUND),
    ("arc", &["center", "radius", "from", "sweep"], ROUND),
    ("disc", &["center", "radius"], ROUND),
    ("sector", &["center", "radius", "from", "sweep"], ROUND),
    ("grid", &["origin", "u", "v", "cells"], &[]),
    ("arrow", &["from", "to", "head"], &[]),
    ("sphere", &["center", "radius"], &[]),
    ("capsule", &["a", "b", "radius"], &[]),
    ("block", &["center", "size"], &["along", "taper"]),
    ("text", &["at", "size"], &["along"]),
];

/// How a round shape lies: by its normal, or toward the camera.
const ROUND: &[&str] = &["normal", "facing-camera"];

/// What a node is besides its shape and its look.
const NODE: &[&str] = &["name", "class", "material", "translate", "rotate", "scale"];

const CAMERA: &[&str] = &["eye", "target", "up", "fov", "near", "height"];

/// Elements that aren't read yet.
const PLANNED: &[&str] = &["timeline", "model", "mesh"];

impl SceneFile {
    /// Reads scene markup `text`, whose spans the diagnostics give in a source of its own.
    pub fn read(name: &str, text: &str) -> SceneFile {
        SceneFile::read_as(SourceId(0), &Source::new(name, text))
    }

    /// [`SceneFile::read`], of a source already numbered.
    pub fn read_as(id: SourceId, source: &Source) -> SceneFile {
        let mut atoms = Atoms::default();
        let markup = crate::dom::parse(id, &source.text, &mut atoms);
        // The page's elements and attributes aren't a scene's: this says what's unknown here.
        let of_pages = |d: &Diagnostic| {
            matches!(d.code, "unknown-element" | "unknown-attribute" | "planned-element")
                || matches!(d.code, "unsupported-element" | "unsupported-attribute")
        };
        let mut diagnostics = markup.diagnostics;
        diagnostics.retain(|d| !of_pages(d));
        let mut reader = Reader {
            id,
            tree: &markup.tree,
            atoms: &atoms,
            file: SceneFile {
                diagnostics,
                ..SceneFile::default()
            },
        };
        reader.children(markup.tree.root(), None);
        let mut file = reader.file;
        file.diagnostics.order_by_key(|d| d.span.start);
        file
    }
}

struct Reader<'a> {
    id: SourceId,
    tree: &'a Tree,
    atoms: &'a Atoms,
    file: SceneFile,
}

/// An element being read: its attributes, and which of them were.
struct Tag<'a> {
    name: &'a str,
    span: Span,
    element: &'a Element,
}

impl<'a> Reader<'a> {
    fn error(&mut self, code: &'static str, span: Span, message: String, help: impl Into<Option<String>>) {
        let mut d = Diagnostic::error(code, self.id, span, message);
        d.help = help.into();
        self.file.diagnostics.push(d);
    }

    /// Reads the elements in `of` as nodes in `parent`.
    fn children(&mut self, of: NodeId, parent: Option<SceneNode>) {
        let tree = self.tree;
        for n in tree.children(of) {
            let node = tree.node(n);
            let Some(element) = node.element() else {
                let stray = matches!(&node.kind, NodeKind::Text(t) if !t.trim().is_empty());
                if stray && !self.is_text(of) {
                    self.error(
                        "stray-text",
                        node.span,
                        "text outside a `<text>`".to_owned(),
                        "put it in a `<text at=\"0 0 0\" size=\"1\">`".to_owned(),
                    );
                }
                continue;
            };
            let name = self.atoms.name(element.tag);
            let span = node.span;
            let tag = Tag { name, span, element };
            match name {
                "scene" => {
                    self.scene(&tag);
                    self.children(n, parent);
                }
                "camera" => self.camera(&tag),
                "material" => self.material(&tag),
                _ if PLANNED.contains(&name) => {
                    let d = Diagnostic::warning(
                        "planned-element",
                        self.id,
                        span,
                        format!("`<{name}>` isn't read from a scene file yet"),
                    );
                    self.file.diagnostics.push(d);
                }
                _ => self.node(n, &tag, parent),
            }
        }
    }

    fn is_text(&self, n: NodeId) -> bool {
        (self.tree.element(n)).is_some_and(|e| self.atoms.name(e.tag) == "text")
    }

    fn scene(&mut self, tag: &Tag<'a>) {
        self.unknown(tag, &["light"], false);
        if let Some(toward) = self.vec3(tag, "light")
            && self.file.scene.set_light(toward).failed()
        {
            self.bad(tag, "light", "a direction");
        }
    }

    fn camera(&mut self, tag: &Tag<'a>) {
        self.unknown(tag, CAMERA, false);
        self.require(tag, &["eye"]);
        let Some(eye) = self.vec3(tag, "eye") else { return };
        let mut camera = Camera::look_at(eye, self.vec3(tag, "target").unwrap_or([0.0; 3]));
        if let Some(up) = self.vec3(tag, "up") {
            camera.up = up;
        }
        if let Some(fov) = self.angle(tag, "fov") {
            camera.fov_deg = fov;
        }
        if let Some(near) = self.number(tag, "near") {
            camera.near = near;
        }
        camera.height = self.number(tag, "height");
        if camera.valid() {
            self.file.camera = Some(camera);
        } else {
            let message = "a camera with nothing to see".to_owned();
            let help = "its eye must be apart from its target, its `fov` between 0 and 180, and its `near` and `height` more than 0";
            self.error("invalid-camera", tag.span, message, help.to_owned());
        }
    }

    fn material(&mut self, tag: &Tag<'a>) {
        self.require(tag, &["name"]);
        self.unknown(tag, &["name"], true);
        let mut style = Style::new();
        for (property, _) in self.properties(tag) {
            self.set(tag, property, property, &mut style);
        }
        if let Some((name, _)) = tag.get(self.atoms, "name") {
            self.file.scene.set_material(name, style);
        }
    }

    fn node(&mut self, n: NodeId, tag: &Tag<'a>, parent: Option<SceneNode>) {
        let Some(&(_, needs, takes)) = SHAPES.iter().find(|(s, ..)| *s == tag.name) else {
            let known = SHAPES.iter().map(|s| s.0).chain(["scene", "camera", "material"]);
            let help = suggest(tag.name, known).map(|s| format!("did you mean `<{s}>`?"));
            self.error(
                "unknown-element",
                tag.span,
                format!("`<{}>` isn't a shape", tag.name),
                help,
            );
            return;
        };
        let attributes: Vec<&str> = [needs, takes, NODE].concat();
        self.unknown(tag, &attributes, true);
        self.require(tag, needs);
        // One that can't be read is left out, but what's in it stays, in a group in its place.
        let shape = self.shape(n, tag).unwrap_or_else(Shape::group);
        let node = match parent {
            Some(p) => self.file.scene.add_to(p, shape),
            None => Some(self.file.scene.add(shape)),
        };
        let Some(node) = node else { return };
        let transform = self.transform(tag);
        let scene = &mut self.file.scene;
        scene.set_transform(node, transform);
        if let Some((name, _)) = tag.get(self.atoms, "name") {
            scene.set_name(node, Some(name));
        }
        if let Some((name, _)) = tag.get(self.atoms, "material") {
            scene.use_material(node, Some(name));
        }
        for class in tag
            .get(self.atoms, "class")
            .map_or("", |a| a.0)
            .split_ascii_whitespace()
        {
            scene.set_class(node, class, true);
        }
        let mut layers = [Style::new(), Style::new(), Style::new()];
        for (property, layer) in self.properties(tag) {
            let written = ["", "hover:", "active:"][layer].to_owned() + property;
            self.set(tag, &written, property, &mut layers[layer]);
        }
        let [own, hover, active] = layers;
        let scene = &mut self.file.scene;
        scene.set_style(node, own);
        for (state, style) in [(NodeState::Hover, hover), (NodeState::Active, active)] {
            if style != Style::new() {
                scene.set_state_style(node, state, style);
            }
        }
        self.children(n, Some(node));
    }

    /// Sets `property` of `style` to attribute `written`'s value.
    fn set(&mut self, tag: &Tag<'a>, written: &str, property: &str, style: &mut Style) {
        let Some((value, span)) = tag.get(self.atoms, written) else {
            return;
        };
        if let Err(e @ StyleError::Invalid { .. }) = style.set(property, value) {
            self.error("invalid-value", span, e.to_string(), None);
        }
    }

    /// The properties `tag` sets, each with the layer it's for: its own, hovered or pressed.
    fn properties(&self, tag: &Tag<'a>) -> Vec<(&'a str, usize)> {
        let split = |name: &'a str| match name.split_once(':') {
            Some(("hover", p)) => (p, 1),
            Some(("active", p)) => (p, 2),
            _ => (name, 0),
        };
        let names = tag.element.attrs.iter().map(|a| self.atoms.name(a.name));
        names.map(split).filter(|(p, _)| PROPERTIES.contains(p)).collect()
    }

    /// Says which of `tag`'s attributes are neither among `known` nor, with `styled`, properties.
    fn unknown(&mut self, tag: &Tag<'a>, known: &[&str], styled: bool) {
        for a in &tag.element.attrs {
            let name = self.atoms.name(a.name);
            let property = name
                .strip_prefix("hover:")
                .or(name.strip_prefix("active:"))
                .unwrap_or(name);
            if known.contains(&name) || styled && PROPERTIES.contains(&property) || name.starts_with("data-") {
                continue;
            }
            let properties = PROPERTIES.iter().filter(|_| styled);
            let help = suggest(property, known.iter().chain(properties).copied());
            self.error(
                "unknown-attribute",
                a.value_span,
                format!("`{name}` isn't an attribute of `<{}>`", tag.name),
                help.map(|s| format!("did you mean `{s}`?")),
            );
        }
    }

    fn require(&mut self, tag: &Tag<'a>, needs: &[&str]) {
        for need in needs {
            if tag.get(self.atoms, need).is_none() {
                self.error(
                    "missing-attribute",
                    tag.span,
                    format!("`<{}>` needs a `{need}`", tag.name),
                    None,
                );
            }
        }
    }

    fn shape(&mut self, n: NodeId, tag: &Tag<'a>) -> Option<Shape> {
        let shape = match tag.name {
            "segment" => Shape::segment(self.vec3(tag, "a")?, self.vec3(tag, "b")?),
            "polyline" => Shape::polyline(&self.points(tag)?),
            "polygon" => Shape::polygon(&self.points(tag)?),
            "ring" => Shape::ring(self.vec3(tag, "center")?, self.length(tag, "radius")?),
            "disc" => Shape::disc(self.vec3(tag, "center")?, self.length(tag, "radius")?),
            "arc" | "sector" => {
                let (center, radius) = (self.vec3(tag, "center")?, self.length(tag, "radius")?);
                let (from, sweep) = (self.angle(tag, "from")?, self.angle(tag, "sweep")?);
                if tag.name == "arc" {
                    Shape::arc(center, radius, from, sweep)
                } else {
                    Shape::sector(center, radius, from, sweep)
                }
            }
            "grid" => {
                let [origin, u, v] = [self.vec3(tag, "origin")?, self.vec3(tag, "u")?, self.vec3(tag, "v")?];
                Shape::grid(origin, u, v, self.cells(tag)?)
            }
            "arrow" => Shape::arrow(
                self.vec3(tag, "from")?,
                self.vec3(tag, "to")?,
                self.length(tag, "head")?,
            ),
            "sphere" => Shape::sphere(self.vec3(tag, "center")?, self.length(tag, "radius")?),
            "capsule" => Shape::capsule(self.vec3(tag, "a")?, self.vec3(tag, "b")?, self.length(tag, "radius")?),
            "block" => Shape::block(self.vec3(tag, "center")?, self.vec3(tag, "size")?),
            "text" => Shape::text(self.vec3(tag, "at")?, &self.words(n), self.length(tag, "size")?),
            _ => Shape::group(),
        };
        let shape = match self.vec3(tag, "normal") {
            Some(normal) => shape.normal(normal),
            None => shape,
        };
        let shape = match self.pair(tag, "along") {
            Some([across, up]) => shape.along(across, up),
            None => shape,
        };
        let shape = match self.number(tag, "taper") {
            Some(share) => shape.taper(share),
            None => shape,
        };
        Some(match tag.get(self.atoms, "facing-camera") {
            Some(_) => shape.facing_camera(),
            None => shape,
        })
    }

    /// The words in `n`, spaces run together as a page's are.
    fn words(&self, n: NodeId) -> String {
        let texts = self.tree.children(n).filter_map(|c| match &self.tree.node(c).kind {
            NodeKind::Text(t) => Some(&**t),
            _ => None,
        });
        let words: Vec<&str> = texts.flat_map(str::split_ascii_whitespace).collect();
        words.join(" ")
    }

    fn transform(&mut self, tag: &Tag<'a>) -> Transform {
        let mut t = Transform::IDENTITY;
        if let Some(by) = self.vec3(tag, "translate") {
            t.translate = by;
        }
        let turn = |i: &mut Input<'_, '_>| {
            let axis = match i.ident() {
                Some("x") => [1.0, 0.0, 0.0],
                Some("y") => [0.0, 1.0, 0.0],
                Some("z") => [0.0, 0.0, 1.0],
                Some(_) => return None,
                None => vec3(i)?,
            };
            Some((axis, angle(i)?))
        };
        if let Some((axis, deg)) = self.value(tag, "rotate", "an axis and an angle: `y 40deg` or `1 1 0 40deg`", turn) {
            t = t.rotate(axis, deg);
        }
        let grow = |i: &mut Input<'_, '_>| {
            let x = i.number()?;
            if i.at_end() {
                return Some([x; 3]);
            }
            Some([x, i.number()?, i.number()?])
        };
        if let Some(by) = self.value(tag, "scale", "one number, or one for each axis", grow) {
            t.scale = by;
        }
        t
    }

    /// Attribute `name` read by `f`, which must take all of it: `None` when it isn't there, or, with `what` it should
    /// have been said, isn't that.
    fn value<T>(
        &mut self,
        tag: &Tag<'a>,
        name: &str,
        what: &str,
        f: impl FnOnce(&mut Input<'_, '_>) -> Option<T>,
    ) -> Option<T> {
        let (text, _) = tag.get(self.atoms, name)?;
        let tokens = tokenize(text);
        let mut input = Input::new(&tokens);
        let value = f(&mut input).filter(|_| input.at_end());
        if value.is_none() {
            self.bad(tag, name, what);
        }
        value
    }

    fn bad(&mut self, tag: &Tag<'a>, name: &str, what: &str) {
        let Some((text, span)) = tag.get(self.atoms, name) else {
            return;
        };
        let message = format!("`{text}` isn't a valid value for `{name}`");
        self.error("invalid-value", span, message, format!("it takes {what}"));
    }

    fn vec3(&mut self, tag: &Tag<'a>, name: &str) -> Option<Vec3> {
        self.value(tag, name, "three numbers: `0 1 0`", vec3)
    }

    fn pair(&mut self, tag: &Tag<'a>, name: &str) -> Option<[Vec3; 2]> {
        let two = |i: &mut Input<'_, '_>| {
            let across = vec3(i)?;
            i.eat(Tok::Comma);
            Some([across, vec3(i)?])
        };
        self.value(tag, name, "two directions, across and up: `1 0 0, 0 1 0`", two)
    }

    fn points(&mut self, tag: &Tag<'a>) -> Option<Vec<Vec3>> {
        let all = |i: &mut Input<'_, '_>| {
            let mut points = vec![vec3(i)?];
            while i.eat(Tok::Comma) {
                points.push(vec3(i)?);
            }
            Some(points)
        };
        self.value(tag, "points", "points between commas: `0 0 0, 1 0 0`", all)
    }

    fn cells(&mut self, tag: &Tag<'a>) -> Option<[u16; 2]> {
        let whole = |i: &mut Input<'_, '_>| {
            let n = i
                .number()
                .filter(|n| n.fract() == 0.0 && (0.0..=f32::from(u16::MAX)).contains(n))?;
            Some(n as u16)
        };
        self.value(tag, "cells", "two whole numbers: `10 10`", |i| {
            Some([whole(i)?, whole(i)?])
        })
    }

    fn length(&mut self, tag: &Tag<'a>, name: &str) -> Option<Length> {
        self.value(tag, name, "a length: `2`, `12px` or `5vh`", length)
    }

    fn number(&mut self, tag: &Tag<'a>, name: &str) -> Option<f32> {
        self.value(tag, name, "a number", |i| i.number())
    }

    fn angle(&mut self, tag: &Tag<'a>, name: &str) -> Option<f32> {
        self.value(tag, name, "an angle: `40deg`, or `40`", angle)
    }
}

impl<'a> Tag<'a> {
    /// Attribute `name`'s value, and where it is.
    fn get(&self, atoms: &Atoms, name: &str) -> Option<(&'a str, Span)> {
        let a = self.element.attr(atoms.get(name)?)?;
        Some((&a.value, a.value_span))
    }
}

fn vec3(i: &mut Input<'_, '_>) -> Option<Vec3> {
    let v = [i.number()?, i.number()?, i.number()?];
    v.iter().all(|c| c.is_finite()).then_some(v)
}

/// An angle in degrees: a bare number is one.
fn angle(i: &mut Input<'_, '_>) -> Option<f32> {
    let token = i.peek()?;
    let deg = match token {
        Tok::Number(v) => v,
        Tok::Dimension(v, unit) => match unit.to_ascii_lowercase().as_str() {
            "deg" => v,
            "rad" => v.to_degrees(),
            "turn" => v * 360.0,
            _ => return None,
        },
        _ => return None,
    };
    i.eat(token);
    deg.is_finite().then_some(deg)
}

#[cfg(test)]
mod tests;
