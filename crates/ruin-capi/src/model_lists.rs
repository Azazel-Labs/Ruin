//! Lists and records for markup: what `data-for="item in items"` copies its element for, and what `{{item.name}}`
//! reads. A list is given whole, as a table: the fields' names once, then each row's values in the fields' order.
//! Giving the same table again changes nothing, and only what differs is written to the page, so a host can hand its
//! list over whenever it may have changed. One value of a long list can be set on its own.
//!
//! As with `ruin_model_set`, name everything before `ruin_model_bind`, an empty list too, then flush after changes.

use ruin::Change;
use std::collections::hash_map::Entry;

use crate::ffi::{
    Fail, RUIN_ERROR_STATE, RuinChange, RuinStatus, RuinStr, keep, put, utf8, with, with_change, with_status,
};
use crate::model::{RuinModel, RuinModelValue, field_name, model_name};
use ruin::bind::{Data, Record, Value};

/// Names a list, or replaces the one that has the name: `row_count` records of `field_count` fields. `fields` is the
/// fields' names, and `values` has `row_count * field_count` values, a row at a time. With no fields, it's a list of
/// plain values, one for each row, which markup reads as `{{item}}`. Everything is copied. Rows no longer there are
/// taken off the page at its end, and new ones added.
/// # Safety
/// `model` is null or live and exclusively used on its owning thread. `fields` and `values` are readable for their
/// counts (or null with a count of 0), and so are the strings in them for their lengths.
#[unsafe(no_mangle)]
#[cfg_attr(abi, count(values = row_count * field_count))]
pub unsafe extern "C" fn ruin_model_set_list(
    model: *mut RuinModel,
    name: RuinStr,
    fields: *const RuinStr,
    field_count: usize,
    values: *const RuinModelValue,
    row_count: usize,
) -> RuinChange {
    // SAFETY: the caller provides an exclusive handle and arrays readable for their counts.
    unsafe {
        with_change(model, |m| {
            let name = model_name(name)?;
            let fields = names(fields, field_count)?;
            let count = row_count
                .checked_mul(fields.len().max(1))
                .ok_or_else(|| Fail::range("too many values"))?;
            let values = slice(values, count, "list values")?;
            let mut rows = Vec::with_capacity(row_count);
            if fields.is_empty() {
                for v in values {
                    rows.push(Data::from(v.read()?));
                }
            } else {
                let list = list_number(m, name);
                for (i, row) in values.chunks_exact(fields.len()).enumerate() {
                    rows.push(record(&fields, row, tag(list, i))?);
                }
            }
            give(m, name, Data::List(rows))
        })
    }
}

/// Sets one value of a list: `field` of row `row`, or the row itself for an empty `field`, in a list of plain values.
/// # Safety
/// `model` is null or live and exclusively used on its owning thread. Input strings are readable for their lengths.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_model_set_list_value(
    model: *mut RuinModel,
    name: RuinStr,
    row: usize,
    field: RuinStr,
    value: RuinModelValue,
) -> RuinChange {
    // SAFETY: the caller provides an exclusive handle and readable input views.
    unsafe {
        with_change(model, |m| {
            let field = utf8(field.ptr, field.len, "field name")?;
            let value = Data::from(value.read()?);
            let list = list(m, name)?;
            let same = list.with(|d| cell(d, row, field).map(|old| *old == value))?;
            if same {
                return Ok(Change::Unchanged);
            }
            list.update(|d| {
                let Data::List(rows) = d else { return };
                if field.is_empty() {
                    rows[row] = value;
                } else {
                    rows[row].set(field, value);
                }
            });
            Ok(Change::Changed)
        })
    }
}

/// Reads one value of a list, as `ruin_model_set_list_value` names it. A string view lasts until the next model call.
/// # Safety
/// `model` is null or live and exclusive on its owning thread; the names are readable; `out` is writable or null.
#[unsafe(no_mangle)]
#[cfg_attr(abi, required(out))]
pub unsafe extern "C" fn ruin_model_get_list_value(
    model: *mut RuinModel,
    name: RuinStr,
    row: usize,
    field: RuinStr,
    out: *mut RuinModelValue,
) -> RuinStatus {
    // SAFETY: the caller supplies an exclusive model, readable names and a writable output.
    unsafe {
        with_status(model, |m| {
            if out.is_null() {
                return Err(Fail::null("model value output"));
            }
            let field = utf8(field.ptr, field.len, "field name")?;
            let value = list(m, name)?.with(|d| cell(d, row, field).map(Record::value))?;
            let text = match &value {
                Value::Str(s) => keep(&mut m.out, s),
                _ => RuinStr::EMPTY,
            };
            put(out, RuinModelValue::from_value(&value, text));
            Ok(())
        })
    }
}

/// How many rows a list has. 0 for a name that isn't a list, with the error in `ruin_last_error`.
/// # Safety
/// `model` is null or live and exclusive on its owning thread, and `name` is readable for its length.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_model_list_len(model: *mut RuinModel, name: RuinStr) -> usize {
    // SAFETY: the caller provides an exclusive handle and a readable name.
    unsafe {
        with(model, 0, |m| {
            Ok(list(m, name)?.with(|d| match d {
                Data::List(rows) => rows.len(),
                _ => 0,
            }))
        })
    }
}

/// Names a record, or replaces the one that has the name: a value for each of `field_count` fields, which markup reads
/// as `{{hero.name}}`. Everything is copied. With no fields there's nothing, such as an enemy when none is near: its fields show
/// nothing, and `data-if="enemy"` is false.
/// # Safety
/// As `ruin_model_set_list`: `fields` and `values` are both readable for `field_count`.
#[unsafe(no_mangle)]
#[cfg_attr(abi, count(fields = field_count, values = field_count))]
pub unsafe extern "C" fn ruin_model_set_record(
    model: *mut RuinModel,
    name: RuinStr,
    fields: *const RuinStr,
    values: *const RuinModelValue,
    field_count: usize,
) -> RuinChange {
    // SAFETY: the caller provides an exclusive handle and arrays readable for their count.
    unsafe {
        with_change(model, |m| {
            let name = model_name(name)?;
            let fields = names(fields, field_count)?;
            let values = slice(values, field_count, "record values")?;
            if fields.is_empty() {
                return give(m, name, Data::Null);
            }
            let record = record(&fields, values, tag(list_number(m, name), 0))?;
            give(m, name, record)
        })
    }
}

/// Names `data`, or gives it to the name that has data of its kind.
fn give(m: &mut RuinModel, name: &str, data: Data) -> Result<Change, Fail> {
    if m.values.contains_key(name) {
        return Err(Fail::new(
            RUIN_ERROR_STATE,
            format!("`{name}` is a value, not a list or record"),
        ));
    }
    match m.data.entry(name.to_owned()) {
        Entry::Occupied(e) => {
            let list = |d: &Data| matches!(d, Data::List(_));
            let same = e.get().with(|old| list(old) == list(&data));
            if !same {
                let message = format!("`{name}` is a list or a record, and keeps its kind");
                return Err(Fail::new(RUIN_ERROR_STATE, message));
            }
            let changed = e.get().with(|old| *old != data);
            e.get().set(data);
            Ok(Change::when(changed))
        }
        Entry::Vacant(e) => {
            if m.bound {
                return Err(Fail::new(RUIN_ERROR_STATE, "register names before binding"));
            }
            let var = m.binds.var(data);
            m.model.data(name, &var);
            e.insert(var);
            Ok(Change::Changed)
        }
    }
}

/// The list named `name`.
///
/// # Safety
///
/// `name` is readable for its length.
unsafe fn list(m: &RuinModel, name: RuinStr) -> Result<ruin::bind::Var<Data>, Fail> {
    // SAFETY: passed on from the caller.
    let name = unsafe { utf8(name.ptr, name.len, "model name") }?;
    m.data
        .get(name)
        .filter(|v| v.with(|d| matches!(d, Data::List(_))))
        .cloned()
        .ok_or_else(|| Fail::range(format!("the model has no list named `{name}`")))
}

/// Row `row`'s `field`, or for an empty one the row itself, when that's a plain value.
fn cell<'a>(list: &'a Data, row: usize, field: &str) -> Result<&'a Data, Fail> {
    let Data::List(rows) = list else {
        return Err(Fail::range("not a list"));
    };
    let len = rows.len();
    let r = rows
        .get(row)
        .ok_or_else(|| Fail::range(format!("row {row} of a list of {len}")))?;
    match (field, r) {
        ("", Data::Map(_)) => Err(Fail::range("the list's rows have fields: name one")),
        ("", r) => Ok(r),
        (f, r) => r
            .get(f)
            .ok_or_else(|| Fail::range(format!("the list's rows have no field `{f}`"))),
    }
}

/// # Safety
///
/// The strings in `values` are readable for their lengths.
unsafe fn record(fields: &[&str], values: &[RuinModelValue], tag: f64) -> Result<Data, Fail> {
    let mut out = Vec::with_capacity(fields.len() + 1);
    for (f, v) in fields.iter().zip(values) {
        // SAFETY: passed on from the caller.
        out.push(((*f).to_owned(), Data::from(unsafe { v.read() }?)));
    }
    out.push((TAG.to_owned(), Data::Num(tag)));
    Ok(Data::Map(out))
}

/// The field that says which list a record is of, and which row it is, for a handler that's given the whole record.
/// Neither markup nor a host can name it.
const TAG: &str = "#";
const ROWS: f64 = 4_294_967_296.0;

fn tag(list: usize, row: usize) -> f64 {
    list as f64 * ROWS + row as f64
}

fn list_number(m: &RuinModel, name: &str) -> usize {
    let mut lists = m.lists.borrow_mut();
    lists.iter().position(|l| l == name).unwrap_or_else(|| {
        lists.push(name.to_owned());
        lists.len() - 1
    })
}

/// The list a record is of, and its row there.
pub(crate) fn tagged<'a>(record: &Data, lists: &'a [String]) -> Option<(&'a str, f64)> {
    let Data::Num(tag) = record.get(TAG)? else { return None };
    Some((lists.get((tag / ROWS) as usize)?, tag % ROWS))
}

/// The fields' names: each one markup can read, and given once.
///
/// # Safety
///
/// `fields` is readable for `count`, and the strings in it for their lengths, unchanged while the names are used.
unsafe fn names<'a>(fields: *const RuinStr, count: usize) -> Result<Vec<&'a str>, Fail> {
    let mut out: Vec<&str> = Vec::new();
    // SAFETY: passed on from the caller.
    for f in unsafe { slice(fields, count, "field names") }? {
        // SAFETY: passed on from the caller.
        let f = unsafe { field_name(*f) }?;
        if out.contains(&f) {
            return Err(Fail::range(format!("field `{f}` is named twice")));
        }
        out.push(f);
    }
    Ok(out)
}

/// # Safety
///
/// `ptr` is null or readable for `len` values, unchanged while the slice is used.
unsafe fn slice<'a, T>(ptr: *const T, len: usize, what: &str) -> Result<&'a [T], Fail> {
    if len == 0 {
        return Ok(&[]);
    }
    if ptr.is_null() {
        return Err(Fail::null(what));
    }
    if len > isize::MAX as usize / size_of::<T>() {
        return Err(Fail::range(format!("{what}: {len} is too many")));
    }
    // SAFETY: the caller promises `len` readable values at `ptr`, which isn't null, and they fit in memory.
    Ok(unsafe { std::slice::from_raw_parts(ptr, len) })
}
