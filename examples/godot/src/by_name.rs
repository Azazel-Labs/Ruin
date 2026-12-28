//! A script whose variables and functions are its page's, by their names: `{{gold}}` is its `gold`, and
//! `data-on-activated="buy(item)"` calls its `buy`. The page says which names it uses, and only those are read, each frame.

use std::collections::HashSet;
use std::rc::Rc;

use godot::builtin::VariantType;
use godot::classes::{Control, Engine};
use godot::prelude::*;
use ruin::bind::{Use, Used, closest, same};

use crate::given::{Named, Wanted};
use crate::view::RuinView;

#[godot_api(secondary)]
impl RuinView {
    /// Makes an object's variables and functions the page's values, functions and handlers, by their names: `{{gold}}` is
    /// its `gold`, `data-for="item in shop"` goes through its `shop`, and `data-on-activated="buy(item)"` calls its `buy`
    /// with the item itself. They're read each frame, so nothing has to say that one changed. A script that extends
    /// RuinView is bound to itself, with no need for this: it's for one on another node, as `$Hud.bind(self)`. What
    /// `set_data`, `set_function` and `set_handler` gave wins. Null lets go of the object, and of the view's own script.
    #[func]
    pub fn bind_object(&mut self, object: Option<Gd<Object>>) {
        self.data.bind_to(object.map_or_else(Variant::nil, |o| o.to_variant()));
    }

    /// Has the page show what its script's variables are now, and finds them when the page has just opened.
    pub(crate) fn ask_script(&mut self) {
        let Some(page) = &self.open else { return };
        if let Some(uses) = self.data.uses_to_find(&page.doc) {
            let (named, own) = (self.data.bound_to.clone(), self.data.own.clone());
            let found = self.with_host(|host| find(named, host, &uses, &own));
            self.data.found(found);
        }
        let Some(script) = self.data.script.clone() else { return };
        // Reading one may run a script's getter, which can call this view.
        let now = self.with_host(|_| script.read());
        self.data.show_script(&script, now);
    }
}

/// What a page's names are of an object of the game's.
pub struct ByName {
    object: Variant,
    pub values: Vec<Member>,
    /// Each with how many values the page gives it: once for each number, when some are optional.
    pub functions: Vec<(String, usize, Callable)>,
    pub handlers: Vec<(String, usize, Callable)>,
    /// Calls of the script's functions with too few values or too many, and whether each is a handler.
    pub refused: Vec<(String, usize, bool)>,
    /// What the object doesn't have.
    pub missing: Vec<String>,
    pub wrong: Vec<String>,
}

/// A value that the page shows.
pub struct Member {
    pub name: String,
    /// What the script calls it.
    own: StringName,
    /// A `func` that takes nothing, not a `var`.
    is_func: bool,
    pub wanted: Wanted,
}

impl ByName {
    /// The object, unless it was freed.
    fn object(&self) -> Option<Gd<Object>> {
        self.object.try_to().ok()
    }

    /// Each of `values` as it is now, or `None` once the object is gone.
    fn read(&self) -> Option<Vec<Variant>> {
        let mut object = self.object()?;
        let one = |m: &Member| {
            if m.is_func {
                object.call(&m.own, &[])
            } else {
                object.get(&m.own)
            }
        };
        Some(self.values.iter().map(one).collect())
    }

    /// The value `name`, for a press: the script may have put another list in its place since the frame was drawn.
    pub fn value(&self, name: &str) -> Option<Variant> {
        let member = self.values.iter().find(|m| m.name == name)?;
        let mut object = self.object()?;
        Some(if member.is_func {
            object.call(&member.own, &[])
        } else {
            object.get(&member.own)
        })
    }

    /// Sets what the user made of `name`.
    pub fn take(&self, name: &str, value: &Variant) {
        let member = self.values.iter().find(|m| m.name == name && !m.is_func);
        if let (Some(member), Some(mut object)) = (member, self.object()) {
            object.set(&member.own, value);
        }
    }
}

/// A function of a script's.
struct Func {
    name: String,
    /// How many arguments it can be called with.
    least: usize,
    most: usize,
}

/// What a script declares. The hundreds of names that every Godot object has aren't the page's.
struct Script {
    /// `hud.gd`, for what's wrong with a name.
    called: String,
    vars: Vec<String>,
    funcs: Vec<Func>,
}

/// `PROPERTY_USAGE_SCRIPT_VARIABLE` and `METHOD_FLAG_VARARG`.
const SCRIPT_VARIABLE: i64 = 4096;
const VARARG: i64 = 16;

/// A list of dictionaries, whatever its type says.
fn dictionaries(all: &Variant) -> Vec<AnyDictionary> {
    let all: Result<AnyArray, _> = all.try_to();
    let each = all.iter().flat_map(|a| a.iter_shared());
    each.filter_map(|d| d.try_to().ok()).collect()
}

fn field(of: &AnyDictionary, name: &str) -> Variant {
    of.get(&name.to_variant()).unwrap_or_default()
}

impl Script {
    /// `None` for an object without one, and in the editor for one that doesn't run there.
    fn of(object: &mut Gd<Object>) -> Option<Script> {
        let mut script: Gd<Object> = object.call("get_script", &[]).try_to().ok()?;
        if Engine::singleton().is_editor_hint() && !script.call("is_tool", &[]).booleanize() {
            return None;
        }
        let vars = dictionaries(&object.call("get_property_list", &[]))
            .iter()
            .filter(|p| field(p, "usage").try_to::<i64>().unwrap_or(0) & SCRIPT_VARIABLE != 0)
            .map(|p| field(p, "name").stringify().to_string())
            .collect();
        let count = |f: &AnyDictionary, what: &str| {
            let all: Result<AnyArray, _> = field(f, what).try_to();
            all.map_or(0, |a| a.len())
        };
        let funcs = dictionaries(&script.call("get_script_method_list", &[]))
            .iter()
            .map(|f| {
                let most = count(f, "args");
                let any = field(f, "flags").try_to::<i64>().unwrap_or(0) & VARARG != 0;
                Func {
                    name: field(f, "name").stringify().to_string(),
                    least: most.saturating_sub(count(f, "default_args")),
                    most: if any { usize::MAX } else { most },
                }
            })
            .collect();
        let path = script.call("get_path", &[]).stringify().to_string();
        let file = path.rsplit('/').next().unwrap_or_default();
        Some(Script {
            called: if file.is_empty() {
                "the script".to_owned()
            } else {
                file.to_owned()
            },
            vars,
            funcs,
        })
    }

    /// What it calls the value `name`, and whether it's a function that says it.
    fn value(&self, name: &str) -> Option<(&str, bool)> {
        let var = |is: &dyn Fn(&str) -> bool| self.vars.iter().find(|v| is(v)).map(|v| (&**v, false));
        var(&|v| v == name)
            .or_else(|| var(&|v| same(v, name)))
            .or_else(|| self.func(name, 0).map(|f| (&*f.name, true)))
    }

    /// Its function `name`, for this many arguments.
    fn func(&self, name: &str, given: usize) -> Option<&Func> {
        let fits = |f: &&Func| (f.least..=f.most).contains(&given);
        let named = |is: &dyn Fn(&str) -> bool| self.funcs.iter().filter(fits).find(|f| is(&f.name));
        named(&|f| f == name).or_else(|| named(&|f| same(f, name)))
    }

    fn no_value(&self, name: &str) -> String {
        match closest(name, self.vars.iter().map(|v| &**v)) {
            Some(close) => format!("{} has no `{name}`. Did you mean `{close}`?", self.called),
            None => format!("{} has no `{name}`. It would be: var {name} := 0", self.called),
        }
    }

    fn no_func(&self, name: &str, given: usize) -> String {
        if let Some(f) = self.funcs.iter().find(|f| same(&f.name, name)) {
            let values = format!("{given} value{}", if given == 1 { "" } else { "s" });
            let takes = if f.least == f.most {
                f.most.to_string()
            } else {
                format!("{} to {}", f.least, f.most)
            };
            return format!(
                "it's given {values} here, and {}'s `{}` takes {takes}",
                self.called, f.name
            );
        }
        match closest(name, self.funcs.iter().map(|f| &*f.name)) {
            Some(close) => format!("{} has no func `{name}`. Did you mean `{close}`?", self.called),
            None => {
                let args: Vec<String> = ('a'..='z').take(given).map(String::from).collect();
                format!(
                    "{} has no func `{name}`. It would be: func {name}({}):",
                    self.called,
                    args.join(", ")
                )
            }
        }
    }
}

/// Finds the page's names in the object that `bind_object` named, or in the view's own script. Nothing, when that script
/// has none of them: its page is given all it shows by `set_data`, or shows no values.
fn find(named: Option<Variant>, host: &mut Gd<Control>, uses: &[Use], own: &HashSet<String>) -> Option<ByName> {
    let itself = named.is_none();
    let object = named.unwrap_or_else(|| host.to_variant());
    let mut found = ByName {
        object: object.clone(),
        values: Vec::new(),
        functions: Vec::new(),
        handlers: Vec::new(),
        refused: Vec::new(),
        missing: Vec::new(),
        wrong: Vec::new(),
    };
    let mut object: Gd<Object> = object.try_to().ok()?;
    let Some(script) = Script::of(&mut object) else {
        if itself || Engine::singleton().is_editor_hint() {
            return None;
        }
        let what = "`bind_object` was given an object with no script, which has no values for a page";
        found.wrong.push(what.to_owned());
        return Some(found);
    };
    let mut wanted: Vec<(&str, Named)> = Vec::new();
    for u in uses {
        let name = &*u.name;
        let mut wrong = |name: &str, what: String| {
            let place = if u.place.is_empty() {
                String::new()
            } else {
                format!("{}: ", u.place)
            };
            found.wrong.push(format!("{place}`{name}`: {what}"));
        };
        if let Used::Function(given) | Used::Handler(given) = u.what {
            let handler = matches!(u.what, Used::Handler(_));
            let calls = if handler {
                &mut found.handlers
            } else {
                &mut found.functions
            };
            if own.contains(&crate::data::call_of(name)) || calls.iter().any(|(n, g, _)| n == name && *g == given) {
                continue;
            }
            match script.func(name, given) {
                Some(f) => {
                    let call = Callable::from_object_method(&object, &*f.name);
                    calls.push((name.to_owned(), given, call));
                }
                None => {
                    wrong(&format!("{name}()"), script.no_func(name, given));
                    if script.funcs.iter().any(|f| same(&f.name, name)) {
                        found.refused.push((name.to_owned(), given, handler));
                    }
                }
            }
            continue;
        }
        if own.contains(name) || found.missing.iter().any(|m| m == name) {
            continue;
        }
        let Some((member, is_func)) = script.value(name) else {
            wrong(name, script.no_value(name));
            found.missing.push(name.to_owned());
            continue;
        };
        if is_func && u.what == Used::Edited {
            wrong(name, format!("{member} is a func, so what's typed there is lost"));
        }
        if !found.values.iter().any(|m| m.name == *name) {
            found.values.push(Member {
                name: name.to_owned(),
                own: StringName::from(member),
                is_func,
                wanted: Wanted::All,
            });
            wanted.push((name, Named::default()));
        }
        let Some((_, named)) = wanted.iter_mut().find(|(n, _)| *n == name) else {
            continue;
        };
        named.listed |= u.what == Used::List;
        if let Used::Field(f) | Used::ItemField(f) = &u.what {
            named.add(f);
        }
    }
    for (member, (_, named)) in found.values.iter_mut().zip(wanted) {
        member.wanted = Wanted::Named(Rc::new(named));
    }
    let has_some = !(found.values.is_empty() && found.functions.is_empty() && found.handlers.is_empty());
    (has_some || !itself).then_some(found)
}

/// Whether a value has fields: a Dictionary, or an object that isn't null.
pub fn is_thing(value: &Variant) -> bool {
    match value.get_type() {
        VariantType::DICTIONARY => true,
        VariantType::OBJECT => value.booleanize(),
        _ => false,
    }
}
