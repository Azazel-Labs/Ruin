//! Values whose shape is known only as the program runs: what a script or a C host gives a [`Model`].

#[cfg(doc)]
use super::Model;
use super::{List, Record, Value};
use crate::bind::Var;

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

    /// Field `name` of a record that has it.
    pub fn get(&self, name: &str) -> Option<&Data> {
        match self {
            Data::Map(fields) => fields.iter().find(|(n, _)| n == name).map(|(_, v)| v),
            _ => None,
        }
    }

    /// The field at `path`: its name, or `value.price` for a field of a field. A field with the whole of it as its name
    /// goes first, as a host may give it so.
    pub(in crate::bind) fn at(&self, path: &str) -> Option<&Data> {
        self.get(path).or_else(|| {
            let (first, rest) = path.split_once('.')?;
            self.get(first)?.at(rest)
        })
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
    pub(in crate::bind) fn shown(&self) -> Value {
        match self {
            Data::Bool(b) => Value::Bool(*b),
            Data::Num(n) => Value::Num(*n),
            Data::Str(s) => Value::from(s.as_str()),
            Data::List(l) => Value::Num(l.len() as f64),
            Data::Null => Value::from(""),
            // So that `data-if="enemy"` is whether there is one.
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
        self.at(name).map(Data::shown)
    }

    fn value(&self) -> Value {
        self.shown()
    }
}

impl List for Var<Data> {
    fn len(&self) -> usize {
        self.with(|d| match d {
            Data::List(l) => l.len(),
            _ => 0,
        })
    }

    fn item(&self, i: usize, field: Option<&str>) -> Value {
        self.with(|d| match d {
            Data::List(l) => l.get(i).and_then(|r| match field {
                Some(f) => r.field(f),
                None => Some(r.value()),
            }),
            _ => None,
        })
        .unwrap_or_else(|| Value::from(""))
    }

    fn data(&self, i: usize, field: Option<&str>) -> Data {
        let whole = |d: &Data| {
            let Data::List(l) = d else { return None };
            match field {
                Some(f) => l.get(i)?.at(f).cloned(),
                None => l.get(i).cloned(),
            }
        };
        self.with(whole).unwrap_or_default()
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
