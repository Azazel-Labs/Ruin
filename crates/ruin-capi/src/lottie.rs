//! Lottie animations: loading one a page's `lottie` elements play, and playing each element on its own: pausing,
//! seeking, speed, and stretches of frames or the file's markers.
//!
//! Every element plays by the document's clock ([`ruin_document_set_time`](crate::document::ruin_document_set_time)).
//! The play functions fail with `RUIN_ERROR_STATE` for a node that plays no loaded animation.

use ruin::Change;

use ruin::NodeId;

use crate::document::{RuinDocument, RuinNode};
use crate::ffi::{
    Fail, RUIN_ERROR_FORMAT, RUIN_ERROR_STATE, RuinChange, RuinStatus, RuinStr, utf8, with, with_change, with_status,
};

/// Loads (or replaces) the Lottie animation that `lottie` elements whose `src` is `src` play, from its JSON. What
/// the file uses that Ruin doesn't draw becomes diagnostics. Fails with `RUIN_ERROR_FORMAT` when it isn't a
/// Lottie file.
///
/// # Safety
///
/// `doc` is null or a live document; `src` and `json` are readable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_load_animation(
    doc: *mut RuinDocument,
    src: RuinStr,
    json: RuinStr,
) -> RuinStatus {
    // SAFETY: the caller promises `doc` is null or live, and the strings readable.
    unsafe {
        with_status(doc, |d| {
            let src = utf8(src, "src")?;
            let json = utf8(json, "json")?;
            d.doc
                .load_animation(src, json)
                .map_err(|e| Fail::new(RUIN_ERROR_FORMAT, format!("{src}: {e}")))
        })
    }
}

/// The failure for a `node` that plays no loaded animation.
fn not_playing(node: RuinNode) -> Fail {
    Fail::new(RUIN_ERROR_STATE, format!("{node:#x} plays no loaded animation"))
}

/// Runs `f` on the document and `node`, failing when `node` plays no loaded animation (`f` returns false).
///
/// # Safety
///
/// `doc` is null or a live document.
unsafe fn play(
    doc: *mut RuinDocument,
    node: RuinNode,
    f: impl FnOnce(&mut ruin::Document, NodeId) -> bool,
) -> RuinStatus {
    // SAFETY: passed on from the caller.
    unsafe {
        with_status(doc, |d| {
            let n = d.node(node)?;
            match f(&mut d.doc, n) {
                true => Ok(()),
                false => Err(not_playing(node)),
            }
        })
    }
}

/// Plays `node`'s animation on from the frame it shows, or from the start of what it plays when it has finished.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
#[cfg_attr(abi, element(method))]
pub unsafe extern "C" fn ruin_document_lottie_play(doc: *mut RuinDocument, node: RuinNode) -> RuinStatus {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe { play(doc, node, |d, n| d.play_lottie(n)) }
}

/// Pauses `node`'s animation on the frame it shows.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
#[cfg_attr(abi, element(method))]
pub unsafe extern "C" fn ruin_document_lottie_pause(doc: *mut RuinDocument, node: RuinNode) -> RuinStatus {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe { play(doc, node, |d, n| d.pause_lottie(n)) }
}

/// Shows frame `frame` (in the file's frames) of `node`'s animation, playing on from it unless paused.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
#[cfg_attr(abi, element(method))]
pub unsafe extern "C" fn ruin_document_lottie_seek(doc: *mut RuinDocument, node: RuinNode, frame: f32) -> RuinStatus {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe { play(doc, node, |d, n| d.seek_lottie(n, frame)) }
}

/// Plays `node`'s animation `speed` times as fast as its file says, from the frame it shows: 0 holds it, and a
/// negative speed plays it backwards.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
#[cfg_attr(abi, element(method = set_lottie_speed))]
pub unsafe extern "C" fn ruin_document_lottie_set_speed(
    doc: *mut RuinDocument,
    node: RuinNode,
    speed: f64,
) -> RuinChange {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with_change(doc, |d| {
            let n = d.node(node)?;
            let set = d.doc.set_lottie_speed(n, speed).result();
            Ok(Change::when(set.map_err(|_| not_playing(node))?))
        })
    }
}

/// Plays frames `from` up to `to` (in the file's frames) of `node`'s animation, from the first (the last, playing
/// backwards), looping or holding the last as the element says.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
#[cfg_attr(abi, element(method))]
pub unsafe extern "C" fn ruin_document_lottie_play_segment(
    doc: *mut RuinDocument,
    node: RuinNode,
    from: f32,
    to: f32,
) -> RuinStatus {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe { play(doc, node, |d, n| d.play_lottie_segment(n, Some([from, to]))) }
}

/// Plays `node`'s whole animation again, from its start, after a segment or marker.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
#[cfg_attr(abi, element(method))]
pub unsafe extern "C" fn ruin_document_lottie_play_all(doc: *mut RuinDocument, node: RuinNode) -> RuinStatus {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe { play(doc, node, |d, n| d.play_lottie_segment(n, None)) }
}

/// Plays the stretch of `node`'s animation its marker `name` marks, as [`ruin_document_lottie_play_segment`]
/// does. Fails with `RUIN_ERROR_STATE` too when the animation has no such marker.
///
/// # Safety
///
/// `doc` is null or a live document; `name` is readable.
#[unsafe(no_mangle)]
#[cfg_attr(abi, element(method))]
pub unsafe extern "C" fn ruin_document_lottie_play_marker(
    doc: *mut RuinDocument,
    node: RuinNode,
    name: RuinStr,
) -> RuinStatus {
    // SAFETY: the caller promises `doc` is null or live, and `name` readable.
    unsafe {
        with_status(doc, |d| {
            let name = utf8(name, "name")?;
            let n = d.node(node)?;
            match d.doc.play_lottie_marker(n, name) {
                true => Ok(()),
                false => Err(Fail::new(
                    RUIN_ERROR_STATE,
                    format!("{node:#x} plays no loaded animation with a marker `{name}`"),
                )),
            }
        })
    }
}

/// The frame `node`'s animation shows (in the file's frames), or NaN when it plays none.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
#[cfg_attr(abi, fails(NAN), element(get))]
pub unsafe extern "C" fn ruin_document_lottie_frame(doc: *mut RuinDocument, node: RuinNode) -> f32 {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with(doc, f32::NAN, |d| {
            let n = d.node(node)?;
            Ok(d.doc.lottie_playback(n).map_or(f32::NAN, |(_, frame)| frame))
        })
    }
}
