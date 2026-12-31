//! Fonts and typing: font faces added from memory, an input method's composition, the field the user types into
//! (for a system keyboard or a console's text prompt), and the mouse pointer to show.

use ruin::text::TextFields;
use ruin::{FaceInfo, Input, Response, Submit};

use crate::document::{FAILED, RuinDocument, RuinRect, RuinResponse, handle_of};
use crate::ffi::{
    Fail, RUIN_ERROR_FORMAT, RUIN_NUL, RuinChange, RuinStatus, RuinStr, keep, put, second, utf8, with, with_change,
    with_status,
};
use crate::input_hints::RuinInputHints;

/// Which text is drawn from its letters' distance fields rather than from masks, and how fine the fields are
/// ([`ruin_document_set_text_fields`]). A mask is a letter's picture at one size; a field is one for every size and place,
/// also turned and zoomed, which takes more memory and longer to make.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RuinTextFields {
    /// The size from which text is drawn from fields, in device pixels to the em: 48 unless it's set. 0 draws all text
    /// from them, and infinity none but text in perspective, which is always drawn from them.
    pub from: f32,
    /// The size from which text that's scaled or turned is, by a transform or by a transition of one while it runs, as big
    /// as that makes it: 20 unless it's set.
    pub zoomed_from: f32,
    /// How many texels of a field an em is, from 16 to 256: 64 unless it's set. A letter with strokes thinner than a
    /// texel gets twice as many.
    pub em: f32,
}

/// Says which text is drawn from its letters' distance fields, for every renderer that draws the page, on the GPU or not.
/// The next update draws all of the page again when this changes. Fails with
/// [`RUIN_ERROR_RANGE`](crate::ffi::RUIN_ERROR_RANGE), changing nothing, for a size less than 0 or fields finer or coarser
/// than there are. To change one of them, start from [`ruin_document_text_fields`].
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_set_text_fields(doc: *mut RuinDocument, fields: RuinTextFields) -> RuinChange {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with_change(doc, |d| {
            let RuinTextFields { from, zoomed_from, em } = fields;
            let change = d.doc.set_text_fields(TextFields { from, zoomed_from, em });
            if change.failed() {
                return Err(Fail::range(
                    "text's fields are from 0 pixels, and 16 to 256 texels an em",
                ));
            }
            Ok(change)
        })
    }
}

/// Which text is drawn from distance fields ([`ruin_document_set_text_fields`]); zeros for a null or unusable document.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
#[cfg_attr(abi, fails("zeros"))]
pub unsafe extern "C" fn ruin_document_text_fields(doc: *mut RuinDocument) -> RuinTextFields {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with(doc, RuinTextFields::default(), |d| {
            let TextFields { from, zoomed_from, em } = d.doc.text_fields();
            Ok(RuinTextFields { from, zoomed_from, em })
        })
    }
}

/// Loads the font file the page's `@font-face` rules name as `src`, from its `len` bytes (TrueType, OpenType or
/// WOFF2, copied): the faces of the rules it's the first readable file of draw their families' text from the next
/// update. Fails with [`RUIN_ERROR_FORMAT`] when the bytes aren't a font.
///
/// # Safety
///
/// `doc` is null or a live document; `src` is readable; `bytes` points to `len` readable bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_load_font(
    doc: *mut RuinDocument,
    src: RuinStr,
    bytes: *const u8,
    len: usize,
) -> RuinStatus {
    // SAFETY: the caller promises `doc` is null or live, and `src` and `bytes` readable.
    unsafe {
        with_status(doc, |d| {
            let src = utf8(src, "src")?;
            if bytes.is_null() {
                return Err(Fail::null("bytes"));
            }
            let bytes = std::slice::from_raw_parts(bytes, len);
            d.doc
                .load_font(src, bytes)
                .map_err(|e| Fail::new(RUIN_ERROR_FORMAT, format!("{src}: {e}")))
        })
    }
}

/// How a font face stands.
pub type RuinFontStyle = u32;
/// Upright.
pub const RUIN_FONT_STYLE_NORMAL: RuinFontStyle = 0;
/// Italic, for `font-style: italic`.
pub const RUIN_FONT_STYLE_ITALIC: RuinFontStyle = 1;

/// Adds a font face, `data_len` bytes of a TrueType, OpenType or WOFF2 file (copied), for `font-family: <family>`. A
/// static face has weight `weight` (400 is normal, 700 bold); a variable face with a `wght` axis gives its range
/// as `weight` to `max_weight`, and a static one gives 0 for `max_weight`. `style` says whether it's the family's italic. Fails with [`RUIN_ERROR_FORMAT`]
/// when the data isn't a font.
///
/// # Safety
///
/// `doc` is null or a live document; `family` is readable; `data` points to `data_len` readable bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_add_font(
    doc: *mut RuinDocument,
    family: RuinStr,
    data: *const u8,
    data_len: usize,
    weight: u16,
    max_weight: u16,
    style: RuinFontStyle,
) -> RuinStatus {
    // SAFETY: the caller promises `doc` is null or live, and the string and data readable.
    unsafe {
        with_status(doc, |d| {
            let family = utf8(family, "family")?;
            if data.is_null() {
                return Err(Fail::null("data"));
            }
            let data = std::slice::from_raw_parts(data, data_len).to_vec();
            let info = FaceInfo {
                weight,
                italic: second(style, "RuinFontStyle")?,
                variable_weight: (max_weight != 0).then_some((weight, max_weight)),
            };
            if !d.doc.add_font(family, data, info) {
                return Err(Fail::new(
                    RUIN_ERROR_FORMAT,
                    format!("the data for {family:?} isn't a font"),
                ));
            }
            Ok(())
        })
    }
}

/// Whether font families are also looked for among the fonts installed on the machine, with the platform's
/// fallback fonts for characters the chosen font lacks. Off by default, so every machine draws a page the same.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_set_system_fonts(doc: *mut RuinDocument, on: bool) -> RuinChange {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe { with_change(doc, |d| Ok(d.doc.set_system_fonts(on))) }
}

/// An input method's composition: `text` shown in the field the user is editing, at the caret, not yet typed.
/// Its selected part is bytes `cursor_start` to `cursor_end` of `text`; [`RUIN_NUL`] for `cursor_start` puts the
/// caret at its end. Each replaces the last; empty `text` takes it back, and `ruin_document_text` commits it.
///
/// # Safety
///
/// `doc` is null or a live document; `text` is readable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_compose(
    doc: *mut RuinDocument,
    text: RuinStr,
    cursor_start: usize,
    cursor_end: usize,
) -> RuinResponse {
    // SAFETY: the caller promises `doc` is null or live, and the string readable.
    unsafe {
        with(doc, FAILED, |d| {
            let text = utf8(text, "text")?;
            let cursor = (cursor_start != RUIN_NUL).then_some((cursor_start, cursor_end));
            Ok(d.send(Input::Compose { text, cursor }))
        })
    }
}

/// The field the user types into on the host's keyboard: see [`ruin_document_text_input`].
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RuinTextInput {
    /// The `input` element: `ruin_document_value` has what's in it.
    pub field: crate::document::RuinNode,
    /// Its border box in target pixels, where its scroll containers have it: what a system keyboard keeps clear
    /// of.
    pub rect: RuinRect,
    /// The user's caret in target pixels, as the last update drew it: where an input method's candidates go.
    pub caret: RuinRect,
    /// What keyboard it wants: the mode, the Enter key, capitalizing and correcting, and whether it's a
    /// password.
    pub hints: RuinInputHints,
}

const _: () = assert!(size_of::<RuinTextInput>() == 56);

/// Writes the field the document's user is typing into on the host's keyboard to `out`; false when they aren't
/// editing one (or type on Ruin's on-screen keyboard). While it's true, a host shows its system keyboard of the
/// kind its hints say (or a console's text prompt; none for
/// [`RUIN_INPUT_MODE_NONE`](crate::input_hints::RUIN_INPUT_MODE_NONE)), and turns its input
/// method on unless it's secret. A field of the open inspector's has `field` [`RUIN_NO_NODE`](crate::document::RUIN_NO_NODE).
///
/// # Safety
///
/// `doc` is null or a live document; `out` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_text_input(doc: *mut RuinDocument, out: *mut RuinTextInput) -> bool {
    // SAFETY: the caller promises `doc` is null or live, and `out` null or writable.
    unsafe {
        with(doc, false, |d| {
            let typed = d.doc.text_input(d.user);
            let field = typed.map_or(crate::document::RUIN_NO_NODE, |t| handle_of(t.field));
            #[cfg(feature = "inspector")]
            let (mut typed, mut field) = (typed, field);
            #[cfg(feature = "inspector")]
            if d.user == ruin::User::FIRST
                && let Some(panel) = d.inspector.as_mut().and_then(|i| i.typed_in())
            {
                typed = panel.text_input(d.user);
                field = crate::document::RUIN_NO_NODE; // A node of the panel's document isn't one of this.
            }
            let Some(t) = typed else {
                return Ok(false);
            };
            let s = d.scale;
            let rect = |r: ruin::Rect| RuinRect {
                x: r.x * s,
                y: r.y * s,
                width: r.w * s,
                height: r.h * s,
            };
            put(
                out,
                RuinTextInput {
                    field,
                    rect: rect(t.rect),
                    caret: rect(t.caret),
                    hints: t.hints.into(),
                },
            );
            Ok(true)
        })
    }
}

/// Whether text that's put in a field submits it too, as Enter would.
pub type RuinSubmit = u32;
/// It only fills the field.
pub const RUIN_SUBMIT_NO: RuinSubmit = 0;
/// It submits it as well.
pub const RUIN_SUBMIT_YES: RuinSubmit = 1;

/// Puts `value` in the field the document's user is editing, all of it, as a system's text prompt returns it;
/// `submit` says whether to submit it then, as Enter would.
///
/// # Safety
///
/// `doc` is null or a live document; `value` is readable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_commit_text(
    doc: *mut RuinDocument,
    value: RuinStr,
    submit: RuinSubmit,
) -> RuinResponse {
    // SAFETY: the caller promises `doc` is null or live, and the string readable.
    unsafe {
        with(doc, FAILED, |d| {
            let value = utf8(value, "value")?;
            let submit = Submit::when(second(submit, "RuinSubmit")?);
            #[cfg(feature = "inspector")]
            if d.user == ruin::User::FIRST
                && let Some(panel) = d.inspector.as_mut().and_then(|i| i.typed_in())
            {
                panel.commit_text(d.user, value, submit);
                return Ok(RuinResponse {
                    taken: true,
                    ..RuinResponse::default()
                });
            }
            let outcome = d.doc.commit_text(d.user, value, submit);
            Ok(d.response(Response::key(outcome)))
        })
    }
}

/// The mouse pointer to show for the document's user, as CSS names it (`default`, `pointer`, `text`, ...): the
/// `cursor` of the element under their pointer, with `auto` worked out. Valid until the next call on the
/// document.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_cursor(doc: *mut RuinDocument) -> RuinStr {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with(doc, RuinStr::EMPTY, |d| {
            #[cfg(feature = "inspector")]
            if d.user == ruin::User::FIRST
                && let Some(cursor) = d.inspector.as_ref().and_then(|i| i.cursor())
            {
                return Ok(keep(&mut d.out, cursor));
            }
            let RuinDocument { doc, out, user, .. } = d;
            Ok(keep(out, doc.cursor(*user)))
        })
    }
}
