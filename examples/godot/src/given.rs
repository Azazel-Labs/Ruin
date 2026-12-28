//! The game's own values behind those that the page shows. Markup knows numbers, texts, lists and records, which is less
//! than Godot has: an int isn't a float there, and a Dictionary is one that the game holds too. So a function or a
//! handler is given what the game gave, not what the page made of it.

use std::collections::HashMap;

use godot::builtin::VariantType;
use godot::global::is_same;
use godot::prelude::*;
use ruin::bind::{Data, Origin, Part, Var, find_row};

/// Every value of the page's, by its name.
#[derive(Default)]
pub struct AllGiven(HashMap<String, Given>);

impl AllGiven {
    pub fn get(&self, name: &str) -> Option<&Given> {
        self.0.get(name)
    }

    pub fn get_mut(&mut self, name: &str) -> Option<&mut Given> {
        self.0.get_mut(name)
    }

    pub fn insert(&mut self, name: &str, given: Given) {
        self.0.insert(name.to_owned(), given);
    }

    /// Has the page show what the game gave since the last frame.
    pub fn show(&mut self) {
        for given in self.0.values_mut() {
            given.show();
        }
    }

    /// Each value's version, to find what `typed` finds.
    pub fn versions(&self) -> HashMap<String, u64> {
        self.0.iter().map(|(n, g)| (n.clone(), g.var.version())).collect()
    }

    /// What the user changed since the `versions` before. It goes before what the game gave earlier in the frame.
    pub fn typed(&mut self, before: &HashMap<String, u64>) -> Vec<(String, Data)> {
        let mut typed = Vec::new();
        for (name, given) in &mut self.0 {
            if before.get(name) != Some(&given.var.version()) {
                given.next = None;
                typed.push((name.clone(), given.var.peek()));
            }
        }
        typed
    }

    /// The arguments of a function, `args`, which are `from` these values.
    pub fn shown(&self, args: &[Data], from: &[Option<Origin>]) -> VarArray {
        let one = |(i, arg)| self.of(from, i).map_or_else(|| plain(arg), |(g, o)| g.shown(arg, o));
        args.iter().enumerate().map(one).collect()
    }

    /// The arguments of a handler. `None` when one is an item, or the row of one, that its list no longer has.
    pub fn pressed(&self, args: &[Data], from: &[Option<Origin>]) -> Option<VarArray> {
        let one = |(i, arg)| {
            self.of(from, i)
                .map_or_else(|| Some(plain(arg)), |(g, o)| g.pressed(arg, o))
        };
        args.iter().enumerate().map(one).collect()
    }

    /// The value that argument `i` is from, and where in it.
    fn of<'a>(&self, from: &'a [Option<Origin>], i: usize) -> Option<(&Given, &'a Origin)> {
        let origin = from.get(i)?.as_ref()?;
        Some((self.0.get(&*origin.name)?, origin))
    }
}

/// A value that the game gave the page.
pub struct Given {
    /// What the page has of it.
    pub var: Var<Data>,
    /// The game's: its own Array, say, which it may have changed since. None for a list or a record that a follower made
    /// for the page, which isn't the game's.
    own: Option<Variant>,
    /// Of a list of the game's, what each row was when the page was given it.
    rows: Vec<Variant>,
    /// What the game gave since the last frame, and its rows. The page is given it with the next one, so that until then a
    /// press is of what was drawn.
    next: Option<(Data, Vec<Variant>)>,
}

impl Given {
    /// `value`, by the game or a `follower`, and what makes a variable of the page's of it.
    pub fn new(value: Variant, follower: bool, var: impl FnOnce(Data) -> Var<Data>) -> Given {
        let (data, own, rows) = read(value, follower);
        Given {
            var: var(data),
            own,
            rows,
            next: None,
        }
    }

    /// Another value, for the next frame.
    pub fn set(&mut self, value: Variant, follower: bool) {
        let (data, own, rows) = read(value, follower);
        self.own = own;
        self.next = Some((data, rows));
    }

    /// Has the page show what the game gave last.
    pub fn show(&mut self) {
        let Some((data, rows)) = self.next.take() else { return };
        self.rows = rows;
        if self.var.with(|old| *old != data) {
            self.var.set(data);
        }
    }

    /// What the game gave, or what the user made of it since, as the same type.
    pub fn value(&self) -> Variant {
        match (&self.next, &self.own) {
            (Some(_), Some(own)) => own.clone(),
            (Some((data, _)), None) => to_variant(data),
            (None, Some(own)) => self.var.with(|data| like(data, Some(own.clone()))),
            (None, None) => self.var.with(to_variant),
        }
    }

    /// `arg`, which is `from` this and as it's shown.
    fn shown(&self, arg: &Data, from: &Origin) -> Variant {
        let row = || self.rows.get(from.row);
        match &from.part {
            Part::Row => plain(arg),
            Part::Item => like(arg, row().cloned()),
            Part::Field(path) => like(arg, row().and_then(|r| at(r, path))),
            Part::Value(path) => like(arg, self.own.as_ref().and_then(|own| at(own, path))),
        }
    }

    /// `arg` as it was drawn when it was pressed: the item itself, wherever in its list it is by now.
    fn pressed(&self, arg: &Data, from: &Origin) -> Option<Variant> {
        let whole = matches!(arg, Data::Map(_) | Data::List(_));
        let path = match &from.part {
            Part::Row if self.rows.is_empty() => return Some(plain(arg)),
            Part::Row => None,
            // A plain value is itself, wherever it came from.
            Part::Value(_) => return Some(self.shown(arg, from)),
            _ if !whole || self.rows.is_empty() => return Some(self.shown(arg, from)),
            Part::Item => Some(""),
            Part::Field(path) => Some(&**path),
        };
        let now = rows_of(self.own.as_ref()?)?;
        let row = self.row_now(&now, from.row)?;
        match path {
            Some(path) => at(&now[row], path),
            None => Some(int(row)),
        }
    }

    /// Where what was drawn as row `row` is in the game's list, `now`.
    fn row_now(&self, now: &[Variant], row: usize) -> Option<usize> {
        let was = self.rows.get(row)?;
        let is_it = |i: usize| now.get(i).is_some_and(|v| is_same(v, was));
        let most = row.max(now.len());
        let nearest = (0..=most).find_map(|by| {
            let both = [row.checked_sub(by), Some(row + by)];
            both.into_iter().flatten().find(|&i| is_it(i))
        });
        if nearest.is_some() {
            return nearest;
        }
        let same_things = matches!(
            was.get_type(),
            VariantType::DICTIONARY | VariantType::ARRAY | VariantType::OBJECT
        ) && self.still_there(now);
        self.var.with(|drawn| {
            let Data::List(drawn) = drawn else { return None };
            if !same_things {
                // A list that's made anew each time: by what its rows say.
                let now: Vec<Data> = now.iter().map(|v| to_data(v, 1)).collect();
                return find_row(drawn, &now, row);
            }
            // It's gone, unless the game put another Dictionary in its place that says nearly the same.
            let there = now.get(row)?;
            let another = self.rows.iter().any(|r| is_same(r, there));
            (!another && find_row(&drawn[row..=row], &[to_data(there, 1)], 0).is_some()).then_some(row)
        })
    }

    /// Whether the game's list is of the same things that were drawn. A few of them say so.
    fn still_there(&self, now: &[Variant]) -> bool {
        let some = self.rows.iter().step_by(self.rows.len() / 8 + 1);
        some.into_iter().any(|was| now.iter().any(|v| is_same(v, was)))
    }
}

/// What the page has of a value, what's kept of it, and its rows.
fn read(value: Variant, follower: bool) -> (Data, Option<Variant>, Vec<Variant>) {
    match rows_of(&value) {
        Some(rows) => {
            let data = Data::List(rows.iter().map(|v| to_data(v, 1)).collect());
            if follower {
                (data, None, Vec::new())
            } else {
                (data, Some(value), rows)
            }
        }
        None => {
            let own = !follower || value.get_type() != VariantType::DICTIONARY;
            (to_data(&value, 0), own.then_some(value), Vec::new())
        }
    }
}

/// What's at `path` in a value: a key, or `value.price` for one in a Dictionary of it.
fn at(value: &Variant, path: &str) -> Option<Variant> {
    if path.is_empty() {
        return Some(value.clone());
    }
    if value.get_type() != VariantType::DICTIONARY {
        return None;
    }
    let fields: AnyDictionary = value.to();
    if let Some(field) = fields.get(&path.to_variant()) {
        return Some(field);
    }
    let (first, rest) = path.split_once('.')?;
    at(&fields.get(&first.to_variant())?, rest)
}

/// `data` as what it `was` for the game: its own value if that's what it still is, and else one of the same type.
fn like(data: &Data, was: Option<Variant>) -> Variant {
    let Some(was) = was else { return plain(data) };
    match (data, was.get_type()) {
        (Data::Map(_), VariantType::DICTIONARY) => was,
        (Data::List(_), _) if rows_of(&was).is_some() => was,
        _ if to_data(&was, 0) == *data => was,
        (Data::Num(n), VariantType::FLOAT) => n.to_variant(),
        _ => plain(data),
    }
}

/// `data` with nothing to say what it was: a number with no fraction is an int, as it is when it's written in a script.
fn plain(data: &Data) -> Variant {
    match data {
        Data::Num(n) if n.fract() == 0.0 && n.abs() < 9.0e15 => (*n as i64).to_variant(),
        data => to_variant(data),
    }
}

fn int(n: usize) -> Variant {
    i64::try_from(n).unwrap_or(-1).to_variant()
}

/// How deep a value's arrays and dictionaries go. Markup reads a list, its records and their fields; an Array can
/// have itself in it.
const DEEPEST: usize = 8;

/// The elements of an Array of any kind.
fn rows_of(value: &Variant) -> Option<Vec<Variant>> {
    fn each<T: ToGodot>(all: &[T]) -> Vec<Variant> {
        all.iter().map(ToGodot::to_variant).collect()
    }
    Some(match value.get_type() {
        // Whatever its elements' type.
        VariantType::ARRAY => value.to::<AnyArray>().iter_shared().collect(),
        VariantType::PACKED_INT32_ARRAY => each(value.to::<PackedInt32Array>().as_slice()),
        VariantType::PACKED_INT64_ARRAY => each(value.to::<PackedInt64Array>().as_slice()),
        VariantType::PACKED_FLOAT32_ARRAY => each(value.to::<PackedFloat32Array>().as_slice()),
        VariantType::PACKED_FLOAT64_ARRAY => each(value.to::<PackedFloat64Array>().as_slice()),
        VariantType::PACKED_STRING_ARRAY => each(value.to::<PackedStringArray>().as_slice()),
        _ => return None,
    })
}

/// What a page can show of a value.
pub fn to_data(value: &Variant, depth: usize) -> Data {
    match value.get_type() {
        VariantType::NIL => Data::Null,
        VariantType::BOOL => Data::Bool(value.to()),
        VariantType::INT => Data::Num(value.to::<i64>() as f64),
        VariantType::FLOAT => Data::Num(value.to()),
        VariantType::DICTIONARY | VariantType::ARRAY if depth == DEEPEST => Data::Null,
        VariantType::DICTIONARY => {
            let fields: AnyDictionary = value.to();
            Data::map(
                fields
                    .iter_shared()
                    .map(|(k, v)| (k.stringify().to_string(), to_data(&v, depth + 1))),
            )
        }
        _ => match rows_of(value) {
            Some(rows) => Data::List(rows.iter().map(|v| to_data(v, depth + 1)).collect()),
            None => Data::Str(value.stringify().to_string()),
        },
    }
}

/// A value for a follower, which knows itself what type each is: its numbers are floats.
pub fn to_variant(value: &Data) -> Variant {
    match value {
        Data::Null => Variant::nil(),
        Data::Bool(b) => b.to_variant(),
        Data::Num(n) => n.to_variant(),
        Data::Str(s) => s.to_variant(),
        Data::List(all) => all.iter().map(to_variant).collect::<VarArray>().to_variant(),
        Data::Map(fields) => {
            let mut out = VarDictionary::new();
            for (name, v) in fields {
                out.set(name.as_str(), &to_variant(v));
            }
            out.to_variant()
        }
    }
}
