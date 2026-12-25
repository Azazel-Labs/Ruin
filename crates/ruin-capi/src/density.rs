//! Screen density: how many CSS pixels make an inch on the glass of a document's screen, the input distances
//! and touch adjustment that follow it, and a screen's size from its monitor's EDID.

#![cfg_attr(abi, values(RuinDensitySource = RUIN_DENSITY_*))]

use ruin::{DensitySource, InputDistances, ScreenDensity};

use crate::document::RuinDocument;
use crate::ffi::{Fail, RuinStatus, with, with_status};

/// Nothing told the document how dense its screen is (see [`ruin_document_set_screen_density`]).
pub const RUIN_DENSITY_UNKNOWN: u32 = 0;
/// The screen's density is an estimate: from the kind of device, a pixel ratio, a model with no table entry.
pub const RUIN_DENSITY_GUESSED: u32 = 1;
/// The screen's density is from its own report of its size (a monitor's EDID, the system's display size).
pub const RUIN_DENSITY_MEASURED: u32 = 2;

/// Tells the document how many CSS pixels make an inch on the glass of the screen it's shown on, and how sure
/// that is ([`RUIN_DENSITY_GUESSED`] or [`RUIN_DENSITY_MEASURED`]; [`RUIN_DENSITY_UNKNOWN`] goes back to CSS's
/// inch of 96). Input distances (how far a press moves before it drags) are lengths on the glass, so they follow
/// it. A host tells it when it opens and when the window moves to another screen or its scale changes. A
/// density out of 30 to 800 is a wrong report: a measured one is refused, a guessed one taken as unknown.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
#[cfg_attr(abi, values(source = RuinDensitySource))]
pub unsafe extern "C" fn ruin_document_set_screen_density(
    doc: *mut RuinDocument,
    css_px_per_inch: f32,
    source: u32,
) -> RuinStatus {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with_status(doc, |d| {
            let screen = match source {
                RUIN_DENSITY_UNKNOWN => ScreenDensity::UNKNOWN,
                RUIN_DENSITY_GUESSED => ScreenDensity::guessed(css_px_per_inch),
                RUIN_DENSITY_MEASURED => ScreenDensity::measured(css_px_per_inch, 1.0).ok_or_else(|| {
                    Fail::range(format!("{css_px_per_inch} CSS pixels an inch is no screen's density"))
                })?,
                s => return Err(Fail::range(format!("{s} isn't a density source"))),
            };
            d.doc.set_screen_density(screen);
            Ok(())
        })
    }
}

/// How many CSS pixels make an inch on the document's screen (96 until a host says), with how sure that is in
/// `source` ([`RUIN_DENSITY_UNKNOWN`] and the rest) when it isn't null. 96 for a null or unusable document.
///
/// # Safety
///
/// `doc` is null or a live document; `source` is null or writable.
#[unsafe(no_mangle)]
#[cfg_attr(abi, values(source = RuinDensitySource), out(source), fails("96, and RUIN_DENSITY_UNKNOWN in source"))]
pub unsafe extern "C" fn ruin_document_screen_density(doc: *mut RuinDocument, source: *mut u32) -> f32 {
    // SAFETY: the caller promises `doc` is null or live.
    let screen = unsafe { with(doc, ScreenDensity::UNKNOWN, |d| Ok(d.doc.screen_density())) };
    if !source.is_null() {
        let s = match screen.source {
            DensitySource::Unknown => RUIN_DENSITY_UNKNOWN,
            DensitySource::Guessed => RUIN_DENSITY_GUESSED,
            DensitySource::Measured => RUIN_DENSITY_MEASURED,
        };
        // SAFETY: the caller promises a non-null `source` writable.
        unsafe { source.write(s) };
    }
    screen.css_px_per_inch
}

/// Sets how far, in inches on the glass, input moves before it means something else: `drag`, how far a mouse or
/// pen moves pressing a draggable element before it drags it; `touch_slop`, how far a finger moves before it
/// drags rather than taps; `multi_click`, how near clicks land to count together and how far a press moves before
/// it selects text. A value that's not above 0 keeps its default (4/96, 8/96 and 4/96 of an inch).
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_set_input_distances(
    doc: *mut RuinDocument,
    drag: f32,
    touch_slop: f32,
    multi_click: f32,
) -> RuinStatus {
    let or = |v: f32, default: f32| if v > 0.0 && v.is_finite() { v } else { default };
    let base = InputDistances::default();
    let distances = InputDistances {
        drag: or(drag, base.drag),
        touch_slop: or(touch_slop, base.touch_slop),
        multi_click: or(multi_click, base.multi_click),
    };
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with_status(doc, |d| {
            d.doc.set_input_distances(distances);
            Ok(())
        })
    }
}

/// Turns touch adjustment on (the default) or off. While it's on, a touch that goes down on nothing that takes taps
/// presses the nearest button, link, field, `<label>` for a checkbox, or element with a `tabindex` or `draggable`
/// that its contact covers: about 4 mm around the point (12 CSS pixels while the screen's density is unknown; see
/// [`ruin_document_set_screen_density`]). A touch that lands on something that takes taps keeps it. Scrolling
/// and `touch-action` go by where the touch really is; a mouse and a pen are never adjusted.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_set_touch_adjustment(doc: *mut RuinDocument, on: bool) -> RuinStatus {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with_status(doc, |d| {
            d.doc.set_touch_adjustment(on);
            Ok(())
        })
    }
}

/// Whether touch adjustment is on (see [`ruin_document_set_touch_adjustment`]); false for a null or unusable
/// document.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_touch_adjustment(doc: *mut RuinDocument) -> bool {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe { with(doc, false, |d| Ok(d.doc.touch_adjustment())) }
}

/// Turns the menu a right click opens in a text field on (the default) or off: Cut, Copy, Paste and Select all, on a page
/// with the native style (`ruin:native`) alone. What the user picks comes back as the keys' outcomes do.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_set_edit_menu(doc: *mut RuinDocument, on: bool) -> RuinStatus {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with_status(doc, |d| {
            d.doc.set_edit_menu(on);
            Ok(())
        })
    }
}

/// Whether a right click in a text field opens a menu (see [`ruin_document_set_edit_menu`]); false for a null or
/// unusable document.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_edit_menu(doc: *mut RuinDocument) -> bool {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe { with(doc, false, |d| Ok(d.doc.edit_menu())) }
}

/// Closes the menu the input user's right click opened in a text field, and says whether there was one. An app that
/// answers `RUIN_EVENT_CONTEXT_MENU` with a menu of its own calls this before the next update: the field's is then
/// never seen.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_close_edit_menu(doc: *mut RuinDocument) -> bool {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe { with(doc, false, |d| Ok(d.doc.close_edit_menu(d.user))) }
}

/// `inches` on the glass of the document's screen, in CSS pixels, as near as its density is known.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
#[cfg_attr(abi, fails("96 to an inch"))]
pub unsafe extern "C" fn ruin_document_inches(doc: *mut RuinDocument, inches: f32) -> f32 {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe { with(doc, ScreenDensity::UNKNOWN.px(inches), |d| Ok(d.doc.inches(inches))) }
}

/// A screen's size on the glass from its monitor's EDID (`len` bytes at `edid`), in millimeters written to `mm[0]`
/// across and `mm[1]` down: false, writing nothing, when it's not an EDID or says no size (a projector's). With
/// the screen's size in pixels and the scale, that's its density: device pixels an inch over the scale.
///
/// # Safety
///
/// `edid` is null or points to `len` readable bytes; `mm` is null or points to two writable floats.
#[unsafe(no_mangle)]
#[cfg_attr(abi, out(mm), required(mm), count(mm = 2))]
pub unsafe extern "C" fn ruin_edid_size_mm(edid: *const u8, len: usize, mm: *mut f32) -> bool {
    if edid.is_null() || mm.is_null() {
        return false;
    }
    // SAFETY: the caller promises `len` readable bytes at a non-null `edid`.
    let bytes = unsafe { std::slice::from_raw_parts(edid, len) };
    let Some((w, h)) = ruin::edid_size_mm(bytes) else {
        return false;
    };
    // SAFETY: the caller promises two writable floats at a non-null `mm`.
    unsafe {
        mm.write(w);
        mm.add(1).write(h);
    }
    true
}
