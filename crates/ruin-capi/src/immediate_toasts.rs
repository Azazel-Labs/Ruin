//! Toasts for C immediate-mode hosts: short messages over the page's corner that go away by themselves.

use crate::ffi::{
    Fail, Handle, RUIN_ERROR_STATE, RUIN_OK, RuinChange, RuinStatus, RuinStr, free, guard, handle, string, with_change,
    with_status,
};
use crate::immediate::{RuinUi, with_ui};
use ruin::Change;
use ruin::im::{Level, Toast, ToastId, Toasts};

/// How much a toast says, one of `RUIN_TOAST_LEVEL_*`: its color, and whether a screen reader says it at once.
pub type RuinToastLevel = u32;

/// Something to know: what ruin_toasts_show says.
pub const RUIN_TOAST_LEVEL_INFO: RuinToastLevel = 0;
/// Of use to who makes the program.
pub const RUIN_TOAST_LEVEL_DEBUG: RuinToastLevel = 1;
/// Something to look at.
pub const RUIN_TOAST_LEVEL_WARN: RuinToastLevel = 2;
/// Something went wrong.
pub const RUIN_TOAST_LEVEL_ERROR: RuinToastLevel = 3;

/// How long ruin_toasts_show shows a toast, in seconds.
pub const RUIN_TOAST_SECONDS: u32 = 5;
const _: () = assert!(RUIN_TOAST_SECONDS as f64 == ruin::components::TOAST_SECONDS);

/// The toasts a host shows. The host owns it, adds to it whenever it likes, and frees it with [`ruin_toasts_free`].
pub struct RuinToasts {
    pub(crate) value: Toasts,
    /// The last id given out from this list.
    last: u64,
    poisoned: bool,
}

impl Handle for RuinToasts {
    const NAME: &'static str = "toasts";
    fn poisoned(&mut self) -> &mut bool {
        &mut self.poisoned
    }
}

/// An empty list of toasts, or null on failure.
#[unsafe(no_mangle)]
#[cfg_attr(abi, returns(owned))]
pub extern "C" fn ruin_toasts_new() -> *mut RuinToasts {
    guard(std::ptr::null_mut(), || {
        Ok(Box::into_raw(Box::new(RuinToasts {
            value: Toasts::new(),
            last: 0,
            poisoned: false,
        })))
    })
}

/// Frees a list of toasts; null does nothing.
///
/// # Safety
/// `toasts` is null or a live list not in use by another call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_toasts_free(toasts: *mut RuinToasts) {
    // SAFETY: the caller gives ownership of a live list, or null.
    unsafe { free(toasts) }
}

/// Shows `text` under the other toasts for RUIN_TOAST_SECONDS. Can be called outside a frame.
///
/// # Safety
/// `toasts` is null or a live list used by this call alone; `text` is readable UTF-8.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_toasts_show(toasts: *mut RuinToasts, text: RuinStr) -> RuinStatus {
    // SAFETY: the caller provides a live, exclusively used list and readable text.
    unsafe {
        with_status(toasts, |t| {
            t.last = t.value.show(string(text)?).0;
            Ok(())
        })
    }
}

/// Shows `text` under the other toasts in its level's color, for `seconds`: infinity to stay until it's dismissed.
/// `id`, unless it's null, is set to the toast's own, never 0 and never used again, for ruin_toasts_dismiss.
///
/// # Safety
/// `toasts` is null or a live list used by this call alone; `text` is readable UTF-8; `id` is null or writable.
#[unsafe(no_mangle)]
#[cfg_attr(abi, out(id), optional(id))]
pub unsafe extern "C" fn ruin_toasts_show_with(
    toasts: *mut RuinToasts,
    text: RuinStr,
    level: RuinToastLevel,
    seconds: f64,
    id: *mut u64,
) -> RuinStatus {
    // SAFETY: the caller provides a live, exclusively used list, readable text and a writable id, or null.
    unsafe {
        with_status(toasts, |t| {
            if seconds.is_nan() || seconds <= 0.0 {
                return Err(Fail::range("a toast's seconds must be more than 0"));
            }
            let level = match level {
                RUIN_TOAST_LEVEL_INFO => Level::Info,
                RUIN_TOAST_LEVEL_DEBUG => Level::Debug,
                RUIN_TOAST_LEVEL_WARN => Level::Warn,
                RUIN_TOAST_LEVEL_ERROR => Level::Error,
                _ => return Err(Fail::range("unknown toast level")),
            };
            t.last = t.value.show(Toast::new(string(text)?).level(level).seconds(seconds)).0;
            if let Some(id) = id.as_mut() {
                *id = t.last;
            }
            Ok(())
        })
    }
}

/// Takes toast `id` away before its time. RUIN_UNCHANGED says that it had gone already, and an id never given out
/// fails.
///
/// # Safety
/// `toasts` is null or a live list used by this call alone.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_toasts_dismiss(toasts: *mut RuinToasts, id: u64) -> RuinChange {
    // SAFETY: the caller provides a live, exclusively used list.
    unsafe {
        with_change(toasts, |t| {
            if id == 0 || id > t.last {
                return Err(Fail::range("no toast had this id"));
            }
            Ok(Change::when(t.value.dismiss(ToastId(id))))
        })
    }
}

/// Draws `toasts` over the page's bottom right corner, the newest last, and takes away those whose time is up or that
/// the user closed. Their time stops while the pointer is over them or the focus is in them. Call it in every frame,
/// wherever in the UI, even with none to show.
///
/// # Safety
/// `ui` is the current callback's builder; `toasts` is a live list used by this call alone.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_ui_toasts(ui: *mut RuinUi, toasts: *mut RuinToasts) -> RuinStatus {
    // SAFETY: the caller provides the scoped builder and a live, exclusively used list.
    unsafe {
        with_ui(ui, RUIN_ERROR_STATE, |ui, _error| {
            ui.toasts(&mut handle(toasts)?.value);
            Ok(RUIN_OK)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ffi::{RUIN_CHANGE_FAILED, RUIN_CHANGED, RUIN_ERROR_RANGE, RUIN_UNCHANGED, ruin_last_status};

    #[test]
    fn toasts_are_kept_dismissed_and_refused() {
        let text = |s: &'static str| RuinStr {
            ptr: s.as_ptr().cast(),
            len: s.len(),
        };
        // SAFETY: the list is live until it's freed, the texts are static, and the id is this test's own.
        unsafe {
            let t = ruin_toasts_new();
            assert_eq!(ruin_toasts_show(t, text("Saved")), RUIN_OK);
            let mut id = 0;
            let show = |level, seconds, id| ruin_toasts_show_with(t, text("Lost"), level, seconds, id);
            assert_eq!(show(RUIN_TOAST_LEVEL_ERROR, f64::INFINITY, &raw mut id), RUIN_OK);
            assert_eq!((id, (*t).value.len()), ((*t).last, 2));
            for seconds in [0.0, -1.0, f64::NAN] {
                assert_eq!(
                    show(RUIN_TOAST_LEVEL_INFO, seconds, std::ptr::null_mut()),
                    RUIN_ERROR_RANGE
                );
            }
            assert_eq!(show(4, 1.0, std::ptr::null_mut()), RUIN_ERROR_RANGE);
            assert_eq!(ruin_toasts_dismiss(t, id), RUIN_CHANGED);
            assert_eq!(ruin_toasts_dismiss(t, id), RUIN_UNCHANGED);
            assert_eq!((*t).value.len(), 1);
            for never in [0, id + 1] {
                assert_eq!(ruin_toasts_dismiss(t, never), RUIN_CHANGE_FAILED);
                assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
            }
            ruin_toasts_free(t);
        }
    }
}
