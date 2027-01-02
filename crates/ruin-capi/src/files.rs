//! A page's files from memory: the component templates, style sheets, animations, images and fonts it names, for a
//! game that keeps its files in an archive of its own. Ruin opens no file for a document made by
//! [`ruin_document_from_html`](crate::document::ruin_document_from_html): it's given them, or draws without them.
//!
//! ```c
//! RuinStr name;
//! for (uint32_t kind; (kind = ruin_document_wanted_file(doc, &name)) != RUIN_FILE_NONE;) {
//!     Bytes b = my_archive_read(name.ptr);
//!     if (b.data) ruin_document_load_file(doc, kind, name, b.data, b.len);
//!     else ruin_document_file_failed(doc, kind, name, RUIN_STR("not in the archive"));
//! }
//! ```

#![cfg_attr(abi, values(RuinFileKind = RUIN_FILE_*))]

use std::collections::HashSet;

use ruin::document::data_address;

use crate::document::{RuinDocument, byte_slice};
use crate::ffi::{Fail, RUIN_ERROR_FORMAT, RuinStatus, RuinStr, keep, utf8, with, with_status};

/// No file: the page has been given, or refused, every file it names.
pub const RUIN_FILE_NONE: u32 = 0;
/// A style sheet, which a `link` names.
pub const RUIN_FILE_STYLESHEET: u32 = 1;
/// A Lottie animation, which a `lottie` element's `src` names.
pub const RUIN_FILE_ANIMATION: u32 = 2;
/// An image, which an `img`'s `src`, a `url()` in the styles or a loaded animation names.
pub const RUIN_FILE_IMAGE: u32 = 3;
/// A font, which an `@font-face` rule's `src` names.
pub const RUIN_FILE_FONT: u32 = 4;
/// Named templates from a `link` with `rel="components"`, supplied before binding.
pub const RUIN_FILE_COMPONENTS: u32 = 5;

/// The images and animations that the host said it can't have, so that they aren't asked for again: the document
/// goes on naming them.
#[derive(Default)]
pub(crate) struct Refused(HashSet<(u32, String)>);

impl Refused {
    /// The first of `names`, files of `kind`, that wasn't refused.
    fn first(&self, kind: u32, names: Vec<String>) -> Option<(u32, String)> {
        let mut files = names.into_iter().map(|name| (kind, name));
        files.find(|file| !self.0.contains(file))
    }
}

/// The next file the page names that it hasn't been given yet, one of the `RUIN_FILE_*`: its name goes to `out`, as the
/// page writes it, and is valid until the next call on the document, which may be the one that hands the file over
/// ([`ruin_document_load_file`]) or says that there is none ([`ruin_document_file_failed`]). Each file is named until
/// one of those is called for it, components and style sheets first, as they can name more files. [`RUIN_FILE_NONE`] when no
/// file is left. A file written into the page, in a `data:` address, isn't named: Ruin reads it itself. A change to the page
/// can make it name others: ask again after one that adds markup.
///
/// # Safety
///
/// `doc` is null or a live document; `out` is null or writable.
#[unsafe(no_mangle)]
#[cfg_attr(abi, required(out), values(returns = RuinFileKind))]
pub unsafe extern "C" fn ruin_document_wanted_file(doc: *mut RuinDocument, out: *mut RuinStr) -> u32 {
    // SAFETY: the caller promises `doc` is null or live, and `out` null or writable.
    unsafe {
        with(doc, RUIN_FILE_NONE, |d| {
            let out = out.as_mut().ok_or_else(|| Fail::null("out"))?;
            let (kind, name) = next(d).unwrap_or_default();
            *out = keep(&mut d.out, &name);
            Ok(kind)
        })
    }
}

/// The next file that `d` wants from its host. One written into the page, in a `data:` address, is read here instead.
fn next(d: &mut RuinDocument) -> Option<(u32, String)> {
    loop {
        let (page, refused) = (&d.doc, &d.refused);
        let (kind, name) = refused
            .first(RUIN_FILE_COMPONENTS, page.wanted_components())
            .or_else(|| refused.first(RUIN_FILE_STYLESHEET, page.wanted_stylesheets()))
            .or_else(|| refused.first(RUIN_FILE_ANIMATION, page.wanted_animations()))
            .or_else(|| refused.first(RUIN_FILE_IMAGE, page.wanted_images()))
            .or_else(|| refused.first(RUIN_FILE_FONT, page.wanted_fonts()))?;
        let Some(bytes) = data_address(&name) else {
            return Some((kind, name));
        };
        if let Err(why) = bytes.and_then(|bytes| load(d, kind, &name, &bytes)) {
            refuse(d, kind, name, &why);
        }
    }
}

/// Loads the file that the page of `d` names as `name`, of a `kind` there is.
fn load(d: &mut RuinDocument, kind: u32, name: &str, bytes: &[u8]) -> Result<(), String> {
    let text = || std::str::from_utf8(bytes).map_err(|_| "it isn't UTF-8".to_owned());
    match kind {
        RUIN_FILE_COMPONENTS => text().map(|html| d.doc.load_components(name, html)),
        RUIN_FILE_STYLESHEET => text().map(|css| d.doc.load_stylesheet(name, css)),
        RUIN_FILE_ANIMATION => text().and_then(|json| d.doc.load_animation(name, json)),
        RUIN_FILE_IMAGE => d.doc.load_image(name, bytes).map_err(|e| e.to_string()),
        _ => d.doc.load_font(name, bytes),
    }
}

/// Gives the page the file that it names as `name`, of `kind` (one of the `RUIN_FILE_*`), from its `len` bytes, which are
/// copied or decoded before this returns: components, a style sheet or an animation as UTF-8, an image or a font in a format that
/// [`ruin_document_load_image`](crate::document::ruin_document_load_image) or
/// [`ruin_document_load_font`](crate::text::ruin_document_load_font) reads. Fails with
/// [`RUIN_ERROR_FORMAT`] when the bytes aren't that, which also counts as
/// [`ruin_document_file_failed`], and with [`RUIN_ERROR_RANGE`](crate::ffi::RUIN_ERROR_RANGE) for a kind there isn't.
///
/// # Safety
///
/// `doc` is null or a live document; `name` is readable; `bytes` points to `len` readable bytes.
#[unsafe(no_mangle)]
#[cfg_attr(abi, values(kind = RuinFileKind))]
pub unsafe extern "C" fn ruin_document_load_file(
    doc: *mut RuinDocument,
    kind: u32,
    name: RuinStr,
    bytes: *const u8,
    len: usize,
) -> RuinStatus {
    // SAFETY: the caller promises `doc` is null or live, and `name` and `bytes` readable.
    unsafe {
        with_status(doc, |d| {
            // Copied, as it may be the document's own string.
            let name = utf8(name, "name")?.to_owned();
            let bytes = byte_slice(bytes, len, "bytes")?;
            if !(RUIN_FILE_STYLESHEET..=RUIN_FILE_COMPONENTS).contains(&kind) {
                return Err(unknown(kind));
            }
            load(d, kind, &name, bytes).map_err(|why| {
                let message = format!("{name}: {why}");
                refuse(d, kind, name, &why);
                Fail::new(RUIN_ERROR_FORMAT, message)
            })
        })
    }
}

/// Says that the page can't have the file that it names as `name`, of `kind` (one of the `RUIN_FILE_*`), and `why`, for
/// people to read: the page's diagnostics have it as an error
/// ([`ruin_document_diagnostics`](crate::document::ruin_document_diagnostics)), `missing-stylesheet`,
/// `missing-components`, `missing-animation`, `missing-image` or `missing-font`, and it's drawn without the file. For a font, the next file of
/// its rule is wanted instead, and the error comes once none is left. A file that turns up after all can still be
/// loaded, but for a style sheet, which [`ruin_document_set_stylesheet`](crate::document::ruin_document_set_stylesheet)
/// adds. Fails with [`RUIN_ERROR_RANGE`](crate::ffi::RUIN_ERROR_RANGE) for a kind there isn't.
///
/// # Safety
///
/// `doc` is null or a live document; `name` and `why` are readable.
#[unsafe(no_mangle)]
#[cfg_attr(abi, values(kind = RuinFileKind))]
pub unsafe extern "C" fn ruin_document_file_failed(
    doc: *mut RuinDocument,
    kind: u32,
    name: RuinStr,
    why: RuinStr,
) -> RuinStatus {
    // SAFETY: the caller promises `doc` is null or live, and the strings readable.
    unsafe {
        with_status(doc, |d| {
            // Copied, as it may be the document's own string.
            let name = utf8(name, "name")?.to_owned();
            let why = utf8(why, "why")?;
            if !(RUIN_FILE_STYLESHEET..=RUIN_FILE_COMPONENTS).contains(&kind) {
                return Err(unknown(kind));
            }
            refuse(d, kind, name, why);
            Ok(())
        })
    }
}

fn unknown(kind: u32) -> Fail {
    Fail::range(format!("{kind} isn't a kind of file"))
}

/// Notes that the page can't have its file `name`, once.
fn refuse(d: &mut RuinDocument, kind: u32, name: String, why: &str) {
    match kind {
        RUIN_FILE_COMPONENTS => d.doc.components_failed(&name, why),
        RUIN_FILE_STYLESHEET => d.doc.stylesheet_failed(&name, why),
        RUIN_FILE_FONT => d.doc.font_failed(&name, why.to_owned()),
        _ => {
            let file = (kind, name);
            if !d.refused.0.contains(&file) {
                match kind {
                    RUIN_FILE_ANIMATION => d.doc.animation_failed(&file.1, why),
                    _ => d.doc.image_failed(&file.1, why),
                }
                d.refused.0.insert(file);
            }
        }
    }
}
