//! A page whose values and handlers are a struct of the program's own, by name: [`Bind`] and [`PageOf`].

use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::rc::Rc;

use super::{Bindings, Data, Document, Edit, Model, Origin, Part, Used, Value, Var, closest, find_row, same};
use crate::bind::model::path::spelled;
use crate::document::EventCursor;

mod given;
mod lists;
pub use given::{Given, Gives, Own, wrong};
use lists::{own_at, take_at};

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

    /// A clone of it, as its own type, for a method that takes one: of a derived type that has `Clone`.
    #[doc(hidden)]
    fn own(&self) -> Own {
        None
    }

    /// A list's row `i`, or what's at `path` in it, as [`Bind::own`] has it.
    #[doc(hidden)]
    fn own_row(&self, i: usize, path: &str) -> Own {
        _ = (i, path);
        None
    }

    /// Has what's at `path` in a list's row `i` become what a control holds, or returns false, where it can't.
    #[doc(hidden)]
    fn take_row(&mut self, i: usize, path: &str, value: &Value) -> bool {
        _ = (i, path, value);
        false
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

/// Where a method's answer goes.
type Show<'a> = &'a mut dyn FnMut(&dyn Bind);

#[doc(hidden)]
pub enum CallRun<T: 'static> {
    /// `fn total(&self) -> i32`: a value, which it gives to what it's given, if a page can read it.
    Value(fn(&T, Show<'_>)),
    /// `fn money(gold: i32) -> String`: a function.
    Function(fn(&[Data]) -> Result<Value, String>),
    /// `fn can_buy(&self, price: i32) -> bool`: a function that goes by the struct too, or a handler, as the page says.
    Asked(
        fn(&T, &[Data]) -> Result<Value, String>,
        fn(&mut T, &[Given]) -> Result<(), String>,
    ),
    /// `fn buy(&mut self, i: usize)`: a handler.
    Handler(fn(&mut T, &[Given]) -> Result<(), String>),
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
    fn fields(&self) -> &'static [&'static str] {
        self.as_ref().map_or(&[], T::fields)
    }
    fn field(&self, i: usize) -> Option<&dyn Bind> {
        self.as_ref()?.field(i)
    }
    fn field_mut(&mut self, i: usize) -> Option<&mut dyn Bind> {
        self.as_mut()?.field_mut(i)
    }
    fn own(&self) -> Own {
        self.as_ref()?.own()
    }
    fn own_row(&self, i: usize, path: &str) -> Own {
        self.as_ref()?.own_row(i, path)
    }
    fn take_row(&mut self, i: usize, path: &str, value: &Value) -> bool {
        self.as_mut().is_some_and(|v| v.take_row(i, path, value))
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

macro_rules! pointers {
    ($($p:ty),*) => {$(
        impl<T: Bind> Bind for $p {
            fn data(&self) -> Data {
                (**self).data()
            }
            fn is(&self, data: &Data) -> bool {
                (**self).is(data)
            }
            fn fields(&self) -> &'static [&'static str] {
                (**self).fields()
            }
            fn field(&self, i: usize) -> Option<&dyn Bind> {
                (**self).field(i)
            }
            fn own(&self) -> Own {
                (**self).own()
            }
            fn own_row(&self, i: usize, path: &str) -> Own {
                (**self).own_row(i, path)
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
    fn fields(&self) -> &'static [&'static str] {
        (**self).fields()
    }
    fn field(&self, i: usize) -> Option<&dyn Bind> {
        (**self).field(i)
    }
    fn field_mut(&mut self, i: usize) -> Option<&mut dyn Bind> {
        (**self).field_mut(i)
    }
    fn own(&self) -> Own {
        (**self).own()
    }
    fn own_row(&self, i: usize, path: &str) -> Own {
        (**self).own_row(i, path)
    }
    fn take_row(&mut self, i: usize, path: &str, value: &Value) -> bool {
        (**self).take_row(i, path, value)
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

    impl<T: Clone + 'static> Of<&T> {
        pub fn cloned(self) -> Own {
            Some(Box::new(self.0.clone()))
        }
    }
    pub trait NotCloned: Sized {
        fn cloned(self) -> Own {
            None
        }
    }
    impl<T> NotCloned for Of<&T> {}

    impl<T: super::super::Argument> Type<T> {
        /// An argument, from what the page gives.
        pub fn argument<G: Gives>(self, given: Option<&G>) -> Option<T> {
            let data = given.map_or(&Data::Null, Gives::data);
            // What's shown of a record is that there is one, and no number or text is that.
            let whole = matches!(data, Data::Map(_)) && std::any::type_name::<T>() != std::any::type_name::<Data>();
            if whole { None } else { T::from_data(data) }
        }
    }
    pub trait NotArgument<T>: Sized {
        /// One of the program's own types: the item that the page's row shows.
        fn argument<G: Gives>(self, given: Option<&G>) -> Option<T>
        where
            T: 'static,
        {
            given?.own()?.downcast().ok().map(|own| *own)
        }
    }
    impl<T> NotArgument<T> for Type<T> {}

    /// The type of an argument that's borrowed, `&Item`.
    pub struct Borrowed<T: ?Sized>(pub std::marker::PhantomData<T>);

    impl<T: 'static> Borrowed<T> {
        pub fn argument<G: Gives>(self, given: Option<&G>) -> Option<Box<T>> {
            given?.own()?.downcast().ok()
        }
    }
    pub trait NotSized<T: ?Sized>: Sized {
        fn argument<G: Gives>(self, _: Option<&G>) -> Option<Box<T>> {
            None
        }
    }
    impl<T: ?Sized> NotSized<T> for Borrowed<T> {}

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
    name: String,
    at: At,
    var: Held,
    /// The value's version as the program last had it: another one is what someone typed.
    given: u64,
    /// After someone typed: what the program made of it. Until that's something else, the page keeps what they wrote, so
    /// `1.50` stays that, and half of a number too.
    typed: Option<Data>,
}

/// A handler an event named, by its number, what it was given, and which rows that's from.
type Called = (usize, Vec<Data>, Vec<Option<Origin>>);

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
///     fn buy(&mut self, row: usize) {
///         self.gold -= self.items.remove(row).price;
///     }
/// }
///
/// let mut page = Document::from_html("shop.html", r#"
///     <h1>{{gold}} gold</h1>
///     {{for item, row in items}}<div>{{item.name}} <button on:activated="{{buy(row)}}">Buy</button></div>{{/for}}"#);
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
/// - What someone types into a field that shows a value (`value="{{name}}"`) is set on it.
/// - `fn total(&self) -> i32` is a value too, `{{total}}`; `fn can_buy(&self, price: i32) -> bool` is a function,
///   `{{if can_buy(item.price)}}`, which is asked again at each flush, as it goes by the struct; one without `self`,
///   `fn money(gold: i32) -> String`, is asked again only when an argument differs; and a method with `&mut self` is a
///   handler.
/// - `buy(item)` gives a handler the item itself: a number or a text as it is, and a struct as a clone, for a method that
///   takes an `Item` or an `&Item` (derive `Clone` for it). To change or remove the program's own, name its row,
///   `{{for item, row in items}}`: `buy(row)` gives a `usize`. It's what was pressed that a handler gets, though the
///   list has changed since the page was drawn: the row it's in now. A handler isn't called for one that's gone.
/// - A `BTreeMap` or a `HashMap` is a list of its entries, `{{for entry in prices}}`, in the order of their keys:
///   `{{entry.key}}` and `{{entry.value}}`, or `{{entry.value.price}}` when they're structs. `buy(entry.key)` gives the key.
/// - What the page names that the struct doesn't have is a problem ([`take_problems`](PageOf::take_problems)), with its
///   place in the page and what to write. The rest of the page works.
pub struct PageOf<T: Game> {
    binds: Bindings,
    model: Model,
    shown: Vec<Shown>,
    calls: Rc<RefCell<Vec<Called>>>,
    /// The functions that go by the struct.
    asked: Vec<String>,
    problems: Vec<String>,
    /// The events taken so far.
    read: EventCursor,
    _of: std::marker::PhantomData<fn(&mut T)>,
}

/// Where what was at `path` in the page's `drawn` is in the program's `now`, which may have changed since: its lists' rows
/// can be elsewhere. `None` when one is gone.
fn path_now(mut drawn: &Data, mut now: &Data, path: &str, keys: &[Vec<Rc<str>>]) -> Option<String> {
    let (mut found, mut keys) = (Vec::new(), keys.iter());
    for step in path.split('.') {
        let at = match (drawn, now, step.parse()) {
            (Data::List(was), Data::List(is), Ok(row)) => {
                let key = keys.next().map_or(&[][..], Vec::as_slice);
                find_row(was, is, row, key)?.to_string()
            }
            _ => step.to_owned(),
        };
        drawn = drawn.at(step).unwrap_or(&Data::Null);
        now = now.at(&at).unwrap_or(&Data::Null);
        found.push(at);
    }
    Some(found.join("."))
}

impl<T: Game> PageOf<T> {
    /// Binds `page` to `game`. What's wrong is in [`take_problems`](PageOf::take_problems).
    pub fn new(page: &mut Document, game: &T) -> PageOf<T> {
        let mut binds = Bindings::new();
        let mut this = PageOf {
            model: Model::new(&binds),
            shown: Vec::new(),
            calls: Rc::default(),
            asked: Vec::new(),
            problems: Vec::new(),
            read: EventCursor::default(),
            _of: std::marker::PhantomData,
            binds: Bindings::new(),
        };
        let root = page.tree().root();
        this.find(&binds, page, game);
        this.model.read_edits();
        let bound = this.model.bind_of(&mut binds, page, root, Some(game));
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
        // Of what the program has changed since it was drawn, what was drawn: a control is one of that.
        let changed = |s: &Shown| match (&s.var, s.at) {
            (Held::Read(data), At::Field(i)) if !data.with(|d| game.field(i).is_some_and(|f| f.is(d))) => {
                Some(data.peek())
            }
            _ => None,
        };
        let drawn: Vec<Option<Data>> = self.shown.iter().map(changed).collect();
        self.binds.take_events_of(page, events, Some(&*game));
        let edits = self.model.read_edits();
        let mut gave = false;
        for (s, drawn) in self.shown.iter_mut().zip(drawn) {
            if s.var.version() == s.given {
                continue;
            }
            s.given = s.var.version();
            gave = true;
            let At::Field(i) = s.at else { continue };
            if let Held::Read(data) = &s.var {
                // Only commit the specific fields touched by controls. The
                // game can have changed a sibling since the last frame.
                for Edit { name, path, keys } in &edits {
                    let Some(path) = path.as_deref().filter(|_| name == &s.name) else {
                        continue;
                    };
                    let Some(value) = data.with(|d| d.at(path).map(Data::shown)) else {
                        continue;
                    };
                    let at = match (&drawn, game.field(i)) {
                        (Some(drawn), Some(now)) => path_now(drawn, &now.data(), path, keys),
                        _ => Some(path.to_owned()),
                    };
                    // What was typed in may be gone by now, and then there's nothing to do to it.
                    let Some(at) = at else { continue };
                    if !game.field_mut(i).is_some_and(|f| take_at(f, &at, &value)) {
                        self.problems
                            .push(format!("cannot write `{}`", spelled(name, Some(path))));
                    }
                }
                continue;
            }
            let typed = s.var.with(Data::shown);
            if let Some(field) = game.field_mut(i) {
                // Half of a number, say, isn't one: the program keeps what it had.
                field.take(&typed);
                s.typed = Some(field.data());
            }
        }
        // A handler can't make more of them: nothing's typed while it runs.
        for (i, args, origins) in std::mem::take(&mut *self.calls.borrow_mut()) {
            let mut origins = origins.into_iter();
            let given = args.into_iter().map(|a| self.given(a, origins.next().flatten(), game));
            // What was pressed may be gone by now, and then there's nothing to do to it.
            let Some(args) = given.collect::<Option<Vec<Given>>>() else {
                continue;
            };
            gave = true;
            let call = &T::calls()[i];
            if let CallRun::Handler(run) | CallRun::Asked(_, run) = call.run
                && let Err(e) = run(game, &args)
            {
                self.problems.push(format!("`{}()`: {e}", call.name));
            }
        }
        gave
    }

    /// What a handler is given for an argument, or `None` when it's an item, or the row of one, that its list no longer
    /// has. The program may have changed the list since the page was drawn, and what was pressed is what was drawn.
    fn given(&self, data: Data, from: Option<Origin>, game: &T) -> Option<Given> {
        let as_drawn = |data| Some(Given { data, own: None });
        let shown = from.and_then(|f| Some((self.shown.iter().find(|s| s.name == *f.name)?, f)));
        let Some((shown, Origin { row, part, key, .. })) = shown else {
            return as_drawn(data);
        };
        let path = match &part {
            Part::Row => None,
            // A plain value is itself, wherever it came from.
            _ if !matches!(data, Data::Map(_)) => return as_drawn(data),
            Part::Item => Some(""),
            Part::Field(path) | Part::Value(path) => Some(&**path),
        };
        let mut now = value(game, shown.at, None)?;
        let row = if let Part::Value(_) = part {
            None
        } else {
            let Data::List(mut rows) = now else { return None };
            let row = shown.var.with(|drawn| match drawn {
                Data::List(drawn) => find_row(drawn, &rows, row, &key),
                _ => None,
            })?;
            now = rows.swap_remove(row);
            Some(row)
        };
        let Some(path) = path else {
            return as_drawn(Data::Num(row? as f64));
        };
        let mut own = None;
        let mut find = |of: &dyn Bind| {
            own = match row {
                Some(row) => of.own_row(row, path),
                None => own_at(of, path),
            }
        };
        match shown.at {
            At::Field(i) => find(game.field(i)?),
            At::Call(i) => answer(game, i, &mut find),
        }
        let data = if path.is_empty() { now } else { now.at(path)?.clone() };
        let own = Some(Cell::new(own));
        Some(Given { data, own })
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
            if let Some(data) = now {
                s.var.set(data);
                s.given = s.var.version();
            }
        }
        for name in &self.asked {
            self.model.function_changed(name);
        }
        self.binds.flush_of(page, Some(game));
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
                if called.insert((u.name.clone(), handler, given))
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
                    let data = value(game, at, None).unwrap_or_default();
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
                        name: u.name.clone(),
                        at,
                        var,
                        given,
                        typed: None,
                    });
                }
                Err(_) if self.model.is_optional(&u.name) => {}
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
                model.add_handler(name, given, |_| Ok(()));
            } else {
                model.add_function(name, given, |_| Ok(Value::from("")));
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
            CallRun::Handler(_) | CallRun::Asked(..) if handler => {
                let (calls, origins) = (self.calls.clone(), self.model.origins());
                self.model.add_handler(name, given, move |args| {
                    calls.borrow_mut().push((i, args.to_vec(), origins.borrow().clone()));
                    Ok(())
                });
                return Ok(());
            }
            &CallRun::Function(f) if !handler => {
                self.model.add_function(name, given, f);
                return Ok(());
            }
            &CallRun::Asked(f, _) => {
                self.asked.push(name.to_owned());
                self.model.function_of(name, given, move |args, game| {
                    // It's asked only while the page is bound, flushed or given events, which are told the struct.
                    let game = game.and_then(|g| g.downcast_ref()).ok_or("there's no struct to ask")?;
                    f(game, args)
                });
                return Ok(());
            }
            CallRun::Value(_) if !handler => format!("`{}` is a value: write `{name}`, with no `()`", call.written),
            CallRun::Handler(_) => format!(
                "`{}` is a handler: one that says what's shown takes `&self`, and returns it",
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
            let mut now = None;
            answer(game, i, &mut |v| now = Some(v.data()));
            let now = now?;
            (!had.is_some_and(|h| h.with(|d| *d == now))).then_some(now)
        }
    }
}

/// Gives `to` what the method that's call `i`, a value, answers, if a page can read it.
fn answer<T: Game>(game: &T, i: usize, to: &mut dyn FnMut(&dyn Bind)) {
    if let CallRun::Value(f) = T::calls()[i].run {
        f(game, to);
    }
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

#[cfg(test)]
mod tests;
