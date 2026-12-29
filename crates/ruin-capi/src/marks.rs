//! Parts of the page's text: found, highlighted and marked for the page's rules to style, and followed to from a
//! link's fragment.

use ruin::{Rect, TextMark, TextPosition, TextRange};

use crate::document::{RuinDocument, RuinNode, RuinRect, handle_of};
use crate::ffi::{Fail, RuinChange, RuinStatus, RuinStr, keep, put, slice, utf8, with, with_change, with_status};

/// A stretch of a document's text, from one place to another after it, as a DOM `Range` is. It's of the text as the
/// document has it, before white space collapses or `text-transform` applies, and keeps its places in its nodes as their
/// text changes. One whose end comes before its start is of nothing.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RuinTextRange {
    /// Where it starts: a text node, or an element for all the text in it.
    pub start: RuinNode,
    /// How far into that text, in UTF-8 bytes from its start. Past its end, or inside a character, is no place in it.
    pub start_at: usize,
    /// Where it ends, in the same way.
    pub end: RuinNode,
    pub end_at: usize,
}

/// What text is marked as: [`RUIN_TEXT_MARK_SPELLING_ERROR`] and the rest.
pub type RuinTextMark = u32;

/// What a spelling checker found: `::spelling-error`, a wavy red line under it unless the page says otherwise.
pub const RUIN_TEXT_MARK_SPELLING_ERROR: RuinTextMark = 0;
/// What a grammar checker found: `::grammar-error`, a wavy green line under it unless the page says otherwise.
pub const RUIN_TEXT_MARK_GRAMMAR_ERROR: RuinTextMark = 1;
/// What a link leads to: `::target-text`. [`ruin_document_follow_fragment`] sets it too.
pub const RUIN_TEXT_MARK_TARGET: RuinTextMark = 2;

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
        let position = |node, at| -> Result<_, Fail> {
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

/// The range at `range`.
///
/// # Safety
///
/// `range` is null or points to a readable range.
unsafe fn one(d: &RuinDocument, range: *const RuinTextRange) -> Result<TextRange, Fail> {
    // SAFETY: the caller promises `range` is null or readable; `as_ref` turns null into `None`.
    unsafe { range.as_ref() }.ok_or_else(|| Fail::null("range"))?.read(d)
}

/// The `count` ranges at `ranges`, which may be those the document handed out: they're copied before it changes.
///
/// # Safety
///
/// `ranges` is null or points to `count` readable ranges.
unsafe fn all(d: &RuinDocument, ranges: *const RuinTextRange, count: usize) -> Result<Vec<TextRange>, Fail> {
    // SAFETY: the caller promises `count` readable ranges, and nothing writes them before this returns.
    unsafe { slice(ranges, count) }?.iter().map(|r| r.read(d)).collect()
}

/// `r`, in CSS pixels, in target pixels.
fn drawn(r: Rect, scale: f32) -> RuinRect {
    RuinRect {
        x: r.x * scale,
        y: r.y * scale,
        width: r.w * scale,
        height: r.h * scale,
    }
}

/// Writes whether something was found and, only when it was, where it is.
///
/// # Safety
///
/// `out` and `out_found` are null or writable.
unsafe fn found(r: Option<Rect>, scale: f32, out: *mut RuinRect, out_found: *mut bool) {
    // SAFETY: the caller promises both are null or writable.
    unsafe {
        put(out_found, r.is_some());
        if let Some(r) = r {
            put(out, drawn(r, scale));
        }
    }
}

/// Finds `text` on the page as last updated, for [`ruin_document_set_highlight`] to show: every place that says it, in
/// order, with how many there are at `count`. It's found in any case, its white space matching any, across inline
/// elements but not from one block to the next. Text that isn't laid out, is hidden or is generated isn't found. The
/// ranges are valid until the next call of this function on `doc`, or until it's freed. Null on a failure.
///
/// # Safety
///
/// `doc` is null or a live document; `text` is readable; `count` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_find_text(
    doc: *mut RuinDocument,
    text: RuinStr,
    count: *mut usize,
) -> *const RuinTextRange {
    // SAFETY: the caller promises `doc` is null or live, `text` readable, and `count` null or writable.
    unsafe {
        put(count, 0);
        with(doc, std::ptr::null(), |d| {
            let found = d.doc.find_text(utf8(text, "text")?);
            d.found.clear();
            d.found.extend(found.iter().map(RuinTextRange::of));
            put(count, d.found.len());
            Ok(d.found.as_ptr())
        })
    }
}

/// Highlights `ranges` (`count` of them) of the page's text as its rules for `::highlight(name)` say, in place of what
/// was highlighted under that name; null with 0 takes the highlight away. Nothing is laid out again. Where highlights
/// overlap, see [`ruin_document_set_highlight_priority`]. Fails, leaving the highlight as it was, when the name is empty,
/// or a range starts or ends in a node that's gone, past the end of its text or inside a character.
///
/// # Safety
///
/// `doc` is null or a live document; `name` is readable; `ranges` is null or points to `count` readable ranges.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_set_highlight(
    doc: *mut RuinDocument,
    name: RuinStr,
    ranges: *const RuinTextRange,
    count: usize,
) -> RuinChange {
    // SAFETY: the caller promises `doc` is null or live, and the name and ranges readable.
    unsafe {
        with_change(doc, |d| {
            let ranges = all(d, ranges, count)?;
            Ok(d.doc.set_highlight(utf8(name, "name")?, &ranges))
        })
    }
}

/// Puts highlight `name` over those of a lower priority where they overlap, and under those of a higher one: 0 unless it's
/// set, and of two alike the one highlighted later is on top. It's kept while the highlight has no text, so it may be set
/// before [`ruin_document_set_highlight`]. Fails when the name is empty.
///
/// # Safety
///
/// `doc` is null or a live document; `name` is readable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_set_highlight_priority(
    doc: *mut RuinDocument,
    name: RuinStr,
    priority: i32,
) -> RuinChange {
    // SAFETY: the caller promises `doc` is null or live, and the name readable.
    unsafe { with_change(doc, |d| Ok(d.doc.set_highlight_priority(utf8(name, "name")?, priority))) }
}

/// Marks `ranges` (`count` of them) of the page's text as what a spelling or grammar checker found or a link leads to, in
/// place of what was marked so; null with 0 takes the marks away. Fails, leaving the marks as they were, when a range
/// starts or ends in a node that's gone, past the end of its text or inside a character.
///
/// # Safety
///
/// `doc` is null or a live document; `ranges` is null or points to `count` readable ranges.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_set_text_marks(
    doc: *mut RuinDocument,
    mark: RuinTextMark,
    ranges: *const RuinTextRange,
    count: usize,
) -> RuinChange {
    // SAFETY: the caller promises `doc` is null or live, and the ranges readable.
    unsafe {
        with_change(doc, |d| {
            let mark = match mark {
                RUIN_TEXT_MARK_SPELLING_ERROR => TextMark::SpellingError,
                RUIN_TEXT_MARK_GRAMMAR_ERROR => TextMark::GrammarError,
                RUIN_TEXT_MARK_TARGET => TextMark::Target,
                _ => return Err(Fail::range(format!("{mark} isn't a RuinTextMark"))),
            };
            let ranges = all(d, ranges, count)?;
            Ok(d.doc.set_text_marks(mark, &ranges))
        })
    }
}

/// Where `range` is on the page as last updated, in target pixels: a rectangle for each line it's on, with how many there
/// are at `count`, none when it isn't laid out. They're valid until the next call of this function on `doc`, or until it's
/// freed. Null on a failure.
///
/// # Safety
///
/// `doc` is null or a live document; `range` is null or readable; `count` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_text_rects(
    doc: *mut RuinDocument,
    range: *const RuinTextRange,
    count: *mut usize,
) -> *const RuinRect {
    // SAFETY: the caller promises `doc` is null or live, `range` null or readable, and `count` null or writable.
    unsafe {
        put(count, 0);
        with(doc, std::ptr::null(), |d| {
            let rects = d.doc.text_rects(&one(d, range)?);
            let scale = d.scale;
            d.text_rects.clear();
            d.text_rects.extend(rects.into_iter().map(|r| drawn(r, scale)));
            put(count, d.text_rects.len());
            Ok(d.text_rects.as_ptr())
        })
    }
}

/// The text of `range` as the page last updated shows it: its white space collapsed, each block's on a line of its own.
/// Empty when it isn't laid out, and on a failure. Valid until the next call on `doc`.
///
/// # Safety
///
/// `doc` is null or a live document; `range` is null or readable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_range_text(doc: *mut RuinDocument, range: *const RuinTextRange) -> RuinStr {
    // SAFETY: the caller promises `doc` is null or live, and `range` null or readable.
    unsafe {
        with(doc, RuinStr::EMPTY, |d| {
            let text = d.doc.range_text(&one(d, range)?);
            Ok(keep(&mut d.out, &text))
        })
    }
}

/// Scrolls the containers `range` is in to show its first line, such as the next of what [`ruin_document_find_text`]
/// found. Writes whether it's laid out to `out_found` and, only when it is, where that line is to `out`, in target pixels,
/// for a host that scrolls the page to show it too.
///
/// # Safety
///
/// `doc` is null or a live document; `range` is null or readable; `out` and `out_found` are null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_scroll_text_into_view(
    doc: *mut RuinDocument,
    range: *const RuinTextRange,
    out: *mut RuinRect,
    out_found: *mut bool,
) -> RuinStatus {
    // SAFETY: the caller promises `doc` is null or live, `range` null or readable, and the others null or writable.
    unsafe {
        put(out_found, false);
        with_status(doc, |d| {
            let range = one(d, range)?;
            found(d.doc.scroll_text_into_view(&range), d.scale, out, out_found);
            Ok(())
        })
    }
}

/// Goes where a link's `fragment` leads (what's after the address's `#`), once the page is updated: makes the element
/// it names the page's `:target`, or marks the text it quotes (`:~:text=start,end`) for `::target-text`, and scrolls the
/// containers it's in to show it. Writes whether it leads anywhere to `out_found` and, only when it does, where that is to
/// `out`, in target pixels, for a host that scrolls the page to show it too; a host goes to the top of the page for an
/// empty one, or `top`. The target and marks of a fragment followed before are gone either way.
///
/// # Safety
///
/// `doc` is null or a live document; `fragment` is readable; `out` and `out_found` are null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_follow_fragment(
    doc: *mut RuinDocument,
    fragment: RuinStr,
    out: *mut RuinRect,
    out_found: *mut bool,
) -> RuinStatus {
    // SAFETY: the caller promises `doc` is null or live, `fragment` readable, and the others null or writable.
    unsafe {
        put(out_found, false);
        with_status(doc, |d| {
            let fragment = utf8(fragment, "fragment")?;
            found(d.doc.follow_fragment(fragment), d.scale, out, out_found);
            Ok(())
        })
    }
}
