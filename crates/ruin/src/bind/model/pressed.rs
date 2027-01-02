//! What a handler of several steps reads of the list's record that was pressed.

use std::collections::HashMap;
use std::rc::Rc;

use super::calls::Calls;
use super::expr::{self, Expr, Name, Names, Place};
use super::{Data, Env, Translation, Value};

/// The names of `env`, with the records of the rows it's in as they were when this was made. The rest, such as a
/// component's own values, are as they are when they're read.
pub(super) struct Pressed<'a> {
    env: &'a Env<'a>,
    /// What each place in the steps that reads a record had, by that place.
    records: HashMap<*const Name, (Option<Value>, Option<Data>)>,
}

impl<'a> Pressed<'a> {
    pub fn new(steps: &[Rc<Calls>], env: &'a Env<'a>) -> Pressed<'a> {
        let mut records = HashMap::new();
        for e in steps.iter().flat_map(|s| &s.args) {
            expr::walk(e, &mut |e| {
                if let Expr::Name(name, field) = e
                    && let Place::Item(depth) = name.place.get()
                    && let Some(row) = env.row(depth)
                {
                    let (i, field) = (row.index, field.as_deref());
                    let value = row.list.item(i, field, name.required_field.get());
                    records.insert(std::ptr::from_ref(name), (value, row.list.data(i, field)));
                }
            });
        }
        Pressed { env, records }
    }

    fn record(&self, name: &Name) -> Option<&(Option<Value>, Option<Data>)> {
        self.records.get(&std::ptr::from_ref(name))
    }
}

impl Names for Pressed<'_> {
    fn value(&self, name: &Name, field: Option<&str>) -> Option<Value> {
        match self.record(name) {
            Some((value, _)) => self.env.checked(name, field, value.clone()),
            None => self.env.value(name, field),
        }
    }

    fn data(&self, name: &Name, field: Option<&str>) -> Data {
        match self.record(name) {
            Some((_, data)) => self.env.checked(name, field, data.clone()).unwrap_or_default(),
            None => self.env.data(name, field),
        }
    }

    fn call(&self, name: &str, site: u32, args: Vec<Data>, from: &[Expr]) -> Value {
        self.env.call(name, site, args, from)
    }

    fn translate(&self, request: Translation<'_>) -> Option<String> {
        self.env.translate(request)
    }
}
