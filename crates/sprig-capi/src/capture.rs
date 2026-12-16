//! Frame captures: one frame of a document kept by value in a file, to see later, with `sprig capture <file>`,
//! what it cost and why (what the CPU did, every draw in order, the findings).

use std::ffi::c_char;

use sprig::render::capture::FrameCapture;

use crate::document::SprigDocument;
use crate::ffi::{Fail, SPRIG_ERROR_IO, SPRIG_ERROR_STATE, SprigStatus, utf8, with_status};

/// Has the document's next [`sprig_document_update`](crate::document::sprig_document_update) record what it
/// touched (the elements it restyled, laid out, repainted, by element), for the capture saved after it. Without
/// it a capture still holds the update's counts and why it took its paint path.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sprig_document_capture_next_frame(doc: *mut SprigDocument) -> SprigStatus {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with_status(doc, |d| {
            d.doc.record_update_detail();
            Ok(())
        })
    }
}

/// Saves the document's frame, as its last update left it, to a capture file at `path` (UTF-8; `.sprigcap` by
/// convention): its display list drawn at the last update's scale, with its glyphs and images, the elements it
/// draws for, the frame history, and every draw in order. [`SPRIG_ERROR_STATE`] before the first update,
/// [`SPRIG_ERROR_IO`] when the file can't be written.
///
/// # Safety
///
/// `doc` is null or a live document; `path` points to `len` readable bytes (to a NUL byte, for `SPRIG_NUL`).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sprig_document_save_frame_capture(
    doc: *mut SprigDocument,
    path: *const c_char,
    len: usize,
) -> SprigStatus {
    // SAFETY: the caller promises `doc` is null or live, and `len` readable bytes at `path`.
    unsafe {
        with_status(doc, |d| {
            let path = utf8(path, len, "path")?;
            let capture = FrameCapture::current(&mut d.doc, d.scale)
                .ok_or_else(|| Fail::new(SPRIG_ERROR_STATE, "the document hasn't been updated yet"))?;
            capture
                .write_file(path)
                .map_err(|e| Fail::new(SPRIG_ERROR_IO, format!("can't write {path}: {e}")))
        })
    }
}
