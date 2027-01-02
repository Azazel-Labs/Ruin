//! A property grid's lists for C immediate-mode hosts, which keep the items and do what the user asked for.

use crate::ffi::{
    Fail, RUIN_CHANGE_FAILED, RUIN_CHANGED, RUIN_ERROR_STATE, RUIN_OK, RUIN_UNCHANGED, RuinChange, RuinStatus, guard,
};
use crate::immediate::{RuinUi, invoke_with, with_ui};
use crate::immediate_props::RuinProp;
use ruin::im::{ListEdit, Ui, prop_list_edits};
use std::ffi::c_void;
use std::mem::MaybeUninit;

/// Builds what edits item `item` of a list, with RuinBuild's scoped-builder contract.
#[cfg_attr(abi, called(during))]
pub type RuinItemBuild = Option<unsafe extern "C" fn(ui: *mut RuinUi, item: usize, data: *mut c_void)>;

/// What the user asked of a list.
pub type RuinListAction = u32;
/// Nothing.
pub const RUIN_LIST_NONE: RuinListAction = 0;
/// A new item at `item`, which is the list's count for one after the last.
pub const RUIN_LIST_INSERT: RuinListAction = 1;
/// A copy of `item`, right after it.
pub const RUIN_LIST_DUPLICATE: RuinListAction = 2;
/// `item` taken out.
pub const RUIN_LIST_REMOVE: RuinListAction = 3;
/// `item` moved to `to`.
pub const RUIN_LIST_MOVE: RuinListAction = 4;
/// Every item taken out.
pub const RUIN_LIST_CLEAR: RuinListAction = 5;
/// The whole list put back to its default. Only for a RuinProp with `has_default`.
pub const RUIN_LIST_RESET: RuinListAction = 6;

/// What the user asked of a list in a frame, for the host to do once ruin_ui_prop_list has returned.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RuinListEdit {
    pub action: RuinListAction,
    /// The item it's about, counted from 0. 0 for RUIN_LIST_CLEAR and RUIN_LIST_RESET, which are about them all.
    pub item: usize,
    /// For RUIN_LIST_MOVE alone: the place the item has afterwards, so counted without it. 0 for the others.
    pub to: usize,
}

impl From<ListEdit> for RuinListEdit {
    fn from(edit: ListEdit) -> Self {
        let (action, item, to) = match edit {
            ListEdit::Insert(at) => (RUIN_LIST_INSERT, at, 0),
            ListEdit::Duplicate(at) => (RUIN_LIST_DUPLICATE, at, 0),
            ListEdit::Remove(at) => (RUIN_LIST_REMOVE, at, 0),
            ListEdit::Move { from, to } => (RUIN_LIST_MOVE, from, to),
            ListEdit::Clear => (RUIN_LIST_CLEAR, 0, 0),
            ListEdit::Reset => (RUIN_LIST_RESET, 0, 0),
        };
        Self { action, item, to }
    }
}

/// A property grid's list of `count` items the host keeps: a row that says how many there are, with buttons that add
/// one and empty it, and a row an item, dragged by its grip to another place, taken out by its cross, and inserted at,
/// copied and moved from its menu. `value` builds what's beside an item's number. `rows` builds the rows under it while
/// its arrow has it open, or is null for items with no rows of their own.
///
/// Ruin changes nothing: `edit` says what the user asked for, for the host to do after the call (ruin_list_edit_apply
/// does it to an array). It's always written, and is RUIN_LIST_NONE when there's nothing to do or the call fails.
///
/// # Safety
/// `ui` is the current callback's builder; `prop` is readable, its strings readable for their lengths and its `when`
/// null or writable; `edit` is writable. The callbacks follow RuinBuild's rules. No pointers are retained.
#[unsafe(no_mangle)]
#[cfg_attr(abi, out(edit), required(edit), optional(rows))]
pub unsafe extern "C" fn ruin_ui_prop_list(
    ui: *mut RuinUi,
    prop: *const RuinProp,
    count: usize,
    value: RuinItemBuild,
    rows: RuinItemBuild,
    data: *mut c_void,
    edit: *mut RuinListEdit,
) -> RuinStatus {
    // SAFETY: the caller supplies the scoped builder and readable/writable arguments described above.
    unsafe {
        if let Some(edit) = edit.as_mut() {
            // Before anything can fail: a host that does what it says anyway does nothing.
            *edit = RuinListEdit::default();
        }
        with_ui(ui, RUIN_ERROR_STATE, |ui, error| {
            let edit = edit.as_mut().ok_or_else(|| Fail::null("edit"))?;
            let value = value.ok_or_else(|| Fail::null("value callback"))?;
            let mut value = |ui: &mut Ui<'_>, item| invoke_with(ui, error, |ui| value(ui, item, data));
            let mut rows =
                rows.map(|rows| move |ui: &mut Ui<'_>, item: usize| invoke_with(ui, error, |ui| rows(ui, item, data)));
            let rows = rows.as_mut().map(|rows| rows as &mut dyn FnMut(&mut Ui<'_>, usize));
            let asked = prop_list_edits(ui, RuinProp::read(prop)?, count, &mut value, rows);
            if let (RUIN_OK, Some(asked)) = (error.get(), asked) {
                *edit = asked.into();
            }
            Ok(error.get())
        })
    }
}

/// Does what `edit` says to an array of `capacity` items of `item_size` bytes, the first `*count` of them in use, and
/// sets `*count`. RUIN_LIST_INSERT copies its item from `new_item`, or makes one of zeros when that's null. Fails, with
/// the array as it was, when it's full or has no such item.
///
/// ```c
/// Wave waves[16]; // the first wave_count are in use
/// ruin_list_edit_apply(&edit, waves, &wave_count, sizeof waves / sizeof *waves, sizeof *waves, &new_wave);
/// ```
///
/// Items are copied as bytes. So after RUIN_LIST_DUPLICATE, two items own what a pointer in one pointed to, and
/// RUIN_LIST_REMOVE and RUIN_LIST_CLEAR free nothing: a host whose items own something does the edit itself. So does one
/// for RUIN_LIST_RESET, before this call, which fails for it: only the host knows the list's default.
///
/// # Safety
/// `edit` is readable; `items` is readable and writable for `capacity * item_size` bytes, or null when that's 0; `count`
/// is readable and writable; `new_item` is null or readable for `item_size` bytes that aren't in `items`.
#[unsafe(no_mangle)]
#[cfg_attr(abi, host(items, new_item), inout(count), optional(new_item))]
pub unsafe extern "C" fn ruin_list_edit_apply(
    edit: *const RuinListEdit,
    items: *mut c_void,
    count: *mut usize,
    capacity: usize,
    item_size: usize,
    new_item: *const c_void,
) -> RuinChange {
    guard(RUIN_CHANGE_FAILED, || {
        // SAFETY: the caller promises that both are null or usable as they're used here.
        let (edit, count) = unsafe { (edit.as_ref(), count.as_mut()) };
        let edit = *edit.ok_or_else(|| Fail::null("edit"))?;
        let count = count.ok_or_else(|| Fail::null("count"))?;
        if item_size == 0 {
            return Err(Fail::range("item_size is 0"));
        }
        if *count > capacity {
            return Err(Fail::range(format!(
                "count is {count}, more than the capacity of {capacity}"
            )));
        }
        let len = capacity.checked_mul(item_size).filter(|&n| isize::try_from(n).is_ok());
        let len = len.ok_or_else(|| Fail::range("the array is larger than memory"))?;
        let bytes: &mut [MaybeUninit<u8>] = if len == 0 {
            &mut []
        } else if items.is_null() {
            return Err(Fail::null("items"));
        } else {
            // SAFETY: not null, and the caller promises `len` bytes used by nothing else in this call. They needn't be
            // initialized: the items past `*count` may never have been written.
            unsafe { std::slice::from_raw_parts_mut(items.cast(), len) }
        };
        let new = if new_item.is_null() {
            None
        } else {
            // SAFETY: not null, and the caller promises `item_size` bytes apart from `items`; no more than an
            // allocation holds. Padding in them may be uninitialized.
            Some(unsafe { std::slice::from_raw_parts(new_item.cast::<MaybeUninit<u8>>(), item_size) })
        };
        let changed = apply(edit, bytes, count, item_size, new)?;
        Ok(if changed { RUIN_CHANGED } else { RUIN_UNCHANGED })
    })
}

/// Does `edit` to the first `count` items of `size` bytes in `bytes`: whether that changed them.
fn apply(
    edit: RuinListEdit,
    bytes: &mut [MaybeUninit<u8>],
    count: &mut usize,
    size: usize,
    new: Option<&[MaybeUninit<u8>]>,
) -> Result<bool, Fail> {
    let (n, at) = (*count, edit.item);
    let within = |place: usize, places: usize| {
        if place < places {
            Ok(())
        } else {
            Err(Fail::range(format!("item {place} isn't in a list of {n}")))
        }
    };
    let room = || {
        if n < bytes.len() / size {
            Ok(())
        } else {
            Err(Fail::range(format!("the list is full, with {n} items")))
        }
    };
    let (start, end) = (at.saturating_mul(size), n * size);
    match edit.action {
        RUIN_LIST_NONE => return Ok(false),
        RUIN_LIST_INSERT => {
            within(at, n + 1)?;
            room()?;
            bytes.copy_within(start..end, start + size);
            match new {
                Some(new) => bytes[start..start + size].copy_from_slice(new),
                None => bytes[start..start + size].fill(MaybeUninit::new(0)),
            }
            *count += 1;
        }
        RUIN_LIST_DUPLICATE => {
            within(at, n)?;
            room()?;
            // The item itself stays, and what's copied after it begins with it.
            bytes.copy_within(start..end, start + size);
            *count += 1;
        }
        RUIN_LIST_REMOVE => {
            within(at, n)?;
            bytes.copy_within(start + size..end, start);
            *count -= 1;
        }
        RUIN_LIST_MOVE => {
            within(at, n)?;
            within(edit.to, n)?;
            let to = edit.to * size;
            match edit.to.cmp(&at) {
                std::cmp::Ordering::Less => bytes[to..start + size].rotate_right(size),
                std::cmp::Ordering::Equal => return Ok(false),
                std::cmp::Ordering::Greater => bytes[start..to + size].rotate_left(size),
            }
        }
        RUIN_LIST_CLEAR if n == 0 => return Ok(false),
        RUIN_LIST_CLEAR => *count = 0,
        RUIN_LIST_RESET => {
            return Err(Fail::range(
                "only the host knows the list's default: handle RUIN_LIST_RESET before this call",
            ));
        }
        other => return Err(Fail::range(format!("{other} isn't a RuinListAction"))),
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ffi::{RUIN_ERROR_NULL, RUIN_ERROR_RANGE, ruin_last_status};
    use std::ptr::{null, null_mut};

    /// `edit` done to an array of four that holds `items`: what it returns, and what the array holds then.
    fn done(items: &[u32], action: RuinListAction, item: usize, to: usize) -> (RuinChange, Vec<u32>) {
        let mut array = [77; 4];
        array[..items.len()].copy_from_slice(items);
        let mut count = items.len();
        let (edit, new) = (RuinListEdit { action, item, to }, 9_u32);
        // SAFETY: the array, count and records outlive the call, and the sizes are the array's.
        let changed = unsafe {
            let array = (&raw mut array).cast();
            ruin_list_edit_apply(&raw const edit, array, &raw mut count, 4, 4, (&raw const new).cast())
        };
        (changed, array[..count].to_vec())
    }

    #[test]
    fn an_edit_is_done_to_an_array() {
        let changed = |items: &[u32], action, item, to, want: &[u32]| {
            assert_eq!(
                done(items, action, item, to),
                (RUIN_CHANGED, want.to_vec()),
                "{action} {item} {to}"
            );
        };
        changed(&[], RUIN_LIST_INSERT, 0, 0, &[9]);
        changed(&[1, 2, 3], RUIN_LIST_INSERT, 1, 0, &[1, 9, 2, 3]);
        changed(&[1, 2, 3], RUIN_LIST_INSERT, 3, 0, &[1, 2, 3, 9]);
        changed(&[1, 2, 3], RUIN_LIST_DUPLICATE, 1, 0, &[1, 2, 2, 3]);
        changed(&[1, 2, 3], RUIN_LIST_DUPLICATE, 2, 0, &[1, 2, 3, 3]);
        changed(&[1, 2, 3, 4], RUIN_LIST_REMOVE, 0, 0, &[2, 3, 4]);
        changed(&[1, 2, 3, 4], RUIN_LIST_REMOVE, 3, 0, &[1, 2, 3]);
        changed(&[1, 2, 3, 4], RUIN_LIST_MOVE, 0, 2, &[2, 3, 1, 4]);
        changed(&[1, 2, 3, 4], RUIN_LIST_MOVE, 3, 1, &[1, 4, 2, 3]);
        changed(&[1, 2], RUIN_LIST_CLEAR, 0, 0, &[]);
        for (items, action, item, to) in [
            (&[1, 2][..], RUIN_LIST_NONE, 0, 0),
            (&[1, 2], RUIN_LIST_MOVE, 1, 1),
            (&[], RUIN_LIST_CLEAR, 0, 0),
        ] {
            assert_eq!(done(items, action, item, to), (RUIN_UNCHANGED, items.to_vec()));
        }
    }

    #[test]
    fn an_edit_that_cant_be_done_leaves_the_array() {
        for (items, action, item, to) in [
            (&[1, 2, 3, 4][..], RUIN_LIST_INSERT, 0, 0),
            (&[1, 2, 3, 4], RUIN_LIST_DUPLICATE, 0, 0),
            (&[1, 2], RUIN_LIST_INSERT, 3, 0),
            (&[1, 2], RUIN_LIST_DUPLICATE, 2, 0),
            (&[1, 2], RUIN_LIST_REMOVE, 2, 0),
            (&[1, 2], RUIN_LIST_REMOVE, usize::MAX, 0),
            (&[], RUIN_LIST_REMOVE, 0, 0),
            (&[1, 2], RUIN_LIST_MOVE, 2, 0),
            (&[1, 2], RUIN_LIST_MOVE, 0, 2),
            (&[1, 2], RUIN_LIST_RESET, 0, 0),
            (&[1, 2], 7, 0, 0),
        ] {
            assert_eq!(
                done(items, action, item, to),
                (RUIN_CHANGE_FAILED, items.to_vec()),
                "{action} {item} {to}"
            );
            assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
        }
    }

    #[test]
    fn an_array_that_isnt_one_is_refused() {
        let insert = RuinListEdit {
            action: RUIN_LIST_INSERT,
            ..RuinListEdit::default()
        };
        let mut array = [5_u32; 2];
        let items: *mut c_void = (&raw mut array).cast();
        // SAFETY: what isn't null is live, and sizes that aren't the array's are refused before it's used.
        let apply = |items, count: *mut usize, capacity, size| unsafe {
            let changed = ruin_list_edit_apply(&raw const insert, items, count, capacity, size, null());
            (changed, ruin_last_status())
        };
        let mut count = 0;
        let refused = |status| (RUIN_CHANGE_FAILED, status);
        assert_eq!(apply(items, &raw mut count, 2, 0), refused(RUIN_ERROR_RANGE));
        assert_eq!(apply(items, &raw mut count, usize::MAX, 4), refused(RUIN_ERROR_RANGE));
        assert_eq!(apply(null_mut(), &raw mut count, 2, 4), refused(RUIN_ERROR_NULL));
        assert_eq!(
            apply(null_mut(), &raw mut count, 0, 4),
            refused(RUIN_ERROR_RANGE),
            "it's full"
        );
        assert_eq!(apply(items, null_mut(), 2, 4), refused(RUIN_ERROR_NULL));
        let mut more = 3;
        assert_eq!(apply(items, &raw mut more, 2, 4), refused(RUIN_ERROR_RANGE));
        assert_eq!((array, count, more), ([5, 5], 0, 3));
        assert_eq!(apply(items, &raw mut count, 2, 4).0, RUIN_CHANGED);
        assert_eq!((array, count), ([0, 5], 1), "a null new_item is one of zeros");
    }

    #[test]
    fn a_list_that_fails_asks_for_nothing() {
        let mut edit = RuinListEdit {
            action: RUIN_LIST_REMOVE,
            item: 3,
            to: 2,
        };
        // SAFETY: a null builder is refused, and `edit` outlives the call.
        let status = unsafe { ruin_ui_prop_list(null_mut(), null(), 0, None, None, null_mut(), &raw mut edit) };
        assert_ne!(status, RUIN_OK);
        assert_eq!(edit, RuinListEdit::default());
    }
}
