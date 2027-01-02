//! What's typed and picked in a part of a value, `value="{{item.count}}"`, set in the game's own: its Dictionary, Array or
//! object, and never a copy.

use godot::builtin::VariantType;
use godot::prelude::*;
use ruin::bind::Data;

use crate::given::{at, is_thing_of_its_own, like, rows_of};

/// What the user changed, for what the page is bound to.
pub enum Typed {
    /// A value of its own.
    Whole(String, Data),
    /// An item of a list, or a field of one or of a record.
    Part(ruin::bind::Origin, Data),
}

/// Sets what's at `path` in `of`, and returns `of` with it: another only for what Godot copies, as it does packed arrays.
/// `None` where it can't be set.
pub fn put(of: &Variant, path: &str, value: &Data) -> Option<Variant> {
    if path.is_empty() {
        return Some(like(value, Some(of.clone())));
    }
    let whole = of.get_type() == VariantType::DICTIONARY && of.to::<AnyDictionary>().contains_key(&path.to_variant());
    let (first, rest) = match path.split_once('.') {
        Some(split) if !whole => split,
        _ => (path, ""),
    };
    let key = match first.parse::<i64>() {
        Ok(row) if !matches!(of.get_type(), VariantType::DICTIONARY | VariantType::OBJECT) => row.to_variant(),
        _ => first.to_variant(),
    };
    put_at(of, &key, rest, value)
}

/// `put` for `rest` of what `of` has for `key`.
pub fn put_at(of: &Variant, key: &Variant, rest: &str, value: &Data) -> Option<Variant> {
    let was = match of.get_type() {
        VariantType::DICTIONARY => of.to::<AnyDictionary>().get(key).unwrap_or_default(),
        VariantType::OBJECT => at(of, &key.to_string())?,
        _ => rows_of(of)?
            .get(usize::try_from(key.try_to::<i64>().ok()?).ok()?)?
            .clone(),
    };
    let now = put(&was, rest, value)?;
    let shared = is_thing_of_its_own(&was);
    if !rest.is_empty() && shared {
        return Some(of.clone());
    }
    match of.get_type() {
        VariantType::OBJECT => of.try_to::<Gd<Object>>().ok()?.set(&key.to_string(), &now),
        VariantType::DICTIONARY if of.to::<AnyDictionary>().is_read_only() => return None,
        VariantType::ARRAY if of.to::<AnyArray>().is_read_only() => return None,
        _ => {
            of.call("set", &[key.clone(), now]);
        }
    }
    Some(of.clone())
}
