//! What goes between a page and the app: values, and what went wrong.

use std::collections::HashMap;
use std::fmt;

use ruin::bind::Data;

/// A value that a page's markup reads or gives.
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum Value {
    /// Shown as no text.
    Nothing,
    Bool {
        value: bool,
    },
    Number {
        value: f64,
    },
    Text {
        value: String,
    },
    /// What `data-for="item in name"` copies its element for.
    List {
        items: Vec<Value>,
    },
    /// What `{{name.field}}` reads.
    Record {
        fields: HashMap<String, Value>,
    },
}

impl From<Value> for Data {
    fn from(v: Value) -> Data {
        match v {
            Value::Nothing => Data::Null,
            Value::Bool { value } => Data::Bool(value),
            Value::Number { value } => Data::Num(value),
            Value::Text { value } => Data::Str(value),
            Value::List { items } => Data::List(items.into_iter().map(Data::from).collect()),
            Value::Record { fields } => {
                let mut fields: Vec<_> = fields.into_iter().map(|(k, v)| (k, Data::from(v))).collect();
                // A map has no order, and the same record has to be equal to itself the next time.
                fields.sort_by(|a, b| a.0.cmp(&b.0));
                Data::Map(fields)
            }
        }
    }
}

impl From<&Data> for Value {
    fn from(d: &Data) -> Value {
        match d {
            Data::Null => Value::Nothing,
            Data::Bool(value) => Value::Bool { value: *value },
            Data::Num(value) => Value::Number { value: *value },
            Data::Str(value) => Value::Text { value: value.clone() },
            Data::List(items) => Value::List {
                items: items.iter().map(Value::from).collect(),
            },
            Data::Map(fields) => Value::Record {
                fields: fields.iter().map(|(k, v)| (k.clone(), Value::from(v))).collect(),
            },
        }
    }
}

/// Where what was drawn as row `row` of the list `drawn` is in the list as it is `now`, or none when it's gone: for a
/// language that can't tell by its own objects. `key` is the origin's: with one, an item is the one with the same key,
/// whatever else changed. Without, it's found by what its fields say, and one that changed where it is counts as the same
/// while at least half of them are as they were.
#[uniffi::export]
pub fn find_row(drawn: Vec<Value>, now: Vec<Value>, row: u32, key: Vec<String>) -> Option<u32> {
    let data = |values: Vec<Value>| values.into_iter().map(Data::from).collect::<Vec<_>>();
    ruin::bind::find_row(&data(drawn), &data(now), row as usize, &key).map(|row| row as u32)
}

/// What went wrong with a page.
#[derive(Clone, Debug, PartialEq, uniffi::Error)]
pub enum PageError {
    /// The page's file couldn't be read.
    Unreadable { reason: String },
    /// Its markup asks for something it can't have.
    Markup { reason: String },
    /// No element has this id.
    NoElement { id: String },
    /// No row of the list with this id has this key.
    NoRow { list: String, key: String },
    /// It was asked for something it can't do now.
    NotNow { reason: String },
    /// Something it was given can't be used.
    Unusable { reason: String },
    /// The app's own function or handler failed.
    App { reason: String },
}

impl fmt::Display for PageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PageError::NoElement { id } => write!(f, "the page has no element with the id {id:?}"),
            PageError::NoRow { list, key } => write!(f, "the list {list:?} has no row with the key {key:?}"),
            PageError::Unreadable { reason }
            | PageError::Markup { reason }
            | PageError::NotNow { reason }
            | PageError::Unusable { reason }
            | PageError::App { reason } => f.write_str(reason),
        }
    }
}

impl std::error::Error for PageError {}

impl From<uniffi::UnexpectedUniFFICallbackError> for PageError {
    fn from(e: uniffi::UnexpectedUniFFICallbackError) -> PageError {
        PageError::App { reason: e.reason }
    }
}
