//! The game's own values behind those that the page shows. Markup knows numbers, texts, lists and records, which is less
//! than Godot has: an int isn't a float there, and a Dictionary is one that the game holds too. So a function or a
//! handler is given what the game gave, not what the page made of it.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use godot::builtin::VariantType;
use godot::global::is_same;
use godot::prelude::*;
use ruin::bind::{Data, Edit, Origin, Part, Var, find_row};

use crate::by_name::is_thing;
use crate::edits::{Typed, put, put_at};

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

    /// What the user changed, of the model's `edits`. It goes before what the game gave earlier in the frame.
    pub fn typed(&mut self, edits: Vec<Edit>) -> Vec<Typed> {
        let typed = |edit: Edit| {
            let given = self.0.get_mut(&edit.name)?;
            let Some(path) = &edit.path else {
                given.next = None;
                return Some(Typed::Whole(edit.name, given.var.peek()));
            };
            let part = |of: &Data| Some(Typed::Part(edit.origin(of), of.at(path)?.clone()));
            given.var.with(part)
        };
        edits.into_iter().filter_map(typed).collect()
    }

    /// Sets what was typed in a part of a value in the game's own, which is `now` by now if it's known. Returns what has it
    /// then, when Godot copies such a value, for whoever gave it. A script's setter may use the page, so `all` is let go of
    /// while it runs.
    pub fn put(all: &RefCell<AllGiven>, from: &Origin, value: &Data, now: Option<Variant>) -> Option<Variant> {
        let (own, key, rest) = {
            let mut all = all.borrow_mut();
            let given = all.get_mut(&from.name)?;
            if let Some(now) = now {
                given.is_now(now);
            }
            given.place(from)?
        };
        let wrote = match key {
            Some(key) => put_at(&own, &key, &rest, value),
            None => put(&own, &rest, value),
        };
        let mut all = all.borrow_mut();
        let given = all.get_mut(&from.name)?;
        if given.own.as_ref().is_some_and(|now| is_same(now, &own)) {
            // As the game has it now: what was typed, or what a setter made of it.
            let wanted = given.wanted.clone();
            given.set(wrote.clone().unwrap_or(own), wanted);
        }
        wrote.filter(|v| !is_thing_of_its_own(v))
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

/// What of a value is for the page.
#[derive(Clone)]
pub enum Wanted {
    /// All of it: what `set_data` was given.
    All,
    /// All of it, but it isn't the game's own: a follower made it for the page.
    Made,
    /// What the page names of a script's own.
    Named(Rc<Named>),
}

/// What a page names of a value.
#[derive(Default)]
pub struct Named {
    fields: Vec<Field>,
    /// Whether it goes through it with `{{for …}}`, as it can a Dictionary's entries.
    pub listed: bool,
}

/// `price`, or `value.price`, with each part as a Dictionary has it and as an object does.
struct Field {
    path: String,
    keys: Vec<(Variant, StringName)>,
}

impl Named {
    pub fn add(&mut self, path: &str) {
        if self.fields.iter().all(|f| f.path != path) {
            let keys = path.split('.').map(|k| (k.to_variant(), StringName::from(k)));
            self.fields.push(Field {
                path: path.to_owned(),
                keys: keys.collect(),
            });
        }
    }

    /// The rows of a list, or a Dictionary's entries where the page goes through them.
    fn rows(&self, value: &Variant) -> Option<Vec<Variant>> {
        if !self.listed || value.get_type() != VariantType::DICTIONARY {
            return rows_of(value);
        }
        let entry = |(key, value): (Variant, Variant)| {
            let mut entry = VarDictionary::new();
            entry.set("key", &key);
            entry.set("value", &value);
            entry.to_variant()
        };
        Some(value.to::<AnyDictionary>().iter_shared().map(entry).collect())
    }

    /// A row, or what isn't a list.
    fn row(&self, value: &Variant) -> Data {
        if !is_thing(value) {
            return if value.get_type() == VariantType::OBJECT {
                Data::Null
            } else {
                to_data(value, 1)
            };
        }
        let field = |f: &Field| {
            let found = f
                .keys
                .iter()
                .try_fold(value.clone(), |of, (key, name)| part(&of, key, name));
            let data = match found {
                // It's there, which is all that markup can say of it.
                Some(v) if v.get_type() == VariantType::OBJECT => {
                    if is_thing(&v) {
                        Data::Map(Vec::new())
                    } else {
                        Data::Null
                    }
                }
                Some(v) => to_data(&v, 2),
                None => Data::Null,
            };
            (f.path.clone(), data)
        };
        Data::Map(self.fields.iter().map(field).collect())
    }
}

impl Wanted {
    fn rows(&self, value: &Variant) -> Option<Vec<Variant>> {
        match self {
            Wanted::Named(named) => named.rows(value),
            _ => rows_of(value),
        }
    }

    fn row(&self, value: &Variant) -> Data {
        match self {
            Wanted::Named(named) => named.row(value),
            _ => to_data(value, 1),
        }
    }

    /// What the page has of a value, what's kept of it, and its rows.
    fn read(&self, value: Variant) -> (Data, Option<Variant>, Vec<Variant>) {
        let made = matches!(self, Wanted::Made);
        match self.rows(&value) {
            Some(rows) => {
                let data = Data::List(rows.iter().map(|v| self.row(v)).collect());
                if made {
                    (data, None, Vec::new())
                } else {
                    (data, Some(value), rows)
                }
            }
            None => {
                let data = match self {
                    Wanted::Named(named) => named.row(&value),
                    _ => to_data(&value, 0),
                };
                let own = !made || value.get_type() != VariantType::DICTIONARY;
                (data, own.then_some(value), Vec::new())
            }
        }
    }
}

/// A value that the game gave the page.
pub struct Given {
    /// What the page has of it.
    pub var: Var<Data>,
    wanted: Wanted,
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
    /// What's `wanted` of `value`, and what makes a variable of the page's of it.
    pub fn new(value: Variant, wanted: Wanted, var: impl FnOnce(Data) -> Var<Data>) -> Given {
        let (data, own, rows) = wanted.read(value);
        Given {
            var: var(data),
            wanted,
            own,
            rows,
            next: None,
        }
    }

    /// Another value, for the next frame.
    pub fn set(&mut self, value: Variant, wanted: Wanted) {
        let (data, own, rows) = wanted.read(value);
        (self.own, self.wanted) = (own, wanted);
        self.next = Some((data, rows));
    }

    /// The game's own is `value` by now, which the page isn't given yet: what's pressed is looked for in it.
    pub fn is_now(&mut self, value: Variant) {
        self.own = Some(value);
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
        let now = self.wanted.rows(self.own.as_ref()?)?;
        let row = self.row_now(&now, from.row, &from.key)?;
        match path {
            Some(path) => at(&now[row], path),
            None => Some(int(row)),
        }
    }

    /// Where what was typed `from` a control goes: the game's own value, the key of the item in it, and the path from there.
    fn place(&self, from: &Origin) -> Option<(Variant, Option<Variant>, String)> {
        let own = self.own.clone()?;
        let path = match &from.part {
            Part::Value(path) => return Some((own, None, path.to_string())),
            Part::Field(path) => &**path,
            Part::Item => "",
            Part::Row => return None,
        };
        let now = self.wanted.rows(&own)?;
        // By what it is first: what the page has is changed already, so a key that was typed in finds another.
        let same = self.rows.get(from.row).filter(|was| is_thing_of_its_own(was));
        let same = same.and_then(|was| nearest(&now, from.row, was));
        let row = same.or_else(|| self.row_now(&now, from.row, &from.key))?;
        if own.get_type() != VariantType::DICTIONARY {
            return Some((own, Some(int(row)), path.to_owned()));
        }
        // An entry is made for the page, and its key is what it's found by.
        let (first, rest) = path.split_once('.').unwrap_or((path, ""));
        (first == "value").then(|| (own, at(&now[row], "key"), rest.to_owned()))
    }

    /// Where what was drawn as row `row` is in the game's list, `now`. The fields in `key` alone say which it is.
    fn row_now(&self, now: &[Variant], row: usize, key: &[Rc<str>]) -> Option<usize> {
        let was = self.rows.get(row)?;
        // By what the rows say.
        let find = |key| {
            let now: Vec<Data> = now.iter().map(|v| self.wanted.row(v)).collect();
            self.var.with(|drawn| match drawn {
                Data::List(drawn) => find_row(drawn, &now, row, key),
                _ => None,
            })
        };
        let thing = is_thing_of_its_own(was);
        // A key that's worked out from a whole thing says no more than that it's the same one.
        if !key.is_empty() && !(thing && key.iter().any(|f| f.is_empty())) {
            return find(key);
        }
        let nearest = nearest(now, row, was);
        if nearest.is_some() {
            return nearest;
        }
        // When the list has others that were drawn, one that looks like it is another. A list that's made anew each time has none.
        if thing && self.still_there(now) {
            None
        } else {
            find(key)
        }
    }

    /// Whether the game's list has some of the things that were drawn. In long lists it's only some of them that are looked for.
    fn still_there(&self, now: &[Variant]) -> bool {
        const MOST: usize = 20_000;
        let some = self.rows.iter().step_by(self.rows.len() * now.len() / MOST + 1);
        some.into_iter().any(|was| now.iter().any(|v| is_same(v, was)))
    }
}

/// Whether it's one thing wherever it is, and not a copy of it each time.
pub fn is_thing_of_its_own(value: &Variant) -> bool {
    use VariantType as T;
    matches!(value.get_type(), T::DICTIONARY | T::ARRAY | T::OBJECT)
}

/// The row that `was` has in the list `now`, the one nearest to `row` if it's in it more than once.
fn nearest(now: &[Variant], row: usize, was: &Variant) -> Option<usize> {
    let is_it = |i: &usize| now.get(*i).is_some_and(|v| is_same(v, was));
    let beside = |by| [row.checked_sub(by), Some(row + by)].into_iter().flatten();
    (0..=row.max(now.len())).find_map(|by| beside(by).find(is_it))
}

/// What's at `path` in a value: a key, or `value.price` for one in a Dictionary of it.
pub fn at(value: &Variant, path: &str) -> Option<Variant> {
    if path.is_empty() {
        return Some(value.clone());
    }
    let whole = match value.get_type() {
        VariantType::DICTIONARY => value.to::<AnyDictionary>().get(&path.to_variant()),
        _ => None,
    };
    whole.or_else(|| {
        let (first, rest) = path.split_once('.').unwrap_or((path, ""));
        at(&part(value, &first.to_variant(), &StringName::from(first))?, rest)
    })
}

/// A Dictionary's `key`, an object's `name`, or for a list, what's at that place or its `length`.
fn part(of: &Variant, key: &Variant, name: &StringName) -> Option<Variant> {
    match of.get_type() {
        VariantType::DICTIONARY => of.to::<AnyDictionary>().get(key),
        // Unless it was freed.
        VariantType::OBJECT => Some(of.try_to::<Gd<Object>>().ok()?.get(name)),
        _ => {
            let rows = rows_of(of)?;
            match key.stringify().to_string().as_str() {
                "length" => Some((rows.len() as i64).to_variant()),
                row => rows.into_iter().nth(row.parse().ok()?),
            }
        }
    }
}

/// `data` as what it `was` for the game: its own value if that's what it still is, and else one of the same type.
pub fn like(data: &Data, was: Option<Variant>) -> Variant {
    let Some(was) = was else { return plain(data) };
    match (data, was.get_type()) {
        (Data::Map(_), VariantType::DICTIONARY | VariantType::OBJECT) => was,
        // One that the page goes through.
        (Data::List(_), VariantType::DICTIONARY) => was,
        (Data::List(_), _) if rows_of(&was).is_some() => was,
        _ if to_data(&was, 0) == *data => was,
        (Data::Num(n), VariantType::FLOAT) => n.to_variant(),
        (Data::Str(s), VariantType::STRING_NAME) => StringName::from(s.as_str()).to_variant(),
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
pub fn rows_of(value: &Variant) -> Option<Vec<Variant>> {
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
