//! `RuinView`'s values for the page's markup, `{{gold}}` and `data-for="item in shop"`, set by name, and the game's
//! functions it calls: `{{money(gold)}}` and `data-on-activated="buy(item.id)"`.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use godot::builtin::VariantType;
use godot::prelude::*;
use ruin::bind::{BindError, Binding, Bindings, Data, Model, Origin, Part, Record as _, Use, Used, Var};
use ruin::{Document, Event, EventCursor};

use crate::view::RuinView;

#[godot_api(secondary)]
impl RuinView {
    /// Gives the page's markup a value: `{{gold}}` shows it, `data-if="gold &gt; 0"` tests it, and a field with
    /// `data-value="gold"` edits it. An Array of Dictionaries is a list for `data-for="item in shop"`, whose rows show
    /// `{{item.name}}`. It's on the page in the next frame, and the same value again costs next to nothing. Set what
    /// the page needs in `_ready`: a page that was never given a value shows its braces as they're written. The values
    /// stay when another page opens. False when no page can read this `name`: it takes letters, digits and `_`.
    #[func]
    pub fn set_data(&mut self, name: GString, value: Variant) -> bool {
        let name = name.to_string();
        let taken = self.data.set(&name, to_data(&value, 0));
        self.data.own.insert(name);
        taken
    }

    /// The value `set_data` gave this `name`, or what the user made of it since, in a control bound to it. Its numbers
    /// are floats. Null when it has none.
    #[func]
    pub fn get_data(&mut self, name: GString) -> Variant {
        let value = self.data.given.get(&name.to_string());
        value.map_or_else(Variant::nil, |v| v.with(to_variant))
    }

    /// Gives the page's markup a function: `{{money(gold)}}` shows what it returns. Its numbers are floats. It works its
    /// answer out from its arguments and changes nothing, this view included: it's called as the page is drawn, and
    /// again only when an argument is different, or when it's set again. False when no page can call this `name`: it
    /// takes letters, digits and `_`, and `t`, `t_attr`, `fixed` and `round` are Ruin's own.
    #[func]
    pub fn set_function(&mut self, name: GString, function: Callable) -> bool {
        let name = name.to_string();
        if !Model::is_function_name(&name) {
            return false;
        }
        let missing = format!("{function} can't be called");
        self.data.named = true;
        self.data.asked.remove(&name);
        self.data.own.insert(call_of(&name));
        self.data.model.function_with(&name, None, move |args| {
            if !function.is_valid() {
                return Err(missing.clone());
            }
            Ok(to_data(&function.callv(&arguments(args)), 0).value())
        });
        true
    }

    /// Gives the page's markup a handler: `data-on-activated="buy(item.name)"` calls it when the element is activated,
    /// `data-on-submitted` when Enter is pressed in it, with the values of its arguments then. Its numbers are floats. It
    /// can do anything, `set_data` included, and is called before the view's signals. False for a `name` that
    /// `set_function` refuses.
    #[func]
    pub fn set_handler(&mut self, name: GString, handler: Callable) -> bool {
        let name = name.to_string();
        if !Model::is_function_name(&name) {
            return false;
        }
        let called = self.data.called.clone();
        self.data.named = true;
        self.data.own.insert(call_of(&name));
        self.data.model.handler_with(&name, None, move |args| {
            called.borrow_mut().push(Called::Game(handler.clone(), args.to_vec()));
            Ok(())
        });
        true
    }

    /// Finds the page's values in `follower`, a script object of another language that has them under the names markup
    /// uses. It's called with what is wanted and an argument: `uses`, the names the page that opened uses; `frame`, to
    /// `_give` what changed; `typed`, a name and what the user made of it; `call`, a name, the arguments of a function or
    /// a handler that `_give_call` said it has, and where a handler's are from.
    #[func(rename = _follow)]
    fn follow(&mut self, follower: Callable) {
        self.data.follower = Some(follower);
    }

    /// `set_data` for the follower. False when the game gave this name a value itself, which stays.
    #[func(rename = _give)]
    fn give(&mut self, name: GString, value: Variant) -> bool {
        let name = name.to_string();
        !self.data.own.contains(&name) && self.data.set(&name, to_data(&value, 0))
    }

    /// `_give` for a few fields of a list it gave before: a row, a field (empty for the row itself) and a value, for each.
    /// False when the game gave this name a value itself, or it's no such list.
    #[func(rename = _give_fields)]
    fn give_fields(&mut self, name: GString, changed: VarArray) -> bool {
        let name = name.to_string();
        let Some(var) = self.data.given.get(&name).filter(|_| !self.data.own.contains(&name)) else {
            return false;
        };
        let changed: Vec<Variant> = changed.iter_shared().collect();
        var.update(|data| {
            let Data::List(rows) = data else { return false };
            changed.chunks_exact(3).all(|c| {
                let row = usize::try_from(c[0].to::<i64>()).ok().and_then(|i| rows.get_mut(i));
                let (field, value) = (c[1].to::<GString>().to_string(), to_data(&c[2], 0));
                match row {
                    Some(row) if field.is_empty() => *row = value,
                    Some(row) => return row.set(&field, value),
                    None => return false,
                }
                true
            })
        })
    }

    /// Has the next frame print a warning, without the calls that led to it, which are Ruin's own.
    #[func(rename = _warn)]
    fn warn(&mut self, text: GString) {
        self.data.warnings.push(text.to_string());
    }

    /// Says that the follower has the function or the handler `name`. A function that goes by more than its arguments, a
    /// method that reads its object, is `asked_again` each frame.
    #[func(rename = _give_call)]
    fn give_call(&mut self, name: GString, handler: bool, asked_again: bool) {
        let name = name.to_string();
        let Some(follower) = self.data.follower.clone() else {
            return;
        };
        if self.data.own.contains(&call_of(&name)) || !Model::is_function_name(&name) {
            return;
        }
        if handler {
            let (called, named, origins) = (self.data.called.clone(), name.clone(), self.data.model.origins());
            self.data.model.handler_with(&name, None, move |args| {
                let origins = origins.borrow().iter().map(origin).collect();
                called
                    .borrow_mut()
                    .push(Called::Follower(named.clone(), args.to_vec(), origins));
                Ok(())
            });
        } else {
            if asked_again {
                self.data.asked.insert(name.clone());
            }
            let named = name.clone();
            self.data.model.function_with(&name, None, move |args| {
                Ok(to_data(&follower.call(&call(&named, args, &VarArray::new())), 0).value())
            });
        }
    }
}

/// A function or handler's name in `PageData::own`, apart from a value's.
fn call_of(name: &str) -> String {
    format!("{name}()")
}

/// What a follower is called with for its function or handler `name`. `origins` is where a handler's arguments are from.
fn call(name: &str, args: &[Data], origins: &VarArray) -> [Variant; 2] {
    let named = varray![&name.to_variant(), &arguments(args).to_variant(), &origins.to_variant()];
    ["call".to_variant(), named.to_variant()]
}

/// Which of the page's values an argument is from: what it is of it, the value's name, the row, and the field.
fn origin(of: &Option<Origin>) -> Variant {
    let Some(o) = of else { return Variant::nil() };
    let (part, field) = match &o.part {
        Part::Row => ("row", ""),
        Part::Item => ("item", ""),
        Part::Field(f) => ("field", &**f),
        Part::Value(f) => ("value", &**f),
    };
    let row = i64::try_from(o.row).unwrap_or(-1);
    varray![
        &part.to_variant(),
        &o.name.to_string().to_variant(),
        &row.to_variant(),
        &field.to_variant()
    ]
    .to_variant()
}

impl RuinView {
    /// Gives the page's values and handlers an event that isn't in the document's log.
    pub(crate) fn give_page_event(&mut self, event: Event) {
        if let Some(page) = &self.open {
            self.data.take_events(&page.doc, &[event]);
        }
    }

    /// Takes what the user changed in the page's controls, and calls the handlers the page's elements name.
    pub(crate) fn take_page_events(&mut self) {
        if let Some(page) = &self.open {
            self.data.take_edits(&page.doc);
        }
        let typed = std::mem::take(&mut self.data.typed);
        let called = self.data.called.take();
        if called.is_empty() && typed.is_empty() {
            return;
        }
        let follower = self.data.follower.clone();
        self.with_host(|_| {
            if let Some(follower) = &follower {
                for (name, value) in typed {
                    let typed = varray![&name.to_variant(), &to_variant(&value)];
                    follower.call(&["typed".to_variant(), typed.to_variant()]);
                }
            }
            for c in called {
                match (c, &follower) {
                    (Called::Game(handler, args), _) => _ = handler.callv(&arguments(&args)),
                    (Called::Follower(name, args, origins), Some(follower)) => {
                        _ = follower.call(&call(&name, &args, &origins));
                    }
                    (Called::Follower(..), None) => {}
                }
            }
        });
    }

    /// Has the follower, if there's one, give what changed since the last frame, and all of it to a page that opened.
    pub(crate) fn ask_follower(&mut self) {
        let Some(follower) = self.data.follower.clone() else {
            return;
        };
        let Some(page) = &self.open else { return };
        let uses = self.data.uses_to_tell(&page.doc);
        if !self.data.follows {
            return;
        }
        self.with_host(|_| {
            if let Some(uses) = uses {
                follower.call(&["uses".to_variant(), uses.to_variant()]);
            }
            follower.call(&["frame".to_variant(), Variant::nil()]);
        });
    }
}

fn arguments(args: &[Data]) -> VarArray {
    args.iter().map(to_variant).collect()
}

/// A handler an event called, and its arguments.
enum Called {
    Game(Callable, Vec<Data>),
    /// One of the follower's, by its name, and where its arguments are from.
    Follower(String, Vec<Data>, VarArray),
}

/// A name the page uses, as a follower is told of it.
fn use_of(u: &Use, own: &HashSet<String>) -> VarDictionary {
    let (what, field, count) = match &u.what {
        Used::Value => ("value", "", 0),
        Used::Field(f) => ("field", f.as_str(), 0),
        Used::Edited => ("edited", "", 0),
        Used::List => ("list", "", 0),
        Used::Item => ("item", "", 0),
        Used::ItemField(f) => ("item_field", f.as_str(), 0),
        Used::Function(n) => ("function", "", *n),
        Used::Handler(n) => ("handler", "", *n),
    };
    let called = matches!(u.what, Used::Function(_) | Used::Handler(_));
    let mut out = VarDictionary::new();
    out.set("name", u.name.as_str());
    out.set("what", what);
    out.set("field", field);
    out.set("count", count as i64);
    out.set("place", u.place.as_str());
    out.set(
        "own",
        if called {
            own.contains(&call_of(&u.name))
        } else {
            own.contains(&u.name)
        },
    );
    out
}

/// The values the game gave the page, and the page's bindings to them.
pub struct PageData {
    binds: Bindings,
    model: Model,
    given: HashMap<String, Var<Data>>,
    /// Whether the game has named anything: a page it named nothing for stays as it's written.
    named: bool,
    /// The handlers events called, to call once the view is let go of.
    called: Rc<RefCell<Vec<Called>>>,
    /// The open page's bindings, once it's bound: when there's first a value for it.
    bound: Option<Vec<Binding>>,
    /// Where the page's events were read to, for what the user changed.
    seen: EventCursor,
    /// What the user changed that the follower isn't told of yet.
    typed: Vec<(String, Data)>,
    /// What the follower found wrong, until it's told.
    pub warnings: Vec<String>,
    /// The names the game gave itself, by `set_data` and the others: they stay the game's.
    own: HashSet<String>,
    /// What's asked for the rest: see `_follow`.
    follower: Option<Callable>,
    /// Its functions that go by more than their arguments, which are asked again each frame.
    asked: HashSet<String>,
    /// Whether it's been told what the open page uses, and the page uses anything.
    told: bool,
    follows: bool,
}

impl Default for PageData {
    fn default() -> Self {
        let binds = Bindings::new();
        let model = Model::new(&binds);
        model.accept_late_names(true);
        PageData {
            binds,
            model,
            given: HashMap::new(),
            named: false,
            called: Rc::default(),
            bound: None,
            seen: EventCursor::default(),
            typed: Vec::new(),
            warnings: Vec::new(),
            own: HashSet::new(),
            follower: None,
            asked: HashSet::new(),
            told: false,
            follows: false,
        }
    }
}

impl PageData {
    fn set(&mut self, name: &str, value: Data) -> bool {
        if let Some(var) = self.given.get(name) {
            if var.with(|old| *old != value) {
                var.set(value);
            }
            return true;
        }
        if !Model::is_name(name) {
            return false;
        }
        let var = self.binds.var(value);
        self.named = true;
        self.model.data(name, &var);
        self.given.insert(name.to_owned(), var);
        true
    }

    /// Lets go of the page, for the next one to be bound.
    pub fn close(&mut self) {
        for b in self.bound.take().into_iter().flatten() {
            self.binds.remove(b);
        }
        self.seen = EventCursor::default();
        (self.told, self.follows) = (false, false);
    }

    fn take_edits(&mut self, doc: &Document) {
        if self.bound.is_some() {
            let events = self.seen.read(doc);
            self.take_events(doc, events);
        }
    }

    /// Takes what the user changed into its values, and keeps which those are when there's a follower to tell.
    fn take_events(&mut self, doc: &Document, events: &[Event]) {
        if self.follower.is_none() || events.is_empty() {
            return self.binds.take_events(doc, events);
        }
        let before: Vec<u64> = self.given.values().map(Var::version).collect();
        self.binds.take_events(doc, events);
        for ((name, var), before) in self.given.iter().zip(before) {
            if var.version() != before && !self.own.contains(name) {
                self.typed.push((name.clone(), var.peek()));
            }
        }
    }

    /// The names the open page uses, the first time it's asked.
    fn uses_to_tell(&mut self, doc: &Document) -> Option<Array<VarDictionary>> {
        if std::mem::replace(&mut self.told, true) {
            return None;
        }
        let uses = self.model.uses(doc, doc.tree().root());
        self.follows = !uses.is_empty();
        self.named |= self.follows;
        Some(uses.iter().map(|u| use_of(u, &self.own)).collect())
    }

    /// Writes what changed to the page, binding it first if it isn't yet, and returns what's wrong.
    pub fn flush(&mut self, doc: &mut Document) -> Vec<BindError> {
        if !self.named {
            return Vec::new();
        }
        let mut wrong = Vec::new();
        if self.bound.is_none() {
            let root = doc.tree().root();
            let bound = self.model.bind(&mut self.binds, doc, root);
            self.bound = Some(bound.bindings);
            wrong = bound.errors;
        }
        for name in &self.asked {
            self.model.function_changed(name);
        }
        self.binds.flush(doc);
        wrong.append(&mut self.model.take_problems());
        wrong
    }
}

/// How deep a value's arrays and dictionaries go. Markup reads a list, its records and their fields; an Array can
/// have itself in it.
const DEEPEST: usize = 8;

fn to_data(value: &Variant, depth: usize) -> Data {
    let list = |items: &mut dyn Iterator<Item = Variant>| {
        if depth == DEEPEST {
            return Data::Null;
        }
        Data::List(items.map(|v| to_data(&v, depth + 1)).collect())
    };
    match value.get_type() {
        VariantType::NIL => Data::Null,
        VariantType::BOOL => Data::Bool(value.to()),
        VariantType::INT => Data::Num(value.to::<i64>() as f64),
        VariantType::FLOAT => Data::Num(value.to()),
        VariantType::DICTIONARY if depth == DEEPEST => Data::Null,
        VariantType::DICTIONARY => {
            let fields = value.to::<VarDictionary>();
            Data::map(
                fields
                    .iter_shared()
                    .map(|(k, v)| (k.stringify().to_string(), to_data(&v, depth + 1))),
            )
        }
        // Whatever its elements' type.
        VariantType::ARRAY => list(&mut value.to::<AnyArray>().iter_shared()),
        VariantType::PACKED_INT32_ARRAY => list(&mut numbers(value.to::<PackedInt32Array>().as_slice())),
        VariantType::PACKED_INT64_ARRAY => {
            let all = value.to::<PackedInt64Array>();
            list(&mut all.as_slice().iter().map(|n| n.to_variant()))
        }
        VariantType::PACKED_FLOAT32_ARRAY => list(&mut numbers(value.to::<PackedFloat32Array>().as_slice())),
        VariantType::PACKED_FLOAT64_ARRAY => list(&mut numbers(value.to::<PackedFloat64Array>().as_slice())),
        VariantType::PACKED_STRING_ARRAY => {
            let all = value.to::<PackedStringArray>();
            list(&mut all.as_slice().iter().map(|s| s.to_variant()))
        }
        _ => Data::Str(value.stringify().to_string()),
    }
}

fn numbers<'a, N: Copy + Into<f64>>(all: &'a [N]) -> impl Iterator<Item = Variant> + 'a {
    all.iter().map(|&n| n.into().to_variant())
}

fn to_variant(value: &Data) -> Variant {
    match value {
        Data::Null => Variant::nil(),
        Data::Bool(b) => b.to_variant(),
        Data::Num(n) => n.to_variant(),
        Data::Str(s) => s.to_variant(),
        Data::List(all) => all.iter().map(to_variant).collect::<VarArray>().to_variant(),
        Data::Map(fields) => {
            let mut out = VarDictionary::new();
            for (name, v) in fields {
                out.set(name.as_str(), &to_variant(v));
            }
            out.to_variant()
        }
    }
}
