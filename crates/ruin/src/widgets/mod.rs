//! Ruin's retained widgets: a tree of buttons, checkboxes, sliders, windows and lists built once, whose text,
//! state and structure follow values in Rust ([`Var`]s), and whose events bubble up the tree to handlers until one
//! says it handled them.
//!
//! The widgets are [`ruin::components`]' components, so they look like immediate mode's and like markup written by
//! hand with the same classes, styled by the same theme. What they show is kept by [`ruin::bind`](mod@ruin::bind)'s bindings: a
//! frame where nothing was written runs nothing, and a write changes only what read it.
//!
//! ```
//! use ruin::document::Document;
//! use ruin::widgets::Ui;
//!
//! // No markup needed: the UI is the whole page.
//! let mut doc = Document::new();
//! let mut ui = Ui::new(&mut doc);
//! let app = ui.root();
//!
//! let volume = ui.var(0.5f32);
//! let muted = ui.var(false);
//! let settings = ui.window(&mut doc, app, "Settings");
//! ui.slider(&mut doc, settings, "Volume", &volume, 0.0..=1.0);
//! ui.checkbox(&mut doc, settings, "Muted", &muted);
//! let v = volume.clone();
//! ui.text(&mut doc, settings, move || format!("{:.0}%", v.get() * 100.0));
//! let v = volume.clone();
//! ui.button(&mut doc, settings, "Reset", move |_| v.set(0.5));
//!
//! // Each frame, before the page's update: handles what the user did, then shows what changed.
//! ui.update(&mut doc);
//! ```
//!
//! The [`ui!`] macro writes the same tree as markup-like Rust, cloning the values each closure reads into it.
//!
//! # Structure
//!
//! [`Ui::show_if`] builds a part of the tree while a condition holds, and [`Ui::each`] builds a row for each item
//! of a list, keyed so that a reordered list moves its rows and keeps their state. What a part built (its
//! elements, bindings, handlers and parts of its own) goes when it does. Their content is put where they were
//! built, before an element of their own with the `hidden` attribute that marks the place.
//!
//! # Events
//!
//! [`Ui::on`] puts a handler on an element. An event goes to the element it happened to, then to each element up
//! from it to the element the UI is mounted on, and each handler there in the order they were put, until one
//! returns [`Reply::Handled`]. A button's click, a checkbox's toggle and a slider's drag are handlers like any
//! other, so a handler on an element around them sees what they didn't handle.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::fmt::Display;
use std::panic::Location;
use std::rc::Rc;

use crate::bind::{Binding, Bindings};
pub use crate::bind::{Var, bind};
use crate::components::{self as c, Component, Kit, Made, Parts};
#[doc(hidden)]
pub use crate::document::view3d as __view3d;
pub use crate::document::{CodeSite, Document, EditError, Event, EventKind, NodeId};
use crate::document::{EventCursor, FocusFrom, User};
pub use ruin_macros::css;
#[doc(hidden)]
pub use ruin_macros::scene as __scene;
#[doc(hidden)]
pub use ruin_macros::ui as __ui;

use blocks::{Block, Place, Scope};
use popups::Popups;

/// Builds a tree of widgets from markup-like Rust: `ui! { ui, doc, parent; [values] items }`.
///
/// `ui` is a `&mut Ui`, `doc` a `&mut Document` and `parent` the element to build into. `[values]` names the
/// [`Var`]s (or anything else cheap to clone) that closures read: each closure the macro writes gets clones of
/// those it uses. The items:
///
/// - Widgets, as [`Ui`]'s methods without the page and the parent, always written as calls:
///   `button("Save") => saved.set(true)`, `checkbox("Muted", muted)`, `slider("Volume", volume, 0.0..=1.0)`,
///   `field("Name", name)`, `progress(done.get())`, `radio("Easy", level, Level::Easy)`, `plot("Frame", times)`,
///   `label("Plain")`, `html("<b>markup</b>")`, `separator()`, `space()`. `text("{} points", score.get())` is
///   text that follows what it formats. Containers hold items in braces: `row() { .. }`, `group() { .. }`,
///   `grid() { .. }`, `window("Title") { .. }`,
///   `modal("Title", open) { .. }`, `collapse("More", open) { .. }`, `tree("Node", open) { .. }`.
/// - Tool widgets: `toggle("Snap", on)`, `drag("Speed", speed, DragSpec::default())`, `drag_int(..)`,
///   `vec2`/`vec3`/`vec4("Position", pos, spec)`, `combo("Mode", mode, names)`, `search("Find", text)`,
///   `color("Tint", tint)`, `color3(..)`, `list_box("Layer", layer, names)`, `list_box_multi("Tags", tags, names)`,
///   `tabs(names, current)`, `tool("Move", mode.get() == 0) => mode.set(0)`, `tool_separator()`,
///   `menu_item("Open", "Ctrl+O") => open()`, `menu_check("Grid", "", grid)`, and the containers `app()`,
///   `menu_bar()`, `menu("File")`, `toolbar()`, `panel("Title")`, `props()`, `props_with(view)`, `prop("Name")`,
///   `prop_or("Name", value, default)`, `prop_when("Name", on)`, `prop_wide()`, `prop_group("Name", open)` and
///   `status_bar()`; `props_bar(view)` searches a grid, `toasts(list)` shows a [`Toasts`], and
///   `captions(list)` a [`Captions`].
/// - `split_h(share) { pane() { .. } pane() { .. } }` and `split_v`, two panes side by side or one over the other;
///   `pane()` alone fills the room it's given. `tree_view(chosen) { tree_item(world.name, world.id, open) { .. } }`: a
///   row's second value is its key, what `chosen` holds when it's selected. A row with rows under it takes the
///   `Var<bool>` that opens it, and `tree_item(sun.name, sun.id)` is one without.
///   `prop_node("Body", open) { value() { .. } rows() { .. } }`, a property with rows of its own; `value`, what's
///   beside its name, can be left out. `prop_many("Mass", [a, b]) { mass => { drag("", mass, spec) } }` edits
///   several values as one, and `prop_list("Waves", waves, || 1) { wave => { .. } }` a `Var<Vec<T>>`, each item named
///   as its row builds it; items with rows of their own hold `value() { .. } rows() { .. }`. `dock(layout) { "Scene" => { .. } name => { label(name) } }` builds each
///   panel by its name, as a `match` does.
/// - `tooltip(of, "What it does")` and `context_menu(on) { .. }`, for something named with `@`.
///   `combo_enum("Mode", mode, &NAMES)`; `combo_with("Mode", shown) { option("Fast", chosen) => pick() }`.
///   `table(rows, vars, |row, column, out| .., |a, b, column| ..)` and `log(lines, |line, out| ..)`;
///   `table_with(rows, vars, |a, b, column| ..) { |row, column| if column == 0 { .. } }` builds widgets in its cells,
///   `row` a `Var` of the row's item ([`Ui::table_with`]). A `table` or an `option` that's given no values, `table { .. }`, is the plain element.
/// - After any widget's arguments, classes of the page's own: `button("Go", class = "big", class:busy = on.get())`
///   ([`Ui::class`]). A `tool` or a `tree_item` takes `icon = "+"`, a `field`, a `textarea` or a `search`
///   `hints = TextInputHints { .. }`, and a `dock` `hooks = DockHooks::new()..`. A property's row takes
///   `tip = "What it does"`, `enabled = cond` and `mixed = cond` ([`Prop`]).
/// - Plain elements: `div.card(id = "hp", title = name.get(), class:low = health.get() < 20) { .. }`. Classes
///   after dots and attributes given as string literals are written into the element's markup; other attributes
///   follow their expressions, and `class:name = on` keeps a class while `on` is true. `=> handler` after one
///   runs on activation. A tag that's also a widget's name (`button`, `label`, `progress`) is the element when
///   a class follows it: `button.line { .. }` is a plain `<button>`, `button("Go")` the widget.
/// - Text: a string literal is a text node.
/// - `if cond { .. }`: built while `cond` is true ([`Ui::show_if`]).
/// - `for item in items by key { .. }`: a row per item of a `Var<Vec<T>>`, keyed by `key` computed from `item` as
///   a `&T`; in the row, `item` is the row's `Var<T>` ([`Ui::each`]).
/// - `name @ item` names what an item made (its element, or a container's body) for the items after it.
/// - Components of the app's own: a function `fn card(ui: &mut Ui, doc: &mut Document, parent: NodeId, ..) ->
///   NodeId` that builds into `parent` (with `ui!` of its own, say) and returns what its children go into. It's
///   called by its path, `parts::card("Quests", gold)`, or by its bare name once it's listed after the values:
///   `[gold] use [card]`, which goes before a widget of that name. A value of the page's given to one is passed as
///   a clone. Children and `=> handler` follow it as they do an element.
/// - `on:event = handler` on a plain element runs the handler for each of those events that comes to it or up
///   to it from inside, and stops it there: `on:click`, `on:press`, `on:release`, `on:drag`, `on:key`,
///   `on:keyboard`, `on:text`, `on:focus`, `on:edit`, `on:submit`, `on:contextmenu`, `on:wheel` and the drag-and-drop events
///   (`on:dragstart`, `on:dragenter`, `on:dragleave`, `on:drop`, `on:dragend`). A name with a hyphen in it
///   is an event of the app's own, raised by [`Document::emit`]: `on:knob-change`. The handler is an expression,
///   or a closure given the page and the [`Event`], `|doc, e| ..` ([`Ui::on_event`]). `on:hover = |doc, over|
///   ..` is told when the pointer comes onto the element and when it leaves ([`Ui::on_hover`]).
/// - `style:property = value` is one declaration of the element's style: a string is checked as it compiles,
///   as `css!` checks a sheet, and written into the markup; any other value follows what it shows, with the
///   property still checked. [`px`], [`percent`], [`em`], [`rem`], [`vw`], [`vh`] and [`deg`] write lengths:
///   `style:width = percent(share.get() * 100.0)`.
///
/// A handler (after `=>`) is an expression run on activation, or a closure given the page: `=> |doc| ..`.
/// Mistakes it can see are compile errors at the place: a widget or element there isn't (with the nearest name),
/// the wrong number of arguments, children given to what holds none, and `on...` attributes.
///
/// ```
/// use ruin::document::Document;
/// use ruin::widgets::{Ui, ui};
///
/// let mut doc = Document::from_html("app.html", "<body><div id=app></div></body>");
/// let app = doc.element_by_id("app").unwrap();
/// let mut ui = Ui::mount(&mut doc, app).unwrap();
/// let volume = ui.var(0.5f32);
/// let muted = ui.var(false);
/// let names = ui.var(vec!["Ada".to_owned(), "Bo".to_owned()]);
///
/// ui! { &mut ui, &mut doc, app; [volume, muted, names]
///     window("Settings") {
///         slider("Volume", volume, 0.0..=1.0)
///         checkbox("Muted", muted)
///         text("{:.0}%", volume.get() * 100.0)
///         if !muted.get() {
///             p.hint { "Sound is on" }
///         }
///         for name in names by name.clone() {
///             text("Hi {}", name.get())
///         }
///         button("Reset") => volume.set(0.5)
///     }
/// }
/// ui.update(&mut doc);
/// ```
///
/// Mistakes caught at compile time, each pointing at what's wrong:
///
/// ```compile_fail
/// # use ruin::widgets::{Ui, ui};
/// # fn f(ui: &mut Ui, doc: &mut ruin::document::Document, root: ruin::document::NodeId) {
/// ui! { ui, doc, root; [] buton("Save") } // no widget or element `buton`: did you mean `button`?
/// # }
/// ```
///
/// ```compile_fail
/// # use ruin::widgets::{Ui, ui};
/// # fn f(ui: &mut Ui, doc: &mut ruin::document::Document, root: ruin::document::NodeId) {
/// ui! { ui, doc, root; [] checkbox("Muted") } // `checkbox` takes (label, value), given 1
/// # }
/// ```
///
/// ```compile_fail
/// # use ruin::widgets::{Ui, ui};
/// # fn f(ui: &mut Ui, doc: &mut ruin::document::Document, root: ruin::document::NodeId) {
/// ui! { ui, doc, root; [] separator } // `separator` is a widget, written as a call: `separator()`
/// # }
/// ```
///
/// ```compile_fail
/// # use ruin::widgets::{Ui, ui};
/// # fn f(ui: &mut Ui, doc: &mut ruin::document::Document, root: ruin::document::NodeId) {
/// ui! { ui, doc, root; [] button("Go", icon = "+") } // `button` takes no `icon`: `tool`, `tree_item` can
/// # }
/// ```
///
/// ```compile_fail
/// # use ruin::widgets::{Ui, ui};
/// # fn f(ui: &mut Ui, doc: &mut ruin::document::Document, root: ruin::document::NodeId) {
/// ui! { ui, doc, root; [] input(type = "text") { "words" } } // `<input>` holds nothing
/// # }
/// ```
///
/// ```compile_fail
/// # use ruin::widgets::{Ui, ui};
/// # fn f(ui: &mut Ui, doc: &mut ruin::document::Document, root: ruin::document::NodeId) {
/// ui! { ui, doc, root; [] div(onclick = "go()") } // `onclick` isn't run: handle activation with `=> handler`
/// # }
/// ```
///
/// ```compile_fail
/// # use ruin::widgets::{Ui, ui};
/// # fn f(ui: &mut Ui, doc: &mut ruin::document::Document, root: ruin::document::NodeId) {
/// ui! { ui, doc, root; [] div(on:pres = ()) } // no event `pres`: did you mean `press`?
/// # }
/// ```
///
/// ```compile_fail
/// # use ruin::widgets::{Ui, ui};
/// # fn f(ui: &mut Ui, doc: &mut ruin::document::Document, root: ruin::document::NodeId) {
/// ui! { ui, doc, root; [] div(style:colour = "red") } // unknown property `colour`
/// # }
/// ```
///
/// ```compile_fail
/// # use ruin::widgets::{Ui, ui};
/// # fn f(ui: &mut Ui, doc: &mut ruin::document::Document, root: ruin::document::NodeId) {
/// ui! { ui, doc, root; [] div(style:width = "wide") } // `wide` isn't a width
/// # }
/// ```
///
/// ```compile_fail
/// # use ruin::widgets::{Ui, ui};
/// # fn card(ui: &mut Ui, doc: &mut ruin::document::Document, parent: ruin::document::NodeId) -> ruin::document::NodeId { parent }
/// # fn f(ui: &mut Ui, doc: &mut ruin::document::Document, root: ruin::document::NodeId) {
/// ui! { ui, doc, root; [] card() } // a component of your own is listed: `[] use [card]`
/// # }
/// ```
#[macro_export]
macro_rules! ui {
    ($($tokens:tt)*) => {
        $crate::widgets::__ui! { $crate::widgets; $($tokens)* }
    };
}

/// Builds nodes of a 3D view's scene ([`view3d::scene`](ruin::document::view3d::scene)) as [`ui!`] builds a page:
/// `scene! { scene; items }`, or `scene! { scene, parent; items }` to add them to a node already there.
///
/// Each item is a shape `Shape` makes, by its name, with classes after a dot and its arguments, then its
/// properties: `sphere.moon([0.0; 3], World(1.0), fill = "var(--accent)")`. The properties are the ones a node's
/// style has, named as CSS names them; written as a string, a value is read as `Scene::set_property` reads it,
/// and checked as it compiles. `fill`, `stroke`, `stroke-width`, `opacity` and `hidden-line-opacity` also take
/// a Rust value (a `Color`, a `Length`, a share). Besides those: `transform`, `name`, `material`, `style` (a
/// whole `Style` the others go on top of), `class:name = on`, and what turns the shape: `normal`, `along =
/// (across, up)`, `taper`, `from` and `facing-camera = true`.
///
/// `hover:property = value` and `active:property = value` set what a node looks like while a pointer is on it
/// (or on a node in it) and while it's pressed.
///
/// A group, or any node, holds what's in braces after it. `name @` before a node keeps its `SceneNode` in a
/// variable of that name, after the macro as well as in it. `for`, `if` / `else` and `let` work between nodes.
///
/// ```
/// use ruin::document::view3d::scene::{Scene, Transform};
/// use ruin::document::view3d::{Px, World};
/// use ruin::widgets::scene;
///
/// let mut scene = Scene::new();
/// let moons = [("Io", 3.0f32), ("Europa", 4.5)];
/// scene! { &mut scene;
///     planet @ sphere([0.0; 3], World(1.0), fill = "var(--planet, steelblue)", pointer-events = "none")
///     orbits @ group(stroke = "#8fb8e8", stroke-dasharray = "5px 4px")
///     for (name, orbit) in moons {
///         group(transform = Transform::translate([orbit, 0.0, 0.0])) {
///             sphere.moon([0.0; 3], World(0.3), name = name)
///             text.name([0.0, 0.6, 0.0], name, Px(13.0))
///         }
///     }
/// }
/// scene! { &mut scene, orbits;
///     for (_, orbit) in moons {
///         ring([0.0; 3], World(orbit), normal = [0.0, 1.0, 0.0])
///     }
/// }
/// assert_eq!(scene.children(Some(orbits)).len(), 2);
/// # let _ = planet;
/// ```
///
/// Written with the UI, the page and the view, `scene! { ui, doc, view; .. }` (or `.., parent; ..`), nodes take
/// handlers as [`ui!`]'s elements do: `on:press = |doc, e| ..` (and `release`, `drag`, `contextmenu`, `wheel`;
/// the event is an [`EventKind::Scene`]), `on:hover = |doc, over| ..`, and `=> handler` after a node for a click.
/// A handler on a group hears what happens to the nodes in it ([`Ui::on_scene`]):
///
/// ```
/// use std::cell::Cell;
/// use std::rc::Rc;
/// use ruin::document::Document;
/// use ruin::document::view3d::World;
/// use ruin::widgets::{Ui, scene};
///
/// let mut doc = Document::from_html("p", "<div id='stage'></div><div id='ui'></div>");
/// let (stage, root) = (doc.element_by_id("stage").unwrap(), doc.element_by_id("ui").unwrap());
/// let mut ui = Ui::mount(&mut doc, root).unwrap();
/// let picked = Rc::new(Cell::new(None));
/// for (i, x) in [-2.0f32, 2.0].into_iter().enumerate() {
///     let picked = picked.clone();
///     scene! { &mut ui, &mut doc, stage;
///         group(hover:stroke = "white", active:opacity = 0.8) {
///             sphere([x, 0.0, 0.0], World(1.0), fill = "steelblue")
///         } => picked.set(Some(i))
///     }
/// }
/// ```
///
/// A shape or a property that doesn't exist, the wrong number of arguments and a value its property doesn't
/// take are errors as it compiles, and so is a handler without the UI to run it:
///
/// ```compile_fail
/// # use ruin::widgets::scene;
/// # let mut s = ruin::document::view3d::scene::Scene::new();
/// scene! { &mut s; sphere([0.0; 3], ruin::document::view3d::World(1.0), fill = "bright") }
/// ```
///
/// ```compile_fail
/// # use ruin::widgets::scene;
/// # let mut s = ruin::document::view3d::scene::Scene::new();
/// scene! { &mut s; spere([0.0; 3], ruin::document::view3d::World(1.0)) } // did you mean `sphere`?
/// ```
///
/// ```compile_fail
/// # use ruin::widgets::scene;
/// # let mut s = ruin::document::view3d::scene::Scene::new();
/// scene! { &mut s; group(stroke-colour = "red") }
/// ```
///
/// ```compile_fail
/// # use ruin::widgets::scene;
/// # let mut s = ruin::document::view3d::scene::Scene::new();
/// scene! { &mut s; ring([0.0; 3]) } // `ring` takes (center, radius)
/// ```
///
/// ```compile_fail
/// # use ruin::widgets::scene;
/// # let mut s = ruin::document::view3d::scene::Scene::new();
/// scene! { &mut s; group => println!("clicked") } // `scene! { ui, doc, view; .. }`
/// ```
#[macro_export]
macro_rules! scene {
    ($($tokens:tt)*) => {
        $crate::widgets::__scene! { $crate::widgets; $($tokens)* }
    };
}

mod basic;
mod blocks;
mod captions;
mod color;
mod dock;
mod dock_side;
mod events;
mod frame;
mod grid;
mod lists;
mod log;
mod menus;
mod modal;
mod popups;
mod prop_list;
mod props;
mod scene_events;
mod spin;
#[cfg(test)]
mod spin_tests;
mod table_with;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_captions;
#[cfg(test)]
mod tests_dock;
#[cfg(test)]
mod tests_dock_hide;
#[cfg(test)]
mod tests_grid;
#[cfg(test)]
mod tests_keys;
#[cfg(test)]
mod tests_lists;
#[cfg(test)]
mod tests_macro;
#[cfg(test)]
mod tests_menus;
#[cfg(test)]
mod tests_modal;
#[cfg(test)]
mod tests_places;
#[cfg(test)]
mod tests_prop_list;
#[cfg(test)]
mod tests_props;
#[cfg(test)]
mod tests_table_with;
#[cfg(test)]
mod tests_toasts;
#[cfg(test)]
mod tests_tools;
#[cfg(test)]
mod tests_words;
mod toasts;
mod tools;
mod tree;

pub use crate::components::dock::{CloseScope, Dock, DockLayout, DropZone, PanelOptions, Side, TabAction};
pub use crate::components::{
    Caption, CaptionId, CaptionSize, Captions, Column, DragSpec, Edge, Level, Sort, SpinSpec, Toast, ToastId, Toasts,
    TreeMove, TreeRow, icons, resize_rect, tree_key,
};
pub use dock::DockHooks;
pub use events::{Length, On, deg, em, percent, px, rem, vh, vw};
pub use grid::{Grid, GridWindow, draft_field};
pub use lists::TableVars;
pub use props::Prop;
pub use tree::TreeView;

/// What a handler did with an event: [`Reply::Handled`] stops it going further up the tree.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reply {
    Handled,
    Unhandled,
}

type Handler = Box<dyn FnMut(&mut Document, &Event) -> Reply>;
/// Run at each update, after the events and the bindings they set off, while the part of the tree that made it
/// lasts.
pub(crate) type Tick = Box<dyn FnMut(&mut Document)>;
pub(crate) type Build = Box<dyn FnMut(&mut Ui, &mut Document, NodeId)>;
pub(crate) type BuildRow<T> = dyn FnMut(&mut Ui, &mut Document, NodeId, Var<T>);
/// Where a drag began, and where what it moves was then.
pub(crate) type Grab = Option<((f32, f32), (f32, f32))>;

/// A tree of widgets mounted on an element of a page. Build it with its methods (or [`ui!`]), and call
/// [`Ui::update`] once a frame, before the page's update.
///
/// The methods' examples are written with [`ui!`], which calls them for you and clones the values a closure reads:
/// `button("Mute") => muted.set(true)` is
/// `ui.button(&mut doc, parent, "Mute", { let muted = muted.clone(); move |_| muted.set(true) })`.
pub struct Ui {
    binds: Bindings,
    kit: Kit,
    root: NodeId,
    handlers: HashMap<NodeId, Vec<(u32, Handler)>>,
    /// Handlers on nodes of views' scenes, by the view and the node.
    scene_handlers: HashMap<(NodeId, crate::document::view3d::scene::SceneNode), Vec<(u32, Handler)>>,
    scopes: Vec<Option<Scope>>,
    free_scopes: Vec<u32>,
    blocks: Vec<Option<Block>>,
    free_blocks: Vec<u32>,
    /// Blocks whose value changed, to bring in step after the bindings run.
    dirty: Rc<RefCell<Vec<u32>>>,
    settling: bool,
    building: Vec<Place>,
    events: Vec<Event>,
    /// Where the toolkit got to in the document's events.
    cursor: EventCursor,
    windows: u32,
    modals: Vec<modal::Modal>,
    /// The user whose input came last: the one a modal window takes the focus of.
    user: User,
    ticks: Vec<(u32, Tick)>,
    popups: Popups,
    shared: Rc<Shared>,
    /// The icon the next tool or tree item gets ([`Ui::icon`]).
    icon: Option<String>,
    /// The keyboard hints the next text field gets ([`Ui::input_hints`]).
    hints: Option<crate::document::TextInputHints>,
    /// The page's own classes for the next widget ([`Ui::class`]), each kept while its closure says so if it has one.
    classes: Vec<(String, Option<While>)>,
    /// Counts the property grids' rows' comings and goings, once there is a grid ([`Ui::props`]).
    prop_rows: Option<Var<u32>>,
    /// While a widget builds parts of its own, where its method was called ([`Ui::parts_at`]).
    outer: Option<&'static Location<'static>>,
}

/// Says whether a class is on.
type While = Box<dyn FnMut() -> bool>;

/// What handlers ask the UI to do once the events are handled.
#[derive(Default)]
pub(crate) struct Shared {
    /// What to focus at the start of the next update, once the page has drawn it, and whether to select its text.
    focus: Cell<Option<(User, NodeId, FocusFrom, bool)>>,
    /// An item or a choice was clicked: every open popup closes, and the focus goes back where it came from.
    closing: Cell<Option<User>>,
    menu_focus: RefCell<Vec<(User, crate::components::menu::Focus)>>,
    /// What the user pressed this update, for what closes on a press outside it.
    pressed: RefCell<Vec<NodeId>>,
}

impl Shared {
    pub(crate) fn menu_focus(&self, user: User, focus: crate::components::menu::Focus) {
        self.menu_focus.borrow_mut().push((user, focus));
    }

    /// Focuses `node` at the start of the next update, and selects its text when `select`.
    pub(crate) fn focus_next(&self, user: User, node: NodeId, from: FocusFrom, select: bool) {
        self.focus.set(Some((user, node, from, select)));
    }

    /// Closes every open popup once the events are handled.
    pub(crate) fn close_popups(&self, user: User) {
        self.closing.set(Some(user));
    }
}

impl std::fmt::Debug for Ui {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Ui")
            .field("root", &self.root)
            .field("bindings", &self.binds.len())
            .field("handled", &self.handlers.len())
            .finish_non_exhaustive()
    }
}

/// The scope of what's built straight into the UI, never taken away.
const ROOT_SCOPE: u32 = 0;

impl Ui {
    /// A tree of widgets that is the whole page: mounted on `doc`'s `<body>` (made if there isn't one), which the
    /// theme then fills the view with, in its colors. Made for a [`Document::new`], with no markup at all; build
    /// into [`Ui::root`]. Styles of the app's own go in with [`Document::set_stylesheet`].
    pub fn new(doc: &mut Document) -> Ui {
        let body = crate::components::body(doc);
        Ui::mount(doc, body).expect("the body is an element, and the built-in components parse")
    }

    /// Mounts a tree of widgets on element `root`, adding [`ruin::components::THEME`] to the page and turning its
    /// event log on ([`Document::set_event_log`]): [`Ui::update`] reads each frame's [`Document::events`], as any
    /// other front end on the page does too.
    pub fn mount(doc: &mut Document, root: NodeId) -> Result<Ui, EditError> {
        let kit = Kit::new(doc, root)?;
        doc.set_event_log(true);
        Ok(Ui {
            binds: Bindings::new(),
            kit,
            root,
            handlers: HashMap::new(),
            scene_handlers: HashMap::new(),
            scopes: vec![Some(Scope::default())],
            free_scopes: Vec::new(),
            blocks: Vec::new(),
            free_blocks: Vec::new(),
            dirty: Rc::default(),
            settling: false,
            building: Vec::new(),
            events: Vec::new(),
            cursor: EventCursor::default(),
            windows: 0,
            modals: Vec::new(),
            user: User::FIRST,
            ticks: Vec::new(),
            popups: Popups::default(),
            shared: Rc::default(),
            icon: None,
            hints: None,
            classes: Vec::new(),
            prop_rows: None,
            outer: None,
        })
    }

    /// The element the UI is mounted on.
    pub fn root(&self) -> NodeId {
        self.root
    }

    /// A new value for widgets to follow.
    pub fn var<T>(&self, value: T) -> Var<T> {
        self.binds.var(value)
    }

    /// Handles the user's input since the last call, then brings everything that follows a value written since
    /// in step with it. Returns how many bindings ran: none in a frame where nothing was written.
    pub fn update(&mut self, doc: &mut Document) -> usize {
        // A field shown last update can take the focus now that it's drawn.
        if let Some((user, node, from, select)) = self.shared.focus.take()
            && doc.focus(user, Some(node), from).changed()
            && select
        {
            doc.select_all(user);
        }
        self.popups.navigation.open_pickers(doc);
        // Each event is read once, however many times this runs before the next update.
        self.events.extend_from_slice(self.cursor.read(doc));
        let events = std::mem::take(&mut self.events);
        self.modals_closed(doc);
        for e in &events {
            if matches!(
                e.kind,
                EventKind::Press { .. } | EventKind::Key { .. } | EventKind::Activated
            ) {
                self.user = e.user;
            }
            if matches!(
                e.kind,
                EventKind::Press { .. } | EventKind::ContextMenu { .. } | EventKind::Focused
            ) {
                self.popups.navigation.cancel(e.user);
            }
        }
        self.popups.navigation.begin(doc);
        {
            let mut pressed = self.shared.pressed.borrow_mut();
            pressed.clear();
            pressed.extend(
                events
                    .iter()
                    .filter(|e| matches!(e.kind, EventKind::Press { .. }))
                    .map(|e| e.node),
            );
        }
        self.binds.take_events(doc, &events);
        self.prune_scene_handlers(doc);
        let (mut activated, chosen) = self.popups.before(doc, &events);
        for e in &events {
            if e.kind == EventKind::Activated
                && let Some(i) = activated
                    .iter()
                    .position(|&(user, node, _)| user == e.user && node == e.node)
            {
                if let Some(node) = activated.remove(i).2 {
                    self.dispatch(doc, &Event { node, ..e.clone() });
                }
                continue;
            }
            self.dispatch(doc, e);
        }
        for (user, node) in chosen {
            let kind = EventKind::Activated;
            self.dispatch(doc, &Event::new(user, node, kind));
        }
        self.events = events;
        self.events.clear();
        self.popups.after(doc, &self.shared);
        for (user, focus) in self.shared.menu_focus.borrow_mut().drain(..) {
            self.popups.navigation.defer(user, focus);
        }
        // Ticks see what the events wrote, and what they write is shown this update too.
        let mut ran = self.flush(doc);
        if !self.ticks.is_empty() {
            for (_, tick) in &mut self.ticks {
                tick(doc);
            }
            ran += self.flush(doc);
        }
        self.show_modals(doc);
        ran
    }

    /// Runs the bindings of values written since the last flush, and builds and takes away the parts of the
    /// tree that follow them, until nothing more changes: what [`Ui::update`] does after the input. Returns how
    /// many bindings ran.
    pub fn flush(&mut self, doc: &mut Document) -> usize {
        let mut ran = 0;
        for _ in 0..8 {
            ran += self.binds.flush(doc);
            if self.dirty.borrow().is_empty() {
                break;
            }
            self.settle(doc);
        }
        ran
    }

    /// Sends `event` up the tree from its element, as [`Ui::update`] does with the page's events (an event on a
    /// node of a view's scene goes up the node's groups first, then up the page from the view). Returns whether a
    /// handler handled it.
    pub fn dispatch(&mut self, doc: &mut Document, event: &Event) -> bool {
        if self.dispatch_scene(doc, event) {
            return true;
        }
        let mut at = Some(event.node);
        while let Some(n) = at {
            if let Some(handlers) = self.handlers.get_mut(&n) {
                for (_, h) in handlers.iter_mut() {
                    if h(doc, event) == Reply::Handled {
                        return true;
                    }
                }
            }
            if n == self.root {
                break;
            }
            at = doc.tree().get(n).and_then(|n| n.parent());
        }
        false
    }

    // Plumbing.

    fn place(&self) -> Place {
        self.building.last().copied().unwrap_or(Place {
            scope: ROOT_SCOPE,
            parent: self.root,
            anchor: None,
        })
    }

    fn scope_mut(&mut self) -> &mut Scope {
        let s = self.place().scope;
        self.scopes[s as usize]
            .as_mut()
            .expect("the scope being built is alive")
    }

    /// Where something put into `parent` goes: before the anchor of the part being built there.
    fn before(&self, parent: NodeId) -> Option<NodeId> {
        let p = self.place();
        if p.parent == parent { p.anchor } else { None }
    }

    /// Notes `node`, just put into `parent`, as the part being built's.
    fn made(&mut self, parent: NodeId, node: NodeId) {
        let p = self.place();
        if p.parent == parent && p.anchor.is_some() {
            self.scope_mut().tops.push(node);
        }
    }

    fn keep(&mut self, binding: Binding) {
        self.scope_mut().bindings.push(binding);
    }

    /// Runs `tick` at each update, after the events and the bindings they set off, while the part of the tree being
    /// built lasts: for what follows the page rather than a value (the pointer resting, a list's scroll).
    pub(crate) fn tick(&mut self, tick: impl FnMut(&mut Document) + 'static) {
        let scope = self.place().scope;
        self.ticks.push((scope, Box::new(tick)));
        self.scope_mut().extras = true;
    }

    /// Runs `done` when the part of the tree being built goes.
    pub(crate) fn on_drop(&mut self, done: impl FnOnce() + 'static) {
        self.scope_mut().drops.push(Box::new(done));
    }

    /// Where the code building the next widget is: the app's call of its method, or of the widget whose parts
    /// are being built ([`Ui::parts_at`]).
    #[track_caller]
    fn site(&mut self) -> CodeSite {
        // Not `map_or_else(CodeSite::caller, ..)`: called through a function value, it would name the closure's
        // caller in `core`.
        match self.outer {
            Some(at) => at.into(),
            None => CodeSite::caller(),
        }
    }

    /// Builds a widget's own parts with `build`, later, from closures kept for it: each says it was built at
    /// `at`, where the widget's method was called (the outermost such widget's, when they nest).
    pub(crate) fn parts_at<R>(&mut self, at: &'static Location<'static>, build: impl FnOnce(&mut Self) -> R) -> R {
        let outer = self.outer;
        self.outer = Some(outer.unwrap_or(at));
        let r = build(self);
        self.outer = outer;
        r
    }

    /// Runs the app's own `build` inside a widget's [`Ui::parts_at`]: its widgets say where they were called.
    pub(crate) fn app_code<R>(&mut self, build: impl FnOnce(&mut Self) -> R) -> R {
        let outer = self.outer.take();
        let r = build(self);
        self.outer = outer;
        r
    }

    /// Puts a copy of `component` into `parent`.
    ///
    /// # Panics
    ///
    /// If `parent` isn't an element of the page.
    #[track_caller]
    pub fn component(&mut self, doc: &mut Document, parent: NodeId, component: &Component) -> Made {
        let before = self.before(parent);
        let made = self
            .kit
            .insert(doc, parent, before, component)
            .expect("a widget's parent is an element of the page");
        doc.set_site(made.node, self.site());
        self.made(parent, made.node);
        for (class, on) in std::mem::take(&mut self.classes) {
            match on {
                Some(on) => _ = self.bind_class(doc, made.node, &class, on),
                None => _ = doc.set_class(made.node, &class, true),
            }
        }
        made
    }

    /// Puts classes of the page's own (separated by spaces) on the next widget, as well as its `ru-` one: on the
    /// widget itself, where the methods of some return a part inside it (a window's body, a menu's popup).
    pub fn class(&mut self, classes: &str) -> &mut Self {
        self.classes
            .extend(classes.split_whitespace().map(|c| (c.to_owned(), None)));
        self
    }

    /// Keeps class `class` on the next widget while `on` is true, as [`Ui::class`] puts one there for good.
    pub fn class_when(&mut self, class: &str, on: impl FnMut() -> bool + 'static) -> &mut Self {
        self.classes.push((class.to_owned(), Some(Box::new(on))));
        self
    }

    /// Puts an element of markup `markup` into `parent` (one element, parsed once however often it's put) and
    /// returns it: for what the components don't cover, as [`ui!`]'s plain elements are.
    ///
    /// # Panics
    ///
    /// If `markup` isn't one element, or `parent` isn't an element of the page.
    #[track_caller]
    pub fn element(&mut self, doc: &mut Document, parent: NodeId, markup: &'static str) -> NodeId {
        let component = Component {
            name: "element",
            markup,
            parts: Parts {
                body: Some(&[]),
                ..Parts::default()
            },
        };
        self.component(doc, parent, &component).node
    }

    /// Puts a text node of `text` into `parent`.
    #[track_caller]
    pub fn static_text(&mut self, doc: &mut Document, parent: NodeId, text: &str) -> NodeId {
        let before = self.before(parent);
        let node = doc
            .create_text(parent, before, text)
            .expect("a widget's parent is an element of the page");
        doc.set_site(node, self.site());
        self.made(parent, node);
        node
    }

    /// Puts markup of the page's own into `parent`, in an element with the class `ru-html`, and returns that.
    #[track_caller]
    pub fn html(&mut self, doc: &mut Document, parent: NodeId, markup: &str) -> NodeId {
        let made = self.component(doc, parent, &c::HTML);
        _ = doc.insert_html(made.node, None, markup);
        made.node
    }

    /// Puts `handler` on element `node`, for the events that come to it or up to it.
    pub fn on(&mut self, node: NodeId, handler: impl FnMut(&mut Document, &Event) -> Reply + 'static) {
        let scope = self.place().scope;
        self.handlers.entry(node).or_default().push((scope, Box::new(handler)));
        self.scope_mut().handled.push(node);
    }

    /// Runs `click` when element `node` is activated (clicked, or a key or a gamepad pressed it), and stops the
    /// activation there.
    pub fn on_click(&mut self, node: NodeId, mut click: impl FnMut(&mut Document) + 'static) {
        self.on(node, move |doc, e| {
            if e.kind == EventKind::Activated && e.node == node {
                click(doc);
                Reply::Handled
            } else {
                Reply::Unhandled
            }
        });
    }

    /// Keeps `node`'s text what `text` shows: see [`Bindings::text`].
    #[track_caller]
    pub fn bind_text<D: Display>(
        &mut self,
        doc: &mut Document,
        node: NodeId,
        text: impl FnMut() -> D + 'static,
    ) -> Binding {
        let b = self.binds.text(doc, node, text);
        self.keep(b);
        b
    }

    /// Keeps `node`'s text what `write` writes: see [`Bindings::text_with`].
    #[track_caller]
    pub fn bind_text_with(
        &mut self,
        doc: &mut Document,
        node: NodeId,
        write: impl FnMut(&mut String) + 'static,
    ) -> Binding {
        let b = self.binds.text_with(doc, node, write);
        self.keep(b);
        b
    }

    /// Keeps class `class` on `node` while `on` is true.
    #[track_caller]
    pub fn bind_class(
        &mut self,
        doc: &mut Document,
        node: NodeId,
        class: &str,
        on: impl FnMut() -> bool + 'static,
    ) -> Binding {
        let b = self.binds.class(doc, node, class, on);
        self.keep(b);
        b
    }

    /// Keeps attribute `name` on `node` what `value` shows, and off while it's `None`.
    #[track_caller]
    pub fn bind_attr<D: Display>(
        &mut self,
        doc: &mut Document,
        node: NodeId,
        name: &str,
        value: impl FnMut() -> Option<D> + 'static,
    ) -> Binding {
        let b = self.binds.attr(doc, node, name, value);
        self.keep(b);
        b
    }

    /// Runs `effect` now and whenever a value it read changes, while the part of the tree being built lasts.
    #[track_caller]
    pub fn effect(&mut self, doc: &mut Document, effect: impl FnMut(&mut Document) + 'static) -> Binding {
        let b = self.binds.effect(doc, effect);
        self.keep(b);
        b
    }
}

#[doc(inline)]
pub use crate::ui;

#[doc(inline)]
pub use crate::scene;
