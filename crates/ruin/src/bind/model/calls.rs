//! Functions and handlers of the app's own, which markup calls by name: `{{money(gold)}}` and
//! `on:activated="{{buy(item.id)}}"`.

use std::cell::RefCell;
use std::collections::HashMap;
use std::fmt::Display;
use std::rc::Rc;

use super::expr::{Expr, Names, Place};
use super::pressed::Pressed;
use super::{BindError, Data, Env, Model, Origin, Part, Shared, ToValue, Value, path};
use crate::Change;
use crate::bind::{AnyGame, Runtime, Var};
use crate::document::{Document, NodeId};

/// What a function markup calls takes as an argument: a [`ToValue`] type, made from what the expression gives, or
/// [`Data`], which is given lists and records whole.
pub trait Argument: Sized {
    /// `None` when `value` can't be one.
    fn from_data(value: &Data) -> Option<Self>;
}

impl<T: ToValue> Argument for T {
    fn from_data(value: &Data) -> Option<T> {
        T::from_value(&value.shown())
    }
}

impl Argument for Data {
    fn from_data(value: &Data) -> Option<Data> {
        Some(value.clone())
    }
}

/// What a function markup calls returns: a [`ToValue`] type, or a `Result` of one, whose error is a problem of the
/// page's ([`Model::take_problems`]).
pub trait Answer {
    fn answer(self) -> Result<Value, String>;
}

impl<T: ToValue> Answer for T {
    fn answer(self) -> Result<Value, String> {
        Ok(self.to_value())
    }
}

impl<T: ToValue, E: Display> Answer for Result<T, E> {
    fn answer(self) -> Result<Value, String> {
        self.map(|v| v.to_value()).map_err(|e| e.to_string())
    }
}

/// What a handler markup names returns: nothing, or a `Result` whose error is a problem of the page's
/// ([`Model::take_problems`]).
pub trait Outcome {
    fn outcome(self) -> Result<(), String>;
}

impl Outcome for () {
    fn outcome(self) -> Result<(), String> {
        Ok(())
    }
}

impl<E: Display> Outcome for Result<(), E> {
    fn outcome(self) -> Result<(), String> {
        self.map_err(|e| e.to_string())
    }
}

/// A closure or function markup can call, `A` its arguments' types: up to six [`Argument`]s, returning an
/// [`Answer`].
pub trait Function<A>: 'static {
    /// How many arguments it takes.
    const TAKES: usize;
    fn call(&self, args: &[Data]) -> Result<Value, String>;
}

/// A closure or function an element's `on:EVENT` can name, `A` its arguments' types: up to six [`Argument`]s,
/// returning an [`Outcome`].
pub trait Handler<A>: 'static {
    /// How many arguments it takes.
    const TAKES: usize;
    fn handle(&self, args: &[Data]) -> Result<(), String>;
}

macro_rules! callable {
    ($takes:literal; $($arg:ident $i:tt),*) => {
        impl<Fun, Out, $($arg,)*> Function<($($arg,)*)> for Fun
        where
            Fun: Fn($($arg),*) -> Out + 'static,
            Out: Answer,
            $($arg: Argument,)*
        {
            const TAKES: usize = $takes;

            fn call(&self, args: &[Data]) -> Result<Value, String> {
                _ = args;
                self($(argument::<$arg>(args, $i)?),*).answer()
            }
        }

        impl<Fun, Out, $($arg,)*> Handler<($($arg,)*)> for Fun
        where
            Fun: Fn($($arg),*) -> Out + 'static,
            Out: Outcome,
            $($arg: Argument,)*
        {
            const TAKES: usize = $takes;

            fn handle(&self, args: &[Data]) -> Result<(), String> {
                _ = args;
                self($(argument::<$arg>(args, $i)?),*).outcome()
            }
        }
    };
}

callable!(0;);
callable!(1; A 0);
callable!(2; A 0, B 1);
callable!(3; A 0, B 1, C 2);
callable!(4; A 0, B 1, C 2, D 3);
callable!(5; A 0, B 1, C 2, D 3, E 4);
callable!(6; A 0, B 1, C 2, D 3, E 4, F 5);

/// Argument `i` as a `T`.
fn argument<T: Argument>(args: &[Data], i: usize) -> Result<T, String> {
    let given = args.get(i).unwrap_or(&Data::Null);
    T::from_data(given).ok_or_else(|| {
        let kind = std::any::type_name::<T>();
        let kind = kind.rsplit("::").next().unwrap_or(kind);
        let given = match given {
            Data::Str(s) => format!("the text `{s}`"),
            Data::Num(n) => n.to_string(),
            Data::Bool(b) => b.to_string(),
            Data::Null => "nothing".into(),
            Data::List(_) => "a list".into(),
            Data::Map(_) => "a record".into(),
        };
        format!("argument {} is {given}, which isn't a {kind}", i + 1)
    })
}

type Run<R> = dyn Fn(&[Data], AnyGame<'_>) -> Result<R, String>;

/// A function or a handler as the model has it.
pub(super) struct Named<R> {
    /// What's run, by how many arguments it takes, `None` for any number: more than one when a language's method has
    /// optional arguments, or two of its methods have the name.
    runs: Vec<(Option<usize>, Rc<Run<R>>)>,
    /// Written when it answers differently: it's another function now, or the app says so.
    changed: Var<u64>,
}

impl<R> Named<R> {
    /// What runs when `name`, this, is given so many arguments, or what's wrong with that.
    fn find(&self, name: &str, given: usize) -> Result<&Rc<Run<R>>, String> {
        let of = |takes| self.runs.iter().find(|(t, _)| *t == takes);
        if let Some((_, run)) = of(Some(given)).or_else(|| of(None)) {
            return Ok(run);
        }
        let mut takes: Vec<usize> = self.runs.iter().filter_map(|r| r.0).collect();
        takes.sort_unstable();
        let s = if takes == [1] { "" } else { "s" };
        let takes: Vec<String> = takes.iter().map(usize::to_string).collect();
        Err(format!(
            "`{name}` takes {} argument{s}, not {given}",
            takes.join(" or ")
        ))
    }
}

/// What the functions one binding calls last answered, by where each call is written: a call whose arguments are what
/// they were, and which read nothing that changed, isn't made again.
#[derive(Default)]
pub(super) struct Memos(RefCell<Vec<Memo>>);

struct Memo {
    site: u32,
    args: Vec<Data>,
    /// The values the function read, each with its stamp then.
    reads: Vec<(u32, u64)>,
    answer: Value,
}

/// The functions Ruin has, whose names an app's own can't take.
const BUILT_IN: [&str; 5] = ["t", "t_attr", "fixed", "round", "json"];

impl Model {
    /// Names a function for expressions: `{{money(gold)}}`, `{{if can_buy(item.price)}}`. Its arguments are
    /// [`Argument`]s, made from what markup gives it, and it returns a [`ToValue`] type, or a `Result` of one: an error
    /// shows nothing, and is a problem of the page's with its place ([`Model::take_problems`]).
    ///
    /// It works its answer out and changes nothing: it's called while the page is brought up to date, and only when it
    /// has to be. The answer is kept, for each place it's called from and each row of a list, until an argument is
    /// different, a [`Var`] it read changes, or [`Model::function_changed`] says that something else it goes by did.
    ///
    /// ```
    /// use ruin::bind::{Bindings, Model};
    /// use ruin::document::Document;
    ///
    /// let mut doc = Document::from_html("hud.html", "<p>{{money(gold)}}</p>");
    /// let mut binds = Bindings::new();
    /// let (gold, sign) = (binds.var(1200u32), binds.var("g".to_owned()));
    /// let model = Model::new(&binds);
    /// model.value("gold", &gold);
    /// // `sign` is read here, so the page follows it too.
    /// model.function("money", move |gold: u32| format!("{},{:03} {}", gold / 1000, gold % 1000, sign.get()));
    /// let root = doc.tree().root();
    /// assert!(model.bind(&mut binds, &mut doc, root).errors.is_empty());
    /// ```
    ///
    /// `t`, `t_attr`, `fixed`, `round` and `json` stay Ruin's: a function of such a name is never called. A function named
    /// again is the new one from the next flush.
    pub fn function<A>(&self, name: &str, function: impl Function<A>) -> &Model {
        self.function_with(name, takes(&function), move |args| function.call(args))
    }

    /// [`Model::function`] for one whose arguments are known only as the program runs, a script's say: given as
    /// [`Data`], as many as `takes`, or any number for `None`. Lists and records the model has as data
    /// ([`Model::data`]) are given whole, and a list of [`Model::list`] as how many records it has.
    pub fn function_with(
        &self,
        name: &str,
        takes: Option<usize>,
        function: impl Fn(&[Data]) -> Result<Value, String> + 'static,
    ) -> &Model {
        self.name_call(
            &self.shared.functions,
            name,
            takes,
            false,
            Rc::new(move |args: &[Data], _: AnyGame<'_>| function(args)),
        )
    }

    /// [`Model::function_with`] that leaves the functions of that name that take another number of arguments: for a
    /// language whose methods have optional arguments, or share a name.
    #[doc(hidden)]
    pub fn add_function(
        &self,
        name: &str,
        takes: usize,
        function: impl Fn(&[Data]) -> Result<Value, String> + 'static,
    ) -> &Model {
        self.name_call(
            &self.shared.functions,
            name,
            Some(takes),
            true,
            Rc::new(move |args: &[Data], _: AnyGame<'_>| function(args)),
        )
    }

    /// [`Model::add_function`] for one that's asked of the program's struct too. [`Model::function_changed`] says when.
    #[cfg(feature = "derive")]
    pub(in crate::bind) fn function_of(
        &self,
        name: &str,
        takes: usize,
        function: impl Fn(&[Data], AnyGame<'_>) -> Result<Value, String> + 'static,
    ) {
        self.name_call(&self.shared.functions, name, Some(takes), true, Rc::new(function));
    }

    /// Runs what calls function `name` again at the next flush: for one that goes by more than its arguments and the
    /// [`Var`]s it reads.
    pub fn function_changed(&self, name: &str) {
        if let Some(f) = self.shared.functions.borrow().get(name) {
            f.changed.update(|n| *n = n.wrapping_add(1));
        }
    }

    /// Names a handler for events: `<button on:activated="{{buy(item.id)}}">` calls `buy` when the button is
    /// activated. The arguments are worked out then, from what the values are then. It may change anything: set the
    /// model's values, and the page follows at the next flush. An error it returns is a problem of the page's
    /// ([`Model::take_problems`]).
    ///
    /// Handlers run in [`Bindings::take_events`](crate::bind::Bindings::take_events), after what was typed or picked is
    /// written to its values. The event names are [`EVENTS`](crate::document::EVENTS), and an app's own events' names;
    /// a handler hears an event of anything inside its element.
    ///
    /// ```
    /// use ruin::bind::{Bindings, Model};
    /// use ruin::document::Document;
    ///
    /// let mut doc = Document::from_html("hud.html", r#"<button on:activated="{{spend(5)}}">Spend 5</button>"#);
    /// let mut binds = Bindings::new();
    /// let gold = binds.var(20);
    /// let model = Model::new(&binds);
    /// let mine = gold.clone();
    /// model.handler("spend", move |n: i32| mine.update(|gold| *gold -= n));
    /// let root = doc.tree().root();
    /// assert!(model.bind(&mut binds, &mut doc, root).errors.is_empty());
    /// // Each frame, after input: binds.take_events(&doc, doc.events()), then binds.flush(&mut doc).
    /// ```
    pub fn handler<A>(&self, name: &str, handler: impl Handler<A>) -> &Model {
        self.handler_with(name, handles(&handler), move |args| handler.handle(args))
    }

    /// [`Model::handler`] for one whose arguments are known only as the program runs, as [`Model::function_with`] is to
    /// [`Model::function`].
    pub fn handler_with(
        &self,
        name: &str,
        takes: Option<usize>,
        handler: impl Fn(&[Data]) -> Result<(), String> + 'static,
    ) -> &Model {
        self.name_call(
            &self.shared.handlers,
            name,
            takes,
            false,
            Rc::new(move |args: &[Data], _: AnyGame<'_>| handler(args)),
        )
    }

    /// [`Model::add_function`] for a handler.
    #[doc(hidden)]
    pub fn add_handler(
        &self,
        name: &str,
        takes: usize,
        handler: impl Fn(&[Data]) -> Result<(), String> + 'static,
    ) -> &Model {
        self.name_call(
            &self.shared.handlers,
            name,
            Some(takes),
            true,
            Rc::new(move |args: &[Data], _: AnyGame<'_>| handler(args)),
        )
    }

    /// Where the arguments of a handler are from, while it runs, and of a function after [`Model::set_function_origins`].
    #[doc(hidden)]
    pub fn origins(&self) -> super::Origins {
        self.shared.origins.clone()
    }

    /// Whether [`Model::origins`] says where a function's arguments are from too, which costs a little for each call.
    #[doc(hidden)]
    pub fn set_function_origins(&self, on: bool) -> Change {
        Change::when(self.shared.function_origins.replace(on) != on)
    }

    /// Whether a function or handler can have this name: as [`Model::is_name`] has it, and none of Ruin's own
    /// functions'.
    pub fn is_function_name(name: &str) -> bool {
        Model::is_name(name) && !BUILT_IN.contains(&name)
    }

    /// `beside` leaves those that `name` has for other numbers of arguments.
    fn name_call<R>(
        &self,
        all: &RefCell<HashMap<String, Named<R>>>,
        name: &str,
        takes: Option<usize>,
        beside: bool,
        run: Rc<Run<R>>,
    ) -> &Model {
        self.shared.told.borrow_mut().clear();
        let old = {
            let mut all = all.borrow_mut();
            let old = all.get(name).map(|f| f.changed.clone());
            let named = all.entry(name.to_owned()).or_insert_with(|| Named {
                runs: Vec::new(),
                changed: self.shared.added.sibling(0),
            });
            named.runs.retain(|(t, _)| beside && *t != takes);
            named.runs.push((takes, run));
            old
        };
        old.as_ref()
            .unwrap_or(&self.shared.added)
            .update(|n| *n = n.wrapping_add(1));
        self
    }

    #[cfg(feature = "script")]
    pub(crate) fn has_function(&self, name: &str) -> bool {
        self.shared.functions.borrow().contains_key(name)
    }

    #[cfg(feature = "script")]
    pub(crate) fn has_handler(&self, name: &str) -> bool {
        self.shared.handlers.borrow().contains_key(name)
    }

    /// Takes function `name` away: what called it runs again, and finds it gone.
    #[cfg(feature = "script")]
    pub(crate) fn remove_function(&self, name: &str) {
        let gone = self.shared.functions.borrow_mut().remove(name);
        if let Some(f) = gone {
            self.shared.told.borrow_mut().clear();
            f.changed.update(|_| ());
        }
    }

    /// Takes handler `name` away.
    #[cfg(feature = "script")]
    pub(crate) fn remove_handler(&self, name: &str) {
        self.shared.handlers.borrow_mut().remove(name);
        self.shared.told.borrow_mut().clear();
    }
}

fn takes<A, F: Function<A>>(_: &F) -> Option<usize> {
    Some(F::TAKES)
}

fn handles<A, F: Handler<A>>(_: &F) -> Option<usize> {
    Some(F::TAKES)
}

impl Shared {
    fn runtime(&self) -> &Runtime {
        self.added.runtime()
    }

    /// What's wrong with markup calling function `name` with `given` arguments.
    pub(super) fn check_function(&self, name: &str, given: usize) -> Result<(), String> {
        match self.functions.borrow().get(name) {
            Some(f) => f.find(name, given).map(|_| ()),
            None if self.late.get() => Ok(()),
            None => Err(format!(
                "there's no function `{name}`: name it with `Model::function` ({} are Ruin's own)",
                BUILT_IN.join(", ")
            )),
        }
    }

    /// The same for handler `name`.
    pub(super) fn check_handler(&self, name: &str, given: usize) -> Result<(), String> {
        match self.handlers.borrow().get(name) {
            Some(f) => f.find(name, given).map(|_| ()),
            None if self.late.get() => Ok(()),
            None => Err(format!("there's no handler `{name}`: name it with `Model::handler`")),
        }
    }

    /// What function `name` answers `args`: what it did last time from this call, if it would again.
    pub(super) fn call(&self, name: &str, site: u32, args: Vec<Data>, from: &[Expr], env: &Env<'_>) -> Value {
        let (node, memos) = (env.node, env.memos);
        let nothing = || Value::from("");
        let functions = self.functions.borrow();
        let function = functions
            .get(name)
            .map(|f| (f.changed.clone(), f.find(name, args.len()).cloned()));
        drop(functions);
        let Some((changed, run)) = function else {
            self.added.with(|_| ());
            self.problem(
                node,
                format!("nothing has given the page a function named `{name}` yet"),
            );
            return nothing();
        };
        let run = match run {
            Ok(run) => run,
            Err(message) => {
                changed.with(|_| ());
                self.problem(node, message);
                return nothing();
            }
        };
        let rt = self.runtime();
        {
            let memos = memos.0.borrow();
            if let Some(m) = memos.iter().find(|m| m.site == site)
                && m.args == args
                && rt.read_again(&m.reads)
            {
                return m.answer.clone();
            }
        }
        if self.function_origins.get() {
            self.origins.replace(origins(from, |depth| {
                env.row(depth).map(|i| (&i.scope.list, i.index, None))
            }));
        }
        let (answer, reads) = rt.capture(|| {
            changed.with(|_| ());
            run(&args, env.game)
        });
        if self.function_origins.get() {
            self.origins.borrow_mut().clear();
        }
        let answer = answer.unwrap_or_else(|message| {
            self.problem(node, format!("`{name}` failed: {message}"));
            nothing()
        });
        let mut memos = memos.0.borrow_mut();
        memos.retain(|m| m.site != site);
        memos.push(Memo {
            site,
            args,
            reads,
            answer: answer.clone(),
        });
        answer
    }

    /// Runs handler `name`, which an event at `node` calls.
    pub(super) fn handle(&self, doc: &Document, name: &str, args: &[Data], node: NodeId) {
        let handler = self
            .handlers
            .borrow()
            .get(name)
            .map(|h| h.find(name, args.len()).cloned());
        let done = match handler {
            None => Err(format!("nothing has given the page a handler named `{name}`")),
            Some(Err(wrong)) => Err(wrong),
            Some(Ok(run)) => run(args, None).map_err(|m| format!("`{name}` failed: {m}")),
        };
        if let Err(message) = done {
            // Told each time: the user just asked for it.
            let mut problems = self.problems.borrow_mut();
            if problems.len() < super::PROBLEMS {
                problems.push(BindError::at(doc, node, message));
            }
        }
        // The arguments' own.
        self.keep_problems(doc);
    }
}

/// One thing an element's `on:EVENT` does.
pub(super) struct Calls {
    pub event: Rc<str>,
    pub does: Does,
    /// What a handler is given, or the one new value.
    pub args: Vec<Expr>,
}

pub(super) enum Does {
    Call(Rc<str>),
    /// Gives a component's own value another: see [`Place::Own`].
    Set(u32, u32),
}

/// Does all that an event does, in order, for the element `env` is at. `rows` are the lists' rows that's in.
pub(super) fn run(steps: &[Rc<Calls>], doc: &Document, env: &Env<'_>, rows: &[InRow<'_>]) {
    let Some((first, rest)) = steps.split_first() else {
        return;
    };
    // A step may change the list, and the rest are still about the record that was there.
    let pressed = Pressed::new(rest, env);
    first.run(doc, env, env, rows);
    rest.iter().for_each(|c| c.run(doc, env, &pressed, rows));
}

impl Calls {
    /// Does it, with the values of `names`.
    fn run(&self, doc: &Document, env: &Env<'_>, names: &dyn Names, rows: &[InRow<'_>]) {
        let mut args = self.arguments(names);
        match &self.does {
            Does::Call(handler) => {
                env.shared.origins.replace(self.origins(rows));
                env.shared.handle(doc, handler, &args, env.node);
                env.shared.origins.borrow_mut().clear();
            }
            Does::Set(id, at) => {
                if let Some(var) = env.own(*id, *at) {
                    var.set(args.pop().unwrap_or_default());
                }
                env.shared.keep_problems(doc);
            }
        }
    }

    /// The arguments, as `names` has their values now.
    fn arguments(&self, names: &dyn Names) -> Vec<Data> {
        self.args.iter().map(|a| super::expr::argument(a, names)).collect()
    }

    /// Where each argument is from, in the list and the row that the call is in.
    fn origins(&self, rows: &[InRow<'_>]) -> Vec<Option<Origin>> {
        origins(&self.args, |depth| rows.iter().rev().nth(depth).copied())
    }
}

/// A list's name, the row as drawn and its key expression.
pub(super) type InRow<'a> = (&'a Rc<str>, usize, Option<&'a Expr>);

/// Each argument can come from a different enclosing loop.
fn origins<'a>(args: &[Expr], row_at: impl Fn(usize) -> Option<InRow<'a>>) -> Vec<Option<Origin>> {
    let origin = |a: &Expr| {
        let Expr::Name(name, field) = a else { return None };
        let field = field.as_deref();
        let (depth, part) = match (name.place.get(), field) {
            (Place::Index(depth), _) => (depth, Part::Row),
            (Place::Item(depth), None) => (depth, Part::Item),
            (Place::Item(depth), Some(f)) => (depth, Part::Field(f.into())),
            (Place::Nowhere | Place::Own(..), _) => return None,
            (Place::Model(_) | Place::Optional(_), f) => {
                let (first, rest) = path::split(f.unwrap_or_default());
                let (row, part) = match first.parse() {
                    Ok(row) => (row, rest.map_or(Part::Item, |f| Part::Field(f.into()))),
                    Err(_) => (0, Part::Value(f.unwrap_or_default().into())),
                };
                return Some(Origin {
                    name: (**name).into(),
                    row,
                    part,
                    key: Vec::new(),
                });
            }
        };
        let (list, row, key) = row_at(depth)?;
        Some(Origin {
            name: list.clone(),
            row,
            part,
            key: key.map(item_fields).unwrap_or_default(),
        })
    };
    args.iter().map(origin).collect()
}

/// The fields of the list's item that an expression reads: `id` for `item.id`, and an empty one for `item`.
pub(super) fn item_fields(e: &Expr) -> Vec<Rc<str>> {
    let mut fields = Vec::new();
    super::expr::walk(e, &mut |e| {
        if let Expr::Name(name, field) = e
            && name.place.get() == Place::Item(0)
        {
            fields.push(field.as_deref().unwrap_or_default().into());
        }
    });
    fields
}
