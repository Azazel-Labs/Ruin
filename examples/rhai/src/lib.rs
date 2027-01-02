//! A [`Runtime`] for Rhai, a small scripting language written in Rust, for `<script type="text/rhai">` blocks: a
//! sample of plugging a language into Ruin's script blocks. Ruin itself runs no language; a game registers the
//! runtimes it wants, this one or its own, with [`Scripts::register`].
//!
//! Each block runs in its own scope, where `state` is a map that survives hot reloads: a block sets what it keeps
//! there, and its new code finds it again.
//!
//! What's in `state`, the page's markup shows: after `state.count += 1`, `{{count}}` is one more, with nothing else to
//! write. An array is what `{{for …}}` copies its element for, a map's fields are read as `{{hero.name}}`, and what's
//! typed in a field with `value="{{name}}"` is in `state.name`. A name markup reads needs a value by the end of the
//! block's top level.
//!
//! The page's markup can call the block's functions. One declared with `fn` works out what to show, from its arguments:
//! `{{money(gold)}}` calls `fn money(n) { ... }`. One given to `on` runs for an event:
//! `<button on:activated="{{buy(item)}}">` calls the closure of `on("buy", |item| ...)`.
//!
//! A block can also read and change the page's elements:
//!
//! - `by_id(id)`: the element with that `id`, or `()` if there's none.
//! - `row(list, key)`: the row with that `data-key` in the list whose `id` is `list`, or `()`.
//! - `play.text`, read and set: the text inside an element. Rhai sets a variable's alone, so for one that was just looked up
//!   it's `by_id("play").set_text("Resume")`.
//! - `play.attr(name)`, `play.set_attr(name, value)` (`()` removes it), `play.has_class(class)` and `play.set_class(class, on)`.
//! - `play.exists`: false once it was taken off the page.
//! - `on(play, event, |e| ...)`: calls the closure when the event (one of [`EVENTS`](ruin::script::EVENTS), or an event of the app's own
//!   by its name, such as `knob-change`) reaches the element or something inside it. `e` is a map with the event's
//!   `kind`, `node`, and where it has them, `x` and `y`, or an app's event's `detail`.
//! - `on(name, |a, b| ...)`: names a handler for `on:activated="{{name(a, b)}}"`.
//! - `each_frame(|dt| ...)`: calls the closure each frame with the seconds since the last.
//! - `print(...)` and `debug(...)`: lines for [`Rhai::output`].
//!
//! As everywhere in Rhai, `play.set_class("on", true)` can be written `set_class(play, "on", true)`. `on`
//! is best written that way alone: Rhai stops `play.on(event, |e| ...)` with "Data race detected" when the closure uses `play`.
//!
//! Closures see the block's variables, `state` among them; functions declared with `fn` don't, as is Rhai's way.
//!
//! ```
//! use std::path::Path;
//!
//! use ruin::document::Document;
//! use ruin::script::Scripts;
//! use ruin_rhai::Rhai;
//!
//! let mut doc = Document::from_html(
//!     "hud.html",
//!     "<p id=score>{{points}} points</p><script type=text/rhai>
//!         state.points = state.points ?? 10;
//!     </script>",
//! );
//! let mut scripts = Scripts::new();
//! scripts.register(&["text/rhai"], Rhai::new());
//! scripts.start(&mut doc, Path::new("."));
//! let score = doc.element_by_id("score").unwrap();
//! let text: String = doc.tree().descendants(score).filter_map(|n| doc.tree().get(n)?.text()).collect();
//! assert_eq!(text, "10 points");
//! ```

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use rhai::{
    AST, Array, CallFnOptions, Dynamic, Engine, EvalAltResult, FLOAT, FnPtr, INT, ImmutableString, Map, Position, Scope,
};

use ruin::Change;
use ruin::document::{Document, Event, EventKind, NodeId};
#[cfg(doc)]
use ruin::script::Scripts;
use ruin::script::{Block, BlockKey, Cx, ListenerId, Runtime, ScriptError, Value};

/// Runs `text/rhai` blocks. Register it with [`Scripts::register`].
pub struct Rhai {
    engine: Engine,
    shared: Rc<Shared>,
    blocks: HashMap<BlockKey, Loaded>,
    handlers: HashMap<ListenerId, FnPtr>,
    restored: HashMap<BlockKey, Value>,
}

/// What the functions scripts call reach: the page while a script runs, and what they asked for.
struct Shared {
    /// The page, moved in from [`Cx::doc`] for the length of a script call, and moved back after.
    doc: RefCell<Document>,
    listens: RefCell<Vec<(NodeId, String, FnPtr)>>,
    named: RefCell<Vec<(String, FnPtr)>>,
    frames: RefCell<Vec<FnPtr>>,
    output: Rc<RefCell<Vec<String>>>,
}

struct Loaded {
    ast: AST,
    scope: Scope<'static>,
    listeners: Vec<ListenerId>,
    frames: Vec<FnPtr>,
    /// What `on(name, ...)` gave markup to call.
    named: HashMap<String, FnPtr>,
}

type Fallible<T> = Result<T, Box<EvalAltResult>>;

impl Default for Rhai {
    fn default() -> Self {
        Rhai::new()
    }
}

impl Rhai {
    /// A runtime with no limit on how much a script runs: for a game's own trusted UI.
    pub fn new() -> Rhai {
        let shared = Rc::new(Shared {
            doc: RefCell::new(Document::new()),
            listens: RefCell::default(),
            named: RefCell::default(),
            frames: RefCell::default(),
            output: Rc::default(),
        });
        let mut engine = Engine::new();
        let output = shared.output.clone();
        engine.on_print(move |line| output.borrow_mut().push(line.to_string()));
        let output = shared.output.clone();
        engine.on_debug(move |line, _, _| output.borrow_mut().push(line.to_string()));
        register(&mut engine, &shared);
        Rhai {
            engine,
            shared,
            blocks: HashMap::new(),
            handlers: HashMap::new(),
            restored: HashMap::new(),
        }
    }

    /// Stops each script call (a block's top level, a handler, a frame) after this many of Rhai's operations, as
    /// an error: a budget for code that isn't trusted. Zero is no limit.
    pub fn set_max_operations(&mut self, operations: u64) -> &mut Self {
        self.engine.set_max_operations(operations);
        self
    }

    /// What scripts `print` and `debug`, a line each, shared: the host keeps a handle and reads it as it likes.
    pub fn output(&self) -> Rc<RefCell<Vec<String>>> {
        self.shared.output.clone()
    }

    /// Runs `call` with the page where the functions scripts call can reach it, then takes what they asked for.
    fn call<T>(&mut self, cx: &mut Cx<'_>, key: &BlockKey, call: impl FnOnce(&Engine) -> T) -> (T, Vec<ListenerId>) {
        std::mem::swap(cx.doc, &mut *self.shared.doc.borrow_mut());
        let result = call(&self.engine);
        std::mem::swap(cx.doc, &mut *self.shared.doc.borrow_mut());
        let mut added = Vec::new();
        for (node, event, f) in self.shared.listens.take() {
            if let Some(id) = cx.on(node, &event) {
                self.handlers.insert(id, f);
                added.push(id);
            }
        }
        if let Some(loaded) = self.blocks.get_mut(key) {
            loaded.listeners.extend(&added);
            loaded.frames.extend(self.shared.frames.take());
            for (name, f) in self.shared.named.take() {
                cx.handler(&name, Some(takes(&loaded.ast, &f)));
                loaded.named.insert(name, f);
            }
        }
        // What a top level that's running asked for, `load` keeps.
        (result, added)
    }

    fn show(&self, cx: &mut Cx<'_>, block: &Block) {
        if let Some(loaded) = self.blocks.get(&block.key) {
            show(cx, &loaded.scope);
        }
    }
}

/// Gives the page's markup what it reads of the block's `state`. What's as it was is only compared, so a long list
/// that didn't change is never copied.
fn show(cx: &mut Cx<'_>, scope: &Scope<'_>) {
    let Some(state) = scope.get("state").and_then(|s| s.read_lock::<Map>()) else {
        return;
    };
    for (name, now) in state.iter() {
        let as_it_was = |cx: &Cx<'_>| cx.value(name).is_some_and(|old| old.with(|old| same(now, old)));
        if cx.is_read(name) && !as_it_was(cx) {
            // False for a name the host gave the page itself, which is the host's to change.
            cx.set(name, value(now));
        }
    }
}

impl Runtime for Rhai {
    fn check(&mut self, block: &Block) -> Result<(), ScriptError> {
        self.engine
            .compile(&block.text)
            .map(drop)
            .map_err(|e| error(e.to_string(), e.position()))
    }

    fn load(&mut self, cx: &mut Cx<'_>, block: &Block) -> Result<(), ScriptError> {
        let ast = self
            .engine
            .compile(&block.text)
            .map_err(|e| error(e.to_string(), e.position()))?;
        let mut scope = Scope::new();
        let state = self
            .restored
            .remove(&block.key)
            .map_or_else(|| Dynamic::from_map(Map::new()), dynamic);
        scope.push_dynamic("state", state);
        let (result, added) = self.call(cx, &block.key, |engine| engine.run_ast_with_scope(&mut scope, &ast));
        show(cx, &scope);
        let (frames, named) = (self.shared.frames.take(), self.shared.named.take());
        if let Err(e) = result {
            for id in added {
                self.handlers.remove(&id);
            }
            return Err(eval_error(&e));
        }
        for (name, f) in &named {
            cx.handler(name, Some(takes(&ast, f)));
        }
        for f in ast.iter_functions().filter(|f| !f.name.starts_with("anon$")) {
            // One name can have a function for each number of arguments.
            let others = ast.iter_functions().filter(|o| o.name == f.name).count() > 1;
            cx.function(f.name, (!others).then_some(f.params.len()));
        }
        self.blocks.insert(
            block.key.clone(),
            Loaded {
                ast,
                scope,
                listeners: added,
                frames,
                named: named.into_iter().collect(),
            },
        );
        Ok(())
    }

    fn event(
        &mut self,
        cx: &mut Cx<'_>,
        block: &Block,
        listener: ListenerId,
        event: &Event,
    ) -> Result<(), ScriptError> {
        let (Some(f), Some(loaded)) = (self.handlers.get(&listener).cloned(), self.blocks.get(&block.key)) else {
            return Ok(());
        };
        let ast = loaded.ast.clone();
        let args = (takes(&ast, &f) > 0).then(|| event_map(event));
        let (result, _) = self.call(cx, &block.key, |engine| match args {
            Some(e) => f.call::<Dynamic>(engine, &ast, (e,)),
            None => f.call::<Dynamic>(engine, &ast, ()),
        });
        self.show(cx, block);
        result.map(drop).map_err(|e| eval_error(&e))
    }

    fn tick(&mut self, cx: &mut Cx<'_>, block: &Block, dt: f64) -> Result<(), ScriptError> {
        let Some(loaded) = self.blocks.get(&block.key) else {
            return Ok(());
        };
        if loaded.frames.is_empty() {
            return Ok(());
        }
        let (ast, frames) = (loaded.ast.clone(), loaded.frames.clone());
        let mut first = None;
        for f in frames {
            let (result, _) = self.call(cx, &block.key, |engine| f.call::<Dynamic>(engine, &ast, (dt as FLOAT,)));
            if let (Err(e), None) = (result, &first) {
                first = Some(eval_error(&e));
            }
        }
        self.show(cx, block);
        first.map_or(Ok(()), Err)
    }

    fn call(&mut self, block: &Block, name: &str, args: &[Value]) -> Result<Value, ScriptError> {
        let Some(loaded) = self.blocks.get(&block.key) else {
            return Ok(Value::Null);
        };
        let args: Vec<Dynamic> = args.iter().cloned().map(dynamic).collect();
        let options = CallFnOptions::new().eval_ast(false);
        let answer = self
            .engine
            .call_fn_with_options::<Dynamic>(options, &mut Scope::new(), &loaded.ast, name, args)
            .map_err(|e| eval_error(&e))?;
        Ok(value(&answer))
    }

    fn handle(&mut self, cx: &mut Cx<'_>, block: &Block, name: &str, args: &[Value]) -> Result<(), ScriptError> {
        let Some(loaded) = self.blocks.get(&block.key) else {
            return Ok(());
        };
        let Some(f) = loaded.named.get(name).cloned() else {
            return Ok(());
        };
        let ast = loaded.ast.clone();
        let args: Vec<Dynamic> = args.iter().cloned().map(dynamic).collect();
        let (result, _) = self.call(cx, &block.key, |engine| f.call::<Dynamic>(engine, &ast, args));
        self.show(cx, block);
        result.map(drop).map_err(|e| eval_error(&e))
    }

    fn edited(&mut self, block: &Block, name: &str, value: &Value) {
        let state = self.blocks.get_mut(&block.key).and_then(|l| l.scope.get_mut("state"));
        if let Some(mut state) = state.and_then(|s| s.write_lock::<Map>()) {
            state.insert(name.into(), dynamic(value.clone()));
        }
    }

    fn save(&mut self, block: &Block) -> Option<Value> {
        let state = self.blocks.get(&block.key)?.scope.get_value::<Dynamic>("state")?;
        Some(value(&state))
    }

    fn restore(&mut self, block: &Block, state: Value) {
        self.restored.insert(block.key.clone(), state);
    }

    fn unload(&mut self, _: &mut Cx<'_>, block: &Block) {
        if let Some(loaded) = self.blocks.remove(&block.key) {
            for id in loaded.listeners {
                self.handlers.remove(&id);
            }
        }
    }
}

/// An element as scripts hold it, which no other element ever is.
#[derive(Clone, Copy, PartialEq)]
struct Element(NodeId);

impl Element {
    /// Its node, or an error when it was taken off the page.
    fn on(self, doc: &Document) -> Fallible<NodeId> {
        match doc.tree().get(self.0) {
            Some(_) => Ok(self.0),
            None => Err("this element isn't on the page any more".into()),
        }
    }
}

/// The functions scripts call.
fn register(engine: &mut Engine, shared: &Rc<Shared>) {
    let found = |node: Option<NodeId>| node.map_or(Dynamic::UNIT, |n| Dynamic::from(Element(n)));
    engine.register_type_with_name::<Element>("Element");
    engine.register_fn("==", |a: Element, b: Element| a == b);
    engine.register_fn("!=", |a: Element, b: Element| a != b);
    let s = shared.clone();
    engine.register_fn("by_id", move |id: &str| found(s.doc.borrow().element_by_id(id)));
    let s = shared.clone();
    engine.register_fn("row", move |list: &str, key: &str| {
        found(s.doc.borrow().row_by_key(list, key))
    });
    let s = shared.clone();
    engine.register_fn("row", move |list: &str, key: INT| {
        found(s.doc.borrow().row_by_key(list, &key.to_string()))
    });
    let s = shared.clone();
    engine.register_get("exists", move |e: &mut Element| e.on(&s.doc.borrow()).is_ok());
    let s = shared.clone();
    let text = move |e: &mut Element| -> Fallible<String> {
        let doc = s.doc.borrow();
        let n = e.on(&doc)?;
        Ok(doc.text_content(n))
    };
    engine.register_get("text", text.clone()).register_fn("text", text);
    let s = shared.clone();
    let set_text = move |e: &mut Element, text: &str| -> Fallible<()> {
        let mut doc = s.doc.borrow_mut();
        let n = e.on(&doc)?;
        match doc.set_text(n, text) {
            Change::Failed(e) => Err(e.to_string().into()),
            _ => Ok(()),
        }
    };
    let set = set_text.clone();
    engine
        .register_set("text", move |e: &mut Element, text: ImmutableString| set(e, &text))
        .register_fn("set_text", set_text);
    let s = shared.clone();
    engine.register_fn("attr", move |e: &mut Element, name: &str| -> Fallible<Dynamic> {
        let doc = s.doc.borrow();
        let n = e.on(&doc)?;
        Ok(doc.attr(n, name).map_or(Dynamic::UNIT, |v| v.into()))
    });
    let s = shared.clone();
    engine.register_fn(
        "set_attr",
        move |e: &mut Element, name: &str, value: Dynamic| -> Fallible<()> {
            let mut doc = s.doc.borrow_mut();
            let n = e.on(&doc)?;
            let value = (!value.is_unit()).then(|| value.to_string());
            doc.set_attr(n, name, value.as_deref());
            Ok(())
        },
    );
    let s = shared.clone();
    engine.register_fn("has_class", move |e: &mut Element, class: &str| -> Fallible<bool> {
        let mut doc = s.doc.borrow_mut();
        let n = e.on(&doc)?;
        Ok(doc.element(n).has_class(class))
    });
    let s = shared.clone();
    engine.register_fn(
        "set_class",
        move |e: &mut Element, class: &str, on: bool| -> Fallible<()> {
            let mut doc = s.doc.borrow_mut();
            let n = e.on(&doc)?;
            doc.set_class(n, class, on);
            Ok(())
        },
    );
    let s = shared.clone();
    engine.register_fn("on", move |e: &mut Element, event: &str, f: FnPtr| -> Fallible<()> {
        let n = e.on(&s.doc.borrow())?;
        if !ruin::script::is_event_name(event) {
            return Err(format!("no event is called '{event}'").into());
        }
        s.listens.borrow_mut().push((n, event.to_owned(), f));
        Ok(())
    });
    let s = shared.clone();
    engine.register_fn("on", move |name: &str, f: FnPtr| -> Fallible<()> {
        if !ruin::bind::Model::is_function_name(name) {
            return Err(format!("markup can't call a handler named '{name}'").into());
        }
        s.named.borrow_mut().push((name.to_owned(), f));
        Ok(())
    });
    let s = shared.clone();
    engine.register_fn("each_frame", move |f: FnPtr| s.frames.borrow_mut().push(f));
}

/// How many arguments a closure takes: one for `|e| ...`, none for `|| ...`. Its captured variables come first in its
/// parameters.
fn takes(ast: &AST, f: &FnPtr) -> usize {
    let function = ast.iter_functions().find(|m| m.name == f.fn_name());
    function.map_or(0, |m| m.params.len().saturating_sub(f.curry().len()))
}

fn event_map(event: &Event) -> Dynamic {
    let mut map = Map::new();
    map.insert("kind".into(), ruin::script::event_name(&event.kind).into());
    map.insert("node".into(), Dynamic::from(Element(event.node)));
    let at = match event.kind {
        EventKind::Press { x, y }
        | EventKind::TouchAdjusted { x, y }
        | EventKind::Drag { x, y }
        | EventKind::Clicked { x, y, .. }
        | EventKind::Drop { x, y }
        | EventKind::ContextMenu { x, y, .. } => Some((x, y)),
        _ => None,
    };
    if let Some((x, y)) = at {
        map.insert("x".into(), Dynamic::from_float(x as FLOAT));
        map.insert("y".into(), Dynamic::from_float(y as FLOAT));
    }
    match &event.kind {
        EventKind::Custom { detail, .. } => {
            map.insert("detail".into(), detail.to_string().into());
        }
        EventKind::Clicked { count, .. } => {
            map.insert("count".into(), Dynamic::from_int((*count).into()));
        }
        EventKind::Keyboard {
            key, down, repeat, ..
        } => {
            map.insert("key".into(), key.to_string().into());
            map.insert("down".into(), (*down).into());
            map.insert("repeat".into(), (*repeat).into());
        }
        _ => {}
    }
    Dynamic::from_map(map)
}

fn error(message: String, at: Position) -> ScriptError {
    match (at.line(), at.position()) {
        (Some(line), Some(column)) => ScriptError::at(message, line as u32, column as u32),
        (Some(line), None) => ScriptError {
            line: Some(line as u32),
            ..ScriptError::new(message)
        },
        _ => ScriptError::new(message),
    }
}

fn eval_error(e: &EvalAltResult) -> ScriptError {
    error(e.to_string(), e.position())
}

/// A script's value as [`Value`] has it; what JSON can't say (a closure, say) is `Null`.
fn value(d: &Dynamic) -> Value {
    let d = d.flatten_clone();
    if let Ok(b) = d.as_bool() {
        Value::Bool(b)
    } else if let Ok(n) = d.as_int() {
        Value::Num(n as f64)
    } else if let Ok(n) = d.as_float() {
        Value::Num(n)
    } else if d.is_string() {
        Value::Str(d.into_string().unwrap_or_default())
    } else if d.is_array() {
        Value::List(d.into_array().unwrap_or_default().iter().map(value).collect())
    } else if let Some(map) = d.try_cast::<Map>() {
        Value::Map(map.iter().map(|(k, v)| (k.to_string(), value(v))).collect())
    } else {
        Value::Null
    }
}

/// Whether `d` is `v`, as [`value`] would make it.
fn same(d: &Dynamic, v: &Value) -> bool {
    match v {
        Value::Null => value(d) == Value::Null,
        Value::Bool(b) => d.as_bool() == Ok(*b),
        Value::Num(n) => d.as_int().map(|i| i as f64).or_else(|_| d.as_float()) == Ok(*n),
        Value::Str(s) => d.read_lock::<ImmutableString>().is_some_and(|d| d.as_str() == s),
        Value::List(l) => d
            .read_lock::<Array>()
            .is_some_and(|d| d.len() == l.len() && d.iter().zip(l).all(|(d, v)| same(d, v))),
        Value::Map(m) => d.read_lock::<Map>().is_some_and(|d| {
            let mut fields = d.iter().zip(m);
            d.len() == m.len() && fields.all(|((name, d), (old, v))| name == old && same(d, v))
        }),
    }
}

/// A [`Value`] as a script's; whole numbers come back as integers, as Rhai counts.
fn dynamic(v: Value) -> Dynamic {
    match v {
        Value::Null => Dynamic::UNIT,
        Value::Bool(b) => b.into(),
        Value::Num(n) if n.fract() == 0.0 && n.abs() < 9.0e15 => Dynamic::from_int(n as INT),
        Value::Num(n) => Dynamic::from_float(n),
        Value::Str(s) => s.into(),
        Value::List(l) => Dynamic::from_array(l.into_iter().map(dynamic).collect()),
        Value::Map(m) => Dynamic::from_map(m.into_iter().map(|(k, v)| (k.into(), dynamic(v))).collect()),
    }
}
