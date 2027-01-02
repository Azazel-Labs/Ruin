//! The fields after a name: `0.price` is what `items[0].price` reads of `items`, and `length` is how many a list has.

use std::fmt::Write as _;

use super::{Data, List, Source, Used};

/// How many a list has, unless it's a record with a field of that name.
pub(super) const LENGTH: &str = "length";

/// Whether a step is a place in a list. No field can be called that.
pub(super) fn is_row(step: &str) -> bool {
    step.starts_with(|c: char| c.is_ascii_digit())
}

/// The first step, and those after it.
pub(super) fn split(path: &str) -> (&str, Option<&str>) {
    path.split_once('.')
        .map_or((path, None), |(first, rest)| (first, Some(rest)))
}

/// `name` and its `field` as markup has them: `items[0].price`.
pub(crate) fn spelled(name: &str, field: Option<&str>) -> String {
    let mut all = name.to_owned();
    for step in field.into_iter().flat_map(|f| f.split('.')) {
        _ = if is_row(step) {
            write!(all, "[{step}]")
        } else {
            write!(all, ".{step}")
        };
    }
    all
}

/// The row of `list` that `0.price` is of, if there is one, and the field of it. The binding runs again when the list changes.
pub(super) fn in_list<'a>(list: &dyn List, path: &'a str) -> Option<(usize, Option<&'a str>)> {
    let (row, field) = split(path);
    let row = row.parse().ok()?;
    (row < list.len()).then_some((row, field))
}

/// What reading `field` of a list's item uses. A list in the item is used whole, as one that a `{{for …}}` inside goes through is.
pub(super) fn of_item(field: Option<&str>) -> Used {
    match field.map(before_row) {
        None | Some("") => Used::Item,
        Some(f) => Used::ItemField(f.to_owned()),
    }
}

/// What reading `field` of a name uses.
pub(super) fn of_name(field: Option<&str>) -> [Option<Used>; 2] {
    let Some(field) = field else {
        return [Some(Used::Value), None];
    };
    match split(field) {
        (row, rest) if is_row(row) => [Some(Used::List), Some(of_item(rest))],
        _ => [Some(Used::Field(before_row(field).to_owned())), None],
    }
}

/// The steps of `field` up to the first place in a list.
fn before_row(field: &str) -> &str {
    let mut end = 0;
    for step in field.split('.') {
        if is_row(step) {
            return field[..end].trim_end_matches('.');
        }
        end += step.len() + 1;
    }
    field
}

impl Source {
    /// Whether what's called `name` can have `field`, as far as can be told now: a [`Data`]'s own fields are looked for when it's read.
    pub(super) fn has(&self, name: &str, field: &str) -> Result<(), String> {
        let (first, rest) = split(field);
        let in_list = || match first {
            LENGTH if rest.is_none() => Ok(()),
            _ if is_row(first) => Ok(()),
            _ => Err(format!(
                "`{name}` is a list: its records are read with `{{{{for item in {name}}}}}`, or one of them with `{name}[0].{field}`"
            )),
        };
        match self {
            Source::Value { .. } => Err(format!(
                "`{name}` is a value, with no fields: name it with `Model::record`"
            )),
            Source::Record(..) if is_row(first) => Err(format!("`{name}` isn't a list")),
            Source::Record(..) if rest.is_some() => Err(too_deep(name, field, "a record")),
            Source::List(_) if rest.is_some_and(|f| f.contains('.')) => Err(too_deep(name, field, "a list")),
            Source::List(_) => in_list(),
            Source::Record(..) => Ok(()),
            Source::Data(var, _) => var.with(|d| match d {
                Data::List(_) => in_list(),
                Data::Map(_) if is_row(first) => Err(format!("`{name}` isn't a list")),
                Data::Null | Data::Map(_) => Ok(()),
                _ => Err(format!("`{name}` is a value, with no fields")),
            }),
        }
    }
}

/// A [`Record`](super::Record) has single values.
pub(super) fn too_deep(name: &str, field: &str, of: &str) -> String {
    let all = spelled(name, Some(field));
    format!("`{all}`: a field's own fields are read of {of} that's `Data`, or a struct's with `PageOf`")
}
