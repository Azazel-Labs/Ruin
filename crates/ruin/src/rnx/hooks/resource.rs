//! `use_resource`: something that's loaded for a component, with whether it's there yet.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;

use rune::runtime::{Protocol, VmError};
use rune::{Any, ContextError, Module, Value};

use super::{Hook, Snap, is_building, is_function, result, scoped};
use crate::rnx::markup::Site;
use crate::rnx::program::Program;
use crate::rnx::report::Problems;
use crate::rnx::value::value;

/// What `use_resource` gives. Every copy is the same one.
#[derive(Any, Clone)]
#[rune(item = ::ruin)]
pub(in crate::rnx) struct Resource(Rc<Loaded>);

struct Loaded {
    /// What was loaded last, which stays while it's loaded again.
    value: RefCell<Option<Value>>,
    error: RefCell<Option<Value>>,
    is_loading: Cell<bool>,
    /// Whether it was asked to load again.
    again: Cell<bool>,
    /// Tells the page that it's from something else now.
    changed: Rc<Cell<bool>>,
}

impl Resource {
    /// What was loaded, or why it wasn't. Code that panicked is told of as well, as anywhere.
    pub fn finish(&self, program: &Program, site: &Arc<Site>, loaded: Result<Value, VmError>) -> Result<(), Problems> {
        self.0.is_loading.set(false);
        self.0.changed.set(true);
        let (loaded, problem) = match loaded {
            Ok(v) => {
                let said = v
                    .borrow_ref::<Result<Value, Value>>()
                    .map(|r| r.clone())
                    .unwrap_or_else(|_| Ok(v.clone()));
                (said, Ok(()))
            }
            Err(e) => (Err(value(e.to_string())), Err(program.explain(&e, site))),
        };
        match loaded {
            Ok(v) => {
                *self.0.value.borrow_mut() = Some(v);
                *self.0.error.borrow_mut() = None;
            }
            Err(why) => *self.0.error.borrow_mut() = Some(why),
        }
        problem
    }

    fn change(&self, what: &str, f: impl FnOnce(&Loaded)) -> Result<(), VmError> {
        if is_building() {
            return Err(VmError::panic(format!(
                "a resource is {what} in a handler or an effect, and not while the page is built from it"
            )));
        }
        f(&self.0);
        self.0.changed.set(true);
        Ok(())
    }
}

/// It's an effect that runs the function, and puts what comes of it into what this returns.
pub(super) fn use_resource(name: &str, args: &[Value]) -> Result<Value, VmError> {
    let [load, depends] = args else { return Err(takes()) };
    if !is_function(load) {
        return Err(takes());
    }
    let depends = Some(Snap::all(depends, "use_resource")?);
    scoped("use_resource", |s| {
        let id = s.id(name);
        let (before, end, into) = match s.hooks.kept.remove(&id) {
            Some(Hook::Effect {
                depends,
                end,
                into: Some(into),
                ..
            }) => (depends, end, into),
            _ => {
                let loaded = Loaded {
                    value: RefCell::default(),
                    error: RefCell::default(),
                    is_loading: Cell::new(false),
                    again: Cell::new(false),
                    changed: s.changed.clone(),
                };
                (None, None, Resource(Rc::new(loaded)))
            }
        };
        let again = into.0.again.replace(false);
        if (again || before != depends) && !s.hooks.due.contains(&id) {
            s.hooks.due.push(id.clone());
        }
        if s.hooks.due.contains(&id) {
            into.0.is_loading.set(true);
        }
        let hook = Hook::Effect {
            depends,
            run: load.clone(),
            end,
            into: Some(into.clone()),
        };
        s.hooks.kept.insert(id, hook);
        Ok(value(into))
    })
}

fn takes() -> VmError {
    VmError::panic(
        "`use_resource` takes a function that loads it, and a list of what that depends on: `use_resource(|| load(id), \
         [id])`, or `[]` to load it once",
    )
}

pub(super) fn install(m: &mut Module) -> Result<(), ContextError> {
    m.ty::<Resource>()?;
    m.field_function(&Protocol::GET, "value", |r: &Resource| r.0.value.borrow().clone())?;
    m.field_function(&Protocol::GET, "error", |r: &Resource| r.0.error.borrow().clone())?;
    m.field_function(&Protocol::GET, "loading", |r: &Resource| r.0.is_loading.get())?;
    m.associated_function("reload", |r: &Resource| {
        result(r.change("loaded again", |loaded| loaded.again.set(true)))
    })?;
    m.associated_function("set", |r: &Resource, to: Value| {
        result(r.change("changed", |loaded| {
            *loaded.value.borrow_mut() = Some(to);
            *loaded.error.borrow_mut() = None;
        }))
    })?;
    Ok(())
}
