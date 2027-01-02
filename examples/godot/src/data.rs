//! `RuinView`'s values for the page's markup, `{{gold}}` and `{{for item in shop}}`, set by name, and the game's
//! functions it calls: `{{money(gold)}}` and `on:activated="{{buy(item.id)}}"`.

use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::Rc;

use godot::classes::Node;
use godot::prelude::*;
use ruin::bind::{BindError, Binding, Bindings, Data, Model, Origin, Part, Record as _, Use, Used};
use ruin::{Document, Event, EventCursor};

use crate::by_name::ByName;
use crate::edits::Typed;
use crate::given::{AllGiven, Given, Wanted, to_data, to_variant};
use crate::language;
use crate::view::RuinView;

#[godot_api(secondary)]
impl RuinView {
    /// Gives the page's markup a value: `{{gold}}` shows it, `{{if gold &gt; 0}}` tests it, and a field with
    /// `value="{{gold}}"` edits it. An Array of Dictionaries is a list for `{{for item in shop}}`, whose rows show
    /// `{{item.name}}`. It's on the page in the next frame, and the same value again costs next to nothing. Set what
    /// the page needs in `_ready`: a page that was never given a value shows its braces as they're written. The values
    /// stay when another page opens. False when no page can read this `name`: it takes letters, digits and `_`.
    #[func]
    pub fn set_data(&mut self, name: GString, value: Variant) -> bool {
        let name = name.to_string();
        let taken = self.data.set(&name, value, Wanted::All);
        self.data.own.insert(name);
        taken
    }

    /// The value `set_data` gave this `name`, the same Array or Dictionary if it's one, or what the user made of it since
    /// in a control bound to it. Null when it has none.
    #[func]
    pub fn get_data(&mut self, name: GString) -> Variant {
        let given = self.data.given.borrow();
        given.get(&name.to_string()).map_or_else(Variant::nil, Given::value)
    }

    /// Gives the page's markup a function: `{{money(gold)}}` shows what it returns. It's given what `set_data` was: an int
    /// is an int, and `weight(item)` gets your own Dictionary. It works its answer out from its arguments and changes
    /// nothing, this view included: it's called as the page is drawn, and again only when an argument is different, or
    /// when it's set again. False when no page can call this `name`: it takes letters, digits and `_`, and `t`, `t_attr`,
    /// `fixed` and `round` are Ruin's own.
    #[func]
    pub fn set_function(&mut self, name: GString, function: Callable) -> bool {
        let name = name.to_string();
        if !Model::is_function_name(&name) {
            return false;
        }
        self.data.asked.remove(&name);
        self.data.own.insert(call_of(&name));
        self.data.name_function(&name, None, function);
        true
    }

    /// Gives the page's markup a handler: `on:activated="{{buy(item.name)}}"` calls it when the element is activated,
    /// `on:submitted` when Enter is pressed in it, with the values of its arguments then. It's given what `set_data`
    /// was: an int is an int, and `buy(item)` gets your own Dictionary, for `shop.erase(item)`. `buy(row)` gets the row
    /// that what was pressed is in by now, and nothing is called for an item that's gone. It can do anything, `set_data`
    /// included, and is called before the view's signals. False for a `name` that `set_function` refuses.
    #[func]
    pub fn set_handler(&mut self, name: GString, handler: Callable) -> bool {
        let name = name.to_string();
        if !Model::is_function_name(&name) {
            return false;
        }
        self.data.own.insert(call_of(&name));
        self.data.name_handler(&name, None, handler);
        true
    }

    /// Finds the page's values in `follower`, a script object of another language that has them under the names markup
    /// uses. It's called with what is wanted and an argument: `uses`, the names the page that opened uses; `frame`, to
    /// `_give` what changed; `typed`, a name and what the user made of it; `edited`, where in a list or a record that was,
    /// as for an argument, and what it's now; `call`, a name, the arguments of a function or a handler that `_give_call`
    /// said it has, and where a handler's are from.
    #[func(rename = _follow)]
    fn follow(&mut self, follower: Callable) {
        self.data.follower = Some(follower);
    }

    /// `set_data` for the follower. False when the game gave this name a value itself, which stays.
    #[func(rename = _give)]
    fn give(&mut self, name: GString, value: Variant) -> bool {
        let name = name.to_string();
        !self.data.own.contains(&name) && self.data.set(&name, value, Wanted::Made)
    }

    /// `_give` for a few fields of a list it gave before: a row, a field (empty for the row itself) and a value, for each.
    /// False when the game gave this name a value itself, or it's no such list.
    #[func(rename = _give_fields)]
    fn give_fields(&mut self, name: GString, changed: VarArray) -> bool {
        let name = name.to_string();
        if self.data.own.contains(&name) {
            return false;
        }
        let mut given = self.data.given.borrow_mut();
        let Some(given) = given.get_mut(&name) else {
            return false;
        };
        given.show();
        let changed: Vec<Variant> = changed.iter_shared().collect();
        given.var.update(|data| {
            let Data::List(rows) = data else { return false };
            changed.as_chunks::<3>().0.iter().all(|c| {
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
pub fn call_of(name: &str) -> String {
    format!("{name}()")
}

/// What a follower is called with for its function or handler `name`. `origins` is where a handler's arguments are from.
fn call(name: &str, args: &[Data], origins: &VarArray) -> [Variant; 2] {
    let named = varray![&name.to_variant(), &arguments(args).to_variant(), &origins.to_variant()];
    ["call".to_variant(), named.to_variant()]
}

/// Which of the page's values an argument is from: what it is of it, the value's name, the row, the field, and the fields
/// that say which row it is, which the list's `data-key` reads.
fn origin(of: &Option<Origin>) -> Variant {
    let Some(o) = of else { return Variant::nil() };
    let (part, field) = match &o.part {
        Part::Row => ("row", ""),
        Part::Item => ("item", ""),
        Part::Field(f) => ("field", &**f),
        Part::Value(f) => ("value", &**f),
        // No class shows a list that's in something else.
        Part::Inner(i) => ("value", &*i.path),
    };
    let row = i64::try_from(o.row).unwrap_or(-1);
    let key: PackedStringArray = o.key.iter().map(|f| GString::from(&**f)).collect();
    varray![
        &part.to_variant(),
        &o.name.to_string().to_variant(),
        &row.to_variant(),
        &field.to_variant(),
        &key.to_variant()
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
        let (follower, given) = (self.data.follower.clone(), self.data.given.clone());
        let (script, own) = (self.data.script.clone(), self.data.own.clone());
        self.with_host(|_| {
            if let Some(follower) = &follower {
                for typed in typed {
                    let (what, typed) = match typed {
                        Typed::Whole(name, value) => ("typed", varray![&name.to_variant(), &to_variant(&value)]),
                        Typed::Part(from, value) if own.contains(&*from.name) => {
                            AllGiven::put(&given, &from, &value, None);
                            continue;
                        }
                        Typed::Part(from, value) => ("edited", varray![&origin(&Some(from)), &to_variant(&value)]),
                    };
                    follower.call(&[what.to_variant(), typed.to_variant()]);
                }
            } else {
                for typed in typed {
                    match (typed, &script) {
                        (Typed::Whole(name, _), Some(script)) => {
                            let value = given.borrow().get(&name).map(Given::value);
                            script.take(&name, &value.unwrap_or_default());
                        }
                        (Typed::Part(from, value), Some(script)) if !own.contains(&*from.name) => {
                            let now = script.value(&from.name);
                            if let Some(wrote) = AllGiven::put(&given, &from, &value, now) {
                                script.take(&from.name, &wrote);
                            }
                        }
                        (Typed::Part(from, value), _) => {
                            AllGiven::put(&given, &from, &value, None);
                        }
                        (Typed::Whole(..), None) => {}
                    }
                }
            }
            for c in called {
                match (c, &follower) {
                    (Called::Game(handler, args, from), _) => {
                        // One before it may have given the page other values, or changed the script's.
                        for name in from.iter().flatten().map(|o| &*o.name).filter(|n| !own.contains(*n)) {
                            let now = script.as_ref().and_then(|s| s.value(name));
                            if let (Some(now), Some(given)) = (now, given.borrow_mut().get_mut(name)) {
                                given.is_now(now);
                            }
                        }
                        let args = given.borrow().pressed(&args, &from);
                        if let Some(args) = args.filter(|_| handler.is_valid()) {
                            handler.callv(&args);
                        }
                    }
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
            return self.ask_script();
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

/// Arguments for the follower.
fn arguments(args: &[Data]) -> VarArray {
    args.iter().map(to_variant).collect()
}

/// A handler an event called, and its arguments.
enum Called {
    /// One of the game's, its arguments, and where they're from.
    Game(Callable, Vec<Data>, Vec<Option<Origin>>),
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
    given: Rc<RefCell<AllGiven>>,
    /// Whether the game has named anything: a page it named nothing for stays as it's written.
    named: bool,
    /// Whether the open page asks a translator for its words.
    asks: bool,
    /// Whether its words, and Ruin's own on it, are to be asked for again.
    language_changed: bool,
    /// The handlers events called, to call once the view is let go of.
    called: Rc<RefCell<Vec<Called>>>,
    /// The open page's bindings, once it's bound: when there's first a value for it.
    bound: Option<Vec<Binding>>,
    /// Where the page's events were read to, for what the user changed.
    seen: EventCursor,
    /// What the user changed that the game's own values don't have yet.
    typed: Vec<Typed>,
    /// What the follower found wrong, until it's told.
    pub warnings: Vec<String>,
    /// The names the game gave itself, by `set_data` and the others: they stay the game's.
    pub own: HashSet<String>,
    /// What's asked for the rest: see `_follow`.
    follower: Option<Callable>,
    /// Its functions that go by more than their arguments, which are asked again each frame.
    asked: HashSet<String>,
    /// The object `bind_object` was given, whose names the page's are: until then the view's own script's.
    pub bound_to: Option<Variant>,
    /// What the open page uses of it.
    pub script: Option<Rc<ByName>>,
    /// The names the open page uses, for a script.
    uses: Option<Rc<Vec<Use>>>,
    /// Whether it's been told what the open page uses, and the page uses anything.
    told: bool,
    follows: bool,
}

impl Default for PageData {
    fn default() -> Self {
        let binds = Bindings::new();
        let model = Model::new(&binds);
        model.set_accepts_late_names(true);
        model.set_function_origins(true);
        model.read_edits(); // From now on it keeps them.
        PageData {
            binds,
            model,
            given: Rc::default(),
            named: false,
            asks: false,
            language_changed: true,
            called: Rc::default(),
            bound: None,
            seen: EventCursor::default(),
            typed: Vec::new(),
            warnings: Vec::new(),
            own: HashSet::new(),
            follower: None,
            asked: HashSet::new(),
            bound_to: None,
            script: None,
            uses: None,
            told: false,
            follows: false,
        }
    }
}

impl PageData {
    /// Names a function for calls with so many values, beside those for other numbers, or for any number.
    fn name_function(&mut self, name: &str, given_values: Option<usize>, function: Callable) {
        let missing = format!("{function} can't be called");
        let (given, origins) = (self.given.clone(), self.model.origins());
        self.named = true;
        let ask = move |args: &[Data]| {
            if !function.is_valid() {
                return Err(missing.clone());
            }
            let args = given.borrow().shown(args, &origins.borrow());
            Ok(to_data(&function.callv(&args), 0).value())
        };
        match given_values {
            Some(n) => self.model.add_function(name, n, ask),
            None => self.model.function_with(name, None, ask),
        };
    }

    fn name_handler(&mut self, name: &str, given_values: Option<usize>, handler: Callable) {
        let (called, origins) = (self.called.clone(), self.model.origins());
        self.named = true;
        let press = move |args: &[Data]| {
            let from = origins.borrow().clone();
            called
                .borrow_mut()
                .push(Called::Game(handler.clone(), args.to_vec(), from));
            Ok(())
        };
        match given_values {
            Some(n) => self.model.add_handler(name, n, press),
            None => self.model.handler_with(name, None, press),
        };
    }

    /// Has the page look for its names in `object` from the next frame on, and lets go of the one before.
    pub fn bind_to(&mut self, object: Variant) {
        self.bound_to = Some(object);
        self.told = false;
        let Some(before) = self.script.take() else { return };
        let own = self.own.clone();
        let its = |calls: &[(String, usize, Callable)]| -> Vec<String> {
            let names = calls.iter().map(|(n, ..)| n.clone());
            names.filter(|n| !own.contains(&call_of(n))).collect()
        };
        for name in its(&before.functions) {
            self.name_function(&name, None, Callable::invalid());
        }
        for name in its(&before.handlers) {
            self.name_handler(&name, None, Callable::invalid());
        }
        for member in before.values.iter().filter(|m| !own.contains(&m.name)) {
            self.set(&member.name, Variant::nil(), Wanted::All);
        }
    }

    /// The names the open page uses, to find in a script: when it has just opened, and when it's bound to another object.
    pub fn uses_to_find(&mut self, doc: &Document) -> Option<Rc<Vec<Use>>> {
        if std::mem::replace(&mut self.told, true) {
            return None;
        }
        // They're read once, before the page is bound: from then on it shows values where its markup named them.
        let read = || Rc::new(self.model.uses(doc, doc.tree().root()));
        Some(self.uses.get_or_insert_with(read).clone())
    }

    /// Names a script's functions and handlers for the page, and keeps what it shows of the script.
    pub fn found(&mut self, found: Option<ByName>) {
        self.script = None;
        let Some(mut found) = found else { return };
        for (name, given, function) in &found.functions {
            // It may read the script's variables, which nothing says that it does.
            self.asked.insert(name.clone());
            self.name_function(name, Some(*given), function.clone());
        }
        for (name, given, handler) in &found.handlers {
            self.name_handler(name, Some(*given), handler.clone());
        }
        for (name, given, handler) in &found.refused {
            // Said once, by the warning.
            if *handler {
                self.model.add_handler(name, *given, |_| Ok(()));
            } else {
                self.model.add_function(name, *given, |_| Ok("".into()));
            }
        }
        for name in &found.missing {
            self.set(name, Variant::nil(), Wanted::All); // Shown as nothing, and said once.
        }
        self.warnings.append(&mut found.wrong);
        self.script = Some(Rc::new(found));
    }

    /// Shows what the script has `now`, or lets go of it once it's gone.
    pub fn show_script(&mut self, script: &Rc<ByName>, now: Option<Vec<Variant>>) {
        // Reading it may have bound the page to another, or opened another page.
        if !self.script.as_ref().is_some_and(|s| Rc::ptr_eq(s, script)) {
            return;
        }
        let Some(now) = now else {
            self.script = None;
            return;
        };
        for (member, value) in script.values.iter().zip(now) {
            if !self.own.contains(&member.name) {
                self.set(&member.name, value, member.wanted.clone());
            }
        }
    }

    fn set(&mut self, name: &str, value: Variant, wanted: Wanted) -> bool {
        let mut all = self.given.borrow_mut();
        if let Some(given) = all.get_mut(name) {
            given.set(value, wanted);
            return true;
        }
        if !Model::is_name(name) {
            return false;
        }
        let given = Given::new(value, wanted, |data| self.binds.var(data));
        self.named = true;
        self.model.data(name, &given.var);
        all.insert(name, given);
        true
    }

    /// The player's language may be another: the next frame asks for every word again.
    pub fn language_changed(&mut self) {
        self.language_changed = true;
    }

    /// Has the page `doc`, whose markup isn't filled in yet, show the words Godot has for `node`.
    pub fn open(&mut self, node: &Gd<Node>, doc: &Document) {
        let node = node.clone();
        self.model.translate(move |asked| language::from_godot(&node, asked));
        self.asks = !Model::messages(doc, doc.tree().root()).is_empty();
        self.language_changed = true;
    }

    /// Puts the page in the player's language when that changed.
    pub fn follow_language(&mut self, node: &Gd<Node>, doc: &mut Document) {
        if std::mem::take(&mut self.language_changed) {
            self.model.locale_changed();
            language::follow(node, doc, self.asks);
        }
    }

    /// Lets go of the page, for the next one to be bound.
    pub fn close(&mut self) {
        for b in self.bound.take().into_iter().flatten() {
            self.binds.remove(b);
        }
        self.seen = EventCursor::default();
        (self.told, self.follows, self.asks) = (false, false, false);
        (self.script, self.uses) = (None, None);
    }

    fn take_edits(&mut self, doc: &Document) {
        if self.bound.is_some() {
            let events = self.seen.read(doc);
            self.take_events(doc, events);
        }
    }

    /// Takes what the user changed into the page's values, and keeps which those are, for the game's.
    fn take_events(&mut self, doc: &Document, events: &[Event]) {
        if events.is_empty() {
            return;
        }
        self.binds.take_events(doc, events);
        let typed = self.given.borrow_mut().typed(self.model.read_edits());
        let follows = self.follower.is_some() || self.script.is_some();
        self.typed.extend(typed.into_iter().filter(|t| match t {
            Typed::Whole(name, _) => follows && !self.own.contains(name),
            Typed::Part(..) => true,
        }));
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
        if !self.named && !self.asks {
            return Vec::new();
        }
        self.given.borrow_mut().show();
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
