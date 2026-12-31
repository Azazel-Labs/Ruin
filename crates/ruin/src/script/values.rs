//! What scripts give the page's markup: the model `{{name}}` and `data-for` read, and which block gave each name.

use std::cell::RefCell;
use std::rc::Rc;

use super::{Cx, Problem, Runtime, ScriptError, Scripts, Slot, Value};
use crate::bind::{BindError, Binding, Bindings, Model, Record as _, Var};
use crate::document::Document;

/// A page's bindings, and the names its scripts gave them.
pub(super) struct Values {
    binds: Bindings,
    model: Model,
    given: Vec<Given>,
    /// The functions and handlers blocks named, and those they asked for since the last flush, which names them.
    calls: Vec<Call>,
    asked: Vec<Call>,
    /// The handlers events called, for their blocks to run.
    called: Rc<RefCell<Vec<Called>>>,
    /// The page's bindings, once it's bound: when it first has a name, as a page no one gives a value stays as it's
    /// written.
    bound: Option<Vec<Binding>>,
}

/// A name a block gave its value.
struct Given {
    name: String,
    var: Var<Value>,
    slot: usize,
    /// The block's generation when it last gave it: new code that no longer does takes the name with it.
    generation: u32,
    /// The value's version when the block last had it: a later one is the user's, from a control.
    seen: u64,
}

/// A function or a handler a block named.
#[derive(Clone)]
struct Call {
    name: String,
    handler: bool,
    takes: Option<usize>,
    slot: usize,
    generation: u32,
}

/// A handler's call by an event.
struct Called {
    call: Call,
    args: Vec<Value>,
}

impl Default for Values {
    fn default() -> Self {
        let binds = Bindings::new();
        let model = Model::new(&binds);
        model.set_accepts_late_names(true);
        Values {
            binds,
            model,
            given: Vec::new(),
            calls: Vec::new(),
            asked: Vec::new(),
            called: Rc::default(),
            bound: None,
        }
    }
}

impl Values {
    fn set(&mut self, name: &str, value: Value, slot: usize, generation: u32) -> bool {
        if let Some(g) = self.given.iter_mut().find(|g| g.name == name) {
            g.var.set(value);
            (g.slot, g.generation, g.seen) = (slot, generation, g.var.version());
            return true;
        }
        if !Model::is_name(name) || self.model.has(name) {
            return false;
        }
        let var = self.binds.var(value);
        self.model.data(name, &var);
        self.given.push(Given {
            name: name.to_owned(),
            seen: var.version(),
            var,
            slot,
            generation,
        });
        true
    }

    /// Takes away the names `gone` picks.
    fn forget(&mut self, gone: impl Fn(&Given) -> bool) {
        for g in self.given.extract_if(.., |g| gone(g)) {
            self.model.remove(&g.name);
            // What read it runs again, and finds it gone.
            g.var.update(|_| ());
        }
    }

    fn forget_calls(&mut self, gone: impl Fn(&Call) -> bool) {
        for c in self.calls.extract_if(.., |c| gone(c)) {
            if c.handler {
                self.model.remove_handler(&c.name);
            } else {
                self.model.remove_function(&c.name);
            }
        }
    }

    /// Takes away the names block `slot`'s earlier code gave and its new code doesn't.
    pub(super) fn loaded(&mut self, slot: usize, generation: u32) {
        self.forget(|g| g.slot == slot && g.generation != generation);
        self.forget_calls(|c| c.slot == slot && c.generation != generation);
    }

    /// Block `slot`'s code failed to load: the functions it asked for are gone with it.
    pub(super) fn failed(&mut self, slot: usize, generation: u32) {
        self.asked.retain(|c| (c.slot, c.generation) != (slot, generation));
    }

    /// Asks for a function or a handler for a block. False when it can't have the name.
    fn ask(&mut self, call: Call) -> bool {
        let known = |c: &Call| c.handler == call.handler && c.name == call.name;
        let taken = if call.handler {
            self.model.has_handler(&call.name)
        } else {
            self.model.has_function(&call.name)
        };
        if !Model::is_function_name(&call.name) || (taken && !self.calls.iter().any(known)) {
            return false;
        }
        self.asked.retain(|c| !known(c));
        self.asked.push(call);
        true
    }

    /// Names a function or a handler that `slot`'s block asked for, run by `runtime`.
    fn name(&mut self, call: Call, slot: &Slot, runtime: Rc<RefCell<dyn Runtime>>) {
        self.calls
            .retain(|c| (c.handler, &c.name) != (call.handler, &call.name));
        self.calls.push(call.clone());
        let (name, takes) = (call.name.clone(), call.takes);
        if call.handler {
            let called = self.called.clone();
            self.model.handler_with(&name, takes, move |args| {
                let (call, args) = (call.clone(), args.to_vec());
                called.borrow_mut().push(Called { call, args });
                Ok(())
            });
        } else {
            let block = slot.block.clone();
            self.model.function_with(&name, takes, move |args| {
                let mut runtime = runtime
                    .try_borrow_mut()
                    .map_err(|_| "it's called while a script runs".to_owned())?;
                let answer = runtime.call(&block, &call.name, args).map_err(|e| at_line(&e))?;
                Ok(answer.value())
            });
        }
    }

    /// Lets go of the page, and of every name its scripts gave.
    pub(super) fn close(&mut self) {
        for b in self.bound.take().into_iter().flatten() {
            self.binds.remove(b);
        }
        self.forget(|_| true);
        self.forget_calls(|_| true);
        self.asked.clear();
        self.called.borrow_mut().clear();
    }

    /// Writes what changed to the page, binding it first if it isn't yet, and returns what's wrong.
    pub(super) fn flush(&mut self, doc: &mut Document) -> Vec<Problem> {
        let mut wrong = Vec::new();
        if self.bound.is_none() {
            if self.model.is_empty() {
                return Vec::new();
            }
            let root = doc.tree().root();
            let bound = self.model.bind(&mut self.binds, doc, root);
            self.bound = Some(bound.bindings);
            wrong.extend(bound.errors.into_iter().map(problem));
        }
        self.binds.flush(doc);
        wrong.extend(self.problems());
        wrong
    }

    /// What went wrong in the page's bindings since the last call.
    fn problems(&self) -> impl Iterator<Item = Problem> + use<> {
        self.model.take_problems().into_iter().map(problem)
    }
}

fn problem(e: BindError) -> Problem {
    Problem {
        code: "script-binding",
        key: None,
        node: Some(e.node),
        message: e.message,
        line: None,
        column: None,
    }
}

/// An error's message with its place in the script.
fn at_line(e: &ScriptError) -> String {
    match (e.line, e.column) {
        (Some(line), Some(column)) => format!("{} (line {line}, column {column})", e.message),
        (Some(line), None) => format!("{} (line {line})", e.message),
        _ => e.message.clone(),
    }
}

impl Cx<'_> {
    /// Gives the page's markup a value: `{{name}}`, `data-if="name"` and the rest show it, a list is what
    /// `data-for="item in name"` copies its element for, and a record's fields are read as `{{name.field}}`. The same
    /// value again changes nothing, and what does change is on the page in the same frame.
    ///
    /// The value is the block's: when its new code loads and doesn't give it, it goes. False when `name` isn't one
    /// markup can read, or is one the host named itself ([`Scripts::model`]).
    pub fn set(&mut self, name: &str, value: impl Into<Value>) -> bool {
        self.values.set(name, value.into(), self.slot, self.generation)
    }

    /// Names a function of the block's for markup to call, `{{money(gold)}}`: [`Runtime::call`] answers. It takes
    /// `takes` arguments, or any number for `None`. It's the block's as a value is ([`Cx::set`]), and new code that names
    /// it again is asked again. False when `name` isn't one a function can have
    /// ([`Model::is_function_name`]), or the host has a function of that name.
    pub fn function(&mut self, name: &str, takes: Option<usize>) -> bool {
        self.ask(name, takes, false)
    }

    /// Names a handler of the block's for events, `data-on-activated="buy(item.id)"`: [`Runtime::handle`] runs it. As
    /// [`Cx::function`] otherwise.
    pub fn handler(&mut self, name: &str, takes: Option<usize>) -> bool {
        self.ask(name, takes, true)
    }

    fn ask(&mut self, name: &str, takes: Option<usize>, handler: bool) -> bool {
        self.values.ask(Call {
            name: name.to_owned(),
            handler,
            takes,
            slot: self.slot,
            generation: self.generation,
        })
    }

    /// The value a script last gave `name`, or the user since, in a control bound to it: to compare with before
    /// making a new one. `None` for one that only the block's earlier code gave, which goes unless the new code
    /// gives it again.
    pub fn value(&self, name: &str) -> Option<Var<Value>> {
        let given = self.values.given.iter().find(|g| g.name == name)?;
        (given.slot != self.slot || given.generation == self.generation).then(|| given.var.clone())
    }

    /// Whether the page's markup reads `name`: a runtime needn't convert what nothing shows. True for every name
    /// until the page is bound, once its blocks have loaded.
    pub fn is_read(&self, name: &str) -> bool {
        self.values.bound.is_none() || self.values.model.is_read(name)
    }
}

impl Scripts {
    /// The model the page's markup is bound to, which scripts give values with [`Cx::set`]. A host that has values
    /// of its own for the same page names them here before [`Scripts::start`], with [`Var`]s of
    /// [`Scripts::bindings`]: a page has one model.
    pub fn model(&self) -> &Model {
        &self.values.model
    }

    /// The page's bindings: see [`Scripts::model`]. Scripts flush them, after events and each tick; a value a host
    /// sets after those shows with the next.
    pub fn bindings(&mut self) -> &mut Bindings {
        &mut self.values.binds
    }

    /// Brings the page up to date with the values scripts and the host gave.
    pub(super) fn flush(&mut self, doc: &mut Document) {
        for call in std::mem::take(&mut self.values.asked) {
            let slot = &self.slots[call.slot];
            if let Some(r) = slot.runtime {
                self.values.name(call, slot, self.runtimes[r].runtime.clone());
            }
        }
        self.problems.extend(self.values.flush(doc));
    }

    /// Writes this frame's edits to the values their controls are bound to, and tells the blocks that gave them, then
    /// runs the handlers the page's elements name.
    pub(super) fn take_edits(&mut self, doc: &mut Document) {
        self.values.binds.take_events(doc, doc.events());
        let (slots, runtimes) = (&self.slots, &mut self.runtimes);
        for g in &mut self.values.given {
            if g.var.version() == g.seen {
                continue;
            }
            g.seen = g.var.version();
            let Some(slot) = slots.get(g.slot) else { continue };
            if let (Some(r), true) = (slot.runtime, slot.loaded) {
                let mut runtime = runtimes[r].runtime.borrow_mut();
                g.var.with(|v| runtime.edited(&slot.block, &g.name, v));
            }
        }
        self.problems.extend(self.values.problems());
        let called = self.values.called.take();
        let mut failed = Vec::new();
        for Called { call, args } in called {
            let slot = &self.slots[call.slot];
            let (Some(r), true) = (slot.runtime, slot.loaded && slot.block.generation == call.generation) else {
                continue;
            };
            let mut cx = Cx {
                doc,
                listeners: &mut self.listeners,
                next: &mut self.next_listener,
                values: &mut self.values,
                slot: call.slot,
                generation: call.generation,
            };
            let mut runtime = self.runtimes[r].runtime.borrow_mut();
            if let Err(e) = runtime.handle(&mut cx, &slot.block, &call.name, &args) {
                failed.push((call.slot, e));
            }
        }
        self.failed(failed);
    }
}
