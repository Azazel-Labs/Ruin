//! The perf overlay: a game's own view of what its frames cost, drawn over its page in its own window. Shown, a
//! document keeps its last frames (each one's time, with the ones built again marked, the costliest elements a few
//! times a second, and why the page was last built again) and lays the overlay out at its size with each update.
//! The host draws the overlay's borrowed document ([`ruin_document_perf_overlay`]) with a core of its own over the
//! page, as it draws the inspector's. Its buttons freeze the graph, step back through the frames kept and save them
//! as a recording `ruin capture` and the inspector open. It's in every build: hidden, it keeps nothing and costs
//! one check an update and an input.

use ruin::Change;
use std::ffi::c_char;
use std::time::Duration;

use ruin::render::{CostSource, FrameCosts, PerfOverlay};
use ruin::{Document, Input, User};

use crate::document::RuinDocument;
use crate::ffi::{
    Fail, RUIN_ERROR_FORMAT, RUIN_ERROR_IO, RUIN_ERROR_RANGE, RuinChange, RuinStatus, utf8, with, with_change,
    with_status,
};

/// A document's perf overlay, and the handle its document is lent out by.
///
/// The overlay's document lives in `handle` between calls, for the host to read and draw; the overlay holds it
/// (and `handle` a stand-in) only while it's working, in [`Perf::with`].
pub(crate) struct Perf {
    overlay: PerfOverlay,
    /// The shown overlay's document, by the generation it's of.
    handle: Option<(u64, Box<RuinDocument>)>,
}

impl Perf {
    fn new() -> Perf {
        Perf {
            overlay: PerfOverlay::new(),
            handle: None,
        }
    }

    /// Calls `f` with the overlay holding its document, then lends the document out again: as a new handle (a
    /// core draws it afresh) when the overlay was shown anew.
    fn with<R>(&mut self, f: impl FnOnce(&mut PerfOverlay) -> R) -> R {
        self.swap();
        let r = f(&mut self.overlay);
        let generation = self.overlay.generation();
        match self.overlay.document_mut() {
            None => self.handle = None,
            Some(doc) => {
                if self.handle.as_ref().is_none_or(|(g, _)| *g != generation) {
                    let stand_in = Document::from_html("ruin-perf-overlay.html", "");
                    self.handle = Some((generation, Box::new(RuinDocument::new(stand_in))));
                }
                let (_, handle) = self.handle.as_mut().expect("just made");
                std::mem::swap(doc, &mut handle.doc);
            }
        }
        r
    }

    /// Swaps the overlay's document and the stand-in between the overlay and the handle.
    fn swap(&mut self) {
        let generation = self.overlay.generation();
        if let (Some(doc), Some((g, handle))) = (self.overlay.document_mut(), self.handle.as_mut())
            && *g == generation
        {
            std::mem::swap(doc, &mut handle.doc);
        }
    }

    /// The page was replaced: a shown overlay starts over.
    #[cfg(feature = "browser")]
    pub(crate) fn restart(&mut self) {
        if self.overlay.is_shown() {
            self.with(|o| {
                o.set_shown(false);
                o.set_shown(true);
            });
        }
    }

    pub(crate) fn takes_input(&self) -> bool {
        self.overlay.takes_input()
    }

    /// Gives the overlay first look at the user's `input`: its hotkey, and the pointer over it.
    pub(crate) fn input(&mut self, input: Input<'_>) -> bool {
        self.with(|o| o.input(input))
    }

    /// After `page`'s update to `size` pixels at `scale`: the overlay records the frame (counting its costs as
    /// the GPU draws a frame afresh, a few times a second) and its document is laid out at the same size.
    pub(crate) fn update(&mut self, page: &mut Document, size: (u32, u32), scale: f32) {
        if !self.overlay.is_shown() {
            return;
        }
        let costs = self.overlay.wants_costs(page).then(|| {
            let list = page.current()?.display_list.scaled(scale);
            Some(FrameCosts::of_list(&list, page.engine_mut()))
        });
        self.with(|o| o.sync(page, costs.flatten().as_ref(), CostSource::List));
        if let Some((_, handle)) = &mut self.handle {
            handle.doc.set_time(page.time());
            handle.update_frame(size.0, size.1, scale);
        }
    }

    /// What the core drawing `page` did with its newest update: where it built it again, the overlay says so.
    #[cfg(feature = "gpu")]
    pub(crate) fn rendered(&mut self, page: &Document, note: ruin::document::RenderNote) {
        if !self.overlay.is_shown() {
            return;
        }
        if let Some(frame) = page.frame_history().last().map(|r| r.frame) {
            self.with(|o| o.note_render(page, frame, note));
        }
    }
}

/// The document's perf overlay, made the first time it's asked for.
fn perf(d: &mut RuinDocument) -> &mut Perf {
    d.perf.get_or_insert_with(|| Box::new(Perf::new()))
}

/// Shows the perf overlay over the document (`shown`) or hides it. Shown, the document's updates record each frame
/// into it and lay it out at the update's size; hidden, it lets go of everything it kept. Hidden by default.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_show_perf_overlay(doc: *mut RuinDocument, shown: bool) -> RuinStatus {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with_status(doc, |d| {
            let p = perf(d);
            if shown != p.overlay.is_shown() {
                p.with(|o| o.set_shown(shown));
            }
            Ok(())
        })
    }
}

/// Whether the document's perf overlay is shown: by [`ruin_document_show_perf_overlay`], or its key.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_perf_overlay_shown(doc: *mut RuinDocument) -> bool {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with(doc, false, |d| {
            Ok(d.perf.as_ref().is_some_and(|p| p.overlay.is_shown()))
        })
    }
}

/// The key that shows and hides the perf overlay for user 1, as `"F3"` or `"Ctrl+Shift+P"` (UTF-8): a key's name or
/// code, after any of Ctrl, Shift, Alt and Meta joined by `+`. Its press and release don't reach the page. An empty
/// or null `key` takes the key away, as a shipped game has it. Fails with [`RUIN_ERROR_FORMAT`] for a key that
/// doesn't read, and changes nothing.
///
/// # Safety
///
/// `doc` is null or a live document; `key` is null or points to `len` readable bytes (to a NUL byte, for
/// `RUIN_NUL`).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_set_perf_overlay_key(
    doc: *mut RuinDocument,
    key: *const c_char,
    len: usize,
) -> RuinChange {
    // SAFETY: the caller promises `doc` is null or live, and `len` readable bytes at `key`.
    unsafe {
        with_change(doc, |d| {
            let key = utf8(key, len, "key")?;
            let set = perf(d).overlay.set_hotkey((!key.is_empty()).then_some(key)).result();
            let changed = set.map_err(|e| Fail::new(RUIN_ERROR_FORMAT, e.to_string()))?;
            Ok(Change::when(changed))
        })
    }
}

/// The frame time the perf overlay's graph marks with its line, and measures slow and hitching frames by: a sixtieth
/// of a second by default. Fails with [`RUIN_ERROR_RANGE`] unless it's above zero and finite.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_set_perf_overlay_budget(doc: *mut RuinDocument, seconds: f64) -> RuinChange {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with_change(doc, |d| {
            let budget = Duration::try_from_secs_f64(seconds)
                .ok()
                .filter(|b| !b.is_zero())
                .ok_or_else(|| Fail::new(RUIN_ERROR_RANGE, format!("{seconds} s isn't a frame time")))?;
            Ok(perf(d).with(|o| o.set_budget(budget)))
        })
    }
}

/// The shown perf overlay's borrowed document, or null while it's hidden. The owner's update lays it out at the
/// same size, scale and time. Fetch it after updating the owner, feed it to a separate `ruin_core_update`, and
/// draw that core over the page. Shown anew, it's a new document, which a retained core draws afresh.
///
/// # Safety
///
/// `doc` is null or live. The returned handle is owned by `doc`: never free it, change it, update it, or send it
/// input. It may only be read, drawn on the CPU or given to `ruin_core_update`. Its borrow ends at the next call
/// that changes the owner (input, update, showing or hiding, free). Fetch it again each frame.
#[unsafe(no_mangle)]
#[cfg_attr(abi, returns(borrowed))]
pub unsafe extern "C" fn ruin_document_perf_overlay(doc: *mut RuinDocument) -> *mut RuinDocument {
    // SAFETY: the caller promises a null or live document and respects the returned borrow.
    unsafe {
        with(doc, std::ptr::null_mut(), |d| {
            Ok(d.perf
                .as_mut()
                .and_then(|p| p.handle.as_mut())
                .map_or(std::ptr::null_mut(), |(_, h)| &mut **h))
        })
    }
}

/// Saves the frames the shown perf overlay keeps to a recording file at `path` (UTF-8; `.ruincap` by
/// convention), which `ruin capture` and the inspector open to step through. The overlay's Save button saves to
/// the folder `RUIN_CAPTURE_DIR` names, or the working folder. [`RUIN_ERROR_IO`] when the file can't be written.
///
/// # Safety
///
/// `doc` is null or a live document; `path` points to `len` readable bytes (to a NUL byte, for `RUIN_NUL`).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_save_perf_overlay(
    doc: *mut RuinDocument,
    path: *const c_char,
    len: usize,
) -> RuinStatus {
    // SAFETY: the caller promises `doc` is null or live, and `len` readable bytes at `path`.
    unsafe {
        with_status(doc, |d| {
            let path = utf8(path, len, "path")?;
            let recording = d.perf.as_ref().map(|p| p.overlay.recording()).unwrap_or_default();
            // An empty recording still opens: it has no frames to step through.
            recording
                .write_file(path)
                .map_err(|e| Fail::new(RUIN_ERROR_IO, format!("can't write {path}: {e}")))
        })
    }
}

/// Whether input from `user` may go to the perf overlay first.
pub(crate) fn hears(d: &RuinDocument, user: User) -> bool {
    user == User::FIRST && d.perf.as_ref().is_some_and(|p| p.takes_input())
}
