//! Elements the app defines: [`Document::define_element`] gives a custom element name a template its children
//! go into, a style sheet, default attributes, focus, and a [`Behavior`] that takes the pointer, keys, the
//! wheel and gamepads on it. Each element of that name in the page, there already or inserted later, is filled in from it
//! once, and `:defined` matches it.

use std::sync::Arc;

use crate::dom::{Atom, NodeId};
use crate::hash::FastMap;
use crate::style::Origin;

use crate::document::Document;
use crate::document::focus::{Key, KeyOutcome, User};
use crate::document::input::{PadButton, Response, Stick};

/// How deep definitions may fill in elements their own templates hold, before one that holds itself stops.
const MAX_DEPTH: usize = 16;

/// What an element of the app's own is: [`Document::define_element`] takes one.
///
/// ```
/// # use ruin::document::{Document, ElementDef};
/// let knob = ElementDef::new()
///     .template("<b class=face></b>")
///     .css("my-knob { display: inline-block; width: 32px; height: 32px }")
///     .attr("role", "slider")
///     .focusable();
/// ```
#[derive(Clone, Default)]
pub struct ElementDef {
    template: Option<String>,
    css: Option<String>,
    attrs: Vec<(String, String)>,
    focusable: bool,
    behavior: Option<Arc<dyn Behavior>>,
}

impl std::fmt::Debug for ElementDef {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ElementDef")
            .field("template", &self.template)
            .field("css", &self.css)
            .field("attrs", &self.attrs)
            .field("focusable", &self.focusable)
            .field("behavior", &self.behavior.is_some())
            .finish()
    }
}

impl ElementDef {
    /// A definition that changes nothing yet: the element is `:defined` and takes its attributes.
    pub fn new() -> ElementDef {
        ElementDef::default()
    }

    /// Markup each element of the name is filled with. A `<slot>` in it is where the element's own children go,
    /// in its place; without one, they go after the template's.
    pub fn template(mut self, html: &str) -> ElementDef {
        self.template = Some(html.to_owned());
        self
    }

    /// A style sheet for the element and what its template makes. It's the element's default look, as the
    /// user-agent sheet is a built-in element's, so the page's own rules win over it.
    pub fn css(mut self, css: &str) -> ElementDef {
        self.css = Some(css.to_owned());
        self
    }

    /// An attribute each element of the name gets when it doesn't have it: a `role`, a `tabindex`, a `min`.
    pub fn attr(mut self, name: &str, value: &str) -> ElementDef {
        self.attrs.push((name.to_ascii_lowercase(), value.to_owned()));
        self
    }

    /// The element takes focus in the Tab order (`tabindex="0"`, unless it has a `tabindex`), so its
    /// [`Behavior`] gets the keys.
    pub fn focusable(mut self) -> ElementDef {
        self.focusable = true;
        self
    }

    /// What the element does with the pointer, keys and the wheel.
    pub fn behavior(mut self, behavior: impl Behavior) -> ElementDef {
        self.behavior = Some(Arc::new(behavior));
        self
    }
}

/// Where a pointer is on an element with a [`Behavior`]: in page pixels, and across and down its border box
/// from 0 to 1 (held there outside it), through the transforms and scrolls it's drawn under.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pointed {
    pub user: User,
    /// The defined element, not what's under the pointer inside it.
    pub node: NodeId,
    pub x: f32,
    pub y: f32,
    pub across: f32,
    pub down: f32,
}

/// What a [`Behavior`] did with an input.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Handled {
    /// Nothing: the input goes on as it would have (a press selects text, a wheel scrolls).
    No,
    /// Taken. For a press, the drag that follows is the behavior's too.
    Taken,
    /// Taken, and the element's value changed: the host gets [`KeyOutcome::Edited`], and the event log
    /// `Edited`, as a slider's does.
    Edited,
}

/// What an element the app defined does with input: a knob turning, a split being dragged, a tree opening a
/// row. It's given the document, so it changes the element as the app would (attributes, custom states for
/// `:state()`, its text) and raises events of its own with [`Document::emit`]. One behavior serves every
/// element of its name: what each one is lives in the element.
pub trait Behavior: Send + Sync + 'static {
    /// The primary button or a touch went down on the element or inside it.
    fn press(&self, doc: &mut Document, at: &Pointed) -> Handled {
        let _ = (doc, at);
        Handled::No
    }

    /// The pointer moved with the press [`Behavior::press`] took still held, wherever it is now.
    fn drag(&self, doc: &mut Document, at: &Pointed) -> Handled {
        let _ = (doc, at);
        Handled::Taken
    }

    /// The press [`Behavior::press`] took ended, or was called off.
    fn release(&self, doc: &mut Document, user: User, node: NodeId) {
        let _ = (doc, user, node);
    }

    /// A navigation key went down while the element has the user's focus.
    fn key(&self, doc: &mut Document, user: User, node: NodeId, key: Key, shift: bool) -> Handled {
        let _ = (doc, user, node, key, shift);
        Handled::No
    }

    /// The wheel turned over the element, by `dx` and `dy` in page pixels, before anything scrolls by it.
    fn wheel(&self, doc: &mut Document, at: &Pointed, dx: f32, dy: f32) -> Handled {
        let _ = (doc, at, dx, dy);
        Handled::No
    }

    /// A gamepad button went down or came up while the element has the user's focus, before the page does
    /// what it does with it (South presses, the d-pad moves the focus, the bumpers step through the Tab order).
    /// Taken, the page does nothing with it; not taken, a d-pad direction then comes to [`Behavior::key`] as
    /// the arrow key it moves the focus by.
    fn pad(&self, doc: &mut Document, user: User, node: NodeId, button: PadButton, down: bool) -> Handled {
        let _ = (doc, user, node, button, down);
        Handled::No
    }

    /// A stick moved while the element has the user's focus: where it is now, each axis from -1 to 1 (right
    /// and down positive), as the gamepad gives it, with no dead zone taken off. Taken, the left stick doesn't
    /// move the focus and the right one doesn't scroll; not taken, they do, and the left one's directions
    /// come to [`Behavior::key`] as arrow keys. An aiming control (a radial menu, a stick-turned dial) takes
    /// both while it's open, works out the angle itself and lets go of them as it closes.
    fn stick(&self, doc: &mut Document, user: User, node: NodeId, stick: Stick, x: f32, y: f32) -> Handled {
        let _ = (doc, user, node, stick, x, y);
        Handled::No
    }
}

/// Why [`Document::define_element`] refused a definition.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DefineError {
    /// The name isn't a custom element's: lowercase, with a hyphen, not `ruin-` (Ruin's own) or an SVG or MathML
    /// name.
    NotCustomName(String),
    /// The name has a definition already.
    AlreadyDefined(String),
}

impl std::fmt::Display for DefineError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DefineError::NotCustomName(n) => write!(
                f,
                "`{n}` isn't a custom element name: lowercase, with a hyphen, and not starting `ruin-`"
            ),
            DefineError::AlreadyDefined(n) => write!(f, "`{n}` is defined already"),
        }
    }
}

impl std::error::Error for DefineError {}

/// A definition as the document keeps it.
pub(crate) struct Definition {
    /// The template's nodes, parsed once and kept out of the page; each element gets copies.
    template: Vec<NodeId>,
    attrs: Vec<(String, String)>,
    behavior: Option<Arc<dyn Behavior>>,
}

/// The app's definitions, by tag.
#[derive(Default)]
pub(crate) struct Definitions {
    by_tag: FastMap<Atom, Definition>,
    /// Whether any definition has a behavior, so input looks for one only then.
    behaviors: bool,
}

impl Definitions {
    pub(crate) fn is_empty(&self) -> bool {
        self.by_tag.is_empty()
    }
}

impl Document {
    /// Defines elements named `name` (a custom element name, such as `my-knob`): each in the page, there now or
    /// inserted later, is filled in from `def` once (its default attributes, then its template around its
    /// children), `:defined` matches it, the definition's style sheet styles it, and its [`Behavior`] takes the
    /// pointer, keys and the wheel on it. Hand-written markup then works as the app's code would build it.
    ///
    /// ```
    /// # use ruin::document::{Document, ElementDef, Viewport};
    /// let mut doc = Document::from_html("page", r#"<my-card id="c"><b>Hi</b></my-card>"#);
    /// let def = ElementDef::new()
    ///     .template(r#"<header>Card</header><section><slot></slot></section>"#)
    ///     .css("my-card { display: block } my-card:defined section { padding: 4px }")
    ///     .attr("role", "group");
    /// doc.define_element("my-card", def).unwrap();
    /// let card = doc.element_by_id("c").unwrap();
    /// let parts: Vec<String> = doc.tree().children(card).map(|n| doc.selector(n)).collect();
    /// assert_eq!(parts, ["header", "section"]);
    /// ```
    ///
    /// # Errors
    ///
    /// When `name` isn't a custom element name, or is defined already.
    pub fn define_element(&mut self, name: &str, def: ElementDef) -> Result<(), DefineError> {
        if !crate::dom::markup::is_custom_element_name(name) {
            return Err(DefineError::NotCustomName(name.to_owned()));
        }
        let tag = self.atoms.intern(name);
        if self.definitions.by_tag.contains_key(&tag) {
            return Err(DefineError::AlreadyDefined(name.to_owned()));
        }
        let template = match &def.template {
            Some(html) => self.parse_fragment(html, &format!("template of {name}"), crate::dom::Namespace::Html),
            None => Vec::new(),
        };
        let mut attrs = def.attrs;
        if def.focusable && !attrs.iter().any(|(n, _)| n == "tabindex") {
            attrs.push(("tabindex".into(), "0".into()));
        }
        self.definitions.behaviors |= def.behavior.is_some();
        self.definitions.by_tag.insert(
            tag,
            Definition {
                template,
                attrs,
                behavior: def.behavior,
            },
        );
        self.tree.define(tag);
        if let Some(css) = &def.css {
            self.set_stylesheet_with_origin(&format!("element {name}"), css, Origin::UserAgent);
        }
        // The elements there already: filled in where they are, and the page laid out afresh.
        let there: Vec<NodeId> = self
            .tree
            .descendants(self.tree.root())
            .filter(|&n| self.tree.element(n).is_some_and(|e| e.tag == tag))
            .collect();
        for n in there {
            for made in self.upgrade(n, 0) {
                self.find_fields(made, false);
            }
        }
        self.current = None;
        Ok(())
    }

    /// Whether elements named `name` have a definition ([`Document::define_element`]).
    pub fn is_defined(&self, name: &str) -> bool {
        self.atoms
            .get(name)
            .is_some_and(|t| self.definitions.by_tag.contains_key(&t))
    }

    /// Fills in every defined element in `root`'s subtree that isn't yet: before its fields are found, so what
    /// templates make is found with the rest.
    pub(crate) fn upgrade_defined(&mut self, root: NodeId) {
        if self.definitions.is_empty() {
            return;
        }
        let found: Vec<NodeId> = self.tree.descendants(root).filter(|&n| self.needs_upgrade(n)).collect();
        for n in found {
            self.upgrade(n, 0);
        }
    }

    fn needs_upgrade(&self, n: NodeId) -> bool {
        self.tree
            .element(n)
            .is_some_and(|e| self.definitions.by_tag.contains_key(&e.tag))
            && !self.tree.is_upgraded(n)
    }

    /// Fills in element `node` from its definition, and the defined elements its template made; returns the
    /// nodes the template made at the top.
    fn upgrade(&mut self, node: NodeId, depth: usize) -> Vec<NodeId> {
        let Some(tag) = self.tree.element(node).map(|e| e.tag) else {
            return Vec::new();
        };
        if self.tree.is_upgraded(node) || depth > MAX_DEPTH {
            return Vec::new();
        }
        self.tree.set_upgraded(node);
        let Some(def) = self.definitions.by_tag.get(&tag) else {
            return Vec::new();
        };
        let attrs = def.attrs.clone();
        let template = def.template.clone();
        for (name, value) in attrs {
            if self.attr(node, &name).is_none() {
                self.set_attr(node, &name, Some(&value));
            }
        }
        if template.is_empty() {
            return Vec::new();
        }
        let made: Vec<NodeId> = template.iter().map(|&t| self.tree.clone_subtree(t)).collect();
        let kids: Vec<NodeId> = self.tree.children(node).collect();
        let slot = self.atoms.get("slot").and_then(|slot| {
            made.iter()
                .flat_map(|&m| self.tree.descendants(m))
                .find(|&n| self.tree.element(n).is_some_and(|e| e.tag == slot))
        });
        let first = kids.first().copied();
        for &m in &made {
            match first {
                Some(f) => self.tree.insert_before(f, m),
                None => self.tree.append(node, m),
            }
        }
        // The element's own children take the slot's place, so they lay out as the template's own would.
        let mut made = made;
        if let Some(slot) = slot {
            for k in kids {
                self.tree.detach(k);
                self.tree.insert_before(slot, k);
            }
            made.retain(|&m| m != slot);
            self.tree.remove(slot);
        }
        // The defined elements the template holds.
        let inner: Vec<NodeId> = made
            .iter()
            .flat_map(|&m| self.tree.descendants(m))
            .filter(|&n| self.needs_upgrade(n))
            .collect();
        for n in inner {
            self.upgrade(n, depth + 1);
        }
        made
    }

    /// The nearest element from `node` up whose definition has a behavior, and the behavior.
    pub(crate) fn behavior_at(&self, node: NodeId) -> Option<(NodeId, Arc<dyn Behavior>)> {
        if !self.definitions.behaviors {
            return None;
        }
        let mut cur = Some(node);
        while let Some(n) = cur {
            if let Some(e) = self.tree.element(n)
                && let Some(b) = self.definitions.by_tag.get(&e.tag).and_then(|d| d.behavior.clone())
            {
                return Some((n, b));
            }
            cur = self.tree.node(n).parent();
        }
        None
    }

    /// Element `node`'s own behavior, if its definition has one.
    pub(crate) fn behavior_of(&self, node: NodeId) -> Option<Arc<dyn Behavior>> {
        if !self.definitions.behaviors {
            return None;
        }
        let tag = self.tree.element(node)?.tag;
        self.definitions.by_tag.get(&tag)?.behavior.clone()
    }

    /// Where `x`, `y` is on behaving element `node`, for `user`.
    pub(crate) fn pointed(&self, user: User, node: NodeId, x: f32, y: f32) -> Pointed {
        let (across, down) = self.fraction_of(user, node, x, y).unwrap_or((0.0, 0.0));
        Pointed {
            user,
            node,
            x,
            y,
            across,
            down,
        }
    }

    /// The focused element's behavior taking a gamepad button, when it has one and takes it.
    pub(crate) fn behavior_pad(&mut self, user: User, button: PadButton, down: bool) -> Option<Response> {
        let node = self.focused(user)?;
        let b = self.behavior_of(node)?;
        handled(b.pad(self, user, node, button, down), node)
    }

    /// The focused element's behavior taking a stick at (`x`, `y`), when it has one and takes it.
    pub(crate) fn behavior_stick(&mut self, user: User, stick: Stick, x: f32, y: f32) -> Option<Response> {
        let node = self.focused(user)?;
        let b = self.behavior_of(node)?;
        handled(b.stick(self, user, node, stick, x, y), node)
    }

    /// The focused element's behavior taking a navigation key, when it has one and takes it.
    pub(crate) fn behavior_key(&mut self, user: User, key: Key, shift: bool) -> Option<KeyOutcome> {
        let node = self.focused(user)?;
        let b = self.behavior_of(node)?;
        match b.key(self, user, node, key, shift) {
            Handled::No => None,
            Handled::Taken => Some(KeyOutcome::Pressed),
            Handled::Edited => Some(KeyOutcome::Edited(node)),
        }
    }
}

/// What the host is told of a gamepad input a behavior did `h` with, on `node`.
fn handled(h: Handled, node: NodeId) -> Option<Response> {
    match h {
        Handled::No => None,
        Handled::Taken => Some(Response::taken(KeyOutcome::Pressed)),
        Handled::Edited => Some(Response::taken(KeyOutcome::Edited(node))),
    }
}
