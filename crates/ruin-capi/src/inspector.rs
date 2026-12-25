//! Optional development inspector. Build ruin-capi with feature `inspector`, opt a
//! document in, and render its borrowed overlay through a separate core/backend.
//! Shipping builds omit the feature: no reflector/widget inspector is linked.

use crate::document::{RUIN_NO_NODE, RuinDocument, RuinNode};
use crate::ffi::{RuinStatus, with, with_status};

#[cfg(feature = "inspector")]
mod state;
#[cfg(feature = "inspector")]
pub(crate) use state::State;

/// Whether this library was built with the development-only `inspector` feature.
#[unsafe(no_mangle)]
#[cfg_attr(abi, fails(never))]
pub extern "C" fn ruin_inspector_available() -> bool {
    cfg!(feature = "inspector")
}

/// Enable Ctrl+Shift+W and Escape handling for user 1 on this document. Disabled by
/// default. No overlay is allocated until opened. Disabling drops it and cancels input.
/// Other users' input is unchanged. Without the Cargo feature, enabling returns
/// RUIN_ERROR_STATE; disabling succeeds. These capability functions remain available
/// in shipping builds, but the inspector implementation and its widgets are absent.
///
/// # Safety
/// `doc` is null or a live document, used exclusively for this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_enable_inspector(doc: *mut RuinDocument, enabled: bool) -> RuinStatus {
    // SAFETY: the caller promises a null or live, exclusive document.
    unsafe {
        with_status(doc, |d| {
            #[cfg(feature = "inspector")]
            {
                if enabled && d.inspector.is_none() {
                    d.inspector = Some(Box::default());
                }
                if !enabled && d.inspector.take().is_some() {
                    d.doc.input(ruin::User::FIRST, ruin::Input::Blur);
                }
            }
            #[cfg(not(feature = "inspector"))]
            {
                let _ = d;
                if enabled {
                    return Err(crate::ffi::Fail::new(
                        crate::ffi::RUIN_ERROR_STATE,
                        "this library was built without the inspector feature",
                    ));
                }
            }
            Ok(())
        })
    }
}

/// Opens the inspector over the document (`open`) or closes it, as Ctrl+Shift+W does for user 1: for a debug menu,
/// or a device without a keyboard. [`RUIN_ERROR_STATE`](crate::ffi::RUIN_ERROR_STATE) when opening one that
/// [`ruin_document_enable_inspector`] hasn't enabled; closing succeeds either way.
///
/// # Safety
/// `doc` is null or a live document, used exclusively for this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_open_inspector(doc: *mut RuinDocument, open: bool) -> RuinStatus {
    // SAFETY: the caller promises a null or live, exclusive document.
    unsafe {
        with_status(doc, |d| {
            #[cfg(feature = "inspector")]
            if let Some(inspector) = d.inspector.as_mut() {
                inspector.set_open(&mut d.doc, open);
                return Ok(());
            }
            let _ = d;
            if open {
                return Err(crate::ffi::Fail::new(
                    crate::ffi::RUIN_ERROR_STATE,
                    "the inspector isn't enabled for this document",
                ));
            }
            Ok(())
        })
    }
}

/// The visible inspector's borrowed overlay document, or null. The owner's update
/// updates this overlay at the same size, scale and time, even when page damage is NONE.
/// Fetch after updating the owner, then feed it to a separate ruin_core_update and
/// draw that core over the page. Opening/reopening gives a new document identity, so
/// a retained core resets automatically. Retire backend resources normally on closing.
///
/// # Safety
/// `doc` is null or live. The returned handle is owned by `doc`: never free it, change
/// it, update it, or send it input. It may only be used for read access, CPU rendering
/// or ruin_core_update. Its borrow ends before the next call that changes the owner
/// (including input/update/disable/free). Fetch it again each frame; do not retain it.
#[unsafe(no_mangle)]
#[cfg_attr(abi, returns(borrowed))]
pub unsafe extern "C" fn ruin_document_inspector(doc: *mut RuinDocument) -> *mut RuinDocument {
    // SAFETY: the caller promises a null or live document and respects the returned borrow.
    unsafe {
        with(doc, std::ptr::null_mut(), |d| {
            #[cfg(feature = "inspector")]
            return Ok(d
                .inspector
                .as_mut()
                .and_then(|s| s.overlay.as_mut())
                .map_or(std::ptr::null_mut(), |o| &mut *o.doc));
            #[cfg(not(feature = "inspector"))]
            {
                let _ = d;
                Ok(std::ptr::null_mut())
            }
        })
    }
}

/// The inspected page node selected in the visible inspector, or RUIN_NO_NODE.
/// This is a node of the owner, never of the overlay.
///
/// # Safety
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_inspected_node(doc: *mut RuinDocument) -> RuinNode {
    // SAFETY: the caller promises a null or live document.
    unsafe {
        with(doc, RUIN_NO_NODE, |d| {
            #[cfg(feature = "inspector")]
            return Ok(d
                .inspector
                .as_ref()
                .and_then(|s| s.overlay.as_ref())
                .and_then(|o| o.panel.selected())
                .map_or(RUIN_NO_NODE, crate::document::handle_of));
            #[cfg(not(feature = "inspector"))]
            {
                let _ = d;
                Ok(RUIN_NO_NODE)
            }
        })
    }
}

/// The source line the developer clicked in the visible inspector's details since the host last asked, taken:
/// its file (empty when there's none), with its one-based line and column written to `line` and `column` (0
/// when there's none, or the column isn't known). The host opens it in the developer's editor. The file is
/// as Rust's `file!()` or the C site gave it, or the page's markup name; Ruin's own window opens it with
/// `RUIN_EDITOR`.
///
/// # Safety
/// `doc` is null or a live document; `line` and `column` are null or writable.
#[unsafe(no_mangle)]
#[cfg_attr(abi, out(line, column))]
pub unsafe extern "C" fn ruin_document_inspector_take_source(
    doc: *mut RuinDocument,
    line: *mut u32,
    column: *mut u32,
) -> crate::ffi::RuinStr {
    // SAFETY: the caller promises a null or live document and null or writable outputs.
    unsafe {
        crate::ffi::put(line, 0);
        crate::ffi::put(column, 0);
        with(doc, crate::ffi::RuinStr::EMPTY, |d| {
            #[cfg(feature = "inspector")]
            return Ok(match d.inspector.as_mut().and_then(|s| s.open.take()) {
                Some(site) => {
                    crate::ffi::put(line, site.line);
                    crate::ffi::put(column, site.column);
                    crate::ffi::keep(&mut d.out, &site.file)
                }
                None => crate::ffi::RuinStr::EMPTY,
            });
            #[cfg(not(feature = "inspector"))]
            {
                let _ = d;
                Ok(crate::ffi::RuinStr::EMPTY)
            }
        })
    }
}
