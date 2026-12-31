//! An element with what a program does to it on it ([`Document::element`]), and a name for one that can be kept
//! ([`ElementRef`]).

use std::fmt;
use std::sync::atomic::Ordering;

use super::{
    Document, EditError, ElementState, FocusFrom, NodeId, Rect, StyleError, Template, TextInputHints, Translate, User,
};
use crate::atomic::AtomicU64;
use crate::dom::NodeKind;
use crate::{Change, SetError};

/// The attribute that tells the rows of a list apart: `data-key`, which `data-for` puts on each row it makes.
const KEY: &str = "data-key";

/// An element by its name, to keep in a variable: it's found again when the page was loaded again, or the element was
/// taken away and made anew.
///
/// ```
/// use ruin::{Change, Document, ElementRef};
///
/// let play = ElementRef::id("play");
/// let mut doc = Document::from_html("menu.html", "<button id=play>Play</button>");
/// assert_eq!(play.of(&mut doc).set_text("Resume"), Change::Changed);
///
/// // The page is another one now, and the button isn't where it was.
/// doc = Document::from_html("menu.html", "<button id=quit>Quit</button><button id=play>Play</button>");
/// assert_eq!(play.of(&mut doc).set_text("Resume"), Change::Changed);
/// assert_eq!(play.of(&mut doc).text(), "Resume");
///
/// // A page that has none is no error: nothing's there to read, and what's set fails.
/// doc = Document::from_html("menu.html", "<p>Loading</p>");
/// assert!(!play.of(&mut doc).exists());
/// assert!(play.of(&mut doc).set_text("Resume").failed());
/// ```
///
/// It remembers which element it found, so finding that again costs next to nothing. The page is searched only when
/// that one is gone or has another name now, and each time while there's none. One can be used with several pages, though it
/// searches each time it's used with another than the last.
///
/// For something that may be any element, keep a [`NodeId`]: it names that one element, and nothing once it's gone.
pub struct ElementRef {
    id: Box<str>,
    key: Option<Box<str>>,
    /// [`NodeId::to_bits`] of the element it was last, or 0.
    last: AtomicU64,
}

impl ElementRef {
    /// The element with this `id`.
    pub fn id(id: impl Into<Box<str>>) -> ElementRef {
        ElementRef {
            id: id.into(),
            key: None,
            last: AtomicU64::new(0),
        }
    }

    /// The row with this key in the list with the `id` `list`: `<ul id="shop">` with
    /// `<li data-for="item in shop" data-key="item.name">` in it. A key that's a number is written as `{{ }}` shows it.
    ///
    /// ```
    /// use ruin::{Document, ElementRef};
    ///
    /// let mut doc = Document::from_html("shop.html", "<ul id=shop><li data-key=7>Sword<li data-key=potion>Potion</ul>");
    /// assert_eq!(ElementRef::row("shop", "potion").of(&mut doc).text(), "Potion");
    /// assert_eq!(ElementRef::row("shop", 7).of(&mut doc).text(), "Sword");
    /// ```
    pub fn row(list: impl Into<Box<str>>, key: impl fmt::Display) -> ElementRef {
        ElementRef {
            id: list.into(),
            key: Some(key.to_string().into()),
            last: AtomicU64::new(0),
        }
    }

    /// The element in `doc`, to read and change, as [`Document::element`] gives it.
    pub fn of<'a>(&self, doc: &'a mut Document) -> ElementMut<'a> {
        doc.element(self)
    }

    /// Which element it is in `doc`: `None` while there's none.
    pub fn find(&self, doc: &Document) -> Option<NodeId> {
        let last = NodeId::from_bits(self.last.load(Ordering::Relaxed));
        let found = doc.find_element(&self.id, self.key.as_deref(), last);
        if found != last {
            self.last.store(found.map_or(0, NodeId::to_bits), Ordering::Relaxed);
        }
        found
    }
}

impl Clone for ElementRef {
    fn clone(&self) -> ElementRef {
        ElementRef {
            id: self.id.clone(),
            key: self.key.clone(),
            last: AtomicU64::new(self.last.load(Ordering::Relaxed)),
        }
    }
}

/// Two are equal when they name the same: what each found last doesn't count.
impl PartialEq for ElementRef {
    fn eq(&self, other: &ElementRef) -> bool {
        (&self.id, &self.key) == (&other.id, &other.key)
    }
}

impl Eq for ElementRef {}

impl std::hash::Hash for ElementRef {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        (&self.id, &self.key).hash(state);
    }
}

impl fmt::Debug for ElementRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.key {
            Some(key) => write!(f, "ElementRef::row({:?}, {key:?})", self.id),
            None => write!(f, "ElementRef::id({:?})", self.id),
        }
    }
}

/// What [`Document::element`] takes: an `id`, an [`ElementRef`], or a [`NodeId`].
pub trait Which: sealed::Sealed {
    #[doc(hidden)]
    fn which(self, doc: &Document) -> Option<NodeId>;
}

mod sealed {
    pub trait Sealed {}
    impl Sealed for &str {}
    impl Sealed for &super::ElementRef {}
    impl Sealed for super::NodeId {}
    impl Sealed for Option<super::NodeId> {}
}

impl Which for &str {
    fn which(self, doc: &Document) -> Option<NodeId> {
        doc.element_by_id(self)
    }
}

impl Which for &ElementRef {
    fn which(self, doc: &Document) -> Option<NodeId> {
        self.find(doc)
    }
}

impl Which for NodeId {
    fn which(self, doc: &Document) -> Option<NodeId> {
        doc.tree().get(self).map(|_| self)
    }
}

/// As an event's or a search's answer: `None` is an element that's gone.
impl Which for Option<NodeId> {
    fn which(self, doc: &Document) -> Option<NodeId> {
        self.and_then(|n| n.which(doc))
    }
}

impl Document {
    /// An element, with what a program does to it on it. `which` is its `id`, an [`ElementRef`], or a [`NodeId`].
    ///
    /// ```
    /// use ruin::{Change, Document, SetError};
    ///
    /// let mut doc = Document::from_html("hud.html", "<div id=health><b id=amount>100</b></div>");
    /// assert_eq!(doc.element("amount").set_text("64"), Change::Changed);
    ///
    /// let mut health = doc.element("health");
    /// health.set_class("low", true);
    /// health.set_style("width", Some("64%"));
    /// assert_eq!(health.text(), "64");
    ///
    /// // One that isn't there is no panic: what's set on it fails, and says so.
    /// assert_eq!(doc.element("helth").set_text("64"), Change::Failed(SetError::Gone));
    /// ```
    ///
    /// It holds the document for as long as it's used, so there's one at a time. The document's own methods do the same with a
    /// [`NodeId`], for a program that works with many: [`ElementMut::node`] is this one's.
    pub fn element(&mut self, which: impl Which) -> ElementMut<'_> {
        let node = which.which(self);
        ElementMut { doc: self, node }
    }

    /// The row with `key` in the list with the `id` `list`: the first element in it whose `data-key` is `key`, which
    /// `data-for` puts on each row when the list has a `data-key`. [`ElementRef::row`] keeps it.
    pub fn row_by_key(&self, list: &str, key: &str) -> Option<NodeId> {
        self.find_element(list, Some(key), None)
    }

    /// The element with `id`, or the row with `key` in it. `last` is what the answer was before: when that's still so, it
    /// is without a search.
    #[doc(hidden)]
    pub fn find_element(&self, id: &str, key: Option<&str>, last: Option<NodeId>) -> Option<NodeId> {
        let has_id = |n: NodeId| self.id(n) == Some(id);
        let Some(key) = key else {
            return last.filter(|&n| has_id(n)).or_else(|| self.element_by_id(id));
        };
        let has_key = |n: NodeId| self.attr(n, KEY) == Some(key);
        let still = |&n: &NodeId| has_key(n) && self.tree().ancestors(n).any(has_id);
        last.filter(still).or_else(|| {
            let list = self.element_by_id(id)?;
            self.tree().descendants(list).find(|&n| n != list && has_key(n))
        })
    }

    /// All the text in `node`, in the order of the page: as it's written, not what a field holds ([`Document::value`]).
    pub fn text_content(&self, node: NodeId) -> String {
        let mut text = String::new();
        if self.tree().get(node).is_some() {
            for n in self.tree().descendants(node) {
                if let NodeKind::Text(t) = &self.tree().node(n).kind {
                    text.push_str(t);
                }
            }
        }
        text
    }
}

/// An element of a [`Document`], with what a program does to it on it: see [`Document::element`].
///
/// When there's no such element, or it was removed, there's nothing to read, and setting something fails with
/// [`SetError::Gone`]. What isn't here is on the document, with [`ElementMut::node`].
pub struct ElementMut<'a> {
    doc: &'a mut Document,
    node: Option<NodeId>,
}

impl fmt::Debug for ElementMut<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.live() {
            Some(n) => write!(f, "ElementMut({})", self.doc.selector(n)),
            None => f.write_str("ElementMut(gone)"),
        }
    }
}

impl ElementMut<'_> {
    /// Which element it is, for the document's own methods: `None` when it's gone or never was there.
    pub fn node(&self) -> Option<NodeId> {
        self.live()
    }

    /// Whether it's there.
    pub fn exists(&self) -> bool {
        self.live().is_some()
    }

    /// The document it's of.
    pub fn document(&mut self) -> &mut Document {
        self.doc
    }

    fn live(&self) -> Option<NodeId> {
        self.node.filter(|&n| self.doc.tree().get(n).is_some())
    }

    /// Its `id`.
    pub fn id(&self) -> Option<&str> {
        self.doc.id(self.live()?)
    }

    /// An attribute, `None` when it has none of that name.
    pub fn attr(&self, name: &str) -> Option<&str> {
        self.doc.attr(self.live()?, name)
    }

    /// Whether it has a class.
    pub fn has_class(&self, class: &str) -> bool {
        self.attr("class")
            .is_some_and(|c| c.split_ascii_whitespace().any(|c| c == class))
    }

    /// All the text in it: [`Document::text_content`]. Empty when it's gone.
    pub fn text(&self) -> String {
        self.live().map_or_else(String::new, |n| self.doc.text_content(n))
    }

    /// Where it is in the page since the last update, before any transform: [`Document::element_rect`].
    pub fn rect(&self) -> Option<Rect> {
        self.doc.element_rect(self.live()?)
    }

    /// What it's in.
    pub fn parent(&self) -> Option<NodeId> {
        self.doc.tree().get(self.live()?)?.parent()
    }

    /// The elements directly in it, in the order of the page.
    pub fn children(&self) -> impl Iterator<Item = NodeId> + '_ {
        let tree = self.doc.tree();
        let all = self.live().into_iter().flat_map(|n| tree.children(n));
        all.filter(|&n| tree.element(n).is_some())
    }

    /// Whether `user`'s focus is on it.
    pub fn is_focused(&self, user: User) -> bool {
        self.live().is_some_and(|n| self.doc.focused(user) == Some(n))
    }

    /// Puts `user`'s focus on it: [`Document::focus`].
    pub fn focus(&mut self, user: User) -> Change {
        match self.live() {
            Some(node) => self.doc.focus(user, Some(node), FocusFrom::Script),
            None => Change::Failed(SetError::Gone),
        }
    }

    /// Puts markup in it, after what's there, and returns the nodes it made: [`Document::insert_html`].
    pub fn append_html(&mut self, html: &str) -> Result<Vec<NodeId>, EditError> {
        let node = self.live().ok_or(EditError::Stale)?;
        self.doc.insert_html(node, None, html)
    }

    /// Puts a copy of a template in it, after what's there, and returns it: [`Document::insert_template`].
    pub fn append_template(&mut self, template: &Template) -> Result<NodeId, EditError> {
        let node = self.live().ok_or(EditError::Stale)?;
        self.doc.insert_template(node, None, template)
    }

    /// Takes it out of the page with what's in it: [`Document::remove`].
    pub fn remove(self) -> Result<(), EditError> {
        let node = self.live().ok_or(EditError::Stale)?;
        self.doc.remove(node)
    }

    /// Sets its text, in place of all that was in it: [`Document::set_text`].
    pub fn set_text(&mut self, text: &str) -> Change {
        match self.live() {
            Some(node) => self.doc.set_text(node, text),
            None => Change::Failed(SetError::Gone),
        }
    }

    /// Sets an attribute, or takes it away with `None`: [`Document::set_attr`].
    pub fn set_attr(&mut self, name: &str, value: Option<&str>) -> Change {
        match self.live() {
            Some(node) => self.doc.set_attr(node, name, value),
            None => Change::Failed(SetError::Gone),
        }
    }

    /// Adds or removes a class: [`Document::set_class`].
    pub fn set_class(&mut self, class: &str, on: bool) -> Change {
        match self.live() {
            Some(node) => self.doc.set_class(node, class, on),
            None => Change::Failed(SetError::Gone),
        }
    }

    /// Sets one CSS property of its own, or takes it away with `None`: [`Document::set_style`].
    pub fn set_style(&mut self, property: &str, value: Option<&str>) -> Change<StyleError> {
        match self.live() {
            Some(node) => self.doc.set_style(node, property, value),
            None => Change::Failed(StyleError::StaleNode),
        }
    }

    /// Turns a state such as `:disabled` on or off: [`Document::set_state`].
    pub fn set_state(&mut self, state: ElementState, on: bool) -> Change {
        match self.live() {
            Some(node) => self.doc.set_state(node, state, on),
            None => Change::Failed(SetError::Gone),
        }
    }

    /// Turns a state of the app's own, `:state(name)`, on or off: [`Document::set_custom_state`].
    pub fn set_custom_state(&mut self, state: &str, on: bool) -> Change {
        match self.live() {
            Some(node) => self.doc.set_custom_state(node, state, on),
            None => Change::Failed(SetError::Gone),
        }
    }

    /// Whether a state of the app's own is on.
    pub fn has_custom_state(&self, state: &str) -> bool {
        match self.live() {
            Some(node) => self.doc.has_custom_state(node, state),
            None => false,
        }
    }

    /// Sets what a text field, slider or select holds: [`Document::set_value`].
    pub fn set_value(&mut self, value: &str) -> Change {
        match self.live() {
            Some(node) => self.doc.set_value(node, value),
            None => Change::Failed(SetError::Gone),
        }
    }

    /// What a text field, slider or select holds: `None` for anything else.
    pub fn value(&self) -> Option<&str> {
        self.doc.value(self.live()?)
    }

    /// Checks or unchecks a checkbox or radio button: [`Document::set_checked`].
    pub fn set_checked(&mut self, on: bool) -> Change {
        match self.live() {
            Some(node) => self.doc.set_checked(node, on),
            None => Change::Failed(SetError::Gone),
        }
    }

    /// Whether a checkbox or radio button is checked: `None` for anything else.
    pub fn checked(&self) -> Option<bool> {
        self.doc.checked(self.live()?)
    }

    /// Shows a checkbox as neither checked nor not: [`Document::set_indeterminate`].
    pub fn set_indeterminate(&mut self, on: bool) -> Change {
        match self.live() {
            Some(node) => self.doc.set_indeterminate(node, on),
            None => Change::Failed(SetError::Gone),
        }
    }

    /// Whether a checkbox is shown as neither checked nor not: `None` for anything else.
    pub fn indeterminate(&self) -> Option<bool> {
        self.doc.indeterminate(self.live()?)
    }

    /// Whether what a control holds is what it asks for: [`Document::is_valid`].
    pub fn is_valid(&self) -> Option<bool> {
        self.doc.is_valid(self.live()?)
    }

    /// Sets what an on-screen keyboard is told of a text field: [`Document::set_input_hints`].
    pub fn set_input_hints(&mut self, hints: TextInputHints) -> Change {
        match self.live() {
            Some(node) => self.doc.set_input_hints(node, hints),
            None => Change::Failed(SetError::Gone),
        }
    }

    /// Selects this `<option>`: [`Document::select_option`].
    pub fn select_option(&mut self) -> Change {
        match self.live() {
            Some(node) => self.doc.select_option(node),
            None => Change::Failed(SetError::Gone),
        }
    }

    /// The option a `<select>` has selected.
    pub fn selected_option(&self) -> Option<NodeId> {
        self.doc.selected_option(self.live()?)
    }

    /// Scrolls what's in it to an offset: [`Document::scroll_to`].
    pub fn scroll_to(&mut self, offset: (f32, f32)) -> Change {
        match self.live() {
            Some(node) => self.doc.scroll_to(node, offset),
            None => Change::Failed(SetError::Gone),
        }
    }

    /// How far what's in it is scrolled.
    pub fn scroll_offset(&self) -> (f32, f32) {
        match self.live() {
            Some(node) => self.doc.scroll_offset(node),
            None => (0.0, 0.0),
        }
    }

    /// Scrolls what it's in so that it shows: [`Document::scroll_into_view`].
    pub fn scroll_into_view(&mut self) -> Option<Rect> {
        self.doc.scroll_into_view(self.live()?)
    }

    /// Draws it away from its place, without laying the page out: [`Document::set_offset`].
    pub fn set_offset(&mut self, offset: Option<Translate>) -> Change {
        match self.live() {
            Some(node) => self.doc.set_offset(node, offset),
            None => Change::Failed(SetError::Gone),
        }
    }

    /// Starts its CSS animations again: [`Document::restart_animations`].
    pub fn restart_animations(&mut self) -> bool {
        match self.live() {
            Some(node) => self.doc.restart_animations(node),
            None => false,
        }
    }

    /// Opens this `<dialog>` over the page: [`Document::show_modal`].
    pub fn show_modal(&mut self, user: User) -> Change {
        match self.live() {
            Some(node) => self.doc.show_modal(user, node),
            None => Change::Failed(SetError::Gone),
        }
    }

    /// Opens this `<dialog>` in the page: [`Document::show_dialog`].
    pub fn show_dialog(&mut self, user: User) -> Change {
        match self.live() {
            Some(node) => self.doc.show_dialog(user, node),
            None => Change::Failed(SetError::Gone),
        }
    }

    /// Closes this `<dialog>`: [`Document::close_dialog`].
    pub fn close_dialog(&mut self, user: User, value: Option<&str>) -> Change {
        match self.live() {
            Some(node) => self.doc.close_dialog(user, node, value),
            None => Change::Failed(SetError::Gone),
        }
    }

    /// Shows this popover: [`Document::show_popover`].
    pub fn show_popover(&mut self, user: User, invoker: Option<NodeId>) -> Change {
        match self.live() {
            Some(node) => self.doc.show_popover(user, node, invoker),
            None => Change::Failed(SetError::Gone),
        }
    }

    /// Hides this popover: [`Document::hide_popover`].
    pub fn hide_popover(&mut self, user: User) -> Change {
        match self.live() {
            Some(node) => self.doc.hide_popover(user, node),
            None => Change::Failed(SetError::Gone),
        }
    }

    /// Whether this popover is shown.
    pub fn is_popover_open(&self) -> bool {
        match self.live() {
            Some(node) => self.doc.is_popover_open(node),
            None => false,
        }
    }

    /// Raises an event of the app's own on it: [`Document::emit`].
    pub fn emit(&mut self, user: User, name: &str, detail: &str) -> bool {
        match self.live() {
            Some(node) => self.doc.emit(user, node, name, detail),
            None => false,
        }
    }
}
