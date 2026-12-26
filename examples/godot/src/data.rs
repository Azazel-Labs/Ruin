//! `RuinView`'s values for the page's markup, `{{gold}}` and `data-for="item in shop"`, set by name, and the game's
//! functions it calls: `{{money(gold)}}` and `data-on-activated="buy(item.id)"`.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use godot::builtin::VariantType;
use godot::prelude::*;
use ruin::bind::{BindError, Binding, Bindings, Data, Model, Record as _, Var};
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
        self.data.set(&name.to_string(), to_data(&value, 0))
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
        self.data.model.handler_with(&name, None, move |args| {
            called.borrow_mut().push((handler.clone(), args.to_vec()));
            Ok(())
        });
        true
    }
}

impl RuinView {
    /// Gives the page's values and handlers an event that isn't in the document's log.
    pub(crate) fn give_page_event(&mut self, event: Event) {
        if let Some(page) = &self.open {
            self.data.binds.take_events(&page.doc, &[event]);
        }
    }

    /// Takes what the user changed in the page's controls, and calls the handlers the page's elements name.
    pub(crate) fn take_page_events(&mut self) {
        if let Some(page) = &self.open {
            self.data.take_edits(&page.doc);
        }
        let called = self.data.called.take();
        if called.is_empty() {
            return;
        }
        self.with_host(|_| {
            for (handler, args) in called {
                handler.callv(&arguments(&args));
            }
        });
    }
}

fn arguments(args: &[Data]) -> VarArray {
    args.iter().map(to_variant).collect()
}

/// A handler an event called, and its arguments.
type Called = (Callable, Vec<Data>);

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
    }

    fn take_edits(&mut self, doc: &Document) {
        if self.bound.is_some() {
            let events = self.seen.read(doc);
            self.binds.take_events(doc, events);
        }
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
