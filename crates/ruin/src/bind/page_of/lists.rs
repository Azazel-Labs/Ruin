//! The program's lists and maps, as markup goes through them with `{{for …}}`.

use ruin_css::sort::Sort as _;
use std::collections::{BTreeMap, HashMap, VecDeque};
use std::hash::BuildHasher;

use super::{Bind, Data, Own, Value, same};

/// What's at `path` in `of`, in its own type: `of` itself for none, or `value.price`.
pub(super) fn own_at(of: &dyn Bind, path: &str) -> Own {
    if path.is_empty() {
        return of.own();
    }
    let (first, rest) = path.split_once('.').unwrap_or((path, ""));
    if let Ok(row) = first.parse() {
        return of.own_row(row, rest);
    }
    let i = of.fields().iter().position(|f| *f == first)?;
    own_at(of.field(i)?, rest)
}

/// Has what's at `path` in `of` become `value`: `of` itself for none, `name`, or `2.count` for the third row's `count`.
pub(super) fn take_at(of: &mut dyn Bind, path: &str, value: &Value) -> bool {
    if path.is_empty() {
        return of.take(value);
    }
    let (first, rest) = path.split_once('.').unwrap_or((path, ""));
    if let Ok(row) = first.parse() {
        return of.take_row(row, rest, value);
    }
    let i = of.fields().iter().position(|f| same(f, first));
    i.and_then(|i| of.field_mut(i)).is_some_and(|f| take_at(f, rest, value))
}

/// Gives `Self`'s values one at a time, for the types a list can have.
macro_rules! lists {
    (mut $([$($g:tt)*] $t:ty),*) => {
        $(lists!(@ [$($g)*] $t {
            fn take_row(&mut self, i: usize, path: &str, value: &Value) -> bool {
                self.iter_mut().nth(i).is_some_and(|row| take_at(row, path, value))
            }
        });)*
    };
    ([$($g:tt)*] $t:ty) => { lists!(@ [$($g)*] $t {}); };
    (@ [$($g:tt)*] $t:ty { $($take:item)* }) => {
        impl<$($g)*> Bind for $t {
            fn data(&self) -> Data {
                Data::List(self.iter().map(T::data).collect())
            }
            fn is(&self, data: &Data) -> bool {
                let Data::List(rows) = data else { return false };
                self.len() == rows.len() && self.iter().zip(rows).all(|(v, d)| v.is(d))
            }
            fn own_row(&self, i: usize, path: &str) -> Own {
                own_at(self.iter().nth(i)?, path)
            }
            $($take)*
        }
    };
}
lists!([T: Bind] &[T]);
lists!(mut [T: Bind] Vec<T>, [T: Bind] VecDeque<T>, [T: Bind, const N: usize] [T; N]);

/// A map is a list of its entries: records of a `key` and a `value`.
const KEY: &str = "key";
const VALUE: &str = "value";

fn entry((key, value): (&impl Bind, &impl Bind)) -> Data {
    Data::Map(vec![(KEY.to_owned(), key.data()), (VALUE.to_owned(), value.data())])
}

fn is_entry((key, value): (&impl Bind, &impl Bind), data: &Data) -> bool {
    matches!(data, Data::Map(had) if matches!(&had[..], [(_, k), (_, v)] if key.is(k) && value.is(v)))
}

fn own_entry((key, value): (&impl Bind, &impl Bind), path: &str) -> Own {
    let (first, rest) = path.split_once('.').unwrap_or((path, ""));
    match first {
        KEY => own_at(key, rest),
        VALUE => own_at(value, rest),
        _ => None,
    }
}

/// An entry's value can change. Its key is where it is.
fn take_entry(of: Option<&mut impl Bind>, path: &str, value: &Value) -> bool {
    let (first, rest) = path.split_once('.').unwrap_or((path, ""));
    first == VALUE && of.is_some_and(|v| take_at(v, rest, value))
}

impl<K: Bind, V: Bind> Bind for BTreeMap<K, V> {
    fn data(&self) -> Data {
        Data::List(self.iter().map(entry).collect())
    }
    fn is(&self, data: &Data) -> bool {
        let Data::List(rows) = data else { return false };
        self.len() == rows.len() && self.iter().zip(rows).all(|(e, d)| is_entry(e, d))
    }
    fn own_row(&self, i: usize, path: &str) -> Own {
        own_entry(self.iter().nth(i)?, path)
    }
    fn take_row(&mut self, i: usize, path: &str, value: &Value) -> bool {
        take_entry(self.values_mut().nth(i), path, value)
    }
}

/// A `HashMap`'s entries in the order of their keys, as it has no order of its own.
fn in_order<K: Ord, V, S>(map: &HashMap<K, V, S>) -> Vec<(&K, &V)> {
    let mut entries: Vec<_> = map.iter().collect();
    entries.order_by_key(|(k, _)| *k);
    entries
}

impl<K: Bind + Ord, V: Bind, S: BuildHasher> Bind for HashMap<K, V, S> {
    fn data(&self) -> Data {
        Data::List(in_order(self).into_iter().map(entry).collect())
    }
    fn is(&self, data: &Data) -> bool {
        let Data::List(rows) = data else { return false };
        self.len() == rows.len() && in_order(self).into_iter().zip(rows).all(|(e, d)| is_entry(e, d))
    }
    fn own_row(&self, i: usize, path: &str) -> Own {
        own_entry(*in_order(self).get(i)?, path)
    }
    fn take_row(&mut self, i: usize, path: &str, value: &Value) -> bool {
        let mut entries: Vec<_> = self.iter_mut().collect();
        entries.order_by_key(|(k, _)| *k);
        take_entry(entries.into_iter().nth(i).map(|(_, v)| v), path, value)
    }
}
