//! ## Input capabilities and output resolution for CSS media queries
//! Describe the primary pointer and the union of all available pointers explicitly; pointer events do not
//! change this state. Primary and aggregate values are independent, including a keyboard-first host with a mouse.

use crate::document::SprigDocument;
use crate::ffi::{Fail, SprigStatus, with, with_status};
use sprig::{MediaInput, MediaResolution, PointerAccuracy};

pub type SprigPointerAccuracy = u32;
/// No primary pointing device.
pub const SPRIG_POINTER_NONE: SprigPointerAccuracy = 0;
/// Coarse pointing (for example, a touch screen).
pub const SPRIG_POINTER_COARSE: SprigPointerAccuracy = 1;
/// Fine pointing (for example, a mouse).
pub const SPRIG_POINTER_FINE: SprigPointerAccuracy = 2;

/// Media-query capabilities. Defaults to no pointing devices. Aggregate values describe all available
/// pointing devices, including the primary; both any_coarse and any_fine may be true.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SprigMediaInput {
    pub pointer: SprigPointerAccuracy,
    pub hover: bool,
    pub any_coarse: bool,
    pub any_fine: bool,
    pub any_hover: bool,
}

/// Supply pointing capabilities for the next update. An unknown pointer constant returns SPRIG_ERROR_RANGE
/// without changing any capability. This does not change pointer routing or :hover interaction state.
/// # Safety
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sprig_document_set_media_input(
    doc: *mut SprigDocument,
    input: SprigMediaInput,
) -> SprigStatus {
    // SAFETY: caller promises doc is null or live.
    unsafe {
        with_status(doc, |d| {
            let pointer = match input.pointer {
                SPRIG_POINTER_NONE => PointerAccuracy::None,
                SPRIG_POINTER_COARSE => PointerAccuracy::Coarse,
                SPRIG_POINTER_FINE => PointerAccuracy::Fine,
                _ => return Err(Fail::range("unknown media pointer accuracy")),
            };
            d.doc.set_media_input(MediaInput {
                pointer,
                hover: input.hover,
                any_coarse: input.any_coarse,
                any_fine: input.any_fine,
                any_hover: input.any_hover,
            });
            Ok(())
        })
    }
}

/// Read current pointing capabilities; on error returns defaults and sets the thread's last status.
/// # Safety
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sprig_document_media_input(doc: *mut SprigDocument) -> SprigMediaInput {
    // SAFETY: caller promises doc is null or live.
    unsafe {
        with(doc, SprigMediaInput::default(), |d| {
            let i = d.doc.media_input();
            Ok(SprigMediaInput {
                pointer: match i.pointer {
                    PointerAccuracy::None => SPRIG_POINTER_NONE,
                    PointerAccuracy::Coarse => SPRIG_POINTER_COARSE,
                    PointerAccuracy::Fine => SPRIG_POINTER_FINE,
                },
                hover: i.hover,
                any_coarse: i.any_coarse,
                any_fine: i.any_fine,
                any_hover: i.any_hover,
            })
        })
    }
}

/// Override media resolution in output pixels per CSS pixel. Positive finite values or positive infinity
/// (vector output) are accepted; zero restores automatic use of the update's scale. Other values are errors
/// and leave the override unchanged. This affects media queries only, not layout or render scaling.
/// # Safety
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sprig_document_set_media_resolution(doc: *mut SprigDocument, dppx: f32) -> SprigStatus {
    // SAFETY: caller promises doc is null or live.
    unsafe {
        with_status(doc, |d| {
            let resolution = if dppx == 0.0 {
                None
            } else if dppx == f32::INFINITY {
                Some(MediaResolution::INFINITE)
            } else {
                Some(
                    MediaResolution::dppx(dppx)
                        .ok_or_else(|| Fail::range("media resolution must be positive or zero for automatic"))?,
                )
            };
            d.media_resolution_override = resolution;
            d.doc.set_media_resolution(
                resolution.unwrap_or_else(|| MediaResolution::dppx(d.scale).expect("validated scale")),
            );
            Ok(())
        })
    }
}

/// Current media resolution in dppx, or positive infinity for vector output. Defaults to 1 before updating.
/// On error returns 1 and sets the thread's last status. The override and input capabilities survive keep_state_from.
/// # Safety
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sprig_document_media_resolution(doc: *mut SprigDocument) -> f32 {
    // SAFETY: caller promises doc is null or live.
    unsafe { with(doc, 1.0, |d| Ok(d.doc.media_resolution().value())) }
}
