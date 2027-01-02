//! Testing a page as its users use it: find controls by what they are and what they're called, click, type,
//! press keys and gamepad buttons, let time pass, and check what the page says, all through the same input a
//! host sends and the same tree a screen reader reads ([`Document::access_tree`]).
//!
//! ```
//! use ruin::Role;
//! use ruin::test::Page;
//!
//! let mut page = Page::new(r#"<body>
//!     <label for="name">Name</label> <input id="name">
//!     <input type="checkbox" id="agree"> <label for="agree">I agree</label>
//!     <button>Save</button>
//! </body>"#);
//! page.click(page.get(Role::TextInput, "Name"));
//! page.type_text("Ada");
//! page.click(page.get(Role::CheckBox, "I agree"));
//! let save = page.get(Role::Button, "Save");
//! page.click(save);
//! assert!(page.activated(save));
//! assert_eq!(page.node(page.get(Role::TextInput, "Name")).value.as_deref(), Some("Ada"));
//! page.assert_snapshot(r#"
//!     - label "Name"
//!     - textbox "Name" [value="Ada"]
//!     - checkbox "I agree" [checked]
//!     - label "I agree"
//!     - button "Save" [focused]
//! "#);
//! ```
//!
//! A [`Page`] updates its document after every step, so what it finds and checks is always the live frame's.
//! Nothing here needs a window, a GPU or a thread: tests run as fast as the document does.
//!
//! For a renderer of your own, a [`Drawing`] is what it drew, compared with what Ruin's CPU renderer does by the
//! rule Ruin's own GPU renderer is held to, and [`PAGES`] are pages that are hard to draw right.

use std::path::Path;

use crate::document::{
    AccessAction, AccessNode, AccessTree, Button, Document, Event, EventKind, Image, Input, Key, KeyEvent, KeyOutcome,
    Modifiers, PadButton, Pointer, Role, User, Viewport,
};
use crate::dom::NodeId;

mod drawing;
mod pages;

pub use drawing::{Comparison, Drawing, MAX_OFF, Pixels, ROUNDING, Spot};
pub use pages::{PAGES, Step, TestPage};

/// A page under test: a [`Document`], the viewport it's laid out in, the clock, and the events its input made.
/// See the [module](self) for an example.
pub struct Page {
    doc: Document,
    viewport: Viewport,
    user: User,
    time: f64,
    /// The events of the steps since [`Page::take_events`] last took them.
    events: Vec<Event>,
}

impl Page {
    /// The page `html`, laid out 800 by 600.
    pub fn new(html: &str) -> Page {
        Page::from_document(Document::from_html("test.html", html))
    }

    /// The page in file `path`, with the style sheets, images and fonts beside it ([`Document::open`]).
    pub fn open(path: impl AsRef<Path>) -> std::io::Result<Page> {
        Ok(Page::from_document(Document::open(path)?))
    }

    /// A page of a document made some other way: by `im`, by edits from Rust.
    pub fn from_document(mut doc: Document) -> Page {
        doc.set_event_log(true);
        let mut page = Page {
            doc,
            viewport: Viewport {
                width: 800.0,
                height: 600.0,
                auto_height: false,
            },
            user: User::FIRST,
            time: 0.0,
            events: Vec::new(),
        };
        page.settle();
        page
    }

    /// The page laid out at `width` by `height` instead.
    pub fn with_size(mut self, width: f32, height: f32) -> Page {
        self.resize(width, height);
        self
    }

    /// Lays the page out at `width` by `height`.
    pub fn resize(&mut self, width: f32, height: f32) {
        self.viewport.width = width;
        self.viewport.height = height;
        self.settle();
    }

    /// Acts as `user` from now on: each user has their own pointer and focus.
    pub fn as_user(&mut self, user: User) -> &mut Page {
        self.user = user;
        self
    }

    pub fn document(&self) -> &Document {
        &self.doc
    }

    /// The document, to change from Rust; the next step (or [`Page::settle`]) updates it.
    pub fn document_mut(&mut self) -> &mut Document {
        &mut self.doc
    }

    /// Updates the document after changes made through [`Page::document_mut`], keeping their events.
    pub fn settle(&mut self) {
        self.events.extend_from_slice(self.doc.events());
        self.doc.update(self.viewport);
    }

    /// A frame of an app, as a window runs one: `app` is given the page and the events since the last, and then the page is
    /// updated. What the app did to the page itself, such as opening a dialog, makes events too, which it reads in
    /// [`Document::events`] then and there, if it has a use for them. They aren't among the next frame's, as in a window.
    ///
    /// ```
    /// # use ruin::test::Page;
    /// # use ruin::{EventKind, Role};
    /// let mut page = Page::new("<button>Play</button><p id=said></p>");
    /// page.click(page.get(Role::Button, "Play"));
    /// page.frame(|doc, events| {
    ///     if events.iter().any(|e| e.kind == EventKind::Activated) {
    ///         let said = doc.element_by_id("said").unwrap();
    ///         doc.set_text(said, "Playing");
    ///     }
    /// });
    /// page.get_by_text("Playing");
    /// ```
    pub fn frame(&mut self, app: impl FnOnce(&mut Document, &[Event])) {
        self.events.extend_from_slice(self.doc.events());
        let events = self.take_events();
        self.doc.set_viewport(self.viewport);
        app(&mut self.doc, &events);
        self.doc.update(self.viewport);
    }

    /// The page as assistive technology sees it now.
    pub fn tree(&self) -> AccessTree {
        self.doc.access_tree(self.user)
    }

    /// The tree as text ([`AccessTree::snapshot`]), without its root.
    pub fn snapshot(&self) -> String {
        let s = self.tree().snapshot();
        let body: Vec<_> = s.lines().skip(1).map(|l| l.strip_prefix("  ").unwrap_or(l)).collect();
        body.join("\n") + "\n"
    }

    /// Fails unless the [snapshot](Page::snapshot) is `expected`, compared line by line with each line's
    /// indentation relative to the first's, so `expected` can be indented as the test is.
    #[track_caller]
    pub fn assert_snapshot(&self, expected: &str) {
        let want = dedent(expected);
        let got = self.snapshot();
        if want.trim_end() != got.trim_end() {
            panic!("the page isn't as expected\n--- expected\n{want}--- got\n{got}");
        }
    }

    /// The first node with `role` and name `name`, if any.
    pub fn query(&self, role: Role, name: &str) -> Option<NodeId> {
        self.tree().find(role, name).map(|n| n.node)
    }

    /// The first node with `role` and name `name`. Fails, showing what's on the page, when there's none.
    #[track_caller]
    pub fn get(&self, role: Role, name: &str) -> NodeId {
        self.query(role, name)
            .unwrap_or_else(|| panic!("no {} {name:?} on the page:\n{}", role.name(), self.snapshot()))
    }

    /// The first element whose name is `text`, or whose text is `text` (the innermost such element): a button, a
    /// heading, a paragraph. Whitespace is collapsed on both sides. Fails, showing what's on the page, when there's
    /// none.
    #[track_caller]
    pub fn get_by_text(&self, text: &str) -> NodeId {
        let tree = self.tree();
        let words = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");
        let want = words(text);
        let owned = self.doc.owned();
        let says = |n: &AccessNode| {
            n.name == want
                || (n.role != Role::StaticText && words(&self.doc.content_text(&owned, n.node, 8, false)) == want)
        };
        let Some(mut at) = tree.iter().skip(1).find(|n| says(n)) else {
            panic!("nothing says {text:?} on the page:\n{}", self.snapshot());
        };
        // An element whose text is all one child's: the child is the one meant.
        while let Some(c) = at
            .children
            .iter()
            .filter_map(|&c| tree.get(c))
            .find(|c| c.role != Role::StaticText && says(c))
        {
            at = c;
        }
        if at.role == Role::StaticText {
            at.parent.unwrap_or(at.node)
        } else {
            at.node
        }
    }

    /// The first control a label or `aria-label` names `label`. Fails, showing what's on the page, when there's
    /// none.
    #[track_caller]
    pub fn get_by_label(&self, label: &str) -> NodeId {
        let tree = self.tree();
        let want = label.split_whitespace().collect::<Vec<_>>().join(" ");
        tree.iter()
            .find(|n| n.role.is_control() && n.name == want)
            .map(|n| n.node)
            .unwrap_or_else(|| panic!("no control labelled {label:?} on the page:\n{}", self.snapshot()))
    }

    /// What `node` is to assistive technology now. Fails when it isn't in the tree.
    #[track_caller]
    pub fn node(&self, node: NodeId) -> AccessNode {
        self.tree()
            .get(node)
            .cloned()
            .unwrap_or_else(|| panic!("{node:?} isn't on the page:\n{}", self.snapshot()))
    }

    /// The middle of where `node` is drawn, where a pointer would press it. Fails when it isn't drawn, or
    /// something else is drawn over it there.
    #[track_caller]
    pub fn point_of(&self, node: NodeId) -> (f32, f32) {
        let Some(r) = self.doc.drawn_rect(node) else {
            panic!("{node:?} isn't drawn:\n{}", self.snapshot());
        };
        let (x, y) = (r.x + r.w / 2.0, r.y + r.h / 2.0);
        let hit = self.doc.hit_test(x, y);
        let inside = hit.is_some_and(|h| h == node || self.doc.tree().is_inside(h, node));
        if !inside {
            let what = hit
                .and_then(|h| self.doc.tree().element(h))
                .map(|e| self.doc.atoms().name(e.tag).to_owned());
            panic!(
                "{node:?} can't be pressed at ({x}, {y}): {} is there",
                what.map_or("nothing".to_owned(), |t| format!("a <{t}>"))
            );
        }
        (x, y)
    }

    /// Moves the mouse over `node`, and presses and lets go of its primary button there. Fails when `node`
    /// can't be pressed (see [`Page::point_of`]).
    #[track_caller]
    pub fn click(&mut self, node: NodeId) {
        let (x, y) = self.point_of(node);
        self.click_at(x, y);
    }

    /// Moves the mouse to `(x, y)` on the page, and clicks there.
    pub fn click_at(&mut self, x: f32, y: f32) {
        let p = self.pointer(Pointer::mouse(x, y));
        self.input(Input::PointerMove(p));
        self.input(Input::PointerDown {
            pointer: p,
            button: Button::Primary,
        });
        self.input(Input::PointerUp {
            pointer: p,
            button: Button::Primary,
        });
    }

    /// Touches `node` and lifts the finger. Fails when `node` can't be pressed (see [`Page::point_of`]).
    #[track_caller]
    pub fn tap(&mut self, node: NodeId) {
        let (x, y) = self.point_of(node);
        let p = self.pointer(Pointer::touch(1, x, y));
        self.input(Input::PointerDown {
            pointer: p,
            button: Button::Primary,
        });
        self.input(Input::PointerUp {
            pointer: p,
            button: Button::Primary,
        });
    }

    /// Moves the mouse over `node`. Fails when `node` can't be pressed (see [`Page::point_of`]).
    #[track_caller]
    pub fn hover(&mut self, node: NodeId) {
        let (x, y) = self.point_of(node);
        let p = self.pointer(Pointer::mouse(x, y));
        self.input(Input::PointerMove(p));
    }

    /// Scrolls what's under the mouse by `(dx, dy)` pixels.
    pub fn wheel(&mut self, dx: f32, dy: f32) {
        self.input(Input::Wheel { dx, dy });
    }

    /// Types `text` into what has the focus, as committed text from the keyboard.
    pub fn type_text(&mut self, text: &str) {
        self.input(Input::Text(text));
    }

    /// Presses and lets go of the key named `key`, as the UI Events spec names it (`"Enter"`, `"Tab"`,
    /// `"ArrowDown"`, `"Escape"`, `"a"`), with `mods` held.
    pub fn press_with(&mut self, key: &str, mods: Modifiers) {
        let code = key_code(key);
        self.input(Input::Key(KeyEvent::down(key, &code).with_mods(mods)));
        self.input(Input::Key(KeyEvent::up(key, &code).with_mods(mods)));
    }

    /// Presses and lets go of the key named `key`: see [`Page::press_with`].
    pub fn press(&mut self, key: &str) {
        self.press_with(key, Modifiers::NONE);
    }

    /// Presses and lets go of navigation key `key`, as a host without a keyboard's names sends it.
    pub fn nav(&mut self, key: Key) {
        self.input(Input::Nav {
            key,
            down: true,
            shift: false,
        });
        self.input(Input::Nav {
            key,
            down: false,
            shift: false,
        });
    }

    /// Presses and lets go of gamepad button `button`.
    pub fn pad(&mut self, button: PadButton) {
        self.input(Input::Pad { button, down: true });
        self.input(Input::Pad { button, down: false });
    }

    /// Does `action` to `node` as a screen reader would ([`Document::access_action`]), and returns what it did.
    pub fn act(&mut self, node: NodeId, action: AccessAction<'_>) -> KeyOutcome {
        let out = self.doc.access_action(self.user, node, action);
        self.settle();
        out
    }

    /// Moves the focus to `node`, as the keyboard would.
    #[track_caller]
    pub fn focus(&mut self, node: NodeId) {
        if self.act(node, AccessAction::Focus) == KeyOutcome::Ignored {
            panic!("{node:?} can't take the focus:\n{}", self.snapshot());
        }
    }

    /// What has the focus: see [`AccessTree::focus`].
    pub fn focused(&self) -> Option<NodeId> {
        self.tree().focus()
    }

    /// Lets `seconds` pass on the document's clock, so transitions, animations and timers move on.
    pub fn advance(&mut self, seconds: f64) {
        self.time += seconds;
        self.doc.set_time(self.time);
        self.settle();
    }

    /// The events the steps since the last call made, in order, taking them.
    pub fn take_events(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.events)
    }

    /// The events the steps so far made, since [`Page::take_events`] last took them.
    pub fn events(&self) -> &[Event] {
        &self.events
    }

    /// Whether `node` was activated (a click, Enter, a pad's confirm) since [`Page::take_events`] last took the
    /// events.
    pub fn activated(&self, node: NodeId) -> bool {
        self.events
            .iter()
            .any(|e| e.node == node && e.kind == EventKind::Activated)
    }

    /// Whether `node` was edited (typed in, toggled, moved) since [`Page::take_events`] last took the events.
    pub fn edited(&self, node: NodeId) -> bool {
        self.events
            .iter()
            .any(|e| e.node == node && e.kind == EventKind::Edited)
    }

    /// The page drawn on the CPU at one device pixel per CSS pixel: the reference every renderer matches.
    pub fn render(&mut self) -> Image {
        let list = self.doc.current().map(|f| f.display_list.clone()).unwrap_or_default();
        crate::paint::cpu::render(&list, self.doc.engine_mut())
    }

    fn pointer(&self, mut p: Pointer) -> Pointer {
        p.time = self.time;
        p
    }

    fn input(&mut self, input: Input<'_>) {
        self.doc.input(self.user, input);
        self.settle();
    }
}

/// The UI Events code of the key `key` names on a US layout: `KeyA` for `a`, `Digit1` for `1`, and the name
/// itself for the named keys.
fn key_code(key: &str) -> String {
    let mut chars = key.chars();
    match (chars.next(), chars.next()) {
        (Some(c), None) if c.is_ascii_alphabetic() => format!("Key{}", c.to_ascii_uppercase()),
        (Some(c), None) if c.is_ascii_digit() => format!("Digit{c}"),
        (Some(' '), None) => "Space".into(),
        _ => key.into(),
    }
}

/// `s` without its first and last blank lines and with the first line's indentation taken off every line.
fn dedent(s: &str) -> String {
    let lines: Vec<&str> = s.lines().skip_while(|l| l.trim().is_empty()).collect();
    let indent = lines.first().map_or(0, |l| l.len() - l.trim_start().len());
    let mut out = String::new();
    for l in lines
        .iter()
        .rev()
        .skip_while(|l| l.trim().is_empty())
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
    {
        out.push_str(l.get(indent..).unwrap_or(l.trim_start()));
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests;
