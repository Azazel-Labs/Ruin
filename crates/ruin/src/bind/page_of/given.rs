//! What a method is given when markup calls it, `buy(item)`: a value, or an item of the program's own.

use std::any::Any;
use std::cell::Cell;

use super::Data;

/// A clone of one of the program's own, in its own type.
#[doc(hidden)]
pub type Own = Option<Box<dyn Any>>;

/// An argument of a handler.
#[doc(hidden)]
pub struct Given {
    /// As the page has it.
    pub data: Data,
    /// For what's whole, a struct: a clone of the program's own, if it can be cloned.
    pub own: Option<Cell<Own>>,
}

/// What an argument is made of.
#[doc(hidden)]
pub trait Gives {
    fn data(&self) -> &Data;

    /// The program's own that it shows, the first time it's asked for.
    fn own(&self) -> Own {
        None
    }

    /// Whether it was from a list of the program's, whether or not it could be cloned.
    fn is_item(&self) -> bool {
        false
    }
}

impl Gives for Data {
    fn data(&self) -> &Data {
        self
    }
}

impl Gives for Given {
    fn data(&self) -> &Data {
        &self.data
    }
    fn own(&self) -> Own {
        self.own.as_ref()?.take()
    }
    fn is_item(&self) -> bool {
        self.own.is_some()
    }
}

/// What's wrong with an argument that a method can't take.
#[doc(hidden)]
pub fn wrong(given: Option<&impl Gives>, takes: &str) -> String {
    let what = match given.map(Gives::data) {
        None | Some(Data::Null) => "nothing",
        Some(Data::Map(_)) => "a whole item",
        Some(Data::List(_)) => "a list",
        Some(d) => return format!("was given {:?}, and takes a `{takes}`", d.shown()),
    };
    let why = match given {
        Some(g) if !matches!(g.data(), Data::Map(_)) => "",
        Some(_) if NUMBERS.contains(&takes) => {
            ". For its row, name it, `data-for=\"item, row in items\"`, and give it `row`"
        }
        Some(g) if g.is_item() => ". A method can take an item as its own type, when that has `#[derive(Clone)]`",
        Some(_) => ". Give it the item's fields, such as `item.name`",
        None => "",
    };
    format!("was given {what}, and takes a `{takes}`{why}")
}

const NUMBERS: [&str; 12] = [
    "usize", "u8", "u16", "u32", "u64", "isize", "i8", "i16", "i32", "i64", "f32", "f64",
];
