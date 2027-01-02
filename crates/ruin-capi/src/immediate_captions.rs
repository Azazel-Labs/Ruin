//! Captions for C immediate-mode hosts: what's said and heard, written over the page's bottom.

use crate::ffi::{
    Fail, Handle, RUIN_ERROR_STATE, RUIN_OK, RuinChange, RuinStatus, RuinStr, free, guard, handle, string, with_change,
    with_status,
};
use crate::immediate::{RuinUi, with_ui};
use ruin::Change;
use ruin::im::{Caption, CaptionId, CaptionSize, Captions};

/// How big captions are, one of `RUIN_CAPTION_SIZE_*`: a setting for the player. Each grows with the view, and with the
/// size the player set their system's text to.
pub type RuinCaptionSize = u32;

/// A 28th of the view's height, and at least 16 pixels: what they are until ruin_captions_set_size.
pub const RUIN_CAPTION_SIZE_MEDIUM: RuinCaptionSize = 0;
/// Three quarters of RUIN_CAPTION_SIZE_MEDIUM.
pub const RUIN_CAPTION_SIZE_SMALL: RuinCaptionSize = 1;
/// Half as big again as RUIN_CAPTION_SIZE_MEDIUM.
pub const RUIN_CAPTION_SIZE_LARGE: RuinCaptionSize = 2;
/// Twice RUIN_CAPTION_SIZE_MEDIUM.
pub const RUIN_CAPTION_SIZE_EXTRA_LARGE: RuinCaptionSize = 3;

/// The captions a host shows, and how the player wants them. The host owns it, adds to it as things are said, and frees
/// it with [`ruin_captions_free`].
pub struct RuinCaptions {
    pub(crate) value: Captions,
    /// The last id given out from this list.
    last: u64,
    poisoned: bool,
}

impl Handle for RuinCaptions {
    const NAME: &'static str = "captions";
    fn poisoned(&mut self) -> &mut bool {
        &mut self.poisoned
    }
}

/// An empty list of captions, or null on failure.
#[unsafe(no_mangle)]
#[cfg_attr(abi, returns(owned))]
pub extern "C" fn ruin_captions_new() -> *mut RuinCaptions {
    guard(std::ptr::null_mut(), || {
        Ok(Box::into_raw(Box::new(RuinCaptions {
            value: Captions::new(),
            last: 0,
            poisoned: false,
        })))
    })
}

/// Frees a list of captions; null does nothing.
///
/// # Safety
/// `captions` is null or a live list not in use by another call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_captions_free(captions: *mut RuinCaptions) {
    // SAFETY: the caller gives ownership of a live list, or null.
    unsafe { free(captions) }
}

/// Shows `text` under the other captions, after the name of its `speaker` (empty for none), for as long as it takes to
/// read. A sound is written in brackets: "[a door creaks]". Can be called outside a frame.
///
/// # Safety
/// `captions` is null or a live list used by this call alone; `speaker` and `text` are readable UTF-8.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_captions_show(
    captions: *mut RuinCaptions,
    speaker: RuinStr,
    text: RuinStr,
) -> RuinStatus {
    // SAFETY: the caller provides a live, exclusively used list and readable text.
    unsafe {
        with_status(captions, |c| {
            c.last = c.value.show(Caption::new(string(text)?).speaker(string(speaker)?)).0;
            Ok(())
        })
    }
}

/// Shows `text` as [`ruin_captions_show`] does, for `seconds`: as long as its recording, or infinity to stay until it's
/// dismissed. `id`, unless it's null, is set to the caption's own, never 0 and never used again, for
/// ruin_captions_dismiss.
///
/// # Safety
/// `captions` is null or a live list used by this call alone; `speaker` and `text` are readable UTF-8; `id` is null or
/// writable.
#[unsafe(no_mangle)]
#[cfg_attr(abi, out(id), optional(id))]
pub unsafe extern "C" fn ruin_captions_show_for(
    captions: *mut RuinCaptions,
    speaker: RuinStr,
    text: RuinStr,
    seconds: f64,
    id: *mut u64,
) -> RuinStatus {
    // SAFETY: the caller provides a live, exclusively used list, readable text and a writable id, or null.
    unsafe {
        with_status(captions, |c| {
            if seconds.is_nan() || seconds <= 0.0 {
                return Err(Fail::range("a caption's seconds must be more than 0"));
            }
            let caption = Caption::new(string(text)?).speaker(string(speaker)?);
            c.last = c.value.show(caption.seconds(seconds)).0;
            if let Some(id) = id.as_mut() {
                *id = c.last;
            }
            Ok(())
        })
    }
}

/// Takes caption `id` away before its time. RUIN_UNCHANGED says that it had gone already, and an id never given out
/// fails.
///
/// # Safety
/// `captions` is null or a live list used by this call alone.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_captions_dismiss(captions: *mut RuinCaptions, id: u64) -> RuinChange {
    // SAFETY: the caller provides a live, exclusively used list.
    unsafe {
        with_change(captions, |c| {
            if id == 0 || id > c.last {
                return Err(Fail::range("no caption had this id"));
            }
            Ok(Change::when(c.value.dismiss(CaptionId(id))))
        })
    }
}

/// Makes captions this big.
///
/// # Safety
/// `captions` is null or a live list used by this call alone.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_captions_set_size(captions: *mut RuinCaptions, size: RuinCaptionSize) -> RuinChange {
    // SAFETY: the caller provides a live, exclusively used list.
    unsafe {
        with_change(captions, |c| {
            let size = match size {
                RUIN_CAPTION_SIZE_MEDIUM => CaptionSize::Medium,
                RUIN_CAPTION_SIZE_SMALL => CaptionSize::Small,
                RUIN_CAPTION_SIZE_LARGE => CaptionSize::Large,
                RUIN_CAPTION_SIZE_EXTRA_LARGE => CaptionSize::ExtraLarge,
                _ => return Err(Fail::range("unknown caption size")),
            };
            Ok(c.value.set_size(size))
        })
    }
}

/// Has the black behind captions hide this much of the game: from 0, nothing, to 1, all. It's 0.75 until then.
///
/// # Safety
/// `captions` is null or a live list used by this call alone.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_captions_set_background(captions: *mut RuinCaptions, background: f32) -> RuinChange {
    // SAFETY: the caller provides a live, exclusively used list.
    unsafe {
        with_change(captions, |c| {
            if !(0.0..=1.0).contains(&background) {
                return Err(Fail::range("a caption's background is from 0 to 1"));
            }
            Ok(c.value.set_background(background))
        })
    }
}

/// Shows who speaks, as captions do until then, or only what they say.
///
/// # Safety
/// `captions` is null or a live list used by this call alone.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_captions_set_speakers(captions: *mut RuinCaptions, shown: bool) -> RuinChange {
    // SAFETY: the caller provides a live, exclusively used list.
    unsafe { with_change(captions, |c| Ok(c.value.set_speakers(shown))) }
}

/// Shows the image `name` beside the captions, for a video of someone who signs what's said, or nothing with an empty
/// one. The host draws the video's frames into that image, as into any other of its images.
///
/// # Safety
/// `captions` is null or a live list used by this call alone; `name` is readable UTF-8.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_captions_set_signs(captions: *mut RuinCaptions, name: RuinStr) -> RuinChange {
    // SAFETY: the caller provides a live, exclusively used list and readable text.
    unsafe { with_change(captions, |c| Ok(c.value.set_signs(Some(string(name)?)))) }
}

/// Stops the time of every caption while the game is paused, and its voices with it, or lets it go on.
///
/// # Safety
/// `captions` is null or a live list used by this call alone.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_captions_set_paused(captions: *mut RuinCaptions, paused: bool) -> RuinChange {
    // SAFETY: the caller provides a live, exclusively used list.
    unsafe { with_change(captions, |c| Ok(c.value.set_paused(paused))) }
}

/// Draws `captions` over the page's bottom, the newest last, as the player wants them, and takes away those whose time
/// is up. Call it in every frame, wherever in the UI, even with none to show.
///
/// # Safety
/// `ui` is the current callback's builder; `captions` is a live list used by this call alone.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_ui_captions(ui: *mut RuinUi, captions: *mut RuinCaptions) -> RuinStatus {
    // SAFETY: the caller provides the scoped builder and a live, exclusively used list.
    unsafe {
        with_ui(ui, RUIN_ERROR_STATE, |ui, _error| {
            ui.captions(&mut handle(captions)?.value);
            Ok(RUIN_OK)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ffi::{RUIN_CHANGE_FAILED, RUIN_CHANGED, RUIN_ERROR_RANGE, RUIN_UNCHANGED, ruin_last_status};

    #[test]
    fn captions_are_kept_set_and_refused() {
        let text = |s: &'static str| RuinStr {
            ptr: s.as_ptr().cast(),
            len: s.len(),
        };
        // SAFETY: the list is live until it's freed, the texts are static, and the id is this test's own.
        unsafe {
            let c = ruin_captions_new();
            assert_eq!(ruin_captions_show(c, text("Mara"), text("Run!")), RUIN_OK);
            let mut id = 0;
            let show = |seconds, id| ruin_captions_show_for(c, text(""), text("[wind]"), seconds, id);
            assert_eq!(show(f64::INFINITY, &raw mut id), RUIN_OK);
            assert_eq!((id, (*c).value.len()), ((*c).last, 2));
            for seconds in [0.0, -1.0, f64::NAN] {
                assert_eq!(show(seconds, std::ptr::null_mut()), RUIN_ERROR_RANGE);
            }
            assert_eq!(ruin_captions_dismiss(c, id), RUIN_CHANGED);
            assert_eq!(ruin_captions_dismiss(c, id), RUIN_UNCHANGED);
            assert_eq!(ruin_captions_dismiss(c, 0), RUIN_CHANGE_FAILED);
            assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
            assert_eq!(ruin_captions_set_size(c, RUIN_CAPTION_SIZE_MEDIUM), RUIN_UNCHANGED);
            assert_eq!(ruin_captions_set_size(c, RUIN_CAPTION_SIZE_EXTRA_LARGE), RUIN_CHANGED);
            assert_eq!(ruin_captions_set_size(c, 4), RUIN_CHANGE_FAILED);
            assert_eq!((*c).value.size(), CaptionSize::ExtraLarge);
            assert_eq!(ruin_captions_set_background(c, 0.75), RUIN_UNCHANGED);
            for wrong in [-0.1, 1.1, f32::NAN] {
                assert_eq!(ruin_captions_set_background(c, wrong), RUIN_CHANGE_FAILED);
            }
            assert_eq!(ruin_captions_set_speakers(c, false), RUIN_CHANGED);
            assert_eq!(ruin_captions_set_signs(c, text("")), RUIN_UNCHANGED);
            assert_eq!(ruin_captions_set_signs(c, text("interpreter")), RUIN_CHANGED);
            assert_eq!((*c).value.signs(), Some("interpreter"));
            assert_eq!(ruin_captions_set_paused(c, true), RUIN_CHANGED);
            ruin_captions_free(c);
        }
    }
}
