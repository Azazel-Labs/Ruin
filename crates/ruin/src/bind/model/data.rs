//! Values whose shape is known only as the program runs: what a script or a C host gives a [`Model`].

use std::borrow::Cow;
use std::rc::Rc;

#[cfg(doc)]
use super::Model;
use super::{List, Record, Value, path};
use crate::Change;
use crate::bind::Var;
use ruin_css::SetError;

/// A value, a list or a record, as JSON has them: for values that come from a script, another language or a file
/// rather than a Rust type of your own. [`Model::data`] names one for markup.
///
/// ```
/// use ruin::bind::Data;
///
/// let shop = Data::List(vec![
///     Data::map([("name", "Lamp".into()), ("price", 12.0.into())]),
///     Data::map([("name", "Rope".into()), ("price", 3.0.into())]),
/// ]);
/// ```
#[derive(Clone, Debug, PartialEq, Default)]
pub enum Data {
    /// Nothing: shown as no text, and false in a condition.
    #[default]
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    List(Vec<Data>),
    Map(Vec<(String, Data)>),
}

impl Data {
    /// A record of these fields.
    pub fn map<N: Into<String>>(fields: impl IntoIterator<Item = (N, Data)>) -> Data {
        Data::Map(fields.into_iter().map(|(n, v)| (n.into(), v)).collect())
    }

    /// It as JSON: what `json(...)` in markup gives. A number JSON has no way to write is `null`.
    pub(super) fn to_json(&self) -> String {
        fn write(d: &Data, out: &mut String) {
            match d {
                Data::List(l) => {
                    out.push('[');
                    for (i, d) in l.iter().enumerate() {
                        if i > 0 {
                            out.push(',');
                        }
                        write(d, out);
                    }
                    out.push(']');
                }
                Data::Map(m) => {
                    out.push('{');
                    for (i, (name, d)) in m.iter().enumerate() {
                        if i > 0 {
                            out.push(',');
                        }
                        out.push_str(&crate::dom::json::string(name));
                        out.push(':');
                        write(d, out);
                    }
                    out.push('}');
                }
                Data::Str(s) => out.push_str(&crate::dom::json::string(s)),
                Data::Num(n) if n.is_finite() => out.push_str(&n.to_string()),
                Data::Bool(b) => out.push_str(&b.to_string()),
                Data::Num(_) | Data::Null => out.push_str("null"),
            }
        }
        let mut out = String::new();
        write(self, &mut out);
        out
    }

    /// Field `name` of a record that has it.
    pub fn get(&self, name: &str) -> Option<&Data> {
        match self {
            Data::Map(fields) => fields.iter().find(|(n, _)| n == name).map(|(_, v)| v),
            _ => None,
        }
    }

    /// The field at `path`: its name, or `value.price` for a field of a field. A field with the whole of it as its name
    /// goes first, as a host may give it so.
    /// An item of a list is at its index, `2.price`.
    #[doc(hidden)]
    pub fn at(&self, path: &str) -> Option<&Data> {
        self.step(path).or_else(|| {
            let (first, rest) = self.first_step(path);
            self.step(first)?.at(rest?)
        })
    }

    /// The first step of `path` from here, and what's left of it. A record's field can have a dot in its own name.
    #[doc(hidden)]
    pub fn first_step<'p>(&self, path: &'p str) -> (&'p str, Option<&'p str>) {
        if self.step(path).is_some() {
            return (path, None);
        }
        let mut splits = path.match_indices('.').map(|(i, _)| (&path[..i], Some(&path[i + 1..])));
        let first = splits.clone().next().unwrap_or((path, None));
        splits.find(|(step, _)| self.step(step).is_some()).unwrap_or(first)
    }

    fn step(&self, name: &str) -> Option<&Data> {
        match self {
            Data::List(items) => items.get(name.parse::<usize>().ok()?),
            _ => self.get(name),
        }
    }

    pub(super) fn field_or_all(&self, field: Option<&str>) -> Option<&Data> {
        field.map_or(Some(self), |path| self.at(path))
    }

    /// What's at `field`, or for `items.length`, how many are in the list.
    pub(super) fn read(&self, field: Option<&str>) -> Option<Cow<'_, Data>> {
        self.field_or_all(field).map(Cow::Borrowed).or_else(|| {
            let (of, name) = field.map(|f| f.rsplit_once('.').map_or((None, f), |(of, name)| (Some(of), name)))?;
            match self.field_or_all(of)? {
                Data::List(items) if name == path::LENGTH => Some(Cow::Owned(Data::Num(items.len() as f64))),
                _ => None,
            }
        })
    }

    // An explicit null selects a fallback. For a required read it counts
    // as supplied and displays as empty text. Only an absent key warns.
    pub(super) fn present(&self, field: Option<&str>, required: bool) -> Option<Value> {
        let value = self.read(field)?;
        (required || !matches!(*value, Data::Null)).then(|| value.shown())
    }

    /// Whether [`present`](Self::present), of what may be there, is still `was`, without making it.
    pub(super) fn is_present(data: Option<&Data>, required: bool, was: Option<&Value>) -> bool {
        match (data, was) {
            (None, was) => was.is_none(),
            (Some(Data::Null), was) if !required => was.is_none(),
            (Some(Data::Str(s)), Some(Value::Str(v))) => **v == **s,
            (Some(Data::Str(_)), _) => false,
            (Some(d), was) => was == Some(&d.shown()),
        }
    }

    pub(super) fn writable(&self, path: Option<&str>) -> bool {
        let d = path.map_or(Some(self), |p| self.at(p));
        matches!(d, Some(Data::Null | Data::Bool(_) | Data::Num(_) | Data::Str(_)))
    }

    pub(super) fn at_mut(&mut self, path: &str) -> Option<&mut Data> {
        if self.step(path).is_some() {
            return self.step_mut(path);
        }
        let (first, rest) = self.first_step(path);
        self.step_mut(first)?.at_mut(rest?)
    }

    fn step_mut(&mut self, name: &str) -> Option<&mut Data> {
        match self {
            Data::List(items) => items.get_mut(name.parse::<usize>().ok()?),
            Data::Map(fields) => fields.iter_mut().find(|(n, _)| n == name).map(|(_, v)| v),
            _ => None,
        }
    }

    /// What [`put`](Self::put) would do.
    pub(super) fn takes(&self, path: Option<&str>, value: &Value) -> Change {
        match self.field_or_all(path) {
            Some(Data::List(_) | Data::Map(_)) => Change::Failed(SetError::NotTaken),
            // `1.` is still 1, and `-` is no number yet.
            Some(Data::Num(n)) => Change::when(value.num().is_finite() && value.num() != *n),
            Some(d) => Change::when(d.shown().to_string() != value.to_string()),
            None => match self.field_or_all(path.and_then(|p| p.rsplit_once('.')).map(|(of, _)| of)) {
                Some(Data::Map(_)) => Change::when(!value.to_string().is_empty()),
                _ => Change::Failed(SetError::Gone),
            },
        }
    }

    /// Takes what a control holds at `path`. A record gets a field it didn't have.
    pub(super) fn put(&mut self, path: Option<&str>, value: &Value) {
        let Some(path) = path else {
            return self.take(value);
        };
        if let Some(d) = self.at_mut(path) {
            return d.take(value);
        }
        let (of, name) = path
            .rsplit_once('.')
            .map_or((None, path), |(of, name)| (Some(of), name));
        let into = match of {
            Some(of) => self.at_mut(of),
            None => Some(self),
        };
        if let Some(of) = into {
            of.set(name, value.clone().into());
        }
    }

    /// What's at `path`, and the value itself for an empty one.
    fn part(&self, path: &str) -> Option<&Data> {
        if path.is_empty() { Some(self) } else { self.at(path) }
    }

    /// Sets field `name` of a record, or of [`Data::Null`], which becomes one. False for anything else.
    pub fn set(&mut self, name: &str, value: Data) -> bool {
        if *self == Data::Null {
            *self = Data::Map(Vec::new());
        }
        let Data::Map(fields) = self else { return false };
        match fields.iter_mut().find(|(n, _)| n == name) {
            Some((_, v)) => *v = value,
            None => fields.push((name.to_owned(), value)),
        }
        true
    }

    /// What an expression sees: a list is how many records it has, as a list's name is, a record is true, and nothing is
    /// no text.
    #[doc(hidden)]
    pub fn shown(&self) -> Value {
        match self {
            Data::Bool(b) => Value::Bool(*b),
            Data::Num(n) => Value::Num(*n),
            Data::Str(s) => Value::from(s.as_str()),
            Data::List(l) => Value::Num(l.len() as f64),
            Data::Null => Value::from(""),
            // So that `{{if enemy}}` is whether there is one.
            Data::Map(_) => Value::Bool(true),
        }
    }

    /// Takes what a control holds, keeping the kind it had: a slider bound to a number writes a number. Text that
    /// isn't a number leaves a number alone.
    pub(super) fn take(&mut self, value: &Value) {
        *self = match self {
            Data::Num(_) => match value.num() {
                n if n.is_finite() => Data::Num(n),
                _ => return,
            },
            Data::Bool(_) => Data::Bool(value.truthy()),
            _ => Data::from(value.clone()),
        };
    }
}

impl Record for Data {
    fn field(&self, name: &str) -> Option<Value> {
        self.read(Some(name)).map(|d| d.shown())
    }

    fn value(&self) -> Value {
        self.shown()
    }
}

impl List for Var<Data> {
    fn stamp(&self) -> (u32, u64) {
        Var::stamp(self)
    }

    fn len(&self) -> usize {
        self.with(|d| match d {
            Data::List(l) => l.len(),
            _ => 0,
        })
    }

    fn item(&self, i: usize, field: Option<&str>, required: bool) -> Option<Value> {
        self.peek_with(|d| record(d, i)?.present(field, required))
    }

    fn data(&self, i: usize, field: Option<&str>) -> Option<Data> {
        self.peek_with(|d| record(d, i)?.read(field).map(Cow::into_owned))
    }

    fn is_item(&self, i: usize, field: Option<&str>, required: bool, was: Option<&Value>) -> bool {
        self.peek_with(|d| Data::is_present(record(d, i).and_then(|r| r.read(field)).as_deref(), required, was))
    }

    fn is_data(&self, i: usize, field: Option<&str>, was: Option<&Data>) -> bool {
        self.peek_with(|d| record(d, i).and_then(|r| r.read(field)).as_deref() == was)
    }
}

fn record(list: &Data, i: usize) -> Option<&Data> {
    match list {
        Data::List(l) => l.get(i),
        _ => None,
    }
}

impl From<Value> for Data {
    fn from(v: Value) -> Data {
        match v {
            Value::Bool(b) => Data::Bool(b),
            Value::Num(n) => Data::Num(n),
            Value::Str(s) => Data::Str(s.as_ref().to_owned()),
        }
    }
}

impl From<bool> for Data {
    fn from(b: bool) -> Data {
        Data::Bool(b)
    }
}

impl From<f64> for Data {
    fn from(n: f64) -> Data {
        Data::Num(n)
    }
}

impl From<i32> for Data {
    fn from(n: i32) -> Data {
        Data::Num(n.into())
    }
}

impl From<&str> for Data {
    fn from(s: &str) -> Data {
        Data::Str(s.to_owned())
    }
}

impl From<String> for Data {
    fn from(s: String) -> Data {
        Data::Str(s)
    }
}

impl From<Vec<Data>> for Data {
    fn from(l: Vec<Data>) -> Data {
        Data::List(l)
    }
}

/// Where what was row `row` of the list `drawn` is in the list as it is `now`. `None` when it's gone. `key` has the fields
/// that the list's `data-key` reads ([`Origin::key`](super::Origin::key)): with some, they alone say which item is which.
#[doc(hidden)]
pub fn find_row<K: AsRef<str>>(drawn: &[Data], now: &[Data], row: usize, key: &[K]) -> Option<usize> {
    let was = drawn.get(row)?;
    let is_it = |d: &Data| {
        if key.is_empty() {
            return same(d, was);
        }
        key.iter().all(|k| match (d.part(k.as_ref()), was.part(k.as_ref())) {
            (Some(a), Some(b)) => same(a, b),
            (a, b) => a.is_none() && b.is_none(),
        })
    };
    if !key.is_empty() {
        // Of several with that key, it's the one in its row in a list that's as it was drawn. When they have moved, or
        // another of them is there now, nothing says which it is.
        let places = |list: &[Data]| (0..list.len()).filter(|&i| is_it(&list[i])).collect::<Vec<_>>();
        let twins = places(drawn);
        if twins.len() > 1 {
            let there = now.get(row)?;
            let another = !same(there, was) && twins.iter().any(|&i| i != row && same(&drawn[i], there));
            return (places(now) == twins && !another).then_some(row);
        }
        let mut matches = now.iter().enumerate().filter(|(_, record)| is_it(record));
        let (index, _) = matches.next()?;
        return matches.next().is_none().then_some(index);
    }
    // The nearest, when several unkeyed records are alike.
    let beside = |by| [row.checked_sub(by), Some(row + by)].into_iter().flatten();
    let found = (0..=row.max(now.len())).find_map(|by| beside(by).find(|&i| now.get(i).is_some_and(is_it)));
    if found.is_some() {
        return found;
    }
    // It changed where it is, unless what's there now is another.
    let there = now.get(row)?;
    (!drawn.iter().any(|d| same(d, there)) && resembles(there, was)).then_some(row)
}

/// Where what was at `path` in `drawn` is in what that is `now`: its lists' rows can be elsewhere. `None` when one is gone.
/// `keys` are as [`Edit::keys`](super::Edit::keys).
#[doc(hidden)]
pub fn find_path(mut drawn: &Data, mut now: &Data, path: &str, keys: &[Vec<Rc<str>>]) -> Option<String> {
    let (mut found, mut keys, mut left) = (Vec::new(), keys.iter(), Some(path));
    while let Some(path) = left {
        let (step, rest) = drawn.first_step(path);
        left = rest;
        let at = match (drawn, now, step.parse()) {
            (Data::List(was), Data::List(is), Ok(row)) => {
                let key = keys.next().map_or(&[][..], Vec::as_slice);
                find_row(was, is, row, key)?.to_string()
            }
            (Data::List(_), _, Ok(_)) => return None,
            _ => step.to_owned(),
        };
        drawn = drawn.at(step).unwrap_or(&Data::Null);
        now = now.at(&at).unwrap_or(&Data::Null);
        found.push(at);
    }
    Some(found.join("."))
}

/// Whether a record that's in the place of another can be the same one, changed: at least half of its fields are as they
/// were. A cheaper lamp is, and a bell isn't. A value with no fields can be.
fn resembles(a: &Data, b: &Data) -> bool {
    let (Data::Map(a), Data::Map(b)) = (a, b) else {
        return true;
    };
    let kept = a.iter().zip(b).filter(|((n, a), (m, b))| n == m && same(a, b)).count();
    kept * 2 >= a.len()
}

/// Whether two values are the same, one that isn't a number (NaN) being itself.
fn same(a: &Data, b: &Data) -> bool {
    match (a, b) {
        (Data::Num(a), Data::Num(b)) => a == b || a.is_nan() && b.is_nan(),
        (Data::List(a), Data::List(b)) => a.len() == b.len() && a.iter().zip(b).all(|(a, b)| same(a, b)),
        (Data::Map(a), Data::Map(b)) => {
            a.len() == b.len() && a.iter().zip(b).all(|((n, a), (m, b))| n == m && same(a, b))
        }
        _ => a == b,
    }
}
