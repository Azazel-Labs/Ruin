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

/// Where what was row `row` of the list `drawn` is in the list as it is `now`. `None` when it's gone.
pub(super) fn find_row(drawn: &[Data], now: &[Data], row: usize) -> Option<usize> {
    let was = drawn.get(row)?;
    let is_it = |i: &usize| now.get(*i).is_some_and(|d| same(d, was));
    if is_it(&row) {
        return Some(row);
    }
    // The nearest, when several are alike.
    let beside = |by| [row.checked_sub(by), Some(row + by)];
    if let Some(moved) = (1..=row.max(now.len())).find_map(|by| beside(by).into_iter().flatten().find(is_it)) {
        return Some(moved);
    }
    // It changed where it is, unless what's there now is another.
    let there = now.get(row)?;
    (!drawn.iter().any(|d| same(d, there)) && resembles(there, was)).then_some(row)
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
