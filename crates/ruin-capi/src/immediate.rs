//! ImGui-style UI through the same retained document, CSS, input, focus and renderer as markup.
//!
//! Mount a context in a dedicated element, send input to its document, call [`ruin_im_frame`] each frame,
//! then update the document and render core. A callback builds widgets in order; container callbacks nest
//! them. Stable labels (`##id`, `###id`) and scopes identify widgets. Omitted widgets are removed.
//!
//! Callbacks are synchronous. Only the `RuinUi` passed to the current callback may be used, only on this
//! thread, and only until it returns. Do not call document, context, or render-core functions on this page
//! from a callback: use the UI functions. Do not throw C++ exceptions or longjmp through Ruin. Inputs and
//! values are borrowed only for their call; no host string or value pointer is retained.

use std::cell::Cell;
use std::ffi::c_void;
use std::fmt::Write;

use ruin::NodeId;
use ruin::im::{Context, Response, Ui};

#[cfg(test)]
mod tests;

use crate::document::{RuinDocument, RuinNode, handle_of};
use crate::ffi::{
    Fail, Handle, RUIN_ERROR_NULL, RUIN_ERROR_PANIC, RUIN_ERROR_STATE, RUIN_OK, RuinStatus, RuinStr, free, guard, keep,
    last_failure, run, with, with_status,
};

/// A context tied to the document and root it was created for. Free it before freeing that document.
/// Freeing it leaves its last widgets in the document; removing its root removes those widgets.
pub struct RuinIm {
    context: Context,
    document: u64,
    root: NodeId,
    out: String,
    poisoned: bool,
}

impl Handle for RuinIm {
    const NAME: &'static str = "immediate-mode context";
    fn poisoned(&mut self) -> &mut bool {
        &mut self.poisoned
    }
}

/// A borrowed frame builder, valid only during the callback that receives it. Never free or retain it.
#[cfg_attr(abi, scoped)]
pub struct RuinUi {
    raw: *mut c_void,
    error: *const Cell<RuinStatus>,
}

/// Builds a frame or a container. Null is rejected. `data` is the host's own pointer, passed unchanged.
#[cfg_attr(abi, called(during))]
pub type RuinBuild = Option<unsafe extern "C" fn(ui: *mut RuinUi, data: *mut c_void)>;

/// What a widget did with input since the previous frame. A zero node means the call failed.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RuinUiResponse {
    pub node: RuinNode,
    pub clicked: bool,
    pub changed: bool,
    pub hovered: bool,
    pub held: bool,
    pub submitted: bool,
}

impl From<Response> for RuinUiResponse {
    fn from(r: Response) -> Self {
        Self {
            node: handle_of(r.node()),
            clicked: r.clicked(),
            changed: r.changed(),
            hovered: r.hovered(),
            held: r.held(),
            submitted: r.submitted(),
        }
    }
}

/// Mounts in `root`, replacing its children and installing the component theme. Other markup stays intact.
/// A zero root mounts in the body. Returns null on failure; a root must be an element.
///
/// # Safety
/// `doc` is null or a live document exclusively used during this call.
#[unsafe(no_mangle)]
#[cfg_attr(
    abi,
    returns(owned),
    free_before(doc),
    element(no = "immediate mode builds in it, with a handle of its own")
)]
pub unsafe extern "C" fn ruin_im_new(doc: *mut RuinDocument, root: RuinNode) -> *mut RuinIm {
    // SAFETY: the caller provides a live, exclusively used document.
    unsafe {
        with(doc, std::ptr::null_mut(), |d| {
            let root = if root == 0 {
                ruin::components::body(&mut d.doc)
            } else {
                d.node(root)?
            };
            let context = Context::mount(&mut d.doc, root).map_err(|e| Fail::range(e.to_string()))?;
            Ok(Box::into_raw(Box::new(RuinIm {
                context,
                document: d.id,
                root,
                out: String::new(),
                poisoned: false,
            })))
        })
    }
}

/// Frees a context; null does nothing. Its document and its last widgets remain alive.
///
/// # Safety
/// `im` is null or live and not inside a frame or another call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_im_free(im: *mut RuinIm) {
    // SAFETY: the caller gives ownership of a live context or null.
    unsafe { free(im) }
}

/// Builds a frame on the context's original document. Returns the first widget error, if any; subsequent
/// widget calls in that frame do nothing. An error can leave partial edits; rebuild the next frame. A panic
/// poisons both handles. Duplicate IDs are available through [`ruin_im_problems`].
///
/// # Safety
/// Both handles are null or live and exclusively used. The callback obeys the module's borrowing contract.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_im_frame(
    im: *mut RuinIm,
    doc: *mut RuinDocument,
    build: RuinBuild,
    data: *mut c_void,
) -> RuinStatus {
    // SAFETY: the caller provides exclusive handles and a callback obeying the frame contract.
    unsafe {
        with_status(im, |im| {
            let result = with_status(doc, |d| {
                if d.id != im.document || d.doc.tree().element(im.root).is_none() {
                    return Err(Fail::new(
                        RUIN_ERROR_STATE,
                        "the context's original document and root must still exist",
                    ));
                }
                require_build(build)?;
                let error = Cell::new(RUIN_OK);
                im.context
                    .frame(&mut d.doc, |ui| ui.sites_unknown(|ui| invoke(ui, build, data, &error)));
                if error.get() != RUIN_OK {
                    if error.get() == RUIN_ERROR_PANIC {
                        *d.poisoned() = true;
                    }
                    return Err(last_failure(error.get()));
                }
                Ok(())
            });
            if result == RUIN_ERROR_PANIC {
                im.poisoned = true;
            }
            if result != RUIN_OK {
                return Err(last_failure(result));
            }
            Ok(())
        })
    }
}

/// Duplicate widget IDs in the last frame, empty when there are none. Valid until the next call on `im`.
///
/// # Safety
/// `im` is null or a live context outside its frame callback.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_im_problems(im: *mut RuinIm) -> RuinStr {
    // SAFETY: the caller provides an exclusively used context outside its frame.
    unsafe {
        with(im, RuinStr::EMPTY, |im| {
            let mut text = String::new();
            for p in im.context.problems() {
                let _ = writeln!(text, "{p:?}");
            }
            Ok(keep(&mut im.out, &text))
        })
    }
}

pub(crate) fn require_build(build: RuinBuild) -> Result<(), Fail> {
    if build.is_none() {
        Err(Fail::null("build callback"))
    } else {
        Ok(())
    }
}

/// Invokes C with a fresh, scoped handle, reborrowing the current Rust builder for exactly the callback.
pub(crate) unsafe fn invoke(ui: &mut Ui<'_>, build: RuinBuild, data: *mut c_void, error: &Cell<RuinStatus>) {
    invoke_with(ui, error, |bridge| {
        if let Some(build) = build {
            // SAFETY: the caller guarantees the callback uses only this bridge and only until it returns.
            unsafe { build(bridge, data) };
        }
    });
}

pub(crate) fn invoke_with(ui: &mut Ui<'_>, error: &Cell<RuinStatus>, build: impl FnOnce(*mut RuinUi)) {
    if error.get() != RUIN_OK {
        return;
    }
    let mut bridge = RuinUi {
        raw: (ui as *mut Ui<'_>).cast(),
        error,
    };
    build(&mut bridge);
}

pub(crate) unsafe fn with_ui<T: Copy>(
    ui: *mut RuinUi,
    fail: T,
    f: impl FnOnce(&mut Ui<'_>, &Cell<RuinStatus>) -> Result<T, Fail>,
) -> T {
    guard(fail, || {
        // SAFETY: a nonnull ui is the live bridge passed to the current callback, exclusively used here.
        let h = unsafe { ui.as_mut() }.ok_or_else(|| Fail::new(RUIN_ERROR_NULL, "ui is null"))?;
        // SAFETY: both pointers refer to the frame's stack and outlive this synchronous call; the Rust builder
        // is exclusively reborrowed, while the error Cell is shared with nested callbacks.
        let (raw, error) = unsafe { (&mut *h.raw.cast::<Ui<'_>>(), &*h.error) };
        if error.get() != RUIN_OK {
            return Ok(fail);
        }
        match run(|| f(raw, error)) {
            Ok(value) => Ok(value),
            Err(status) => {
                error.set(status);
                Ok(fail)
            }
        }
    })
}
