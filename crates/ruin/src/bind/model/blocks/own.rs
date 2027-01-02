//! A component's own values, `<template name="fold-out" state="open: false">`: each one on the page has its own.
use super::*;
use live::Fragment;
use props::input_of;

/// What a template's `state` declares.
pub(in crate::bind::model) struct Own {
    id: u32,
    /// What each starts as, which can read the component's inputs.
    starts: Vec<Option<Expr>>,
}

/// The values of a component on the page, inside those of the ones around it.
pub(in crate::bind::model) struct Kept<'a> {
    outer: Option<&'a Kept<'a>>,
    id: u32,
    values: Rc<[Var<Data>]>,
}

impl Kept<'_> {
    pub(in crate::bind::model) fn find(&self, id: u32) -> Option<&[Var<Data>]> {
        if self.id == id {
            return Some(&self.values);
        }
        self.outer?.find(id)
    }
}

impl Model {
    /// The own values of the component whose template this model reads.
    pub(super) fn own(&self) -> Option<Rc<Own>> {
        self.component.as_ref()?.own.get().cloned()
    }

    /// Reads the `state` of the template `def`, for its call at `host`. The names are then the component's own.
    pub(super) fn declare(
        &mut self,
        doc: &Document,
        host: NodeId,
        def: NodeId,
        scope: Option<&Scope>,
    ) -> Result<(), String> {
        let (Some(src), Some(component)) = (doc.attr(def, "state"), self.component.clone()) else {
            return Ok(());
        };
        let at = |why: String| format!("`state` at {}: {why}", doc.written_at(def).unwrap_or_default());
        let sites = &self.shared.sites;
        let id = sites.replace(sites.get().wrapping_add(1));
        let mut starts = vec![];
        let mut names = vec![];
        for (name, start) in expr::state(src, sites).map_err(|e| at(e.to_string()))? {
            if !Self::is_name(&name) || names.contains(&name) {
                return Err(at(format!("`{name}` can't be used twice or as a name")));
            }
            if self.props.as_ref().is_some_and(|p| input_of(p, &name).is_some()) {
                let tag = doc.attr(def, "name").unwrap_or_default();
                return Err(format!(
                    "`{name}` is one of `<{tag}>`'s own values, so it can't be passed"
                ));
            }
            let start = start
                .map(|mut e| {
                    self.resolve(&mut e)?;
                    self.check(doc, host, &e, scope)?;
                    Ok(e)
                })
                .transpose()
                .map_err(at)?;
            starts.push(start);
            names.push(name);
        }
        let props = Rc::make_mut(self.props.get_or_insert_with(Rc::default));
        for (i, name) in names.into_iter().enumerate() {
            let own = Name::local(&*name, 0);
            own.place.set(Place::Own(id, i as u32));
            props.insert(name, Input::new(Expr::Name(own, None)));
        }
        _ = component.own.set(Rc::new(Own { id, starts }));
        Ok(())
    }

    /// Reads the `name = value` of an `on:EVENT`.
    pub(in crate::bind::model) fn set_own(
        &self,
        doc: &Document,
        node: NodeId,
        event: &str,
        name: &str,
        mut value: Expr,
        scope: Option<&Scope>,
    ) -> Result<Rc<Calls>, String> {
        let own = self.component.as_ref().and_then(|c| c.own.get());
        let target = self.props.as_ref().and_then(|p| p.get(name)).map(|i| &i.value);
        let Some((Expr::Name(target, None), own)) = target.zip(own) else {
            return Err(self.not_own(name));
        };
        let Place::Own(id, at) = target.place.get() else {
            return Err(self.not_own(name));
        };
        // One that the caller gave is the caller's to change.
        if id != own.id {
            return Err(self.not_own(name));
        }
        self.resolve(&mut value)?;
        self.check(doc, node, &value, scope)?;
        Ok(Rc::new(Calls {
            event: event.into(),
            does: Does::Set(id, at),
            args: vec![value],
        }))
    }

    fn not_own(&self, name: &str) -> String {
        if self.component.is_some() {
            format!(
                "`{name}` isn't the component's own: start it on the template, as in `state=\"{name}: false\"`, or \
                 `emit` an event for the page to change its value"
            )
        } else {
            format!("only a component's own values are set here, so call a handler that changes `{name}`")
        }
    }
}

impl Env<'_> {
    /// Writes what the control of `op` holds to the component's own value it shows. Whether it shows one.
    pub(super) fn write_own(&self, op: &Op, doc: &Document) -> bool {
        let Some(var) = op.own().and_then(|(id, at)| self.own(id, at)) else {
            return false;
        };
        if let Some(held) = op.held(doc, self.node)
            && var.with(|d| d.shown().to_string() != held.to_string())
        {
            var.update(|d| d.take(&held));
        }
        true
    }
}

impl Fragment {
    /// The component's own values, which start now if it has just come.
    pub(super) fn keep<'a>(&mut self, own: &Own, env: &Env<'a>) -> Kept<'a> {
        let sibling = &env.shared.added;
        let values = match self.own.take().filter(|old| old.len() == own.starts.len()) {
            None => own
                .starts
                .iter()
                .map(|e| sibling.sibling(e.as_ref().map_or(Data::Null, |e| expr::argument(e, env))))
                .collect(),
            // A front end's component that was mounted again follows other bindings, with the values it had.
            Some(old) if old.iter().any(|v| !std::ptr::eq(v.runtime(), sibling.runtime())) => {
                old.iter().map(|v| sibling.sibling(v.peek())).collect()
            }
            Some(old) => old,
        };
        self.own = Some(Rc::clone(&values));
        Kept {
            outer: env.own,
            id: own.id,
            values,
        }
    }

    pub(super) fn kept<'a>(&self, own: Option<&Own>, outer: Option<&'a Kept<'a>>) -> Option<Kept<'a>> {
        Some(Kept {
            outer,
            id: own?.id,
            values: self.own.clone()?,
        })
    }
}
