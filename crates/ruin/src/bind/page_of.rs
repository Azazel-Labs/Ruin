//! A page whose values and handlers are a struct of the program's own, by name: [`Bind`] and [`PageOf`].

use std::cell::RefCell;
use std::collections::HashSet;
use std::fmt::Display;
use std::rc::Rc;

use super::{Bindings, Data, Document, Model, Used, Value, Var};
use crate::document::EventCursor;

pub use ruin_macros::{Bind, calls};

/// What markup can read of a value of the program's, and, for a control bound to it, write. Derive it for a struct,
/// whose fields markup reads by their names, or for an enum of plain names, which are its text. Numbers, text, `bool`,
/// and an `Option`, a `Vec`, an array or a pointer of what has it do too.
///
/// A struct's field whose type doesn't have it is left alone, unless the page asks for it: then that's a problem of the
/// page's, which says so.
pub trait Bind {
    /// It as markup sees it.
    fn data(&self) -> Data;

    /// Whether `data`, which it was, is what it still is. It's asked each frame, so it copies nothing.
    fn is(&self, data: &Data) -> bool;

    /// Becomes what a control holds, or returns false, where it can't.
    fn take(&mut self, value: &Value) -> bool {
        _ = value;
        false
    }

    /// A struct's fields, in the order of [`Bind::field`]'s numbers.
    #[doc(hidden)]
    fn fields(&self) -> &'static [&'static str] {
        &[]
    }

    /// Field `i`, if its type has [`Bind`].
    #[doc(hidden)]
    fn field(&self, i: usize) -> Option<&dyn Bind> {
        _ = i;
        None
    }

    #[doc(hidden)]
    fn field_mut(&mut self, i: usize) -> Option<&mut dyn Bind> {
        _ = i;
        None
    }
}

/// A struct whose page is made by [`PageOf`]: `#[derive(Bind)]` has it.
pub trait Game: Bind + Sized + 'static {
    /// What it's called in problems.
    #[doc(hidden)]
    const NAME: &'static str;

    /// What `#[calls]` found in its `impl`.
    #[doc(hidden)]
    fn calls() -> &'static [Call<Self>];
}

/// A method that markup can name.
#[doc(hidden)]
pub struct Call<T: 'static> {
    pub name: &'static str,
    /// As it's written, for problems.
    pub written: &'static str,
    pub takes: usize,
    pub run: CallRun<T>,
}

#[doc(hidden)]
pub enum CallRun<T: 'static> {
    /// `fn total(&self) -> i32`: a value.
    Value(fn(&T) -> Option<Data>),
    /// `fn money(gold: i32) -> String`: a function.
    Function(fn(&[Data]) -> Result<Value, String>),
    /// `fn buy(&mut self, i: usize)`: a handler.
    Handler(fn(&mut T, &[Data]) -> Result<(), String>),
}

/// The struct has an `impl` with `#[calls]`.
#[doc(hidden)]
pub trait HasCalls: Sized + 'static {
    const CALLS: &'static [Call<Self>];
}

macro_rules! numbers {
    ($($t:ty),*) => {$(
        impl Bind for $t {
            fn data(&self) -> Data {
                Data::Num(*self as f64)
            }
            fn is(&self, data: &Data) -> bool {
                matches!(data, Data::Num(n) if *n == *self as f64)
            }
            fn take(&mut self, value: &Value) -> bool {
                super::ToValue::from_value(value).map(|v| *self = v).is_some()
            }
        }
    )*};
}
numbers!(i8, i16, i32, i64, isize, u8, u16, u32, u64, usize, f64);

impl Bind for f32 {
    fn data(&self) -> Data {
        // As it's written, 0.1, and not the f64 nearest to it, 0.10000000149011612.
        Data::Num(self.to_string().parse().unwrap_or(f64::from(*self)))
    }
    fn is(&self, data: &Data) -> bool {
        matches!(data, Data::Num(n) if *n as f32 == *self || (n.is_nan() && self.is_nan()))
    }
    fn take(&mut self, value: &Value) -> bool {
        super::ToValue::from_value(value).map(|v| *self = v).is_some()
    }
}

impl Bind for bool {
    fn data(&self) -> Data {
        Data::Bool(*self)
    }
    fn is(&self, data: &Data) -> bool {
        matches!(data, Data::Bool(b) if b == self)
    }
    fn take(&mut self, value: &Value) -> bool {
        *self = value.truthy();
        true
    }
}

impl Bind for char {
    fn data(&self) -> Data {
        Data::Str(self.to_string())
    }
    fn is(&self, data: &Data) -> bool {
        matches!(data, Data::Str(s) if s.chars().eq([*self]))
    }
}

macro_rules! texts {
    ($($t:ty),*) => {$(
        impl Bind for $t {
            fn data(&self) -> Data {
                Data::Str(self.to_string())
            }
            fn is(&self, data: &Data) -> bool {
                matches!(data, Data::Str(s) if **s == **self)
            }
            fn take(&mut self, value: &Value) -> bool {
                *self = value.to_string().into();
                true
            }
        }
    )*};
}
texts!(String, Rc<str>, std::sync::Arc<str>, Box<str>);

impl Bind for &str {
    fn data(&self) -> Data {
        Data::Str((*self).to_owned())
    }
    fn is(&self, data: &Data) -> bool {
        matches!(data, Data::Str(s) if s == self)
    }
}

impl<T: Bind> Bind for Option<T> {
    fn data(&self) -> Data {
        self.as_ref().map_or(Data::Null, T::data)
    }
    fn is(&self, data: &Data) -> bool {
        match self {
            Some(v) => !matches!(data, Data::Null) && v.is(data),
            None => matches!(data, Data::Null),
        }
    }
    fn take(&mut self, value: &Value) -> bool {
        // An emptied field is nothing. Of what's nothing yet, the type can't be asked for one.
        match self {
            Some(_) if matches!(value, Value::Str(s) if s.is_empty()) => {
                *self = None;
                true
            }
            Some(v) => v.take(value),
            None => false,
        }
    }
}

/// Gives `Self`'s values one at a time, for the types a list can have.
macro_rules! lists {
    ($([$($g:tt)*] $t:ty),* $(,)?) => {$(
        impl<$($g)*> Bind for $t {
            fn data(&self) -> Data {
                Data::List(self.iter().map(T::data).collect())
            }
            fn is(&self, data: &Data) -> bool {
                let Data::List(rows) = data else { return false };
                self.len() == rows.len() && self.iter().zip(rows).all(|(v, d)| v.is(d))
            }
        }
    )*};
}
lists!([T: Bind] &[T], [T: Bind] Vec<T>, [T: Bind] std::collections::VecDeque<T>, [T: Bind, const N: usize] [T; N]);

macro_rules! pointers {
    ($($p:ty),*) => {$(
        impl<T: Bind> Bind for $p {
            fn data(&self) -> Data {
                (**self).data()
            }
            fn is(&self, data: &Data) -> bool {
                (**self).is(data)
            }
        }
    )*};
}
pointers!(&T, Rc<T>, std::sync::Arc<T>);

impl<T: Bind> Bind for Box<T> {
    fn data(&self) -> Data {
        (**self).data()
    }
    fn is(&self, data: &Data) -> bool {
        (**self).is(data)
    }
    fn take(&mut self, value: &Value) -> bool {
        (**self).take(value)
    }
}

/// A derived struct's [`Bind::data`]: a record.
#[doc(hidden)]
pub fn record(of: &dyn Bind) -> Data {
    let fields = of.fields().iter().enumerate();
    Data::Map(
        fields
            .filter_map(|(i, name)| Some(((*name).to_owned(), of.field(i)?.data())))
            .collect(),
    )
}

/// A derived struct's [`Bind::is`].
#[doc(hidden)]
pub fn is_record(of: &dyn Bind, data: &Data) -> bool {
    let Data::Map(had) = data else { return false };
    // Which fields there are never changes, so those with a type markup can read are in the same places.
    let mut now = (0..of.fields().len()).filter_map(|i| of.field(i));
    had.iter().all(|(_, d)| now.next().is_some_and(|f| f.is(d)))
}

/// Asks whether a type has a trait, in the code the macros write: the inherent method is there only if it does, and
/// goes before the trait's.
#[doc(hidden)]
pub mod probe {
    use super::*;

    pub struct Of<T>(pub T);

    impl<'a, T: Bind + 'a> Of<&'a T> {
        pub fn bound(self) -> Option<&'a dyn Bind> {
            Some(self.0)
        }
    }
    impl<'a, T: Bind + 'a> Of<&'a mut T> {
        pub fn bound_mut(self) -> Option<&'a mut dyn Bind> {
            Some(self.0)
        }
    }
    pub trait NotBound<'a>: Sized {
        fn bound(self) -> Option<&'a dyn Bind> {
            None
        }
        fn bound_mut(self) -> Option<&'a mut dyn Bind> {
            None
        }
    }
    impl<'a, T> NotBound<'a> for Of<&'a T> {}
    impl<'a, T> NotBound<'a> for Of<&'a mut T> {}

    /// A type, asked of without a value.
    pub struct Type<T>(pub std::marker::PhantomData<T>);

    impl<T: HasCalls> Type<T> {
        pub fn calls(self) -> &'static [Call<T>] {
            T::CALLS
        }
    }
    pub trait NoCalls<T: 'static>: Sized {
        fn calls(self) -> &'static [Call<T>] {
            &[]
        }
    }
    impl<T: 'static> NoCalls<T> for Type<T> {}

    impl<T: super::super::Argument> Type<T> {
        /// An argument, from what the page gives: for a whole record of a list (`buy(item)`), its row will do.
        pub fn argument(self, given: Option<&Data>) -> Option<T> {
            let given = given.unwrap_or(&Data::Null);
            match row(given) {
                Some(row) if std::any::type_name::<T>() != std::any::type_name::<Data>() => {
                    T::from_data(&Data::Num(row))
                }
                _ => T::from_data(given),
            }
        }
    }
    pub trait NotArgument<T>: Sized {
        fn argument(self, _: Option<&Data>) -> Option<T> {
            None
        }
    }
    impl<T> NotArgument<T> for Type<T> {}

    impl<T: super::super::Answer> Of<T> {
        pub fn answer(self) -> Result<Value, String> {
            self.0.answer()
        }
    }
    pub trait NoAnswer: Sized {
        fn answer(self) -> Result<Value, String> {
            Err("returns what a page can't show".into())
        }
    }
    impl<T> NoAnswer for Of<T> {}

    impl<T: super::super::Outcome> Of<T> {
        pub fn outcome(self) -> Result<(), String> {
            self.0.outcome()
        }
    }
    /// What a handler returns besides nothing and a `Result` is let go of.
    pub trait NoOutcome: Sized {
        fn outcome(self) -> Result<(), String> {
            Ok(())
        }
    }
    impl<T> NoOutcome for Of<T> {}
}

/// The field that says which row of its list a record is. Markup can't name it.
const ROW: &str = "#";

fn row(record: &Data) -> Option<f64> {
    match record.get(ROW)? {
        Data::Num(row) => Some(*row),
        _ => None,
    }
}

/// Says each record of a list which row it is.
fn number_rows(data: &mut Data) {
    if let Data::List(rows) = data {
        for (i, r) in rows.iter_mut().enumerate() {
            if let Data::Map(fields) = r {
                fields.push((ROW.to_owned(), Data::Num(i as f64)));
            }
        }
    }
}

/// Where a name's value is in the struct.
#[derive(Clone, Copy)]
enum At {
    Field(usize),
    Call(usize),
}

/// What a control holds, as it was written: a `Var<Data>` of a number takes only a number.
struct Written(Data);

impl super::ToValue for Written {
    fn to_value(&self) -> Value {
        self.0.shown()
    }

    fn from_value(value: &Value) -> Option<Written> {
        Some(Written(value.clone().into()))
    }
}

/// What the page has of a value.
enum Held {
    Read(Var<Data>),
    /// One that a control writes.
    Written(Var<Written>),
}

impl Held {
    fn with<R>(&self, f: impl FnOnce(&Data) -> R) -> R {
        match self {
            Held::Read(v) => v.with(f),
            Held::Written(v) => v.with(|w| f(&w.0)),
        }
    }

    fn set(&self, data: Data) {
        match self {
            Held::Read(v) => v.set(data),
            Held::Written(v) => v.update(|w| w.0 = data),
        }
    }

    fn version(&self) -> u64 {
        match self {
            Held::Read(v) => v.version(),
            Held::Written(v) => v.version(),
        }
    }
}

struct Shown {
    at: At,
    var: Held,
    /// The value's version as the program last had it: another one is what someone typed.
    given: u64,
    /// After someone typed: what the program made of it. Until that's something else, the page keeps what they wrote, so
    /// `1.50` stays that, and half of a number too.
    typed: Option<Data>,
}

/// A handler an event named, by its number, and what it was given.
type Called = (usize, Vec<Data>);

/// A page bound to a struct of the program's own. The page says which names it uses, and each is a field of the struct, or
/// a method that `#[calls]` found. There's nothing to register, and nothing to tell when a value changes: each
/// [`flush`](PageOf::flush) compares the values the page uses with what it shows, and gives it those that differ.
///
/// ```
/// use ruin::Document;
/// use ruin::bind::{Bind, PageOf, calls};
///
/// #[derive(Bind)]
/// struct Shop {
///     gold: i32,
///     items: Vec<Item>,
/// }
///
/// #[derive(Bind)]
/// struct Item {
///     name: String,
///     price: i32,
/// }
///
/// #[calls]
/// impl Shop {
///     fn buy(&mut self, i: usize) {
///         self.gold -= self.items.remove(i).price;
///     }
/// }
///
/// let mut page = Document::from_html("shop.html", r#"
///     <h1>{{gold}} gold</h1>
///     <div data-for="item in items">{{item.name}} <button data-on-activated="buy(item)">Buy</button></div>"#);
/// let mut shop = Shop { gold: 25, items: vec![Item { name: "Lamp".into(), price: 12 }] };
/// let mut bound = PageOf::new(&mut page, &shop);
/// assert!(bound.take_problems().is_empty());
///
/// // Each frame, after the page's input and before its update:
/// bound.take_events(&page, &mut shop);
/// bound.flush(&mut page, &shop);
/// ```
///
/// - A name is the same however it's written: `max_health` and `maxHealth` are both the field `max_health`.
/// - What someone types into a field that shows a value (`data-value="name"`) is set on it.
/// - `fn total(&self) -> i32` is a value too, `{{total}}`; `fn money(gold: i32) -> String`, without `self`, is a function,
///   `{{money(gold)}}`; and a method that takes more, or `&mut self`, is a handler.
/// - A handler that's given a whole record, `buy(item)`, takes its row in the list, as a `usize`.
/// - What the page names that the struct doesn't have is a problem ([`take_problems`](PageOf::take_problems)), with its
///   place in the page and what to write. The rest of the page works.
pub struct PageOf<T: Game> {
    binds: Bindings,
    model: Model,
    shown: Vec<Shown>,
    calls: Rc<RefCell<Vec<Called>>>,
    problems: Vec<String>,
    /// The events taken so far.
    read: EventCursor,
    _of: std::marker::PhantomData<fn(&mut T)>,
}

impl<T: Game> PageOf<T> {
    /// Binds `page` to `game`. What's wrong is in [`take_problems`](PageOf::take_problems).
    pub fn new(page: &mut Document, game: &T) -> PageOf<T> {
        let mut binds = Bindings::new();
        let mut this = PageOf {
            model: Model::new(&binds),
            shown: Vec::new(),
            calls: Rc::default(),
            problems: Vec::new(),
            read: EventCursor::default(),
            _of: std::marker::PhantomData,
            binds: Bindings::new(),
        };
        let root = page.tree().root();
        this.find(&binds, page, game);
        let bound = this.model.bind(&mut binds, page, root);
        this.problems.extend(bound.errors.into_iter().map(|e| e.message));
        this.binds = binds;
        this
    }

    /// The page's model, to name what isn't the struct's to have. Name it before the page asks for it: names are looked
    /// for when the page is bound.
    pub fn model(&self) -> &Model {
        &self.model
    }

    /// Takes what was typed and picked in the page since this was last called into `game`, then calls the handlers it
    /// named: after the page's input. Returns whether `game` was given anything.
    pub fn take_events(&mut self, page: &Document, game: &mut T) -> bool {
        let events = self.read.read(page);
        if events.is_empty() {
            return false;
        }
        self.binds.take_events(page, events);
        let mut gave = false;
        for s in &mut self.shown {
            if s.var.version() == s.given {
                continue;
            }
            s.given = s.var.version();
            gave = true;
            let At::Field(i) = s.at else { continue };
            let typed = s.var.with(Data::shown);
            if let Some(field) = game.field_mut(i) {
                // Half of a number, say, isn't one: the program keeps what it had.
                field.take(&typed);
                s.typed = Some(field.data());
            }
        }
        // A handler can't make more of them: nothing's typed while it runs.
        for (i, args) in std::mem::take(&mut *self.calls.borrow_mut()) {
            gave = true;
            let call = &T::calls()[i];
            if let CallRun::Handler(run) = call.run
                && let Err(e) = run(game, &args)
            {
                self.problems.push(format!("`{}()`: {e}", call.name));
            }
        }
        gave
    }

    /// Gives the page what changed in `game`: before each of its updates.
    pub fn flush(&mut self, page: &mut Document, game: &T) {
        for s in &mut self.shown {
            let as_typed = |d: &Data| matches!(s.at, At::Field(i) if game.field(i).is_some_and(|f| f.is(d)));
            if s.typed.as_ref().is_some_and(as_typed) {
                continue;
            }
            s.typed = None;
            let now = value(game, s.at, Some(&s.var));
            if let Some(mut data) = now {
                number_rows(&mut data);
                s.var.set(data);
                s.given = s.var.version();
            }
        }
        self.binds.flush(page);
        self.problems
            .extend(self.model.take_problems().into_iter().map(|p| p.message));
    }

    /// What went wrong since this was last asked: names the struct doesn't have, and functions and handlers that failed.
    pub fn take_problems(&mut self) -> Vec<String> {
        std::mem::take(&mut self.problems)
    }

    /// Names what the page uses.
    fn find(&mut self, binds: &Bindings, page: &Document, game: &T) {
        let (mut seen, mut called) = (HashSet::new(), HashSet::new());
        let uses = self.model.uses(page, page.tree().root());
        let edited: HashSet<String> = uses
            .iter()
            .filter(|u| u.what == Used::Edited)
            .map(|u| u.name.clone())
            .collect();
        for u in uses {
            let place = if u.place.is_empty() {
                String::new()
            } else {
                format!("{}: ", u.place)
            };
            if let Used::Function(given) | Used::Handler(given) = u.what {
                let handler = matches!(u.what, Used::Handler(_));
                if called.insert((u.name.clone(), handler))
                    && let Err(wrong) = self.call(&u.name, given, handler)
                {
                    self.problems.push(format!("{place}`{}()`: {wrong}", u.name));
                }
                continue;
            }
            if !seen.insert(u.name.clone()) {
                continue;
            }
            match place_of(game, &u.name) {
                Ok(at) => {
                    let mut data = value(game, at, None).unwrap_or_default();
                    number_rows(&mut data);
                    let var = if edited.contains(&u.name) {
                        let var = binds.var(Written(data));
                        self.model.value(&u.name, &var);
                        Held::Written(var)
                    } else {
                        let var = binds.var(data);
                        self.model.data(&u.name, &var);
                        Held::Read(var)
                    };
                    let given = var.version();
                    self.shown.push(Shown {
                        at,
                        var,
                        given,
                        typed: None,
                    });
                }
                Err(wrong) => {
                    self.problems.push(format!("{place}`{}`: {wrong}", u.name));
                    // Nothing's shown there, and it's said once.
                    self.model.data(&u.name, &binds.var(Data::Null));
                }
            }
        }
    }

    fn call(&mut self, name: &str, given: usize, handler: bool) -> Result<(), String> {
        let nothing = |model: &Model| {
            // Said once, here.
            if handler {
                model.handler_with(name, None, |_| Ok(()));
            } else {
                model.function_with(name, None, |_| Ok(Value::from("")));
            }
        };
        let found = T::calls().iter().enumerate().find(|(_, c)| same(c.name, name));
        let Some((i, call)) = found else {
            nothing(&self.model);
            let known = T::calls().iter().map(|c| c.name);
            let snake = snake(name);
            return Err(match closest(name, known) {
                Some(close) => format!("{} has no method `{snake}`. Did you mean `{close}`?", T::NAME),
                None => {
                    let letters = (0..given).map(|i| format!("{}: i32", (b'a' + i as u8 % 26) as char));
                    let mut takes: Vec<String> = letters.collect();
                    if handler {
                        takes.insert(0, "&mut self".into());
                    }
                    let gives = if handler { "" } else { " -> String" };
                    format!(
                        "{} has no method `{snake}`. In an `impl` with `#[calls]`, it would be: fn {snake}({}){gives}",
                        T::NAME,
                        takes.join(", ")
                    )
                }
            });
        };
        let wrong = match &call.run {
            _ if call.takes != given => format!("it's given {given} here, and `{}` takes {}", call.written, call.takes),
            CallRun::Handler(_) if handler => {
                let calls = self.calls.clone();
                self.model.handler_with(name, Some(given), move |args| {
                    calls.borrow_mut().push((i, args.to_vec()));
                    Ok(())
                });
                return Ok(());
            }
            &CallRun::Function(f) if !handler => {
                self.model.function_with(name, Some(given), f);
                return Ok(());
            }
            CallRun::Value(_) if !handler => format!("`{}` is a value: write `{name}`, with no `()`", call.written),
            CallRun::Handler(_) => format!(
                "`{}` takes `self`, and what's shown goes by its arguments alone. Give it what it needs",
                call.written
            ),
            _ => format!("`{}` doesn't take `&mut self`, so it can't do anything", call.written),
        };
        nothing(&self.model);
        Err(wrong)
    }
}

/// Where the struct has `name`, or what's wrong.
fn place_of<T: Game>(game: &T, name: &str) -> Result<At, String> {
    let fields = game.fields();
    if let Some(i) = fields.iter().position(|f| same(f, name)) {
        return match game.field(i) {
            Some(_) => Ok(At::Field(i)),
            None => Err(format!(
                "the type of {}'s `{}` isn't one a page can read: `#[derive(Bind)]` makes a struct or an enum one",
                T::NAME,
                fields[i]
            )),
        };
    }
    let values = |c: &Call<T>| matches!(c.run, CallRun::Value(_));
    if let Some(i) = T::calls().iter().position(|c| values(c) && same(c.name, name)) {
        return match value(game, At::Call(i), None) {
            Some(_) => Ok(At::Call(i)),
            None => Err(format!("`{}` returns what a page can't read", T::calls()[i].written)),
        };
    }
    let known = fields
        .iter()
        .copied()
        .chain(T::calls().iter().filter(|c| values(c)).map(|c| c.name));
    let snake = snake(name);
    Err(match closest(name, known) {
        Some(close) => format!("{} has no `{snake}`. Did you mean `{close}`?", T::NAME),
        None => format!("{} has no `{snake}`. It would be a field: {snake}: i32", T::NAME),
    })
}

/// What's at `at` now, if it isn't what `had` is.
fn value<T: Game>(game: &T, at: At, had: Option<&Held>) -> Option<Data> {
    match at {
        At::Field(i) => {
            let field = game.field(i)?;
            (!had.is_some_and(|h| h.with(|d| field.is(d)))).then(|| field.data())
        }
        At::Call(i) => {
            let CallRun::Value(f) = T::calls()[i].run else {
                return None;
            };
            let mut now = f(game)?;
            number_rows(&mut now);
            (!had.is_some_and(|h| h.with(|d| *d == now))).then_some(now)
        }
    }
}

fn bare(name: &str) -> String {
    name.chars()
        .filter(|&c| c != '_')
        .flat_map(char::to_lowercase)
        .collect()
}

/// Whether two names are one, however they're written: `max_health` and `maxHealth`.
fn same(a: &str, b: &str) -> bool {
    a == b || bare(a) == bare(b)
}

/// A name as Rust has it: `maxHealth` is `max_health`.
fn snake(name: &str) -> String {
    let mut out = String::new();
    for c in name.chars() {
        if c.is_uppercase() && !out.is_empty() && !out.ends_with('_') {
            out.push('_');
        }
        out.extend(c.to_lowercase());
    }
    out
}

/// The one of `known` that a slip of the keyboard would make `name`.
fn closest<'a>(name: &str, known: impl Iterator<Item = &'a str>) -> Option<&'a str> {
    let known: Vec<(String, &str)> = known.map(|k| (bare(k), k)).collect();
    let name = bare(name);
    let close = crate::dom::diag::suggest(&name, known.iter().map(|(k, _)| k.as_str()))?.to_owned();
    known.iter().find(|(k, _)| *k == close).map(|&(_, k)| k)
}

/// What a call was given for an argument it doesn't take.
#[doc(hidden)]
pub fn wrong(given: Option<&Data>, takes: &str) -> String {
    let given: &dyn Display = match given {
        None | Some(Data::Null) => &"nothing",
        Some(Data::Map(_)) => &"a record",
        Some(Data::List(_)) => &"a list",
        Some(d) => return format!("was given {:?}, and takes a `{takes}`", d.shown()),
    };
    format!("was given {given}, and takes a `{takes}`")
}

#[cfg(test)]
mod tests;
