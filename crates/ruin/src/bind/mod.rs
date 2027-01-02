//! Data binding for Ruin: values in Rust that a page's text, classes and attributes follow.
//!
//! ```
//! use std::fmt::Write as _;
//!
//! use ruin::bind::{Bindings, bind};
//! use ruin::document::{Document, Viewport};
//!
//! let mut doc = Document::from_html("hud.html", "<p id=score>0</p><div id=health></div>");
//! let (score_el, health_el) = (doc.element_by_id("score").unwrap(), doc.element_by_id("health").unwrap());
//!
//! let mut binds = Bindings::new();
//! let score = binds.var(0u32);
//! let health = binds.var(100u8);
//! binds.text_with(&mut doc, score_el, bind!(score => |out| _ = write!(out, "Score: {}", score.get())));
//! binds.class(&mut doc, health_el, "low", bind!(health => health.get() < 20));
//!
//! // The game writes its values whenever it likes...
//! score.set(250);
//! health.set(12);
//! // ...and once a frame, before the update, the bindings that read a changed value run.
//! binds.flush(&mut doc);
//! doc.update(Viewport { width: 800.0, height: 600.0, auto_height: false });
//! ```
//!
//! A [`Var`] is a value that knows who reads it. Each binding is a closure run once when it's made and again
//! when a value it read last time changes: whatever [`Var::get`] or [`Var::with`] it calls, it depends on, so a
//! binding that reads one value or another depending on a third follows the right ones. Writes only mark
//! bindings; [`Bindings::flush`] runs those marked, each once however many of its values changed, and turns
//! what they return into the document's own setters ([`Document::set_text`], [`Document::set_class`],
//! [`Document::set_attr`], [`Document::set_value`]). A frame where nothing was written runs no closures and
//! changes nothing, so the next update is [`ruin::document::Damage::None`]; a score that changes is a text edit.
//!
//! It works on any page: markup written by hand, a page made by `ruin::im`, or one a widget toolkit builds. Text
//! fields bind both ways with [`Bindings::input`]: what's typed is written to the value, given the document's
//! events with [`Bindings::take_events`].
//!
//! Markup can name what it binds itself, with `{{expr}}` in text and attributes, and have its text
//! translated: see [`Model`].
//!
//! Bindings live with the document on the page's thread: [`Var`] is an `Rc`, cheap to clone into closures (the
//! [`bind!`] macro clones them for you), and not `Send`.

use std::cell::{Cell, RefCell};
use std::fmt::{self, Display, Write as _};
use std::rc::Rc;

use crate::Change;
/// The document bindings change: re-exported for [`bind!`].
pub use crate::document::Document;
use crate::document::{Event, EventKind, NodeId, event_name};
pub use model::{
    Answer, Argument, BindError, Bound, ComponentEvent, ComponentInfo, ComponentLibrary, Data, Edit, Function, Handler,
    Message, Model, Outcome, Record, ToValue, Translation, TranslationArg, Use, Used, Value,
};

pub(crate) use model::{Said, asks_for_a_value, has_words, leftover_lints};
pub use unbound::unbound;

#[doc(hidden)]
pub use model::{Inner, Origin, Origins, Part, find_path, find_row};
#[doc(hidden)]
pub use names::{closest, same};

#[cfg(feature = "derive")]
pub use page_of::{Bind, Game, PageOf, calls};
#[cfg(feature = "derive")]
#[doc(hidden)]
pub use page_of::{Call, CallRun, Given, Gives, HasCalls, Own, is_record, probe, record, wrong};

/// Makes a binding's closure: clones each [`Var`] named before `=>` into it, then evaluates the expression after
/// each time it runs. For a binding that's given something ([`Bindings::effect`] the document,
/// [`Bindings::text_with`] the text to write), name it after `=>` as a closure's argument:
/// `bind!(pos => |doc| { doc.set_translate(node, Some(pos.get())); })`.
///
/// ```
/// # use ruin::bind::{Bindings, bind};
/// # let mut binds = Bindings::new();
/// let (first, last) = (binds.var("Ada".to_owned()), binds.var("Lovelace".to_owned()));
/// let full = bind!(first, last => format!("{} {}", first.get(), last.get()));
/// // `first` and `last` are still yours to write.
/// last.set("King".to_owned());
/// # let _ = full;
/// ```
#[macro_export]
macro_rules! bind {
    ($($var:ident),+ $(,)? => |$doc:ident| $body:expr) => {{
        $(let $var = ::std::clone::Clone::clone(&$var);)+
        move |$doc| $body
    }};
    ($($var:ident),+ $(,)? => $body:expr) => {{
        $(let $var = ::std::clone::Clone::clone(&$var);)+
        move || $body
    }};
}

/// How many times [`Bindings::flush`] runs again for bindings that bindings marked, before it reports a loop.
const ROUNDS: usize = 8;

/// A set of bindings and the values they read. See the [crate docs](crate).
pub struct Bindings {
    rt: Rc<Runtime>,
    entries: Vec<Option<Entry>>,
    /// Entries removed, to reuse.
    free: Vec<u32>,
    /// What text and attribute bindings format into, kept between runs.
    buf: String,
    /// The bindings being run by a flush: the runtime's queue, swapped out.
    running: Vec<u32>,
    /// Controls bound both ways.
    inputs: Vec<Writer>,
    /// What events call, by markup's `on:EVENT`.
    listeners: Vec<Listener>,
}

/// What an event of some elements calls: a call in a list's template has an element in each copy.
struct Listener {
    binding: u32,
    event: Rc<str>,
    /// Given each element the event reaches, from its own outwards.
    heard: Box<Heard>,
}

type Heard = dyn FnMut(&Document, NodeId, AnyGame<'_>);

/// A control bound both ways: what writes its edits to the value it's bound to.
struct Writer {
    node: NodeId,
    binding: u32,
    /// Run for every edit, not only the control's own: a radio button, which is unchecked by checking another.
    any: bool,
    write: Box<Write>,
}

type Write = dyn FnMut(&Document, NodeId);

/// One binding: what it does with the document each time it runs.
type Run = Box<dyn FnMut(&mut Document, &mut String, AnyGame<'_>)>;

/// The program's struct, while a page of [`PageOf`] is bound, flushed or given events: what its `&self` functions are
/// asked of.
type AnyGame<'a> = Option<&'a dyn std::any::Any>;

struct Entry {
    run: Run,
}

/// A binding made by [`Bindings`]: give it to [`Bindings::remove`] to stop it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Binding(u32);

/// What a set of bindings shares with its values: who reads each value, and what's marked to run.
#[derive(Default)]
struct Runtime {
    state: RefCell<State>,
}

#[derive(Default)]
struct State {
    /// For each value, the bindings that read it last time they ran.
    readers: Vec<Vec<u32>>,
    /// Values dropped, to reuse.
    free_vars: Vec<u32>,
    /// For each binding, the values it read last time it ran, and whether it's queued.
    reads: Vec<Vec<u32>>,
    queued: Vec<bool>,
    /// The bindings marked since the last flush, in the order they were marked.
    queue: Vec<u32>,
    /// The binding running now: what's read is read by it.
    current: Option<u32>,
    /// For each value, when it was last written, of the writes there have been.
    stamps: Vec<u64>,
    writes: u64,
    /// How many of `writes` were to a value that was there before.
    changes: u64,
    /// For each value, the run that last read it, so that one which reads many needn't look through them.
    read_in: Vec<u64>,
    runs: u64,
    /// The values read since [`Runtime::capture`] began. One can be there more than once.
    captured: Option<Vec<u32>>,
}

impl State {
    fn stamp(&mut self, var: u32) {
        self.writes += 1;
        self.stamps[var as usize] = self.writes;
    }
}

impl Runtime {
    fn new_var(&self) -> u32 {
        let mut s = self.state.borrow_mut();
        let id = match s.free_vars.pop() {
            Some(id) => id,
            None => {
                s.readers.push(Vec::new());
                s.stamps.push(0);
                s.read_in.push(0);
                (s.readers.len() - 1) as u32
            }
        };
        // Whoever read the value that had the number before didn't read this one.
        s.stamp(id);
        id
    }

    /// A value was read: the binding running now depends on it.
    fn read(&self, var: u32) {
        let Ok(mut s) = self.state.try_borrow_mut() else { return };
        if let Some(captured) = &mut s.captured
            && captured.last() != Some(&var)
        {
            captured.push(var);
        }
        let Some(b) = s.current else { return };
        let run = s.runs;
        if std::mem::replace(&mut s.read_in[var as usize], run) != run {
            s.reads[b as usize].push(var);
            s.readers[var as usize].push(b);
        }
    }

    /// A value changed: mark what read it.
    fn wrote(&self, var: u32) {
        let mut s = self.state.borrow_mut();
        s.stamp(var);
        s.changes += 1;
        let State {
            readers, queued, queue, ..
        } = &mut *s;
        for &b in &readers[var as usize] {
            if !queued[b as usize] {
                queued[b as usize] = true;
                queue.push(b);
            }
        }
    }

    fn drop_var(&self, var: u32) {
        // A value dropped while its runtime is busy (inside a binding) leaves its slot; it's only a few bytes.
        let Ok(mut s) = self.state.try_borrow_mut() else { return };
        let readers = std::mem::take(&mut s.readers[var as usize]);
        for b in readers {
            s.reads[b as usize].retain(|&v| v != var);
        }
        // Another that's given its number during this run hasn't been read.
        s.read_in[var as usize] = 0;
        s.free_vars.push(var);
    }

    /// Runs `f`, and returns the values it read as well, each with its stamp.
    fn capture<R>(&self, f: impl FnOnce() -> R) -> (R, Vec<(u32, u64)>) {
        let outer = self.state.borrow_mut().captured.replace(Vec::new());
        let r = f();
        let mut s = self.state.borrow_mut();
        let mut read = std::mem::replace(&mut s.captured, outer).unwrap_or_default();
        read.sort_unstable();
        read.dedup();
        if let Some(outer) = &mut s.captured {
            outer.extend(&read);
        }
        let read = read.into_iter().map(|v| (v, s.stamps[v as usize])).collect();
        (r, read)
    }

    /// How many writes there have been.
    fn changes(&self) -> u64 {
        self.state.borrow().changes
    }

    /// Whether none of `reads` was written since [`Runtime::capture`]. If so, the binding running now reads them too.
    fn read_again(&self, reads: &[(u32, u64)]) -> bool {
        {
            let s = self.state.borrow();
            if reads.iter().any(|&(v, stamp)| s.stamps[v as usize] != stamp) {
                return false;
            }
        }
        reads.iter().for_each(|&(v, _)| self.read(v));
        true
    }

    /// Forgets what binding `b` read, before it runs again or goes.
    fn forget(s: &mut State, b: u32) {
        let State { readers, reads, .. } = s;
        for v in reads[b as usize].drain(..) {
            readers[v as usize].retain(|&r| r != b);
        }
    }
}

/// A value that bindings follow. Clones share it. Made by [`Bindings::var`].
pub struct Var<T>(Rc<VarCell<T>>);

struct VarCell<T> {
    rt: Rc<Runtime>,
    id: u32,
    value: RefCell<T>,
    /// Bumped on each write, for [`Var::version`].
    version: Cell<u64>,
}

impl<T> Drop for VarCell<T> {
    fn drop(&mut self) {
        self.rt.drop_var(self.id);
    }
}

impl<T> Clone for Var<T> {
    fn clone(&self) -> Self {
        Var(Rc::clone(&self.0))
    }
}

impl<T: fmt::Debug> fmt::Debug for Var<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0.value.try_borrow() {
            Ok(v) => f.debug_tuple("Var").field(&*v).finish(),
            Err(_) => f.write_str("Var(<being written>)"),
        }
    }
}

impl<T> Var<T> {
    /// A copy of the value. Read inside a binding, the binding runs again when it changes.
    pub fn get(&self) -> T
    where
        T: Clone,
    {
        self.0.rt.read(self.0.id);
        self.0.value.borrow().clone()
    }

    /// Calls `f` with the value, without copying it. Read inside a binding, the binding runs again when it
    /// changes.
    pub fn with<R>(&self, f: impl FnOnce(&T) -> R) -> R {
        self.0.rt.read(self.0.id);
        f(&self.0.value.borrow())
    }

    /// A copy of the value, without making the binding running now depend on it.
    pub fn peek(&self) -> T
    where
        T: Clone,
    {
        self.0.value.borrow().clone()
    }

    /// Calls `f` with the value, without copying it or making the binding running now depend on it.
    pub(crate) fn peek_with<R>(&self, f: impl FnOnce(&T) -> R) -> R {
        f(&self.0.value.borrow())
    }

    /// Sets the value. When it's different, the bindings that read it run at the next flush.
    pub fn set(&self, value: T)
    where
        T: PartialEq,
    {
        if *self.0.value.borrow() == value {
            return;
        }
        *self.0.value.borrow_mut() = value;
        self.changed();
    }

    /// Changes the value in place. The bindings that read it run at the next flush, whatever `f` did.
    pub fn update<R>(&self, f: impl FnOnce(&mut T) -> R) -> R {
        let r = f(&mut self.0.value.borrow_mut());
        self.changed();
        r
    }

    /// Changes the value in place. The bindings that read it run at the next flush when `f` did change it.
    fn change(&self, f: impl FnOnce(&mut T) -> Change) -> Change {
        let did = f(&mut self.0.value.borrow_mut());
        if did.changed() {
            self.changed();
        }
        did
    }

    /// How many times it's been written: a cheap way to tell whether it changed since you last looked.
    pub fn version(&self) -> u64 {
        self.0.version.get()
    }

    /// Which value this is, and its [`version`](Self::version): the same two mean that nothing has changed.
    fn stamp(&self) -> (u32, u64) {
        (self.0.id, self.version())
    }

    fn runtime(&self) -> &Runtime {
        &self.0.rt
    }

    /// Another value for the same bindings to follow.
    fn sibling<U>(&self, value: U) -> Var<U> {
        Var(Rc::new(VarCell {
            id: self.0.rt.new_var(),
            rt: Rc::clone(&self.0.rt),
            value: RefCell::new(value),
            version: Cell::new(0),
        }))
    }

    fn changed(&self) {
        self.0.version.set(self.0.version.get() + 1);
        self.0.rt.wrote(self.0.id);
    }
}

impl Default for Bindings {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Debug for Bindings {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Bindings")
            .field("bindings", &self.len())
            .field("inputs", &self.inputs.len())
            .field("listeners", &self.listeners.len())
            .finish()
    }
}

impl Bindings {
    pub fn new() -> Bindings {
        Bindings {
            rt: Rc::default(),
            entries: Vec::new(),
            free: Vec::new(),
            buf: String::new(),
            running: Vec::new(),
            inputs: Vec::new(),
            listeners: Vec::new(),
        }
    }

    /// A new value for these bindings to follow. A binding of another [`Bindings`] can read it, but won't run
    /// again when it changes.
    pub fn var<T>(&self, value: T) -> Var<T> {
        Var(Rc::new(VarCell {
            id: self.rt.new_var(),
            rt: Rc::clone(&self.rt),
            value: RefCell::new(value),
            version: Cell::new(0),
        }))
    }

    /// How many bindings there are.
    pub fn len(&self) -> usize {
        self.entries.len() - self.free.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Whether a value read by a binding changed since the last flush.
    pub fn is_dirty(&self) -> bool {
        !self.rt.state.borrow().queue.is_empty()
    }

    /// Keeps `node`'s text what `text` shows. `node` is a text node, or an element whose first text node is
    /// replaced (one is added when it has none).
    pub fn text<D: Display>(
        &mut self,
        doc: &mut Document,
        node: NodeId,
        mut text: impl FnMut() -> D + 'static,
    ) -> Binding {
        let target = text_node(doc, node);
        self.add(
            doc,
            Box::new(move |doc, buf, _| {
                buf.clear();
                _ = write!(buf, "{}", text());
                if let Some(target) = target {
                    doc.set_text(target, buf);
                }
            }),
        )
    }

    /// Keeps `node`'s text what `write` writes: as [`Bindings::text`], given the text to write into (empty,
    /// and kept between runs), so formatting it makes no `String` each time.
    pub fn text_with(
        &mut self,
        doc: &mut Document,
        node: NodeId,
        mut write: impl FnMut(&mut String) + 'static,
    ) -> Binding {
        let target = text_node(doc, node);
        self.add(
            doc,
            Box::new(move |doc, buf, _| {
                buf.clear();
                write(buf);
                if let Some(target) = target {
                    doc.set_text(target, buf);
                }
            }),
        )
    }

    /// Keeps class `class` on `node` while `on` is true.
    pub fn class(
        &mut self,
        doc: &mut Document,
        node: NodeId,
        class: &str,
        mut on: impl FnMut() -> bool + 'static,
    ) -> Binding {
        let class = class.to_owned();
        self.add(
            doc,
            Box::new(move |doc, _, _| {
                doc.set_class(node, &class, on());
            }),
        )
    }

    /// Keeps attribute `name` on `node` what `value` shows, and off while it's `None`.
    pub fn attr<D: Display>(
        &mut self,
        doc: &mut Document,
        node: NodeId,
        name: &str,
        mut value: impl FnMut() -> Option<D> + 'static,
    ) -> Binding {
        let name = name.to_owned();
        self.add(
            doc,
            Box::new(move |doc, buf, _| match value() {
                Some(v) => {
                    buf.clear();
                    _ = write!(buf, "{v}");
                    doc.set_attr(node, &name, Some(buf));
                }
                None => {
                    doc.set_attr(node, &name, None);
                }
            }),
        )
    }

    /// Keeps a text field's value what `value` shows (one way: see [`Bindings::input`] for both).
    pub fn value<D: Display>(
        &mut self,
        doc: &mut Document,
        field: NodeId,
        mut value: impl FnMut() -> D + 'static,
    ) -> Binding {
        self.add(
            doc,
            Box::new(move |doc, buf, _| {
                buf.clear();
                _ = write!(buf, "{}", value());
                if doc.value(field) != Some(buf.as_str()) {
                    doc.set_value(field, buf);
                }
            }),
        )
    }

    /// Binds a text field to `var` both ways: the field shows the value, and what's typed into it is written to
    /// the value when [`Bindings::take_events`] is given the edit.
    pub fn input(&mut self, doc: &mut Document, field: NodeId, var: &Var<String>) -> Binding {
        let read = var.clone();
        let binding = self.value(doc, field, move || read.get());
        let write = var.clone();
        self.add_writer(field, binding, false, move |doc, field| {
            if let Some(text) = doc.value(field) {
                write.set(text.to_owned());
            }
        });
        binding
    }

    /// Writes `node`'s edits with `write`, until `binding` is removed.
    fn add_writer(
        &mut self,
        node: NodeId,
        binding: Binding,
        any: bool,
        write: impl FnMut(&Document, NodeId) + 'static,
    ) {
        self.inputs.push(Writer {
            node,
            binding: binding.0,
            any,
            write: Box::new(write),
        });
    }

    /// Calls `heard` for each element an `event` reaches, until `binding` is removed.
    fn add_listener(
        &mut self,
        event: Rc<str>,
        binding: Binding,
        heard: impl FnMut(&Document, NodeId, AnyGame<'_>) + 'static,
    ) {
        self.listeners.push(Listener {
            binding: binding.0,
            event,
            heard: Box::new(heard),
        });
    }

    /// Runs `effect` now and again whenever a value it read changes: for anything the other bindings don't
    /// cover (a translate, a style sheet, a virtual list's count).
    pub fn effect(&mut self, doc: &mut Document, mut effect: impl FnMut(&mut Document) + 'static) -> Binding {
        self.add(doc, Box::new(move |doc, _, _| effect(doc)))
    }

    /// Stops a binding. Its node keeps what it last showed.
    pub fn remove(&mut self, binding: Binding) {
        let b = binding.0;
        let Some(slot) = self.entries.get_mut(b as usize) else {
            return;
        };
        let Some(entry) = slot.take() else { return };
        self.inputs.retain(|w| w.binding != b);
        self.listeners.retain(|l| l.binding != b);
        {
            let mut s = self.rt.state.borrow_mut();
            Runtime::forget(&mut s, b);
            if std::mem::take(&mut s.queued[b as usize]) {
                s.queue.retain(|&q| q != b);
            }
        }
        self.free.push(b);
        // Dropped with the state free: its values may be the last clones, and dropping them updates it.
        drop(entry);
    }

    /// Takes the document's events for the controls bound both ways (by [`Bindings::input`], or markup's
    /// `value` and `checked`: see [`Model`]), writing what was typed or picked to their values, and for the
    /// handlers markup names (`on:activated`: see [`Model::handler`]), calling them. Give it each of the frame's
    /// [`Document::events`] once, before [`Bindings::flush`].
    ///
    /// The log has what input did. When a host calls [`Document::activate`] itself, it gives what that returned as an
    /// [`Event`] of its own.
    pub fn take_events(&mut self, doc: &Document, events: &[Event]) {
        self.take_events_of(doc, events, None);
    }

    fn take_events_of(&mut self, doc: &Document, events: &[Event], game: AnyGame<'_>) {
        for e in events {
            if e.kind == EventKind::Edited {
                for w in &mut self.inputs {
                    if w.any || w.node == e.node {
                        (w.write)(doc, w.node);
                    }
                }
            }
            let name = event_name(&e.kind);
            if !self.listeners.iter().any(|l| *l.event == *name) {
                continue;
            }
            let mut at = Some(e.node);
            while let Some(node) = at {
                for l in self.listeners.iter_mut().filter(|l| *l.event == *name) {
                    (l.heard)(doc, node, game);
                }
                at = doc.tree().get(node).and_then(|n| n.parent());
            }
        }
    }

    /// Runs the bindings that read a value written since the last flush, each once, and returns how many ran.
    /// Bindings that write values mark more, which run in the same flush; after a few rounds of that (a binding
    /// that marks itself, say) the rest wait for the next flush.
    pub fn flush(&mut self, doc: &mut Document) -> usize {
        self.flush_of(doc, None)
    }

    fn flush_of(&mut self, doc: &mut Document, game: AnyGame<'_>) -> usize {
        let mut ran = 0;
        for _ in 0..ROUNDS {
            {
                let mut s = self.rt.state.borrow_mut();
                if s.queue.is_empty() {
                    break;
                }
                std::mem::swap(&mut s.queue, &mut self.running);
                for &b in &self.running {
                    s.queued[b as usize] = false;
                }
            }
            let mut running = std::mem::take(&mut self.running);
            for &b in &running {
                ran += usize::from(self.run(doc, b, game));
            }
            running.clear();
            self.running = running;
        }
        ran
    }

    /// Stores a binding and runs it for the first time.
    fn add(&mut self, doc: &mut Document, run: Run) -> Binding {
        self.add_of(doc, None, run)
    }

    fn add_of(&mut self, doc: &mut Document, game: AnyGame<'_>, run: Run) -> Binding {
        let b = match self.free.pop() {
            Some(b) => {
                self.entries[b as usize] = Some(Entry { run });
                b
            }
            None => {
                self.entries.push(Some(Entry { run }));
                let mut s = self.rt.state.borrow_mut();
                s.reads.push(Vec::new());
                s.queued.push(false);
                (self.entries.len() - 1) as u32
            }
        };
        self.run(doc, b, game);
        Binding(b)
    }

    /// Runs binding `b`, noting what it reads. Returns whether there was one to run.
    fn run(&mut self, doc: &mut Document, b: u32, game: AnyGame<'_>) -> bool {
        let Some(Some(entry)) = self.entries.get_mut(b as usize) else {
            return false;
        };
        {
            let mut s = self.rt.state.borrow_mut();
            Runtime::forget(&mut s, b);
            s.runs += 1;
            s.current = Some(b);
        }
        (entry.run)(doc, &mut self.buf, game);
        self.rt.state.borrow_mut().current = None;
        true
    }
}

/// The text node a text binding on `node` writes: `node` itself, its first text child, or one added to it.
fn text_node(doc: &mut Document, node: NodeId) -> Option<NodeId> {
    let tree = doc.tree();
    let n = tree.get(node)?;
    if n.text().is_some() {
        return Some(node);
    }
    n.element()?;
    let first = tree
        .children(node)
        .find(|&c| tree.get(c).is_some_and(|c| c.text().is_some()));
    if first.is_some() {
        return first;
    }
    let made = doc.insert_html(node, None, "_").ok()?;
    made.into_iter()
        .find(|&c| doc.tree().get(c).is_some_and(|c| c.text().is_some()))
}

mod model;
mod names;
#[cfg(feature = "derive")]
mod page_of;
mod unbound;

#[cfg(test)]
mod tests;

#[doc(inline)]
pub use crate::bind;
