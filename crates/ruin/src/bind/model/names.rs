//! The model's names, each with a place of its own that markup reads it from: a page's expressions look their names
//! up once, when they're bound, and a value given to a name later is found where they look already.

use std::collections::HashMap;
use std::rc::Rc;

use super::{Data, List, Value};
use crate::Change;
use crate::bind::Var;

/// Where a name's source is, in [`Sources`]: its own for as long as the model is there, whether it has one or not.
pub(super) type Slot = u32;

/// Reads a record's field (`None`: the record itself).
type Field = dyn Fn(Option<&str>) -> Option<Value>;

/// Writes one.
type Take = dyn Fn(Option<&str>, &Value) -> Change;

#[derive(Clone)]
pub(super) enum Source {
    Value {
        get: Rc<dyn Fn() -> Value>,
        set: Rc<dyn Fn(&Value)>,
    },
    Record(Rc<Field>, Rc<Take>),
    List(Rc<dyn List>),
    /// A value, a record or a list, whichever it holds now.
    Data(Var<Data>, Rc<dyn List>),
}

#[derive(Default)]
pub(super) struct Sources {
    slots: Vec<Option<Source>>,
    names: HashMap<String, Slot>,
    given: u64,
}

impl Sources {
    /// `name`'s place, which it has from now on.
    pub fn slot(&mut self, name: &str) -> Slot {
        if let Some(&slot) = self.names.get(name) {
            return slot;
        }
        let slot = self.slots.len() as Slot;
        self.slots.push(None);
        self.names.insert(name.to_owned(), slot);
        slot
    }

    pub fn at(&self, slot: Slot) -> Option<&Source> {
        self.slots.get(slot as usize)?.as_ref()
    }

    pub fn get(&self, name: &str) -> Option<&Source> {
        self.at(*self.names.get(name)?)
    }

    /// Gives `name` a source, and says whether it had none.
    pub fn give(&mut self, name: &str, source: Source) -> bool {
        let slot = self.slot(name);
        self.given += 1;
        self.slots[slot as usize].replace(source).is_none()
    }

    /// How many times a name was given a source, or lost it.
    pub fn given(&self) -> u64 {
        self.given
    }

    #[cfg(feature = "script")]
    pub fn take(&mut self, name: &str) {
        let slot = self.slot(name);
        self.given += 1;
        self.slots[slot as usize] = None;
    }

    /// The names that have a source.
    pub fn names(&self) -> impl Iterator<Item = &String> {
        self.names
            .iter()
            .filter(|&(_, &slot)| self.at(slot).is_some())
            .map(|(name, _)| name)
    }
}
