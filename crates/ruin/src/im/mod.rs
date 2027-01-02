//! Immediate mode for Ruin: build the UI from Rust code every frame, as with Dear ImGui, and get a styled HTML
//! page out of it.
//!
//! ```
//! use ruin::document::{Document, Viewport};
//! use ruin::im::Context;
//!
//! // No markup needed: the UI is the whole page.
//! let mut doc = Document::new();
//! let mut im = Context::new(&mut doc);
//! let (mut volume, mut vsync, mut clicks) = (0.5, true, 0);
//! // Each frame: the host passes input to `doc.input`, then builds.
//! im.frame(&mut doc, |ui| {
//!     ui.window("Settings", |ui| {
//!         ui.text(format_args!("clicked {clicks} times"));
//!         if ui.button("Click").clicked() {
//!             clicks += 1;
//!         }
//!         ui.checkbox("Vsync", &mut vsync);
//!         ui.slider("Volume", &mut volume, 0.0..=1.0);
//!     });
//! });
//! doc.update(Viewport { width: 800.0, height: 600.0, auto_height: false });
//! ```
//!
//! There's no retained widget tree to keep in step with: a [`Context`] keeps one element per widget and only
//! changes what changed since the last frame, so the page's own incremental pipeline does the rest. A frame that
//! builds the same UI changes nothing, and the next update is [`ruin::document::Damage::None`]; a label that
//! changes is a text edit (repainted, not laid out again).
//!
//! # Ids
//!
//! A widget is matched to last frame's by an id, as in Dear ImGui: a button, a checkbox, a window and the
//! others with a label take theirs from the label and the container they're in (`"Save##2"` shows "Save" and is
//! told apart from another "Save"; `"Retry###retry"` takes its id from what follows `###` only, so its label can
//! change). Text, separators, progress bars and the other widgets without a label count by kind in their
//! container. [`Ui::id`] sets the next widget's id, and [`Ui::scope`] the ids of everything built inside it: give
//! each row of a list a scope keyed by the item, so a row's state follows its item when the list is reordered.
//! Two widgets with the same id in one container are reported with [`Context::problems`], at the line that
//! built the second.
//!
//! # Styles
//!
//! Every widget is one of [`ruin::components`]' components, a plain element with an `ru-` class (`ru-button`,
//! `ru-window`, `ru-slider`...), styled by their default theme ([`THEME`]), which the page restyles with CSS: one
//! more class or an id outranks it (`#ui .ru-button`), and the colors are custom properties on the container
//! (`--ru-accent` and the rest). The same markup written by hand or by another builder looks the same.
//! [`Ui::class`] puts classes of the page's own on the next widget.

use std::fmt::{Display, Write as _};
use std::hash::Hasher as _;
use std::panic::Location;

use crate::components::{Parts, PopupSide, TreeRow};
use crate::document::{
    AnimationEvent, CodeSite, Document, EditError, ElementState, Event, EventCursor, EventKind, FocusFrom, Key,
    Modifiers, NodeId, Rect, Template, TextInputHints, Translate, User,
};
use crate::hash::{FastHasher, FastMap, Packed, SlimMap};

mod basic;
mod captions;
mod classes;
mod color;
mod dock;
mod dock_side;
mod elements;
mod fields;
mod inspect;
mod kinds;
mod layout;
mod lists;
mod log;
mod menus;
mod modal;
mod prop_list;
#[doc(hidden)]
pub use prop_list::{ListEdit, prop_list_edits};
mod props;
mod spin;
#[cfg(test)]
mod spin_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_captions;
#[cfg(test)]
mod tests_dock;
#[cfg(test)]
mod tests_dock_hide;
#[cfg(test)]
mod tests_elements;
#[cfg(test)]
mod tests_keys;
#[cfg(test)]
mod tests_lists;
#[cfg(test)]
mod tests_menus;
#[cfg(test)]
mod tests_modal;
#[cfg(test)]
mod tests_props;
#[cfg(test)]
mod tests_toasts;
#[cfg(test)]
mod tests_tools;
mod toasts;
mod tree;

pub use crate::components::dock::{CloseScope, Dock, DockLayout, DropZone, PanelOptions, Side, TabAction};
pub use crate::components::{
    Caption, CaptionId, CaptionSize, Captions, Column, DragSpec, Flavor, Level, PropsView, SEARCH_FROM, Sort, SpinSpec,
    Toast, ToastId, Toasts, set_flavor,
};
use classes::ClassSets;
pub use dock::DockApp;
use elements::Styles;
#[doc(hidden)]
pub use elements::element_tag;
pub use inspect::{Inspect, InspectList, InspectOptions};
use kinds::{KINDS, Kind, component_of, kind_name};
pub use props::{Prop, PropResponse};
pub use ruin_macros::Inspect;
pub use tree::TreeNode;

/// The default theme: dark, with rounded corners and quick hover transitions. [`Context::mount`] adds it to the
/// page as the style sheet named [`ruin::components::THEME_NAME`]; replace it with [`Document::set_stylesheet`]
/// under that name.
pub use crate::components::THEME;

/// What a widget's part a node is, for the input that lands on it.
const WHOLE: u8 = 0;
const HANDLE: u8 = 1;
/// A property's divider: a drag of it is its grid's, not the row's.
const DIVIDER: u8 = 2;

/// What input did to a widget since the last frame.
#[derive(Clone, Copy, Debug, Default)]
struct Input {
    clicks: u16,
    /// Where a press on its handle went down.
    press: Option<(f32, f32)>,
    /// Where the pointer last was while dragging what it pressed.
    drag: Option<(f32, f32)>,
    released: bool,
    edited: bool,
    submitted: bool,
    /// Where a secondary press asked for a context menu.
    context: Option<(f32, f32)>,
    /// The focus came to it.
    focused: bool,
}

/// One widget: its element and its parts, its place among its container's widgets, and what it last showed.
#[derive(Debug)]
struct Slot {
    id: u64,
    kind: Kind,
    node: NodeId,
    label: Option<NodeId>,
    body: Option<NodeId>,
    value: Option<NodeId>,
    fill: Option<NodeId>,
    rail: Option<NodeId>,
    handle: Option<NodeId>,
    icon: Option<NodeId>,
    /// The container it's in (a slot's index), and its place among the container's widgets last frame.
    parent: u32,
    index: u32,
    /// The last frame it was built in.
    seen: u64,
    /// The widgets in it last frame, in order (a container's).
    children: Kids,
    /// The page's classes on it, from [`Ui::class`]: their entry in [`ClassSets`], or [`NO_CLASSES`].
    classes: u32,
    /// What it last showed, to change only what changes: a checkbox's state, a slider's place, a grid's columns.
    shown: f32,
    /// A hash of the markup or points it last showed.
    shown_hash: u64,
    /// Whether a press on its handle is held.
    held: bool,
    /// Where it is in its tree view, as the keys see it (a tree item's).
    row: TreeRow,
    input: Input,
    /// The code site last recorded on its element from a caller's location, to record it again only when the
    /// widget is built from another place.
    at: Option<&'static Location<'static>>,
    /// The keyboard hints a text field was last given, from [`Ui::input_hints`]: set again only when they change.
    hints: Option<TextInputHints>,
}

/// What a widget's container is building.
struct Open {
    slot: u32,
    /// The next of last frame's widgets not yet matched or passed, in the same units as `Slot::index`.
    cursor: u32,
    /// The element of the widget placed last: the next goes after it.
    last: Option<NodeId>,
    /// How many children still match. The new order of the rest is in `next`.
    prefix: u32,
    next: Kids,
    /// What ids in it are made from.
    seed: u64,
    /// How many of each kind without a label it has had: their ids.
    ordinals: [u16; KINDS],
}

impl Open {
    /// A container past the room in place takes memory let go of before making its own.
    fn push(&mut self, s: u32, pool: &mut Vec<Vec<u32>>) {
        if let Kids::In(n, items) = &self.next
            && usize::from(*n) == items.len()
            && let Some(mut v) = pool.pop()
        {
            v.extend_from_slice(items);
            self.next = Kids::Many(v);
        }
        self.next.push(s);
    }

    /// The insertion point, needed only when a widget is new or moves.
    fn before(&self, doc: &Document, body: NodeId) -> Option<NodeId> {
        match self.last {
            Some(l) => doc.tree().node(l).next_sibling(),
            None => doc.tree().node(body).first_child(),
        }
    }
}

/// State kept for an id between frames, while its widget isn't built too: whether a collapsing section is open,
/// where a window is.
#[derive(Clone, Copy, Debug, Default)]
struct Stored {
    open: bool,
    pos: (f32, f32),
    /// Where a window's drag went down, and where the window was then.
    grab: Option<((f32, f32), (f32, f32))>,
    /// The id of what in it is open or chosen: a menu bar's open menu.
    pick: u64,
    /// The element that opened a context menu.
    back: Option<NodeId>,
    /// A drag field's value when its drag went down, whether the drag has moved past [`DRAG_THRESHOLD`], and
    /// whether (and since which frame) it's being typed in.
    ///
    /// [`DRAG_THRESHOLD`]: ruin::components::DRAG_THRESHOLD
    value: f64,
    moved: bool,
    editing: bool,
    since: u64,
    /// A color picker's hue, saturation and value, kept where its color has none of its own (a gray's hue).
    hsv: [f32; 3],
    /// A floating dock window's place and size as its style last set them.
    rect: [f32; 4],
}

/// A split being built: its slot, its first pane's once built, which way it splits and the first pane's share.
#[derive(Clone, Copy, Debug)]
struct SplitAt {
    slot: u32,
    first: Option<u32>,
    vertical: bool,
    fraction: f32,
}

/// A navigation key that went down this frame, and the widget it went to (the one the focus was in).
#[derive(Clone, Copy, Debug)]
struct KeyPress {
    slot: Option<u32>,
    key: Key,
    /// Shift was held: Shift and an arrow key extends a list's selection.
    shift: bool,
    user: User,
}

/// Something wrong in how the UI was built, at the line that did it.
#[derive(Clone, Debug)]
pub struct Problem {
    pub message: String,
    pub location: &'static Location<'static>,
}

impl Display for Problem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.location, self.message)
    }
}

/// Whether a row, an option or a tool is the one chosen: `Selected::when(i == current)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Selected {
    No,
    Yes,
}

ruin_css::when!(Selected: Yes else No);

/// What a widget did this frame.
#[derive(Clone, Copy, Debug)]
pub struct Response {
    node: NodeId,
    clicked: bool,
    changed: bool,
    hovered: bool,
    held: bool,
    submitted: bool,
}

impl Response {
    /// The response of the widget whose element is `node`, with no input but the pointer's: the C API keeps the node
    /// alone.
    #[doc(hidden)]
    pub fn of_node(doc: &Document, node: NodeId) -> Self {
        Self {
            node,
            clicked: false,
            changed: false,
            hovered: hovers(doc, node),
            held: false,
            submitted: false,
        }
    }

    /// The widget's element: style it, scroll to it, or read its place with
    /// [`Document::drawn_rect`].
    pub fn node(&self) -> NodeId {
        self.node
    }

    /// It was activated: clicked, or Enter, Space or a gamepad's button on it.
    pub fn clicked(&self) -> bool {
        self.clicked
    }

    /// The value it edits changed, from input.
    pub fn changed(&self) -> bool {
        self.changed
    }

    /// A pointer is over it.
    pub fn hovered(&self) -> bool {
        self.hovered
    }

    /// A press on it is held: a slider being dragged.
    pub fn held(&self) -> bool {
        self.held
    }

    /// Enter in its text field.
    pub fn submitted(&self) -> bool {
        self.submitted
    }
}

/// Whether element `node` is under a pointer.
fn hovers(doc: &Document, node: NodeId) -> bool {
    let node = doc.tree().get(node);
    node.is_some_and(|n| n.state.contains(ElementState::HOVER))
}

/// The slot of the container the context is mounted on.
const ROOT: u32 = 0;
const ROOT_SEED: u64 = 0x5e1d_0f1a_17e5_3a11;

/// An immediate-mode UI mounted on an element of a page: [`Context::frame`] builds it.
pub struct Context {
    /// Each kind's template, parsed the first time a widget of the kind is built.
    templates: [Option<(Template, Parts)>; KINDS],
    slots: Vec<Slot>,
    free: Vec<u32>,
    by_id: FastMap<u64, u32>,
    /// Each widget's element and handle, and which they are.
    by_node: SlimMap<NodeId, (u32, u8)>,
    stack: Vec<Open>,
    /// The memory of lists of widgets let go of, for a container that outgrows the room [`Kids`] has in place.
    pool: Vec<Vec<u32>>,
    frame: u64,
    events: Vec<Event>,
    /// The page's animation events taken at the start of the frame.
    animations: Vec<AnimationEvent>,
    /// Where the context got to in the document's events.
    cursor: EventCursor,
    /// The slots input landed on, to clear for the next frame.
    touched: Vec<u32>,
    state: SlimMap<u64, Stored>,
    spin_controls: SlimMap<NodeId, spin::State>,
    windows: u32,
    /// The modal windows that are open, in the order they opened.
    modals: Vec<NodeId>,
    /// A popup is open in what's being built: Escape closes it, and not the modal window it's in.
    popup_open: bool,
    problems: Vec<Problem>,
    scratch: String,
    class_sets: ClassSets,
    pending_classes: String,
    styles: Styles,
    /// The tag of the [`Kind::Element`] placed next.
    pending_tag: String,
    pending_id: Option<u64>,
    pending_open: bool,
    pending_at: Option<(f32, f32)>,
    /// The next widget's code site, from [`Ui::site`], instead of its caller's.
    pending_site: Option<CodeSite>,
    /// The next text field's keyboard hints, from [`Ui::input_hints`].
    pending_hints: Option<TextInputHints>,
    /// While a widget builds parts of its own in closures, where its method was called: the place its parts
    /// say they were built ([`Ui::parts`]).
    outer: Option<&'static Location<'static>>,
    /// Widgets record no code site but the one [`Ui::site`] gives ([`Ui::sites_unknown`]).
    sites_unknown: bool,
    /// Where each press this frame went down: what a popup checks to close when one lands outside it.
    presses: Vec<NodeId>,
    /// The navigation keys that went down this frame, in order.
    keys: Vec<KeyPress>,
    menu_events: Vec<(Event, Option<u32>)>,
    menu_nav: crate::components::menu::Navigation,
    menu_hover: bool,
    /// Escape went down this frame: open popups close.
    escape: bool,
    /// The user whose input came last: the one a widget moves the focus of.
    user: User,
    /// A menu's item or a picker's option was chosen: the popups it's in close as they end.
    closing: bool,
    /// How many popups (menus, pickers, context menus) are being built inside one another.
    popups: u32,
    /// How deep the tree item being built is in its tree view.
    tree_depth: u16,
    /// The id of a tree item the keys moved to last frame: it reports a click, so the selection follows.
    pending_select: Option<u64>,
    /// The text typed into each picker's search box, by its id.
    filters: SlimMap<u64, String>,
    /// How long the toasts have left, by the id of what shows them.
    toasts: SlimMap<u64, crate::components::ToastClock>,
    /// What's kept of the captions, by the id of what shows them.
    captions: SlimMap<u64, crate::components::CaptionsDrawn>,
    /// The next widget's icon, from [`Ui::icon`].
    pending_icon: String,
    /// The menu bars and menus being built, innermost last, by id, and whether each is a bar: whose open menu a
    /// menu is.
    menu_owners: Vec<(u64, bool)>,
    /// Where this frame's popups were placed, so the next ones open beside them.
    placed: Vec<Rect>,
    /// The splits being built, innermost last.
    splits: Vec<SplitAt>,
    /// The stacks of the docks being built, outermost first.
    dock_stacks: Vec<crate::components::dock::StackAt>,
    /// A dock stack's tabs' elements, kept for the next.
    dock_tabs: Vec<NodeId>,
    /// The property grids being built, and what input did to one.
    props: props::Props,
}

impl Context {
    /// An immediate-mode UI that is the whole page: mounted on `doc`'s `<body>` (made if there isn't one), which
    /// the theme then fills the view with, in its colors. Made for a [`Document::new`], with no markup at all:
    ///
    /// ```
    /// use ruin::document::Document;
    /// use ruin::im::Context;
    ///
    /// let mut doc = Document::new();
    /// let mut im = Context::new(&mut doc);
    /// im.frame(&mut doc, |ui| {
    ///     ui.window("Hello", |ui| ui.text("Nothing to set up."));
    /// });
    /// ```
    pub fn new(doc: &mut Document) -> Context {
        let body = crate::components::body(doc);
        Context::mount(doc, body).expect("the body is an element, and the built-in components parse")
    }

    /// Mounts an immediate-mode UI on element `root`: its children are the context's from now on (any it has
    /// are removed). Adds [`THEME`] to the page and turns its event log on ([`Document::set_event_log`]): the
    /// context reads each frame's [`Document::events`], as any other front end on the page does too.
    pub fn mount(doc: &mut Document, root: NodeId) -> Result<Context, EditError> {
        if doc.tree().element(root).is_none() {
            return Err(EditError::Stale);
        }
        let kids: Vec<NodeId> = doc.tree().children(root).collect();
        for k in kids {
            doc.remove(k)?;
        }
        doc.set_class(root, crate::components::ROOT_CLASS, true);
        doc.set_built_in_stylesheet(crate::components::THEME_NAME, THEME);
        doc.set_event_log(true);
        let root_slot = Slot {
            id: ROOT_SEED,
            kind: Kind::Root,
            node: root,
            label: None,
            body: Some(root),
            value: None,
            fill: None,
            rail: None,
            handle: None,
            icon: None,
            parent: ROOT,
            index: 0,
            seen: 0,
            children: Kids::Empty,
            classes: NO_CLASSES,
            shown: f32::NAN,
            shown_hash: 0,
            held: false,
            row: TreeRow::default(),
            input: Input::default(),
            at: None,
            hints: None,
        };
        Ok(Context {
            templates: [None; KINDS],
            slots: vec![root_slot],
            free: Vec::new(),
            by_id: FastMap::default(),
            by_node: SlimMap::default(),
            stack: Vec::new(),
            pool: Vec::new(),
            frame: 0,
            events: Vec::new(),
            animations: Vec::new(),
            cursor: EventCursor::default(),
            touched: Vec::new(),
            state: SlimMap::default(),
            spin_controls: SlimMap::default(),
            windows: 0,
            modals: Vec::new(),
            popup_open: false,
            problems: Vec::new(),
            scratch: String::new(),
            dock_stacks: Vec::new(),
            dock_tabs: Vec::new(),
            class_sets: ClassSets::default(),
            pending_classes: String::new(),
            styles: Styles::default(),
            pending_tag: String::new(),
            pending_id: None,
            pending_open: false,
            pending_at: None,
            pending_site: None,
            pending_hints: None,
            outer: None,
            sites_unknown: false,
            presses: Vec::new(),
            keys: Vec::new(),
            menu_events: Vec::new(),
            menu_nav: crate::components::menu::Navigation::default(),
            menu_hover: true,
            escape: false,
            user: User::FIRST,
            closing: false,
            popups: 0,
            tree_depth: 0,
            pending_select: None,
            filters: SlimMap::default(),
            toasts: SlimMap::default(),
            captions: SlimMap::default(),
            pending_icon: String::new(),
            menu_owners: Vec::new(),
            placed: Vec::new(),
            splits: Vec::new(),
            props: props::Props::default(),
        })
    }

    /// Builds a frame of the UI: `build` calls a widget for each that's shown, in order, and the page is changed
    /// to match. Input passed to the document since the last frame is what the widgets' [`Response`]s report.
    /// Update the document after.
    pub fn frame<R>(&mut self, doc: &mut Document, build: impl FnOnce(&mut Ui<'_>) -> R) -> R {
        self.frame += 1;
        self.problems.clear();
        self.placed.clear();
        self.menu_nav.open_pickers(doc);
        self.take_input(doc);
        self.menu_nav.begin(doc);
        self.menu_keys(doc);
        self.open(ROOT);
        let mut ui = Ui { cx: self, doc };
        let r = build(&mut ui);
        ui.cx.close(ui.doc);
        r
    }

    /// Where the page's keyframe animations got to in the updates before this frame (see
    /// [`Document::animation_events`]), which the context reads at the start of each frame, since it keeps the
    /// document's event log on.
    pub fn animation_events(&self) -> &[AnimationEvent] {
        &self.animations
    }

    /// What was wrong in how the last frame was built.
    pub fn problems(&self) -> &[Problem] {
        &self.problems
    }

    /// How many widgets the UI has.
    pub fn len(&self) -> usize {
        self.slots.len() - 1 - self.free.len()
    }

    /// Whether the UI has no widgets.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Takes the input logged since the last frame to the widgets it landed on.
    fn take_input(&mut self, doc: &mut Document) {
        for s in self.touched.drain(..) {
            if let Some(slot) = self.slots.get_mut(s as usize) {
                slot.input = Input::default();
            }
        }
        self.animations.clear();
        self.presses.clear();
        self.keys.clear();
        self.menu_events.clear();
        self.escape = false;
        self.props.begin();
        // Each event is read once, however many frames run before the next update.
        if self.cursor.new_frame(doc) {
            self.animations.extend_from_slice(doc.animation_events());
        }
        self.events.extend_from_slice(self.cursor.read(doc));
        for e in self.events.drain(..) {
            if matches!(
                e.kind,
                EventKind::Press { .. } | EventKind::ContextMenu { .. } | EventKind::Focused
            ) {
                self.menu_nav.cancel(e.user);
            }
            match e.kind {
                EventKind::Press { .. } | EventKind::ContextMenu { .. } => {
                    self.presses.push(e.node);
                    self.user = e.user;
                }
                EventKind::Key { key, .. } => {
                    self.escape |= key == Key::Escape;
                    self.user = e.user;
                }
                EventKind::Activated => self.user = e.user,
                _ => {}
            }
            let mut at = Some(e.node);
            let found = loop {
                let Some(n) = at else { break None };
                if let Some(&hit) = self.by_node.get(&n) {
                    break Some(hit);
                }
                at = doc.tree().get(n).and_then(|n| n.parent());
            };
            if matches!(
                e.kind,
                EventKind::Key { .. }
                    | EventKind::Text { .. }
                    | EventKind::Press { .. }
                    | EventKind::ContextMenu { .. }
            ) {
                self.menu_events.push((e.clone(), found.map(|(s, _)| s)));
            }
            if let Some((s, _)) = found {
                let slot = &self.slots[s as usize];
                if slot.kind == Kind::Spin
                    && let Some(state) = self.spin_controls.get_mut(&slot.node)
                {
                    state.pending.push(e.clone());
                }
            }
            if let EventKind::Key { key, shift } = e.kind {
                self.keys.push(KeyPress {
                    slot: found.map(|(s, _)| s),
                    key,
                    shift,
                    user: e.user,
                });
                continue;
            }
            let Some((s, part)) = found else { continue };
            if part == DIVIDER {
                self.props.divider(s, &e);
                continue;
            }
            let slot = &mut self.slots[s as usize];
            let i = &mut slot.input;
            match e.kind {
                EventKind::Activated => i.clicks += 1,
                EventKind::Edited => i.edited = true,
                EventKind::Submitted => i.submitted = true,
                EventKind::Focused => i.focused = true,
                EventKind::ContextMenu { x, y, .. } => i.context = Some((x, y)),
                EventKind::Press { x, y } if part == HANDLE => {
                    slot.held = true;
                    i.press = Some((x, y));
                }
                EventKind::Drag { x, y } if slot.held => i.drag = Some((x, y)),
                EventKind::Release if slot.held => {
                    slot.held = false;
                    i.released = true;
                }
                _ => continue,
            }
            self.touched.push(s);
        }
    }

    fn open(&mut self, slot: u32) {
        self.stack.push(Open {
            slot,
            cursor: 0,
            last: None,
            prefix: 0,
            next: Kids::Empty,
            seed: self.slots[slot as usize].id,
            ordinals: [0; KINDS],
        });
    }

    /// Ends the container being built: last frame's widgets in it that weren't built this frame are removed.
    fn close(&mut self, doc: &mut Document) {
        let mut o = self.stack.pop().expect("a container is open");
        let prefix = o.prefix as usize;
        let children = &mut self.slots[o.slot as usize].children;
        if o.next.is_empty() && prefix == children.len() {
            return;
        }
        let mut old = std::mem::take(children);
        for &s in &old[prefix..] {
            if self.slots[s as usize].seen != self.frame {
                self.forget(doc, s, true);
            }
        }
        for (i, &s) in o.next.iter().enumerate() {
            self.slots[s as usize].index = (prefix + i) as u32;
        }
        // A clipped list often adds or drops just one row before its final spacer. Keep the
        // matching rows and the allocation they are already in.
        if prefix != 0
            && let (Kids::In(..), Kids::Many(tail)) = (&old, &mut o.next)
        {
            // A previously short list grew a long tail. The tail already has storage.
            tail.extend_from_slice(&old[..prefix]);
            tail.rotate_right(prefix);
            self.slots[o.slot as usize].children = o.next;
        } else if prefix != 0 {
            match &mut old {
                Kids::Many(v) => v.truncate(prefix),
                Kids::In(n, _) => *n = prefix as u8,
                Kids::Empty => unreachable!("a child matched"),
            }
            old.extend(o.next.iter().copied());
            self.slots[o.slot as usize].children = old;
            self.keep(o.next);
        } else {
            self.slots[o.slot as usize].children = o.next;
            self.keep(old);
        }
    }

    /// Keeps the memory of list `kids`, if it has any, to use again.
    fn keep(&mut self, kids: Kids) {
        if let Kids::Many(mut v) = kids {
            v.clear();
            self.pool.push(v);
        }
    }

    /// Removes widget `s` and the ones in it (and its element, when `remove`).
    fn forget(&mut self, doc: &mut Document, s: u32, remove: bool) {
        let slot = &mut self.slots[s as usize];
        let node = slot.node;
        let handle = slot.handle;
        let divider = slot.rail.filter(|_| slot.kind.is_prop());
        let id = slot.id;
        if slot.kind == Kind::Spin {
            self.spin_controls.remove(&node);
        }
        let children = std::mem::take(&mut slot.children);
        slot.kind = Kind::Root;
        slot.seen = 0;
        slot.held = false;
        let classes = std::mem::replace(&mut slot.classes, NO_CLASSES);
        self.class_sets.release(classes);
        self.styles.forget(s);
        if remove {
            self.close_modals_in(doc, node);
            _ = doc.remove(node);
        }
        self.by_node.remove(&node);
        for n in [handle, divider].into_iter().flatten() {
            self.by_node.remove(&n);
        }
        if self.by_id.get(&id) == Some(&s) {
            self.by_id.remove(&id);
        }
        for &c in &children {
            self.forget(doc, c, false);
        }
        self.keep(children);
        self.free.push(s);
    }

    /// The next widget's id in the container being built: from `label`, or its count of its kind without one.
    fn make_id(&mut self, kind: Kind, label: Option<&str>) -> u64 {
        let o = self.stack.last_mut().expect("a container is open");
        let key = match (self.pending_id.take(), label) {
            (Some(id), _) => id,
            (None, Some(l)) => hash_str(id_part(l)),
            (None, None) => {
                let n = &mut o.ordinals[kind as usize];
                *n = n.wrapping_add(1);
                u64::from(*n) | 1 << 40
            }
        };
        mix(mix(o.seed, kind as u64), key)
    }

    /// Puts the widget with `id` next in the container being built: last frame's, moved if it has to be, or a
    /// new one.
    fn place_child(&mut self, doc: &mut Document, kind: Kind, mut id: u64, at: &'static Location<'static>) -> u32 {
        let o = self.stack.last_mut().expect("a container is open");
        let parent = o.slot;
        let old = &self.slots[parent as usize].children;
        if o.next.is_empty()
            && let Some(&s) = old.get(o.cursor as usize)
            && self.slots[s as usize].id == id
            && self.slots[s as usize].kind == kind
        {
            o.cursor += 1;
            o.prefix = o.cursor;
            return s;
        }
        let mut tries = 0u64;
        let found = loop {
            match self.by_id.get(&id).copied() {
                Some(s) if self.slots[s as usize].parent == parent && self.slots[s as usize].kind == kind => {
                    if self.slots[s as usize].seen != self.frame {
                        break Some(s);
                    }
                    if tries == 0 {
                        self.problems.push(Problem {
                            message: format!(
                                "two {} widgets with the same id in one container: give one a `##` suffix, \
                                 `Ui::id` or a `Ui::scope`",
                                kind_name(kind)
                            ),
                            location: at,
                        });
                    }
                    tries += 1;
                    id = mix(id, tries);
                }
                _ => break None,
            }
        };
        let body = self.slots[parent as usize].body.expect("a container has a body");
        let s = match found {
            Some(s) => {
                let j = self.slots[s as usize].index;
                if j >= o.cursor {
                    // Last frame's widgets before it are passed: removed at the end, or moved here if they come.
                    o.cursor = j + 1;
                } else {
                    let node = self.slots[s as usize].node;
                    doc.move_node(node, body, o.before(doc, body))
                        .expect("ruin::im's elements stay in the page");
                }
                s
            }
            None => {
                let before = o.before(doc, body);
                let (template, paths) = match self.templates[kind as usize] {
                    Some(t) => t,
                    None => {
                        let c = component_of(kind).expect("a widget kind has a template");
                        let t = (doc.template(c.markup).expect("the built-in components parse"), c.parts);
                        self.templates[kind as usize] = Some(t);
                        t
                    }
                };
                let node = if kind == Kind::Element {
                    doc.create_element(body, before, &self.pending_tag, &[])
                } else {
                    doc.insert_template(body, before, &template)
                }
                .expect("ruin::im's elements stay in the page");
                if let Some(c) = component_of(kind) {
                    crate::components::say_own_words(doc, node, c);
                }
                let part = |p: Option<&[u8]>| p.map(|p| child_at(doc, node, p));
                let slot = Slot {
                    id,
                    kind,
                    node,
                    label: part(paths.label),
                    body: part(paths.body),
                    value: part(paths.value),
                    fill: part(paths.fill),
                    rail: part(paths.rail),
                    handle: part(paths.handle),
                    icon: part(paths.icon),
                    parent,
                    index: u32::MAX,
                    seen: 0,
                    children: Kids::Empty,
                    classes: NO_CLASSES,
                    shown: f32::NAN,
                    shown_hash: 0,
                    held: false,
                    row: TreeRow::default(),
                    input: Input::default(),
                    at: None,
                    hints: None,
                };
                let s = match self.free.pop() {
                    Some(s) => {
                        self.slots[s as usize] = slot;
                        s
                    }
                    None => {
                        self.slots.push(slot);
                        (self.slots.len() - 1) as u32
                    }
                };
                self.by_id.insert(id, s);
                self.by_node.insert(node, (s, WHOLE));
                if let Some(h) = self.slots[s as usize].handle {
                    self.by_node.insert(h, (s, HANDLE));
                }
                if let Some(d) = self.slots[s as usize].rail.filter(|_| kind.is_prop()) {
                    self.by_node.insert(d, (s, DIVIDER));
                }
                s
            }
        };
        o.push(s, &mut self.pool);
        s
    }

    fn place(&mut self, doc: &mut Document, kind: Kind, id: u64, at: &'static Location<'static>) -> u32 {
        let at = self.outer.unwrap_or(at);
        let s = self.place_child(doc, kind, id, at);
        let slot = &mut self.slots[s as usize];
        slot.seen = self.frame;
        self.stack.last_mut().expect("a container is open").last = Some(slot.node);
        // Where the code that builds it is, for the inspector: its caller's, or the place `Ui::site` gave.
        match self.pending_site.take() {
            Some(site) => {
                if doc.site(slot.node) != Some(&site) {
                    doc.set_site(slot.node, site);
                }
                slot.at = None;
            }
            None if self.sites_unknown => {
                if doc.site(slot.node).is_some() {
                    doc.clear_site(slot.node);
                }
                slot.at = None;
            }
            None => {
                if slot.at.is_none_or(|a| !std::ptr::eq(a, at)) {
                    doc.set_site(slot.node, CodeSite::from(at));
                    slot.at = Some(at);
                }
            }
        }
        // The page's classes from `Ui::class`, changed only when they change.
        let (node, old) = (slot.node, slot.classes);
        if self.class_sets.text(old) != self.pending_classes {
            let new = self.class_sets.take(&self.pending_classes);
            for c in self.class_sets.text(old).split_whitespace() {
                doc.set_class(node, c, false);
            }
            for c in self.class_sets.text(new).split_whitespace() {
                doc.set_class(node, c, true);
            }
            self.class_sets.release(old);
            self.slots[s as usize].classes = new;
        }
        self.pending_classes.clear();
        self.apply_style(doc, s);
        self.pending_at = None;
        self.pending_hints = None;
        // The icon from `Ui::icon`, shown with the class `with-icon`.
        if let Some(icon) = self.slots[s as usize].icon {
            let node = self.slots[s as usize].node;
            doc.set_class(node, "with-icon", !self.pending_icon.is_empty());
            crate::components::set_icon(doc, icon, &self.pending_icon);
        }
        self.pending_icon.clear();
        s
    }
}

/// The widgets in a container, in order: most hold a few, kept in place.
type Kids = Packed<u32, 6>;

/// A slot with no classes of the page's own.
const NO_CLASSES: u32 = u32::MAX;

/// The node at `path`, child indices down from `node`.
fn child_at(doc: &Document, node: NodeId, path: &[u8]) -> NodeId {
    let tree = doc.tree();
    path.iter().fold(node, |n, &i| {
        tree.children(n).nth(usize::from(i)).expect("a template has its parts")
    })
}

fn mix(a: u64, b: u64) -> u64 {
    let mut h = FastHasher::default();
    h.write_u64(a);
    h.write_u64(b);
    h.finish()
}

fn hash_str(s: &str) -> u64 {
    let mut h = FastHasher::default();
    h.write(s.as_bytes());
    h.write_u8(0xff);
    h.finish()
}

/// What of a label its id is made from: all of it, or what follows `###`.
fn id_part(label: &str) -> &str {
    label.find("###").map_or(label, |i| &label[i + 3..])
}

/// What of a label is shown: what's before `##`.
fn shown_part(label: &str) -> &str {
    label.find("##").map_or(label, |i| &label[..i])
}

/// Builds one frame of a [`Context`]'s UI: each call is a widget, put after the last.
pub struct Ui<'a> {
    cx: &'a mut Context,
    doc: &'a mut Document,
}

impl Ui<'_> {
    /// The page, for what the widgets don't do.
    pub fn document(&mut self) -> &mut Document {
        self.doc
    }

    /// Puts classes of the page's own (separated by spaces) on the next widget, as well as its `ru-` one.
    ///
    /// ```
    /// # let mut doc = ruin::Document::new();
    /// # let mut im = ruin::im::Context::new(&mut doc);
    /// # im.frame(&mut doc, |ui| {
    /// // In the page's CSS: .danger { background: #c4392b }
    /// ui.class("danger").button("Delete save");
    /// # });
    /// ```
    pub fn class(&mut self, classes: &str) -> &mut Self {
        if !self.cx.pending_classes.is_empty() {
            self.cx.pending_classes.push(' ');
        }
        self.cx.pending_classes.push_str(classes);
        self
    }

    /// Where the next window starts out, from its container's top-left (the page's, for a [`Context::new`]):
    /// used when it's first shown, and dragging moves it from there. Without it, windows start in a cascade.
    pub fn at(&mut self, x: f32, y: f32) -> &mut Self {
        self.cx.pending_at = Some((x, y));
        self
    }

    /// Sets where the code that builds the next widget is, for the inspector to show, instead of the place that
    /// called the widget's method: for wrappers and other languages (C's `RUIN_HERE`).
    pub fn site(&mut self, site: CodeSite) -> &mut Self {
        self.cx.pending_site = Some(site);
        self
    }

    /// Builds with `build`, its widgets recording no code site but what [`Ui::site`] gives: for bindings from
    /// other languages, whose calls all come through one place in Rust, which isn't where the app built them.
    /// The inspector shows a widget without a site as part of the nearest one around it that has one.
    pub fn sites_unknown<R>(&mut self, build: impl FnOnce(&mut Self) -> R) -> R {
        let before = std::mem::replace(&mut self.cx.sites_unknown, true);
        let r = build(self);
        self.cx.sites_unknown = before;
        r
    }

    /// Sets the next widget's id, instead of its label or its count.
    pub fn id(&mut self, key: impl std::hash::Hash) -> &mut Self {
        let mut h = FastHasher::default();
        key.hash(&mut h);
        self.cx.pending_id = Some(h.finish());
        self
    }

    /// Gives the next text field ([`Ui::input_text`], [`Ui::input_text_multiline`], [`Ui::search`]) the keyboard
    /// `hints` say: the keys Ruin's on-screen keyboard and a system keyboard show, its Enter key, capitalizing
    /// and correcting. A field built without them has the usual ones.
    pub fn input_hints(&mut self, hints: TextInputHints) -> &mut Self {
        self.cx.pending_hints = Some(hints);
        self
    }

    /// Gives text field `field` of widget `s` the hints [`Ui::input_hints`] gave it, if they changed since the
    /// last frame; without any, the attributes a fresh one has.
    fn apply_hints(&mut self, s: u32, field: NodeId, hints: Option<TextInputHints>) {
        let was = self.slot(s).hints;
        if was == hints {
            return;
        }
        self.cx.slots[s as usize].hints = hints;
        if let Some(h) = hints {
            self.doc.set_input_hints(field, h);
            return;
        }
        for name in ["inputmode", "enterkeyhint", "autocapitalize", "autocorrect"] {
            self.doc.set_attr(field, name, None);
        }
        // Its own type back, for one hints made a password or a number.
        let own = (self.slot(s).kind == Kind::Search).then_some("search");
        self.doc.set_attr(field, "type", own);
    }

    /// Makes the next collapsing section or tree node open the first time it's built.
    pub fn default_open(&mut self) -> &mut Self {
        self.cx.pending_open = true;
        self
    }

    /// Builds widgets with ids made from `key` too, and counted from the start: give each item of a list its
    /// own scope.
    ///
    /// ```
    /// # let mut doc = ruin::Document::new();
    /// # let mut im = ruin::im::Context::new(&mut doc);
    /// # let items = [(1, "Lamp"), (2, "Lamp")];
    /// # let mut dropped = None;
    /// # im.frame(&mut doc, |ui| {
    /// for (id, name) in items {
    ///     ui.scope(id, |ui| {
    ///         ui.row(|ui| {
    ///             ui.text(name);
    ///             if ui.button("Drop").clicked() {
    ///                 dropped = Some(id);
    ///             }
    ///         });
    ///     });
    /// }
    /// # });
    /// ```
    pub fn scope<R>(&mut self, key: impl std::hash::Hash, build: impl FnOnce(&mut Self) -> R) -> R {
        let mut h = FastHasher::default();
        key.hash(&mut h);
        let o = self.cx.stack.last_mut().expect("a container is open");
        let (seed, ordinals) = (o.seed, o.ordinals);
        o.seed = mix(seed, h.finish());
        o.ordinals = [0; KINDS];
        let r = build(self);
        let o = self.cx.stack.last_mut().expect("a container is open");
        o.seed = seed;
        o.ordinals = ordinals;
        r
    }

    /// Builds a widget's own parts with `build`, from closures and helpers that aren't `#[track_caller]`: each
    /// says it was built where the widget's method was called (the outermost such widget's, when they nest).
    #[track_caller]
    pub(crate) fn parts<R>(&mut self, build: impl FnOnce(&mut Self) -> R) -> R {
        let place = self.place();
        self.built_at(Some(place), build)
    }

    /// Where a widget says it was built when it's built by whoever called this.
    #[track_caller]
    fn place(&self) -> &'static Location<'static> {
        self.cx.outer.unwrap_or(Location::caller())
    }

    /// Runs `build`, whose widgets say they were built at `place`: `None` for where each one is.
    pub(crate) fn built_at<R>(
        &mut self,
        place: Option<&'static Location<'static>>,
        build: impl FnOnce(&mut Self) -> R,
    ) -> R {
        let outer = std::mem::replace(&mut self.cx.outer, place);
        let r = build(self);
        self.cx.outer = outer;
        r
    }

    /// Runs the app's own `build` inside a widget's [`Ui::parts`]: its widgets say where they were called.
    pub(crate) fn app_code<R>(&mut self, build: impl FnOnce(&mut Self) -> R) -> R {
        self.built_at(None, build)
    }

    #[track_caller]
    fn widget(&mut self, kind: Kind, label: Option<&str>) -> u32 {
        let id = self.cx.make_id(kind, label);
        self.cx.place(self.doc, kind, id, Location::caller())
    }

    fn slot(&self, s: u32) -> &Slot {
        &self.cx.slots[s as usize]
    }

    /// Sets widget `s`'s label to `text`: one left empty (`"##id"`) is hidden, with the class `nolabel`, so the
    /// control takes the row.
    fn set_label(&mut self, s: u32, text: &str) {
        let slot = self.slot(s);
        let (node, label) = (slot.node, slot.label);
        if let Some(n) = label {
            self.doc.set_text(n, text);
            self.doc.set_class(node, "nolabel", text.is_empty());
        }
    }

    /// The state kept for widget `s`'s id.
    fn stored(&mut self, s: u32) -> &mut Stored {
        let id = self.cx.slots[s as usize].id;
        self.cx.state.entry(id).or_default()
    }

    /// Focuses `node` now, even one shown this frame (the page styles it before it draws), and selects its text
    /// when `select`.
    fn focus_now(&mut self, node: NodeId, from: FocusFrom, select: bool) {
        let user = self.cx.user;
        if self.doc.focus(user, Some(node), from).changed() && select {
            self.doc.select_all(user);
        }
    }

    /// Whether a press this frame went down outside element `node` (and what's in it).
    fn pressed_outside(&self, node: NodeId) -> bool {
        self.cx.presses.iter().any(|&p| !self.contains(node, p))
    }

    /// Whether `node` is `ancestor` or inside it.
    fn contains(&self, ancestor: NodeId, node: NodeId) -> bool {
        let tree = self.doc.tree();
        let mut at = Some(node);
        while let Some(n) = at {
            if n == ancestor {
                return true;
            }
            at = tree.get(n).and_then(|n| n.parent());
        }
        false
    }

    /// Whether element `node` is under a pointer.
    fn hovered(&self, node: NodeId) -> bool {
        hovers(self.doc, node)
    }

    /// Places popup `popup` beside `anchor`, away from the popups placed before it this frame: see
    /// [`ruin::components::place_popup`].
    fn place_popup(&mut self, popup: NodeId, anchor: Rect, side: PopupSide, gap: f32) {
        let placed = crate::components::place_popup(self.doc, popup, anchor, side, gap, &self.cx.placed);
        self.cx.placed.extend(placed);
    }

    /// The modifier keys the last user to give input holds: Ctrl or Shift on a click that adds to a selection.
    pub fn modifiers(&self) -> Modifiers {
        self.doc.modifiers(self.cx.user)
    }

    /// Gives the next widget an icon (a tool's, a tree item's): a short text, a glyph of the page's font, or an
    /// inline `<svg>`'s markup, such as one of [`ruin::components::icons`].
    pub fn icon(&mut self, icon: &str) -> &mut Self {
        self.cx.pending_icon.clear();
        self.cx.pending_icon.push_str(icon);
        self
    }

    /// Sets a text node of widget `s` to `text` written out.
    fn set_shown(&mut self, node: Option<NodeId>, text: impl Display) {
        let Some(n) = node else { return };
        let mut buf = std::mem::take(&mut self.cx.scratch);
        buf.clear();
        _ = write!(buf, "{text}");
        self.doc.set_text(n, &buf);
        self.cx.scratch = buf;
    }

    /// Moves `node` right by `percent` of its width, painted alone: no style text, nothing restyled. (A fill
    /// starts a whole width left, in the theme.)
    fn set_shift(&mut self, node: Option<NodeId>, percent: f32) {
        let Some(n) = node else { return };
        self.doc.set_offset(n, Some(Translate::percent(percent, 0.0)));
    }

    fn response(&self, s: u32, clicked: bool, changed: bool) -> Response {
        let slot = self.slot(s);
        Response {
            node: slot.node,
            clicked,
            changed,
            hovered: self.hovered(slot.node),
            held: slot.held,
            submitted: slot.input.submitted,
        }
    }

    /// Shows `on` as widget `s`'s `class`, changing it only when it changes.
    fn show_flag(&mut self, s: u32, class: &str, on: bool) {
        let shown = if on { 1.0 } else { 0.0 };
        let slot = &mut self.cx.slots[s as usize];
        if slot.shown != shown {
            slot.shown = shown;
            let node = slot.node;
            self.doc.set_class(node, class, on);
        }
    }

    /// Builds the widgets in container `s` with `build`.
    fn inside<R>(&mut self, s: u32, build: impl FnOnce(&mut Self) -> R) -> R {
        self.cx.open(s);
        let r = build(self);
        self.cx.close(self.doc);
        r
    }
}
