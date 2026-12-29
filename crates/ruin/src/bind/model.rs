//! Binding in markup: see [`Model`].

mod calls;
mod data;
mod expr;
mod names;
mod one_way;
mod pseudo;
mod translation;
use crate::Change;
pub use calls::{Answer, Argument, Function, Handler, Outcome};
pub use data::{Data, find_row};
pub(crate) use pseudo::{Said, has_words};
pub use translation::{Message, Translation, TranslationArg};

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::fmt::{self, Write as _};
use std::rc::Rc;

use crate::document::{Document, EVENTS, NodeId, StyleError, Template, is_event_name};

use crate::bind::{AnyGame, Binding, Bindings, Var};
use crate::style::{MOST_NUMBERS, NumberValue};
use calls::{Calls, Memos, Named};
use expr::{Expr, Name, Place};
use names::{Slot, Source, Sources};
use translation::{Translated, own_text};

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
}

impl Record for String {
    fn value(&self) -> Value {
        self.to_value()
    }
}

impl Record for Rc<str> {
    fn value(&self) -> Value {
        self.to_value()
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
///        <div class=bar data-class-low="health < 20"></div>
///        <p data-if="score >= 100" data-t="high-score">High score!</p>
///        <input data-value=name>"#,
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
/// - `data-if="expr"`: the element is `hidden` unless the expression is true.
/// - `data-class-NAME="expr"`: class `NAME` is on while the expression is true.
/// - `data-attr-NAME="expr"`: attribute `NAME` is the expression; `false` leaves it off, `true` sets it empty.
/// - `data-style-PROPERTY="expr"`: the CSS property in its `style` is the expression, `data-style-width="health + '%'"`;
///   `false` or nothing leaves it to the page's CSS.
/// - `data-value="expr"`: a text field's, slider's, select's or text area's value. When the expression is just a
///   name, the binding goes both ways: what the user types or picks is written to the value, given the
///   document's events with [`Bindings::take_events`].
/// - `data-checked="expr"`: whether a checkbox or radio button is checked; both ways when it's just a name.
/// - `data-on-EVENT="name(expr, ...)"`: the event (`activated`, `submitted` and the rest of
///   [`EVENTS`](crate::document::EVENTS)) calls a handler of the app's own: see [`Model::handler`].
/// - `data-t="key"`: the element's text is `key`'s translation (see [`Model::translate`]), and what's written in it is
///   shown when there's none: `<h1 data-t="hold">Hold {{used}} of {{size}}</h1>`.
/// - `data-for="item in items"` (or `"item, i in items"`): the element is a template, copied once for each record
///   of the list `items`; inside it, `item` is the record and `i` its index. The copies go where the element was.
///   A list inside another isn't bound yet, and controls inside a list bind one way.
///
/// Expressions read names and their fields (`score`, `item.name`), numbers, strings in quotes, `true` and
/// `false`; they have `!` and `-`, `*`, `/`, `%`, `+` (which joins text), `-`, comparisons, `&&`, `||`,
/// `a ? b : c` and parentheses, and the functions `t(key, 'words', name: value, ...)` (a translation, and the
/// words to show without one), `t_attr(key, attribute, 'words', name: value, ...)` (a message attribute), `fixed(x, digits)` and `round(x)`. The app adds
/// functions of its own, `money(gold)`, with [`Model::function`].
/// Translation arguments are named and typed; quoted names can include hyphens. Duplicate names and
/// values without one are errors. Formatted translations are opaque text. A list's name alone is how many records it has.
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
}

struct Shared {
    names: RefCell<Sources>,
    /// Whether markup may read names the model doesn't have yet: see [`Model::set_accepts_late_names`].
    late: Cell<bool>,
    functions: RefCell<HashMap<String, Named<Value>>>,
    handlers: RefCell<HashMap<String, Named<()>>>,
    /// How many calls of functions there are in the markup bound so far.
    sites: Cell<u32>,
    /// Written when a name is added, so that bindings that didn't find theirs run again.
    added: Var<u64>,
    /// The names the markup bound so far reads.
    read: RefCell<HashSet<String>>,
    /// Every use of a name, while [`Model::uses`] reads markup for them.
    uses: RefCell<Option<Vec<Use>>>,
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
}

/// The origin of each argument of the handler that's running now, for those that are a name's.
#[doc(hidden)]
pub type Origins = Rc<RefCell<Vec<Option<Origin>>>>;

type Translate = dyn Fn(Translation<'_>) -> Option<String>;

/// The most problems kept for a host that doesn't take them, and the most different ones told in all.
const PROBLEMS: usize = 256;

impl Shared {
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
            self.problem(node, format!("nothing has given the page a value named `{name}` yet"));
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

/// A list's records, read for markup.
trait List {
    fn len(&self) -> usize;
    fn item(&self, i: usize, field: Option<&str>) -> Value;

    /// The same, with a list or a record whole.
    fn data(&self, i: usize, field: Option<&str>) -> Data {
        self.item(i, field).into()
    }
}

impl<T: Record> List for Var<Vec<T>> {
    fn len(&self) -> usize {
        self.with(Vec::len)
    }

    fn item(&self, i: usize, field: Option<&str>) -> Value {
        self.with(|v| {
            v.get(i)
                .and_then(|r| match field {
                    Some(f) => r.field(f),
                    None => Some(r.value()),
                })
                .unwrap_or_else(|| Value::Str("".into()))
        })
    }
}

impl fmt::Debug for Model {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let names = self.shared.names.borrow();
        let mut names: Vec<&String> = names.names().collect();
        names.sort();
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
    /// `data-value="gold"` or `data-checked="on"`: a control that writes it too.
    Edited,
    /// `data-for="item in shop"`
    List,
    /// `{{item}}` in such a list: a record of it, whole.
    Item,
    /// `{{item.price}}` in such a list: this field of its records.
    ItemField(String),
    /// `{{money(gold)}}`: a function, called with this many arguments.
    Function(usize),
    /// `data-on-activated="buy(item)"`: a handler, called with this many arguments.
    Handler(usize),
}

/// What [`Model::bind`] made: its bindings, to stop with [`Bindings::remove`], and what it couldn't bind.
#[derive(Debug, Default)]
pub struct Bound {
    pub bindings: Vec<Binding>,
    pub errors: Vec<BindError>,
}

impl Model {
    /// A model with no names, for values of `binds`.
    pub fn new(binds: &Bindings) -> Model {
        Model {
            shared: Rc::new(Shared {
                names: RefCell::default(),
                functions: RefCell::default(),
                handlers: RefCell::default(),
                sites: Cell::new(0),
                late: Cell::new(false),
                added: binds.var(0),
                read: RefCell::default(),
                uses: RefCell::default(),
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
        self.shared.read.borrow().contains(name)
    }

    /// Every name the markup of `root` and what's in it uses, in the page's order, known to the model or not: for a host
    /// that finds its values by the names a page asks for, before it binds the page. A name is there once for each place
    /// it's used in. Markup that can't be read is left to [`Model::bind`] to tell of.
    ///
    /// ```
    /// use ruin::bind::{Bindings, Model, Used};
    /// use ruin::document::Document;
    ///
    /// let doc = Document::from_html("shop.html", "<p>{{gold}}</p><button data-on-activated='buy(3)'>Buy</button>");
    /// let uses = Model::new(&Bindings::new()).uses(&doc, doc.tree().root());
    /// assert_eq!((uses[0].name.as_str(), &uses[0].what), ("gold", &Used::Value));
    /// assert_eq!((uses[1].name.as_str(), &uses[1].what), ("buy", &Used::Handler(1)));
    /// assert_eq!(uses[1].place, "shop.html:1:16");
    /// ```
    pub fn uses(&self, doc: &Document, root: NodeId) -> Vec<Use> {
        *self.shared.uses.borrow_mut() = Some(Vec::new());
        let late = self.shared.late.replace(true);
        self.walk(doc, root, &mut Vec::new(), None, &mut Found::default());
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
            && !matches!(name, "true" | "false")
    }

    /// Names `var` `name`. A control bound to it with just its name (`data-value=name`) writes it when the type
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
        let var = var.clone();
        self.name(
            name,
            Source::Record(Rc::new(move |field| {
                var.with(|r| match field {
                    Some(f) => r.field(f),
                    None => Some(r.value()),
                })
                .unwrap_or_else(|| Value::Str("".into()))
            })),
        )
    }

    /// Names the list `var` `name`, for `data-for`.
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
    /// let mut doc = Document::from_html("shop.html", "<ul><li data-for='item in shop'>{{item.name}}</li></ul>");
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
    /// string; `None` displays the page's own words for it, or its key ([`Translation::fallback`]). No brace interpolation, HTML parsing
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
    pub fn bind(&self, binds: &mut Bindings, doc: &mut Document, root: NodeId) -> Bound {
        self.bind_of(binds, doc, root, None)
    }

    pub(super) fn bind_of(&self, binds: &mut Bindings, doc: &mut Document, root: NodeId, game: AnyGame<'_>) -> Bound {
        doc.note_bound();
        let mut found = Found::default();
        let mut path = Vec::new();
        self.walk(doc, root, &mut path, None, &mut found);
        self.shared.keep_problems(doc);
        let mut bound = Bound {
            bindings: Vec::new(),
            errors: found.errors,
        };

        // Each list's place: before the node after its element, or the copies of the list that was there.
        let elements: Vec<NodeId> = found.lists.iter().map(|l| l.node).collect();
        let places: Vec<(NodeId, Option<NodeId>)> = elements
            .iter()
            .map(|&n| {
                let node = doc.tree().node(n);
                (node.parent().unwrap_or(n), node.next_sibling())
            })
            .collect();
        let mut lists: Vec<Rc<RefCell<ListCopies>>> = Vec::new();
        for (l, (parent, _)) in found.lists.into_iter().zip(&places) {
            doc.set_attr(l.node, "data-for", None);
            let template = match doc.take_template(l.node) {
                Ok(t) => t,
                Err(e) => {
                    let message = format!("`data-for` can't be on this element: {e}");
                    bound.errors.push(BindError::at(doc, l.node, message));
                    continue;
                }
            };
            lists.push(Rc::new(RefCell::new(ListCopies {
                parent: *parent,
                anchor: Anchor::Node(None),
                template,
                steps: l.steps,
                copies: Vec::new(),
                scope: l.scope,
                node: l.node,
            })));
        }
        for (i, list) in lists.iter().enumerate() {
            let next = places[elements.iter().position(|&e| e == list.borrow().node).unwrap_or(i)].1;
            let anchor = match next.and_then(|n| lists.iter().find(|l| l.borrow().node == n)) {
                Some(l) => Anchor::List(l.clone()),
                None => Anchor::Node(next),
            };
            list.borrow_mut().anchor = anchor;
        }

        // Lists first: a select's value is set once its options are there.
        for list in lists {
            let shared = self.shared.clone();
            let copies = list.clone();
            let b = binds.add_of(
                doc,
                game,
                Box::new(move |doc, buf, game| {
                    copies.borrow_mut().update(doc, buf, &shared, game);
                    shared.keep_problems(doc);
                }),
            );
            bound.bindings.push(b);
            for (i, (_, op)) in list.borrow().steps.iter().enumerate() {
                let Op::On(calls) = op else { continue };
                let (shared, list, calls) = (self.shared.clone(), list.clone(), calls.clone());
                binds.add_listener(calls.event.clone(), b, move |doc, node, game| {
                    let args = list.borrow().arguments(i, &calls, node, &shared, game);
                    if let Some((args, origins)) = args {
                        shared.origins.replace(origins);
                        shared.handle(doc, &calls.handler, &args, node);
                        shared.origins.borrow_mut().clear();
                    }
                });
            }
        }
        for (node, _, op) in found.steps {
            let Some(node) = resolve(doc, node, &op) else { continue };
            if let Op::On(calls) = op {
                let b = binds.add(doc, Box::new(|_, _, _| ()));
                let shared = self.shared.clone();
                binds.add_listener(calls.event.clone(), b, move |doc, at, game| {
                    if at == node {
                        let args = calls.arguments(&Env {
                            shared: &shared,
                            node,
                            item: None,
                            memos: &Memos::default(),
                            game,
                        });
                        shared.origins.replace(calls.origins(None));
                        shared.handle(doc, &calls.handler, &args, node);
                        shared.origins.borrow_mut().clear();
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
                        item: None,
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

    /// What writes a two-way binding's control back to its value, if it's one: whether it runs for every edit, and
    /// the writer.
    fn writer(&self, op: &Op) -> Option<(bool, impl FnMut(&Document, NodeId) + 'static)> {
        let (Op::Value(Expr::Name(name, None)) | Op::Checked(Expr::Name(name, None))) = op else {
            return None;
        };
        let checked = matches!(op, Op::Checked(_));
        let shared = self.shared.clone();
        // A list's own names bind one way.
        let Place::Model(slot) = name.place.get() else {
            return None;
        };
        Some((checked, move |doc: &Document, node| {
            let v = if checked {
                doc.checked(node).map(Value::Bool)
            } else {
                doc.value(node).map(Value::from)
            };
            // Edits are taken outside any binding's run, so reading the value here makes no dependency.
            let source = shared.names.borrow().at(slot).cloned();
            match (v, source) {
                (Some(v), Some(Source::Value { set, get })) if get().to_string() != v.to_string() => set(&v),
                (Some(v), Some(Source::Data(var, _))) if var.with(Record::value).to_string() != v.to_string() => {
                    var.update(|d| d.take(&v));
                }
                _ => {}
            }
        }))
    }

    /// Finds what's bound in `node` and below: `path` is where `node` is in the list template being read, if any.
    fn walk(&self, doc: &Document, node: NodeId, path: &mut Vec<u32>, scope: Option<&Scope>, found: &mut Found) {
        let tree = doc.tree();
        let Some(n) = tree.get(node) else { return };
        if let Some(text) = n.text() {
            if text.contains("{{") && !translation::is_own(doc, node) {
                match self.segments(doc, node, text, scope) {
                    Ok(segs) => {
                        let op = Op::Text(segs);
                        found.note(doc, node, &op);
                        found.say(doc, node, &op);
                        found.push(scope, node, path, op);
                    }
                    Err(message) => found.errors.push(BindError::at(doc, node, message)),
                }
            }
            return;
        }
        let Some(e) = n.element() else {
            // The document itself.
            self.element(doc, node, path, scope, found);
            return;
        };
        let atoms = doc.atoms();
        let tag = atoms.name(e.tag);
        if let Some(a) = e.attrs.iter().find(|a| atoms.name(a.name) == "data-for") {
            match (scope, self.scope_of(doc, node, a.value.as_str())) {
                (Some(_), _) => {
                    let message = "a `data-for` inside another isn't bound: the inner list stays as written";
                    found.errors.push(BindError::at(doc, node, message));
                }
                (None, Err(message)) => found.errors.push(BindError::at(doc, node, message)),
                (None, Ok(s)) => {
                    let mut inner = Found {
                        messages: found.messages.take(),
                        ..Found::default()
                    };
                    self.element(doc, node, &mut Vec::new(), Some(&s), &mut inner);
                    found.messages = inner.messages;
                    found.errors.append(&mut inner.errors);
                    found.lists.push(ListFound {
                        node,
                        scope: s,
                        steps: inner.steps.into_iter().map(|(_, p, op)| (p, op)).collect(),
                    });
                    return;
                }
            }
        }
        // A control's own parts, and a text area's text, are its value's to show.
        if tag.starts_with("ruin-") || tag == "textarea" {
            self.attrs(doc, node, path, scope, found);
            return;
        }
        self.element(doc, node, path, scope, found);
    }

    /// An element's own bindings and its children's.
    fn element(&self, doc: &Document, node: NodeId, path: &mut Vec<u32>, scope: Option<&Scope>, found: &mut Found) {
        self.attrs(doc, node, path, scope, found);
        for (i, c) in doc.tree().children(node).enumerate() {
            path.push(i as u32);
            self.walk(doc, c, path, scope, found);
            path.pop();
        }
    }

    fn attrs(&self, doc: &Document, node: NodeId, path: &[u32], scope: Option<&Scope>, found: &mut Found) {
        let atoms = doc.atoms();
        let Some(e) = doc.tree().element(node) else { return };
        for a in e.attrs.iter() {
            let name = atoms.name(a.name);
            let Some(what) = name.strip_prefix("data-") else {
                continue;
            };
            let src = a.value.as_str();
            let op = match what {
                "t" => self.translated(doc, node, src, scope).map(|t| Op::T(Box::new(t))),
                "if" => self.expr(doc, node, src, scope).map(Op::Show),
                "value" => self.expr(doc, node, src, scope).map(Op::Value),
                "checked" => self.expr(doc, node, src, scope).map(Op::Checked),
                _ => {
                    if let Some(class) = what.strip_prefix("class-") {
                        self.expr(doc, node, src, scope).map(|e| Op::Class(class.into(), e))
                    } else if let Some(attr) = what.strip_prefix("attr-") {
                        self.expr(doc, node, src, scope)
                            .map(|e| Op::Attr(attr.into(), translation::with_own(doc, node, attr, e)))
                    } else if let Some(property) = what.strip_prefix("style-") {
                        // Any property takes `inherit`, so what's wrong with that is the property's name.
                        crate::style::with_declaration("", property, Some("inherit"))
                            .map_err(|problem| StyleError::from_problem(problem).to_string())
                            .and_then(|_| self.expr(doc, node, src, scope))
                            .map(|e| Op::Style(Rc::new(Style::new(property, e))))
                    } else if let Some(event) = what.strip_prefix("on-") {
                        self.calls(doc, node, event, src, scope).map(Op::On)
                    } else {
                        continue;
                    }
                }
            };
            match op {
                Ok(op) => {
                    if let (None, Op::Value(Expr::Name(name, None)) | Op::Checked(Expr::Name(name, None))) =
                        (scope, &op)
                    {
                        self.used(doc, node, name, Used::Edited);
                    }
                    self.tell_one_way(doc, node, &op, src, scope);
                    found.note(doc, node, &op);
                    found.say(doc, node, &op);
                    found.push(scope, node, path, op);
                }
                Err(m) => {
                    let message = format!("`{name}=\"{src}\"`: {m}");
                    found.errors.push(BindError::at(doc, node, message));
                }
            }
        }
    }

    /// The parts of text with `{{expr}}` in it.
    fn segments(&self, doc: &Document, node: NodeId, text: &str, scope: Option<&Scope>) -> Result<Vec<Seg>, String> {
        let mut segs = Vec::new();
        let mut rest = text;
        while let Some(open) = rest.find("{{") {
            if open > 0 {
                segs.push(Seg::Lit(rest[..open].into()));
            }
            let after = &rest[open + 2..];
            let Some(close) = after.find("}}") else {
                return Err(format!("`{{{{` with no `}}}}` in \"{}\"", text.trim()));
            };
            let e = self
                .expr(doc, node, &after[..close], scope)
                .map_err(|m| format!("`{{{{{}}}}}`: {m}", &after[..close]))?;
            segs.push(Seg::Expr(e));
            rest = &after[close + 2..];
        }
        if !rest.is_empty() {
            segs.push(Seg::Lit(rest.into()));
        }
        Ok(segs)
    }

    /// Parses an expression and checks the names it reads.
    fn expr(&self, doc: &Document, node: NodeId, src: &str, scope: Option<&Scope>) -> Result<Expr, String> {
        let e = expr::parse(src, &self.shared.sites).map_err(|e| e.to_string())?;
        self.check(doc, node, &e, scope)?;
        Ok(e)
    }

    /// Reads `data-on-EVENT`'s `handler(argument, ...)`.
    fn calls(
        &self,
        doc: &Document,
        node: NodeId,
        event: &str,
        src: &str,
        scope: Option<&Scope>,
    ) -> Result<Rc<Calls>, String> {
        if !is_event_name(event) {
            let known = EVENTS.join(", ");
            return Err(format!(
                "there's no event `{event}`: there's {known}, and the app's own, whose names have a hyphen"
            ));
        }
        let e = expr::parse(src, &self.shared.sites).map_err(|e| e.to_string())?;
        let Expr::App { name, args, .. } = e else {
            return Err("write a handler's name and its arguments, as in `buy(item.id)`".into());
        };
        self.used(doc, node, &name, Used::Handler(args.len()));
        self.shared.check_handler(&name, args.len())?;
        args.iter().try_for_each(|a| self.check(doc, node, a, scope))?;
        Ok(Rc::new(Calls {
            event: event.into(),
            handler: name.into(),
            args,
        }))
    }

    /// Checks the names an expression reads and the functions it calls.
    fn check(&self, doc: &Document, node: NodeId, e: &Expr, scope: Option<&Scope>) -> Result<(), String> {
        let mut names = Vec::new();
        let mut calls = Vec::new();
        expr::walk(e, &mut |e| match e {
            Expr::Name(n, f) => names.push((n, f.as_deref())),
            Expr::App { name, args, .. } => calls.push((name.as_str(), args.len())),
            _ => {}
        });
        for (name, given) in calls {
            self.used(doc, node, name, Used::Function(given));
            self.shared.check_function(name, given)?;
        }
        for (name, field) in names {
            if let Some(s) = scope {
                if **name == *s.item {
                    name.place.set(Place::Item);
                    let what = field.map_or(Used::Item, |f| Used::ItemField(f.to_owned()));
                    self.used(doc, node, &s.list, what);
                    let known = self.shared.names.borrow();
                    if let (Some(f), Some(Source::List(_))) = (field, known.at(s.slot))
                        && f.contains('.')
                    {
                        return Err(format!(
                            "`{name}.{f}`: a field's own fields are read of a list that's `Data`, or a struct's with `PageOf`"
                        ));
                    }
                    continue;
                }
                if s.index.as_deref() == Some(&**name) {
                    name.place.set(Place::Index);
                    if field.is_some() {
                        return Err(format!("`{name}` is an index, with no fields"));
                    }
                    continue;
                }
            }
            self.shared.read.borrow_mut().insert(name.to_string());
            let what = field.map_or(Used::Value, |f| Used::Field(f.to_owned()));
            self.used(doc, node, name, what);
            let mut known = self.shared.names.borrow_mut();
            let slot = known.slot(name);
            name.place.set(Place::Model(slot));
            match known.at(slot) {
                None if self.shared.late.get() => {}
                None => return Err(format!("the model has no value named `{name}`")),
                Some(Source::Value { .. }) if field.is_some() => {
                    return Err(format!(
                        "`{name}` is a value, with no fields: name it with `Model::record`"
                    ));
                }
                Some(Source::Record(_)) if field.is_some_and(|f| f.contains('.')) => {
                    return Err(format!(
                        "`{name}.{}`: a field's own fields are read of a record that's `Data`, or a struct's with `PageOf`",
                        field.unwrap_or_default()
                    ));
                }
                Some(Source::Data(var, _)) if field.is_some() => var.with(|d| match d {
                    Data::Null | Data::Map(_) => Ok(()),
                    Data::List(_) => Err(format!("`{name}` is a list: its records are read with `data-for`")),
                    _ => Err(format!("`{name}` is a value, with no fields")),
                })?,
                Some(Source::List(_)) if field.is_some() => {
                    return Err(format!("`{name}` is a list: its records are read with `data-for`"));
                }
                _ => {}
            }
        }
        Ok(())
    }

    /// Reads `data-for`'s `item in items` or `item, i in items`.
    fn scope_of(&self, doc: &Document, node: NodeId, src: &str) -> Result<Scope, String> {
        let bad = || format!("`data-for=\"{src}\"`: write `item in items` or `item, index in items`");
        let (names, list) = src.split_once(" in ").ok_or_else(bad)?;
        let (item, index) = match names.split_once(',') {
            Some((i, x)) => (i.trim(), Some(x.trim())),
            None => (names.trim(), None),
        };
        let word = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_alphanumeric() || c == '_');
        if !word(item) || !index.is_none_or(word) || !word(list.trim()) {
            return Err(bad());
        }
        let list = list.trim();
        self.shared.read.borrow_mut().insert(list.to_owned());
        self.used(doc, node, list, Used::List);
        let mut known = self.shared.names.borrow_mut();
        let slot = known.slot(list);
        match known.at(slot) {
            Some(Source::List(_)) => {}
            Some(Source::Data(var, _)) if var.with(|d| matches!(d, Data::Null | Data::List(_))) => {}
            Some(Source::Data(..)) => return Err(format!("`{list}` isn't a list")),
            Some(_) => return Err(format!("`{list}` isn't a list: name it with `Model::list`")),
            None if self.shared.late.get() => {}
            None => return Err(format!("the model has no list named `{list}`")),
        }
        Ok(Scope {
            item: item.into(),
            index: index.map(Into::into),
            list: list.into(),
            slot,
        })
    }
}

/// What a binding in markup does to its node.
enum Op {
    Text(Vec<Seg>),
    Show(Expr),
    Class(Rc<str>, Expr),
    Attr(Rc<str>, Expr),
    /// A CSS property in the element's `style`.
    Style(Rc<Style>),
    Value(Expr),
    Checked(Expr),
    T(Box<Translated>),
    /// Nothing until its event: see [`Bindings::add_listener`].
    On(Rc<Calls>),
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
struct Scope {
    item: Rc<str>,
    index: Option<Rc<str>>,
    list: Rc<str>,
    slot: Slot,
}

/// What [`Model::walk`] found: bindings (each a node, where it is in its template, and what it does), lists and
/// errors.
#[derive(Default)]
struct Found {
    steps: Vec<(NodeId, Vec<u32>, Op)>,
    lists: Vec<ListFound>,
    errors: Vec<BindError>,
    /// The translations the page asks for, when that's what is looked for.
    messages: Option<Vec<Message>>,
    /// What the page says that a translator is asked for, likewise.
    said: Option<Vec<Said>>,
}

impl Found {
    fn push(&mut self, scope: Option<&Scope>, node: NodeId, path: &[u32], op: Op) {
        let path = if scope.is_some() { path.to_vec() } else { Vec::new() };
        self.steps.push((node, path, op));
    }
}

struct ListFound {
    node: NodeId,
    scope: Scope,
    steps: Vec<(Vec<u32>, Op)>,
}

/// A list's copies in the page.
struct ListCopies {
    parent: NodeId,
    /// Where copies go when there are none.
    anchor: Anchor,
    template: Template,
    /// Its bindings: where each node is in a copy, and what it does.
    steps: Vec<(Vec<u32>, Op)>,
    copies: Vec<Copied>,
    scope: Scope,
    /// The element it was made from (now stale): for finding lists next to each other.
    node: NodeId,
}

struct Copied {
    root: NodeId,
    /// The node of each step, if the copy has it.
    nodes: Vec<Option<NodeId>>,
    memos: Memos,
}

enum Anchor {
    Node(Option<NodeId>),
    /// Another list, which was next to this one: before its copies.
    List(Rc<RefCell<ListCopies>>),
}

impl Anchor {
    fn first(&self, doc: &Document, parent: NodeId) -> Option<NodeId> {
        match self {
            Anchor::Node(n) => n.filter(|&n| doc.tree().get(n).is_some_and(|n| n.parent() == Some(parent))),
            Anchor::List(l) => {
                let l = l.borrow();
                match l.copies.first() {
                    Some(c) => Some(c.root),
                    None => l.anchor.first(doc, parent),
                }
            }
        }
    }
}

impl ListCopies {
    fn update(&mut self, doc: &mut Document, buf: &mut String, shared: &Rc<Shared>, game: AnyGame<'_>) {
        let list = match shared.source(self.scope.slot, &self.scope.list, self.parent) {
            Some(Source::List(l) | Source::Data(_, l)) => Some(l),
            _ => None,
        };
        let len = list.as_ref().map_or(0, |l| l.len());
        while self.copies.len() > len {
            let c = self.copies.pop().expect("more copies than records");
            _ = doc.remove(c.root);
        }
        while self.copies.len() < len {
            let before = match self.copies.last() {
                Some(c) => doc.tree().node(c.root).next_sibling(),
                None => self.anchor.first(doc, self.parent),
            };
            let Ok(root) = doc.insert_template(self.parent, before, &self.template) else {
                break;
            };
            let nodes = self
                .steps
                .iter()
                .map(|(path, op)| {
                    let mut n = root;
                    for &i in path {
                        n = doc.tree().children(n).nth(i as usize)?;
                    }
                    resolve(doc, n, op)
                })
                .collect();
            self.copies.push(Copied {
                root,
                nodes,
                memos: Memos::default(),
            });
        }
        let Some(list) = list else { return };
        for (index, c) in self.copies.iter().enumerate() {
            for ((_, op), node) in self.steps.iter().zip(&c.nodes) {
                if let Some(node) = *node {
                    let env = Env {
                        shared,
                        node,
                        item: Some(Item {
                            name: &self.scope.list,
                            list: &*list,
                            index,
                        }),
                        memos: &c.memos,
                        game,
                    };
                    apply(op, node, doc, buf, &env);
                }
            }
        }
    }

    /// The arguments of the call step `step` makes for the copy whose element for it is `node`; `None` for a node
    /// that's none's.
    fn arguments(
        &self,
        step: usize,
        calls: &Calls,
        node: NodeId,
        shared: &Rc<Shared>,
        game: AnyGame<'_>,
    ) -> Option<(Vec<Data>, Vec<Option<Origin>>)> {
        let index = self.copies.iter().position(|c| c.nodes[step] == Some(node))?;
        let (Source::List(list) | Source::Data(_, list)) = shared.source(self.scope.slot, &self.scope.list, node)?
        else {
            return None;
        };
        let args = calls.arguments(&Env {
            shared,
            node,
            item: Some(Item {
                name: &self.scope.list,
                list: &*list,
                index,
            }),
            memos: &Memos::default(),
            game,
        });
        Some((args, calls.origins(Some((&self.scope.list, index)))))
    }
}

/// The node a binding writes: for a translation, the element's text.
fn resolve(doc: &mut Document, node: NodeId, op: &Op) -> Option<NodeId> {
    match op {
        Op::T(_) => own_text(doc, node).or_else(|| crate::bind::text_node(doc, node)),
        _ => doc.tree().get(node).map(|_| node),
    }
}

/// What expressions read: the model, and a list's record.
struct Env<'a> {
    shared: &'a Rc<Shared>,
    /// The node the binding writes: where its problems are.
    node: NodeId,
    item: Option<Item<'a>>,
    /// What the functions the binding calls answered before.
    memos: &'a Memos,
    game: AnyGame<'a>,
}

struct Item<'a> {
    /// The list's.
    name: &'a Rc<str>,
    list: &'a dyn List,
    index: usize,
}

impl Env<'_> {
    fn eval(&self, e: &Expr) -> Value {
        expr::eval(e, self)
    }
}

impl expr::Names for Env<'_> {
    fn value(&self, name: &Name, field: Option<&str>) -> Value {
        let slot = match (name.place.get(), &self.item) {
            (Place::Model(slot), _) => slot,
            (Place::Item, Some(i)) => return i.list.item(i.index, field),
            (Place::Index, Some(i)) => return Value::Num(i.index as f64),
            (Place::Item | Place::Index, None) => return Value::from(""),
        };
        match self.shared.source(slot, name, self.node) {
            Some(Source::Value { get, .. }) => get(),
            Some(Source::Record(r)) => r(field),
            Some(Source::List(l)) => Value::Num(l.len() as f64),
            Some(Source::Data(var, _)) => var
                .with(|d| match field {
                    Some(f) => d.field(f),
                    None => Some(d.value()),
                })
                .unwrap_or_else(|| Value::from("")),
            None => Value::Str("".into()),
        }
    }

    fn data(&self, name: &Name, field: Option<&str>) -> Data {
        let source = match (name.place.get(), &self.item) {
            (Place::Item, Some(i)) => return i.list.data(i.index, field),
            (Place::Model(slot), _) => self.shared.names.borrow().at(slot).cloned(),
            _ => None,
        };
        match source {
            Some(Source::Data(var, _)) => var.with(|d| match field {
                Some(f) => d.at(f).cloned().unwrap_or_default(),
                None => d.clone(),
            }),
            _ => self.value(name, field).into(),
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
        Op::Text(segs) => {
            buf.clear();
            for s in segs {
                match s {
                    Seg::Lit(t) => buf.push_str(t),
                    Seg::Expr(e) => _ = write!(buf, "{}", env.eval(e)),
                }
            }
            doc.set_text(node, buf);
        }
        Op::Show(e) => {
            let show = env.eval(e).truthy();
            doc.set_attr(node, "hidden", (!show).then_some(""));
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
                env.shared.problem(node, format!("`data-style-{property}`: {why}"));
            }
        }
        Op::Value(e) => {
            buf.clear();
            _ = write!(buf, "{}", env.eval(e));
            if doc.value(node) != Some(buf.as_str()) {
                doc.set_value(node, buf);
            }
        }
        Op::Checked(e) => {
            let on = env.eval(e).truthy();
            doc.set_checked(node, on);
        }
        Op::T(t) => _ = doc.set_text(node, &t.text(env)),
        Op::On(_) => {}
    }
}

#[cfg(test)]
mod tests;
