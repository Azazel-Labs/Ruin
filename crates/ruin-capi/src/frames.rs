//! Owned frame handoff: record on the document owner, apply on the render owner. Recycle frame handles after
//! consumption to reuse their storage. Frames own their commands, image data and fonts; they never borrow the
//! document. Host texture IDs and canvas node IDs still need host-owned resources kept alive through GPU use.
//! A recorder produces an ordered stream; apply every incremental packet, or request a full snapshot to resync.

use crate::document::{
    RUIN_DAMAGE_FULL, RUIN_DAMAGE_NONE, RUIN_DAMAGE_PAINT, RUIN_DAMAGE_SPLICE, RuinDamage, RuinDocument,
};
use crate::ffi::{Fail, Handle, RUIN_ERROR_STATE, RuinStatus, free, guard, handle, put, second, status, with_status};
use crate::render::RuinCore;
use ruin::atomic::AtomicU64;
use ruin::{Damage, FrameDelta, Mirror};
use std::sync::atomic::Ordering;

/// A reusable, owned frame packet. After recording, it may cross threads or be read by several renderers.
/// Recording/freeing requires exclusive access; never overwrite/free it while a consumer is reading it.
/// Applying a frame does not consume it. Free it or return it to the producer after all consumers finish.
pub struct RuinFrame {
    pub(crate) delta: FrameDelta,
    pub(crate) info: RuinFrameInfo,
    poisoned: bool,
}
impl Handle for RuinFrame {
    const NAME: &'static str = "frame";
    fn poisoned(&mut self) -> &mut bool {
        &mut self.poisoned
    }
}

/// Producer state for one ordered frame stream, independent of the document and other recorders. Only one
/// thread may use it at a time; transfer exclusive ownership freely. It holds no document reference.
pub struct RuinFrameRecorder {
    stream: u64,
    sequence: u64,
    document: u64,
    update: u64,
    scale: f32,
    fonts: usize,
    poisoned: bool,
}
impl Handle for RuinFrameRecorder {
    const NAME: &'static str = "frame recorder";
    fn poisoned(&mut self) -> &mut bool {
        &mut self.poisoned
    }
}

/// The packet's identity, target and change type. Zero sequence means an empty, unrecorded handle.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RuinFrameInfo {
    pub stream: u64,
    pub sequence: u64,
    pub document: u64,
    pub update: u64,
    pub width: u32,
    pub height: u32,
    pub scale: f32,
    /// FULL starts/resynchronizes a stream; NONE advances its clock; PAINT/SPLICE update its retained list.
    pub damage: RuinDamage,
}

pub(crate) struct MirrorState {
    pub(crate) mirror: Mirror,
    pub(crate) info: RuinFrameInfo,
}

static NEXT_STREAM: AtomicU64 = AtomicU64::new(1);

/// Make an empty reusable frame packet. Null on failure.
#[unsafe(no_mangle)]
#[cfg_attr(abi, returns(owned))]
pub extern "C" fn ruin_frame_new() -> *mut RuinFrame {
    guard(std::ptr::null_mut(), || {
        Ok(Box::into_raw(Box::new(RuinFrame {
            delta: FrameDelta::new(),
            info: RuinFrameInfo::default(),
            poisoned: false,
        })))
    })
}

/// Free a frame, including its retained commands and resources. Null does nothing.
/// # Safety
/// frame is null or live and exclusive, and is not used after this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_frame_free(frame: *mut RuinFrame) {
    // SAFETY: the caller transfers exclusive ownership of this handle, or null.
    unsafe { free(frame) };
}

/// Make a recorder. Its first packet is full; later packets are incremental when possible. Null on failure.
#[unsafe(no_mangle)]
#[cfg_attr(abi, returns(owned))]
pub extern "C" fn ruin_frame_recorder_new() -> *mut RuinFrameRecorder {
    guard(std::ptr::null_mut(), || {
        Ok(Box::into_raw(Box::new(RuinFrameRecorder {
            stream: NEXT_STREAM.fetch_add(1, Ordering::Relaxed),
            sequence: 0,
            document: 0,
            update: 0,
            scale: 1.0,
            fonts: 0,
            poisoned: false,
        })))
    })
}

/// Free a recorder; already recorded frames stay valid. Null does nothing.
/// # Safety
/// recorder is null or live and exclusive, and is not used after this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_frame_recorder_free(recorder: *mut RuinFrameRecorder) {
    // SAFETY: the caller transfers exclusive ownership of this handle, or null.
    unsafe { free(recorder) };
}

impl RuinFrame {
    pub(crate) fn ready(&self) -> Result<(), Fail> {
        if self.poisoned || self.info.sequence == 0 {
            return Err(Fail::new(
                RUIN_ERROR_STATE,
                "frame is empty or poisoned: record a valid frame first",
            ));
        }
        Ok(())
    }
}

/// Copy packet metadata to out. An unrecorded/poisoned frame reports RUIN_ERROR_STATE.
/// # Safety
/// frame is null or live and not mutated/freed during this call; out is null or writable and non-overlapping.
#[unsafe(no_mangle)]
#[cfg_attr(abi, required(out))]
pub unsafe extern "C" fn ruin_frame_info(frame: *const RuinFrame, out: *mut RuinFrameInfo) -> RuinStatus {
    status(|| {
        // SAFETY: the caller lends an immutable frame and writable, non-overlapping output, or null.
        unsafe {
            let frame = frame.as_ref().ok_or_else(|| Fail::null("frame"))?;
            if out.is_null() {
                return Err(Fail::null("out"));
            }
            frame.ready()?;
            put(out, frame.info);
        }
        Ok(())
    })
}

/// How much of a document [`ruin_document_record_frame`] records.
pub type RuinFrameKind = u32;
/// What changed since the recorder's last frame, or all of it when that can't be told.
pub const RUIN_FRAME_KIND_CHANGES: RuinFrameKind = 0;
/// All of it, as after dropped packets or for a new renderer.
pub const RUIN_FRAME_KIND_FULL: RuinFrameKind = 1;

/// Record the last completed document update into frame, reusing its storage. It owns everything needed by
/// the render core and remains valid after later updates or after freeing doc/recorder. No update is run here.
/// [`RUIN_FRAME_KIND_FULL`] asks for an independent snapshot, suitable after dropped packets or for a new renderer. The first
/// capture, a different document, skipped document updates, or a changed scale also records a full snapshot.
/// Capturing the same update again records a clock-only packet. Each capture advances the stream sequence.
/// Multiple recorders may independently capture a document. A frame is reusable with any recorder.
/// # Safety
/// All handles are null or live and exclusively borrowed for this call; no consumer may still read frame.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_record_frame(
    doc: *mut RuinDocument,
    recorder: *mut RuinFrameRecorder,
    frame: *mut RuinFrame,
    kind: RuinFrameKind,
) -> RuinStatus {
    // SAFETY: all three independently allocated handles are live/exclusive or null. A recording panic poisons
    // the frame; recorder bookkeeping is committed only after recording succeeds.
    unsafe {
        with_status(frame, |f| {
            let r = handle(recorder)?;
            let d = handle(doc)?;
            if d.seq == 0 {
                return Err(Fail::new(RUIN_ERROR_STATE, "document has no frame: update it first"));
            }
            let sequence = r
                .sequence
                .checked_add(1)
                .ok_or_else(|| Fail::range("frame sequence exhausted"))?;
            let full = second(kind, "RuinFrameKind")?
                || r.document != d.id
                || r.scale != d.scale
                || (r.update != d.seq && r.update.checked_add(1) != Some(d.seq));
            let damage = if full {
                &Damage::Full
            } else if r.update == d.seq {
                &Damage::None
            } else {
                d.damage.as_ref().unwrap_or(&Damage::Full)
            };
            let (current, engine) = d
                .doc
                .current_with_engine()
                .ok_or_else(|| Fail::new(RUIN_ERROR_STATE, "document has no current frame"))?;
            let mut fonts = r.fonts;
            let kind = match damage {
                Damage::Splice(edit) => {
                    f.delta
                        .record_splice(&current.display_list, edit, d.scale, engine.glyph_fonts(), &mut fonts);
                    RUIN_DAMAGE_SPLICE
                }
                damage => {
                    let ranges = match damage {
                        Damage::None => Some(&[][..]),
                        Damage::Paint(r) => Some(&r[..]),
                        _ => None,
                    };
                    f.delta
                        .record(&current.display_list, ranges, d.scale, engine.glyph_fonts(), &mut fonts);
                    match damage {
                        Damage::None => RUIN_DAMAGE_NONE,
                        Damage::Paint(_) => RUIN_DAMAGE_PAINT,
                        _ => RUIN_DAMAGE_FULL,
                    }
                }
            };
            f.info = RuinFrameInfo {
                stream: r.stream,
                sequence,
                document: d.id,
                update: d.seq,
                width: d.size.0,
                height: d.size.1,
                scale: d.scale,
                damage: kind,
            };
            r.sequence = sequence;
            r.document = d.id;
            r.update = d.seq;
            r.scale = d.scale;
            r.fonts = fonts;
            Ok(())
        })
    }
}

/// Apply an owned frame on the render owner, without accessing its document. Core writes and passes have
/// their usual borrowed lifetimes; finish copying them before another core mutation. This call invalidates
/// borrowed core arrays. After success, frame may be freed or recycled while the core retains its own data.
/// Incremental packets must follow the last applied stream sequence exactly. Duplicates, older packets and
/// gaps report RUIN_ERROR_STATE without changing the core. A newer full snapshot can skip missing packets;
/// a full snapshot can also switch streams. After ruin_core_update, a full snapshot is required to resume.
/// Resource-budget resets rebuild from the retained mirror even for a clock-only packet.
/// # Safety
/// core is null or live and exclusive; frame is null or live and not mutated/freed during this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_core_apply_frame(core: *mut RuinCore, frame: *const RuinFrame) -> RuinStatus {
    // SAFETY: the caller lends an exclusive core and immutable frame, or null.
    unsafe {
        with_status(core, |c| {
            let f = frame.as_ref().ok_or_else(|| Fail::null("frame"))?;
            f.ready()?;
            c.apply_frame(f)
        })
    }
}
