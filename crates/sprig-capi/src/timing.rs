//! How long a document's last update spent in each stage, for hosts that show where a frame's time goes.

use sprig::UpdateTimings;

use crate::document::SprigDocument;
use crate::ffi::{SprigStatus, put, with, with_status};

/// How long the last [`sprig_document_update`](crate::document::sprig_document_update) spent in each stage, in
/// nanoseconds, when [`sprig_document_set_update_timing`] turned timing on, and zero when it's off. Every stage
/// runs on the thread that calls the update; what comes after (recording the frame, a renderer's upload and draw)
/// the host times itself. On `wasm32-unknown-unknown`, which has no clock, every time stays zero.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SprigUpdateTimings {
    /// Matching selectors and computing styles, with generated content (`::before` and `::after`).
    pub style: u64,
    /// Keyframe animations and transitions starting, changing, stopping and moving on with the clock.
    pub animate: u64,
    /// Laying out boxes and text again where they changed, and how far scroll containers reach.
    pub layout: u64,
    /// Turning what changed into display-list commands.
    pub paint: u64,
    /// The rest of the update: input and focus bookkeeping, events, placing carets and open lists.
    pub other: u64,
    /// The whole update: the stages above and the rest.
    pub total: u64,
}

impl From<UpdateTimings> for SprigUpdateTimings {
    fn from(t: UpdateTimings) -> Self {
        let ns = |d: std::time::Duration| u64::try_from(d.as_nanos()).unwrap_or(u64::MAX);
        Self {
            style: ns(t.style),
            animate: ns(t.animate),
            layout: ns(t.layout),
            paint: ns(t.paint),
            other: ns(t.other()),
            total: ns(t.total),
        }
    }
}

/// Turns timing each update's stages on or off (off at first). Timing reads the clock a few times an update;
/// off, it reads none. See [`sprig_document_update_timings`].
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sprig_document_set_update_timing(doc: *mut SprigDocument, on: bool) -> SprigStatus {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with_status(doc, |d| {
            d.doc.set_update_timing(on);
            Ok(())
        })
    }
}

/// Whether the document's updates time their stages. False for a null or unusable document.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sprig_document_update_timing(doc: *mut SprigDocument) -> bool {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe { with(doc, false, |d| Ok(d.doc.update_timing())) }
}

/// Writes how long the last update spent in each stage to `out` (all zero while timing is off).
///
/// # Safety
///
/// `doc` is null or a live document; `out` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sprig_document_update_timings(
    doc: *mut SprigDocument,
    out: *mut SprigUpdateTimings,
) -> SprigStatus {
    // SAFETY: the caller promises `doc` is null or live, and `out` null or writable.
    unsafe {
        with_status(doc, |d| {
            put(out, d.doc.update_timings().into());
            Ok(())
        })
    }
}
