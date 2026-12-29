//! The page as assistive technology sees it, for an engine to hand to its platform's screen reader (or its own voice):
//! a tree of nodes, each with a role, a name, a value, its states and where it's drawn.
//!
//! While a screen reader is on, call [`ruin_document_access_update`] after each `ruin_document_update`. It says how
//! much changed since the last call: the nodes that are new or differ ([`ruin_document_access_changed`]), those that
//! went ([`ruin_document_access_removed`]), and what the page's live regions announce
//! ([`ruin_document_access_announcements`]). When nothing changed the tree isn't built again, so calling it each frame
//! costs little. [`ruin_document_access_nodes`] is the whole tree. What the screen reader asks for goes to
//! [`ruin_document_access_action`]. [`ruin_document_access_stop`] lets go of it all once the reader is off.
//!
//! Each user of a split screen (1 to 8) has a tree of their own, which differs in the focus.

#![cfg_attr(abi, values(RuinRole = RUIN_ROLE_*, RuinTristate = RUIN_TRISTATE_*, RuinLive = RUIN_LIVE_*))]
#![cfg_attr(abi, values(RuinAccessAction = RUIN_ACCESS_ACTION_*))]
#![cfg_attr(abi, flags(RuinAccessStates = RUIN_ACCESS_STATE_*, RuinAccessCan = RUIN_ACCESS_CAN_*))]

use ruin::hash::FastMap;
use ruin::{AccessAction, AccessNode, AccessRevision, AccessTree, Announcer, Live, NodeId, Role, TablePlace, Toggled};

use crate::document::{RUIN_NO_NODE, RUIN_OUTCOME_IGNORED, RuinDocument, RuinNode, handle_of, outcome};
use crate::domain::user_of;
use crate::ffi::{Fail, RuinStatus, RuinStr, put, utf8, with, with_status};

/// The page itself: the first node.
pub const RUIN_ROLE_DOCUMENT: u32 = 0;
/// An element that means nothing more than its content, kept because it has a name, the focus or an action.
pub const RUIN_ROLE_GENERIC: u32 = 1;
/// A run of text: its `name`.
pub const RUIN_ROLE_STATIC_TEXT: u32 = 2;
/// ARIA's `paragraph`.
pub const RUIN_ROLE_PARAGRAPH: u32 = 3;
/// ARIA's `heading`.
pub const RUIN_ROLE_HEADING: u32 = 4;
/// ARIA's `link`.
pub const RUIN_ROLE_LINK: u32 = 5;
/// ARIA's `button`.
pub const RUIN_ROLE_BUTTON: u32 = 6;
/// ARIA's `checkbox`.
pub const RUIN_ROLE_CHECK_BOX: u32 = 7;
/// ARIA's `switch`.
pub const RUIN_ROLE_SWITCH: u32 = 8;
/// ARIA's `radio`.
pub const RUIN_ROLE_RADIO_BUTTON: u32 = 9;
/// ARIA's `radiogroup`.
pub const RUIN_ROLE_RADIO_GROUP: u32 = 10;
/// ARIA's `slider`.
pub const RUIN_ROLE_SLIDER: u32 = 11;
/// ARIA's `spinbutton`.
pub const RUIN_ROLE_SPIN_BUTTON: u32 = 12;
/// A one-line text field.
pub const RUIN_ROLE_TEXT_INPUT: u32 = 13;
/// A text area.
pub const RUIN_ROLE_MULTILINE_TEXT_INPUT: u32 = 14;
/// ARIA's `searchbox`.
pub const RUIN_ROLE_SEARCH_INPUT: u32 = 15;
/// A password field: its value is dots.
pub const RUIN_ROLE_PASSWORD_INPUT: u32 = 16;
/// An `input type="email"`.
pub const RUIN_ROLE_EMAIL_INPUT: u32 = 17;
/// An `input type="url"`.
pub const RUIN_ROLE_URL_INPUT: u32 = 18;
/// An `input type="tel"`.
pub const RUIN_ROLE_PHONE_NUMBER_INPUT: u32 = 19;
/// A closed `select`, or `role="combobox"`.
pub const RUIN_ROLE_COMBO_BOX: u32 = 20;
/// A `select` showing its options as a list, or `role="listbox"`.
pub const RUIN_ROLE_LIST_BOX: u32 = 21;
/// An option of a [`RUIN_ROLE_LIST_BOX`] or a [`RUIN_ROLE_COMBO_BOX`].
pub const RUIN_ROLE_LIST_BOX_OPTION: u32 = 22;
/// ARIA's `img`.
pub const RUIN_ROLE_IMAGE: u32 = 23;
/// ARIA's `list`.
pub const RUIN_ROLE_LIST: u32 = 24;
/// ARIA's `listitem`.
pub const RUIN_ROLE_LIST_ITEM: u32 = 25;
/// ARIA's `table`.
pub const RUIN_ROLE_TABLE: u32 = 26;
/// ARIA's `row`.
pub const RUIN_ROLE_ROW: u32 = 27;
/// ARIA's `cell`.
pub const RUIN_ROLE_CELL: u32 = 28;
/// ARIA's `columnheader`.
pub const RUIN_ROLE_COLUMN_HEADER: u32 = 29;
/// ARIA's `rowheader`.
pub const RUIN_ROLE_ROW_HEADER: u32 = 30;
/// ARIA's `grid`.
pub const RUIN_ROLE_GRID: u32 = 31;
/// ARIA's `gridcell`.
pub const RUIN_ROLE_GRID_CELL: u32 = 32;
/// ARIA's `dialog`.
pub const RUIN_ROLE_DIALOG: u32 = 33;
/// ARIA's `alertdialog`.
pub const RUIN_ROLE_ALERT_DIALOG: u32 = 34;
/// ARIA's `alert`.
pub const RUIN_ROLE_ALERT: u32 = 35;
/// ARIA's `status`.
pub const RUIN_ROLE_STATUS: u32 = 36;
/// ARIA's `log`.
pub const RUIN_ROLE_LOG: u32 = 37;
/// ARIA's `marquee`.
pub const RUIN_ROLE_MARQUEE: u32 = 38;
/// ARIA's `timer`.
pub const RUIN_ROLE_TIMER: u32 = 39;
/// ARIA's `tooltip`.
pub const RUIN_ROLE_TOOLTIP: u32 = 40;
/// ARIA's `navigation`.
pub const RUIN_ROLE_NAVIGATION: u32 = 41;
/// ARIA's `main`.
pub const RUIN_ROLE_MAIN: u32 = 42;
/// ARIA's `banner`.
pub const RUIN_ROLE_BANNER: u32 = 43;
/// ARIA's `contentinfo`.
pub const RUIN_ROLE_CONTENT_INFO: u32 = 44;
/// ARIA's `complementary`.
pub const RUIN_ROLE_COMPLEMENTARY: u32 = 45;
/// ARIA's `region`.
pub const RUIN_ROLE_REGION: u32 = 46;
/// ARIA's `form`.
pub const RUIN_ROLE_FORM: u32 = 47;
/// ARIA's `search`.
pub const RUIN_ROLE_SEARCH: u32 = 48;
/// ARIA's `article`.
pub const RUIN_ROLE_ARTICLE: u32 = 49;
/// ARIA's `group`.
pub const RUIN_ROLE_GROUP: u32 = 50;
/// ARIA's `separator`.
pub const RUIN_ROLE_SEPARATOR: u32 = 51;
/// ARIA's `progressbar`.
pub const RUIN_ROLE_PROGRESS_BAR: u32 = 52;
/// ARIA's `meter`.
pub const RUIN_ROLE_METER: u32 = 53;
/// ARIA's `scrollbar`.
pub const RUIN_ROLE_SCROLLBAR: u32 = 54;
/// ARIA's `tab`.
pub const RUIN_ROLE_TAB: u32 = 55;
/// ARIA's `tablist`.
pub const RUIN_ROLE_TAB_LIST: u32 = 56;
/// ARIA's `tabpanel`.
pub const RUIN_ROLE_TAB_PANEL: u32 = 57;
/// ARIA's `menu`.
pub const RUIN_ROLE_MENU: u32 = 58;
/// ARIA's `menubar`.
pub const RUIN_ROLE_MENU_BAR: u32 = 59;
/// ARIA's `menuitem`.
pub const RUIN_ROLE_MENU_ITEM: u32 = 60;
/// ARIA's `menuitemcheckbox`.
pub const RUIN_ROLE_MENU_ITEM_CHECK_BOX: u32 = 61;
/// ARIA's `menuitemradio`.
pub const RUIN_ROLE_MENU_ITEM_RADIO: u32 = 62;
/// ARIA's `toolbar`.
pub const RUIN_ROLE_TOOLBAR: u32 = 63;
/// ARIA's `tree`.
pub const RUIN_ROLE_TREE: u32 = 64;
/// ARIA's `treeitem`.
pub const RUIN_ROLE_TREE_ITEM: u32 = 65;
/// ARIA's `treegrid`.
pub const RUIN_ROLE_TREE_GRID: u32 = 66;
/// A `<label>`.
pub const RUIN_ROLE_LABEL: u32 = 67;
/// ARIA's `figure`.
pub const RUIN_ROLE_FIGURE: u32 = 68;
/// What the page's host, a 3D view or an animation draws.
pub const RUIN_ROLE_CANVAS: u32 = 69;
/// ARIA's `code`.
pub const RUIN_ROLE_CODE: u32 = 70;
/// ARIA's `blockquote`.
pub const RUIN_ROLE_BLOCKQUOTE: u32 = 71;
/// ARIA's `emphasis`.
pub const RUIN_ROLE_EMPHASIS: u32 = 72;
/// ARIA's `strong`.
pub const RUIN_ROLE_STRONG: u32 = 73;
/// ARIA's `note`.
pub const RUIN_ROLE_NOTE: u32 = 74;
/// ARIA's `term`.
pub const RUIN_ROLE_TERM: u32 = 75;
/// ARIA's `definition`.
pub const RUIN_ROLE_DEFINITION: u32 = 76;
/// ARIA's `feed`.
pub const RUIN_ROLE_FEED: u32 = 77;
/// ARIA's `math`.
pub const RUIN_ROLE_MATH: u32 = 78;
/// ARIA's `application`.
pub const RUIN_ROLE_APPLICATION: u32 = 79;
/// A role newer than this header.
pub const RUIN_ROLE_OTHER: u32 = 255;

/// The node has no such state.
pub const RUIN_TRISTATE_NONE: u32 = 0;
pub const RUIN_TRISTATE_FALSE: u32 = 1;
pub const RUIN_TRISTATE_TRUE: u32 = 2;
/// Some of what it stands for is on and some off: an indeterminate checkbox.
pub const RUIN_TRISTATE_MIXED: u32 = 3;

/// Not said of the node itself: what it's in says.
pub const RUIN_LIVE_NONE: u32 = 0;
/// Changes in it aren't announced.
pub const RUIN_LIVE_OFF: u32 = 1;
/// Changes in it are announced once what's being said has ended.
pub const RUIN_LIVE_POLITE: u32 = 2;
/// Changes in it are announced at once, interrupting.
pub const RUIN_LIVE_ASSERTIVE: u32 = 3;

/// It can take the focus.
pub const RUIN_ACCESS_STATE_FOCUSABLE: u32 = 1;
/// It has the user's focus.
pub const RUIN_ACCESS_STATE_FOCUSED: u32 = 2;
pub const RUIN_ACCESS_STATE_DISABLED: u32 = 4;
/// It has to be filled in.
pub const RUIN_ACCESS_STATE_REQUIRED: u32 = 8;
/// Its value breaks a constraint.
pub const RUIN_ACCESS_STATE_INVALID: u32 = 16;
pub const RUIN_ACCESS_STATE_READ_ONLY: u32 = 32;
/// Any number of its items can be chosen.
pub const RUIN_ACCESS_STATE_MULTISELECTABLE: u32 = 64;
/// A dialog that keeps the user in it.
pub const RUIN_ACCESS_STATE_MODAL: u32 = 128;
/// Its content is changing, to be read once it's done.
pub const RUIN_ACCESS_STATE_BUSY: u32 = 256;
/// A password field.
pub const RUIN_ACCESS_STATE_PROTECTED: u32 = 512;
/// It's on the page, but outside its scroll containers' view or the page's.
pub const RUIN_ACCESS_STATE_OFFSCREEN: u32 = 1024;

/// The node takes [`RUIN_ACCESS_ACTION_FOCUS`].
pub const RUIN_ACCESS_CAN_FOCUS: u32 = 1;
/// The node takes [`RUIN_ACCESS_ACTION_CLICK`].
pub const RUIN_ACCESS_CAN_CLICK: u32 = 2;
/// The node takes [`RUIN_ACCESS_ACTION_SET_VALUE`].
pub const RUIN_ACCESS_CAN_SET_VALUE: u32 = 4;
/// The node takes [`RUIN_ACCESS_ACTION_INCREMENT`].
pub const RUIN_ACCESS_CAN_INCREMENT: u32 = 8;
/// The node takes [`RUIN_ACCESS_ACTION_DECREMENT`].
pub const RUIN_ACCESS_CAN_DECREMENT: u32 = 16;
/// The node takes [`RUIN_ACCESS_ACTION_SCROLL_INTO_VIEW`].
pub const RUIN_ACCESS_CAN_SCROLL_INTO_VIEW: u32 = 32;
/// The node takes [`RUIN_ACCESS_ACTION_EXPAND`].
pub const RUIN_ACCESS_CAN_EXPAND: u32 = 64;
/// The node takes [`RUIN_ACCESS_ACTION_COLLAPSE`].
pub const RUIN_ACCESS_CAN_COLLAPSE: u32 = 128;

/// Every `RUIN_ACCESS_CAN_*`. Ruin has a reader move a text field's caret too, by lines that a host here isn't given.
const CAN: u32 = 255;

/// Moves the user's focus to the node, shown as a keyboard's is.
pub const RUIN_ACCESS_ACTION_FOCUS: u32 = 0;
/// Activates the node as a click does.
pub const RUIN_ACCESS_ACTION_CLICK: u32 = 1;
/// Gives a text field its text, or a slider its number written as text: the action's `value`.
pub const RUIN_ACCESS_ACTION_SET_VALUE: u32 = 2;
/// Moves a slider or a number field a step up.
pub const RUIN_ACCESS_ACTION_INCREMENT: u32 = 3;
/// Moves a slider or a number field a step down.
pub const RUIN_ACCESS_ACTION_DECREMENT: u32 = 4;
/// Scrolls what the node is in to show it.
pub const RUIN_ACCESS_ACTION_SCROLL_INTO_VIEW: u32 = 5;
/// Opens a select.
pub const RUIN_ACCESS_ACTION_EXPAND: u32 = 6;
/// Closes a select.
pub const RUIN_ACCESS_ACTION_COLLAPSE: u32 = 7;

/// One node of the page as assistive technology sees it: an element, or a run of text. Its strings are the
/// document's, as the array it's in is; one with a null `ptr` isn't there.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RuinAccessNode {
    /// The element or text node it is, the same for as long as it's on the page.
    pub node: RuinNode,
    /// The node it's in: [`RUIN_NO_NODE`] for the first, the page. With `aria-owns` it isn't always the element's
    /// parent.
    pub parent: RuinNode,
    /// Where that is in [`ruin_document_access_nodes`]; 0 for the page too.
    pub parent_index: u32,
    /// How many nodes are right in it. They come after it in [`ruin_document_access_nodes`], in reading order.
    pub child_count: u32,
    #[cfg_attr(abi, values(RuinRole))]
    pub role: u32,
    /// `RUIN_ACCESS_STATE_*` flags.
    #[cfg_attr(abi, values(RuinAccessStates))]
    pub states: u32,
    /// What [`ruin_document_access_action`] can do to it: `RUIN_ACCESS_CAN_*` flags.
    #[cfg_attr(abi, values(RuinAccessCan))]
    pub actions: u32,
    /// A heading's level, 1 to 6 as in HTML; 0 for none.
    pub level: u32,
    /// A checkbox's, a radio button's or a switch's state.
    #[cfg_attr(abi, values(RuinTristate))]
    pub checked: u32,
    /// A toggle button's.
    #[cfg_attr(abi, values(RuinTristate))]
    pub pressed: u32,
    /// Whether what it controls is shown: an open select.
    #[cfg_attr(abi, values(RuinTristate))]
    pub expanded: u32,
    /// An option's, a tab's, a row's.
    #[cfg_attr(abi, values(RuinTristate))]
    pub selected: u32,
    /// How changes in it are announced. A host that takes [`ruin_document_access_announcements`] needn't read it.
    #[cfg_attr(abi, values(RuinLive))]
    pub live: u32,
    /// Its place in its set, from 1, and the set's size, when not all of the set is on the page; else 0.
    pub position: u32,
    pub set_size: u32,
    /// The row a table's row or cell is in, and the column a cell is in, from 1; else 0.
    pub row: u32,
    pub column: u32,
    /// How many rows and columns a table has, 0 when the page says it doesn't know, or how many a cell covers; else 0.
    pub row_count: u32,
    pub column_count: u32,
    /// Where it's drawn, in target pixels; all 0 when it isn't drawn.
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    /// A slider's, a number field's or a progress bar's number; NaN for a node that has none.
    pub number: f64,
    /// The least and the most it can be; NaN when nothing says.
    pub min: f64,
    pub max: f64,
    /// What a step moves it by; 0 when it moves to any number.
    pub step: f64,
    /// The item a composite widget's focus is on (`aria-activedescendant`), or [`RUIN_NO_NODE`].
    pub active_descendant: RuinNode,
    /// What it's called: its label, its text, its `alt`.
    pub name: RuinStr,
    /// What else is said about it.
    pub description: RuinStr,
    /// Its value as text: a text field's, a select's choice, a slider's number. A password's is dots.
    pub value: RuinStr,
    /// A text field's hint while it's empty.
    pub placeholder: RuinStr,
    /// What it's called in place of its role's name.
    pub role_description: RuinStr,
    /// The keys that act on it, as `Control+S`.
    pub key_shortcuts: RuinStr,
    /// Which of a set is the current one: `page`, `step`, `location`, `date`, `time` or `true`.
    pub current: RuinStr,
    /// What it opens: `menu`, `listbox`, `tree`, `grid`, `dialog` or `true`.
    pub has_popup: RuinStr,
    /// `horizontal` or `vertical`.
    pub orientation: RuinStr,
    /// The language it's in, by its `lang` or that of what's around it: a tag such as `pt-BR`.
    pub language: RuinStr,
}

/// What a live region (`aria-live`, `role="status"`, `alert` or `log`) says of a change.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RuinAnnouncement {
    /// The live region.
    pub node: RuinNode,
    /// [`RUIN_LIVE_ASSERTIVE`] interrupts what's being said, [`RUIN_LIVE_POLITE`] waits for it to end.
    #[cfg_attr(abi, values(RuinLive))]
    pub live: u32,
    /// The text went, in a region that announces that.
    pub removed: bool,
    pub text: RuinStr,
}

/// A node that changes another, by its `aria-controls`: a select's its open list, for one.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RuinAccessControl {
    /// The one that a user works.
    pub node: RuinNode,
    /// The one it changes, which is in the tree too.
    pub controls: RuinNode,
}

/// How much [`ruin_document_access_update`] found.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RuinAccessUpdate {
    /// How many nodes the tree has.
    pub nodes: usize,
    /// How many are new or differ: all of them the first time.
    pub changed: usize,
    /// How many went.
    pub removed: usize,
    /// How many announcements the live regions make.
    pub announcements: usize,
    /// The node with the user's focus, or [`RUIN_NO_NODE`].
    pub focus: RuinNode,
    /// Whether that's another than the last time.
    pub focus_moved: bool,
}

/// One user's tree as the host was last given it.
#[derive(Default)]
pub(crate) struct Feed {
    seen: Option<(AccessTree, AccessRevision, f32)>,
    announcer: Announcer,
    nodes: Vec<RuinAccessNode>,
    changed: Vec<u32>,
    removed: Vec<RuinNode>,
    announcements: Vec<RuinAnnouncement>,
    controls: Vec<RuinAccessControl>,
    /// The nodes' strings, and the announcements', a NUL byte after each.
    text: String,
    said: String,
}

impl Feed {
    fn update(&mut self, d: &ruin::Document, user: ruin::User, scale: f32) -> RuinAccessUpdate {
        let revision = d.access_revision();
        self.changed.clear();
        self.removed.clear();
        self.announcements.clear();
        let mut moved = false;
        if !(self.seen.as_ref()).is_some_and(|(_, seen, at)| *seen == revision && *at == scale) {
            let tree = d.access_tree(user);
            self.fill(&tree, scale);
            match self.seen.take() {
                Some((before, seen, was)) => {
                    moved = tree.focus() != before.focus();
                    let changes = tree.changes(&before);
                    self.removed.extend(changes.removed.iter().copied().map(handle_of));
                    if was == scale {
                        let at: FastMap<NodeId, u32> = tree.iter().map(|n| n.node).zip(0..).collect();
                        self.changed.extend(changes.changed.iter().filter_map(|n| at.get(n)));
                    } else {
                        // Every place is another in target pixels.
                        self.changed.extend(0..tree.len() as u32);
                    }
                    if !seen.same_document(revision) {
                        // A new page isn't read out by its live regions.
                        self.announcer = Announcer::default();
                    }
                }
                None => {
                    moved = tree.focus().is_some();
                    self.changed.extend(0..tree.len() as u32);
                }
            }
            self.announce(&tree);
            self.seen = Some((tree, revision, scale));
        }
        RuinAccessUpdate {
            nodes: self.nodes.len(),
            changed: self.changed.len(),
            removed: self.removed.len(),
            announcements: self.announcements.len(),
            focus: (self.seen.as_ref().and_then(|(t, ..)| t.focus())).map_or(RUIN_NO_NODE, handle_of),
            focus_moved: moved,
        }
    }

    fn announce(&mut self, tree: &AccessTree) {
        let said = self.announcer.update(tree);
        let mut strings = Strings::new(&mut self.said);
        for a in &said {
            strings.add(Some(&a.text));
        }
        let mut strings = strings.done();
        self.announcements.extend(said.iter().map(|a| RuinAnnouncement {
            node: handle_of(a.node),
            live: live(Some(a.live)),
            removed: a.removed,
            text: strings.next(),
        }));
    }

    fn fill(&mut self, tree: &AccessTree, scale: f32) {
        let mut strings = Strings::new(&mut self.text);
        for n in tree.iter() {
            for s in texts(n) {
                strings.add(s);
            }
        }
        let mut strings = strings.done();
        let mut at: FastMap<NodeId, u32> = FastMap::default();
        self.nodes.clear();
        self.controls.clear();
        for (i, n) in tree.iter().enumerate() {
            at.insert(n.node, i as u32);
            let controls = n.controls.iter().filter(|&&c| tree.get(c).is_some());
            self.controls.extend(controls.map(|&c| RuinAccessControl {
                node: handle_of(n.node),
                controls: handle_of(c),
            }));
            let r = n.range;
            let b = n.bounds.unwrap_or_default();
            let (position, set_size) = n.position.unwrap_or_default();
            let (row, column, row_count, column_count) = match n.table {
                Some(TablePlace::Table { rows, columns }) => (0, 0, rows.unwrap_or(0), columns.unwrap_or(0)),
                Some(TablePlace::Row { row }) => (row, 0, 0, 0),
                Some(TablePlace::Cell {
                    row,
                    column,
                    rows,
                    columns,
                }) => (row, column, rows, columns),
                None => (0, 0, 0, 0),
            };
            let [
                name,
                description,
                value,
                placeholder,
                role_description,
                key_shortcuts,
                current,
                has_popup,
                orientation,
                language,
            ] = std::array::from_fn(|_| strings.next());
            self.nodes.push(RuinAccessNode {
                node: handle_of(n.node),
                parent: n.parent.map_or(RUIN_NO_NODE, handle_of),
                parent_index: n.parent.and_then(|p| at.get(&p)).copied().unwrap_or(0),
                child_count: n.children.len() as u32,
                role: role_code(n.role),
                states: n.states.bits().into(),
                actions: u32::from(n.actions.bits()) & CAN,
                level: n.level.unwrap_or(0),
                checked: toggled(n.checked),
                pressed: toggled(n.pressed),
                expanded: truth(n.expanded),
                selected: truth(n.selected),
                live: live(n.live),
                position,
                set_size,
                row,
                column,
                row_count,
                column_count,
                x: b.x * scale,
                y: b.y * scale,
                width: b.w * scale,
                height: b.h * scale,
                number: r.map_or(f64::NAN, |r| r.value),
                min: r.and_then(|r| r.min).unwrap_or(f64::NAN),
                max: r.and_then(|r| r.max).unwrap_or(f64::NAN),
                step: r.and_then(|r| r.step).unwrap_or(0.0),
                active_descendant: n.active_descendant.map_or(RUIN_NO_NODE, handle_of),
                name,
                description,
                value,
                placeholder,
                role_description,
                key_shortcuts,
                current,
                has_popup,
                orientation,
                language,
            });
        }
    }
}

/// A node's strings, in the order [`Feed::fill`] takes them back.
fn texts(n: &AccessNode) -> [Option<&str>; 10] {
    [
        Some(n.name.as_str()),
        Some(n.description.as_str()).filter(|s| !s.is_empty()),
        n.value.as_deref(),
        n.placeholder.as_deref(),
        n.role_description.as_deref(),
        n.key_shortcuts.as_deref(),
        n.current.as_deref(),
        n.has_popup.as_deref(),
        n.orientation.as_deref(),
        n.language.as_deref(),
    ]
}

/// Strings copied one after another into one buffer. Their views are made once they're all in, as the buffer moves
/// while it grows.
pub(crate) struct Strings<'a> {
    text: &'a mut String,
    ends: Vec<Option<usize>>,
}

impl<'a> Strings<'a> {
    pub(crate) fn new(text: &'a mut String) -> Strings<'a> {
        text.clear();
        Strings { text, ends: Vec::new() }
    }

    pub(crate) fn add(&mut self, s: Option<&str>) {
        self.ends.push(s.map(|s| {
            self.text.push_str(s);
            self.text.push('\0');
            self.text.len()
        }));
    }

    pub(crate) fn done(self) -> Views<'a> {
        Views {
            text: self.text,
            ends: self.ends.into_iter(),
            at: 0,
        }
    }
}

/// The views of [`Strings`], in the order they were added.
pub(crate) struct Views<'a> {
    text: &'a str,
    ends: std::vec::IntoIter<Option<usize>>,
    at: usize,
}

impl Views<'_> {
    pub(crate) fn next(&mut self) -> RuinStr {
        match self.ends.next().flatten() {
            Some(end) => RuinStr::of_terminated(&self.text[std::mem::replace(&mut self.at, end)..end]),
            None => RuinStr::EMPTY,
        }
    }
}

/// A role's `RUIN_ROLE_*` number.
fn role_code(role: Role) -> u32 {
    match role {
        Role::Document => RUIN_ROLE_DOCUMENT,
        Role::Generic => RUIN_ROLE_GENERIC,
        Role::StaticText => RUIN_ROLE_STATIC_TEXT,
        Role::Paragraph => RUIN_ROLE_PARAGRAPH,
        Role::Heading => RUIN_ROLE_HEADING,
        Role::Link => RUIN_ROLE_LINK,
        Role::Button => RUIN_ROLE_BUTTON,
        Role::CheckBox => RUIN_ROLE_CHECK_BOX,
        Role::Switch => RUIN_ROLE_SWITCH,
        Role::RadioButton => RUIN_ROLE_RADIO_BUTTON,
        Role::RadioGroup => RUIN_ROLE_RADIO_GROUP,
        Role::Slider => RUIN_ROLE_SLIDER,
        Role::SpinButton => RUIN_ROLE_SPIN_BUTTON,
        Role::TextInput => RUIN_ROLE_TEXT_INPUT,
        Role::MultilineTextInput => RUIN_ROLE_MULTILINE_TEXT_INPUT,
        Role::SearchInput => RUIN_ROLE_SEARCH_INPUT,
        Role::PasswordInput => RUIN_ROLE_PASSWORD_INPUT,
        Role::EmailInput => RUIN_ROLE_EMAIL_INPUT,
        Role::UrlInput => RUIN_ROLE_URL_INPUT,
        Role::PhoneNumberInput => RUIN_ROLE_PHONE_NUMBER_INPUT,
        Role::ComboBox => RUIN_ROLE_COMBO_BOX,
        Role::ListBox => RUIN_ROLE_LIST_BOX,
        Role::ListBoxOption => RUIN_ROLE_LIST_BOX_OPTION,
        Role::Image => RUIN_ROLE_IMAGE,
        Role::List => RUIN_ROLE_LIST,
        Role::ListItem => RUIN_ROLE_LIST_ITEM,
        Role::Table => RUIN_ROLE_TABLE,
        Role::Row => RUIN_ROLE_ROW,
        Role::Cell => RUIN_ROLE_CELL,
        Role::ColumnHeader => RUIN_ROLE_COLUMN_HEADER,
        Role::RowHeader => RUIN_ROLE_ROW_HEADER,
        Role::Grid => RUIN_ROLE_GRID,
        Role::GridCell => RUIN_ROLE_GRID_CELL,
        Role::Dialog => RUIN_ROLE_DIALOG,
        Role::AlertDialog => RUIN_ROLE_ALERT_DIALOG,
        Role::Alert => RUIN_ROLE_ALERT,
        Role::Status => RUIN_ROLE_STATUS,
        Role::Log => RUIN_ROLE_LOG,
        Role::Marquee => RUIN_ROLE_MARQUEE,
        Role::Timer => RUIN_ROLE_TIMER,
        Role::Tooltip => RUIN_ROLE_TOOLTIP,
        Role::Navigation => RUIN_ROLE_NAVIGATION,
        Role::Main => RUIN_ROLE_MAIN,
        Role::Banner => RUIN_ROLE_BANNER,
        Role::ContentInfo => RUIN_ROLE_CONTENT_INFO,
        Role::Complementary => RUIN_ROLE_COMPLEMENTARY,
        Role::Region => RUIN_ROLE_REGION,
        Role::Form => RUIN_ROLE_FORM,
        Role::Search => RUIN_ROLE_SEARCH,
        Role::Article => RUIN_ROLE_ARTICLE,
        Role::Group => RUIN_ROLE_GROUP,
        Role::Separator => RUIN_ROLE_SEPARATOR,
        Role::ProgressBar => RUIN_ROLE_PROGRESS_BAR,
        Role::Meter => RUIN_ROLE_METER,
        Role::Scrollbar => RUIN_ROLE_SCROLLBAR,
        Role::Tab => RUIN_ROLE_TAB,
        Role::TabList => RUIN_ROLE_TAB_LIST,
        Role::TabPanel => RUIN_ROLE_TAB_PANEL,
        Role::Menu => RUIN_ROLE_MENU,
        Role::MenuBar => RUIN_ROLE_MENU_BAR,
        Role::MenuItem => RUIN_ROLE_MENU_ITEM,
        Role::MenuItemCheckBox => RUIN_ROLE_MENU_ITEM_CHECK_BOX,
        Role::MenuItemRadio => RUIN_ROLE_MENU_ITEM_RADIO,
        Role::Toolbar => RUIN_ROLE_TOOLBAR,
        Role::Tree => RUIN_ROLE_TREE,
        Role::TreeItem => RUIN_ROLE_TREE_ITEM,
        Role::TreeGrid => RUIN_ROLE_TREE_GRID,
        Role::Label => RUIN_ROLE_LABEL,
        Role::Figure => RUIN_ROLE_FIGURE,
        Role::Canvas => RUIN_ROLE_CANVAS,
        Role::Code => RUIN_ROLE_CODE,
        Role::Blockquote => RUIN_ROLE_BLOCKQUOTE,
        Role::Emphasis => RUIN_ROLE_EMPHASIS,
        Role::Strong => RUIN_ROLE_STRONG,
        Role::Note => RUIN_ROLE_NOTE,
        Role::Term => RUIN_ROLE_TERM,
        Role::Definition => RUIN_ROLE_DEFINITION,
        Role::Feed => RUIN_ROLE_FEED,
        Role::Math => RUIN_ROLE_MATH,
        Role::Application => RUIN_ROLE_APPLICATION,
        _ => RUIN_ROLE_OTHER,
    }
}

fn toggled(t: Option<Toggled>) -> u32 {
    match t {
        None => RUIN_TRISTATE_NONE,
        Some(Toggled::False) => RUIN_TRISTATE_FALSE,
        Some(Toggled::True) => RUIN_TRISTATE_TRUE,
        Some(Toggled::Mixed) => RUIN_TRISTATE_MIXED,
    }
}

fn truth(b: Option<bool>) -> u32 {
    toggled(b.map(|b| if b { Toggled::True } else { Toggled::False }))
}

fn live(l: Option<Live>) -> u32 {
    match l {
        None => RUIN_LIVE_NONE,
        Some(Live::Off) => RUIN_LIVE_OFF,
        Some(Live::Polite) => RUIN_LIVE_POLITE,
        Some(Live::Assertive) => RUIN_LIVE_ASSERTIVE,
        // None is left: a test has one of each.
        Some(_) => RUIN_LIVE_NONE,
    }
}

/// Where `user`'s feed is in the document's.
fn user_index(user: ruin::User) -> usize {
    usize::from(user.number()) - 1
}

impl RuinDocument {
    /// What `user`'s feed has at `of`, for an array function: empty before the first update.
    fn access_array<T>(
        &self,
        user: u32,
        count: *mut usize,
        of: impl FnOnce(&Feed) -> &Vec<T>,
    ) -> Result<*const T, Fail> {
        let user = user_of(user)?;
        let Some(feed) = &self.access[user_index(user)] else {
            return Ok(std::ptr::null());
        };
        let array = of(feed);
        // SAFETY: each caller's own caller promises `count` is null or writable.
        unsafe { put(count, array.len()) };
        Ok(array.as_ptr())
    }
}

/// Brings `user`'s (1 to 8) accessibility tree up to date with the page's last `ruin_document_update`, and writes to
/// `out` how much changed since the last call: the first time every node, and no announcements. What changed is there
/// until the next call. When the page didn't change, the tree isn't built again.
///
/// # Safety
///
/// `doc` is null or a live document; `out` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_access_update(
    doc: *mut RuinDocument,
    user: u32,
    out: *mut RuinAccessUpdate,
) -> RuinStatus {
    // SAFETY: the caller promises `doc` is null or live, and `out` null or writable.
    unsafe {
        with_status(doc, |d| {
            let user = user_of(user)?;
            let feed = d.access[user_index(user)].get_or_insert_default();
            put(out, feed.update(&d.doc, user, d.scale));
            Ok(())
        })
    }
}

/// `user`'s whole tree as of their last [`ruin_document_access_update`], and how many nodes it has at `count`: the
/// page first, each node after the one it's in, in reading order.
///
/// # Safety
///
/// `doc` is null or a live document; `count` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_access_nodes(
    doc: *mut RuinDocument,
    user: u32,
    count: *mut usize,
) -> *const RuinAccessNode {
    // SAFETY: the caller promises `doc` is null or live, and `count` null or writable.
    unsafe {
        put(count, 0);
        with(doc, std::ptr::null(), |d| d.access_array(user, count, |f| &f.nodes))
    }
}

/// The nodes that `user`'s last [`ruin_document_access_update`] found new or different (in name, state, place, what's
/// in them, or where a text field's caret is), as indexes into [`ruin_document_access_nodes`], in its order, and how many at `count`.
///
/// # Safety
///
/// `doc` is null or a live document; `count` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_access_changed(
    doc: *mut RuinDocument,
    user: u32,
    count: *mut usize,
) -> *const u32 {
    // SAFETY: the caller promises `doc` is null or live, and `count` null or writable.
    unsafe {
        put(count, 0);
        with(doc, std::ptr::null(), |d| d.access_array(user, count, |f| &f.changed))
    }
}

/// The nodes that `user`'s last [`ruin_document_access_update`] found gone from the tree, and how many at `count`.
///
/// # Safety
///
/// `doc` is null or a live document; `count` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_access_removed(
    doc: *mut RuinDocument,
    user: u32,
    count: *mut usize,
) -> *const RuinNode {
    // SAFETY: the caller promises `doc` is null or live, and `count` null or writable.
    unsafe {
        put(count, 0);
        with(doc, std::ptr::null(), |d| d.access_array(user, count, |f| &f.removed))
    }
}

/// Which nodes change which others in `user`'s tree as of their last [`ruin_document_access_update`] (`aria-controls`, and
/// a select's open list), in the order of [`ruin_document_access_nodes`], and how many such pairs at `count`: one for each
/// node changed. A reader can offer to go there. When a node's differ, [`ruin_document_access_changed`] has the node.
///
/// # Safety
///
/// `doc` is null or a live document; `count` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_access_controls(
    doc: *mut RuinDocument,
    user: u32,
    count: *mut usize,
) -> *const RuinAccessControl {
    // SAFETY: the caller promises `doc` is null or live, and `count` null or writable.
    unsafe {
        put(count, 0);
        with(doc, std::ptr::null(), |d| d.access_array(user, count, |f| &f.controls))
    }
}

/// What the page's live regions said with `user`'s last [`ruin_document_access_update`], in the page's order, and how
/// many announcements at `count`: for the platform's announcement call, or a voice of the engine's own. A platform
/// that follows live regions itself (Windows, given each node's `live`) says them without this.
///
/// # Safety
///
/// `doc` is null or a live document; `count` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_access_announcements(
    doc: *mut RuinDocument,
    user: u32,
    count: *mut usize,
) -> *const RuinAnnouncement {
    // SAFETY: the caller promises `doc` is null or live, and `count` null or writable.
    unsafe {
        put(count, 0);
        with(doc, std::ptr::null(), |d| {
            d.access_array(user, count, |f| &f.announcements)
        })
    }
}

/// Does what a screen reader asked `user`'s page for: `action`, a `RUIN_ACCESS_ACTION_*`, to `node`, with the
/// new `value` for [`RUIN_ACCESS_ACTION_SET_VALUE`]. Returns what it did, a `RUIN_OUTCOME_*` as the same input
/// from a user has, which the event log has too: a button clicked this way is acted on as any other. It's
/// [`RUIN_OUTCOME_IGNORED`] for a node that doesn't take the action (its `actions` say) or that has gone.
///
/// # Safety
///
/// `doc` is null or a live document; `value` is readable.
#[unsafe(no_mangle)]
#[cfg_attr(abi, values(action = RuinAccessAction, returns = RuinOutcome), element(method))]
pub unsafe extern "C" fn ruin_document_access_action(
    doc: *mut RuinDocument,
    user: u32,
    node: RuinNode,
    action: u32,
    value: RuinStr,
) -> u32 {
    // SAFETY: the caller promises `doc` is null or live, and `value` readable.
    unsafe {
        with(doc, RUIN_OUTCOME_IGNORED, |d| {
            let user = user_of(user)?;
            let action = match action {
                RUIN_ACCESS_ACTION_FOCUS => AccessAction::Focus,
                RUIN_ACCESS_ACTION_CLICK => AccessAction::Click,
                RUIN_ACCESS_ACTION_SET_VALUE => AccessAction::SetValue(utf8(value, "value")?),
                RUIN_ACCESS_ACTION_INCREMENT => AccessAction::Increment,
                RUIN_ACCESS_ACTION_DECREMENT => AccessAction::Decrement,
                RUIN_ACCESS_ACTION_SCROLL_INTO_VIEW => AccessAction::ScrollIntoView,
                RUIN_ACCESS_ACTION_EXPAND => AccessAction::Expand,
                RUIN_ACCESS_ACTION_COLLAPSE => AccessAction::Collapse,
                _ => {
                    return Err(Fail::range(format!(
                        "access action {action} isn't one this library knows"
                    )));
                }
            };
            // The reader may be a frame behind: a node that went isn't an error.
            let Ok(node) = d.node(node) else {
                return Ok(RUIN_OUTCOME_IGNORED);
            };
            Ok(outcome(d.doc.access_action(user, node, action)).0)
        })
    }
}

/// Lets go of `user`'s tree: their screen reader is off. The next [`ruin_document_access_update`] starts afresh, with
/// every node.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_access_stop(doc: *mut RuinDocument, user: u32) -> RuinStatus {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with_status(doc, |d| {
            d.access[user_index(user_of(user)?)] = None;
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ruin::{AccessStates, Actions};

    #[test]
    fn every_role_has_a_number_of_its_own() {
        let mut codes: Vec<u32> = Role::ALL.iter().map(|r| role_code(*r)).collect();
        assert!(!codes.contains(&RUIN_ROLE_OTHER));
        codes.sort_unstable();
        codes.dedup();
        assert_eq!(codes.len(), Role::ALL.len());
    }

    #[test]
    fn every_live_setting_has_a_number_of_its_own() {
        let mut codes: Vec<u32> = Live::ALL.iter().map(|&l| live(Some(l))).collect();
        assert!(!codes.contains(&RUIN_LIVE_NONE));
        codes.sort_unstable();
        codes.dedup();
        assert_eq!(codes.len(), Live::ALL.len());
    }

    #[test]
    fn the_flags_are_rusts() {
        let states = [
            (AccessStates::FOCUSABLE, RUIN_ACCESS_STATE_FOCUSABLE),
            (AccessStates::FOCUSED, RUIN_ACCESS_STATE_FOCUSED),
            (AccessStates::DISABLED, RUIN_ACCESS_STATE_DISABLED),
            (AccessStates::REQUIRED, RUIN_ACCESS_STATE_REQUIRED),
            (AccessStates::INVALID, RUIN_ACCESS_STATE_INVALID),
            (AccessStates::READ_ONLY, RUIN_ACCESS_STATE_READ_ONLY),
            (AccessStates::MULTISELECTABLE, RUIN_ACCESS_STATE_MULTISELECTABLE),
            (AccessStates::MODAL, RUIN_ACCESS_STATE_MODAL),
            (AccessStates::BUSY, RUIN_ACCESS_STATE_BUSY),
            (AccessStates::PROTECTED, RUIN_ACCESS_STATE_PROTECTED),
            (AccessStates::OFFSCREEN, RUIN_ACCESS_STATE_OFFSCREEN),
        ];
        assert!(states.iter().all(|(r, c)| u32::from(r.bits()) == *c));
        let actions = [
            (Actions::FOCUS, RUIN_ACCESS_CAN_FOCUS),
            (Actions::CLICK, RUIN_ACCESS_CAN_CLICK),
            (Actions::SET_VALUE, RUIN_ACCESS_CAN_SET_VALUE),
            (Actions::INCREMENT, RUIN_ACCESS_CAN_INCREMENT),
            (Actions::DECREMENT, RUIN_ACCESS_CAN_DECREMENT),
            (Actions::SCROLL_INTO_VIEW, RUIN_ACCESS_CAN_SCROLL_INTO_VIEW),
            (Actions::EXPAND, RUIN_ACCESS_CAN_EXPAND),
            (Actions::COLLAPSE, RUIN_ACCESS_CAN_COLLAPSE),
        ];
        assert!(actions.iter().all(|(r, c)| u32::from(r.bits()) == *c));
        assert_eq!(actions.iter().fold(0, |all, (_, c)| all | c), CAN);
    }
}
