//! Script blocks in any language, run by runtimes the host registers, and reloaded live.
//!
//! A page names a block's language with its `type`; Ruin runs none itself. The host registers a [`Runtime`] for
//! each type it can run, and [`Scripts`] finds the page's blocks, reads their code (inline, or from `src`
//! relative to the page), and hands each to its runtime:
//!
//! ```
//! use std::path::Path;
//!
//! use ruin::document::Document;
//! use ruin::script::{Block, Cx, Runtime, ScriptError, Scripts};
//!
//! /// A runtime for `text/x-say`: each line of a block is shown as the text of the element named before `:`.
//! struct Say;
//!
//! impl Runtime for Say {
//!     fn load(&mut self, cx: &mut Cx<'_>, block: &Block) -> Result<(), ScriptError> {
//!         for line in block.text.lines().filter(|l| !l.trim().is_empty()) {
//!             let (id, text) = line.split_once(':').unwrap_or((line, ""));
//!             if let Some(node) = cx.doc.element_by_id(id.trim()) {
//!                 cx.doc.set_text(node, text.trim());
//!             }
//!         }
//!         Ok(())
//!     }
//! }
//!
//! let mut doc = Document::from_html(
//!     "hud.html",
//!     "<p id=greeting>...</p><script type='text/x-say'>greeting: Hello</script>",
//! );
//! let mut scripts = Scripts::new();
//! scripts.register(&["text/x-say"], Say);
//! scripts.start(&mut doc, Path::new("."));
//! let greeting = doc.element_by_id("greeting").unwrap();
//! let text: String = doc.tree().descendants(greeting).filter_map(|n| doc.tree().get(n)?.text()).collect();
//! assert_eq!(text, "Hello");
//! ```
//!
//! Each frame, between the host's input and [`Document::update`], [`Scripts::dispatch`] gives the frame's
//! [`Document::events`] to the listeners scripts added with [`Cx::on`], looking up from each event's element as
//! bubbling does, and [`Scripts::tick`] runs timers. Scripts change the page through the document's own setters,
//! which only mark what changed, so any number of changes costs one update.
//!
//! **Values for markup.** A script can say what the page shows instead of changing it: a runtime gives a script's
//! values their names with [`Cx::set`], and markup reads them as [`Model`](crate::bind::Model) has it
//! (`{{count}}`, `data-for="item in items"`). What a user types in a control bound to one comes back through
//! [`Runtime::edited`]. Markup can call a script's functions too: one that works out what to show, `{{money(gold)}}`,
//! named with [`Cx::function`], and one that an event calls, `data-on-activated="buy(item.id)"`, named with
//! [`Cx::handler`].
//!
//! **Hot reload.** [`Scripts::poll_files`] reloads a block whose `src` file changed, and [`Scripts::reload`]
//! takes new code from a host's own watcher; neither touches the page. [`Scripts::reopen`] moves the scripts to a
//! new document when the page itself was reloaded. Each asks the runtime to [`Runtime::save`] the block's state,
//! drops every listener the block added, [`Runtime::restore`]s the state and loads the new code, whose top level
//! sees it. State lives only in memory: Ruin never writes it anywhere. A game that wants it across restarts takes it
//! with [`Scripts::save_all`] and gives it back with [`Scripts::restore_all`], through its own save system. New code
//! that [`Runtime::check`] refuses changes nothing: the old code keeps running and the error is a [`Problem`].

mod blocks;
#[cfg(test)]
mod tests;
mod values;

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::SystemTime;

use crate::document::{Document, Event, NodeId};

pub use blocks::{is_data, normalize};
use values::Values;

/// One `script` element's code, as a runtime is given it.
#[derive(Clone, Debug, PartialEq)]
pub struct Block {
    /// What the block is matched by when its code or its page is reloaded.
    pub key: BlockKey,
    /// The `script` element. After [`Scripts::reopen`] it's the element in the new document.
    pub node: NodeId,
    /// Its type, [`normalize`]d: `text/lua`, `application/wasm`.
    pub kind: String,
    /// The file its code was read from: its `src`, relative to the page's directory. `None` for an inline block.
    pub src: Option<PathBuf>,
    /// Its code.
    pub text: String,
    /// How many times it has been loaded: 1 the first time, one more each reload.
    pub generation: u32,
}

/// What a block is matched by across reloads: its `id` when it has one, else its `src`, else its place among the
/// page's blocks of its type that have neither.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum BlockKey {
    Id(String),
    Src(String),
    Nth { kind: String, n: usize },
}

/// A value a script keeps across a reload, gives the page's markup, or hands to and from the host: what JSON can say.
pub use crate::bind::Data as Value;

/// Why a runtime couldn't take a block's code, at a line and column of it where it knows one (from 1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScriptError {
    pub message: String,
    pub line: Option<u32>,
    pub column: Option<u32>,
}

impl ScriptError {
    pub fn new(message: impl Into<String>) -> ScriptError {
        ScriptError {
            message: message.into(),
            line: None,
            column: None,
        }
    }

    pub fn at(message: impl Into<String>, line: u32, column: u32) -> ScriptError {
        ScriptError {
            message: message.into(),
            line: Some(line),
            column: Some(column),
        }
    }
}

/// Something wrong with a page's scripts: a type nothing runs, a `src` that can't be read, or code its runtime
/// refused, or markup that reads a value nothing gave it.
#[derive(Clone, Debug, PartialEq)]
pub struct Problem {
    /// `script-no-runtime`, `script-src`, `script-error` or `script-binding`.
    pub code: &'static str,
    pub key: Option<BlockKey>,
    pub node: Option<NodeId>,
    pub message: String,
    pub line: Option<u32>,
    pub column: Option<u32>,
}

impl std::fmt::Display for Problem {
    /// `script-error: #hud, line 2, column 5: ...`, as a host prints it.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.code)?;
        match &self.key {
            Some(BlockKey::Id(id)) => write!(f, ": #{id}")?,
            Some(BlockKey::Src(src)) => write!(f, ": {src}")?,
            Some(BlockKey::Nth { kind, n }) => write!(f, ": {kind} script {}", n + 1)?,
            None => {}
        }
        if let Some(line) = self.line {
            write!(f, ", line {line}")?;
        }
        if let Some(column) = self.column {
            write!(f, ", column {column}")?;
        }
        write!(f, ": {}", self.message)
    }
}

/// A listener a script added with [`Cx::on`]: never reused.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ListenerId(pub u64);

/// A language's runtime: what runs the blocks of the types it's registered for.
pub trait Runtime {
    /// Checks new code before a reload swaps it in: an error here keeps the old code running. Compile it without
    /// running it, where the language can.
    fn check(&mut self, block: &Block) -> Result<(), ScriptError> {
        let _ = block;
        Ok(())
    }

    /// Runs a block's top level: what it does to the page, the listeners it adds. Called again for each reload,
    /// with a block whose [`Block::generation`] is one more.
    fn load(&mut self, cx: &mut Cx<'_>, block: &Block) -> Result<(), ScriptError>;

    /// An event reached a listener the block added. An error is a `script-error` [`Problem`]; the block keeps
    /// running.
    fn event(
        &mut self,
        cx: &mut Cx<'_>,
        block: &Block,
        listener: ListenerId,
        event: &Event,
    ) -> Result<(), ScriptError> {
        let _ = (cx, block, listener, event);
        Ok(())
    }

    /// Once a frame, with the seconds since the last: timers, per-frame callbacks. An error is reported as
    /// [`Runtime::event`]'s is.
    fn tick(&mut self, cx: &mut Cx<'_>, block: &Block, dt: f64) -> Result<(), ScriptError> {
        let _ = (cx, block, dt);
        Ok(())
    }

    /// The state the block keeps across a reload, taken before its old code goes.
    fn save(&mut self, block: &Block) -> Option<Value> {
        let _ = block;
        None
    }

    /// Gives state [`Runtime::save`] took to the block's new code, just before [`Runtime::load`] runs it, so its
    /// top level sees the state.
    fn restore(&mut self, block: &Block, state: Value) {
        let _ = (block, state);
    }

    /// The user changed a value the block gave the page's markup with [`Cx::set`], in a control bound to it
    /// (`data-value=name`, `data-checked=name`): the script's own copy should be `value` from now on. It comes before
    /// the frame's events do.
    fn edited(&mut self, block: &Block, name: &str, value: &Value) {
        let _ = (block, name, value);
    }

    /// Markup calls a function the block named with [`Cx::function`]: what does it answer? It's asked while the page is
    /// brought up to date, so there's no page to change here, and only when an argument differs from last time or the
    /// block has new code. A list or a record given with [`Cx::set`] is here whole. An error is a `script-binding`
    /// [`Problem`] where the markup is.
    fn call(&mut self, block: &Block, name: &str, args: &[Value]) -> Result<Value, ScriptError> {
        let _ = (block, args);
        Err(ScriptError::new(format!("the runtime has no function `{name}`")))
    }

    /// An event called a handler the block named with [`Cx::handler`], with the arguments its element gives. An error
    /// is reported as [`Runtime::event`]'s is.
    fn handle(&mut self, cx: &mut Cx<'_>, block: &Block, name: &str, args: &[Value]) -> Result<(), ScriptError> {
        let _ = (cx, block, args);
        Err(ScriptError::new(format!("the runtime has no handler `{name}`")))
    }

    /// The block is going: its page closed, or its code is being replaced. Its listeners are dropped after.
    fn unload(&mut self, cx: &mut Cx<'_>, block: &Block) {
        let _ = (cx, block);
    }
}

/// What a runtime is given while it runs one block: the page, the block's listeners, and the values it gives markup.
pub struct Cx<'a> {
    pub doc: &'a mut Document,
    listeners: &'a mut Vec<Listener>,
    next: &'a mut u64,
    values: &'a mut Values,
    slot: usize,
    generation: u32,
}

impl Cx<'_> {
    /// Listens for `event` on `node` and on everything inside it, for the block that's running. The names are
    /// [`EVENTS`]', and the app's own events' (see [`is_event_name`]); `None` for another name or a node not in
    /// the page.
    pub fn on(&mut self, node: NodeId, event: &str) -> Option<ListenerId> {
        if !is_event_name(event) {
            return None;
        }
        let event: Box<str> = event.into();
        self.doc.tree().get(node)?;
        *self.next += 1;
        let id = ListenerId(*self.next);
        self.listeners.push(Listener {
            id,
            slot: self.slot,
            generation: self.generation,
            node,
            event,
        });
        Some(id)
    }

    /// Stops a listener of the running block's. False if it's not one.
    pub fn off(&mut self, id: ListenerId) -> bool {
        let before = self.listeners.len();
        let slot = self.slot;
        self.listeners.retain(|l| !(l.id == id && l.slot == slot));
        self.listeners.len() != before
    }
}

/// The event names [`Cx::on`] takes, one for each kind of [`Event`], whether it takes a name, and an event's name.
pub use crate::document::{EVENTS, event_name, is_event_name};

struct Listener {
    id: ListenerId,
    slot: usize,
    generation: u32,
    node: NodeId,
    event: Box<str>,
}

struct Registered {
    types: Vec<String>,
    /// Shared with the functions markup calls, which run while the page's bindings do.
    runtime: Rc<RefCell<dyn Runtime>>,
}

struct Slot {
    block: Block,
    /// Its runtime, or `None` for data and types nothing runs.
    runtime: Option<usize>,
    /// Its code loaded without an error, and hasn't been unloaded.
    loaded: bool,
    /// When its `src` file was last read.
    modified: Option<SystemTime>,
    /// State saved from code that went, for the next code that loads.
    pending: Option<Value>,
}

/// A page's script blocks and the runtimes that run them.
#[derive(Default)]
pub struct Scripts {
    runtimes: Vec<Registered>,
    slots: Vec<Slot>,
    listeners: Vec<Listener>,
    next_listener: u64,
    problems: Vec<Problem>,
    values: Values,
}

impl std::fmt::Debug for Scripts {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Scripts")
            .field("types", &self.runtimes.iter().map(|r| &r.types).collect::<Vec<_>>())
            .field("blocks", &self.slots.iter().map(|s| &s.block.key).collect::<Vec<_>>())
            .field("listeners", &self.listeners.len())
            .finish()
    }
}

impl Scripts {
    pub fn new() -> Scripts {
        Scripts::default()
    }

    /// Runs blocks of these types with `runtime`. Types are compared [`normalize`]d, so `text/lua` takes
    /// `TEXT/Lua; version=5.4` too. A type registered again goes to the newer runtime.
    pub fn register(&mut self, types: &[&str], runtime: impl Runtime + 'static) {
        let types: Vec<String> = types.iter().map(|t| normalize(t)).collect();
        for r in &mut self.runtimes {
            r.types.retain(|t| !types.contains(t));
        }
        self.runtimes.push(Registered {
            types,
            runtime: Rc::new(RefCell::new(runtime)),
        });
    }

    /// Whether a runtime is registered for this type.
    pub fn runs(&self, kind: &str) -> bool {
        self.runtime_for(&normalize(kind)).is_some()
    }

    fn runtime_for(&self, kind: &str) -> Option<usize> {
        self.runtimes.iter().rposition(|r| r.types.iter().any(|t| t == kind))
    }

    /// Finds the page's blocks and loads each that a runtime takes, in page order. `dir` is where `src` paths
    /// start: the page's directory. Turns the document's event log on, which listeners need.
    pub fn start(&mut self, doc: &mut Document, dir: &Path) {
        self.start_with(doc, dir, Vec::new());
    }

    fn start_with(&mut self, doc: &mut Document, dir: &Path, mut saved: Vec<(BlockKey, Value)>) {
        doc.set_event_log(true);
        let found = blocks::find(doc);
        let keys = blocks::keys(&found);
        let mut told: Vec<String> = Vec::new();
        for (f, key) in found.iter().zip(keys) {
            let (block, error) = blocks::read(doc, dir, f, key);
            let runtime = if is_data(&block.kind) {
                None
            } else {
                self.runtime_for(&block.kind)
            };
            if runtime.is_none() && !is_data(&block.kind) && !told.contains(&block.kind) {
                told.push(block.kind.clone());
                let registered: Vec<&str> = self
                    .runtimes
                    .iter()
                    .flat_map(|r| r.types.iter().map(String::as_str))
                    .collect();
                let message = if registered.is_empty() {
                    format!(
                        "nothing runs `{}` scripts: the host registered no script runtimes",
                        block.kind
                    )
                } else {
                    format!(
                        "nothing runs `{}` scripts; the host runs {}",
                        block.kind,
                        registered.join(", ")
                    )
                };
                self.problem("script-no-runtime", &block, message, None);
            }
            let pending = saved
                .iter()
                .position(|(k, _)| *k == block.key)
                .map(|i| saved.swap_remove(i).1);
            let modified = block.src.as_deref().and_then(modified);
            if let Some(e) = error {
                self.problem("script-src", &block, e, None);
            }
            let readable = block.src.is_none() || modified.is_some();
            self.slots.push(Slot {
                block,
                runtime,
                loaded: false,
                modified,
                pending,
            });
            if readable {
                self.load_slot(doc, self.slots.len() - 1);
            }
        }
        self.flush(doc);
    }

    /// The page's blocks, in page order, data and blocks nothing runs included.
    pub fn blocks(&self) -> impl Iterator<Item = &Block> {
        self.slots.iter().map(|s| &s.block)
    }

    /// Whether the block with this key has code loaded and running.
    pub fn is_loaded(&self, key: &BlockKey) -> bool {
        self.slots.iter().any(|s| s.block.key == *key && s.loaded)
    }

    /// The `src` files of the page's blocks: what a live host watches, with the page.
    pub fn files(&self) -> Vec<PathBuf> {
        self.slots.iter().filter_map(|s| s.block.src.clone()).collect()
    }

    /// The problems found since the last call, oldest first.
    pub fn take_problems(&mut self) -> Vec<Problem> {
        std::mem::take(&mut self.problems)
    }

    /// How many listeners the page's scripts have.
    pub fn listener_count(&self) -> usize {
        self.listeners.len()
    }

    fn problem(&mut self, code: &'static str, block: &Block, message: String, error: Option<&ScriptError>) {
        self.problems.push(Problem {
            code,
            key: Some(block.key.clone()),
            node: Some(block.node),
            message,
            line: error.and_then(|e| e.line),
            column: error.and_then(|e| e.column),
        });
    }

    fn load_slot(&mut self, doc: &mut Document, i: usize) {
        let Some(r) = self.slots[i].runtime else { return };
        let slot = &mut self.slots[i];
        slot.block.generation += 1;
        let mut cx = Cx {
            doc,
            listeners: &mut self.listeners,
            next: &mut self.next_listener,
            values: &mut self.values,
            slot: i,
            generation: slot.block.generation,
        };
        let mut runtime = self.runtimes[r].runtime.borrow_mut();
        // The state goes in first, so the new code's top level sees it; it stays pending until a load works.
        if let Some(state) = slot.pending.clone() {
            runtime.restore(&slot.block, state);
        }
        let result = runtime.load(&mut cx, &slot.block);
        drop(runtime);
        match result {
            Ok(()) => {
                slot.loaded = true;
                slot.pending = None;
                self.values.loaded(i, slot.block.generation);
            }
            Err(e) => {
                slot.loaded = false;
                let gen_ = slot.block.generation;
                // What the failed load added goes with it.
                self.listeners.retain(|l| !(l.slot == i && l.generation == gen_));
                self.values.failed(i, gen_);
                let block = self.slots[i].block.clone();
                self.problem("script-error", &block, e.message.clone(), Some(&e));
            }
        }
    }

    fn unload_slot(&mut self, doc: &mut Document, i: usize) {
        let slot = &mut self.slots[i];
        if let (Some(r), true) = (slot.runtime, slot.loaded) {
            let mut cx = Cx {
                doc,
                listeners: &mut self.listeners,
                next: &mut self.next_listener,
                values: &mut self.values,
                slot: i,
                generation: slot.block.generation,
            };
            self.runtimes[r].runtime.borrow_mut().unload(&mut cx, &slot.block);
        }
        slot.loaded = false;
        self.listeners.retain(|l| l.slot != i);
    }

    fn save_slot(&mut self, i: usize) -> Option<Value> {
        let slot = &mut self.slots[i];
        match (slot.runtime, slot.loaded) {
            (Some(r), true) => self.runtimes[r].runtime.borrow_mut().save(&slot.block),
            _ => slot.pending.take(),
        }
    }

    /// Swaps block `i`'s code for `text`, keeping its state; false when its runtime refused the new code, which
    /// leaves the old running.
    fn replace_code(&mut self, doc: &mut Document, i: usize, text: String) -> bool {
        let Some(r) = self.slots[i].runtime else {
            self.slots[i].block.text = text;
            return true;
        };
        let mut new = self.slots[i].block.clone();
        new.text = text;
        let checked = self.runtimes[r].runtime.borrow_mut().check(&new);
        if let Err(e) = checked {
            self.problem("script-error", &new, e.message.clone(), Some(&e));
            return false;
        }
        let state = self.save_slot(i);
        self.unload_slot(doc, i);
        self.slots[i].block.text = new.text;
        self.slots[i].pending = state;
        self.load_slot(doc, i);
        self.flush(doc);
        self.slots[i].loaded
    }

    /// Reloads the block with `key` from new code, as a host's own file watcher (an engine's, an editor's) has
    /// it, without touching the page. False when there's no such block, or its runtime refused the code.
    pub fn reload(&mut self, doc: &mut Document, key: &BlockKey, text: impl Into<String>) -> bool {
        let Some(i) = self.slots.iter().position(|s| s.block.key == *key) else {
            return false;
        };
        self.replace_code(doc, i, text.into())
    }

    /// Reloads each block whose `src` file changed since it was read. Returns how many swapped in new code.
    pub fn poll_files(&mut self, doc: &mut Document) -> usize {
        let mut swapped = 0;
        for i in 0..self.slots.len() {
            let Some(path) = self.slots[i].block.src.clone() else {
                continue;
            };
            let now = modified(&path);
            if now == self.slots[i].modified || now.is_none() {
                continue;
            }
            self.slots[i].modified = now;
            match std::fs::read_to_string(&path) {
                Ok(text) if text == self.slots[i].block.text && self.slots[i].loaded => {}
                Ok(text) => {
                    if self.replace_code(doc, i, text) {
                        swapped += 1;
                    }
                }
                Err(e) => {
                    let block = self.slots[i].block.clone();
                    self.problem(
                        "script-src",
                        &block,
                        format!("can't read {}: {e}", path.display()),
                        None,
                    );
                }
            }
        }
        swapped
    }

    /// Moves the scripts from `old` to `new`, the page opened again after it changed: saves each block's state,
    /// unloads it from the old page, then loads the new page's blocks and gives each the state of the old block
    /// with its key. Call it after [`Document::keep_state_from`].
    pub fn reopen(&mut self, old: &mut Document, new: &mut Document, dir: &Path) {
        let mut saved = Vec::new();
        for i in 0..self.slots.len() {
            if let Some(state) = self.save_slot(i) {
                saved.push((self.slots[i].block.key.clone(), state));
            }
            self.unload_slot(old, i);
        }
        self.slots.clear();
        self.listeners.clear();
        self.values.close();
        self.start_with(new, dir, saved);
    }

    /// Every block's state, by key, as [`Runtime::save`] gives it: for a game's own save system to keep across
    /// restarts. Ruin writes it nowhere itself.
    pub fn save_all(&mut self) -> Vec<(BlockKey, Value)> {
        (0..self.slots.len())
            .filter_map(|i| {
                let state = match (self.slots[i].runtime, self.slots[i].loaded) {
                    (Some(r), true) => self.runtimes[r].runtime.borrow_mut().save(&self.slots[i].block),
                    _ => self.slots[i].pending.clone(),
                };
                Some((self.slots[i].block.key.clone(), state?))
            })
            .collect()
    }

    /// Gives blocks back state [`Scripts::save_all`] took, perhaps in an earlier run of the game: each block with
    /// a key in `saved` reloads with its state. Keys no block has are ignored.
    pub fn restore_all(&mut self, doc: &mut Document, saved: Vec<(BlockKey, Value)>) {
        for (key, state) in saved {
            let Some(i) = self.slots.iter().position(|s| s.block.key == key) else {
                continue;
            };
            self.unload_slot(doc, i);
            self.slots[i].pending = Some(state);
            self.load_slot(doc, i);
        }
        self.flush(doc);
    }

    /// Unloads every block: the page is closing.
    pub fn stop(&mut self, doc: &mut Document) {
        for i in 0..self.slots.len() {
            self.unload_slot(doc, i);
        }
        self.slots.clear();
        self.values.close();
    }

    /// Gives this frame's [`Document::events`] to the listeners scripts added, looking up from each event's
    /// element: a listener on a list hears its items. Call it between the frame's input and its update. What was typed
    /// or picked in a control bound to a script's value is written to the value first.
    pub fn dispatch(&mut self, doc: &mut Document) {
        self.take_edits(doc);
        self.give_events(doc);
        self.flush(doc);
    }

    fn give_events(&mut self, doc: &mut Document) {
        if self.listeners.is_empty() {
            return;
        }
        let events: Vec<Event> = doc.events().to_vec();
        let mut failed = Vec::new();
        for event in &events {
            let name = event_name(&event.kind);
            let mut hit = Vec::new();
            let mut at = Some(event.node);
            while let Some(n) = at {
                hit.extend(
                    self.listeners
                        .iter()
                        .filter(|l| l.node == n && &*l.event == name)
                        .map(|l| l.id),
                );
                at = doc.tree().get(n).and_then(|node| node.parent());
            }
            for id in hit {
                // A handler before it may have taken it off, or reloaded its block.
                let Some(l) = self.listeners.iter().find(|l| l.id == id) else {
                    continue;
                };
                let (i, generation) = (l.slot, l.generation);
                let slot = &self.slots[i];
                let (Some(r), true) = (slot.runtime, slot.loaded && slot.block.generation == generation) else {
                    continue;
                };
                let mut cx = Cx {
                    doc,
                    listeners: &mut self.listeners,
                    next: &mut self.next_listener,
                    values: &mut self.values,
                    slot: i,
                    generation,
                };
                if let Err(e) = self.runtimes[r]
                    .runtime
                    .borrow_mut()
                    .event(&mut cx, &slot.block, id, event)
                {
                    failed.push((i, e));
                }
            }
        }
        self.failed(failed);
    }

    fn failed(&mut self, failed: Vec<(usize, ScriptError)>) {
        for (i, e) in failed {
            let block = self.slots[i].block.clone();
            self.problem("script-error", &block, e.message.clone(), Some(&e));
        }
    }

    /// Runs each loaded block's [`Runtime::tick`], with the seconds since the last frame.
    pub fn tick(&mut self, doc: &mut Document, dt: f64) {
        let mut failed = Vec::new();
        for (i, slot) in self.slots.iter().enumerate() {
            let (Some(r), true) = (slot.runtime, slot.loaded) else {
                continue;
            };
            let mut cx = Cx {
                doc,
                listeners: &mut self.listeners,
                next: &mut self.next_listener,
                values: &mut self.values,
                slot: i,
                generation: slot.block.generation,
            };
            if let Err(e) = self.runtimes[r].runtime.borrow_mut().tick(&mut cx, &slot.block, dt) {
                failed.push((i, e));
            }
        }
        self.failed(failed);
        self.flush(doc);
    }
}

fn modified(path: &Path) -> Option<SystemTime> {
    std::fs::metadata(path).and_then(|m| m.modified()).ok()
}
