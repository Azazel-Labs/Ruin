//! The page as assistive technology sees it: [`Document::access_tree`] builds an [`AccessTree`] of what's on the
//! page for a screen reader, a test or an agent driving it, and [`Document::access_action`] acts on it as one
//! would.
//!
//! Each [`AccessNode`] is an element (or a run of text) with a [`Role`], a name, a description, a value, its
//! states (focused, disabled, checked, expanded, selected...), where it's drawn and what can be done to it. Roles
//! come from `role` attributes or from tags, names from `aria-labelledby`, `aria-label`, `<label>`s, `alt`,
//! content and `title`, states from the document's own (a checkbox's check, a select's choice, a slider's value)
//! and from `aria-*` attributes. Elements that mean nothing more than their content (a `div`, a `span`) are left
//! out, their content in their place, unless something about them needs them kept: a name, the focus, an
//! action. Elements hidden from view, or by `aria-hidden="true"`, are left out with what's in them. What an element
//! `aria-owns` is in it, after its own content, wherever it is on the page.
//!
//! The tree is built fresh from the live frame each call: [`AccessTree::changes`] says which nodes differ from
//! an earlier one, for a host that sends a screen reader only what changed.

use std::fmt::Write as _;
use std::sync::Arc;

use crate::dom::{ElementState, NodeId, NodeKind};
use crate::hash::{FastSet, SlimMap};
use crate::layout::Rect;
use crate::style::computed::{ContentVisibility, Visibility};

use crate::document::{Document, FocusFrom, Key, KeyOutcome, User};
use own::Owned;

#[cfg(feature = "access")]
mod kit;
pub(crate) mod lint;
mod live;
mod mirror;
mod name;
mod narrator;
mod own;
mod role;
mod table;
#[cfg(test)]
mod tests;

#[cfg(feature = "access")]
pub use kit::{accesskit_id, from_accesskit_id, kit_role};
pub use lint::MIN_TARGET;
pub use live::{Announcement, Announcer};
pub use mirror::AccessMirror;
pub use narrator::{Narrator, Spoken};
pub use role::{Role, role_names};
pub use table::TablePlace;

/// A checked or pressed state that can be mixed: a checkbox's, a toggle button's.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Toggled {
    False,
    True,
    /// Some of what it stands for is on and some off: an indeterminate checkbox, `aria-checked="mixed"`.
    Mixed,
}

/// How a screen reader announces changes in a node's content: `aria-live`, or what an `alert`, `status`, `log`,
/// `timer` or `marquee` role implies.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Live {
    /// Not at all, though what it's in is announced: `aria-live="off"`, a `timer`, a `marquee`.
    Off,
    /// When the user is idle.
    Polite,
    /// At once, interrupting.
    Assertive,
}

impl Live {
    /// Every way, in the order they're declared: what tells a screen reader of a page has something to say for each.
    pub const ALL: &'static [Live] = &[Live::Off, Live::Polite, Live::Assertive];
}

/// A numeric value and its bounds: a slider's, a number field's, a progress bar's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AccessRange {
    pub value: f64,
    pub min: Option<f64>,
    pub max: Option<f64>,
    /// What [`AccessAction::Increment`] moves it by; `None` when it moves to any value.
    pub step: Option<f64>,
}

macro_rules! flags {
    ($(#[$m:meta])* $name:ident { $($(#[$fm:meta])* $flag:ident = $bit:expr,)* }) => {
        $(#[$m])*
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
        pub struct $name(u16);

        impl $name {
            $($(#[$fm])* pub const $flag: $name = $name(1 << $bit);)*

            /// Whether every flag of `other` is set.
            #[inline]
            pub fn contains(self, other: $name) -> bool {
                self.0 & other.0 == other.0
            }

            /// The flags as a number, the first declared its lowest bit.
            #[inline]
            pub const fn bits(self) -> u16 {
                self.0
            }

            /// These flags and `other`'s.
            #[inline]
            pub const fn or(self, other: $name) -> $name {
                $name(self.0 | other.0)
            }

            fn set(&mut self, flag: $name, on: bool) {
                if on {
                    self.0 |= flag.0;
                } else {
                    self.0 &= !flag.0;
                }
            }

            /// The names of the flags set, lowercase, in the order they're declared.
            pub fn names(self) -> impl Iterator<Item = &'static str> {
                [$(($name::$flag, stringify!($flag))),*]
                    .into_iter()
                    .filter(move |(f, _)| self.contains(*f))
                    .map(|(_, n)| n)
            }
        }
    };
}

flags! {
    /// What's true of an [`AccessNode`] besides its role and value.
    AccessStates {
        /// It can take the focus.
        FOCUSABLE = 0,
        /// It has the user's focus.
        FOCUSED = 1,
        /// `disabled`, or `aria-disabled="true"` on it or what holds it.
        DISABLED = 2,
        /// `required` or `aria-required="true"`.
        REQUIRED = 3,
        /// Its value breaks a constraint (`:invalid`), or `aria-invalid` says so.
        INVALID = 4,
        /// `readonly` or `aria-readonly="true"`.
        READ_ONLY = 5,
        /// A list box or grid that can choose any number of its items.
        MULTISELECTABLE = 6,
        /// A dialog that keeps the user in it (`aria-modal="true"`).
        MODAL = 7,
        /// `aria-busy="true"`: its content is changing, to be read once it's done.
        BUSY = 8,
        /// A password field: its value is shown as dots, and read as such.
        PROTECTED = 9,
        /// It's drawn outside every scroll container's view, or the page's: on the page, but not on screen.
        OFFSCREEN = 10,
    }
}

flags! {
    /// Which changes in a live region are announced: `aria-relevant`.
    Relevant {
        /// What's added.
        ADDITIONS = 0,
        /// What's taken out.
        REMOVALS = 1,
        /// Text that changes.
        TEXT = 2,
    }
}

flags! {
    /// What [`Document::access_action`] can do to an [`AccessNode`].
    Actions {
        FOCUS = 0,
        CLICK = 1,
        SET_VALUE = 2,
        INCREMENT = 3,
        DECREMENT = 4,
        SCROLL_INTO_VIEW = 5,
        EXPAND = 6,
        COLLAPSE = 7,
        SELECT = 8,
    }
}

/// Something done to an [`AccessNode`], as a screen reader or a test does it: see [`Document::access_action`].
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub enum AccessAction<'a> {
    /// Moves the user's focus to it, shown as keyboard focus is.
    Focus,
    /// Activates it as a click does: a button or link is activated, a checkbox toggled, a select opened.
    Click,
    /// Replaces a text field's value, or moves a slider to a number given as text.
    SetValue(&'a str),
    /// Moves a slider or number field a step up or down.
    Increment,
    Decrement,
    /// Scrolls the scroll containers it's in to show it.
    ScrollIntoView,
    /// Opens or closes a select.
    Expand,
    Collapse,
    /// Moves the caret in a text field, and what's selected: from the first place to the caret at the second, each a line
    /// of the node's [`AccessText`] and a character of that line. The field takes the focus if it hasn't it.
    Select([(usize, usize); 2]),
}

/// What's written in a text field, as its lines are drawn: a reader reads it by the character, the word and the line.
/// A password's is dots, and a placeholder isn't in it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AccessText {
    /// Its lines: one at least, however little is in it.
    pub lines: Vec<AccessLine>,
    /// Where the user's selection starts, and where their caret is (the same place when nothing is selected), each a line
    /// and a character of that line. `None` when they aren't editing it.
    pub selection: Option<[(usize, usize); 2]>,
}

/// A line of an [`AccessText`].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AccessLine {
    /// Its characters, the line break or the space it ends in among them.
    pub text: String,
    /// Where it's drawn, in CSS pixels from the page's top left, if it is.
    pub bounds: Option<Rect>,
    /// Where each character starts from the left of that, and where the last ends. Empty when they don't run from left to
    /// right.
    pub edges: Vec<f32>,
}

/// One node of an [`AccessTree`]: an element, or a run of text, as assistive technology sees it.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct AccessNode {
    /// The element or text node it is.
    pub node: NodeId,
    pub role: Role,
    /// What it's called: its label, its text, its `alt`. Empty when nothing names it.
    pub name: String,
    /// What else is said about it: `aria-describedby`, `aria-description`, or a `title` that didn't name it.
    pub description: String,
    /// Its value as text: a text field's, a select's choice, a slider's number (or `aria-valuetext`).
    pub value: Option<String>,
    /// A text field's `placeholder`.
    pub placeholder: Option<String>,
    /// A text field's text, by its lines.
    pub text: Option<AccessText>,
    /// Which of its lines `text` starts with: the first, 0, but in a code editor with thousands of them, which gives those
    /// around the caret.
    pub first_line: usize,
    /// Its numeric value, for a slider, a number field, a progress bar or `aria-valuenow`.
    pub range: Option<AccessRange>,
    /// A heading's level (`h3` is 3), or `aria-level`.
    pub level: Option<u32>,
    pub checked: Option<Toggled>,
    /// A toggle button's `aria-pressed`.
    pub pressed: Option<Toggled>,
    /// Whether what it controls is shown: an open select, `aria-expanded`.
    pub expanded: Option<bool>,
    /// An option's, a tab's, a row's.
    pub selected: Option<bool>,
    pub states: AccessStates,
    /// How changes in it are announced; `None` when what it's in says so ([`Announcer`] follows this).
    pub live: Option<Live>,
    /// Whether a change in it is announced with the rest of it (`aria-atomic`; an `alert`'s and a `status`'s is
    /// unless the page says otherwise); `None` when what it's in says so, and in nothing that does, it isn't.
    pub atomic: Option<bool>,
    /// Which changes in it are announced (`aria-relevant`); `None` when what it's in says so, and in nothing that
    /// does, additions and text are.
    pub relevant: Option<Relevant>,
    /// Where it's drawn, in page pixels, with scrolling and transforms ([`Document::drawn_rect`]); `None` when it
    /// has no box (a text node's is its element's).
    pub bounds: Option<Rect>,
    pub actions: Actions,
    /// What it's called in place of its role's name (`aria-roledescription`): "slide", "card".
    pub role_description: Option<String>,
    /// The language it's in, a tag such as `pt-BR`: its `lang`, or the nearest around it that has one. `None` when nothing
    /// says.
    pub language: Option<Arc<str>>,
    /// The keys that act on it (`aria-keyshortcuts`, or its `accesskey`), as `Control+S`.
    pub key_shortcuts: Option<String>,
    /// Which of a set is current (`aria-current`): `page`, `step`, `location`, `date`, `time` or `true`.
    pub current: Option<String>,
    /// What it opens (`aria-haspopup`): `menu`, `listbox`, `tree`, `grid`, `dialog` or `true`.
    pub has_popup: Option<String>,
    /// Which way it runs (`aria-orientation`): `horizontal` or `vertical`.
    pub orientation: Option<String>,
    /// Its place in its set and the set's size (`aria-posinset`, `aria-setsize`), when not all of it is on the
    /// page.
    pub position: Option<(u32, u32)>,
    /// A table's size, or which row and column a row or a cell of one is in.
    pub table: Option<TablePlace>,
    /// The elements it changes (`aria-controls`).
    pub controls: Vec<NodeId>,
    /// The item a composite widget's focus is on (`aria-activedescendant`).
    pub active_descendant: Option<NodeId>,
    /// The node it's in; `None` for the root.
    pub parent: Option<NodeId>,
    pub children: Vec<NodeId>,
}

/// The page as assistive technology sees it, built by [`Document::access_tree`]: nodes in document order, the
/// root (the document, [`Role::Document`]) first.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AccessTree {
    nodes: Vec<AccessNode>,
    index: SlimMap<NodeId, u32>,
    focus: Option<NodeId>,
}

/// What changed between two [`AccessTree`]s: see [`AccessTree::changes`].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AccessChanges {
    /// Nodes that are new, or differ in anything: role, name, states, bounds, children.
    pub changed: Vec<NodeId>,
    /// Nodes that were there and aren't now.
    pub removed: Vec<NodeId>,
    /// Whether the focus moved.
    pub focus: bool,
}

impl AccessChanges {
    pub fn is_empty(&self) -> bool {
        self.changed.is_empty() && self.removed.is_empty() && !self.focus
    }
}

impl AccessTree {
    /// The root: the document.
    pub fn root(&self) -> &AccessNode {
        &self.nodes[0]
    }

    /// The node for element or text `node`, if it's in the tree.
    pub fn get(&self, node: NodeId) -> Option<&AccessNode> {
        self.index.get(&node).map(|&i| &self.nodes[i as usize])
    }

    /// Every node, in document order.
    pub fn iter(&self) -> impl Iterator<Item = &AccessNode> {
        self.nodes.iter()
    }

    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    /// The node that has the user's focus: the focused element, or the nearest node holding it when it isn't in
    /// the tree itself. `None` when nothing has the focus.
    pub fn focus(&self) -> Option<NodeId> {
        self.focus
    }

    /// The first node with `role` and the name `name` (white space collapsed), in document order.
    pub fn find(&self, role: Role, name: &str) -> Option<&AccessNode> {
        let name = name::collapse(name);
        self.nodes.iter().find(|n| n.role == role && n.name == name)
    }

    /// The nodes with `role`, in document order.
    pub fn with_role(&self, role: Role) -> impl Iterator<Item = &AccessNode> {
        self.nodes.iter().filter(move |n| n.role == role)
    }

    /// What differs from `before`, an earlier tree of the same document.
    pub fn changes(&self, before: &AccessTree) -> AccessChanges {
        let changed = self
            .nodes
            .iter()
            .filter(|n| before.get(n.node) != Some(n))
            .map(|n| n.node)
            .collect();
        let removed = before
            .nodes
            .iter()
            .filter(|n| !self.index.contains_key(&n.node))
            .map(|n| n.node)
            .collect();
        AccessChanges {
            changed,
            removed,
            focus: self.focus != before.focus,
        }
    }

    /// The tree as ARIA has a page's selects, for a browser: a `combobox` is read by its value, so what's in one isn't
    /// read. A closed one's options go, and an open one's are in a `listbox` after it, the list that's drawn.
    pub(crate) fn selects_apart(mut self, doc: &Document) -> AccessTree {
        let selects: Vec<NodeId> = self.with_role(Role::ComboBox).map(|n| n.node).collect();
        for select in selects {
            let Some(at) = self.index.get(&select).map(|&i| i as usize) else {
                continue;
            };
            if doc.is_open(select).is_none() {
                continue;
            }
            let options = std::mem::take(&mut self.nodes[at].children);
            let parent = self.nodes[at].parent;
            if let Some(picker) = doc.picker_of(select)
                && let Some(up) = parent.and_then(|p| self.index.get(&p)).map(|&i| i as usize)
            {
                for o in &options {
                    let i = self.index[o] as usize;
                    self.nodes[i].parent = Some(picker);
                }
                let mut list = doc.blank_node(picker, Role::ListBox, self.nodes[up].node);
                list.name = self.nodes[at].name.clone();
                list.bounds = doc.drawn_rect(picker);
                list.language = self.nodes[at].language.clone();
                list.children = options;
                self.nodes[at].controls = vec![picker];
                let after = self.nodes[up].children.iter().position(|&c| c == select);
                self.nodes[up].children.insert(after.map_or(0, |i| i + 1), picker);
                self.nodes.insert(at + 1, list);
            } else {
                // Each comes after the one it's in.
                let mut gone: FastSet<NodeId> = options.into_iter().collect();
                self.nodes.retain(|n| {
                    let goes = gone.contains(&n.node) || n.parent.is_some_and(|p| gone.contains(&p));
                    if goes {
                        gone.insert(n.node);
                    }
                    !goes
                });
            }
            self.index = self.nodes.iter().zip(0..).map(|(n, i)| (n.node, i)).collect();
        }
        self
    }

    /// The tree as indented text, a line a node: its role, name, value and states, as `- button "Save"
    /// [focused]`. For tests to compare, and agents to read; bounds are left out.
    pub fn snapshot(&self) -> String {
        let mut out = String::new();
        if !self.nodes.is_empty() {
            self.write_node(&mut out, 0, 0);
        }
        out
    }

    fn write_node(&self, out: &mut String, i: usize, depth: usize) {
        let n = &self.nodes[i];
        let _ = write!(out, "{:width$}- {}", "", n.role.name(), width = depth * 2);
        if !n.name.is_empty() {
            let _ = write!(out, " {:?}", n.name);
        }
        if let Some(l) = n.level {
            let _ = write!(out, " [level={l}]");
        }
        if let Some(v) = n.value.as_ref().filter(|v| !v.is_empty()) {
            let _ = write!(out, " [value={v:?}]");
        }
        for (what, t) in [("checked", n.checked), ("pressed", n.pressed)] {
            match t {
                Some(Toggled::True) => {
                    let _ = write!(out, " [{what}]");
                }
                Some(Toggled::Mixed) => {
                    let _ = write!(out, " [{what}=mixed]");
                }
                _ => {}
            }
        }
        if let Some(e) = n.expanded {
            out.push_str(if e { " [expanded]" } else { " [collapsed]" });
        }
        if n.selected == Some(true) {
            out.push_str(" [selected]");
        }
        for s in n.states.names().filter(|s| *s != "FOCUSABLE" && *s != "OFFSCREEN") {
            let _ = write!(out, " [{}]", s.to_ascii_lowercase().replace('_', "-"));
        }
        if !n.description.is_empty() {
            let _ = write!(out, " ({:?})", n.description);
        }
        out.push('\n');
        // Text that only repeats its holder's name, as a heading's or a link's does, says nothing more.
        if let [only] = n.children.as_slice()
            && let Some(c) = self.get(*only)
            && c.role == Role::StaticText
            && c.name == n.name
        {
            return;
        }
        for c in &n.children {
            if let Some(&ci) = self.index.get(c) {
                self.write_node(out, ci as usize, depth + 1);
            }
        }
    }
}

/// When a document's accessibility tree was last seen: see [`Document::access_revision`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AccessRevision {
    document: u64,
    at: u64,
}

impl AccessRevision {
    /// Whether both are the same document's.
    pub fn same_document(self, other: AccessRevision) -> bool {
        self.document == other.document
    }
}

/// What building the tree carries down it.
struct Walk {
    user: User,
    focused: Option<NodeId>,
    /// The viewport, for [`AccessStates::OFFSCREEN`].
    view: Rect,
    /// The page's `aria-owns`.
    owned: Owned,
}

impl Document {
    /// Stays the same while nothing changed that [`Document::access_tree`] shows, so a host that gives a screen reader
    /// each change builds the tree again only when this differs from the last time. It may change when the tree
    /// doesn't. An `aria-label` set on an element changes it, though nothing is drawn again for one.
    pub fn access_revision(&self) -> AccessRevision {
        AccessRevision {
            document: self.handle_scope,
            at: self.access_edits,
        }
    }

    /// The page as assistive technology sees it, as of the live frame: see [`AccessTree`]. `user`'s focus is the
    /// tree's.
    pub fn access_tree(&self, user: User) -> AccessTree {
        let view = self.current.as_ref().map_or(Rect::default(), |(f, _)| Rect {
            x: 0.0,
            y: 0.0,
            w: f.viewport.width,
            h: f.viewport.height,
        });
        let walk = Walk {
            user,
            focused: self.focused(user),
            view,
            owned: self.owned(),
        };
        let mut tree = AccessTree::default();
        let owned = &walk.owned;
        let root = self.tree.root();
        tree.nodes.push(AccessNode {
            node: root,
            role: Role::Document,
            name: self.page_title(owned),
            description: String::new(),
            value: None,
            placeholder: None,
            text: None,
            first_line: 0,
            range: None,
            level: None,
            checked: None,
            pressed: None,
            expanded: None,
            selected: None,
            states: AccessStates::default(),
            live: None,
            atomic: None,
            relevant: None,
            bounds: (view.w > 0.0).then_some(view),
            actions: Actions::default(),
            role_description: None,
            language: None,
            key_shortcuts: None,
            current: None,
            has_popup: None,
            orientation: None,
            position: None,
            table: None,
            controls: Vec::new(),
            active_descendant: None,
            parent: None,
            children: Vec::new(),
        });
        tree.index.insert(root, 0);
        let mut children = Vec::new();
        self.access_children(&walk, root, 0, &mut tree, &mut children);
        tree.nodes[0].children = children;
        self.access_tables(&walk.owned, &mut tree);
        tree.focus = walk.focused.and_then(|f| {
            owned
                .chain(self, f)
                .find(|n| tree.index.contains_key(n))
                .filter(|&n| n != root || f == root)
        });
        self.name_languages(&mut tree);
        tree
    }

    /// Gives each node of `tree` its language.
    fn name_languages(&self, tree: &mut AccessTree) {
        // Most pages have a language in one place, or in none.
        let page = self.tree.language();
        if self.atoms.get("lang").is_none() && page.is_none() {
            return;
        }
        let page = page.map(Arc::<str>::from);
        let mut known: SlimMap<NodeId, Option<Arc<str>>> = SlimMap::default();
        let root = self.tree.root();
        for n in &mut tree.nodes {
            // The page's is on its `<html>`.
            let from = match n.node == root {
                true => (self.tree.children(root))
                    .find(|&c| self.tag_name(c) == Some("html"))
                    .unwrap_or(root),
                false => n.node,
            };
            let said = std::iter::once(from)
                .chain(self.tree.ancestors(from))
                .find_map(|n| self.attr(n, "lang").map(|l| (n, l.trim())));
            if let Some((at, lang)) = said {
                let lang = || (!lang.is_empty()).then(|| Arc::from(lang));
                n.language = known.entry(at).or_insert_with(lang).clone();
            } else {
                n.language.clone_from(&page);
            }
        }
    }

    /// The `<title>`'s text.
    fn page_title(&self, owned: &Owned) -> String {
        let title = self
            .tree
            .descendants(self.tree.root())
            .find(|&n| self.tag_name(n) == Some("title"));
        title.map_or_else(String::new, |t| self.content_text(owned, t, 0, true))
    }

    /// Adds what's in `node` to `tree`, under the node at `parent`, and lists what it added at the top in `out`.
    fn access_children(&self, walk: &Walk, node: NodeId, parent: usize, tree: &mut AccessTree, out: &mut Vec<NodeId>) {
        // What `content-visibility: hidden` leaves out isn't there; what `auto` does is, though nobody sees it yet.
        let style = self.current.as_ref().and_then(|(f, _)| f.styles.get(node));
        if style.is_some_and(|s| s.content_visibility() == ContentVisibility::Hidden) {
            return;
        }
        let select = self.select_shape(node).is_some();
        for c in walk.owned.children(self, node) {
            if select && !matches!(self.tag_name(c), Some("option" | "optgroup")) {
                continue;
            }
            self.access_node(walk, c, parent, tree, out);
        }
    }

    fn access_node(&self, walk: &Walk, node: NodeId, parent: usize, tree: &mut AccessTree, out: &mut Vec<NodeId>) {
        if self.access_hidden(node) {
            return;
        }
        let parent_id = tree.nodes[parent].node;
        if let NodeKind::Text(t) = &self.tree.node(node).kind {
            if t.trim().is_empty() {
                return;
            }
            let (name, _) = self.access_name(&walk.owned, node, Role::StaticText);
            let mut n = self.blank_node(node, Role::StaticText, parent_id);
            n.name = name;
            n.bounds = self.tree.node(node).parent().and_then(|p| self.around(p));
            push(tree, n, out);
            return;
        }
        let Some(tag) = self.tag_name(node) else { return };
        if matches!(
            tag,
            "head" | "script" | "style" | "title" | "meta" | "link" | "template"
        ) {
            return;
        }
        let shown = self
            .current
            .as_ref()
            .is_none_or(|(f, _)| f.styles.get(node).is_some_and(|s| s.visibility == Visibility::Visible));
        let role = if shown { self.element_role(node, tag) } else { None };
        let Some(role) = role else {
            // Nothing of its own: its content goes in its place.
            self.access_children(walk, node, parent, tree, out);
            return;
        };
        let n = self.element_node(walk, node, role, parent_id);
        let at = push(tree, n, out);
        if !role.hides_content() {
            let mut children = Vec::new();
            self.access_children(walk, node, at, tree, &mut children);
            tree.nodes[at].children = children;
        }
        // What's in a code editor is its text, so its find box comes after it, and what it suggests.
        #[cfg(feature = "code-editor")]
        if let Some(find_box) = self.open_find_box(node) {
            self.access_node(walk, find_box, parent, tree, out);
        }
        #[cfg(feature = "code-editor")]
        if let Some(problem) = self.open_problem_box(node) {
            self.access_node(walk, problem, parent, tree, out);
        }
        #[cfg(feature = "code-editor")]
        if let Some(hover) = self.open_hover_box(node) {
            self.access_node(walk, hover, parent, tree, out);
        }
        #[cfg(feature = "code-editor")]
        for part in [self.open_rename_box(node), self.open_message(node)]
            .into_iter()
            .flatten()
        {
            self.access_node(walk, part, parent, tree, out);
        }
        #[cfg(feature = "code-editor")]
        if let Some((list, details)) = self.open_list_box(node) {
            for part in [list].into_iter().chain(details) {
                self.access_node(walk, part, parent, tree, out);
            }
        }
    }

    /// An element's role, or `None` when it's nothing but its content: a `div` or `span` with nothing to keep it
    /// (no name, no focus, no action), `role="none"`, the `html` and `body` elements.
    fn element_role(&self, node: NodeId, tag: &str) -> Option<Role> {
        if let Some(role) = self.scroll_part_role(node) {
            return Some(role);
        }
        let focusable = self.is_focusable(node);
        let mut presentation = false;
        if let Some(r) = self.attr(node, "role") {
            for token in r.split_ascii_whitespace() {
                if let Some(role) = Role::from_aria(token) {
                    return Some(role);
                }
                if role::PRESENTATION.iter().any(|p| p.eq_ignore_ascii_case(token)) {
                    presentation = true;
                    break;
                }
            }
        }
        let attr = |name: &str| self.attr(node, name).map(str::to_owned);
        let list = self.select_shape(node).is_some_and(|(list, _)| list);
        // A focusable element can't be taken out (ARIA's conflict resolution).
        if presentation && !focusable {
            return None;
        }
        if !focusable && self.in_layout_table(node, tag) {
            return None;
        }
        if tag == "th" {
            return Some(self.header_role(node));
        }
        if let Some(role) = role::native(tag, &attr, list) {
            return Some(role);
        }
        if matches!(tag, "html" | "body") {
            return None;
        }
        // One with an image in its place is one, when the page says what it shows.
        if self.content_alt(node).is_some_and(|alt| !alt.is_empty()) {
            return Some(Role::Image);
        }
        let kept = focusable
            || [
                "aria-label",
                "aria-labelledby",
                "aria-describedby",
                "aria-description",
                "aria-live",
                "title",
            ]
            .iter()
            .any(|a| self.attr(node, a).is_some());
        kept.then_some(Role::Generic)
    }

    fn blank_node(&self, node: NodeId, role: Role, parent: NodeId) -> AccessNode {
        AccessNode {
            node,
            role,
            name: String::new(),
            description: String::new(),
            value: None,
            placeholder: None,
            text: None,
            first_line: 0,
            range: None,
            level: None,
            checked: None,
            pressed: None,
            expanded: None,
            selected: None,
            states: AccessStates::default(),
            live: None,
            atomic: None,
            relevant: None,
            bounds: None,
            actions: Actions::default(),
            role_description: None,
            language: None,
            key_shortcuts: None,
            current: None,
            has_popup: None,
            orientation: None,
            position: None,
            table: None,
            controls: Vec::new(),
            active_descendant: None,
            parent: Some(parent),
            children: Vec::new(),
        }
    }

    fn element_node(&self, walk: &Walk, node: NodeId, role: Role, parent: NodeId) -> AccessNode {
        let mut n = self.blank_node(node, role, parent);
        let (name, title_named) = self.access_name(&walk.owned, node, role);
        n.name = name;
        n.description = self.access_description(&walk.owned, node, title_named);
        let aria = |name: &str| self.attr(node, name).map(str::trim);
        let aria_true = |name: &str| aria(name).is_some_and(|v| v.eq_ignore_ascii_case("true"));
        let tag = self.tag_name(node).unwrap_or("");

        // Value. A password's field hides it whatever its `role` says it is.
        let secret = role == Role::PasswordInput || self.field_is_password(node);
        if role.is_text_input() || matches!(role, Role::SpinButton) {
            let v = self.value(node).unwrap_or("").to_owned();
            n.value = Some(if secret {
                "\u{2022}".repeat(v.chars().count())
            } else {
                v
            });
            n.placeholder = self.attr(node, "placeholder").map(name::collapse);
            n.text = self.access_text(node, walk.user);
            #[cfg(feature = "code-editor")]
            self.describe_code(&mut n);
        } else if matches!(role, Role::ComboBox | Role::ListBox) {
            n.value = self
                .selected_option(node)
                .map(|o| self.content_text(&walk.owned, o, 2, false));
            // One made of other elements shows its value as its content.
            if role == Role::ComboBox && self.is_open(node).is_none() {
                n.value = Some(self.content_text(&walk.owned, node, 2, false));
            }
        }
        n.range = self.access_range(node, tag);
        if let Some(t) = aria("aria-valuetext") {
            n.value = Some(name::collapse(t));
        } else if n.value.is_none()
            && let Some(r) = n.range
        {
            n.value = Some(format_number(r.value));
        }

        // Level.
        n.level = aria("aria-level").and_then(|l| l.parse().ok()).or_else(|| {
            let b = tag.as_bytes();
            (b.len() == 2 && b[0] == b'h' && (b'1'..=b'6').contains(&b[1])).then(|| u32::from(b[1] - b'0'))
        });

        // Toggles.
        n.checked = match (self.checked(node), self.indeterminate(node)) {
            (_, Some(true)) => Some(Toggled::Mixed),
            (Some(c), _) => Some(if c { Toggled::True } else { Toggled::False }),
            _ => aria("aria-checked").and_then(toggled),
        };
        if n.checked.is_none()
            && matches!(
                role,
                Role::CheckBox | Role::Switch | Role::RadioButton | Role::MenuItemCheckBox | Role::MenuItemRadio
            )
        {
            n.checked = Some(Toggled::False);
        }
        n.pressed = aria("aria-pressed").and_then(toggled);
        n.expanded = match self.is_open(node) {
            Some(open) if role == Role::ComboBox => Some(open),
            _ if tag == "details" => Some(self.attr(node, "open").is_some()),
            _ => aria("aria-expanded")
                .and_then(|v| toggled(v).map(|t| t == Toggled::True))
                .or_else(|| self.invoked_open(node)),
        };
        n.selected = self
            .option_selected(node)
            .or_else(|| aria("aria-selected").and_then(|v| toggled(v).map(|t| t == Toggled::True)));
        let scrolled_to = self.tree.node(node).state.contains(ElementState::TARGET_CURRENT);
        if role == Role::Tab && self.tree.scroll_part_of(node).is_some() {
            n.selected = Some(scrolled_to);
        }

        // States.
        let s = &mut n.states;
        let focusable = self.is_focusable(node);
        s.set(AccessStates::FOCUSABLE, focusable);
        s.set(AccessStates::FOCUSED, walk.focused == Some(node));
        let disabled = self.attr(node, "disabled").is_some()
            || self.tree.node(node).state.contains(ElementState::DISABLED)
            || self.is_disabled_option(node)
            || std::iter::once(node).chain(self.tree.ancestors(node)).any(|a| {
                self.attr(a, "aria-disabled")
                    .is_some_and(|v| v.trim().eq_ignore_ascii_case("true"))
            });
        s.set(AccessStates::DISABLED, disabled);
        s.set(
            AccessStates::REQUIRED,
            self.attr(node, "required").is_some() || aria_true("aria-required"),
        );
        let invalid = self.tree.node(node).state.contains(ElementState::INVALID)
            && self.tree.node(node).state.contains(ElementState::USER_INTERACTED);
        let aria_invalid = aria("aria-invalid").is_some_and(|v| !v.is_empty() && !v.eq_ignore_ascii_case("false"));
        s.set(AccessStates::INVALID, invalid || aria_invalid);
        s.set(
            AccessStates::READ_ONLY,
            self.attr(node, "readonly").is_some() || aria_true("aria-readonly"),
        );
        let multiple = self.select_shape(node).is_some_and(|(_, m)| m) || aria_true("aria-multiselectable");
        s.set(AccessStates::MULTISELECTABLE, multiple);
        s.set(AccessStates::MODAL, aria_true("aria-modal") || self.is_modal(node));
        s.set(AccessStates::BUSY, aria_true("aria-busy"));
        s.set(AccessStates::PROTECTED, secret);

        n.live = match aria("aria-live").map(str::to_ascii_lowercase).as_deref() {
            Some("polite") => Some(Live::Polite),
            Some("assertive") => Some(Live::Assertive),
            Some("off") => Some(Live::Off),
            _ => match role {
                Role::Alert => Some(Live::Assertive),
                Role::Status | Role::Log => Some(Live::Polite),
                Role::Timer | Role::Marquee => Some(Live::Off),
                _ => None,
            },
        };
        n.atomic = match aria("aria-atomic").and_then(toggled) {
            Some(Toggled::True) => Some(true),
            Some(Toggled::False) => Some(false),
            _ => matches!(role, Role::Alert | Role::Status).then_some(true),
        };
        n.relevant = aria("aria-relevant").and_then(relevant);

        let token = |name: &str| aria(name).filter(|v| !v.is_empty()).map(str::to_ascii_lowercase);
        n.role_description = aria("aria-roledescription")
            .map(name::collapse)
            .filter(|v| !v.is_empty());
        let said = aria("aria-keyshortcuts").map(name::collapse).filter(|v| !v.is_empty());
        n.key_shortcuts = said.or_else(|| self.access_key_shortcuts(node));
        n.current = token("aria-current").filter(|v| v != "false");
        if n.current.is_none() && scrolled_to && role == Role::Link {
            n.current = Some("true".to_owned());
        }
        n.has_popup = token("aria-haspopup").filter(|v| v != "false");
        n.orientation = token("aria-orientation");
        if n.placeholder.is_none() {
            n.placeholder = aria("aria-placeholder").map(name::collapse);
        }
        let int = |name: &str| aria(name).and_then(|v| v.parse::<u32>().ok());
        n.position = int("aria-posinset").zip(int("aria-setsize"));
        let ids = |name: &str| -> Vec<NodeId> {
            aria(name)
                .map(|v| {
                    v.split_ascii_whitespace()
                        .filter_map(|id| self.element_by_id(id))
                        .collect()
                })
                .unwrap_or_default()
        };
        n.controls = ids("aria-controls");
        n.active_descendant = ids("aria-activedescendant")
            .first()
            .copied()
            .or_else(|| self.active_option(node));
        #[cfg(feature = "code-editor")]
        if n.active_descendant.is_none() {
            n.active_descendant = self.chosen_suggestion_row(node);
        }

        let drawn = self.option_drawn(node).unwrap_or(node);
        n.bounds = self.seen_rect(drawn, || self.around(drawn));
        if let Some(b) = n.bounds {
            let v = walk.view;
            let off = v.w > 0.0 && (b.right() <= v.x || b.x >= v.right() || b.bottom() <= v.y || b.y >= v.bottom());
            n.states.set(AccessStates::OFFSCREEN, off);
        }

        // Actions.
        let a = &mut n.actions;
        if !disabled {
            a.set(Actions::FOCUS, focusable);
            let clicks =
                (role.is_control() && !role.is_text_input() && !matches!(role, Role::Slider | Role::SpinButton))
                    || role == Role::Label;
            a.set(Actions::CLICK, clicks);
            a.set(Actions::SELECT, n.text.is_some());
            let editable = !n.states.contains(AccessStates::READ_ONLY)
                && (role.is_text_input() || matches!(role, Role::Slider | Role::SpinButton));
            // What's read of a long file isn't all of it, so it can't be put in the place of that.
            #[cfg(feature = "code-editor")]
            let whole = !self.is_long_code(node);
            #[cfg(not(feature = "code-editor"))]
            let whole = true;
            a.set(Actions::SET_VALUE, editable && whole && self.value(node).is_some());
            let steps = matches!(role, Role::Slider | Role::SpinButton) && n.range.is_some();
            a.set(Actions::INCREMENT, steps);
            a.set(Actions::DECREMENT, steps);
            if role == Role::ComboBox
                && let Some(open) = n.expanded
            {
                a.set(if open { Actions::COLLAPSE } else { Actions::EXPAND }, true);
            }
        }
        n.actions
            .set(Actions::SCROLL_INTO_VIEW, n.bounds.is_some() || self.left_out(node));
        n
    }

    /// The numeric value of a slider, a number field, or an element with `aria-valuenow`.
    pub(crate) fn access_range(&self, node: NodeId, tag: &str) -> Option<AccessRange> {
        let num = |name: &str| self.attr(node, name).and_then(|v| v.trim().parse::<f64>().ok());
        if let Some((min, max, step, value)) = self.range(node) {
            return Some(AccessRange {
                value,
                min: Some(min),
                max: Some(max),
                step: (step > 0.0).then_some(step),
            });
        }
        if tag == "input"
            && self
                .attr(node, "type")
                .is_some_and(|t| t.eq_ignore_ascii_case("number"))
        {
            let value = self.value(node).and_then(|v| v.trim().parse().ok())?;
            let step = match self.attr(node, "step").map(str::trim) {
                Some(s) if s.eq_ignore_ascii_case("any") => None,
                Some(s) => s.parse().ok().filter(|s: &f64| *s > 0.0).or(Some(1.0)),
                None => Some(1.0),
            };
            return Some(AccessRange {
                value,
                min: num("min"),
                max: num("max"),
                step,
            });
        }
        if let Some(value) =
            num("aria-valuenow").or_else(|| matches!(tag, "progress" | "meter").then(|| num("value")).flatten())
        {
            return Some(AccessRange {
                value,
                min: num("aria-valuemin").or_else(|| num("min")),
                max: num("aria-valuemax").or_else(|| num("max")),
                step: None,
            });
        }
        None
    }

    /// Acts on `node` for `user` as a screen reader, a test or an agent would: see [`AccessAction`]. What it did
    /// is logged as the same input would log it ([`Document::events`]), and returned as a key's outcome is:
    /// [`KeyOutcome::Activated`] for a button clicked, [`KeyOutcome::Edited`] for a value set, and so on;
    /// [`KeyOutcome::Ignored`] when the node doesn't take the action (it's disabled, or isn't that kind of
    /// control). Update the document to see what changed.
    pub fn access_action(&mut self, user: User, node: NodeId, action: AccessAction<'_>) -> KeyOutcome {
        let tree = self.access_node_for_action(user, node);
        let Some(n) = tree else { return KeyOutcome::Ignored };
        let can = |a: Actions| n.actions.contains(a);
        let out = match action {
            AccessAction::Focus if can(Actions::FOCUS) => {
                if self.focus(user, Some(node), FocusFrom::Keyboard).changed() || self.focused(user) == Some(node) {
                    KeyOutcome::Focused(node)
                } else {
                    KeyOutcome::Ignored
                }
            }
            AccessAction::Click if can(Actions::CLICK) => {
                let option = self.activate_option(node);
                match option.unwrap_or_else(|| self.activate(user, node)) {
                    KeyOutcome::Ignored => KeyOutcome::Activated(node),
                    out => out,
                }
            }
            AccessAction::SetValue(v) if can(Actions::SET_VALUE) => {
                // A code editor's user can undo it.
                let by = self.is_code_editor(node).then_some(user);
                if self.write_value(node, v, by).changed() {
                    KeyOutcome::Edited(node)
                } else {
                    KeyOutcome::Pressed
                }
            }
            // A slider the app made: its keys step it, as a browser has them do.
            AccessAction::Increment | AccessAction::Decrement
                if can(Actions::INCREMENT) && self.value(node).is_none() =>
            {
                if self.focused(user) != Some(node) && !self.focus(user, Some(node), FocusFrom::Keyboard).changed() {
                    return KeyOutcome::Ignored;
                }
                let up = action == AccessAction::Increment;
                let upright = self
                    .attr(node, "aria-orientation")
                    .is_some_and(|o| o.trim().eq_ignore_ascii_case("vertical"));
                let key = match (upright, up != self.reads_rtl(node)) {
                    (true, _) if up => Key::Up,
                    (true, _) => Key::Down,
                    (false, true) => Key::Right,
                    (false, false) => Key::Left,
                };
                self.nav_key_down(user, key, false, false).outcome
            }
            AccessAction::Increment | AccessAction::Decrement if can(Actions::INCREMENT) => {
                let r = n.range.unwrap_or(AccessRange {
                    value: 0.0,
                    min: None,
                    max: None,
                    step: None,
                });
                let step = r.step.unwrap_or_else(|| match (r.min, r.max) {
                    (Some(lo), Some(hi)) if hi > lo => (hi - lo) / 100.0,
                    _ => 1.0,
                });
                let up = action == AccessAction::Increment;
                let mut v = if up { r.value + step } else { r.value - step };
                if let Some(hi) = r.max {
                    v = v.min(hi);
                }
                if let Some(lo) = r.min {
                    v = v.max(lo);
                }
                if self.set_value(node, &format_number(v)).changed() {
                    KeyOutcome::Edited(node)
                } else {
                    KeyOutcome::Pressed
                }
            }
            AccessAction::ScrollIntoView if can(Actions::SCROLL_INTO_VIEW) => {
                let drawn = self.option_drawn(node).unwrap_or(node);
                match self.scroll_into_view(drawn) {
                    Some(_) => KeyOutcome::Scrolled(node),
                    None => KeyOutcome::Pressed,
                }
            }
            AccessAction::Select(to) if can(Actions::SELECT) => {
                if self.focused(user) != Some(node) {
                    self.focus(user, Some(node), FocusFrom::Keyboard);
                }
                if self.select_spoken(user, node, to) {
                    KeyOutcome::Caret(node)
                } else {
                    KeyOutcome::Pressed
                }
            }
            AccessAction::Expand | AccessAction::Collapse => {
                let open = action == AccessAction::Expand;
                match self.is_open(node).or(n.expanded) {
                    Some(now) if now != open && !n.states.contains(AccessStates::DISABLED) => self.activate(user, node),
                    Some(_) => KeyOutcome::Pressed,
                    None => KeyOutcome::Ignored,
                }
            }
            _ => KeyOutcome::Ignored,
        };
        self.user_changed(out);
        self.access_edits += u64::from(out != KeyOutcome::Ignored);
        let kind = match out {
            KeyOutcome::Activated(_) => Some(crate::document::EventKind::Activated),
            KeyOutcome::Edited(_) => Some(crate::document::EventKind::Edited),
            KeyOutcome::Focused(_) => Some(crate::document::EventKind::Focused),
            _ => None,
        };
        if let (Some(kind), KeyOutcome::Activated(at) | KeyOutcome::Edited(at) | KeyOutcome::Focused(at)) = (kind, out)
        {
            self.emit_event(crate::document::Event::new(user, at, kind));
        }
        out
    }

    /// The [`AccessNode`] `node` would be, for an action on it: `None` when it's hidden or not an element.
    fn access_node_for_action(&self, user: User, node: NodeId) -> Option<AccessNode> {
        let tag = self.tag_name(node)?;
        if self.access_hidden(node) {
            return None;
        }
        let role = self.element_role(node, tag).unwrap_or(Role::Generic);
        let walk = Walk {
            user,
            focused: self.focused(user),
            view: Rect::default(),
            owned: self.owned(),
        };
        let parent = self.tree.node(node).parent().unwrap_or(self.tree.root());
        Some(self.element_node(&walk, node, role, parent))
    }
}

/// Adds `n` to `tree`, its id to `out`; returns where it is.
fn push(tree: &mut AccessTree, n: AccessNode, out: &mut Vec<NodeId>) -> usize {
    let at = tree.nodes.len();
    tree.index.insert(n.node, at as u32);
    out.push(n.node);
    tree.nodes.push(n);
    at
}

/// An ARIA true/false/mixed value.
fn toggled(v: &str) -> Option<Toggled> {
    match v.trim().to_ascii_lowercase().as_str() {
        "true" => Some(Toggled::True),
        "false" => Some(Toggled::False),
        "mixed" => Some(Toggled::Mixed),
        _ => None,
    }
}

/// `aria-relevant`'s tokens; `None` when it has none that mean anything.
fn relevant(v: &str) -> Option<Relevant> {
    let mut out = Relevant::default();
    for token in v.split_ascii_whitespace() {
        match token.to_ascii_lowercase().as_str() {
            "additions" => out.set(Relevant::ADDITIONS, true),
            "removals" => out.set(Relevant::REMOVALS, true),
            "text" => out.set(Relevant::TEXT, true),
            "all" => {
                for f in [Relevant::ADDITIONS, Relevant::REMOVALS, Relevant::TEXT] {
                    out.set(f, true);
                }
            }
            _ => {}
        }
    }
    (out != Relevant::default()).then_some(out)
}

/// A number as a value attribute writes it: no `.0` on a whole number.
fn format_number(v: f64) -> String {
    if v.fract() == 0.0 && v.abs() < 1e15 {
        format!("{}", v as i64)
    } else {
        let s = format!("{v:.6}");
        s.trim_end_matches('0').trim_end_matches('.').to_owned()
    }
}
