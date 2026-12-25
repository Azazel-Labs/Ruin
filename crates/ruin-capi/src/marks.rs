//! Parts of the page's text: found, highlighted and marked for the page's rules to style, and followed to from a
//! link's fragment.
#![cfg_attr(abi, values(RuinTextMark = RUIN_MARK_*))]

use std::ffi::c_char;

use ruin::Rect;
use ruin::{TextMark, TextPosition, TextRange};

use crate::document::{RuinDocument, RuinNode, RuinRect, handle_of};
use crate::ffi::{Fail, RuinStatus, put, utf8, with, with_status};

/// A stretch of a document's text, from one place to another after it, as a DOM `Range` is: byte `start_at` of the
/// text of `start` (a text node, or an element for all the text in it) to byte `end_at` of that of `end`. It's of the
/// text as the document has it, before white space collapses or `text-transform` applies.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RuinTextRange {
    pub start: RuinNode,
    pub start_at: usize,
    pub end: RuinNode,
    pub end_at: usize,
}

/// What a spelling checker found: `::spelling-error`, a wavy red underline unless the page says otherwise.
pub const RUIN_MARK_MISSPELLED: u32 = 0;
/// What a grammar checker found: `::grammar-error`, a wavy green underline unless the page says otherwise.
pub const RUIN_MARK_UNGRAMMATICAL: u32 = 1;
/// What a link leads to: `::target-text`. `ruin_document_follow_fragment` sets it too.
pub const RUIN_MARK_TARGET: u32 = 2;

impl RuinTextRange {
    fn of(r: &TextRange) -> RuinTextRange {
        RuinTextRange {
            start: handle_of(r.start.node),
            start_at: r.start.at,
            end: handle_of(r.end.node),
            end_at: r.end.at,
        }
    }

    fn read(&self, d: &RuinDocument) -> Result<TextRange, Fail> {
        let position = |node, at| {
            Ok(TextPosition {
                node: d.node(node)?,
                at,
            })
        };
        Ok(TextRange {
            start: position(self.start, self.start_at)?,
            end: position(self.end, self.end_at)?,
        })
    }
}

/// The `count` ranges at `ranges`.
///
/// # Safety
///
/// `ranges` is null or points to `count` readable ranges.
unsafe fn read(d: &RuinDocument, ranges: *const RuinTextRange, count: usize) -> Result<Vec<TextRange>, Fail> {
    if ranges.is_null() {
        return if count == 0 {
            Ok(Vec::new())
        } else {
            Err(Fail::null("ranges"))
        };
    }
    // SAFETY: the caller promises `count` readable ranges.
    let ranges = unsafe { std::slice::from_raw_parts(ranges, count) };
    ranges.iter().map(|r| r.read(d)).collect()
}

/// `r`, from CSS pixels, in target pixels.
fn drawn(r: Rect, scale: f32) -> RuinRect {
    RuinRect {
        x: r.x * scale,
        y: r.y * scale,
        width: r.w * scale,
        height: r.h * scale,
    }
}

/// Finds `text` on the page as last updated, in order, for `ruin_document_highlight` to show: in any case, its white
/// space matching any, across inline elements but not from one block to the next. Text that isn't laid out, is hidden
/// or is generated isn't found. Writes up to `cap` of them to `out`, and how many there are to `count`: ask with a
/// null `out` first to know, or again with more room.
///
/// # Safety
///
/// `doc` is null or a live document; `text` points to `len` readable bytes; `out` is null or has room for `cap`;
/// `count` is null or writable.
#[unsafe(no_mangle)]
#[cfg_attr(abi, count(out = cap), total(out = count))]
pub unsafe extern "C" fn ruin_document_find_text(
    doc: *mut RuinDocument,
    text: *const c_char,
    len: usize,
    out: *mut RuinTextRange,
    cap: usize,
    count: *mut usize,
) -> RuinStatus {
    // SAFETY: the caller promises `doc` is null or live, the string readable, and `out` and `count` null or writable
    // for as many as they say.
    unsafe {
        with_status(doc, |d| {
            let found = d.doc.find_text(utf8(text, len, "text")?);
            if !out.is_null() {
                for (i, r) in found.iter().take(cap).enumerate() {
                    *out.add(i) = RuinTextRange::of(r);
                }
            }
            put(count, found.len());
            Ok(())
        })
    }
}

/// Highlights `ranges` (`count` of them) of the page's text as its rules for `::highlight(name)` say, in place of what
/// was highlighted under that name; null with 0 takes the highlight away. One of a higher `priority` is drawn over
/// those of a lower where they overlap, and of two alike the one first set later: 0 will do. Nothing is laid out
/// again. Returns whether it changed.
///
/// # Safety
///
/// `doc` is null or a live document; `name` points to `name_len` readable bytes; `ranges` is null or points to `count`
/// readable ranges.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_highlight(
    doc: *mut RuinDocument,
    name: *const c_char,
    name_len: usize,
    priority: i32,
    ranges: *const RuinTextRange,
    count: usize,
) -> bool {
    // SAFETY: the caller promises `doc` is null or live, and the string and ranges readable.
    unsafe {
        with(doc, false, |d| {
            let name = utf8(name, name_len, "name")?;
            let ranges = read(d, ranges, count)?;
            Ok(d.doc.highlight_over(name, priority, ranges))
        })
    }
}

/// Marks `ranges` (`count` of them) of the page's text as what a spelling or grammar checker found or a link leads to
/// (`mark`: [`RUIN_MARK_MISSPELLED`] and the rest), in place of what was marked so; null with 0 takes the marks away.
/// Returns whether it changed.
///
/// # Safety
///
/// `doc` is null or a live document; `ranges` is null or points to `count` readable ranges.
#[unsafe(no_mangle)]
#[cfg_attr(abi, values(mark = RuinTextMark))]
pub unsafe extern "C" fn ruin_document_mark_text(
    doc: *mut RuinDocument,
    mark: u32,
    ranges: *const RuinTextRange,
    count: usize,
) -> bool {
    // SAFETY: the caller promises `doc` is null or live, and the ranges readable.
    unsafe {
        with(doc, false, |d| {
            let mark = match mark {
                RUIN_MARK_MISSPELLED => TextMark::Misspelled,
                RUIN_MARK_UNGRAMMATICAL => TextMark::Ungrammatical,
                RUIN_MARK_TARGET => TextMark::Target,
                _ => return Err(Fail::range(format!("{mark} isn't a mark"))),
            };
            let ranges = read(d, ranges, count)?;
            Ok(d.doc.mark_text(mark, ranges))
        })
    }
}

/// Goes where a link's `fragment` leads (what's after the address's `#`), once the page is updated: makes the element
/// it names the page's `:target`, or marks the text it quotes (`:~:text=start,end`) for `::target-text`, and scrolls
/// the containers it's in to show it. Writes where that is to `out`, in target pixels, for a host that scrolls the page
/// to show it too. Returns false when it leads nowhere: a host goes to the top of the page for an empty one, or `top`.
/// The target and marks of a fragment followed before are gone either way.
///
/// # Safety
///
/// `doc` is null or a live document; `fragment` points to `len` readable bytes; `out` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_follow_fragment(
    doc: *mut RuinDocument,
    fragment: *const c_char,
    len: usize,
    out: *mut RuinRect,
) -> bool {
    // SAFETY: the caller promises `doc` is null or live, the string readable, and `out` null or writable.
    unsafe {
        with(doc, false, |d| {
            let Some(r) = d.doc.follow_fragment(utf8(fragment, len, "fragment")?) else {
                return Ok(false);
            };
            put(out, drawn(r, d.scale));
            Ok(true)
        })
    }
}

/// Scrolls the containers `range` is in to show its first line, such as the next of what `ruin_document_find_text`
/// found. Writes where that is to `out`, in target pixels, for a host that scrolls the page to show it too. Returns
/// false when it isn't drawn, or `range` is null.
///
/// # Safety
///
/// `doc` is null or a live document; `range` is null or readable; `out` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_scroll_text_into_view(
    doc: *mut RuinDocument,
    range: *const RuinTextRange,
    out: *mut RuinRect,
) -> bool {
    // SAFETY: the caller promises `doc` is null or live, `range` null or readable, and `out` null or writable.
    unsafe {
        with(doc, false, |d| {
            let range = range.as_ref().ok_or_else(|| Fail::null("range"))?.read(d)?;
            let Some(r) = d.doc.scroll_text_into_view(&range) else {
                return Ok(false);
            };
            put(out, drawn(r, d.scale));
            Ok(true)
        })
    }
}
