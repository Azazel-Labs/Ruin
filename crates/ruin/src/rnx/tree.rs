//! Runs the components, from `App` down, and keeps what each remembers: see `hooks.rs`. Which is which from one build to the
//! next goes as in React. It's the same one when it's in the same place of the same parent, or has the same `key` there,
//! and is of the same kind.

use std::cell::Cell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

use rune::runtime::{Function, Object, VmError, budget};
use rune::{Hash, Value};

use super::hooks::{Hooks, Provided, Scope};
use super::markup::Site;
use super::node::{Call, Child, Node, shown};
use super::program::{PATIENCE, Program};
use super::report::Problems;
use super::value::{text_of, type_name, value};

/// How many components may be in each other. More is most likely one that shows itself without an end.
const DEEPEST: usize = 100;

/// What's in the page: elements with what's in them, each with a number that's its own for as long as it's there.
pub(super) enum Shown {
    Text(Rc<str>),
    Element {
        id: u32,
        node: Rc<Node>,
        children: Vec<Shown>,
        /// The components whose own styles reach it: the one it's written in, and then, when it's what that one is made
        /// of, the one that uses it, and so on.
        styled_by: Vec<Arc<str>>,
    },
}

#[derive(Clone, PartialEq, Eq, Hash)]
struct Place {
    parent: u32,
    step: Step,
    kind: Sort,
}

#[derive(Clone, PartialEq, Eq, Hash)]
enum Step {
    Index(u32),
    Key(Rc<str>),
}

#[derive(Clone, PartialEq, Eq, Hash)]
enum Sort {
    List,
    Element(Arc<str>),
    Component(Hash),
    BuiltIn(Arc<str>),
}

/// A component in the page.
#[derive(Clone)]
struct Instance {
    site: Arc<Site>,
    hooks: Hooks,
}

/// A `use_event`.
#[derive(Clone)]
pub(super) struct Listener {
    /// The component's.
    pub site: Arc<Site>,
    pub event: Rc<str>,
    pub run: Value,
}

/// What's known of the components in the page.
#[derive(Clone, Default)]
pub(super) struct Tree {
    places: HashMap<Place, (u32, u64)>,
    next: u32,
    /// Which build this is.
    build: u64,
    instances: HashMap<u32, Instance>,
    /// What hears the events of the whole page, those of the innermost components first.
    listeners: Vec<Listener>,
    /// Whether the files changed since the last build, which may have moved what's in the page.
    moved: bool,
    /// Set when one's state changes.
    pub changed: Rc<Cell<bool>>,
    /// Whether a component or handler takes what it's given: see [`Takes::call`].
    pub takes: Rc<Takes>,
}

/// A build of the page that went well, and isn't what's in the page yet.
pub(super) struct Built {
    pub page: Vec<Shown>,
    /// Those that ran, each after the ones in it.
    ran: Vec<(u32, Instance)>,
    pub warnings: Problems,
}

struct Build<'a> {
    tree: &'a mut Tree,
    program: &'a Program,
    ran: Vec<(u32, Instance)>,
    warnings: Problems,
    depth: usize,
    /// The components with styles of their own that use the ones we're in, the outermost first, while what's built is
    /// what these are made of and not in an element of theirs.
    users: Vec<Arc<str>>,
}

impl Tree {
    /// Runs the app with `props`. Until [`Tree::accept`], everything is as it was.
    pub fn build(&mut self, program: &Program, props: &[(String, Value)]) -> Result<Built, Problems> {
        self.build += 1;
        let mut given = Object::new();
        for (name, v) in props {
            let name = name.as_str().try_into().expect("there's memory for a name");
            given.insert(name, v.clone()).expect("there's memory for a prop");
        }
        let app = Child::Component(Rc::new(Call {
            site: program.main.clone(),
            key: None,
            function: Some(program.app.clone()),
            props: value(given),
        }));
        let mut build = Build {
            tree: self,
            program,
            ran: vec![],
            warnings: Problems::default(),
            depth: 0,
            users: vec![],
        };
        let mut page = vec![];
        build.expand(&app, 0, 0, None, &mut page)?;
        Ok(Built {
            page,
            ran: build.ran,
            warnings: build.warnings,
        })
    }

    /// `built` is the page now. Gives what ends the components that aren't in it any more, and those with effects to run.
    pub fn accept(&mut self, built: Built) -> (Vec<(Arc<Site>, Value)>, Vec<u32>) {
        let mut due = vec![];
        self.listeners.clear();
        for (id, instance) in built.ran {
            let heard = instance.hooks.listeners().into_iter().map(|(event, run)| Listener {
                site: instance.site.clone(),
                event,
                run,
            });
            self.listeners.extend(heard);
            if instance.hooks.has_due() {
                due.push(id);
            }
            self.instances.insert(id, instance);
        }
        self.moved = false;
        let build = self.build;
        self.places.retain(|_, (_, seen)| *seen == build);
        let here: std::collections::HashSet<u32> = self.places.values().map(|(id, _)| *id).collect();
        let mut gone: Vec<u32> = self.instances.keys().filter(|id| !here.contains(id)).copied().collect();
        gone.sort_unstable();
        let mut ends = vec![];
        for id in gone {
            if let Some(mut instance) = self.instances.remove(&id) {
                let site = instance.site.clone();
                ends.extend(instance.hooks.take_endings().into_iter().map(|e| (site.clone(), e)));
            }
        }
        (ends, due)
    }

    /// What hears `event` wherever it happens in the page.
    pub fn listeners(&self, event: &str) -> Vec<Listener> {
        let all = self.listeners.iter().filter(|l| *l.event == *event);
        all.cloned().collect()
    }

    /// Runs the effects of component `id`, and gives what went wrong in one.
    pub fn run_effects(&mut self, program: &Program, id: u32) -> Result<(), Problems> {
        let Some(instance) = self.instances.get_mut(&id) else {
            return Ok(());
        };
        let site = instance.site.clone();
        let (ends, runs) = instance.hooks.take_due();
        let mut result = Ok(());
        for end in ends {
            result = result.and(self.takes.run(program, &site, &end, None).map(drop));
        }
        for (hook, run) in runs {
            match self.takes.run(program, &site, &run, None) {
                Ok(returned) => {
                    if let Some(instance) = self.instances.get_mut(&id) {
                        instance.hooks.ran(&hook, returned);
                    }
                }
                Err(e) => result = result.and(Err(e)),
            }
        }
        result
    }

    /// Ends every component, as the page goes away.
    pub fn end(&mut self, program: &Program) -> Result<(), Problems> {
        let mut result = Ok(());
        let mut all: Vec<_> = std::mem::take(&mut self.instances).into_iter().collect();
        all.sort_by_key(|(id, _)| *id);
        for (_, mut instance) in all {
            for end in instance.hooks.take_endings() {
                result = result.and(self.takes.run(program, &instance.site, &end, None).map(drop));
            }
        }
        result
    }

    /// What was of the same kind in the same parent and isn't placed in this build yet, the first of them. A line that's
    /// written above it in the file moves an element, and it keeps what it has.
    fn next_like(&self, place: &Place) -> Option<Place> {
        let free = self.places.iter().filter_map(|(p, (_, seen))| match p.step {
            Step::Index(i) if p.parent == place.parent && p.kind == place.kind && *seen != self.build => Some((i, p)),
            _ => None,
        });
        free.min_by_key(|(i, _)| *i).map(|(_, p)| p.clone())
    }

    /// The code is another version: what was worked out with the last one is worked out again, and state stays.
    pub fn reloaded(&mut self) {
        self.takes = Rc::default();
        self.moved = true;
        for instance in self.instances.values_mut() {
            instance.hooks.reloaded();
        }
    }
}

impl Build<'_> {
    fn expand(
        &mut self,
        child: &Child,
        parent: u32,
        index: usize,
        context: Option<&Rc<Provided>>,
        out: &mut Vec<Shown>,
    ) -> Result<(), Problems> {
        match child {
            Child::Nothing => {}
            Child::Text(text) => match out.last_mut() {
                // Side by side, they're one text in the page.
                Some(Shown::Text(before)) => *before = format!("{before}{text}").into(),
                _ => out.push(Shown::Text(text.clone())),
            },
            Child::Element(node) => {
                let id = self.id(
                    parent,
                    index,
                    node.key.as_ref(),
                    Sort::Element(node.site.tag.clone()),
                    &node.site,
                );
                let users = std::mem::take(&mut self.users);
                let mut children = vec![];
                self.expand_all(&node.children, id, context, &mut children)?;
                let mut styled_by: Vec<Arc<str>> = node.site.styled_by.iter().cloned().collect();
                for user in users.iter().rev() {
                    if !styled_by.contains(user) {
                        styled_by.push(user.clone());
                    }
                }
                self.users = users;
                let node = node.clone();
                out.push(Shown::Element {
                    id,
                    node,
                    children,
                    styled_by,
                });
            }
            Child::List(list) => {
                let id = self.place(parent, Step::Index(index as u32), Sort::List).0;
                self.expand_all(list, id, context, out)?;
            }
            Child::Component(call) => self.component(call, parent, index, context, out)?,
        }
        Ok(())
    }

    fn expand_all(
        &mut self,
        children: &[Child],
        parent: u32,
        context: Option<&Rc<Provided>>,
        out: &mut Vec<Shown>,
    ) -> Result<(), Problems> {
        for (index, child) in children.iter().enumerate() {
            self.expand(child, parent, index, context, out)?;
        }
        Ok(())
    }

    fn component(
        &mut self,
        call: &Call,
        parent: u32,
        index: usize,
        context: Option<&Rc<Provided>>,
        out: &mut Vec<Shown>,
    ) -> Result<(), Problems> {
        let site = &call.site;
        let Some(function) = &call.function else {
            let id = self.id(parent, index, call.key.as_ref(), Sort::BuiltIn(site.tag.clone()), site);
            let inside = match call.props.borrow_ref::<Object>() {
                Ok(props) => props.get("children").cloned(),
                Err(_) => None,
            };
            let inside = inside.map_or(Ok(Child::Nothing), |v| shown(v, &format!("`<{}>`", site.tag)));
            let inside = inside.map_err(|e| self.program.explain(&e, site))?;
            let provided = (&*site.tag == "Provide").then(|| {
                Rc::new(Provided {
                    values: call.props.clone(),
                    outer: context.cloned(),
                })
            });
            return self.expand(&inside, id, 0, provided.as_ref().or(context), out);
        };
        if self.depth == DEEPEST {
            let message = format!(
                "`<{}>` is in {DEEPEST} others: does it show itself, without an end?",
                site.tag
            );
            return Err(self.program.at("component", site, message));
        }
        let hash = function.borrow_ref::<Function>().map_or(Hash::EMPTY, |f| f.type_hash());
        let id = self.id(parent, index, call.key.as_ref(), Sort::Component(hash), site);
        let hooks = self
            .tree
            .instances
            .get(&id)
            .map(|i| i.hooks.clone())
            .unwrap_or_default();
        let scope = Scope::new(&site.tag, hooks, context.cloned(), self.tree.changed.clone());
        let (scope, result) = scope.during(|| self.tree.takes.call(function, Some(&call.props)));
        let made = match (result, &scope.blame) {
            (Ok(made), _) => made,
            (Err(_), Some(b)) => {
                let prop = b.prop.as_deref();
                return Err(self.program.at_prop(b.code, site, prop, b.message.clone()));
            }
            (Err(e), None) => return Err(self.program.explain(&e, site)),
        };
        let inside = match returned(&made) {
            Ok(made) => shown(made, &format!("`<{}>`", site.tag)).map_err(|e| self.program.explain(&e, site))?,
            Err(why) => {
                let message = format!("`<{}>` returned an error: {why}", site.tag);
                return Err(self.program.at("unhandled-error", site, message));
            }
        };
        self.depth += 1;
        self.users.extend(site.styled_by.clone());
        self.expand(&inside, id, 0, context, out)?;
        if site.styled_by.is_some() {
            self.users.pop();
        }
        self.depth -= 1;
        // After those in it, so that their effects are first.
        let hooks = scope.finish();
        let site = site.clone();
        self.ran.push((id, Instance { site, hooks }));
        Ok(())
    }

    /// The number of what's at `index` of `parent`, or has this key there.
    fn id(&mut self, parent: u32, index: usize, key: Option<&Rc<str>>, kind: Sort, site: &Site) -> u32 {
        if let Some(key) = key {
            let (id, is_first) = self.place(parent, Step::Key(key.clone()), kind.clone());
            if is_first {
                return id;
            }
            let message = format!("two of these have the key `{key}`, so what they remember can't be told apart");
            let warning = self.program.at("same-key", site, message);
            self.warnings.append(&warning.into_warnings());
        }
        self.place(parent, Step::Index(index as u32), kind).0
    }

    /// Its number, and whether nothing had it in this build.
    fn place(&mut self, parent: u32, step: Step, kind: Sort) -> (u32, bool) {
        let tree = &mut *self.tree;
        let place = Place { parent, step, kind };
        if tree.moved
            && let Step::Index(_) = place.step
            && !tree.places.contains_key(&place)
            && let Some(was) = tree.next_like(&place)
            && let Some(known) = tree.places.remove(&was)
        {
            tree.places.insert(place.clone(), known);
        }
        let entry = tree.places.entry(place);
        let (id, seen) = entry.or_insert_with(|| {
            tree.next += 1;
            (tree.next, 0)
        });
        (*id, std::mem::replace(seen, tree.build) != tree.build)
    }
}

/// What was returned by something that may say `Err`, or what that is as text.
fn returned(v: &Value) -> Result<Value, String> {
    match v.borrow_ref::<Result<Value, Value>>() {
        Ok(result) => match &*result {
            Ok(v) => Ok(v.clone()),
            Err(why) => Err(text_of(why).unwrap_or_else(|| type_name(why))),
        },
        Err(_) => Ok(v.clone()),
    }
}

/// Which functions take an argument. Rune doesn't say, so each is tried with one first.
#[derive(Default)]
pub(super) struct Takes(std::cell::RefCell<HashMap<Hash, bool>>);

/// Whether an error is that of a function that got an argument more than it takes. What a closure uses of what's around
/// it is an argument too, as Rune counts.
fn is_one_too_many(error: &str) -> bool {
    let numbers = error
        .strip_prefix("Wrong number of arguments ")
        .and_then(|e| e.split_once(", expected "));
    numbers.is_some_and(
        |(got, takes)| match (got.parse::<usize>(), takes.trim().parse::<usize>()) {
            (Ok(got), Ok(takes)) => got == takes + 1,
            _ => false,
        },
    )
}

impl Takes {
    /// Calls `function` with `given`, or with nothing when it takes nothing.
    pub fn call(&self, function: &Value, given: Option<&Value>) -> Result<Value, VmError> {
        let f = function.borrow_ref::<Function>().map_err(VmError::from)?;
        let call = |args: Vec<Value>| budget::with(PATIENCE, || f.call::<Value>(args).into_result()).call();
        let hash = f.type_hash();
        let Some(given) = given else { return call(vec![]) };
        let known = self.0.borrow().get(&hash).copied();
        if known == Some(false) {
            return call(vec![]);
        }
        let result = call(vec![given.clone()]);
        if known.is_none() {
            // An error of its own code has a place in that.
            let none = matches!(&result, Err(e) if e.first_location().is_none() && is_one_too_many(&e.to_string()));
            self.0.borrow_mut().insert(hash, !none);
            if none {
                return call(vec![]);
            }
        }
        result
    }

    /// Calls a handler or an effect, of `site`. One that returns an `Err` didn't go well.
    pub fn run(&self, program: &Program, site: &Site, f: &Value, given: Option<&Value>) -> Result<Value, Problems> {
        let result = self.call(f, given).map_err(|e| program.explain(&e, site))?;
        returned(&result).map_err(|why| {
            let what = if given.is_some() { "a handler" } else { "an effect" };
            let message = format!("{what} of this `<{}>` returned an error: {why}", site.tag);
            program.at("unhandled-error", site, message)
        })
    }
}
