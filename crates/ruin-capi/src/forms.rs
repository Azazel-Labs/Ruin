//! What's wrong with a form that [`ruin_document_is_valid`](crate::controls::ruin_document_is_valid) says isn't filled in
//! as it asks, putting it back, its files, and the calendars and color pickers its fields open. What sending it does is
//! the host's.

#![cfg_attr(abi, values(RuinInvalid = RUIN_INVALID_*))]

use ruin::{CalendarNames, Invalid};

use crate::document::{RuinDocument, RuinNode};
use crate::domain::user_of;
use crate::ffi::{Fail, RuinChange, RuinStr, keep, slice, utf8, with, with_change};

/// Nothing's wrong with the control's value, or it isn't one that's checked.
pub const RUIN_INVALID_NONE: u32 = 0;
/// It's `required`, and empty, unchecked or not chosen.
pub const RUIN_INVALID_VALUE_MISSING: u32 = 1;
/// It isn't a number, or a date or time as `type` has them.
pub const RUIN_INVALID_BAD_INPUT: u32 = 2;
/// It isn't an e-mail address, or a URL.
pub const RUIN_INVALID_TYPE_MISMATCH: u32 = 3;
/// It doesn't match its `pattern`.
pub const RUIN_INVALID_PATTERN_MISMATCH: u32 = 4;
/// It's shorter than its `minlength`.
pub const RUIN_INVALID_TOO_SHORT: u32 = 5;
/// It's under its `min`.
pub const RUIN_INVALID_RANGE_UNDERFLOW: u32 = 6;
/// It's over its `max`.
pub const RUIN_INVALID_RANGE_OVERFLOW: u32 = 7;
/// It isn't one of its `step`s.
pub const RUIN_INVALID_STEP_MISMATCH: u32 = 8;
/// The host says so, with [`ruin_document_set_custom_validity`].
pub const RUIN_INVALID_CUSTOM: u32 = 9;

/// What's wrong with control `node`'s value, one of [`RUIN_INVALID_NONE`] and the rest, for the host to say in words.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
#[cfg_attr(abi, values(returns = RuinInvalid))]
pub unsafe extern "C" fn ruin_document_why_invalid(doc: *mut RuinDocument, node: RuinNode) -> u32 {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with(doc, RUIN_INVALID_NONE, |d| {
            let n = d.node(node)?;
            Ok(match d.doc.why_invalid(n) {
                None => RUIN_INVALID_NONE,
                Some(Invalid::ValueMissing) => RUIN_INVALID_VALUE_MISSING,
                Some(Invalid::BadInput) => RUIN_INVALID_BAD_INPUT,
                Some(Invalid::TypeMismatch) => RUIN_INVALID_TYPE_MISMATCH,
                Some(Invalid::PatternMismatch) => RUIN_INVALID_PATTERN_MISMATCH,
                Some(Invalid::TooShort) => RUIN_INVALID_TOO_SHORT,
                Some(Invalid::RangeUnderflow) => RUIN_INVALID_RANGE_UNDERFLOW,
                Some(Invalid::RangeOverflow) => RUIN_INVALID_RANGE_OVERFLOW,
                Some(Invalid::StepMismatch) => RUIN_INVALID_STEP_MISMATCH,
                Some(_) => RUIN_INVALID_CUSTOM,
            })
        })
    }
}

/// Whether `node`, a form or a control, is filled in as it asks, showing `user` (1 to 8) when it isn't: each control
/// that isn't matches `:user-invalid`, and the first takes the focus.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_report_validity(doc: *mut RuinDocument, user: u32, node: RuinNode) -> bool {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with(doc, false, |d| {
            let (user, n) = (user_of(user)?, d.node(node)?);
            Ok(d.doc.report_validity(user, n))
        })
    }
}

/// Says that control `node` is invalid whatever its value, with `message` to tell why; an empty one takes that back.
///
/// # Safety
///
/// `doc` is null or a live document; `message` is readable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_set_custom_validity(
    doc: *mut RuinDocument,
    node: RuinNode,
    message: RuinStr,
) -> RuinChange {
    // SAFETY: the caller promises `doc` is null or live, and the text readable.
    unsafe {
        with_change(doc, |d| {
            let message = utf8(message, "message")?;
            let n = d.node(node)?;
            Ok(d.doc.set_custom_validity(n, message))
        })
    }
}

/// What the host last said is wrong with control `node`. Empty when it said nothing. Valid until the next call on the
/// document.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_custom_validity(doc: *mut RuinDocument, node: RuinNode) -> RuinStr {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with(doc, RuinStr::EMPTY, |d| {
            let n = d.node(node)?;
            let RuinDocument { doc, out, .. } = d;
            Ok(keep(out, doc.custom_validity(n)))
        })
    }
}

/// Puts the controls of form `node` back to what the page says, as its `type="reset"` button does. Each that changed is a
/// `RUIN_EVENT_EDITED` of `user`'s in the event log. `RUIN_UNCHANGED` is that none did.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_reset_form(doc: *mut RuinDocument, user: u32, node: RuinNode) -> RuinChange {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with_change(doc, |d| {
            let (user, n) = (user_of(user)?, d.node(node)?);
            Ok(d.doc.reset_form(user, n))
        })
    }
}

/// Gives `<input type="file">` `node` the `count` files `user` chose, by the path or name the host has for each: what to
/// call once the host's own file dialog, opened when the input was activated, answers. None empties it. It fails for
/// what isn't a file input.
///
/// # Safety
///
/// `doc` is null or a live document; `files` points to `count` readable strings.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_choose_files(
    doc: *mut RuinDocument,
    user: u32,
    node: RuinNode,
    files: *const RuinStr,
    count: usize,
) -> RuinChange {
    // SAFETY: the caller promises `doc` is null or live, and the text readable.
    unsafe {
        with_change(doc, |d| {
            let (user, n) = (user_of(user)?, d.node(node)?);
            let files = slice(files, count)?.iter().map(|s| utf8(*s, "file"));
            Ok(d.doc.choose_files(user, n, &files.collect::<Result<Vec<_>, Fail>>()?))
        })
    }
}

/// How many files are chosen in `<input type="file">` `node`.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_file_count(doc: *mut RuinDocument, node: RuinNode) -> usize {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with(doc, 0, |d| {
            let n = d.node(node)?;
            Ok(d.doc.files(n).len())
        })
    }
}

/// The file at `index` of those chosen in `<input type="file">` `node`, as the host gave it. Empty past the last. Valid
/// until the next call on the document.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_file(doc: *mut RuinDocument, node: RuinNode, index: usize) -> RuinStr {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with(doc, RuinStr::EMPTY, |d| {
            let n = d.node(node)?;
            let RuinDocument { doc, out, .. } = d;
            Ok(keep(out, doc.files(n).get(index).map_or("", String::as_str)))
        })
    }
}

/// Opens what form control `node` has to choose its value from, for `user`: a date input's calendar, a color input's
/// sliders, or a select's list. `RUIN_UNCHANGED` is that it's open already. It fails when it has none, or is disabled or
/// `readonly`.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_show_picker(doc: *mut RuinDocument, user: u32, node: RuinNode) -> RuinChange {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with_change(doc, |d| {
            let (user, n) = (user_of(user)?, d.node(node)?);
            Ok(d.doc.show_picker(user, n))
        })
    }
}

/// Sets what calendars call their 12 `months`, January first, and their 7 `weekdays`, in short and Sunday first, and the
/// day their weeks start on: 0 for Sunday, 1 for Monday. They're English, from Sunday, until this is called.
///
/// # Safety
///
/// `doc` is null or a live document; `months` points to 12 readable strings, and `weekdays` to 7.
#[unsafe(no_mangle)]
#[cfg_attr(abi, count(months = 12, weekdays = 7))]
pub unsafe extern "C" fn ruin_document_set_calendar_names(
    doc: *mut RuinDocument,
    months: *const RuinStr,
    weekdays: *const RuinStr,
    first_day: u32,
) -> RuinChange {
    // SAFETY: the caller promises `doc` is null or live, and the names readable.
    unsafe {
        with_change(doc, |d| {
            if first_day > 6 {
                return Err(Fail::range(format!(
                    "a week has no day {first_day}: 0 is Sunday, 6 is Saturday"
                )));
            }
            let mut names = CalendarNames {
                first_day: first_day as u8,
                ..CalendarNames::default()
            };
            for (to, name) in names.months.iter_mut().zip(slice(months, 12)?) {
                *to = utf8(*name, "month")?.to_owned();
            }
            for (to, name) in names.weekdays.iter_mut().zip(slice(weekdays, 7)?) {
                *to = utf8(*name, "weekday")?.to_owned();
            }
            Ok(d.doc.set_calendar_names(names))
        })
    }
}

/// Says what day it is, as `2026-12-25`: the one a calendar opens at when its field is empty, and marks. Until then it's
/// the system's clock's, by UTC. It fails when `date` isn't one.
///
/// # Safety
///
/// `doc` is null or a live document; `date` is readable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_set_today(doc: *mut RuinDocument, date: RuinStr) -> RuinChange {
    // SAFETY: the caller promises `doc` is null or live, and the text readable.
    unsafe {
        with_change(doc, |d| {
            let date = utf8(date, "date")?;
            Ok(d.doc.set_today(date))
        })
    }
}
