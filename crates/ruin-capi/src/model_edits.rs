//! What was typed and picked in the page's controls, for a host that keeps the values itself.
//!
//! `<input value="{{item.count}}">` in `{{for item in items}}` writes to the model's list, which is a copy of the host's.
//! After `ruin_model_take_events`, `ruin_model_next_edit` says what was written and where, and the host puts it in its own.

use crate::ffi::{RuinStr, put, with};
use crate::model::{RuinModel, RuinModelValue};
use crate::model_calls::{HeldOrigin, RuinOrigin};
use ruin::bind::{Data, Edit, Value};

/// A value that a control wrote, held where what the host reads points.
pub(crate) struct HeldEdit {
    at: HeldOrigin,
    value: Value,
    text: String,
}

/// Keeps what the last events wrote.
pub(crate) fn hear(m: &mut RuinModel) {
    let edits = m.model.read_edits();
    m.edits = edits.iter().filter_map(|e| held(m, e)).collect();
}

fn held(m: &RuinModel, edit: &Edit) -> Option<HeldEdit> {
    let (origin, value) = if let Some(data) = m.data.get(&edit.name) {
        data.with(|d| {
            let value = edit.path.as_deref().map_or(Some(d), |path| d.at(path))?;
            Some((edit.origin(d), value.shown()))
        })?
    } else {
        (edit.origin(&Data::Null), m.values.get(&edit.name)?.peek())
    };
    let text = match &value {
        Value::Str(s) => format!("{s}\0"),
        _ => "\0".into(),
    };
    Some(HeldEdit {
        at: HeldOrigin::of(&origin),
        value,
        text,
    })
}

/// The next value that was typed or picked in the page, oldest first, or false when there are no more: where it is, in
/// `at`, and what it is now. Ask after `ruin_model_take_events`, until it says false, and before the handlers' calls: the
/// next events' edits take the place of those that weren't read.
///
/// ```c
/// RuinOrigin at;
/// RuinModelValue value;
/// while (ruin_model_next_edit(model, &at, &value)) {
///     if (ruin_str_is(at.name, "items") && ruin_str_is(at.field, "count")) bag->items[at.row].count = (int)value.number;
/// }
/// ```
///
/// A value of its own, `value="{{name}}"`, is `RUIN_PART_VALUE` with no field, and `ruin_model_get` has it too. A row is as
/// the page has it: when the program has changed the list since the page was drawn, look for the item before writing to it, by
/// its key if the list has one (`ruin_model_edit_key`).
///
/// The strings last until this or `ruin_model_take_events` is called again, or the model is freed.
/// # Safety
/// `model` is null or live and exclusive on its owning thread; `at` and `value` are null or writable.
#[unsafe(no_mangle)]
#[cfg_attr(abi, out(at, value))]
pub unsafe extern "C" fn ruin_model_next_edit(
    model: *mut RuinModel,
    at: *mut RuinOrigin,
    value: *mut RuinModelValue,
) -> bool {
    // SAFETY: the caller provides an exclusive handle and writable outputs.
    unsafe {
        with(model, false, |m| {
            m.edit = m.edits.pop_front();
            let Some(e) = &m.edit else { return Ok(false) };
            put(at, e.at.origin());
            put(
                value,
                RuinModelValue::from_value(&e.value, RuinStr::of_terminated(&e.text)),
            );
            Ok(true)
        })
    }
}

/// Field `i` of those that say which item `ruin_model_next_edit` gave last is of: what the `key` of its list reads, as
/// `ruin_model_call_key` has it for what was pressed. False past the last, which is at once in a list without a key.
///
/// `field` lasts until `ruin_model_next_edit` or `ruin_model_take_events` is called again, or the model is freed.
/// # Safety
/// `model` is null or live and exclusive on its owning thread; `field` is null or writable.
#[unsafe(no_mangle)]
#[cfg_attr(abi, out(field))]
pub unsafe extern "C" fn ruin_model_edit_key(model: *mut RuinModel, i: usize, field: *mut RuinStr) -> bool {
    // SAFETY: the caller provides an exclusive handle and a writable output.
    unsafe {
        with(model, false, |m| {
            let Some(name) = m.edit.as_ref().and_then(|e| e.at.key(i)) else {
                return Ok(false);
            };
            put(field, name);
            Ok(true)
        })
    }
}
