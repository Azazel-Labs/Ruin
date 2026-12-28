//! The program's lists and maps, as markup goes through them with `data-for`.

use std::any::Any;
use std::collections::{BTreeMap, HashMap, VecDeque};
use std::hash::BuildHasher;

use super::{Bind, Data};

/// What's at `path` in `of`, in its own type: `of` itself for none, or `value.price`.
pub(super) fn own_at(of: &dyn Bind, path: &str) -> Option<Box<dyn Any>> {
    if path.is_empty() {
        return of.own();
    }
    let (first, rest) = path.split_once('.').unwrap_or((path, ""));
    let i = of.fields().iter().position(|f| *f == first)?;
    own_at(of.field(i)?, rest)
}

/// Gives `Self`'s values one at a time, for the types a list can have.
macro_rules! lists {
    ($([$($g:tt)*] $t:ty),* $(,)?) => {$(
        impl<$($g)*> Bind for $t {
            fn data(&self) -> Data {
                Data::List(self.iter().map(T::data).collect())
            }
            fn is(&self, data: &Data) -> bool {
                let Data::List(rows) = data else { return false };
                self.len() == rows.len() && self.iter().zip(rows).all(|(v, d)| v.is(d))
            }
            fn own_row(&self, i: usize, path: &str) -> Option<Box<dyn Any>> {
                own_at(self.iter().nth(i)?, path)
            }
        }
    )*};
}
lists!([T: Bind] &[T], [T: Bind] Vec<T>, [T: Bind] VecDeque<T>, [T: Bind, const N: usize] [T; N]);

/// A map is a list of its entries: records of a `key` and a `value`.
const KEY: &str = "key";
const VALUE: &str = "value";

fn entry((key, value): (&impl Bind, &impl Bind)) -> Data {
    Data::Map(vec![(KEY.to_owned(), key.data()), (VALUE.to_owned(), value.data())])
}

fn is_entry((key, value): (&impl Bind, &impl Bind), data: &Data) -> bool {
    matches!(data, Data::Map(had) if matches!(&had[..], [(_, k), (_, v)] if key.is(k) && value.is(v)))
}

fn own_entry((key, value): (&impl Bind, &impl Bind), path: &str) -> Option<Box<dyn Any>> {
    let (first, rest) = path.split_once('.').unwrap_or((path, ""));
    match first {
        KEY => own_at(key, rest),
        VALUE => own_at(value, rest),
        _ => None,
    }
}

impl<K: Bind, V: Bind> Bind for BTreeMap<K, V> {
    fn data(&self) -> Data {
        Data::List(self.iter().map(entry).collect())
    }
    fn is(&self, data: &Data) -> bool {
        let Data::List(rows) = data else { return false };
        self.len() == rows.len() && self.iter().zip(rows).all(|(e, d)| is_entry(e, d))
    }
    fn own_row(&self, i: usize, path: &str) -> Option<Box<dyn Any>> {
        own_entry(self.iter().nth(i)?, path)
    }
}

/// A `HashMap`'s entries in the order of their keys, as it has no order of its own.
fn in_order<K: Ord, V, S>(map: &HashMap<K, V, S>) -> Vec<(&K, &V)> {
    let mut entries: Vec<_> = map.iter().collect();
    entries.sort_unstable_by_key(|(k, _)| *k);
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
    fn own_row(&self, i: usize, path: &str) -> Option<Box<dyn Any>> {
        own_entry(*in_order(self).get(i)?, path)
    }
}
