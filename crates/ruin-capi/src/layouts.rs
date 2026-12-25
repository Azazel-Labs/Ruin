//! Custom layouts authored in C or C++: an element styled `display: layout(name)` has its children placed by a
//! host callback. Callbacks must be deterministic and thread-safe: they can run on any thread, more than once
//! per frame (to size the box, then to place its items), and must not re-enter document/core functions, retain
//! borrowed arguments, throw exceptions or longjmp across Rust. They may call ruin_layout_items_* on the items
//! they're given, during the call.

#![cfg_attr(abi, values(RuinAvailable = RUIN_LAYOUT_*))]


use std::ffi::c_char;
use std::ffi::c_void;

use crate::document::RuinDocument;
use crate::effects::{RuinEffectParam, RuinEffectValue, identifier, owned_params, value};
use crate::ffi::{Fail, RUIN_OK, RuinStatus, RuinStr, run, utf8, with, with_status};
use crate::immediate_widgets::string;
use ruin::fx::effect::Param;
use ruin::layout::custom::{CustomLayout, Extent, Items, Room, Space};

/// The space a box offers is this many CSS pixels.
pub const RUIN_LAYOUT_DEFINITE: u32 = 0;
/// The box is being sized to its content's smallest width (or height).
pub const RUIN_LAYOUT_MIN_CONTENT: u32 = 1;
/// The box is being sized to its content's largest width (or height).
pub const RUIN_LAYOUT_MAX_CONTENT: u32 = 2;

/// A size, in CSS pixels.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RuinExtent {
    pub width: f32,
    pub height: f32,
}

/// What a custom layout's box has to lay its items out in, in CSS pixels. `width` and `height` are its content
/// box's size where that's known, and NaN where the layout's answer sets it. The available space is what the
/// box's container offers, less its padding and border: `available_width` counts only when its kind is
/// RUIN_LAYOUT_DEFINITE.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RuinLayoutRoom {
    pub width: f32,
    pub height: f32,
    pub available_width: f32,
    pub available_height: f32,
    #[cfg_attr(abi, values(RuinAvailable))]
    pub available_width_kind: u32,
    #[cfg_attr(abi, values(RuinAvailable))]
    pub available_height_kind: u32,
}

/// Borrowed items of one layout call, valid only on the thread and inside the callback receiving them. Never
/// free or retain it. The first failed call on it fails the rest.
#[cfg_attr(abi, scoped)]
pub struct RuinLayoutItems {
    raw: *mut c_void,
    error: RuinStatus,
}

/// Places the items in `room`: measures them with ruin_layout_items_measure, places each with
/// ruin_layout_items_place (relative to the box's content box), and writes the content's size to `out`.
/// Where `room` gives a width or height, that's the size. Returns RUIN_OK on success. Arguments are borrowed
/// only for this callback.
#[cfg_attr(abi, called(later, any_thread))]
pub type RuinLayoutCallback = Option<
    unsafe extern "C" fn(
        items: *mut RuinLayoutItems,
        room: *const RuinLayoutRoom,
        out: *mut RuinExtent,
        data: *mut c_void,
    ) -> RuinStatus,
>;
/// Optional final release of host data. Called once when the last reference to the layout dies, possibly on
/// another thread, after all callbacks using it have returned. Never unwind through Rust.
#[cfg_attr(abi, called(once, any_thread))]
pub type RuinLayoutRelease = Option<unsafe extern "C" fn(data: *mut c_void)>;

struct ForeignLayout {
    params: Vec<Param>,
    item_params: Vec<Param>,
    layout:
        unsafe extern "C" fn(*mut RuinLayoutItems, *const RuinLayoutRoom, *mut RuinExtent, *mut c_void) -> RuinStatus,
    release: RuinLayoutRelease,
    data: *mut c_void,
}

// SAFETY: registration requires the callback and host data to support concurrent access from arbitrary
// threads, and keeps the data alive until Drop, after the final Arc reference and its callbacks are gone.
unsafe impl Send for ForeignLayout {}
// SAFETY: the same registration contract explicitly requires concurrent, thread-safe callbacks and data.
unsafe impl Sync for ForeignLayout {}

impl Drop for ForeignLayout {
    fn drop(&mut self) {
        if let Some(release) = self.release {
            // SAFETY: host transfers one final-release obligation for this registration; Drop runs once.
            unsafe { release(self.data) };
        }
    }
}

fn space(s: Space) -> (f32, u32) {
    match s {
        Space::Definite(v) => (v, RUIN_LAYOUT_DEFINITE),
        Space::MinContent => (f32::NAN, RUIN_LAYOUT_MIN_CONTENT),
        Space::MaxContent => (f32::NAN, RUIN_LAYOUT_MAX_CONTENT),
    }
}

impl CustomLayout for ForeignLayout {
    fn params(&self) -> Vec<Param> {
        self.params.clone()
    }
    fn item_params(&self) -> Vec<Param> {
        self.item_params.clone()
    }
    fn layout(&self, items: &mut Items<'_>, room: Room) -> Extent {
        let (available_width, available_width_kind) = space(room.available_width);
        let (available_height, available_height_kind) = space(room.available_height);
        let room = RuinLayoutRoom {
            width: room.width.unwrap_or(f32::NAN),
            height: room.height.unwrap_or(f32::NAN),
            available_width,
            available_height,
            available_width_kind,
            available_height_kind,
        };
        let mut handle = RuinLayoutItems {
            raw: (items as *mut Items<'_>).cast(),
            error: RUIN_OK,
        };
        let mut out = RuinExtent::default();
        // SAFETY: the callback borrows these items, room and answer synchronously, under the registration
        // contract.
        let status = unsafe { (self.layout)(&mut handle, &room, &mut out, self.data) };
        assert!(
            status == RUIN_OK && handle.error == RUIN_OK,
            "custom layout failed (callback status {status}, items status {})",
            handle.error
        );
        Extent {
            width: out.width,
            height: out.height,
        }
    }
}

/// Runs `f` on the items `items` lends, unless a call on them failed before.
/// # Safety
/// `items` is null or the current layout callback's items, exclusively used during the call.
unsafe fn on<T: Default>(
    items: *mut RuinLayoutItems,
    f: impl FnOnce(&mut Items<'_>) -> Result<T, Fail>,
) -> (T, RuinStatus) {
    // SAFETY: nonnull items are exclusively borrowed by their current layout callback.
    let Some(handle) = (unsafe { items.as_mut() }) else {
        return (T::default(), run::<()>(|| Err(Fail::null("layout items"))).unwrap_err());
    };
    if handle.error != RUIN_OK {
        return (T::default(), handle.error);
    }
    // SAFETY: the layout lends its live items for exactly this callback, as `ForeignLayout::layout` made them.
    let list = unsafe { &mut *handle.raw.cast::<Items<'_>>() };
    match run(|| f(list)) {
        Ok(v) => (v, RUIN_OK),
        Err(status) => {
            handle.error = status;
            (T::default(), status)
        }
    }
}

fn item(list: &Items<'_>, i: usize) -> Result<usize, Fail> {
    if i < list.len() {
        Ok(i)
    } else {
        Err(Fail::range("layout item index out of range"))
    }
}

/// A width given C's way: NaN for the item's content's, else a finite nonnegative width.
fn width(w: f32) -> Result<Option<f32>, Fail> {
    match w {
        w if w.is_nan() => Ok(None),
        w if w.is_finite() && w >= 0.0 => Ok(Some(w)),
        _ => Err(Fail::range("layout widths must be NaN, or finite and nonnegative")),
    }
}

/// The number of items: the box's children that aren't positioned out of flow or `display: none`.
/// # Safety
/// `items` is null or the current layout callback's items, exclusively used during the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_layout_items_count(items: *mut RuinLayoutItems) -> usize {
    // SAFETY: the caller supplies the scoped items.
    unsafe { on(items, |list| Ok(list.len())).0 }
}

/// Writes the layout's input `param` (its index in registration order) to `out`, resolved from the box's
/// `--name-<param>`: lengths in CSS pixels, colors as straight-alpha RGBA8, red in the low byte.
/// # Safety
/// `items` is null or the current layout callback's items, exclusively used during the call; `out` is null
/// or writable.
#[unsafe(no_mangle)]
#[cfg_attr(abi, required(out))]
pub unsafe extern "C" fn ruin_layout_items_input(
    items: *mut RuinLayoutItems,
    param: usize,
    out: *mut RuinEffectValue,
) -> RuinStatus {
    // SAFETY: the caller supplies the scoped items and a writable answer.
    unsafe {
        on(items, |list| {
            let v = *list
                .inputs()
                .values()
                .get(param)
                .ok_or_else(|| Fail::range("layout parameter index out of range"))?;
            *out.as_mut().ok_or_else(|| Fail::null("layout input"))? = value(&v);
            Ok(())
        })
        .1
    }
}

/// Writes item `index`'s input `param` (its index among the item parameters) to `out`, resolved from the
/// item's own `--name-<param>`, as ruin_layout_items_input does the layout's.
/// # Safety
/// `items` is null or the current layout callback's items, exclusively used during the call; `out` is null
/// or writable.
#[unsafe(no_mangle)]
#[cfg_attr(abi, required(out))]
pub unsafe extern "C" fn ruin_layout_items_item_input(
    items: *mut RuinLayoutItems,
    index: usize,
    param: usize,
    out: *mut RuinEffectValue,
) -> RuinStatus {
    // SAFETY: the caller supplies the scoped items and a writable answer.
    unsafe {
        on(items, |list| {
            let i = item(list, index)?;
            let v = *list
                .item(i)
                .values()
                .get(param)
                .ok_or_else(|| Fail::range("layout item parameter index out of range"))?;
            *out.as_mut().ok_or_else(|| Fail::null("layout item input"))? = value(&v);
            Ok(())
        })
        .1
    }
}

/// Writes the size of item `index`'s margin box to `out`, laid out at margin-box width `width` (NaN for the
/// width its content wants).
/// # Safety
/// `items` is null or the current layout callback's items, exclusively used during the call; `out` is null
/// or writable.
#[unsafe(no_mangle)]
#[cfg_attr(abi, required(out))]
pub unsafe extern "C" fn ruin_layout_items_measure(
    items: *mut RuinLayoutItems,
    index: usize,
    width: f32,
    out: *mut RuinExtent,
) -> RuinStatus {
    // SAFETY: the caller supplies the scoped items and a writable answer.
    unsafe {
        on(items, |list| {
            let i = item(list, index)?;
            let out = out.as_mut().ok_or_else(|| Fail::null("layout extent"))?;
            let e = list.measure(i, self::width(width)?);
            *out = RuinExtent {
                width: e.width,
                height: e.height,
            };
            Ok(())
        })
        .1
    }
}

/// Places item `index`'s margin box with its top-left corner at (`x`, `y`), relative to the box's content
/// box, at margin-box width `width` (NaN for its content's). An item left unplaced sits at (0, 0).
/// # Safety
/// `items` is null or the current layout callback's items, exclusively used during the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_layout_items_place(
    items: *mut RuinLayoutItems,
    index: usize,
    x: f32,
    y: f32,
    width: f32,
) -> RuinStatus {
    // SAFETY: the caller supplies the scoped items.
    unsafe {
        on(items, |list| {
            let i = item(list, index)?;
            if !x.is_finite() || !y.is_finite() {
                return Err(Fail::range("layout positions must be finite"));
            }
            list.place(i, x, y, self::width(width)?);
            Ok(())
        })
        .1
    }
}

/// Defines a host-authored layout under an ASCII identifier, replacing any defined there before: an element
/// styled `display: layout(name)` has its children placed by `layout`. Layout "dial" with parameter "radius"
/// reads the box's `--dial-radius`, and item parameter "turn" reads each child's `--dial-turn`; the two lists'
/// names must be distinct. Params and their names are copied. After successful registration, data belongs to
/// this registration until release; a rejected registration does not call release. If release is null, the
/// host must keep data alive until every document referencing it is freed. Update the page afterwards.
///
/// A failed callback, or a failed call on its items, poisons the invoking document and returns
/// RUIN_ERROR_PANIC from that outer C call; no panic unwinds through the host callback.
///
/// # Safety
/// doc is null or live and exclusive. Name and params are readable for their lengths. The callback and data
/// remain live until release and obey this module's deterministic, concurrent, thread-safe callback contract.
#[unsafe(no_mangle)]
#[cfg_attr(abi, optional(release))]
pub unsafe extern "C" fn ruin_document_define_layout(
    doc: *mut RuinDocument,
    name: RuinStr,
    params: *const RuinEffectParam,
    count: usize,
    item_params: *const RuinEffectParam,
    item_count: usize,
    layout: RuinLayoutCallback,
    release: RuinLayoutRelease,
    data: *mut c_void,
) -> RuinStatus {
    // SAFETY: caller supplies the exclusive document, readable definitions and the callback described above.
    unsafe {
        with_status(doc, |d| {
            let name = string(name)?;
            if !identifier(name) || name.eq_ignore_ascii_case("none") {
                return Err(Fail::range("invalid layout name"));
            }
            let layout = layout.ok_or_else(|| Fail::null("layout callback"))?;
            let params = owned_params(params, count, &[])?;
            let item_params = owned_params(item_params, item_count, &params)?;
            d.doc.define_layout(
                name,
                ForeignLayout {
                    params,
                    item_params,
                    layout,
                    release,
                    data,
                },
            );
            Ok(())
        })
    }
}

/// Defines Ruin's radial layout under `name`, replacing any layout defined there before: an element styled
/// `display: layout(name)` sets its children evenly around a circle, the first at the top, going clockwise.
/// Its custom properties start with `--name-`: radius (a length), start (degrees the first item is turned by)
/// and spread (degrees between items; 0 shares the whole circle); each child's `--name-turn` turns it on by
/// that many degrees more. For example, define "radial", then use
/// `display: layout(radial); --radial-radius: 120px`. Update the page afterwards.
///
/// # Safety
/// `doc` is null or live and exclusively used; `name` is readable for `len` bytes (or `RUIN_NUL`).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_define_radial_layout(
    doc: *mut RuinDocument,
    name: *const c_char,
    len: usize,
) -> RuinStatus {
    // SAFETY: the caller provides an exclusive document and readable name.
    unsafe {
        with_status(doc, |d| {
            let name = utf8(name, len, "layout name")?;
            if !identifier(name) || name.eq_ignore_ascii_case("none") {
                return Err(Fail::range("invalid layout name"));
            }
            d.doc.define_layout(name, ruin::layout::custom::Radial);
            Ok(())
        })
    }
}

/// Takes away the named layout, returning whether there was one. Elements that named it lay their children out
/// as `flow-root` does. Update the page afterwards.
///
/// # Safety
/// `doc` is null or live and exclusively used; `name` is readable for `len` bytes (or `RUIN_NUL`).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_remove_layout(doc: *mut RuinDocument, name: *const c_char, len: usize) -> bool {
    // SAFETY: the caller provides an exclusive document and readable name.
    unsafe { with(doc, false, |d| Ok(d.doc.remove_layout(utf8(name, len, "layout name")?))) }
}
