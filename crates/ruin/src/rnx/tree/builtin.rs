//! The components that are Ruin's own: `<Provide>`, `<Fragment>`, `<Portal>` and `<ErrorBoundary>`.

use std::cell::Cell;
use std::collections::HashSet;
use std::rc::Rc;
use std::sync::Arc;

use ruin::NodeId;
use rune::runtime::{Object, Protocol, VmError};
use rune::{Any, ContextError, Module, Value};

use super::{Build, Shown, Sort, reason, returned};
use crate::rnx::hooks::{Provided, Ref, is_function};
use crate::rnx::markup::Site;
use crate::rnx::node::{Call, Child, shown, wrong};
use crate::rnx::page;
use crate::rnx::report::Problems;
use crate::rnx::value::{text_of, value};

/// What's in a `<Portal>`, which goes elsewhere in the page.
pub(in crate::rnx) struct Portal {
    pub id: u32,
    pub site: Arc<Site>,
    pub to: Target,
    pub inside: Vec<Shown>,
}

/// Where a `<Portal>` has its content, after what's there already.
pub(in crate::rnx) enum Target {
    Body,
    Id(String),
    /// The element that's in the ref once the page is told.
    Ref(Ref),
    Node(NodeId),
    /// What's given is `()`, so it isn't in the page.
    Nowhere,
}

/// What went wrong in an `<ErrorBoundary>`, which its `fallback` is given.
#[derive(Any, Clone)]
#[rune(item = ::ruin, name = Caught)]
pub(in crate::rnx) struct Caught {
    message: String,
    /// What the `Err` has, or `()` for a mistake that Rune found.
    value: Value,
    /// That mistake, which the page's maker still hears of.
    pub problems: Option<Problems>,
    /// Set for what's in the boundary to be tried again.
    again: Rc<Cell<bool>>,
    changed: Rc<Cell<bool>>,
}

/// How far a build was at a boundary, to go back to when what's in it fails.
struct Mark {
    ran: usize,
    touched: usize,
    lists: usize,
    well: usize,
    warnings: Problems,
    depth: usize,
    users: Vec<Arc<str>>,
}

pub(in crate::rnx) fn install(m: &mut Module) -> Result<(), ContextError> {
    m.ty::<Caught>()?;
    m.field_function(&Protocol::GET, "message", |c: &Caught| c.message.clone())?;
    m.field_function(&Protocol::GET, "value", |c: &Caught| c.value.clone())?;
    m.associated_function("reset", |c: &Caught| {
        c.again.set(true);
        c.changed.set(true);
    })?;
    Ok(())
}

impl Caught {
    pub fn new(problems: Problems, changed: Rc<Cell<bool>>) -> Caught {
        let (message, value, problems) = match &problems.returned {
            Some(why) => (reason(why), why.clone(), None),
            None => {
                let first = problems.list.first().map(|d| d.message.to_string());
                (first.unwrap_or_default(), value(()), Some(problems))
            }
        };
        Caught {
            message,
            value,
            problems,
            again: Rc::default(),
            changed,
        }
    }

    pub fn is_over(&self) -> bool {
        self.again.get()
    }
}

impl Target {
    fn of(given: Option<&Value>) -> Result<Target, VmError> {
        let Some(given) = given else { return Ok(Target::Body) };
        if let Some(id) = text_of(given) {
            return Ok(Target::Id(id.strip_prefix('#').unwrap_or(&id).to_owned()));
        }
        if let Ok(r) = given.borrow_ref::<Ref>() {
            return Ok(Target::Ref(r.clone()));
        }
        if let Some(node) = page::element(given) {
            return Ok(Target::Node(node));
        }
        if let Ok(option) = given.borrow_ref::<Option<Value>>() {
            return option.clone().map_or(Ok(Target::Nowhere), |v| Target::of(Some(&v)));
        }
        if given.into_unit().is_ok() {
            return Ok(Target::Nowhere);
        }
        let what = "an element's `id`, or what `use_ref()` made and an element has as its `ref`";
        Err(wrong("to", what, given))
    }
}

impl Build<'_> {
    pub(super) fn built_in(
        &mut self,
        call: &Call,
        parent: u32,
        index: usize,
        context: Option<&Rc<Provided>>,
        out: &mut Vec<Shown>,
    ) -> Result<(), Problems> {
        let site = &call.site;
        let id = self.id(parent, index, call.key.as_ref(), Sort::BuiltIn(site.tag.clone()), site);
        let prop = |name: &str| {
            let props = call.props.borrow_ref::<Object>().ok()?;
            props.get(name).cloned()
        };
        let inside = prop("children").map_or(Ok(Child::Nothing), |v| shown(v, &format!("`<{}>`", site.tag)));
        let inside = inside.map_err(|e| self.program.explain(&e, site))?;
        match &*site.tag {
            "Provide" => {
                let provided = Rc::new(Provided {
                    values: call.props.clone(),
                    outer: context.cloned(),
                });
                self.expand(&inside, id, 0, Some(&provided), out)
            }
            "Portal" => {
                let to = Target::of(prop("to").as_ref());
                let to = to.map_err(|e| self.program.explain(&e, site))?;
                let mut there = vec![];
                self.expand(&inside, id, 0, context, &mut there)?;
                out.push(Shown::Portal(Portal {
                    id,
                    site: site.clone(),
                    to,
                    inside: there,
                }));
                Ok(())
            }
            "ErrorBoundary" => self.boundary(site, &inside, prop("fallback"), id, context, out),
            _ => self.expand(&inside, id, 0, context, out),
        }
    }

    /// Shows `inside`, or when something in it fails, `fallback`, until that's reset.
    fn boundary(
        &mut self,
        site: &Arc<Site>,
        inside: &Child,
        fallback: Option<Value>,
        id: u32,
        context: Option<&Rc<Provided>>,
        out: &mut Vec<Shown>,
    ) -> Result<(), Problems> {
        let known = self.tree.caught.get(&id).filter(|c| !c.is_over()).cloned();
        let caught = match known {
            Some(caught) => caught,
            None => {
                let mark = self.mark();
                let mut made = vec![];
                let outer = self.boundary.replace(id);
                let result = self.expand(inside, id, 0, context, &mut made);
                self.boundary = outer;
                let Err(problems) = result else {
                    made.into_iter().for_each(|shown| add(out, shown));
                    self.well.push(id);
                    return Ok(());
                };
                // A mistake in a file that was just saved leaves the page as it was, here too.
                if self.tree.moved && self.tree.well.contains(&id) && problems.returned.is_none() {
                    return Err(problems);
                }
                self.back_to(mark);
                let caught = Caught::new(problems, self.tree.changed.clone());
                self.caught.push((id, caught.clone()));
                caught
            }
        };
        let fallback = match fallback {
            None => {
                let message = "`<ErrorBoundary>` needs `fallback`, which is what it shows instead";
                return Err(self.program.at("missing-prop", site, message.into()));
            }
            Some(f) if is_function(&f) => {
                let made = self.tree.takes.call(&f, Some(&value(caught)));
                let made = made.map_err(|e| self.program.explain(&e, site))?;
                returned(&made).map_err(|why| {
                    let message = format!(
                        "the `fallback` of this `<ErrorBoundary>` returned an error: {}",
                        reason(&why)
                    );
                    self.program.at("unhandled-error", site, message)
                })?
            }
            Some(shown) => shown,
        };
        let fallback = shown(fallback, "`fallback`").map_err(|e| self.program.explain(&e, site))?;
        self.expand(&fallback, id, 1, context, out)
    }

    fn mark(&self) -> Mark {
        Mark {
            ran: self.ran.len(),
            touched: self.touched.len(),
            lists: self.lists.len(),
            well: self.well.len(),
            warnings: self.warnings.clone(),
            depth: self.depth,
            users: self.users.clone(),
        }
    }

    /// What was built since `mark` isn't in the page after all.
    fn back_to(&mut self, mark: Mark) {
        self.ran.truncate(mark.ran);
        self.lists.truncate(mark.lists);
        self.well.truncate(mark.well);
        self.warnings = mark.warnings;
        self.depth = mark.depth;
        self.users = mark.users;
        let touched: HashSet<u32> = self.touched.drain(mark.touched..).collect();
        for (id, seen) in self.tree.places.values_mut() {
            if touched.contains(id) {
                *seen = 0;
            }
        }
        self.caught.retain(|(id, _)| !touched.contains(id));
    }
}

/// Adds `shown` to what's there: texts side by side are one in the page.
pub(super) fn add(out: &mut Vec<Shown>, shown: Shown) {
    match (out.last_mut(), shown) {
        (Some(Shown::Text(before)), Shown::Text(text)) => *before = format!("{before}{text}").into(),
        (_, shown) => out.push(shown),
    }
}
