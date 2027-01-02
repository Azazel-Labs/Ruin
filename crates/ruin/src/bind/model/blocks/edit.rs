//! What's typed and picked in a control, written to what it shows: a value, a field of a record, or an item of a list
//! and its fields, however many lists that's in.
use super::*;
use crate::Change;
use crate::bind::model::{Origin, Part as Of};
use ruin_css::SetError;

/// What a control wrote in something that's given whole: `name`'s value at `path`, `2.count` for a list's third item.
#[derive(Clone, Debug)]
#[doc(hidden)]
pub struct Edit {
    pub name: String,
    pub path: Option<String>,
    /// For each list on the way, the fields that its `key` reads, as in [`Origin::key`].
    pub keys: Vec<Vec<Rc<str>>>,
}

impl Edit {
    /// What was written in `of`, which has the edit's name: for a list, its row, and the field in that.
    pub fn origin(&self, of: &Data) -> Origin {
        let path = self.path.as_deref().unwrap_or_default();
        let (first, rest) = path.split_once('.').unwrap_or((path, ""));
        let row = match of {
            Data::List(_) => first.parse().ok(),
            _ => None,
        };
        Origin {
            name: self.name.as_str().into(),
            row: row.unwrap_or_default(),
            part: match row {
                None => Of::Value(path.into()),
                Some(_) if rest.is_empty() => Of::Item,
                Some(_) => Of::Field(rest.into()),
            },
            key: row.and_then(|_| self.keys.first().cloned()).unwrap_or_default(),
        }
    }
}

/// Where what a control shows is.
struct At {
    to: To,
    /// Where it is in that: `2.count` for the third item's `count`.
    path: Option<String>,
    /// See [`Edit::keys`].
    keys: Vec<Vec<Rc<str>>>,
}

/// What a control shows is a part of.
enum To {
    /// A component's own value.
    Own(Var<Data>),
    /// What the model has by this name.
    Named(String, Source),
}

impl Env<'_> {
    /// Writes what the control of `op` holds to what it shows, when it's one that's written.
    pub(in crate::bind::model) fn write(&self, op: &Op, doc: &Document) {
        if let Some((name, field)) = op.written()
            && let Some(held) = op.held(doc, self.node)
        {
            self.write_name(doc, name, field, &held);
        }
    }

    pub(in crate::bind::model) fn write_name(&self, doc: &Document, name: &Name, field: Option<&str>, held: &Value) {
        let Some(at) = self.find(name, field) else {
            return;
        };
        let why = match self.put(&at, held) {
            Change::Failed(SetError::Gone) => "there's no record to put it in".to_owned(),
            Change::Failed(SetError::NotTaken) => match &at.to {
                To::Named(named, Source::List(_) | Source::Record(..)) => {
                    format!("write `Record::take` for what's in `{named}`, or take it with `on:edited`")
                }
                _ => "it isn't a single value, so show a field of it, or take it with `on:edited`".to_owned(),
            },
            // Text that isn't a number leaves a number as it was.
            _ => return,
        };
        let shown = path::spelled(name, field);
        let why = format!("`{{{{{shown}}}}}`: what's typed or picked here can't be written back: {why}");
        self.shared.problem(self.node, why);
        self.shared.keep_problems(doc);
    }

    /// Where what `name` shows is.
    fn find(&self, name: &Name, field: Option<&str>) -> Option<At> {
        let whole = |to| At {
            to,
            path: field.map(str::to_owned),
            keys: field.into_iter().flat_map(unkeyed).collect(),
        };
        match name.place.get() {
            Place::Model(slot) | Place::Optional(slot) => {
                let source = self.shared.names.borrow().at(slot).cloned()?;
                Some(whole(To::Named(name.to_string(), source)))
            }
            Place::Own(id, at) => Some(whole(To::Own(self.own(id, at)?.clone()))),
            Place::Item(depth) => {
                let row = self.row(depth)?;
                let list = match row.of {
                    None => {
                        let source = self.shared.names.borrow().at(row.scope.slot).cloned()?;
                        At {
                            to: To::Named(row.scope.list.to_string(), source),
                            path: None,
                            keys: Vec::new(),
                        }
                    }
                    // A list that's in something else, as it's read from around the row.
                    Some(list) => {
                        let around = Env {
                            item: row.outer.copied(),
                            ..*self
                        };
                        let (name, field) = expr::named(list, &around)?;
                        around.find(name, field)?
                    }
                };
                let At { to, path, mut keys } = list;
                keys.push(row.key.map(calls::item_fields).unwrap_or_default());
                let mut path = path.map_or_else(String::new, |list| list + ".");
                _ = write!(path, "{}", row.index);
                if let Some(field) = field {
                    _ = write!(path, ".{field}");
                    keys.extend(unkeyed(field));
                }
                Some(At {
                    to,
                    path: Some(path),
                    keys,
                })
            }
            Place::Index(_) | Place::Nowhere => None,
        }
    }

    /// Keeps what was written for [`Model::read_edits`], if anyone reads them.
    fn keep(&self, name: &str, at: &At) {
        if let Some(edits) = self.shared.edits.borrow_mut().as_mut() {
            edits.push(Edit {
                name: name.to_owned(),
                path: at.path.clone(),
                keys: at.keys.clone(),
            });
        }
    }

    fn put(&self, at: &At, held: &Value) -> Change {
        let path = at.path.as_deref();
        // Edits are taken outside any binding's run, so reading the value here makes no dependency.
        match &at.to {
            To::Own(var) => put(var, path, held),
            To::Named(name, Source::Data(var, _)) => {
                let did = put(var, path, held);
                if did.changed() {
                    self.keep(name, at);
                }
                did
            }
            To::Named(name, Source::Value { get, set }) if path.is_none() => {
                let changes = get().to_string() != held.to_string();
                if changes {
                    set(held);
                    self.keep(name, at);
                }
                Change::when(changes)
            }
            To::Named(_, Source::List(list)) => {
                let (row, field) = match path {
                    Some(path) => path.split_once('.').map_or((path, None), |(r, f)| (r, Some(f))),
                    None => return Change::Failed(SetError::NotTaken),
                };
                match row.parse() {
                    Ok(row) => list.take(row, field, held),
                    Err(_) => Change::Failed(SetError::NotTaken),
                }
            }
            To::Named(_, Source::Record(_, take)) => take(path, held),
            To::Named(..) => Change::Failed(SetError::NotTaken),
        }
    }
}

/// For each of `items[0]`'s places in a list, a key that has nothing in it.
fn unkeyed(field: &str) -> impl Iterator<Item = Vec<Rc<str>>> {
    field.split('.').filter(|step| path::is_row(step)).map(|_| Vec::new())
}

fn put(var: &Var<Data>, path: Option<&str>, held: &Value) -> Change {
    let did = var.peek_with(|data| data.takes(path, held));
    if did.changed() {
        var.update(|data| data.put(path, held));
    }
    did
}
