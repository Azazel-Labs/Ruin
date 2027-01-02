//! Matching what a front end builds now with what it built before: what every way of writing Ruin that says its whole
//! page again, each frame or when something changes, needs.
//!
//! A front end tells a [`Reconciler`] the page from top to bottom, as calls: [`open`](Reconciler::open) an element,
//! what's in it, [`close`](Reconciler::close). Each element is matched with the last build's, and only what differs is
//! changed in the [`Document`]: building the same page again changes nothing, and the next update draws nothing. An
//! element that's matched is the same node as before, so it keeps its focus, scroll offset, typed text, hover and
//! transitions.
//!
//! ```
//! use ruin::reconcile::{Element, Reconciler};
//! use ruin::{Change, Document};
//!
//! let mut doc = Document::from_html("shop.html", "<body></body>");
//! let mut page = Reconciler::new(doc.body().unwrap());
//! let mut build = |doc: &mut Document, items: &[(u64, &str)]| {
//!     page.begin(doc)?;
//!     page.open(doc, &Element::new("ul").attrs(&[("class", "shop")]))?;
//!     for (id, name) in items {
//!         page.open(doc, &Element::new("li").key(*id))?;
//!         page.text(doc, name)?;
//!         page.close(doc);
//!     }
//!     page.close(doc);
//!     Ok::<Change, ruin::document::EditError>(page.end(doc))
//! };
//! assert_eq!(build(&mut doc, &[(1, "Sword"), (2, "Potion")]), Ok(Change::Changed));
//! assert_eq!(build(&mut doc, &[(1, "Sword"), (2, "Potion")]), Ok(Change::Unchanged));
//! // The potion's `li` is moved, not made again.
//! assert_eq!(build(&mut doc, &[(2, "Potion"), (1, "Sword")]), Ok(Change::Changed));
//! ```
//!
//! # What's matched with what
//!
//! An element with a [key](Element::key) is matched with the last build's of the same tag and key in the same parent,
//! wherever it was among the others. One without is matched by its place: the third `li` without a key with the third
//! `li` without one. So give the items of a list keys, and what's there only at times when others like it follow.
//!
//! # What's the front end's and what's the page's
//!
//! An attribute or a text is set when what the front end says differs from what *it* last said, so one that the app sets
//! on the node itself stays until the front end says something new of it. Other nodes that the app puts among the front end's
//! are left alone.
//!
//! # Where things are written
//!
//! With [`Element::at`], what's wrong with an element, such as a misspelled attribute or a property in its `style` that
//! Ruin doesn't know, is reported at the author's own file, line and column, and the inspector shows that place. Given
//! the file's text too ([`Document::set_source_text`]), a report shows the line.

use ruin_css::sort::Sort as _;
use std::hash::Hasher as _;
use std::sync::Arc;

use crate::dom::{Atom, Diagnostic, Source};
use crate::hash::{FastHasher, FastMap, Packed, SlimMap};

use crate::Change;
use crate::document::edit::intern_lowercase;
use crate::document::{CodeSite, Document, EditError, NodeId};

/// What tells an element from others of its tag in its parent: see [`Element::key`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ElementKey<'a> {
    Text(&'a str),
    /// Not the same key as the text of the number.
    Number(u64),
}

impl<'a> From<&'a str> for ElementKey<'a> {
    fn from(key: &'a str) -> ElementKey<'a> {
        ElementKey::Text(key)
    }
}

impl<'a> From<&'a String> for ElementKey<'a> {
    fn from(key: &'a String) -> ElementKey<'a> {
        ElementKey::Text(key)
    }
}

impl From<u64> for ElementKey<'_> {
    fn from(key: u64) -> Self {
        ElementKey::Number(key)
    }
}

impl From<u32> for ElementKey<'_> {
    fn from(key: u32) -> Self {
        ElementKey::Number(key.into())
    }
}

impl From<usize> for ElementKey<'_> {
    fn from(key: usize) -> Self {
        ElementKey::Number(key as u64)
    }
}

/// An element as a front end says it, for [`Reconciler::open`].
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
pub struct Element<'a> {
    pub tag: &'a str,
    pub key: Option<ElementKey<'a>>,
    pub attrs: &'a [(&'a str, &'a str)],
    pub place: Option<Place<'a>>,
    pub styled_by: &'a [&'a str],
}

/// Where in the author's file an element is written.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct Place<'a> {
    pub file: &'a str,
    /// One-based.
    pub line: u32,
    /// One-based, in characters; 0 when it isn't known.
    pub column: u32,
    /// The component or function it's in, or empty.
    pub function: &'a str,
}

impl<'a> Element<'a> {
    /// A `<tag>` with nothing else said of it.
    pub fn new(tag: &'a str) -> Element<'a> {
        Element {
            tag,
            key: None,
            attrs: &[],
            place: None,
            styled_by: &[],
        }
    }

    /// What tells it from its parent's other elements of the same tag, whatever order they come in: an item's id.
    pub fn key(mut self, key: impl Into<ElementKey<'a>>) -> Element<'a> {
        self.key = Some(key.into());
        self
    }

    /// Its attributes, `class`, `id` and `style` too. Of one given twice the first counts.
    pub fn attrs(mut self, attrs: &'a [(&'a str, &'a str)]) -> Element<'a> {
        self.attrs = attrs;
        self
    }

    /// The components whose own styles reach it ([`Document::set_component_stylesheet`]): the one it's written in first,
    /// and then, for the element a component is made of, the one that uses it. See [`Document::set_styled_by`].
    pub fn styled_by(mut self, components: &'a [&'a str]) -> Element<'a> {
        self.styled_by = components;
        self
    }

    /// Where the author wrote it: the one-based line, and the column in characters (0 when it isn't known), of `file`.
    pub fn at(mut self, file: &'a str, line: u32, column: u32) -> Element<'a> {
        let function = self.place.map_or("", |p| p.function);
        self.place = Some(Place {
            file,
            line,
            column,
            function,
        });
        self
    }

    /// The component or function that what [`Element::at`] says is in, for the inspector: call it after that.
    pub fn within(mut self, function: &'a str) -> Element<'a> {
        if let Some(place) = &mut self.place {
            place.function = function;
        }
        self
    }

    /// Where the author wrote it, as a [`CodeSite`]: `CodeSite::caller()` for a front end of Rust functions.
    pub fn site(mut self, site: &'a CodeSite) -> Element<'a> {
        self.place = Some(Place {
            file: &site.file,
            line: site.line,
            column: site.column,
            function: site.function.as_deref().unwrap_or(""),
        });
        self
    }
}

/// Builds a front end's page in a node of a [`Document`], again and again, changing only what's different: see [the
/// module](crate::document::reconcile).
///
/// A front end calls [`begin`](Self::begin), says the page, and calls [`end`](Self::end). It's one document's:
/// give each call the same one.
#[derive(Debug)]
pub struct Reconciler {
    slots: Vec<Slot>,
    free: Vec<u32>,
    by_id: FastMap<u64, u32>,
    /// The containers being built, the innermost last. Empty between builds.
    stack: Vec<Open>,
    /// Those done with, for their memory.
    spare: Vec<Open>,
    /// The attributes that an element had, while they're compared.
    old_attrs: Vec<(Atom, u64)>,
    /// Whether it builds after what's in the root, and not before.
    at_end: bool,
    /// Counts builds, from 1.
    build: u32,
    changed: bool,
    /// The files and functions of places, each once, and where each is.
    names: Vec<Arc<str>>,
    name_ids: SlimMap<Arc<str>, u32>,
    problems: Vec<Diagnostic>,
}

/// An element or a text of the last build, or of this one.
#[derive(Debug)]
struct Slot {
    id: u64,
    node: NodeId,
    /// Its place among its parent's in the last build.
    index: u32,
    /// The build it was last in.
    seen: u32,
    /// A hash of its attributes, or of its text, as they were given, to see at once that they're the same.
    given: u64,
    /// Those attributes, each with its value's hash, to see which aren't.
    attrs: Vec<(Atom, u64)>,
    children: Kids,
    place: At,
    /// A hash of the components that were said to style it, 0 for none.
    styled_by: u64,
}

/// A [`Place`], its names by their index. Lines count from 1, so all zeros is none.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct At {
    file: u32,
    line: u32,
    column: u32,
    function: u32,
}

type Kids = Packed<u32, 4>;

#[derive(Debug, Default)]
struct Open {
    slot: u32,
    /// Where in the last build's children this one's have come to.
    cursor: usize,
    last: Option<NodeId>,
    next: Vec<u32>,
    /// How many there have been of each tag without a key.
    counts: Vec<(u64, u32)>,
}

/// Where [`Reconciler::place`] put what came next.
struct Placed {
    slot: u32,
    /// It was made now.
    new: bool,
    /// This build has had one with the same key there already.
    twice: bool,
}

const ROOT: u32 = 0;
/// What a text's tag hashes to: no name does.
const TEXT: u64 = 1;

impl Reconciler {
    /// Builds in `root`, an element of the page: its body, or one the front end is given for its own. What's in it
    /// already stays, after what's built.
    pub fn new(root: NodeId) -> Reconciler {
        Reconciler {
            slots: vec![Slot::new(0, root)],
            free: Vec::new(),
            by_id: FastMap::default(),
            stack: Vec::new(),
            spare: Vec::new(),
            old_attrs: Vec::new(),
            at_end: false,
            build: 0,
            changed: false,
            names: vec!["".into()],
            name_ids: SlimMap::default(),
            problems: Vec::new(),
        }
    }

    /// The same, after what's in `root` already: for what goes over a page that something else makes, such as the dialogs
    /// and menus of a component that's deep in it. Several can share a root, and each leaves what the others built alone.
    pub fn at_end(root: NodeId) -> Reconciler {
        Reconciler {
            at_end: true,
            ..Reconciler::new(root)
        }
    }

    /// The node it builds in.
    pub fn root(&self) -> NodeId {
        self.slots[ROOT as usize].node
    }

    /// Starts a build. One that was started and not ended is given up on first, as [`Reconciler::cancel`] does.
    ///
    /// Refused when the root is no longer in the page: make another `Reconciler` for another root.
    pub fn begin(&mut self, doc: &mut Document) -> Result<(), EditError> {
        self.cancel(doc);
        if doc.tree().get(self.root()).is_none() {
            return Err(EditError::Stale);
        }
        self.build = self.build.wrapping_add(1).max(1);
        self.changed = false;
        self.problems.clear();
        self.enter(ROOT);
        if self.at_end {
            let (tree, root) = (doc.tree(), self.root());
            let ours = self.slots[ROOT as usize].children.iter();
            let first = ours
                .map(|&s| self.slots[s as usize].node)
                .find(|&n| is_in(doc, n, root));
            self.stack[0].last = match first {
                Some(first) => tree.node(first).prev_sibling(),
                None => tree.node(root).last_child(),
            };
        }
        Ok(())
    }

    // A template slot shares its parent with the surrounding template. Its
    // first child goes after whatever the preceding parts currently end in.
    #[cfg(feature = "bind")]
    pub(crate) fn begin_after(&mut self, doc: &mut Document, after: Option<NodeId>) -> Result<(), EditError> {
        self.begin(doc)?;
        self.stack[0].last = after;
        Ok(())
    }

    #[cfg(feature = "bind")]
    pub(crate) fn built(&self) -> impl DoubleEndedIterator<Item = NodeId> + '_ {
        self.slots[ROOT as usize]
            .children
            .iter()
            .map(|&s| self.slots[s as usize].node)
    }

    /// Puts `element` next in what's open, and opens it: what follows goes into it until [`Reconciler::close`]. Returns
    /// its node, the last build's when it's matched with one: for events, say, or to set a value on.
    ///
    /// Refused with [`EditError::Stale`] when there's no build under way, or when what it goes into has been removed
    /// from the page since it was opened. Nothing is opened then, so there's nothing to close: [`Reconciler::cancel`]
    /// the build.
    pub fn open(&mut self, doc: &mut Document, element: &Element<'_>) -> Result<NodeId, EditError> {
        let tag = hash_str(element.tag);
        let Placed { slot: s, new, twice } = self.place(doc, tag, element.key, |doc, parent, before| {
            doc.create_element(parent, before, element.tag, element.attrs)
        })?;
        let mut h = FastHasher::default();
        for (name, value) in element.attrs {
            write_str(&mut h, name);
            write_str(&mut h, value);
        }
        let given = h.finish();
        if new || self.slots[s as usize].given != given {
            self.slots[s as usize].given = given;
            self.set_attrs(doc, s, element.attrs, new);
        }
        let node = self.slots[s as usize].node;
        self.set_place(doc, s, element.place);
        self.set_styled_by(doc, s, element.styled_by, new);
        if twice {
            self.report_twice(doc, element, node);
        }
        self.enter(s);
        Ok(node)
    }

    /// Puts `text` next in what's open, and returns its node. Refused as [`Reconciler::open`] is.
    pub fn text(&mut self, doc: &mut Document, text: &str) -> Result<NodeId, EditError> {
        let Placed { slot, new, .. } = self.place(doc, TEXT, None, |doc, parent, before| {
            doc.create_text(parent, before, text)
        })?;
        let slot = &mut self.slots[slot as usize];
        let given = hash_str(text);
        if slot.given != given {
            slot.given = given;
            self.changed |= !new && doc.set_text(slot.node, text).changed();
        }
        Ok(slot.node)
    }

    /// Closes the element last opened: the last build's in it that weren't in this one are removed.
    ///
    /// With none open it's reported ([`Reconciler::diagnostics`]) and nothing else.
    pub fn close(&mut self, doc: &mut Document) {
        if self.stack.len() > 1 {
            self.leave(doc);
        } else if !self.stack.is_empty()
            && let Some(root) = doc.tree().get(self.root())
        {
            self.problems.push(Diagnostic::warning(
                "close-without-open",
                root.source.unwrap_or(doc.page),
                root.span,
                "the front end closed an element with none open",
            ));
        }
    }

    /// Ends the build, and says whether it changed the page: what the last one had that this one didn't is removed. An
    /// element that's still open is closed, and reported ([`Reconciler::diagnostics`]).
    pub fn end(&mut self, doc: &mut Document) -> Change {
        while self.stack.len() > 1 {
            let node = self.slots[self.stack[self.stack.len() - 1].slot as usize].node;
            if let Some(n) = doc.tree().get(node) {
                let tag = doc.tag_name(node).unwrap_or("");
                self.problems.push(Diagnostic::warning(
                    "unclosed-element",
                    n.source.unwrap_or(doc.page),
                    n.span,
                    format!("the front end never closed this `<{tag}>`"),
                ));
            }
            self.leave(doc);
        }
        if self.stack.is_empty() {
            return Change::Unchanged;
        }
        self.leave(doc);
        Change::when(self.changed)
    }

    /// Gives up on the build under way, as when the author's code fails halfway: what it built stays, and so does what
    /// it hadn't come to yet, as the last build left it. The next build goes on from there. Nothing happens when there's
    /// none under way. Returns whether what was built changed the page.
    pub fn cancel(&mut self, doc: &mut Document) -> Change {
        if self.stack.is_empty() {
            return Change::Unchanged;
        }
        while let Some(mut o) = self.stack.pop() {
            let old = std::mem::take(&mut self.slots[o.slot as usize].children);
            let rest = old
                .iter()
                .copied()
                .filter(|&s| self.slots[s as usize].seen != self.build);
            o.next.extend(rest);
            // In the order they're in the page.
            let places: SlimMap<NodeId, usize> = doc
                .tree()
                .children(self.slots[o.slot as usize].node)
                .enumerate()
                .map(|(i, n)| (n, i))
                .collect();
            o.next
                .order_by_key(|&s| places.get(&self.slots[s as usize].node).copied());
            self.settle(o, old);
        }
        Change::when(self.changed)
    }

    /// What was wrong with how the last build was put together: two elements in one parent with the same key, and
    /// `open`s and `close`s that don't pair up. What's wrong with the elements themselves is in
    /// [`Document::diagnostics`]. [`Document::render_diagnostics`] writes both.
    pub fn diagnostics(&self) -> &[Diagnostic] {
        &self.problems
    }

    /// Removes all that was built. The next build starts anew.
    pub fn clear(&mut self, doc: &mut Document) {
        self.cancel(doc);
        let root = self.root();
        for &s in std::mem::take(&mut self.slots[ROOT as usize].children).iter() {
            let there = is_in(doc, self.slots[s as usize].node, root);
            self.forget(doc, s, there);
        }
    }

    fn enter(&mut self, slot: u32) {
        let mut o = self.spare.pop().unwrap_or_default();
        o.slot = slot;
        self.stack.push(o);
    }

    /// Ends the innermost container.
    fn leave(&mut self, doc: &mut Document) {
        let o = self.stack.pop().expect("a container is open");
        let old = std::mem::take(&mut self.slots[o.slot as usize].children);
        let body = self.slots[o.slot as usize].node;
        for &s in old.iter() {
            let slot = &self.slots[s as usize];
            if slot.seen != self.build {
                // One that the app has put elsewhere is the app's now.
                let there = is_in(doc, slot.node, body);
                self.forget(doc, s, there);
                self.changed |= there;
            }
        }
        self.settle(o, old);
    }

    /// Keeps the children of `o` for the next build, in the memory of the last one's, `old`.
    fn settle(&mut self, mut o: Open, mut old: Kids) {
        if o.next[..] != old[..] {
            for (i, &s) in o.next.iter().enumerate() {
                self.slots[s as usize].index = i as u32;
            }
            old.clear();
            for &s in &o.next {
                old.push(s);
            }
        }
        self.slots[o.slot as usize].children = old;
        o.cursor = 0;
        o.last = None;
        o.next.clear();
        o.counts.clear();
        self.spare.push(o);
    }

    /// Lets go of slot `s` and those in it, and removes its node when `remove`.
    fn forget(&mut self, doc: &mut Document, s: u32, remove: bool) {
        let slot = &mut self.slots[s as usize];
        let (id, node) = (slot.id, slot.node);
        let children = std::mem::take(&mut slot.children);
        slot.attrs.clear();
        slot.seen = 0;
        if remove {
            _ = doc.remove(node);
        }
        if self.by_id.get(&id) == Some(&s) {
            self.by_id.remove(&id);
        }
        for &c in children.iter() {
            self.forget(doc, c, false);
        }
        self.free.push(s);
    }

    /// The slot of what comes next in what's open, matched with the last build's or made with `make`, and put in place.
    fn place(
        &mut self,
        doc: &mut Document,
        tag: u64,
        key: Option<ElementKey<'_>>,
        make: impl FnOnce(&mut Document, NodeId, Option<NodeId>) -> Result<NodeId, EditError>,
    ) -> Result<Placed, EditError> {
        let Some(o) = self.stack.last_mut() else {
            return Err(EditError::Stale);
        };
        let parent = o.slot;
        let key = match key {
            Some(ElementKey::Text(k)) => mix(2, hash_str(k)),
            Some(ElementKey::Number(k)) => mix(3, k),
            None => {
                let i = o.counts.iter().position(|c| c.0 == tag).unwrap_or_else(|| {
                    o.counts.push((tag, 0));
                    o.counts.len() - 1
                });
                o.counts[i].1 += 1;
                mix(4, u64::from(o.counts[i].1))
            }
        };
        let mut id = mix(mix(self.slots[parent as usize].id, tag), key);
        // Most often it's the one after the last.
        let next = self.slots[parent as usize].children.get(o.cursor).copied();
        let mut found = next.filter(|&s| self.slots[s as usize].id == id);
        let mut twice = false;
        if found.is_none_or(|s| self.slots[s as usize].seen == self.build) {
            found = self.by_id.get(&id).copied();
            let mut tries = 0;
            // A key that's there twice: the second is told apart by its number, and reported.
            while let Some(s) = found
                && self.slots[s as usize].seen == self.build
            {
                twice = true;
                tries += 1;
                id = mix(id, tries);
                found = self.by_id.get(&id).copied();
            }
        }
        let body = self.slots[parent as usize].node;
        // The app may have removed what's there, or moved it elsewhere.
        if let Some(s) = found
            && !is_in(doc, self.slots[s as usize].node, body)
        {
            self.let_go(doc, parent, s);
            found = None;
        }
        let o = self.stack.last_mut().expect("a build is under way");
        let tree = doc.tree();
        let before = match o.last.filter(|&l| is_in(doc, l, body)) {
            Some(l) => tree.node(l).next_sibling(),
            None => tree.get(body).ok_or(EditError::Stale)?.first_child(),
        };
        let new = found.is_none();
        let s = match found {
            Some(s) => {
                let i = self.slots[s as usize].index as usize;
                if i >= o.cursor {
                    // Those of the last build before it are passed: removed at the end, or moved here if they come.
                    o.cursor = i + 1;
                } else {
                    doc.move_node(self.slots[s as usize].node, body, before)?;
                    self.changed = true;
                }
                s
            }
            None => {
                let slot = Slot::new(id, make(doc, body, before)?);
                self.changed = true;
                let s = match self.free.pop() {
                    Some(s) => {
                        self.slots[s as usize] = slot;
                        s
                    }
                    None => {
                        self.slots.push(slot);
                        self.slots.len() as u32 - 1
                    }
                };
                self.by_id.insert(id, s);
                s
            }
        };
        o.next.push(s);
        let slot = &mut self.slots[s as usize];
        o.last = Some(slot.node);
        slot.seen = self.build;
        Ok(Placed { slot: s, new, twice })
    }

    /// Lets go of slot `s` of the last build, whose node the app took from under `parent`.
    fn let_go(&mut self, doc: &mut Document, parent: u32, s: u32) {
        let children = &mut self.slots[parent as usize].children;
        if let Some(i) = children.iter().position(|&c| c == s) {
            children.remove(i);
            let left: Vec<u32> = children[i..].to_vec();
            for c in left {
                self.slots[c as usize].index -= 1;
            }
            let o = self.stack.last_mut().expect("a build is under way");
            o.cursor -= usize::from(o.cursor > i);
        }
        self.forget(doc, s, false);
    }

    /// Changes the attributes of slot `s` from those it was last given to `attrs`, which it was made with when it's
    /// `new`.
    fn set_attrs(&mut self, doc: &mut Document, s: u32, attrs: &[(&str, &str)], new: bool) {
        let slot = &mut self.slots[s as usize];
        std::mem::swap(&mut slot.attrs, &mut self.old_attrs);
        slot.attrs.clear();
        slot.attrs.reserve_exact(attrs.len());
        for &(name, value) in attrs {
            let atom = intern_lowercase(&mut doc.atoms, name);
            // The first counts.
            if slot.attrs.iter().any(|a| a.0 == atom) {
                continue;
            }
            let hash = hash_str(value);
            slot.attrs.push((atom, hash));
            if !new && !self.old_attrs.contains(&(atom, hash)) {
                self.changed |= doc.set_attr(slot.node, name, Some(value)).changed();
            }
        }
        for &(atom, _) in &self.old_attrs {
            if !slot.attrs.iter().any(|a| a.0 == atom) {
                let name = doc.atoms.name(atom).to_owned();
                self.changed |= doc.set_attr(slot.node, &name, None).changed();
            }
        }
    }

    fn set_styled_by(&mut self, doc: &mut Document, s: u32, components: &[&str], new: bool) {
        let mut h = FastHasher::default();
        for name in components {
            write_str(&mut h, name);
        }
        let said = if components.is_empty() { 0 } else { h.finish() };
        let slot = &mut self.slots[s as usize];
        if slot.styled_by == said {
            return;
        }
        slot.styled_by = said;
        if new {
            doc.name_styled_by(slot.node, components);
        } else {
            self.changed |= doc.set_styled_by(slot.node, components).changed();
        }
    }

    fn set_place(&mut self, doc: &mut Document, s: u32, place: Option<Place<'_>>) {
        let was = self.slots[s as usize].place;
        let at = match place {
            Some(p) => {
                let mut name = |name: &str, was: u32| {
                    if *self.names[was as usize] == *name {
                        return was;
                    }
                    if let Some(&i) = self.name_ids.get(name) {
                        return i;
                    }
                    let (i, name) = (self.names.len() as u32, Arc::<str>::from(name));
                    self.names.push(name.clone());
                    self.name_ids.insert(name, i);
                    i
                };
                At {
                    file: name(p.file, was.file),
                    line: p.line.max(1),
                    column: p.column,
                    function: name(p.function, was.function),
                }
            }
            None => At::default(),
        };
        if at == was {
            return;
        }
        self.slots[s as usize].place = at;
        let node = self.slots[s as usize].node;
        match place {
            Some(p) => {
                doc.set_site(
                    node,
                    CodeSite {
                        file: p.file.to_owned().into(),
                        line: at.line,
                        column: at.column,
                        function: (!p.function.is_empty()).then(|| p.function.to_owned().into()),
                    },
                );
            }
            None => doc.clear_site(node),
        }
    }

    fn report_twice(&mut self, doc: &Document, element: &Element<'_>, node: NodeId) {
        let n = doc.tree().node(node);
        let key = match element.key {
            Some(ElementKey::Text(k)) => format!("{k:?}"),
            Some(ElementKey::Number(k)) => k.to_string(),
            None => return,
        };
        let mut d = Diagnostic::warning(
            "duplicate-key",
            n.source.unwrap_or(doc.page),
            n.span,
            format!("two `<{}>` in one parent have the key {key}", element.tag),
        );
        d.help = Some("give each a key of its own: with the same one, either may be taken for the other".into());
        self.problems.push(d);
    }
}

impl Slot {
    fn new(id: u64, node: NodeId) -> Slot {
        Slot {
            id,
            node,
            index: u32::MAX,
            seen: 0,
            given: 0,
            attrs: Vec::new(),
            children: Kids::Empty,
            place: At::default(),
            styled_by: 0,
        }
    }
}

impl Document {
    /// Gives the text of `file`, a front end's own source that elements are placed in ([`Element::at`],
    /// [`Document::set_site`]), for what's reported there to show the line. Give it again when the file changes.
    ///
    /// ```
    /// use ruin::document::{CodeSite, Document};
    ///
    /// let mut doc = Document::from_html("app.html", "<body></body>");
    /// doc.set_source_text("menu.luax", "return <button clas=\"big\">Play</button>");
    /// let button = doc.create_element(doc.body().unwrap(), None, "button", &[("clas", "big")]).unwrap();
    /// doc.set_site(button, CodeSite { file: "menu.luax".into(), line: 1, column: 8, function: None });
    /// assert_eq!(
    ///     doc.render_diagnostics(&doc.diagnostics()),
    ///     "menu.luax:1:8: warning[unknown-attribute]: `clas` isn't an attribute Ruin knows on `<button>`\n  \
    ///      1 | return <button clas=\"big\">Play</button>\n    |        ^^^^^^^\n  help: did you mean `class`?\n"
    /// );
    /// ```
    pub fn set_source_text(&mut self, file: &str, text: &str) -> Change {
        if self.code_made.files.iter().any(|f| f.name == file && f.text == text) {
            return Change::Unchanged;
        }
        let source = Source::new(file, text);
        for &id in self.code_made.sites.iter().flatten() {
            let placed = self.sources.get_mut(id);
            if placed.name == file {
                placed.text = source.line_if_any(placed.line_col(0).0).into();
            }
        }
        match self.code_made.files.iter_mut().find(|f| f.name == file) {
            Some(f) => *f = source,
            None => self.code_made.files.push(source),
        }
        Change::Changed
    }
}

/// Whether `node` is in the page as a child of `parent`.
fn is_in(doc: &Document, node: NodeId, parent: NodeId) -> bool {
    doc.tree().get(node).is_some_and(|n| n.parent() == Some(parent))
}

fn mix(a: u64, b: u64) -> u64 {
    let mut h = FastHasher::default();
    h.write_u64(a);
    h.write_u64(b);
    h.finish()
}

fn write_str(h: &mut FastHasher, s: &str) {
    h.write(s.as_bytes());
    h.write_usize(s.len());
}

fn hash_str(s: &str) -> u64 {
    let mut h = FastHasher::default();
    write_str(&mut h, s);
    h.finish()
}

/// Runs the guide's code as a test.
#[cfg(doctest)]
#[doc = include_str!("../../../../docs/front-ends.md")]
struct Guide;
