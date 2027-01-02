//! What a component keeps from one build of the page to the next, and the functions that ask for it: `use_state`,
//! `use_ref`, `use_memo`, `use_effect` and `use_context`. The compile step gives each call a name as its first argument
//! (`markup.rs`).

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::{Arc, OnceLock};

use ruin::NodeId;
use rune::alloc::clone::TryClone;
use rune::runtime::{Function, InstAddress, Memory, Object, Output, Protocol, VmError, VmResult};
use rune::{Any, ContextError, Hash, Module, Value};

use super::markup::{Needed, Prop, Type};
use super::node::{Made, Table, shown};
use super::value::{text_of, type_name, value};

// Rune's functions are Send and can't hold what's being built, so it's here while a component runs.
thread_local! {
    static SCOPE: RefCell<Option<Scope>> = const { RefCell::new(None) };
}

/// A component while its function runs.
pub(super) struct Scope {
    component: String,
    hooks: Hooks,
    /// How often each name was asked for: a function with hooks that's called twice has two of each.
    asked: HashMap<String, usize>,
    /// The hooks asked for, by their place in `hooks`.
    reached: Vec<HookId>,
    context: Option<Rc<Provided>>,
    changed: Rc<Cell<bool>>,
    has_props: bool,
    /// What's wrong with how the component is used, and that as a code, which is for where that is and not for its own code.
    pub blame: Option<(&'static str, String)>,
}

type HookId = (String, usize);

/// What one component has kept.
#[derive(Default, Clone)]
pub(super) struct Hooks {
    kept: HashMap<HookId, Hook>,
    /// Those of its effects that are to run, in order.
    due: Vec<HookId>,
    /// What ends effects that are no longer asked for.
    endings: Vec<Value>,
}

#[derive(Clone)]
enum Hook {
    State(State),
    Ref(Ref),
    Memo(Vec<Snap>, Value),
    Effect {
        depends: Option<Vec<Snap>>,
        run: Value,
        /// What it returned: how to end it.
        end: Option<Value>,
    },
}

/// What a `<Provide>` gives to the components in it, and the one it's in.
pub(super) struct Provided {
    pub values: Value,
    pub outer: Option<Rc<Provided>>,
}

impl Scope {
    pub fn new(component: &str, hooks: Hooks, context: Option<Rc<Provided>>, changed: Rc<Cell<bool>>) -> Scope {
        Scope {
            component: component.to_owned(),
            hooks,
            asked: HashMap::new(),
            reached: vec![],
            context,
            changed,
            has_props: false,
            blame: None,
        }
    }

    /// Runs `f` with this as the component that hooks are of, and gives it back with what `f` returned.
    pub fn during<T>(self, f: impl FnOnce() -> T) -> (Scope, T) {
        let outer = SCOPE.with(|s| s.replace(Some(self)));
        let result = f();
        let scope = SCOPE.with(|s| s.replace(outer));
        (scope.expect("nothing else takes it"), result)
    }

    /// Lets go of the hooks that the component had before and didn't ask for now.
    pub fn finish(mut self) -> Hooks {
        let reached = std::mem::take(&mut self.reached);
        if reached.len() < self.hooks.kept.len() {
            let gone: Vec<_> = self
                .hooks
                .kept
                .keys()
                .filter(|id| !reached.contains(id))
                .cloned()
                .collect();
            for id in gone {
                if let Some(Hook::Effect { end: Some(end), .. }) = self.hooks.kept.remove(&id) {
                    self.hooks.endings.push(end);
                }
                self.hooks.due.retain(|due| *due != id);
            }
        }
        self.hooks
    }

    fn id(&mut self, name: &str) -> HookId {
        let n = self.asked.entry(name.to_owned()).or_default();
        *n += 1;
        let id = (name.to_owned(), *n);
        self.reached.push(id.clone());
        id
    }
}

impl Hooks {
    pub fn has_due(&self) -> bool {
        !self.due.is_empty() || !self.endings.is_empty()
    }

    /// The effects to run now, as functions: first what ends the last ones, then each with its place in here.
    pub fn take_due(&mut self) -> (Vec<Value>, Vec<(HookId, Value)>) {
        let mut ends = std::mem::take(&mut self.endings);
        let mut runs = vec![];
        for id in std::mem::take(&mut self.due) {
            if let Some(Hook::Effect { run, end, .. }) = self.kept.get_mut(&id) {
                ends.extend(end.take());
                runs.push((id, run.clone()));
            }
        }
        (ends, runs)
    }

    /// Keeps what effect `id` returned.
    pub fn ran(&mut self, id: &HookId, returned: Value) {
        if let Some(Hook::Effect { end, .. }) = self.kept.get_mut(id)
            && returned.borrow_ref::<Function>().is_ok()
        {
            *end = Some(returned);
        }
    }

    /// The code is another version, and what it worked out before may not be what it would now.
    pub fn reloaded(&mut self) {
        self.kept.retain(|_, hook| match hook {
            Hook::Memo(..) => false,
            Hook::Effect { depends, .. } => {
                *depends = None;
                true
            }
            Hook::State(state) => {
                state.reloaded.set(true);
                true
            }
            Hook::Ref(_) => true,
        });
    }

    /// What ends its effects, as the component leaves the page.
    pub fn take_endings(&mut self) -> Vec<Value> {
        let mut ends = std::mem::take(&mut self.endings);
        let mut ids: Vec<_> = self.kept.keys().cloned().collect();
        ids.sort();
        for id in ids {
            if let Some(Hook::Effect { end, .. }) = self.kept.get_mut(&id) {
                ends.extend(end.take());
            }
        }
        ends
    }
}

/// What the component that's being built has of hook `f`, or that there's none.
fn scoped<T>(hook: &str, f: impl FnOnce(&mut Scope) -> Result<T, VmError>) -> Result<T, VmError> {
    SCOPE.with(|s| match &mut *s.borrow_mut() {
        Some(scope) => f(scope),
        None => Err(VmError::panic(format!(
            "`{hook}` is for while a component is built: call it in the component, and not in a handler or an effect"
        ))),
    })
}

fn is_building() -> bool {
    SCOPE.with(|s| s.borrow().is_some())
}

/// What `use_state` gives. Every copy is the same state.
#[derive(Any, Clone)]
#[rune(item = ::ruin)]
pub(super) struct State {
    value: Rc<RefCell<Value>>,
    /// The type of what it began with.
    began: Hash,
    /// Whether the code is another version since it was asked for.
    reloaded: Rc<Cell<bool>>,
    /// Tells the page that it's from something else now.
    changed: Rc<Cell<bool>>,
}

impl State {
    fn get(&self) -> Value {
        self.value.borrow().clone()
    }

    fn set(&self, to: Value) -> Result<(), VmError> {
        if is_building() {
            return Err(VmError::panic(
                "a state changes in a handler or an effect, and not while the page is built from it".to_owned(),
            ));
        }
        *self.value.borrow_mut() = to;
        self.changed.set(true);
        Ok(())
    }

    /// The code is another version, which begins with `first`: false when that's of another type, so this is of no use to
    /// it. An object gets the fields that are new.
    fn adopt(&self, first: &Value) -> Result<bool, VmError> {
        self.reloaded.set(false);
        if first.type_hash() != self.began {
            return Ok(false);
        }
        let now = self.get();
        let (Ok(mut now), Ok(first)) = (now.borrow_mut::<Object>(), first.borrow_ref::<Object>()) else {
            return Ok(true);
        };
        for (name, v) in first.iter() {
            if !now.contains_key(name.as_str()) {
                now.insert(name.try_clone()?, v.clone())?;
            }
        }
        Ok(true)
    }
}

/// `state.value += by` and its kin, which Rune asks of a type of ours and not of the value in it.
fn changed_by(now: &Value, sign: &str, by: &Value) -> Result<Value, VmError> {
    Ok(match (now.as_integer::<i64>(), by.as_integer::<i64>()) {
        (Ok(a), Ok(b)) => match sign {
            "+" => a.checked_add(b),
            "-" => a.checked_sub(b),
            "*" => a.checked_mul(b),
            "/" => a.checked_div(b),
            _ => a.checked_rem(b),
        }
        .map(value)
        .ok_or_else(|| VmError::panic(format!("`{a} {sign} {b}` has no result")))?,
        _ => match (now.as_float(), by.as_float()) {
            (Ok(a), Ok(b)) => value(match sign {
                "+" => a + b,
                "-" => a - b,
                "*" => a * b,
                "/" => a / b,
                _ => a % b,
            }),
            _ => {
                let (Ok(a), true, Some(b)) = (now.borrow_string_ref(), sign == "+", text_of(by)) else {
                    let (a, b) = (type_name(now), type_name(by));
                    return Err(VmError::panic(format!("`{sign}=` can't be done to {a} with {b}")));
                };
                value(format!("{}{b}", &*a))
            }
        },
    })
}

/// What `use_ref` gives: a value that the page isn't built from, or an element, as the `ref` it's given as.
#[derive(Any, Clone)]
#[rune(item = ::ruin)]
pub(super) struct Ref(Rc<Referred>);

struct Referred {
    current: RefCell<Value>,
    node: Cell<Option<NodeId>>,
}

impl Ref {
    fn get(&self) -> Value {
        self.0.current.borrow().clone()
    }

    fn set(&self, to: Value) {
        *self.0.current.borrow_mut() = to;
    }

    pub fn is_of(&self, node: NodeId) {
        self.0.node.set(Some(node));
    }
}

/// A value as it was, to tell whether it's the same now.
#[derive(Clone, PartialEq)]
enum Snap {
    Nothing,
    Bool(bool),
    Int(i64),
    Float(u64),
    Text(String),
    List(Vec<Snap>),
    Object(Vec<(String, Snap)>),
}

impl Snap {
    fn of(value: &Value, depth: usize) -> Result<Snap, VmError> {
        if depth > 32 {
            return Err(VmError::panic("this is too deep to tell whether it changed".to_owned()));
        }
        if let Ok(text) = value.borrow_string_ref() {
            return Ok(Snap::Text(text.to_owned()));
        }
        if let Ok(n) = value.as_integer::<i64>() {
            return Ok(Snap::Int(n));
        }
        if let Ok(n) = value.as_float() {
            return Ok(Snap::Float(n.to_bits()));
        }
        if let Ok(b) = value.as_bool() {
            return Ok(Snap::Bool(b));
        }
        if value.into_unit().is_ok() {
            return Ok(Snap::Nothing);
        }
        if let Ok(state) = value.borrow_ref::<State>() {
            return Snap::of(&state.get(), depth + 1);
        }
        if let Ok(option) = value.borrow_ref::<Option<Value>>() {
            let inside = option.iter().map(|v| Snap::of(v, depth + 1));
            return Ok(Snap::List(inside.collect::<Result<_, _>>()?));
        }
        if let Ok(list) = value.borrow_ref::<rune::runtime::Vec>() {
            let inside = list.iter().map(|v| Snap::of(v, depth + 1));
            return Ok(Snap::List(inside.collect::<Result<_, _>>()?));
        }
        if let Ok(object) = value.borrow_ref::<Object>() {
            let fields = object
                .iter()
                .map(|(k, v)| Ok::<_, VmError>((k.as_str().to_owned(), Snap::of(v, depth + 1)?)));
            let mut fields = fields.collect::<Result<Vec<_>, _>>()?;
            fields.sort_by(|a, b| a.0.cmp(&b.0));
            return Ok(Snap::Object(fields));
        }
        if let Some(text) = text_of(value) {
            return Ok(Snap::Text(text));
        }
        let what = type_name(value);
        Err(VmError::panic(format!(
            "it can't be told whether {what} changed: depend on a value of it, such as its id"
        )))
    }

    fn all(list: &Value, hook: &str) -> Result<Vec<Snap>, VmError> {
        match list.borrow_ref::<rune::runtime::Vec>() {
            Ok(list) => list.iter().map(|v| Snap::of(v, 0)).collect(),
            Err(_) => Err(VmError::panic(format!(
                "what `{hook}` depends on is a list, as `[id]`, and not {}",
                type_name(list)
            ))),
        }
    }
}

/// Whether both are the same text, number or `bool`. Of what has something in it, the same one may have changed inside.
pub(super) fn is_same(a: &Value, b: &Value) -> bool {
    let (Ok(a), Ok(b)) = (Snap::of(a, 0), Snap::of(b, 0)) else {
        return false;
    };
    a == b && !matches!(a, Snap::List(_) | Snap::Object(_))
}

fn is_function(value: &Value) -> bool {
    value.borrow_ref::<Function>().is_ok()
}

fn run(f: &Value) -> Result<Value, VmError> {
    let f = f.borrow_ref::<Function>().map_err(VmError::from)?;
    f.call::<Value>(()).into_result()
}

fn use_state(name: &str, args: &[Value]) -> Result<Value, VmError> {
    let id = scoped("use_state", |s| Ok(s.id(name)))?;
    let kept = scoped("use_state", |s| match s.hooks.kept.get(&id) {
        Some(Hook::State(state)) => Ok(Some(state.clone())),
        _ => Ok(None),
    })?;
    if let Some(state) = &kept
        && !state.reloaded.get()
    {
        return Ok(value(state.clone()));
    }
    let first = match args.first() {
        // A state that takes work to make is made once: `use_state(|| …)`.
        Some(f) if is_function(f) => run(f)?,
        Some(v) => v.clone(),
        None => value(()),
    };
    if let Some(state) = kept
        && state.adopt(&first)?
    {
        return Ok(value(state));
    }
    scoped("use_state", |s| {
        let state = State {
            began: first.type_hash(),
            reloaded: Rc::default(),
            value: Rc::new(RefCell::new(first)),
            changed: s.changed.clone(),
        };
        s.hooks.kept.insert(id, Hook::State(state.clone()));
        Ok(value(state))
    })
}

fn use_ref(name: &str, args: &[Value]) -> Result<Value, VmError> {
    scoped("use_ref", |s| {
        let id = s.id(name);
        if let Some(Hook::Ref(r)) = s.hooks.kept.get(&id) {
            return Ok(value(r.clone()));
        }
        let first = args.first().cloned().unwrap_or_else(|| value(()));
        let r = Ref(Rc::new(Referred {
            current: RefCell::new(first),
            node: Cell::new(None),
        }));
        s.hooks.kept.insert(id, Hook::Ref(r.clone()));
        Ok(value(r))
    })
}

fn use_memo(name: &str, args: &[Value]) -> Result<Value, VmError> {
    let [f, depends] = args else {
        return Err(VmError::panic(
            "`use_memo` takes a function and what it depends on: `use_memo(|| …, [list])`".to_owned(),
        ));
    };
    let depends = Snap::all(depends, "use_memo")?;
    let (id, kept) = scoped("use_memo", |s| {
        let id = s.id(name);
        let kept = match s.hooks.kept.get(&id) {
            Some(Hook::Memo(before, made)) if *before == depends => Some(made.clone()),
            _ => None,
        };
        Ok((id, kept))
    })?;
    if let Some(made) = kept {
        return Ok(made);
    }
    let made = run(f)?;
    scoped("use_memo", |s| {
        s.hooks.kept.insert(id, Hook::Memo(depends, made.clone()));
        Ok(())
    })?;
    Ok(made)
}

fn use_effect(name: &str, args: &[Value]) -> Result<Value, VmError> {
    let (f, depends) = match args {
        [f] => (f, None),
        [f, depends] => (f, Some(Snap::all(depends, "use_effect")?)),
        _ => (&value(()), None),
    };
    if !is_function(f) {
        return Err(VmError::panic(
            "`use_effect` takes a function, and a list of what it depends on: `use_effect(|| …, [id])`".to_owned(),
        ));
    }
    scoped("use_effect", |s| {
        let id = s.id(name);
        let (before, end) = match s.hooks.kept.remove(&id) {
            Some(Hook::Effect { depends, end, .. }) => (Some(depends), end),
            _ => (None, None),
        };
        let same = depends.is_some() && before.as_ref() == Some(&depends);
        if !same && !s.hooks.due.contains(&id) {
            s.hooks.due.push(id.clone());
        }
        let run = f.clone();
        s.hooks.kept.insert(id, Hook::Effect { depends, run, end });
        Ok(value(()))
    })
}

fn use_context(_: &str, args: &[Value]) -> Result<Value, VmError> {
    let Some(name) = args
        .first()
        .and_then(|n| n.borrow_string_ref().ok().map(|n| n.to_owned()))
    else {
        return Err(VmError::panic(
            "`use_context` takes the name of what a `<Provide>` gives: `use_context(\"theme\")`".to_owned(),
        ));
    };
    scoped("use_context", |s| {
        let mut at = s.context.clone();
        while let Some(provided) = at {
            if let Ok(values) = provided.values.borrow_ref::<Object>()
                && let Some(v) = values.get(name.as_str())
            {
                return Ok(v.clone());
            }
            at = provided.outer.clone();
        }
        match args.get(1) {
            Some(otherwise) => Ok(otherwise.clone()),
            None => Err(VmError::panic(format!(
                "`{}` isn't in a `<Provide {name}={{…}}>`: put one around it, or say what's used without one, as \
                 `use_context(\"{name}\", …)`",
                s.component
            ))),
        }
    })
}

/// A component's props as it names them: see [`super::markup::Signature`].
fn props(table: &Table, number: usize, given: Value) -> Result<Value, VmError> {
    let signature = &table.signatures[number];
    // A component asks before anything in it does.
    let is_components = SCOPE.with(|s| {
        s.borrow_mut()
            .as_mut()
            .is_some_and(|s| !std::mem::replace(&mut s.has_props, true))
    });
    let blame_as = |code: &'static str, message: String| {
        // A component's caller is told, and for another function the call is where the code is.
        SCOPE.with(|s| {
            if let Some(scope) = &mut *s.borrow_mut()
                && is_components
            {
                scope.blame = Some((code, message.clone()));
            }
        });
        VmError::panic(message)
    };
    let blame = |message| blame_as("component", message);
    let Ok(object) = given.borrow_ref::<Object>() else {
        let what = type_name(&given);
        return Err(blame(format!(
            "`{}` is given its props as an object, and not {what}",
            signature.function
        )));
    };
    let mut out = Object::new();
    let mut put = |name: &str, value: Value| {
        let name = name.try_into().expect("there's memory for a name");
        out.insert(name, value).expect("there's memory for a prop");
    };
    for prop in &signature.props {
        match object.get(prop.name.as_str()) {
            Some(v) => match fitting(v, prop) {
                Ok(v) => put(&prop.name, v),
                Err(what) => {
                    let what = format!(
                        "`{}` of `<{}>` is {what}, and not {}",
                        prop.name,
                        signature.function,
                        type_name(v)
                    );
                    return Err(blame(what));
                }
            },
            None => match prop.needed {
                Needed::Default => {}
                Needed::Optional => put(&prop.name, value(None::<Value>)),
                Needed::Yes => {
                    let message = format!("`<{}>` needs `{}`", signature.function, prop.name);
                    return Err(blame_as("missing-prop", message));
                }
            },
        }
    }
    let mut others: Vec<_> = object
        .iter()
        .map(|(k, v)| (k.as_str(), v))
        .filter(|(k, _)| !signature.props.iter().any(|p| p.name == *k))
        .collect();
    others.sort_by_key(|(k, _)| *k);
    if signature.rest {
        let mut rest = Object::new();
        for (name, v) in others {
            // No children are still a list of none, which nobody asked for.
            if name == "children" && is_empty(v) {
                continue;
            }
            let name = name.try_into().expect("there's memory for a name");
            rest.insert(name, v.clone()).expect("there's memory for a prop");
        }
        put("..", value(rest));
    } else if let Some((name, _)) = others.iter().find(|(name, v)| *name != "children" || !is_empty(v)) {
        return Err(blame(signature.unknown(name)));
    }
    Ok(value(out))
}

fn is_empty(children: &Value) -> bool {
    use super::node::Child;
    match children.borrow_ref::<Made>() {
        Ok(made) => matches!(&made.0, Child::List(list) if list.is_empty()),
        Err(_) => false,
    }
}

/// `value` as what `prop` is, or what it has to be.
fn fitting(given: &Value, prop: &Prop) -> Result<Value, String> {
    if prop.needed == Needed::Optional {
        // Given as an option already, as a field of the app's may be.
        let inside = match given.borrow_ref::<Option<Value>>() {
            Ok(option) => match &*option {
                Some(v) => v.clone(),
                None => return Ok(given.clone()),
            },
            Err(_) if given.into_unit().is_ok() => return Ok(value(None::<Value>)),
            Err(_) => given.clone(),
        };
        return Ok(value(Some(prop.of.fit(&inside)?)));
    }
    prop.of.fit(given)
}

impl Type {
    fn fit(&self, given: &Value) -> Result<Value, String> {
        let fits = match self {
            Type::Any => true,
            Type::Text => given.borrow_string_ref().is_ok(),
            Type::Int => given.as_integer::<i64>().is_ok(),
            Type::Float => match given.as_integer::<i64>() {
                // `size={3}` is as good as 3.0, and arithmetic with it needs the one.
                Ok(n) => return Ok(value(n as f64)),
                Err(_) => given.as_float().is_ok(),
            },
            Type::Bool => given.as_bool().is_ok(),
            Type::Function => is_function(given),
            Type::Object => given.borrow_ref::<Object>().is_ok(),
            Type::Element => shown(given.clone(), "a prop").is_ok(),
            Type::List(of) => match given.borrow_ref::<rune::runtime::Vec>() {
                Ok(list) if **of != Type::Any => {
                    if let Some(Err(what)) = list.iter().map(|v| of.fit(v)).find(Result::is_err) {
                        return Err(format!("a list, each of which is {what}"));
                    }
                    true
                }
                found => found.is_ok(),
            },
            Type::Named(name) => given.type_info().to_string().rsplit("::").next() == Some(name),
        };
        if fits { Ok(given.clone()) } else { Err(self.describe()) }
    }
}

type Hooked = fn(&str, &[Value]) -> Result<Value, VmError>;

pub(super) fn install(m: &mut Module, table: Arc<OnceLock<Table>>) -> Result<(), ContextError> {
    let hooks: [(&str, Hooked); 5] = [
        ("use_state", use_state),
        ("use_ref", use_ref),
        ("use_memo", use_memo),
        ("use_effect", use_effect),
        ("use_context", use_context),
    ];
    for (name, hook) in hooks {
        let call = move |memory: &mut dyn Memory, at: InstAddress, count: usize, out: Output| -> VmResult<()> {
            let args = rune::vm_try!(memory.slice_at(at, count)).to_vec();
            let (id, args) = match args.split_first() {
                Some((id, args)) => (id.borrow_string_ref().map(|s| s.to_owned()).unwrap_or_default(), args),
                None => (String::new(), &args[..]),
            };
            let result = rune::vm_try!(hook(&id, args));
            rune::vm_try!(out.store(memory, result));
            VmResult::Ok(())
        };
        m.raw_function(name, call).build()?;
    }
    m.function("props", move |number: usize, given: Value| -> VmResult<Value> {
        let table = table.get().expect("it runs only once it's compiled");
        match props(table, number, given) {
            Ok(v) => VmResult::Ok(v),
            Err(e) => VmResult::Err(e),
        }
    })
    .build()?;

    m.ty::<State>()?;
    m.field_function(&Protocol::GET, "value", |s: &State| s.get())?;
    m.field_function(&Protocol::SET, "value", |s: &State, to: Value| result(s.set(to)))?;
    m.associated_function("set", |s: &State, to: Value| result(s.set(to)))?;
    m.associated_function("toggle", |s: &State| match s.get().as_bool() {
        Ok(on) => result(s.set(value(!on))),
        Err(_) => VmResult::panic(format!("`toggle` is for a bool, and this is {}", type_name(&s.get()))),
    })?;
    m.associated_function("update", |s: &State, f: Value| -> VmResult<()> {
        let f = rune::vm_try!(f.borrow_ref::<Function>());
        let new = rune::vm_try!(f.call::<Value>((s.get(),)));
        result(s.set(new))
    })?;

    m.ty::<Ref>()?;
    m.field_function(&Protocol::GET, "current", |r: &Ref| r.get())?;
    m.field_function(&Protocol::SET, "current", |r: &Ref, to: Value| r.set(to))?;
    for (protocol, sign) in [
        (&Protocol::ADD_ASSIGN, "+"),
        (&Protocol::SUB_ASSIGN, "-"),
        (&Protocol::MUL_ASSIGN, "*"),
        (&Protocol::DIV_ASSIGN, "/"),
        (&Protocol::REM_ASSIGN, "%"),
    ] {
        m.field_function(protocol, "value", move |s: &State, by: Value| {
            result(changed_by(&s.get(), sign, &by).and_then(|v| s.set(v)))
        })?;
        m.field_function(protocol, "current", move |r: &Ref, by: Value| {
            result(changed_by(&r.get(), sign, &by).map(|v| r.set(v)))
        })?;
    }
    Ok(())
}

fn result(of: Result<(), VmError>) -> VmResult<()> {
    match of {
        Ok(()) => VmResult::Ok(()),
        Err(e) => VmResult::Err(e),
    }
}
