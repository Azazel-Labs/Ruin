//! A [`Runtime`] for Rhai, a small scripting language written in Rust, for `<script type="text/rhai">` blocks: a
//! sample of plugging a language into Ruin's script blocks. Ruin itself runs no language; a game registers the
//! runtimes it wants, this one or its own, with [`Scripts::register`].
//!
//! Each block runs in its own scope, where `state` is a map that survives hot reloads: a block sets what it keeps
//! there, and its new code finds it again. A block reads and changes the page through a few functions, with
//! elements as numbers:
//!
//! - `by_id(id)`: the element with that `id`, or `()` if there's none.
//! - `text(node)` and `set_text(node, text)`: the text inside an element.
//! - `attr(node, name)`, `set_attr(node, name, value)` (`()` removes it) and `set_class(node, class, on)`.
//! - `on(node, event, |e| ...)`: calls the closure when the event (one of [`EVENTS`](ruin::script::EVENTS), or an event of the app's own
//!   by its name, such as `knob-change`) reaches the element or something inside it. `e` is a map with the event's
//!   `kind`, `node`, and where it has them, `x` and `y`, or an app's event's `detail`.
//! - `each_frame(|dt| ...)`: calls the closure each frame with the seconds since the last.
//! - `print(...)` and `debug(...)`: lines for [`Rhai::output`].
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
//!     "<p id=score>-</p><script type=text/rhai>
//!         state.points = state.points ?? 10;
//!         set_text(by_id(\"score\"), `${state.points} points`);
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

use rhai::{AST, Dynamic, Engine, EvalAltResult, FLOAT, FnPtr, INT, Map, Position, Scope};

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
    frames: RefCell<Vec<FnPtr>>,
    output: Rc<RefCell<Vec<String>>>,
}

struct Loaded {
    ast: AST,
    scope: Scope<'static>,
    listeners: Vec<ListenerId>,
    frames: Vec<FnPtr>,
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
        let frames = self.shared.frames.take();
        if let Some(loaded) = self.blocks.get_mut(key) {
            loaded.listeners.extend(&added);
            loaded.frames.extend(frames);
        } else if !frames.is_empty() {
            // From a top level that's running: `load` keeps them.
            self.shared.frames.replace(frames);
        }
        (result, added)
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
        let frames = self.shared.frames.take();
        if let Err(e) = result {
            for id in added {
                self.handlers.remove(&id);
            }
            return Err(eval_error(&e));
        }
        self.blocks.insert(
            block.key.clone(),
            Loaded {
                ast,
                scope,
                listeners: added,
                frames,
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
        let args = takes_argument(&ast, &f).then(|| event_map(event));
        let (result, _) = self.call(cx, &block.key, |engine| match args {
            Some(e) => f.call::<Dynamic>(engine, &ast, (e,)),
            None => f.call::<Dynamic>(engine, &ast, ()),
        });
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
        first.map_or(Ok(()), Err)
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

/// The functions scripts call.
fn register(engine: &mut Engine, shared: &Rc<Shared>) {
    let s = shared.clone();
    engine.register_fn("by_id", move |id: &str| -> Dynamic {
        s.doc
            .borrow()
            .element_by_id(id)
            .map_or(Dynamic::UNIT, |n| Dynamic::from_int(handle(n)))
    });
    let s = shared.clone();
    engine.register_fn("text", move |node: INT| -> Fallible<String> {
        let doc = s.doc.borrow();
        let n = node_in(&doc, node)?;
        Ok(doc
            .tree()
            .descendants(n)
            .filter_map(|n| doc.tree().get(n)?.text())
            .collect())
    });
    let s = shared.clone();
    engine.register_fn("set_text", move |node: INT, text: &str| -> Fallible<()> {
        let mut doc = s.doc.borrow_mut();
        let n = node_in(&doc, node)?;
        // Its first text child takes the text; an element with none gets one.
        let has_text = doc
            .tree()
            .children(n)
            .any(|c| doc.tree().get(c).is_some_and(|c| c.text().is_some()));
        if has_text || doc.tree().get(n).is_some_and(|x| x.text().is_some()) {
            doc.set_text(n, text);
        } else {
            doc.create_text(n, None, text).map_err(|e| format!("{e:?}"))?;
        }
        Ok(())
    });
    let s = shared.clone();
    engine.register_fn("attr", move |node: INT, name: &str| -> Fallible<Dynamic> {
        let doc = s.doc.borrow();
        let n = node_in(&doc, node)?;
        Ok(doc.attr(n, name).map_or(Dynamic::UNIT, |v| v.into()))
    });
    let s = shared.clone();
    engine.register_fn(
        "set_attr",
        move |node: INT, name: &str, value: Dynamic| -> Fallible<()> {
            let mut doc = s.doc.borrow_mut();
            let n = node_in(&doc, node)?;
            let value = (!value.is_unit()).then(|| value.to_string());
            doc.set_attr(n, name, value.as_deref());
            Ok(())
        },
    );
    let s = shared.clone();
    engine.register_fn("set_class", move |node: INT, class: &str, on: bool| -> Fallible<()> {
        let mut doc = s.doc.borrow_mut();
        let n = node_in(&doc, node)?;
        doc.set_class(n, class, on);
        Ok(())
    });
    let s = shared.clone();
    engine.register_fn("on", move |node: INT, event: &str, f: FnPtr| -> Fallible<()> {
        let n = node_in(&s.doc.borrow(), node)?;
        if !ruin::script::is_event_name(event) {
            return Err(format!("no event is called '{event}'").into());
        }
        s.listens.borrow_mut().push((n, event.to_owned(), f));
        Ok(())
    });
    let s = shared.clone();
    engine.register_fn("each_frame", move |f: FnPtr| s.frames.borrow_mut().push(f));
}

/// An element as scripts hold it: [`NodeId::to_bits`], which no other element ever has.
fn handle(node: NodeId) -> INT {
    node.to_bits() as INT
}

fn node_in(doc: &Document, node: INT) -> Fallible<NodeId> {
    NodeId::from_bits(node as u64)
        .filter(|&n| doc.tree().get(n).is_some())
        .ok_or_else(|| format!("{node} is no element on the page").into())
}

/// Whether a handler takes the event: `|e| ...` does, `|| ...` doesn't. A closure's captured variables come
/// first in its parameters.
fn takes_argument(ast: &AST, f: &FnPtr) -> bool {
    ast.iter_functions()
        .find(|m| m.name == f.fn_name())
        .is_some_and(|m| m.params.len() > f.curry().len())
}

fn event_map(event: &Event) -> Dynamic {
    let mut map = Map::new();
    map.insert("kind".into(), ruin::script::event_name(&event.kind).into());
    map.insert("node".into(), Dynamic::from_int(handle(event.node)));
    let at = match event.kind {
        EventKind::Press { x, y }
        | EventKind::TouchAdjusted { x, y }
        | EventKind::Drag { x, y }
        | EventKind::Drop { x, y }
        | EventKind::ContextMenu { x, y, .. } => Some((x, y)),
        _ => None,
    };
    if let Some((x, y)) = at {
        map.insert("x".into(), Dynamic::from_float(x as FLOAT));
        map.insert("y".into(), Dynamic::from_float(y as FLOAT));
    }
    if let EventKind::Custom { detail, .. } = &event.kind {
        map.insert("detail".into(), detail.to_string().into());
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
