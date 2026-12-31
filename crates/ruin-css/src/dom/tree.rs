//! The node arena: nodes live in slots addressed by generational ids, linked as a tree.
//!
//! An id stays valid until its node is removed; after that it resolves to nothing, even when the slot is reused, so a
//! host, a script or a live-reload diff can hold ids without dangling. An id of one page names nothing in another, as
//! each tree counts its generations from a place of its own. The tree carries a dirty mask per node, which the pipeline
//! stages read and clear.

use crate::{Change, SetError};
use std::cell::Cell;
use std::hash::{Hash, Hasher};
use std::num::NonZeroU32;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use super::letter::{LETTER, Letter};
use crate::dom::atom::{Atom, Atoms};
use crate::dom::diag::{SourceId, Span};
use crate::dom::site::{CodeSite, SiteId, Sites};
use crate::dom::touched::{Place, Touch, Touched};
use crate::hash::{FastMap, Few, Packed, SmallString};

/// A node's address in a [`Tree`]. Its generation is never zero, so an `Option<NodeId>` is no bigger. Ids order by
/// index, then generation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NodeId {
    index: u32,
    generation: NonZeroU32,
}

/// By its index alone: a tree has one node at each. Its generation depends on how many trees there were before
/// (`first_generation`), and a map of nodes shouldn't go through them in another order for that.
impl Hash for NodeId {
    #[inline]
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.index.hash(state);
    }
}

/// The highest generation: the bit over it is clear in every [`NodeId::to_bits`], so an id is positive as a signed
/// number, and who numbers something else beside nodes can set it.
const LAST_GENERATION: u32 = u32::MAX >> 1;

/// The generation that a new tree's nodes start with, far from every earlier tree's: a page that's loaded again has
/// nodes at the same indices, and the id of one in the old page mustn't name what's there in the new one. The first
/// tree starts at 1, and each after it a golden ratio of the way around from the last, which keeps any number of them
/// about as far apart as they can be. So a page's thousandth reload has room for its nodes to be replaced some million
/// times before its ids could be another load's.
fn first_generation() -> NonZeroU32 {
    static TREES: AtomicU32 = AtomicU32::new(0);
    if ALIKE.get() {
        return NonZeroU32::MIN;
    }
    generation_of(TREES.fetch_add(1, Ordering::Relaxed))
}

thread_local! {
    /// Whether the trees this thread makes all start with the same generation: [`numbered_alike`].
    static ALIKE: Cell<bool> = const { Cell::new(false) };
}

/// Runs `make`, on this thread, with every tree that it makes numbered from the same start. For a test that compares what
/// two pages say of their nodes, a display list or a hit: a node at the same place in each has the same id then, which
/// in an app would let the id of one name something in the other.
#[doc(hidden)]
pub fn numbered_alike<R>(make: impl FnOnce() -> R) -> R {
    let before = ALIKE.replace(true);
    let made = make();
    ALIKE.set(before);
    made
}

/// What the tree after `before` others starts with.
fn generation_of(before: u32) -> NonZeroU32 {
    // 2^31 over the golden ratio, and odd, so that it comes to every number before it comes to one again.
    const STEP: u32 = 0x4F1B_BCDD;
    NonZeroU32::new(before.wrapping_mul(STEP) & LAST_GENERATION).unwrap_or(NonZeroU32::MIN)
}

impl Ord for NodeId {
    #[inline(always)]
    fn cmp(&self, other: &NodeId) -> std::cmp::Ordering {
        self.order_key().cmp(&other.order_key())
    }
}

impl PartialOrd for NodeId {
    #[inline(always)]
    fn partial_cmp(&self, other: &NodeId) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }

    #[inline(always)]
    fn lt(&self, other: &NodeId) -> bool {
        self.order_key() < other.order_key()
    }

    #[inline(always)]
    fn le(&self, other: &NodeId) -> bool {
        self.order_key() <= other.order_key()
    }

    #[inline(always)]
    fn gt(&self, other: &NodeId) -> bool {
        self.order_key() > other.order_key()
    }

    #[inline(always)]
    fn ge(&self, other: &NodeId) -> bool {
        self.order_key() >= other.order_key()
    }
}

impl NodeId {
    /// The id as one number that orders as ids do: its index in the high 32 bits and its generation in the low.
    /// Comparing it is one comparison, where comparing the fields in turn is two and a branch, in the sorts and
    /// searches over thousands of ids a frame makes.
    #[inline(always)]
    fn order_key(self) -> u64 {
        (u64::from(self.index) << 32) | u64::from(self.generation.get())
    }

    /// Index of the node's slot: dense, so per-node side tables can be vectors.
    #[inline]
    pub fn index(self) -> usize {
        self.index as usize
    }

    /// The id as one number, never zero: its generation in the high 32 bits and its index in the low, for
    /// handing across a boundary (a C API, a script) and taking back with [`NodeId::from_bits`].
    #[inline]
    pub fn to_bits(self) -> u64 {
        (u64::from(self.generation.get()) << 32) | u64::from(self.index)
    }

    /// The id [`NodeId::to_bits`] made `bits` of, or `None` for zero. Any other number makes an id, which
    /// [`Tree::get`] finds nothing for unless it's a live node's.
    #[inline]
    pub fn from_bits(bits: u64) -> Option<NodeId> {
        Some(NodeId {
            index: bits as u32,
            generation: NonZeroU32::new((bits >> 32) as u32)?,
        })
    }
}

/// Which stages a change invalidated.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Dirty(u8);

impl Dirty {
    pub const NONE: Dirty = Dirty(0);
    /// Selectors may match differently, or declarations changed.
    pub const STYLE: Dirty = Dirty(1);
    /// Geometry may have changed.
    pub const LAYOUT: Dirty = Dirty(2);
    /// Pixels may have changed.
    pub const PAINT: Dirty = Dirty(4);
    pub const ALL: Dirty = Dirty(7);

    #[inline]
    pub fn contains(self, other: Dirty) -> bool {
        self.0 & other.0 == other.0
    }

    #[inline]
    pub fn is_empty(self) -> bool {
        self.0 == 0
    }
}

impl std::ops::BitOr for Dirty {
    type Output = Dirty;
    fn bitor(self, rhs: Dirty) -> Dirty {
        Dirty(self.0 | rhs.0)
    }
}

impl std::ops::BitOrAssign for Dirty {
    fn bitor_assign(&mut self, rhs: Dirty) {
        self.0 |= rhs.0;
    }
}

/// Interaction state that pseudo-classes read.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ElementState(u32);

impl ElementState {
    pub const HOVER: ElementState = ElementState(1);
    pub const ACTIVE: ElementState = ElementState(2);
    pub const FOCUS: ElementState = ElementState(4);
    /// Focused, and to be shown as focused: from the keyboard, or by a script after it (`:focus-visible`).
    pub const FOCUS_VISIBLE: ElementState = ElementState(8);
    /// Focused, or holding the focused element (`:focus-within`).
    pub const FOCUS_WITHIN: ElementState = ElementState(16);
    /// A text field showing its placeholder: it has one, and its value is empty (`:placeholder-shown`).
    pub const PLACEHOLDER_SHOWN: ElementState = ElementState(32);
    /// Being dragged (`:-ruin-drag`).
    pub const DRAGGING: ElementState = ElementState(64);
    /// A drop target that takes the drag going on (`:-ruin-drop`).
    pub const DROP: ElementState = ElementState(128);
    /// The drop target the drag going on would land on now (`:-ruin-drop(active)`).
    pub const DROP_ACTIVE: ElementState = ElementState(256);
    /// A checkbox or radio button that's checked, or a select's chosen option (`:checked`).
    pub const CHECKED: ElementState = ElementState(512);
    /// A `select` whose list of options is open (`:open`).
    pub const OPEN: ElementState = ElementState(1024);
    /// A form control whose value breaks one of its constraints Ruin checks: `required`, `type="email"` or
    /// `"url"`, a number's `min`, `max` and `step`, `minlength` (`:invalid`). The document keeps it.
    pub const INVALID: ElementState = ElementState(2048);
    /// A number field whose value is below its `min` or above its `max` (`:out-of-range`).
    pub const OUT_OF_RANGE: ElementState = ElementState(4096);
    /// A form control a user changed, so its validity shows (`:user-valid`, `:user-invalid`): a checkbox, radio
    /// button, slider or select once changed, a text field once left after an edit.
    pub const USER_INTERACTED: ElementState = ElementState(8192);
    /// A checkbox the host made indeterminate, or a radio button none of whose group is checked
    /// (`:indeterminate`).
    pub const INDETERMINATE: ElementState = ElementState(16384);
    /// The document's target element, as a URL's fragment names one (`:target`).
    pub const TARGET: ElementState = ElementState(32768);
    /// A user's focus is on the element, and their last move up (or right, down, left) found nowhere to go
    /// (`:nav-blocked(up)` and the rest; `:nav-blocked` is any of them).
    pub const NAV_BLOCKED_UP: ElementState = ElementState(65536);
    pub const NAV_BLOCKED_RIGHT: ElementState = ElementState(131072);
    pub const NAV_BLOCKED_DOWN: ElementState = ElementState(262144);
    pub const NAV_BLOCKED_LEFT: ElementState = ElementState(524288);
    /// Blocked any way: the four `NAV_BLOCKED_*` states together.
    pub const NAV_BLOCKED: ElementState = ElementState(65536 | 131072 | 262144 | 524288);
    /// A scroll marker, or a link of a `scroll-target-group`, whose target is what its scroll container is
    /// scrolled to (`:target-current`), and one before it or after it in its group.
    pub const TARGET_CURRENT: ElementState = ElementState(1 << 20);
    pub const TARGET_BEFORE: ElementState = ElementState(1 << 21);
    pub const TARGET_AFTER: ElementState = ElementState(1 << 22);
    /// A scroll button whose scroll container can't scroll on that way (`::scroll-button():disabled`). An element
    /// is disabled by its attribute.
    pub const DISABLED: ElementState = ElementState(1 << 23);
    /// A dialog open over the page that keeps the user in it (`:modal`).
    pub const MODAL: ElementState = ElementState(1 << 24);
    /// A popover that's shown (`:popover-open`).
    pub const POPOVER_OPEN: ElementState = ElementState(1 << 25);

    #[inline]
    pub fn contains(self, other: ElementState) -> bool {
        self.0 & other.0 == other.0
    }

    /// Whether any of `other`'s states are on.
    #[inline]
    pub fn intersects(self, other: ElementState) -> bool {
        self.0 & other.0 != 0
    }

    pub fn set(&mut self, flag: ElementState, on: bool) {
        if on {
            self.0 |= flag.0;
        } else {
            self.0 &= !flag.0;
        }
    }
}

/// How many users (players, people) a document tells apart: each has their own pointer, hover, press and focus.
pub const USERS: u8 = 8;

crate::cook::wire::wire! { struct ElementState(a) }

/// Which users have each interaction state on an element, one bit per user (user `n`'s is bit `n - 1`), for
/// `:hover-by(n)` and the like. The element's own [`ElementState`] is on while any user's is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct UserStates([u8; 5]);

impl UserStates {
    /// The slot of one of the states users have: hover, active, focus, focus-visible and focus-within.
    fn slot(state: ElementState) -> usize {
        let i = state.0.trailing_zeros() as usize;
        assert!(state.0.count_ones() == 1 && i < 5, "{state:?} isn't one state");
        i
    }

    /// The users who have `state`, a bit each.
    #[inline]
    pub fn get(self, state: ElementState) -> u8 {
        self.0[Self::slot(state)]
    }

    /// Turns `state` on or off for the users in `users` (a bit each).
    pub fn set(&mut self, state: ElementState, users: u8, on: bool) {
        let s = &mut self.0[Self::slot(state)];
        if on {
            *s |= users;
        } else {
            *s &= !users;
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Attr {
    pub name: Atom,
    pub value: SmallString,
    /// Where the value is in the source (inside the quotes), for diagnostics about it, like a `style` attribute's.
    pub value_span: Span,
}

/// An element's classes: up to six are kept in place, in the room a `Vec` takes, so that a few more set on an
/// element (as a widget library does) cost no allocation.
pub type Classes = Packed<Atom, 6>;

/// The namespaces supported by Ruin's HTML-shaped markup. Identity belongs to the element: moving or
/// cloning it does not reinterpret it in its new parent's namespace. This is not XML namespace processing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Namespace {
    #[default]
    Html,
    Svg,
    MathMl,
}

impl Namespace {
    /// Namespace used to parse children of this element, including SVG's HTML integration points
    /// and MathML's text.
    pub fn children_of(parent: Option<&Element>, atoms: &Atoms) -> Self {
        match parent {
            Some(e) if e.namespace == Self::Svg && !matches!(atoms.name(e.tag), "foreignobject" | "desc" | "title") => {
                Self::Svg
            }
            Some(e)
                if e.namespace == Self::MathMl
                    && !matches!(
                        atoms.name(e.tag),
                        "mi" | "mo" | "mn" | "ms" | "mtext" | "annotation" | "annotation-xml"
                    ) =>
            {
                Self::MathMl
            }
            _ => Self::Html,
        }
    }

    /// Namespace of a newly parsed element in this context. Names are already ASCII lowercase.
    pub fn element(self, tag: &str) -> Self {
        match tag {
            "svg" => Self::Svg,
            "math" => Self::MathMl,
            _ => self,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Element {
    pub tag: Atom,
    pub namespace: Namespace,
    pub id: Option<Atom>,
    pub classes: Classes,
    /// Every attribute, `id` and `class` included, in source order; one is kept in place.
    pub attrs: Few<Attr>,
}

impl Element {
    pub fn new(tag: Atom) -> Element {
        Element {
            tag,
            namespace: Namespace::Html,
            id: None,
            classes: Packed::Empty,
            attrs: Few::Empty,
        }
    }

    #[inline]
    pub fn attr(&self, name: Atom) -> Option<&Attr> {
        self.attrs.iter().find(|a| a.name == name)
    }

    #[inline]
    pub fn has_class(&self, class: Atom) -> bool {
        self.classes.contains(&class)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum NodeKind {
    /// The root; there is exactly one.
    Document,
    Element(Element),
    Text(SmallString),
}

#[derive(Clone, Debug)]
pub struct Node {
    pub kind: NodeKind,
    /// The original markup source, retained through clones and moves. Runtime-created nodes have none.
    /// This identifies where the node was authored, not the origin of values changed since parsing.
    pub source: Option<SourceId>,
    /// Where the node starts in its source (an element's start tag, a text's characters).
    pub span: Span,
    pub dirty: Dirty,
    pub state: ElementState,
    /// Which users have the states in `state` that users have.
    pub users: UserStates,
    /// Whether the host moves the element's box, with all that's drawn in it, from where it's laid out, or ever did.
    #[doc(hidden)]
    pub placed: bool,
    pub(super) parent: Option<NodeId>,
    first_child: Option<NodeId>,
    last_child: Option<NodeId>,
    prev_sibling: Option<NodeId>,
    next_sibling: Option<NodeId>,
}

impl Node {
    #[inline]
    pub fn parent(&self) -> Option<NodeId> {
        self.parent
    }

    #[inline]
    pub fn first_child(&self) -> Option<NodeId> {
        self.first_child
    }

    #[inline]
    pub fn last_child(&self) -> Option<NodeId> {
        self.last_child
    }

    #[inline]
    pub fn prev_sibling(&self) -> Option<NodeId> {
        self.prev_sibling
    }

    #[inline]
    pub fn next_sibling(&self) -> Option<NodeId> {
        self.next_sibling
    }

    #[inline]
    pub fn element(&self) -> Option<&Element> {
        match &self.kind {
            NodeKind::Element(e) => Some(e),
            _ => None,
        }
    }

    #[inline]
    pub fn text(&self) -> Option<&str> {
        match &self.kind {
            NodeKind::Text(t) => Some(t),
            _ => None,
        }
    }
}

#[derive(Clone, Debug)]
struct Slot {
    generation: NonZeroU32,
    node: Option<Node>,
}

/// A document's nodes.
#[derive(Clone, Debug)]
pub struct Tree {
    slots: Vec<Slot>,
    free: Vec<u32>,
    /// What each slot's generation starts at: [`first_generation`].
    first: NonZeroU32,
    root: NodeId,
    len: usize,
    /// How many of the live nodes are elements.
    elements: usize,
    /// Elements' generated boxes, `::before`, `::after`, `::marker` and `::backdrop`: nodes whose parent is the element without being
    /// among its children, so the document's own structure never has them (see [`Tree::rendered`]).
    generated: FastMap<NodeId, [Option<NodeId>; GENERATED]>,
    /// Scroll containers' boxes beside them, and the markers in those ([`Tree::beside`]): nothing until one has some.
    pub(super) parts: super::beside::Parts,
    /// The boxes in elements that show what was taken out of them, on its way out: generated boxes too, rendered after
    /// the rest ([`Tree::leaving`]).
    pub(super) leaving: FastMap<NodeId, Vec<NodeId>>,
    /// What the `::first-letter` boxes among them come before, by the element each is in: [`Tree::set_first_letter`].
    pub(super) letters: FastMap<NodeId, Letter>,
    /// Where code built nodes ([`Tree::site`]): nothing until a site is set.
    sites: Sites,
    /// Elements' custom states, as `:state()` matches them ([`Tree::custom_states`]): nothing until one is set.
    pub(crate) states: FastMap<NodeId, Packed<Atom, 2>>,
    /// The elements over the page and their places there ([`Tree::top_layer`]), from the lowest.
    top_layer: Vec<(NodeId, u32)>,
    /// The page's own language ([`Tree::language`]).
    pub(super) language: Option<Arc<str>>,
    /// The tags the app defined ([`Tree::is_defined`]), for `:defined`.
    defined: Vec<Atom>,
    /// The elements a definition has filled in ([`Tree::is_upgraded`]): nothing until one is.
    upgraded: FastMap<NodeId, ()>,
    /// The nodes that changed, once something watches ([`Tree::watch`]).
    touched: Touched,
}

/// How many generated boxes an element can have: see [`Tree::generated`].
pub const GENERATED: usize = 6;

impl Default for Tree {
    fn default() -> Self {
        Tree::new()
    }
}

impl Tree {
    /// A tree holding only its [`NodeKind::Document`] root.
    pub fn new() -> Tree {
        Tree::with_capacity(1)
    }

    /// A tree holding only its root, with room for `nodes` nodes (the root among them) before it grows.
    pub fn with_capacity(nodes: usize) -> Tree {
        let first = first_generation();
        let mut t = Tree {
            slots: Vec::with_capacity(nodes.max(1)),
            free: Vec::new(),
            first,
            root: NodeId {
                index: 0,
                generation: first,
            },
            len: 0,
            elements: 0,
            generated: FastMap::default(),
            parts: super::beside::Parts::default(),
            leaving: FastMap::default(),
            letters: FastMap::default(),
            states: FastMap::default(),
            top_layer: Vec::new(),
            language: None,
            defined: Vec::new(),
            upgraded: FastMap::default(),
            sites: Sites::default(),
            touched: Touched::default(),
        };
        t.root = t.create(NodeKind::Document, Span::default());
        t
    }

    #[inline]
    pub fn root(&self) -> NodeId {
        self.root
    }

    /// A number for `id` among this tree's nodes, the same for the same page however many trees there were before it, as
    /// its bits aren't.
    pub(crate) fn number(&self, id: NodeId) -> u64 {
        let used_again = id.generation.get().wrapping_sub(self.first.get()) & LAST_GENERATION;
        (u64::from(used_again) << 32) | u64::from(id.index)
    }

    /// Live nodes, the root included.
    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Gives back the room made for nodes past those it has.
    pub fn shrink_to_fit(&mut self) {
        self.slots.shrink_to_fit();
    }

    /// Live elements: what per-element tables need room for.
    pub fn elements(&self) -> usize {
        self.elements
    }

    /// One past the highest slot index in use: the length per-node side tables need.
    pub fn capacity(&self) -> usize {
        self.slots.len()
    }

    /// A detached node; [`Tree::append`] puts it in the tree.
    pub fn create(&mut self, kind: NodeKind, span: Span) -> NodeId {
        self.elements += matches!(kind, NodeKind::Element(_)) as usize;
        let node = Node {
            kind,
            source: None,
            span,
            dirty: Dirty::ALL,
            state: ElementState::default(),
            users: UserStates::default(),
            placed: false,
            parent: None,
            first_child: None,
            last_child: None,
            prev_sibling: None,
            next_sibling: None,
        };
        self.len += 1;
        if let Some(index) = self.free.pop() {
            let slot = &mut self.slots[index as usize];
            slot.node = Some(node);
            NodeId {
                index,
                generation: slot.generation,
            }
        } else {
            self.slots.push(Slot {
                generation: self.first,
                node: Some(node),
            });
            NodeId {
                index: self.slots.len() as u32 - 1,
                generation: self.first,
            }
        }
    }

    /// Adds a node of `source` as the last child of the one at `parent`, an index, of a tree that nothing was taken out
    /// of: what [`Tree::create`] and [`Tree::append`] do, in one step. `None` when there's no such node.
    pub(crate) fn grow(&mut self, parent: usize, kind: NodeKind, source: SourceId, span: Span) -> Option<NodeId> {
        self.slots.get(parent)?.node.as_ref()?;
        let child = self.create(kind, span);
        let above = self.slots[parent].node.as_mut()?;
        let last = above.last_child.replace(child);
        if last.is_none() {
            above.first_child = Some(child);
        }
        let above = NodeId {
            index: parent as u32,
            generation: self.slots[parent].generation,
        };
        if let Some(last) = last {
            self.slots[last.index()].node.as_mut()?.next_sibling = Some(child);
        }
        let node = self.slots[child.index()].node.as_mut()?;
        node.source = Some(source);
        node.parent = Some(above);
        node.prev_sibling = last;
        Some(child)
    }

    /// The node at an index, if there's one.
    pub(crate) fn at(&self, index: usize) -> Option<NodeId> {
        let slot = self.slots.get(index)?;
        slot.node.as_ref()?;
        Some(NodeId {
            index: index as u32,
            generation: slot.generation,
        })
    }

    /// Every node, by index: in the order they were made, while none was removed.
    pub(crate) fn nodes(&self) -> impl Iterator<Item = (NodeId, &Node)> {
        (0..self.slots.len())
            .filter_map(|i| self.at(i))
            .map(|id| (id, self.node(id)))
    }

    #[inline]
    pub fn get(&self, id: NodeId) -> Option<&Node> {
        let slot = self.slots.get(id.index as usize)?;
        if slot.generation != id.generation {
            return None;
        }
        slot.node.as_ref()
    }

    #[inline]
    pub fn get_mut(&mut self, id: NodeId) -> Option<&mut Node> {
        self.touch(id, Touch::Changed);
        let slot = self.slots.get_mut(id.index as usize)?;
        if slot.generation != id.generation {
            return None;
        }
        slot.node.as_mut()
    }

    /// Starts to remember which nodes change, and says how far that has come: [`Tree::touched_since`] has what
    /// happens from here on.
    #[doc(hidden)]
    pub fn watch(&mut self) -> Place {
        self.touched.watch()
    }

    /// The nodes that may have changed since `place`, some of them more than once, and some gone since. `None` when
    /// that's no longer known, or `place` is another tree's: any may have.
    #[doc(hidden)]
    pub fn touched_since(&self, place: Place) -> Option<&[(NodeId, Touch)]> {
        self.touched.since(place)
    }

    /// Remembers that something of `id` changed that the tree doesn't hold: how far it's scrolled, say.
    #[doc(hidden)]
    #[inline]
    pub fn touch(&mut self, id: NodeId, what: Touch) {
        if self.touched.on() {
            self.touched.push(id, what, self.slots.len());
        }
    }

    /// The node; panics if `id` is stale. For ids the caller just got from this tree.
    #[inline]
    pub fn node(&self, id: NodeId) -> &Node {
        self.get(id).expect("stale NodeId")
    }

    #[inline]
    pub(super) fn node_mut(&mut self, id: NodeId) -> &mut Node {
        self.get_mut(id).expect("stale NodeId")
    }

    #[inline]
    pub fn element(&self, id: NodeId) -> Option<&Element> {
        self.get(id)?.element()
    }

    #[inline]
    pub fn element_mut(&mut self, id: NodeId) -> Option<&mut Element> {
        match &mut self.get_mut(id)?.kind {
            NodeKind::Element(e) => Some(e),
            _ => None,
        }
    }

    /// Makes `child` the last child of `parent`, detaching it from wherever it was.
    pub fn append(&mut self, parent: NodeId, child: NodeId) {
        self.detach(child);
        let last = self.node(parent).last_child;
        {
            let c = self.node_mut(child);
            c.parent = Some(parent);
            c.prev_sibling = last;
        }
        match last {
            Some(l) => self.node_mut(l).next_sibling = Some(child),
            None => self.node_mut(parent).first_child = Some(child),
        }
        self.node_mut(parent).last_child = Some(child);
        self.carry_parts(child, parent);
        self.mark(parent, Dirty::LAYOUT | Dirty::PAINT);
    }

    /// Puts `child` just before `before`, detaching it from wherever it was.
    pub fn insert_before(&mut self, before: NodeId, child: NodeId) {
        self.detach(child);
        let (parent, prev) = {
            let b = self.node(before);
            (b.parent.expect("insert_before a detached node"), b.prev_sibling)
        };
        {
            let c = self.node_mut(child);
            c.parent = Some(parent);
            c.prev_sibling = prev;
            c.next_sibling = Some(before);
        }
        self.node_mut(before).prev_sibling = Some(child);
        match prev {
            Some(p) => self.node_mut(p).next_sibling = Some(child),
            None => self.node_mut(parent).first_child = Some(child),
        }
        self.carry_parts(child, parent);
        self.mark(parent, Dirty::LAYOUT | Dirty::PAINT);
    }

    /// Takes a node (and its subtree) out of the tree without freeing it.
    pub fn detach(&mut self, id: NodeId) {
        let (parent, prev, next) = {
            let n = self.node(id);
            (n.parent, n.prev_sibling, n.next_sibling)
        };
        let Some(parent) = parent else { return };
        if self.detach_part(id, parent) {
            return;
        }
        // A generated box leaves its slot, not a list of children.
        if !self.generated.is_empty()
            && let Some(slots) = self.generated.get_mut(&parent)
            && let Some(slot) = slots.iter_mut().find(|s| **s == Some(id))
        {
            *slot = None;
            if slots[LETTER].is_none() {
                self.letters.remove(&parent);
            }
            if *slots == [None; GENERATED] {
                self.generated.remove(&parent);
            }
            self.node_mut(id).parent = None;
            self.mark(parent, Dirty::LAYOUT | Dirty::PAINT);
            return;
        }
        if !self.leaving.is_empty()
            && let Some(list) = self.leaving.get_mut(&parent)
            && let Some(at) = list.iter().position(|&n| n == id)
        {
            list.remove(at);
            if list.is_empty() {
                self.leaving.remove(&parent);
            }
            self.node_mut(id).parent = None;
            self.mark(parent, Dirty::LAYOUT | Dirty::PAINT);
            return;
        }
        match prev {
            Some(p) => self.node_mut(p).next_sibling = next,
            None => self.node_mut(parent).first_child = next,
        }
        match next {
            Some(n) => self.node_mut(n).prev_sibling = prev,
            None => self.node_mut(parent).last_child = prev,
        }
        let n = self.node_mut(id);
        n.parent = None;
        n.prev_sibling = None;
        n.next_sibling = None;
        self.mark(parent, Dirty::LAYOUT | Dirty::PAINT);
    }

    /// Removes a node and its subtree; their ids go stale.
    pub fn remove(&mut self, id: NodeId) {
        assert_ne!(id, self.root, "the root can't be removed");
        self.detach(id);
        let mut stack = vec![id];
        while let Some(n) = stack.pop() {
            stack.extend(self.children(n));
            if !self.generated.is_empty()
                && let Some(slots) = self.generated.remove(&n)
            {
                stack.extend(slots.into_iter().flatten());
                self.letters.remove(&n);
            }
            self.remove_parts(n);
            if !self.leaving.is_empty() {
                stack.extend(self.leaving.remove(&n).into_iter().flatten());
            }
            let slot = &mut self.slots[n.index as usize];
            if let Some(Node {
                kind: NodeKind::Element(_),
                ..
            }) = slot.node.take()
            {
                self.elements -= 1;
            }
            // Past the last generation, the first again (an id that old is long gone).
            slot.generation = Some(slot.generation)
                .filter(|g| g.get() < LAST_GENERATION)
                .map_or(NonZeroU32::MIN, |g| g.saturating_add(1));
            self.sites.set(n.index as usize, None);
            if !self.states.is_empty() {
                self.states.remove(&n);
            }
            if !self.upgraded.is_empty() {
                self.upgraded.remove(&n);
            }
            if !self.top_layer.is_empty() {
                self.top_layer.retain(|&(t, _)| t != n);
            }
            self.free.push(n.index);
            self.len -= 1;
        }
    }

    /// A detached copy of a node and its subtree: kinds and source spans, without interaction state.
    /// [`Tree::append`] puts it in the tree.
    pub fn clone_subtree(&mut self, id: NodeId) -> NodeId {
        let copy = self.create(self.node(id).kind.clone(), self.node(id).span);
        self.node_mut(copy).source = self.node(id).source;
        self.sites.set(copy.index(), self.sites.of(id.index()));
        if self.is_upgraded(id) {
            self.upgraded.insert(copy, ());
        }
        let mut child = self.node(id).first_child;
        while let Some(c) = child {
            let c_copy = self.clone_subtree(c);
            self.append(copy, c_copy);
            child = self.node(c).next_sibling;
        }
        copy
    }

    /// A detached copy, in this tree, of node `id` of tree `from` and its subtree, as [`Tree::clone_subtree`]
    /// copies, preserving markup provenance. Both trees must share their [`crate::dom::Atoms`] and
    /// [`crate::dom::Sources`]: atom and source IDs are not remapped.
    pub fn graft(&mut self, from: &Tree, id: NodeId) -> NodeId {
        let original = from.node(id);
        let copy = self.create(original.kind.clone(), original.span);
        self.node_mut(copy).source = original.source;
        if let Some(site) = from.site(id) {
            self.set_site(copy, site.clone());
        }
        if from.is_upgraded(id) {
            self.upgraded.insert(copy, ());
        }
        for c in from.children(id) {
            let c_copy = self.graft(from, c);
            self.append(copy, c_copy);
        }
        copy
    }

    /// Element `id`'s custom states, as the app set them ([`Tree::set_custom_state`]), for `:state()`: what a
    /// custom control is (open, busy, dragging its handle), apart from its classes and attributes. Copies don't
    /// keep them, as they don't keep interaction states.
    #[inline]
    pub fn custom_states(&self, id: NodeId) -> &[Atom] {
        if self.states.is_empty() {
            return &[];
        }
        self.states.get(&id).map_or(&[], |s| &s[..])
    }

    /// Turns custom state `state` of element `id` on or off. Fails for a node that isn't an
    /// element in the tree. Restyling what reads it is the caller's.
    pub fn set_custom_state(&mut self, id: NodeId, state: Atom, on: bool) -> Change {
        if self.element(id).is_none() {
            return Change::Failed(match self.get(id) {
                Some(_) => SetError::NotTaken,
                None => SetError::Gone,
            });
        }
        if self.custom_states(id).contains(&state) == on {
            return Change::Unchanged;
        }
        if on {
            self.states.entry(id).or_insert(Packed::Empty).push(state);
        } else if let Some(s) = self.states.get_mut(&id) {
            s.retain(|&a| a != state);
            if s.is_empty() {
                self.states.remove(&id);
            }
        }
        Change::Changed
    }

    /// The language the page says it's in for what has no `lang` on it or around it: its
    /// `<meta http-equiv="content-language">`'s.
    #[inline]
    pub fn language(&self) -> Option<&str> {
        self.language.as_deref()
    }

    /// Whether the app defined elements named `tag` (`Document::define_element`): `:defined` matches them.
    #[inline]
    pub fn is_defined(&self, tag: Atom) -> bool {
        !self.defined.is_empty() && self.defined.contains(&tag)
    }

    /// Records that the app defined elements named `tag`.
    #[doc(hidden)]
    pub fn define(&mut self, tag: Atom) {
        if !self.defined.contains(&tag) {
            self.defined.push(tag);
        }
    }

    /// Whether element `id` was filled in from its definition (its template and default attributes): once
    /// each, which copies keep, as they copy what was filled in.
    #[inline]
    pub fn is_upgraded(&self, id: NodeId) -> bool {
        !self.upgraded.is_empty() && self.upgraded.contains_key(&id)
    }

    #[doc(hidden)]
    pub fn set_upgraded(&mut self, id: NodeId) {
        self.upgraded.insert(id, ());
    }

    /// Where code built node `id`, when code said ([`Tree::set_site`]). Copies keep their original's.
    #[inline]
    pub fn site(&self, id: NodeId) -> Option<&CodeSite> {
        self.get(id)
            .and_then(|_| self.sites.of(id.index()))
            .map(|s| self.sites.get(s))
    }

    /// The id of node `id`'s site, the same for every node one place in code built.
    #[inline]
    pub fn site_id(&self, id: NodeId) -> Option<SiteId> {
        self.get(id).and_then(|_| self.sites.of(id.index()))
    }

    /// Records that the code at `site` built node `id`, for the inspector to show. It changes nothing drawn.
    pub fn set_site(&mut self, id: NodeId, site: CodeSite) -> Change {
        if self.get(id).is_none() {
            return Change::Failed(SetError::Gone);
        }
        let site = Some(self.sites.intern(site));
        let change = Change::when(self.sites.of(id.index()) != site);
        self.sites.set(id.index(), site);
        change
    }

    /// Says which source node `id` is reported in, at its span. It changes nothing of the page.
    #[doc(hidden)]
    pub fn set_source(&mut self, id: NodeId, source: Option<SourceId>) {
        if let Some(slot) = self.slots.get_mut(id.index as usize)
            && slot.generation == id.generation
            && let Some(node) = slot.node.as_mut()
        {
            node.source = source;
        }
    }

    /// Forgets where code built node `id`.
    pub fn clear_site(&mut self, id: NodeId) {
        if self.get(id).is_some() {
            self.sites.set(id.index(), None);
        }
    }

    /// Element `owner`'s generated boxes: its `::before`, `::after`, `::marker` and `::backdrop`, and the
    /// `::first-letter` box of the text in it (in slot order). Last, a node that's never rendered: its style is that of
    /// the element's text in a `::first-line`.
    #[inline]
    pub fn generated(&self, owner: NodeId) -> [Option<NodeId>; GENERATED] {
        if self.generated.is_empty() {
            return [None; GENERATED];
        }
        self.generated.get(&owner).copied().unwrap_or_default()
    }

    /// Makes detached node `node` element `owner`'s `::before` (`which` 0), `::after` (1), `::marker` (2) or `::backdrop` (3): its parent is the
    /// element, but it's in none of its lists of children. The slot must be empty.
    pub fn set_generated(&mut self, owner: NodeId, which: usize, node: NodeId) {
        self.detach(node);
        let slots = self.generated.entry(owner).or_default();
        assert!(slots[which].is_none(), "a generated box's slot is taken");
        slots[which] = Some(node);
        self.node_mut(node).parent = Some(owner);
        self.mark(owner, Dirty::LAYOUT | Dirty::PAINT);
    }

    /// The boxes in element `owner` that show what was taken out of it, on its way out (see
    /// [`Tree::set_leaving`]).
    pub fn leaving(&self, owner: NodeId) -> &[NodeId] {
        match self.leaving.is_empty() {
            true => &[],
            false => self.leaving.get(&owner).map_or(&[], |l| l),
        }
    }

    /// Whether `id` shows something on its way out ([`Tree::set_leaving`]), and so has no rules of its own.
    pub fn is_leaving(&self, id: NodeId) -> bool {
        !self.leaving.is_empty()
            && self
                .get(id)
                .and_then(Node::parent)
                .is_some_and(|p| self.leaving(p).contains(&id))
    }

    /// Makes detached node `node` a box of `owner`'s that shows what was taken out of it: a generated box, in none of
    /// its lists of children, rendered after all of them.
    pub fn set_leaving(&mut self, owner: NodeId, node: NodeId) {
        self.detach(node);
        self.leaving.entry(owner).or_default().push(node);
        self.node_mut(node).parent = Some(owner);
        self.mark(owner, Dirty::LAYOUT | Dirty::PAINT);
    }

    /// The elements over the page (open modal dialogs and popovers), from the lowest, each with a number that says
    /// where: the later one was opened, the higher. An element's `overlay` says whether it's drawn there.
    #[inline]
    pub fn top_layer(&self) -> &[(NodeId, u32)] {
        &self.top_layer
    }

    /// Element `id`'s place over the page (see [`Tree::top_layer`]), if it's there.
    #[inline]
    pub fn top_layer_place(&self, id: NodeId) -> Option<u32> {
        if self.top_layer.is_empty() {
            return None;
        }
        self.top_layer.iter().find(|&&(n, _)| n == id).map(|&(_, at)| at)
    }

    /// Puts element `id` over the page, above what's there already. The caller restyles it.
    pub fn raise_to_top_layer(&mut self, id: NodeId) {
        self.top_layer.retain(|&(n, _)| n != id);
        // From 1: see `Overlay`.
        let at = self.top_layer.last().map_or(1, |&(_, at)| at + 1);
        self.top_layer.push((id, at));
    }

    /// Takes element `id` from over the page. The caller restyles it. Returns whether it was there.
    pub fn leave_top_layer(&mut self, id: NodeId) -> bool {
        let before = self.top_layer.len();
        self.top_layer.retain(|&(n, _)| n != id);
        self.top_layer.len() != before
    }

    /// Whether any element has generated boxes.
    pub fn has_generated(&self) -> bool {
        !self.generated.is_empty() || !self.leaving.is_empty()
    }

    /// Every element's generated boxes, in no order.
    pub fn generated_boxes(&self) -> impl Iterator<Item = NodeId> + '_ {
        (self.generated.values().flatten().flatten())
            .chain(self.leaving.values().flatten())
            .copied()
    }

    /// The elements with generated boxes, in no order.
    pub fn generated_owners(&self) -> impl Iterator<Item = NodeId> + '_ {
        self.generated.keys().copied()
    }

    /// Whether `id` is a generated box (see [`Tree::set_generated`]).
    pub fn is_generated(&self, id: NodeId) -> bool {
        self.has_generated()
            && self
                .get(id)
                .and_then(|n| n.parent)
                .is_some_and(|p| self.generated(p).contains(&Some(id)) || self.leaving(p).contains(&id))
    }

    /// `id`, or the element whose generated box it's in: what stands for it to anything outside layout and paint
    /// (a pointer over a `::before` is over its element).
    pub fn outside_generated(&self, id: NodeId) -> NodeId {
        if !self.has_generated() {
            return id;
        }
        std::iter::once(id)
            .chain(self.ancestors(id))
            .filter(|&n| self.is_generated(n))
            .last()
            .and_then(|g| self.node(g).parent)
            .unwrap_or(id)
    }

    /// Whether `id` is `ancestor` or under it.
    pub fn is_inside(&self, id: NodeId, ancestor: NodeId) -> bool {
        id == ancestor || self.ancestors(id).any(|a| a == ancestor)
    }

    /// Adds `dirty` to a node's mask.
    pub fn mark(&mut self, id: NodeId, dirty: Dirty) {
        if let Some(n) = self.get_mut(id) {
            n.dirty |= dirty;
        }
    }

    #[inline]
    pub fn children(&self, id: NodeId) -> Children<'_> {
        Children {
            tree: self,
            next: self.get(id).and_then(|n| n.first_child),
        }
    }

    #[inline]
    pub fn ancestors(&self, id: NodeId) -> impl Iterator<Item = NodeId> + '_ {
        std::iter::successors(self.get(id).and_then(|n| n.parent), |&p| self.node(p).parent)
    }

    /// `id` and everything under it, in document order.
    #[inline]
    pub fn descendants(&self, id: NodeId) -> Descendants<'_> {
        Descendants {
            tree: self,
            root: id,
            next: self.get(id).map(|_| id),
        }
    }
}

#[derive(Clone)]
pub struct Children<'a> {
    tree: &'a Tree,
    next: Option<NodeId>,
}

impl Iterator for Children<'_> {
    type Item = NodeId;
    #[inline]
    fn next(&mut self) -> Option<NodeId> {
        let id = self.next?;
        self.next = self.tree.node(id).next_sibling;
        Some(id)
    }
}

pub struct Descendants<'a> {
    tree: &'a Tree,
    root: NodeId,
    next: Option<NodeId>,
}

impl Iterator for Descendants<'_> {
    type Item = NodeId;
    #[inline]
    fn next(&mut self) -> Option<NodeId> {
        let id = self.next?;
        let n = self.tree.node(id);
        self.next = n.first_child.or_else(|| {
            let mut cur = id;
            loop {
                if cur == self.root {
                    return None;
                }
                let c = self.tree.node(cur);
                if let Some(s) = c.next_sibling {
                    return Some(s);
                }
                cur = c.parent?;
            }
        });
        Some(id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(t: &mut Tree, s: &str) -> NodeId {
        t.create(NodeKind::Text(s.into()), Span::default())
    }

    #[test]
    fn links_children_in_order() {
        let mut t = Tree::new();
        let r = t.root();
        let a = text(&mut t, "a");
        let b = text(&mut t, "b");
        let c = text(&mut t, "c");
        t.append(r, a);
        t.append(r, c);
        t.insert_before(c, b);
        let names: Vec<_> = t.children(r).map(|n| t.node(n).text().unwrap().to_string()).collect();
        assert_eq!(names, ["a", "b", "c"]);
        t.detach(b);
        assert_eq!(t.children(r).count(), 2);
        assert_eq!(t.node(c).prev_sibling(), Some(a));
    }

    #[test]
    fn clones_a_subtree_detached_and_in_order() {
        let mut t = Tree::new();
        let r = t.root();
        let p = text(&mut t, "p");
        let a = text(&mut t, "a");
        let b = text(&mut t, "b");
        t.append(r, p);
        t.append(p, a);
        t.append(p, b);
        let copy = t.clone_subtree(p);
        assert_eq!(t.node(copy).parent(), None);
        let names: Vec<_> = t
            .descendants(copy)
            .map(|n| t.node(n).text().unwrap().to_string())
            .collect();
        assert_eq!(names, ["p", "a", "b"]);
        assert!(
            t.descendants(copy)
                .all(|n| n == copy || !t.descendants(p).any(|m| m == n))
        );
        assert_eq!(t.children(r).count(), 1);
    }

    #[test]
    fn removed_ids_go_stale_even_when_the_slot_is_reused() {
        let mut t = Tree::new();
        let r = t.root();
        let a = text(&mut t, "a");
        t.append(r, a);
        t.remove(a);
        assert!(t.get(a).is_none());
        let b = text(&mut t, "b");
        assert_eq!(a.index(), b.index());
        assert!(t.get(a).is_none());
        assert_eq!(t.node(b).text(), Some("b"));
        assert_eq!(t.len(), 2);
        assert_ne!(a.to_bits(), b.to_bits(), "the bits tell a reused slot apart");
        assert_eq!(NodeId::from_bits(b.to_bits()), Some(b));
        assert_eq!(NodeId::from_bits(a.to_bits()), Some(a));
        assert!(t.get(NodeId::from_bits(a.to_bits()).unwrap()).is_none());
        assert_ne!(r.to_bits(), 0);
        assert_eq!(NodeId::from_bits(0), None);
        assert_eq!(NodeId::from_bits(12), None, "no generation");
    }

    #[test]
    fn a_trees_ids_name_nothing_in_another() {
        let build = || {
            let mut t = Tree::new();
            let r = t.root();
            let a = text(&mut t, "a");
            t.append(r, a);
            (t, a)
        };
        let ((one, a), (mut two, b)) = (build(), build());
        assert_eq!(a.index(), b.index());
        assert!(one.get(b).is_none() && two.get(a).is_none());
        assert!(two.get(one.root()).is_none());
        // Though each has the same number in its own, and once its place is used again, another.
        assert_eq!(one.number(a), two.number(b));
        two.remove(b);
        let c = text(&mut two, "c");
        assert_eq!((c.index(), one.get(c).is_none()), (a.index(), true));
        assert_ne!(two.number(b), two.number(c));
        // Unless a test asks for two that compare.
        let ((one, a), (two, b)) = numbered_alike(|| (build(), build()));
        assert_eq!((a, one.root()), (b, two.root()));
        assert_ne!(build().1, a);
        // A copy of a tree has the same nodes.
        assert_eq!(one.clone().node(a).text(), Some("a"));
    }

    #[test]
    fn generations_of_trees_are_far_apart() {
        assert_eq!(generation_of(0).get(), 1);
        for trees in [10_u32, 1000, 100_000] {
            let mut starts: Vec<u32> = (0..trees).map(|n| generation_of(n).get()).collect();
            starts.sort_unstable();
            let least = starts.windows(2).map(|w| w[1] - w[0]).min().unwrap();
            assert!(least > (1 << 31) / trees / 3, "{trees} trees, {least} apart");
        }
    }

    #[test]
    fn the_last_generation_goes_on_at_the_first() {
        let mut t = Tree::new();
        t.first = NonZeroU32::new(LAST_GENERATION).unwrap();
        let a = text(&mut t, "a");
        assert_eq!(a.to_bits() >> 63, 0);
        t.remove(a);
        let b = text(&mut t, "b");
        assert_eq!((b.index(), b.generation.get()), (a.index(), 1));
        assert_ne!(t.number(b), t.number(a));
    }

    #[test]
    fn descendants_in_document_order() {
        let mut t = Tree::new();
        let r = t.root();
        let ids: Vec<_> = (0..4).map(|i| text(&mut t, &i.to_string())).collect();
        t.append(r, ids[0]);
        t.append(ids[0], ids[1]);
        t.append(ids[0], ids[2]);
        t.append(r, ids[3]);
        let order: Vec<_> = t.descendants(r).skip(1).collect();
        assert_eq!(order, ids);
        assert_eq!(t.descendants(ids[0]).count(), 3);
        assert_eq!(t.ancestors(ids[2]).collect::<Vec<_>>(), [ids[0], r]);
    }

    #[test]
    fn generated_boxes_are_rendered_but_never_children() {
        let mut t = Tree::new();
        let r = t.root();
        let [owner, child, before, inner, after] = ["o", "c", "b", "i", "a"].map(|s| text(&mut t, s));
        t.append(r, owner);
        t.append(owner, child);
        t.set_generated(owner, 0, before);
        t.append(before, inner);
        t.set_generated(owner, 1, after);
        assert_eq!(t.children(owner).collect::<Vec<_>>(), [child]);
        assert_eq!(t.rendered(owner).collect::<Vec<_>>(), [before, child, after]);
        let walked: Vec<_> = std::iter::successors(Some(before), |&n| t.next_rendered(n)).collect();
        assert_eq!(walked, [before, child, after]);
        assert_eq!(t.descendants(r).skip(1).collect::<Vec<_>>(), [owner, child]);
        assert_eq!(t.descendants(before).collect::<Vec<_>>(), [before, inner]);
        assert!(t.is_generated(before) && !t.is_generated(inner) && !t.is_generated(child));
        assert_eq!(t.outside_generated(inner), owner);
        assert_eq!(t.outside_generated(child), child);
        // Taking one away leaves the children as they were.
        t.remove(after);
        assert_eq!(t.rendered(owner).collect::<Vec<_>>(), [before, child]);
        assert_eq!(t.children(owner).collect::<Vec<_>>(), [child]);
        // Removing the element frees its generated boxes too.
        let live = t.len();
        t.remove(owner);
        assert_eq!(t.len(), live - 4);
        assert!(t.get(inner).is_none() && !t.has_generated());
    }
}
