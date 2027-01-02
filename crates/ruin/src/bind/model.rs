//! Binding in markup: see [`Model`].

mod blocks;
mod calls;
mod data;
mod expr;
mod leftover;
mod markup;
mod names;
mod one_way;
pub(in crate::bind) mod path;
mod pressed;
mod pseudo;
mod translation;
use crate::{Change, SetError};
#[doc(hidden)]
pub use blocks::edit::Edit;
pub use blocks::{ComponentEvent, ComponentInfo, ComponentLibrary};
pub use calls::{Answer, Argument, Function, Handler, Outcome};
pub use data::{Data, find_path, find_row};
pub(crate) use leftover::lints as leftover_lints;
pub(crate) use markup::asks_for_a_value;
pub(crate) use pseudo::{Said, has_words};
pub use translation::{Message, Translation, TranslationArg};

use std::borrow::Cow;
use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::fmt::{self, Write as _};
use std::rc::Rc;

use ruin_css::sort::Sort as _;

use crate::document::{Document, EVENTS, NodeId, StyleError, is_event_name};

use crate::bind::{AnyGame, Binding, Bindings, Var};
use crate::style::{MOST_NUMBERS, NumberValue};
use calls::{Calls, Does, Memos, Named};
use expr::{Expr, Name, Place};
use names::{Slot, Source, Sources};

const KEY: &str = "data-key";

/// A value an expression in markup works with.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Bool(bool),
    Num(f64),
    Str(Rc<str>),
}

impl Value {
    /// Whether it counts as true: `true`, a number but zero, or text that isn't empty.
    pub fn truthy(&self) -> bool {
        match self {
            Value::Bool(b) => *b,
            Value::Num(n) => *n != 0.0 && !n.is_nan(),
            Value::Str(s) => !s.is_empty(),
        }
    }

    /// It as a number: `true` is 1, text is read as a number (`NaN` when it isn't one).
    pub fn num(&self) -> f64 {
        match self {
            Value::Bool(b) => f64::from(u8::from(*b)),
            Value::Num(n) => *n,
            Value::Str(s) => s.trim().parse().unwrap_or(f64::NAN),
        }
    }
}

impl fmt::Display for Value {
    /// Whole numbers without a point (`3`, not `3.0`).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Value::Bool(b) => write!(f, "{b}"),
            Value::Num(n) if n.fract() == 0.0 && n.abs() < 1e15 => write!(f, "{}", *n as i64),
            Value::Num(n) => write!(f, "{n}"),
            Value::Str(s) => f.write_str(s),
        }
    }
}

impl From<bool> for Value {
    fn from(b: bool) -> Value {
        Value::Bool(b)
    }
}

impl From<f64> for Value {
    fn from(n: f64) -> Value {
        Value::Num(n)
    }
}

impl From<&str> for Value {
    fn from(s: &str) -> Value {
        Value::Str(s.into())
    }
}

impl From<String> for Value {
    fn from(s: String) -> Value {
        Value::Str(s.into())
    }
}

/// A type a [`Model`] can name: what markup sees of it, and, for a value a control can write, how it's made
/// from what the control holds.
pub trait ToValue: 'static {
    fn to_value(&self) -> Value;

    /// It made from a control's value (text, or whether it's checked). `None`, as by default: it binds one way.
    fn from_value(value: &Value) -> Option<Self>
    where
        Self: Sized,
    {
        _ = value;
        None
    }
}

impl ToValue for Value {
    fn to_value(&self) -> Value {
        self.clone()
    }
    fn from_value(value: &Value) -> Option<Self> {
        Some(value.clone())
    }
}

impl ToValue for bool {
    fn to_value(&self) -> Value {
        Value::Bool(*self)
    }

    fn from_value(value: &Value) -> Option<bool> {
        Some(value.truthy())
    }
}

impl ToValue for String {
    fn to_value(&self) -> Value {
        Value::Str(self.as_str().into())
    }

    fn from_value(value: &Value) -> Option<String> {
        Some(value.to_string())
    }
}

impl ToValue for Rc<str> {
    fn to_value(&self) -> Value {
        Value::Str(self.clone())
    }

    fn from_value(value: &Value) -> Option<Rc<str>> {
        Some(match value {
            Value::Str(s) => s.clone(),
            v => v.to_string().into(),
        })
    }
}

impl ToValue for &'static str {
    fn to_value(&self) -> Value {
        Value::Str((*self).into())
    }
}

macro_rules! numbers {
    ($($t:ty),*) => {$(
        impl ToValue for $t {
            fn to_value(&self) -> Value {
                Value::Num(*self as f64)
            }

            /// A number, or text that's one; the value is left alone when it isn't one, or doesn't fit.
            fn from_value(value: &Value) -> Option<$t> {
                let n = value.num();
                (n.is_finite() && (<$t>::MIN as f64) <= n && n <= <$t>::MAX as f64).then_some(n as $t)
            }
        }

        impl Record for $t {
            fn value(&self) -> Value {
                self.to_value()
            }

            fn take(&mut self, name: Option<&str>, value: &Value) -> Change {
                take_plain(self, name, value)
            }
        }
    )*};
}

numbers!(i8, i16, i32, i64, isize, u8, u16, u32, u64, usize, f32, f64);

/// A record of a list a [`Model`] names, or a value whose fields markup reads (`item.name`).
pub trait Record: 'static {
    /// Field `name`, if it has one.
    fn field(&self, name: &str) -> Option<Value> {
        _ = name;
        None
    }

    /// What the record itself shows (`{{item}}`): for a list of plain values, the value.
    fn value(&self) -> Value {
        Value::Str("".into())
    }

    /// Takes what's typed or picked in a control that shows field `name`, `value="{{item.count}}"`, or the record itself,
    /// `value="{{item}}"`. Without this, a control shows a record and can't change it, which is a problem that says so.
    ///
    /// ```
    /// use ruin::bind::{Record, ToValue, Value};
    /// use ruin::{Change, SetError};
    ///
    /// struct Stack { count: u32 }
    ///
    /// impl Record for Stack {
    ///     fn field(&self, name: &str) -> Option<Value> {
    ///         (name == "count").then(|| self.count.to_value())
    ///     }
    ///     fn take(&mut self, name: Option<&str>, value: &Value) -> Change {
    ///         match name {
    ///             Some("count") => self.count.take(None, value),
    ///             _ => Change::Failed(SetError::NotTaken),
    ///         }
    ///     }
    /// }
    /// ```
    fn take(&mut self, name: Option<&str>, value: &Value) -> Change {
        _ = (name, value);
        Change::Failed(SetError::NotTaken)
    }
}

/// Sets a plain value to what a control holds, when it can be made from that.
fn take_plain<T: ToValue + PartialEq>(into: &mut T, name: Option<&str>, value: &Value) -> Change {
    match T::from_value(value) {
        _ if name.is_some() => Change::Failed(SetError::NotTaken),
        Some(value) => Change::set(into, value),
        None => Change::Failed(SetError::Invalid),
    }
}

impl Record for String {
    fn value(&self) -> Value {
        self.to_value()
    }

    fn take(&mut self, name: Option<&str>, value: &Value) -> Change {
        take_plain(self, name, value)
    }
}

impl Record for Rc<str> {
    fn value(&self) -> Value {
        self.to_value()
    }

    fn take(&mut self, name: Option<&str>, value: &Value) -> Change {
        take_plain(self, name, value)
    }
}

impl Record for &'static str {
    fn value(&self) -> Value {
        self.to_value()
    }
}

impl Record for bool {
    fn value(&self) -> Value {
        self.to_value()
    }

    fn take(&mut self, name: Option<&str>, value: &Value) -> Change {
        take_plain(self, name, value)
    }
}

/// Values named for markup to bind, and how its text is translated.
///
/// ```
/// use ruin::bind::{Bindings, Model};
/// use ruin::document::Document;
///
/// let mut doc = Document::from_html(
///     "hud.html",
///     r#"<p>{{name}}: {{score}} points</p>
///        <div class=bar class:low="{{health < 20}}"></div>
///        {{if score >= 100}}<p>{{t('high-score')}}</p>{{/if}}
///        <input value="{{name}}">"#,
/// );
/// let mut binds = Bindings::new();
/// let (name, score, health) = (binds.var("Ada".to_owned()), binds.var(0u32), binds.var(100u8));
/// let model = Model::new(&binds);
/// model.value("name", &name).value("score", &score).value("health", &health);
/// let root = doc.tree().root();
/// assert!(model.bind(&mut binds, &mut doc, root).errors.is_empty());
///
/// score.set(120);
/// binds.flush(&mut doc);
/// ```
///
/// What markup can say:
///
/// - `{{expr}}` in text: the text shows the expression.
/// - `{{if expr}}...{{else if other}}...{{else}}...{{/if}}` inserts the first matching branch.
/// - `class:NAME="{{expr}}"`: class `NAME` is on while the expression is true.
/// - `NAME="{{expr}}"`: attribute `NAME` is the expression; `false` leaves it off, `true` sets it empty.
/// - `style:PROPERTY="{{expr}}"`: the CSS property in its `style` is the expression, `style:width="{{health + '%'}}"`;
///   `false` or nothing leaves it to the page's CSS.
/// - `value="{{expr}}"`: a text field's, slider's, select's or text area's value. When the expression is just a
///   name, the binding goes both ways: what the user types or picks is written to the value, given the
///   document's events with [`Bindings::take_events`].
/// - `checked="{{expr}}"`: whether a checkbox or radio button is checked; both ways when it's just a name.
/// - `on:EVENT="{{name(expr, ...)}}"`: the event (`activated`, `submitted` and the rest of
///   [`EVENTS`](crate::document::EVENTS)) calls a handler of the app's own: see [`Model::handler`].
/// - `{{t('key', 'words')}}` inserts the translation of `key`, or the words without one (see [`Model::translate`]).
/// - `{{for item, i in items}}...{{/for}}` repeats the body for each item. The zero-based index `i` is optional.
/// - `{{let name = expr}}` names the expression for the rest of the element, branch or loop.
/// - `<template name="shop-row">` defines a component. Use `<shop-row entry="{{item}}"/>` to pass a whole record.
/// - `{{for item in items key item.id}}` keeps rows with their records. A record's copy stays its
///   own when the list is sorted or something is put in or taken out before it: it moves, with its focus, its scrolling
///   and what's typed in it. Without one, copies are matched with records by their place.
///
/// Expressions read names and their fields (`score`, `item.name`), one place in a list and how many it has (`items[0].name`,
/// `items.length`), numbers, strings in quotes, `true`,
/// `false` and `null`, objects and lists (`{speed: 3, tags: ['a', 'b']}`); they have `!` and `-`, `*`, `/`, `%`, `+` (which joins text), `-`, comparisons, `&&`, `||`,
/// `name ?? 'default'` for absent or null values, `a ? b : c` and parentheses, and the functions `t(key, 'words', name: value, ...)` (a translation),
/// `t_attr(key, attribute, 'words', name: value, ...)` (a message attribute), `fixed(x, digits)`, `round(x)` and `json(x)`, which writes
/// `x` as JSON. The app adds functions of its own, `money(gold)`, with [`Model::function`]. A translation's values are named and
/// typed; quoted names can include hyphens. Its text is opaque. A list's name alone is how many records it has.
///
/// Nothing between `{{raw}}` and `{{/raw}}` is an expression: `{{raw}}fn main() { run(); }{{/raw}}`. Both are in the same text.
///
/// Each binding is an ordinary [`Bindings`] binding: it runs when a value it read changes, and the document's
/// setters skip what's unchanged, so a frame where nothing changed costs nothing. A list's copies are made and
/// taken away at its end as it grows and shrinks; every copy's bindings run when the list changes.
///
/// Cheap to clone: clones share their names, so one can be registered to after another binds, and what's bound finds
/// the names it has by then ([`Model::bind`] reports those it doesn't know yet).
#[derive(Clone)]
pub struct Model {
    shared: Rc<Shared>,
    props: Option<Rc<blocks::Names>>,
    component: Option<Rc<blocks::Instance>>,
    /// Compiling the host attribute of an input already read by a template.
    reflecting: bool,
    templates: Option<Rc<HashMap<String, NodeId>>>,
}

struct Shared {
    names: RefCell<Sources>,
    /// Whether markup may read names the model doesn't have yet: see [`Model::set_accepts_late_names`].
    late: Cell<bool>,
    functions: RefCell<HashMap<String, Named<Value>>>,
    handlers: RefCell<HashMap<String, Named<()>>>,
    /// How many calls of functions there are in the markup bound so far.
    sites: Cell<u32>,
    /// How many more events the components in the part being read can pass on: see [`MOST_PASSED_ON`].
    passed_on: Cell<u32>,
    /// Written when a name is added, so that bindings that didn't find theirs run again.
    added: Var<u64>,
    /// The names the markup bound so far reads.
    read: RefCell<HashMap<String, Reads>>,
    /// Required names missing at a component call. Repeated reads warn once.
    missing: RefCell<HashSet<(NodeId, String)>>,
    /// Fields actually read by this region. A library instance has its own
    /// model, even when it shares its compiled program with other hosts.
    missing_fields: RefCell<HashSet<(NodeId, String)>>,
    /// The controls in the part that's being worked out, while one is that's passed over when nothing it reads changes.
    controls: RefCell<Option<Vec<blocks::Control>>>,
    /// Every use of a name, while [`Model::uses`] reads markup for them.
    uses: RefCell<Option<Vec<Use>>>,
    /// Only hosts that need to copy edits out of Data opt in.
    edits: RefCell<Option<Vec<Edit>>>,
    /// What went wrong while bindings ran, until [`Model::take_problems`], and every message there has been, so
    /// that each is told once.
    problems: RefCell<Vec<BindError>>,
    told: RefCell<HashSet<String>>,
    /// Those of the binding running now, which has no page to find their places in until it's done.
    found: RefCell<Vec<BindError>>,
    /// Where the arguments of the handler that's running now are from.
    origins: Origins,
    /// Whether functions are told too.
    function_origins: Cell<bool>,
    translate: RefCell<Option<Rc<Translate>>>,
    /// Written when the locale changes, so that translations run again.
    locale: Var<u64>,
}

/// Which of the model's names an argument of a handler is from, and what it is of it.
#[doc(hidden)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Origin {
    pub name: Rc<str>,
    /// For a list, its row.
    pub row: usize,
    pub part: Part,
    /// For a handler in a list with a `data-key`, the fields of an item that the key reads, and an empty one for the item
    /// itself.
    pub key: Vec<Rc<str>>,
}

#[doc(hidden)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Part {
    /// Its number: `row` in `item, row in items`.
    Row,
    /// The item itself.
    Item,
    /// A field of it.
    Field(Rc<str>),
    /// What the name is itself, outside any list, or the field of it that isn't empty.
    Value(Rc<str>),
    /// In a list that's in something else: `i` in `{{for h in heroes}}{{for i in h.bag}}`.
    Inner(Inner),
}

/// What's in a list that's in something else. [`find_path`](data::find_path) says where it is by now.
#[doc(hidden)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Inner {
    /// From the name: `1.bag.2.count` for a field of the second hero's third item.
    pub path: Rc<str>,
    /// For each list on the way, what its `key` reads, as [`Origin::key`].
    pub keys: Vec<Vec<Rc<str>>>,
    /// Whether it's the number of the row that the path ends with, and not the item there.
    pub number: bool,
}

/// The origin of each argument of the handler that's running now, for those that are a name's.
#[doc(hidden)]
pub type Origins = Rc<RefCell<Vec<Option<Origin>>>>;

type Translate = dyn Fn(Translation<'_>) -> Option<String>;

/// The most times that the components in one part of a page pass events on. One that does so twice doubles what each one
/// in it comes to.
const MOST_PASSED_ON: u32 = 16384;

/// The most problems kept for a host that doesn't take them, and the most different ones told in all.
const PROBLEMS: usize = 256;

#[derive(Default)]
struct Reads {
    required: bool,
    defaults: Vec<String>,
}

impl Shared {
    fn report_fields<'a>(&self, doc: &Document, missing: impl Iterator<Item = &'a (NodeId, String)>) {
        let mut missing: Vec<_> = missing.collect();
        missing.order_by_key(|(host, path)| (host.to_bits(), path));
        let mut problems = self.problems.borrow_mut();
        for (host, path) in missing {
            if problems.len() >= PROBLEMS {
                break;
            }
            let tag = doc.tag_name(*host).unwrap_or_default();
            let message = format!("warning[missing-component-field]: missing required field `{path}` on `<{tag}>`");
            problems.push(BindError::at(doc, *host, message));
        }
    }

    fn record_read(&self, name: &str, default: Option<&str>) {
        let mut names = self.read.borrow_mut();
        let reads = names.entry(name.to_owned()).or_default();
        if let Some(text) = default {
            if !reads.defaults.iter().any(|s| s == text) {
                reads.defaults.push(text.to_owned());
            }
        } else {
            reads.required = true;
        }
    }

    /// Reports something wrong while a binding ran, unless it was told before.
    fn problem(&self, node: NodeId, message: String) {
        let mut told = self.told.borrow_mut();
        if told.len() < PROBLEMS && told.insert(message.clone()) {
            self.found.borrow_mut().push(BindError { node, message });
        }
    }

    /// Keeps what a binding that has run found wrong, with each one's place in the page.
    fn keep_problems(&self, doc: &Document) {
        let mut found = self.found.borrow_mut();
        if !found.is_empty() {
            let found = found.drain(..).map(|e| BindError::at(doc, e.node, e.message));
            self.problems.borrow_mut().extend(found);
        }
    }

    /// The source at `slot`, `name`'s. Without one, the binding running now runs again when a name is added.
    fn source(&self, slot: Slot, name: &str, node: NodeId) -> Option<Source> {
        let source = self.names.borrow().at(slot).cloned();
        if source.is_none() {
            self.added.with(|_| ());
            // A component's missing input has already been diagnosed at the
            // call site. Hosts supplying late names get the runtime message.
            if self.late.get() {
                self.problem(node, format!("nothing has given the page a value named `{name}` yet"));
            }
        }
        source
    }

    /// Whether every name `e` reads has been given a value. While one hasn't, what it makes says nothing.
    fn knows(&self, e: &Expr) -> bool {
        let names = self.names.borrow();
        let mut all = true;
        expr::walk(e, &mut |e| {
            if let Expr::Name(name, _) = e
                && let Place::Model(slot) = name.place.get()
            {
                all &= names.at(slot).is_some();
            }
        });
        all
    }
}

/// A list's records, read for markup. Reading how many there are is reading the list: what's around a row does that, and
/// what's in it then reads its record without following the whole list.
trait List {
    fn len(&self) -> usize;
    fn item(&self, i: usize, field: Option<&str>, required: bool) -> Option<Value>;

    /// Another for a list that has changed, and for another list.
    fn stamp(&self) -> (u32, u64);

    /// The same, with a list or a record whole.
    fn data(&self, i: usize, field: Option<&str>) -> Option<Data> {
        self.item(i, field, false).map(Data::from)
    }

    /// Gives record `i`, or its `field`, what a control holds.
    fn take(&self, i: usize, field: Option<&str>, held: &Value) -> Change {
        _ = (i, field, held);
        Change::Failed(SetError::NotTaken)
    }

    /// Whether [`item`](Self::item) is still `was`.
    fn is_item(&self, i: usize, field: Option<&str>, required: bool, was: Option<&Value>) -> bool {
        self.item(i, field, required).as_ref() == was
    }

    /// Whether [`data`](Self::data) is still `was`.
    fn is_data(&self, i: usize, field: Option<&str>, was: Option<&Data>) -> bool {
        self.data(i, field).as_ref() == was
    }
}

fn shown(r: &impl Record, field: Option<&str>) -> Option<Value> {
    match field {
        Some(f) => r.field(f),
        None => Some(r.value()),
    }
}

/// Has a record take what a control holds, unless it has that.
fn take(r: &mut impl Record, field: Option<&str>, held: &Value) -> Change {
    if shown(r, field).is_some_and(|now| now.to_string() == held.to_string()) {
        return Change::Unchanged;
    }
    r.take(field, held)
}

impl<T: Record> List for Var<Vec<T>> {
    fn stamp(&self) -> (u32, u64) {
        Var::stamp(self)
    }

    fn len(&self) -> usize {
        self.with(Vec::len)
    }

    fn item(&self, i: usize, field: Option<&str>, _required: bool) -> Option<Value> {
        self.peek_with(|v| shown(v.get(i)?, field))
    }

    fn take(&self, i: usize, field: Option<&str>, held: &Value) -> Change {
        self.change(|v| match v.get_mut(i) {
            Some(r) => take(r, field, held),
            None => Change::Failed(SetError::Gone),
        })
    }
}

impl fmt::Debug for Model {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let names = self.shared.names.borrow();
        let mut names: Vec<&String> = names.names().collect();
        names.order();
        f.debug_struct("Model").field("names", &names).finish_non_exhaustive()
    }
}

/// Something in markup that couldn't be bound: where, and what's wrong. The rest of the page is still bound.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BindError {
    pub node: NodeId,
    /// What's wrong, after its place in the page: `hud.html:12:5: the model has no value named `gold``.
    pub message: String,
}

impl BindError {
    fn at(doc: &Document, node: NodeId, message: impl fmt::Display) -> BindError {
        BindError {
            node,
            message: match doc.written_at(node) {
                Some(place) => format!("{place}: {message}"),
                None => message.to_string(),
            },
        }
    }
}

impl fmt::Display for BindError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for BindError {}

/// A name that markup uses, as [`Model::uses`] lists them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Use {
    pub name: String,
    pub what: Used,
    /// The element or the text it's in, and its place in the page: `hud.html:12:5`, or nothing for markup made as the
    /// program runs.
    pub node: NodeId,
    pub place: String,
}

/// What markup uses a name as.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Used {
    /// `{{gold}}`
    Value,
    /// `{{hero.name}}`: this field of it.
    Field(String),
    /// `value="{{gold}}"` or `checked="{{on}}"`: a control that writes it too.
    Edited,
    /// `{{for item in shop}}`
    List,
    /// `{{item}}` in such a list: a record of it, whole.
    Item,
    /// `{{item.price}}` in such a list: this field of its records.
    ItemField(String),
    /// `{{money(gold)}}`: a function, called with this many arguments.
    Function(usize),
    /// `on:activated="{{buy(item)}}"`: a handler, called with this many arguments.
    Handler(usize),
}

/// What [`Model::bind`] made: its bindings, to stop with [`Bindings::remove`], and what it couldn't bind.
#[derive(Debug, Default)]
pub struct Bound {
    pub bindings: Vec<Binding>,
    pub errors: Vec<BindError>,
}

/// Warns at a component's call of an input that its template needs, and gives back what it says.
fn warn_missing(doc: &mut Document, call: NodeId, name: &str) -> String {
    let tag = doc.tag_name(call).unwrap_or_default();
    let message = format!("missing required input `{name}` on `<{tag}>`");
    doc.warn_missing_input(call, name, &message);
    message
}

impl Model {
    /// A model with no names, for values of `binds`.
    pub fn new(binds: &Bindings) -> Model {
        Model {
            props: None,
            component: None,
            reflecting: false,
            templates: None,
            shared: Rc::new(Shared {
                names: RefCell::default(),
                functions: RefCell::default(),
                handlers: RefCell::default(),
                sites: Cell::new(0),
                passed_on: Cell::new(MOST_PASSED_ON),
                late: Cell::new(false),
                added: binds.var(0),
                read: RefCell::default(),
                missing: RefCell::default(),
                missing_fields: RefCell::default(),
                controls: RefCell::default(),
                uses: RefCell::default(),
                edits: RefCell::default(),
                problems: RefCell::default(),
                told: RefCell::default(),
                found: RefCell::default(),
                origins: Origins::default(),
                function_origins: Cell::new(false),
                translate: RefCell::default(),
                locale: binds.var(0),
            }),
        }
    }

    fn name(&self, name: &str, source: Source) -> &Model {
        if self.shared.names.borrow_mut().give(name, source) {
            self.shared.told.borrow_mut().clear();
            self.shared.added.update(|n| *n = n.wrapping_add(1));
        }
        self
    }

    /// Whether [`Model::bind`] binds markup that reads names the model doesn't have, for a host whose values come
    /// after the page: it shows nothing for them until they're named, then what they hold, and a name still
    /// missing when a binding runs is a problem ([`Model::take_problems`]). Off, as at first, they're
    /// [`Bound::errors`], and that markup isn't bound.
    pub fn set_accepts_late_names(&self, accepts: bool) -> Change {
        Change::when(self.shared.late.replace(accepts) != accepts)
    }

    /// Whether markup bound by this model reads `name`: a host with values that take work to get, or a script's to
    /// convert, can pass over those nothing shows.
    pub fn is_read(&self, name: &str) -> bool {
        self.shared.read.borrow().contains_key(name)
    }

    /// Whether every use of this name supplies a fallback with `??`.
    pub fn is_optional(&self, name: &str) -> bool {
        self.shared.read.borrow().get(name).is_some_and(|r| !r.required)
    }

    /// Every name the markup of `root` and what's in it uses, in the page's order, known to the model or not: for a host
    /// that finds its values by the names a page asks for, before it binds the page. A name is there once for each place
    /// it's used in. Markup that can't be read is left to [`Model::bind`] to tell of.
    ///
    /// ```
    /// use ruin::bind::{Bindings, Model, Used};
    /// use ruin::document::Document;
    ///
    /// let doc = Document::from_html("shop.html", "<p>{{gold}}</p><button on:activated='{{buy(3)}}'>Buy</button>");
    /// let uses = Model::new(&Bindings::new()).uses(&doc, doc.tree().root());
    /// assert_eq!((uses[0].name.as_str(), &uses[0].what), ("gold", &Used::Value));
    /// assert_eq!((uses[1].name.as_str(), &uses[1].what), ("buy", &Used::Handler(1)));
    /// assert_eq!(uses[1].place, "shop.html:1:16");
    /// ```
    pub fn uses(&self, doc: &Document, root: NodeId) -> Vec<Use> {
        *self.shared.uses.borrow_mut() = Some(Vec::new());
        let late = self.shared.late.replace(true);
        self.scan(doc, root, &mut Found::default());
        self.shared.late.set(late);
        self.shared.uses.take().unwrap_or_default()
    }

    fn used(&self, doc: &Document, node: NodeId, name: &str, what: Used) {
        if let Some(uses) = self.shared.uses.borrow_mut().as_mut() {
            uses.push(Use {
                name: name.to_owned(),
                what,
                node,
                place: doc.written_at(node).unwrap_or_default(),
            });
        }
    }

    /// What went wrong while bindings ran, since the last call: names nothing has given yet. Each is told once,
    /// with the first node it was found at.
    pub fn take_problems(&self) -> Vec<BindError> {
        std::mem::take(&mut self.shared.problems.borrow_mut())
    }

    /// Whether the model has `name`.
    pub fn has(&self, name: &str) -> bool {
        self.shared.names.borrow().get(name).is_some()
    }

    /// Whether the model has no names, of values, functions or handlers.
    #[cfg(feature = "script")]
    pub(crate) fn is_empty(&self) -> bool {
        let s = &self.shared;
        s.names.borrow().names().next().is_none() && s.functions.borrow().is_empty() && s.handlers.borrow().is_empty()
    }

    /// Takes `name` away. What read it runs again only if the caller marks it.
    #[cfg(feature = "script")]
    pub(crate) fn remove(&self, name: &str) {
        self.shared.names.borrow_mut().take(name);
        self.shared.told.borrow_mut().clear();
    }

    /// Whether `name` can be named: letters, digits and `_`, not starting with a digit, and neither `true` nor
    /// `false`.
    pub fn is_name(name: &str) -> bool {
        !name.is_empty()
            && !name.starts_with(|c: char| c.is_ascii_digit())
            && name.chars().all(|c| c.is_alphanumeric() || c == '_')
            && !matches!(name, "true" | "false" | "null")
    }

    /// Names `var` `name`. A control bound to it with just its name (`value="{{name}}"`) writes it when the type
    /// can be made from what the control holds (see [`ToValue::from_value`]).
    pub fn value<T: ToValue>(&self, name: &str, var: &Var<T>) -> &Model {
        let (read, write) = (var.clone(), var.clone());
        self.name(
            name,
            Source::Value {
                get: Rc::new(move || read.with(T::to_value)),
                set: Rc::new(move |v| {
                    if let Some(t) = T::from_value(v) {
                        write.update(|old| *old = t);
                    }
                }),
            },
        )
    }

    /// Names `var` `name`, for markup to read its fields (`name.field`).
    pub fn record<T: Record>(&self, name: &str, var: &Var<T>) -> &Model {
        let (read, write) = (var.clone(), var.clone());
        self.name(
            name,
            Source::Record(
                Rc::new(move |field| read.with(|r| shown(r, field))),
                Rc::new(move |field, held| write.change(|r| take(r, field, held))),
            ),
        )
    }

    /// Names the list `var` `name`, for `{{for …}}`.
    pub fn list<T: Record>(&self, name: &str, var: &Var<Vec<T>>) -> &Model {
        self.name(name, Source::List(Rc::new(var.clone())))
    }

    /// Names `var` `name`, for a value whose shape is known only as the program runs: markup reads it as a value, a
    /// record or a list, whichever it holds (see [`Data`]). A control bound to it writes it, keeping its kind.
    ///
    /// ```
    /// use ruin::bind::{Bindings, Data, Model};
    /// use ruin::document::Document;
    ///
    /// let mut doc = Document::from_html("shop.html", "<ul>{{for item in shop}}<li>{{item.name}}</li>{{/for}}</ul>");
    /// let mut binds = Bindings::new();
    /// let shop = binds.var(Data::List(vec![Data::map([("name", "Lamp".into())])]));
    /// let model = Model::new(&binds);
    /// model.data("shop", &shop);
    /// let root = doc.tree().root();
    /// assert!(model.bind(&mut binds, &mut doc, root).errors.is_empty());
    /// ```
    pub fn data(&self, name: &str, var: &Var<Data>) -> &Model {
        self.name(name, Source::Data(var.clone(), Rc::new(var.clone())))
    }

    /// Formats message requests in the host. `Some(text)` is displayed unchanged, including an empty
    /// string; `None` displays the page's own words, or the key ([`Translation::fallback`]). No brace interpolation, HTML parsing
    /// or direction-mark removal follows the callback. The host owns resources, locale selection, fallback
    /// between locales and formatting-error reporting. Installing a translator invalidates translations.
    pub fn translate(&self, translate: impl Fn(Translation<'_>) -> Option<String> + 'static) -> &Model {
        *self.shared.translate.borrow_mut() = Some(Rc::new(translate));
        self.locale_changed();
        self
    }

    /// Runs markup's translations again at the next flush: call it when the language changes.
    pub fn locale_changed(&self) {
        self.shared.locale.update(|n| *n = n.wrapping_add(1));
    }

    /// Binds `root` and what's in it to the model's values, as their markup says.
    /// When `root` itself names a component, its definitions come from the whole
    /// document. Binding keeps the host and expands the template inside it.
    pub fn bind(&self, binds: &mut Bindings, doc: &mut Document, root: NodeId) -> Bound {
        self.bind_of(binds, doc, root, None)
    }

    pub(super) fn bind_of(&self, binds: &mut Bindings, doc: &mut Document, root: NodeId, game: AnyGame<'_>) -> Bound {
        doc.note_bound();
        let mut found = Found::default();
        self.scan(doc, root, &mut found);
        for (host, name) in self.take_missing() {
            let message = warn_missing(doc, host, &name);
            self.shared.found.borrow_mut().push(BindError {
                node: host,
                message: format!("warning[missing-component-input]: {message}"),
            });
        }
        self.shared.keep_problems(doc);
        let mut bound = Bound {
            bindings: Vec::new(),
            errors: found.errors,
        };

        for region in found.regions {
            bound.bindings.push(region.bind(self, binds, doc, game));
        }

        for (node, op) in found.steps {
            if let Op::On(calls) = op {
                let b = binds.add(doc, Box::new(|_, _, _| ()));
                let shared = self.shared.clone();
                binds.add_listener(calls[0].event.clone(), b, move |doc, at, game| {
                    if at == node {
                        let env = Env {
                            shared: &shared,
                            node,
                            host: node,
                            item: None,
                            own: None,
                            memos: &Memos::default(),
                            game,
                        };
                        calls::run(&calls, doc, &env);
                    }
                });
                bound.bindings.push(b);
                continue;
            }
            let writer = self.writer(&op);
            let shared = self.shared.clone();
            let memos = Memos::default();
            let b = binds.add_of(
                doc,
                game,
                Box::new(move |doc, buf, game| {
                    let env = Env {
                        shared: &shared,
                        node,
                        host: node,
                        item: None,
                        own: None,
                        memos: &memos,
                        game,
                    };
                    apply(&op, node, doc, buf, &env);
                    shared.keep_problems(doc);
                }),
            );
            if let Some((any, set)) = writer {
                binds.add_writer(node, b, any, set);
            }
            bound.bindings.push(b);
        }
        if !binds.inputs.is_empty() || !binds.listeners.is_empty() {
            doc.set_event_log(true);
        }
        bound
    }

    #[doc(hidden)]
    pub fn read_edits(&self) -> Vec<Edit> {
        self.shared.edits.replace(Some(vec![])).unwrap_or_default()
    }

    /// What writes a two-way binding's control back to its value, if it's one: whether it runs for every edit, and
    /// the writer.
    fn writer(&self, op: &Op) -> Option<(bool, impl FnMut(&Document, NodeId) + 'static)> {
        let (name, field) = op.written()?;
        let (name, field) = (name.clone(), field.map(str::to_owned));
        let checked = matches!(op, Op::Checked(_));
        let shared = self.shared.clone();
        Some((checked, move |doc: &Document, node| {
            let env = Env {
                shared: &shared,
                node,
                host: node,
                item: None,
                own: None,
                memos: &Memos::default(),
                game: None,
            };
            if let Some(held) = held(doc, node, checked) {
                env.write_name(doc, &name, field.as_deref(), &held);
            }
        }))
    }

    /// Bind ordinary nodes in place. Only structural blocks need a blueprint.
    fn walk(&self, doc: &Document, node: NodeId, found: &mut Found) {
        let tree = doc.tree();
        let Some(n) = tree.get(node) else { return };
        if let Some(text) = n.text() {
            if crate::dom::markup::braces_start(text).is_some() {
                match self.segments(doc, node, text, None) {
                    Ok(segs) => found.steps.push((node, Op::Text(segs))),
                    Err(message) => found.errors.push(BindError::at(doc, node, message)),
                }
            }
            return;
        }
        if let Some(e) = n.element() {
            self.check_component(doc, node, &mut found.errors);
            self.attrs(doc, node, None, None, found);
            let tag = doc.atoms().name(e.tag);
            if tag.starts_with("ruin-") || matches!(tag, "style" | "script" | "textarea" | "input" | "template") {
                return;
            }
        }
        if !self.blocks(doc, node, found) {
            for c in tree.children(node) {
                self.walk(doc, c, found);
            }
        }
    }

    /// Parses an expression and checks the names it reads.
    fn expr(&self, doc: &Document, node: NodeId, src: &str, scope: Option<&Scope>) -> Result<Expr, String> {
        let e = self.parse_local(src)?;
        self.check(doc, node, &e, scope)?;
        Ok(e)
    }

    /// Reads what `on:EVENT` does: `handler(argument, ...)`, a component's own `name = value`, or some with `;` between.
    fn calls(
        &self,
        doc: &Document,
        node: NodeId,
        event: &str,
        src: &str,
        scope: Option<&Scope>,
    ) -> Result<Vec<Rc<Calls>>, String> {
        if !is_event_name(event) {
            let known = EVENTS.join(", ");
            return Err(format!(
                "there's no event `{event}`: there's {known}, and the app's own, whose names have a hyphen"
            ));
        }
        let mut all = Vec::new();
        for step in expr::steps(src, &self.shared.sites).map_err(|e| e.to_string())? {
            match step {
                expr::Step::Set(name, value) => all.push(self.set_own(doc, node, event, &name, value, scope)?),
                expr::Step::Call(mut e) => {
                    self.resolve(&mut e)?;
                    all.extend(self.call(doc, node, event, e, scope)?);
                }
            }
        }
        Ok(all)
    }

    fn call(
        &self,
        doc: &Document,
        node: NodeId,
        event: &str,
        e: Expr,
        scope: Option<&Scope>,
    ) -> Result<Vec<Rc<Calls>>, String> {
        let Expr::App { name, args, .. } = e else {
            return Err("write a handler's name and its arguments, as in `buy(item.id)`".into());
        };
        if name == "emit"
            && let Some(instance) = &self.component
        {
            if let Some(payload) = args.get(1) {
                self.check(doc, node, payload, scope)?;
            }
            return instance.forward(doc, event, &args, scope);
        }
        self.used(doc, node, &name, Used::Handler(args.len()));
        self.shared.check_handler(&name, args.len())?;
        args.iter().try_for_each(|a| self.check(doc, node, a, scope))?;
        Ok(vec![Rc::new(Calls {
            event: event.into(),
            does: Does::Call(name.into()),
            args,
        })])
    }

    fn take_missing(&self) -> Vec<(NodeId, String)> {
        let mut missing: Vec<_> = self.shared.missing.take().into_iter().collect();
        missing.order_by(|(a, x), (b, y)| a.to_bits().cmp(&b.to_bits()).then(x.cmp(y)));
        missing
    }

    /// Checks the names an expression reads and the functions it calls.
    fn check(&self, doc: &Document, node: NodeId, e: &Expr, scope: Option<&Scope>) -> Result<(), String> {
        let mut names = Vec::new();
        let mut calls = Vec::new();
        expr::walk_defaults(e, &mut |e, default, required_field| match e {
            Expr::Name(n, f) => names.push((n, f.as_deref(), default, required_field)),
            Expr::App { name, args, .. } => calls.push((name.as_str(), args.len())),
            _ => {}
        });
        for (name, given) in calls {
            self.used(doc, node, name, Used::Function(given));
            self.shared.check_function(name, given)?;
        }
        'names: for (name, field, default, required_field) in names {
            let optional = self.reflecting || default.is_some();
            if self.component.is_some() && field.is_some() {
                name.required_field.set(required_field && !self.reflecting);
            }
            if let Place::Own(..) = name.place.get() {
                continue;
            }
            // A template reads what its call gives it, whatever the page has.
            if let Some(call) = name.not_given {
                name.place.set(Place::Nowhere);
                if !optional {
                    self.shared.missing.borrow_mut().insert((call, name.to_string()));
                }
                continue;
            }
            let mut here = scope;
            let mut depth = 0;
            while let Some(s) = here {
                if name.level == s.level && **name == *s.item {
                    name.place.set(Place::Item(depth));
                    // A nested list field was already recorded as a use of
                    // the outer record, never as a separate top-level name.
                    if s.slot == Slot::MAX {
                        continue 'names;
                    }
                    self.used(doc, node, &s.list, path::of_item(field));
                    let known = self.shared.names.borrow();
                    if let (Some(f), Some(Source::List(_))) = (field, known.at(s.slot))
                        && f.contains('.')
                    {
                        return Err(path::too_deep(name, f, "a list"));
                    }
                    continue 'names;
                }
                if name.level == s.level && s.index.as_deref() == Some(&**name) {
                    name.place.set(Place::Index(depth));
                    if field.is_some() {
                        return Err(format!("`{name}` is an index, with no fields"));
                    }
                    continue 'names;
                }
                here = s.outer.as_deref();
                depth += 1;
            }
            if !self.reflecting {
                self.shared.record_read(name, default);
            }
            for what in path::of_name(field).into_iter().flatten() {
                self.used(doc, node, name, what);
            }
            let mut known = self.shared.names.borrow_mut();
            let slot = known.slot(name);
            name.place.set(if optional {
                Place::Optional(slot)
            } else {
                Place::Model(slot)
            });
            match known.at(slot) {
                None if optional || self.shared.late.get() => {}
                None => {
                    let Some(call) = &self.component else {
                        return Err(format!("the model has no value named `{name}`"));
                    };
                    self.shared.missing.borrow_mut().insert((call.host(), name.to_string()));
                    // A later registration must still wake this binding.
                    name.place.set(Place::Optional(slot));
                }
                Some(source) => {
                    if let Some(field) = field {
                        source.has(name, field)?;
                    }
                }
            }
        }
        Ok(())
    }

    fn list_slot(&self, doc: &Document, node: NodeId, list: &str) -> Result<Slot, String> {
        self.shared.record_read(list, None);
        self.used(doc, node, list, Used::List);
        let mut known = self.shared.names.borrow_mut();
        let slot = known.slot(list);
        match known.at(slot) {
            Some(Source::List(_)) => {}
            Some(Source::Data(var, _)) if var.with(|d| matches!(d, Data::Null | Data::List(_))) => {}
            Some(Source::Data(..)) => return Err(format!("`{list}` isn't a list")),
            Some(_) => return Err(format!("`{list}` isn't a list: name it with `Model::list`")),
            None if self.shared.late.get() => {}
            None => {
                let Some(call) = &self.component else {
                    return Err(format!("the model has no list named `{list}`"));
                };
                self.shared.missing.borrow_mut().insert((call.host(), list.to_owned()));
            }
        }
        Ok(slot)
    }
}

/// What a binding in markup does to its node.
enum Op {
    Text(Vec<Seg>),
    Interpolated(Rc<str>, Vec<Seg>),
    Class(Rc<str>, Expr),
    Attr(Rc<str>, Expr),
    /// A CSS property in the element's `style`.
    Style(Rc<Style>),
    Value(Expr),
    Checked(Expr),
    /// Nothing until its event: see [`Bindings::add_listener`].
    On(Vec<Rc<Calls>>),
}

fn held(doc: &Document, node: NodeId, checked: bool) -> Option<Value> {
    if checked {
        doc.checked(node).map(Value::Bool)
    } else {
        doc.value(node).map(Value::from)
    }
}

impl Op {
    /// What the control shows, when what's done to the control is written back to it.
    fn written(&self) -> Option<(&Name, Option<&str>)> {
        match self {
            Op::Value(Expr::Name(name, field)) | Op::Checked(Expr::Name(name, field)) if name.written.get() => {
                Some((name, field.as_deref()))
            }
            _ => None,
        }
    }

    /// What the control holds.
    fn held(&self, doc: &Document, node: NodeId) -> Option<Value> {
        held(doc, node, matches!(self, Op::Checked(_)))
    }
}

struct Style {
    property: Box<str>,
    value: Expr,
    /// The value taken apart, `x + 'px'`, when all that can change in it is numbers.
    numbers: Option<(NumberValue, Vec<Expr>)>,
}

impl Style {
    fn new(property: &str, value: Expr) -> Style {
        let (around, numbers) = expr::joined(&value);
        Style {
            property: property.into(),
            numbers: NumberValue::new(property, around).map(|v| (v, numbers)),
            value,
        }
    }

    /// Gives the element's style the value's numbers as they are. Whether it could: not when one is text just now.
    fn give_numbers(&self, node: NodeId, doc: &mut Document, env: &Env<'_>) -> bool {
        let Some((value, exprs)) = &self.numbers else {
            return false;
        };
        let mut numbers = [0.0; MOST_NUMBERS];
        for (n, e) in numbers.iter_mut().zip(exprs) {
            match env.eval(e) {
                Value::Num(v) if (v as f32).is_finite() => *n = v as f32,
                _ => return false,
            }
        }
        doc.set_style_numbers(node, value, &numbers[..exprs.len()]).is_ok()
    }
}

enum Seg {
    Lit(Rc<str>),
    Expr(Expr),
}

/// A list's names inside its template (the record and its index), and its own.
#[derive(Clone)]
struct Scope {
    outer: Option<Rc<Scope>>,
    level: usize,
    item: Rc<str>,
    index: Option<Rc<str>>,
    list: Rc<str>,
    /// The model's name that the list is, or is in.
    root: Option<Rc<str>>,
    slot: Slot,
}

#[derive(Default)]
struct Found {
    steps: Vec<(NodeId, Op)>,
    regions: Vec<blocks::Region>,
    errors: Vec<BindError>,
}

/// What expressions read: the model, and a list's record.
struct Env<'a> {
    shared: &'a Rc<Shared>,
    /// The node the binding writes: where its problems are.
    node: NodeId,
    /// The live component call, including inside a repeated row.
    host: NodeId,
    item: Option<Item<'a>>,
    /// The values of the components it's in.
    own: Option<&'a blocks::Kept<'a>>,
    /// What the functions the binding calls answered before.
    memos: &'a Memos,
    game: AnyGame<'a>,
}

#[derive(Clone, Copy)]
struct Item<'a> {
    outer: Option<&'a Item<'a>>,
    /// The loop's.
    scope: &'a Scope,
    /// What the list is read from, when it's in something else.
    of: Option<&'a Expr>,
    /// What tells its items apart.
    key: Option<&'a Expr>,
    list: &'a dyn List,
    index: usize,
    /// The row it's shown in, which the next flush may move.
    drawn: usize,
    /// When the list, or the one around it, was last written: see [`Runtime::capture`](super::Runtime::capture).
    written: u64,
}

impl Env<'_> {
    fn row(&self, depth: usize) -> Option<&Item<'_>> {
        let mut item = self.item.as_ref()?;
        for _ in 0..depth {
            item = item.outer?;
        }
        Some(item)
    }

    fn own(&self, id: u32, at: u32) -> Option<&Var<Data>> {
        self.own?.find(id)?.get(at as usize)
    }

    fn eval(&self, e: &Expr) -> Value {
        expr::eval(e, self)
    }

    fn checked<T>(&self, name: &Name, field: Option<&str>, value: Option<T>) -> Option<T> {
        if value.is_none()
            && name.required_field.get()
            && let Some(field) = field
        {
            let path = name
                .input_path
                .as_deref()
                .map_or_else(|| path::spelled(name, Some(field)), str::to_owned);
            self.shared.missing_fields.borrow_mut().insert((self.host, path));
        }
        value
    }
}

impl expr::Names for Env<'_> {
    fn value(&self, name: &Name, field: Option<&str>) -> Option<Value> {
        let source = match name.place.get() {
            Place::Model(slot) => self.shared.source(slot, name, self.node),
            Place::Optional(slot) => {
                let source = self.shared.names.borrow().at(slot).cloned();
                if source.is_none() {
                    self.shared.added.with(|_| ());
                }
                source
            }
            Place::Item(depth) => {
                let row = self.row(depth)?;
                return self.checked(name, field, row.list.item(row.index, field, name.required_field.get()));
            }
            Place::Index(depth) => {
                return Some(Value::Num(self.row(depth)?.index as f64));
            }
            Place::Nowhere => return None,
            Place::Own(id, at) => {
                let value = self
                    .own(id, at)
                    .and_then(|var| var.with(|d| d.present(field, name.required_field.get())));
                return self.checked(name, field, value);
            }
        };
        let value = match source? {
            Source::Value { get, .. } => Some(get()),
            Source::Record(read, _) => read(field),
            Source::List(l) => match field {
                None | Some(path::LENGTH) => Some(Value::Num(l.len() as f64)),
                Some(field) => {
                    path::in_list(&*l, field).and_then(|(row, field)| l.item(row, field, name.required_field.get()))
                }
            },
            Source::Data(var, _) => var.with(|d| d.present(field, name.required_field.get())),
        };
        self.checked(name, field, value)
    }

    fn data(&self, name: &Name, field: Option<&str>) -> Data {
        let source = match name.place.get() {
            Place::Item(depth) => {
                let Some(row) = self.row(depth) else { return Data::Null };
                return self
                    .checked(name, field, row.list.data(row.index, field))
                    .unwrap_or_default();
            }
            Place::Model(slot) | Place::Optional(slot) => self.shared.names.borrow().at(slot).cloned(),
            Place::Own(id, at) => {
                let Some(var) = self.own(id, at) else { return Data::Null };
                return var.with(|d| {
                    self.checked(name, field, d.read(field))
                        .map_or(Data::Null, Cow::into_owned)
                });
            }
            _ => None,
        };
        match source {
            Some(Source::Data(var, _)) => var.with(|d| {
                self.checked(name, field, d.read(field))
                    .map_or(Data::Null, Cow::into_owned)
            }),
            Some(Source::List(l)) if field.is_some_and(|f| f != path::LENGTH) => {
                let at = field.and_then(|f| path::in_list(&*l, f));
                self.checked(name, field, at.and_then(|(row, field)| l.data(row, field)))
                    .unwrap_or_default()
            }
            _ => self.value(name, field).map_or(Data::Null, Data::from),
        }
    }

    fn call(&self, name: &str, site: u32, args: Vec<Data>, from: &[Expr]) -> Value {
        self.shared.call(name, site, args, from, self)
    }

    fn translate(&self, request: Translation<'_>) -> Option<String> {
        self.shared.locale.with(|_| ());
        // Release the RefCell borrow before invoking app code.
        let translate = self.shared.translate.borrow().clone();
        translate.and_then(|t| t(request))
    }
}

fn apply(op: &Op, node: NodeId, doc: &mut Document, buf: &mut String, env: &Env<'_>) {
    match op {
        Op::Text(segs) | Op::Interpolated(_, segs) => {
            buf.clear();
            for s in segs {
                match s {
                    Seg::Lit(t) => buf.push_str(t),
                    Seg::Expr(e) => _ = write!(buf, "{}", env.eval(e)),
                }
            }
            if let Op::Interpolated(name, _) = op {
                doc.set_attr(node, name, Some(buf));
            } else {
                doc.set_text(node, buf);
            }
        }
        Op::Class(class, e) => {
            let on = env.eval(e).truthy();
            doc.set_class(node, class, on);
        }
        Op::Attr(name, e) => match env.eval(e) {
            Value::Bool(false) => _ = doc.set_attr(node, name, None),
            Value::Bool(true) => _ = doc.set_attr(node, name, Some("")),
            v => {
                buf.clear();
                _ = write!(buf, "{v}");
                doc.set_attr(node, name, Some(buf));
            }
        },
        Op::Style(style) => {
            if style.give_numbers(node, doc, env) {
                return;
            }
            let Style { property, value, .. } = &**style;
            let v = env.eval(value);
            buf.clear();
            if v != Value::Bool(false) {
                _ = write!(buf, "{v}");
            }
            if let Change::Failed(StyleError::Invalid(why)) = doc.set_style(node, property, Some(buf))
                && env.shared.knows(value)
            {
                env.shared.problem(node, format!("`style:{property}`: {why}"));
            }
        }
        Op::Value(e) => {
            buf.clear();
            let now = env.eval(e);
            _ = write!(buf, "{now}");
            if doc.value(node) != Some(buf.as_str()) && !op.is_half_typed(doc, node, &now) {
                doc.set_value(node, buf);
            }
        }
        Op::Checked(e) => {
            let on = env.eval(e).truthy();
            doc.set_checked(node, on);
        }
        Op::On(_) => {}
    }
}

#[cfg(test)]
mod tests;
