//! The code editor: a text with line numbers, several cursors and VS Code's keys, colored by VS Code's own grammars
//! and themes.
//!
//! Experimental: only in a library built with the `code-editor` feature, and declared when
//! `RUIN_FEATURE_CODE_EDITOR` is defined before this header is included. Its functions may change in any release.
//!
//! In markup it's `<code-editor language="rust">`, whose text is its value
//! ([`ruin_document_value`](crate::document::ruin_document_value) and
//! [`ruin_document_set_value`](crate::document::ruin_document_set_value)). Immediate mode has [`ruin_ui_code_editor`]. Both know the languages and themes of the
//! VS Code extensions that the document was given: each is a folder with a `package.json` and the files it names.
//!
//! ```c
//! static bool read_file(RuinStr path, RuinString *text, void *data) {
//!     // Opens `path`, which is from the extension's folder, `data`.
//!     char *bytes = my_read((const char *)data, path);
//!     if (!bytes) return false;
//!     ruin_string_set(text, ruin_str(bytes));
//!     free(bytes);
//!     return true;
//! }
//!
//! RuinCodeExtensions *extensions = ruin_code_extensions_new();
//! ruin_code_extensions_add(extensions, ruin_str(package_json), read_file, (void *)"extensions/rust");
//! ruin_document_set_code_extensions(doc, extensions);
//! ruin_code_extensions_free(extensions); // the document keeps what it was given
//!
//! // In a frame:
//! RuinCodeOptions options = {0};
//! options.language = RUIN_STR("rust");
//! ruin_ui_code_editor(ui, RUIN_STR("Source"), source, options);
//! ```

use std::ffi::c_void;
use std::sync::Arc;

use ruin::code::Extensions;
use ruin::components::{CodeOptions, Minimap};

use crate::code_answers::answers;
use crate::code_suggestions::{RuinCodeSuggesting, suggesting};
use crate::document::RuinDocument;
use crate::ffi::{
    Fail, Handle, RUIN_ERROR_FORMAT, RUIN_ERROR_STATE, RuinChange, RuinStatus, RuinStr, free, guard, handle, keep,
    string, utf8, with, with_change, with_status,
};
use crate::immediate::{RuinUi, RuinUiResponse, with_ui};
use crate::strings::RuinString;

/// The languages and themes of VS Code extensions. Make one with [`ruin_code_extensions_new`], add each extension, give it
/// to the documents whose editors use it, and free it with [`ruin_code_extensions_free`].
pub struct RuinCodeExtensions {
    extensions: Arc<Extensions>,
    /// The text it last gave.
    out: String,
    poisoned: bool,
}

impl Handle for RuinCodeExtensions {
    const NAME: &'static str = "set of extensions";

    fn poisoned(&mut self) -> &mut bool {
        &mut self.poisoned
    }
}

/// Reads one of an extension's files: writes it to `text` with `ruin_string_set` and returns true, or returns false when
/// there's no such file. `path` is as the extension has it, from its own folder (`./syntaxes/rust.tmLanguage.json`).
/// Both are valid only until it returns. It can't use the set of extensions that it reads for.
#[cfg_attr(abi, called(during))]
pub type RuinCodeRead = Option<unsafe extern "C" fn(path: RuinStr, text: *mut RuinString, data: *mut c_void) -> bool>;

/// What a code editor edits and how it looks. All zero is plain text in colors that go with the page.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RuinCodeOptions {
    /// The language's id, such as `rust` ([`ruin_code_extensions_language_of`]). Empty for plain text.
    pub language: RuinStr,
    /// The theme's name, such as `Default Dark Modern`. Empty for colors that go with the page.
    pub theme: RuinStr,
    /// The text can be read, selected and copied, but not changed.
    pub read_only: bool,
    /// What it suggests and when. With null that stays as it is: the words in the text and the language's snippets,
    /// unless [`ruin_document_set_code_suggesting`](crate::code_suggestions::ruin_document_set_code_suggesting) said
    /// otherwise.
    #[cfg_attr(abi, optional)]
    pub suggesting: *const RuinCodeSuggesting,
    /// What the host answers about the text, such as where something is defined: `RUIN_CODE_ANSWERS_*` flags. With 0 that
    /// stays as it is: nothing, unless [`ruin_document_set_code_answers`](crate::code_answers::ruin_document_set_code_answers)
    /// said otherwise.
    #[cfg_attr(abi, values(RuinCodeAnswers))]
    pub answers: u32,
    /// There's no minimap beside the text.
    pub no_minimap: bool,
    /// None of the lines that hold what's on screen, such as its function's first line, stay at the top.
    pub no_sticky_scroll: bool,
    /// How many of those can stay there, 20 at most. 0 is as in VS Code, which has 5.
    pub sticky_lines: u32,
}

/// Makes an empty set of extensions. Null when it fails.
#[unsafe(no_mangle)]
#[cfg_attr(abi, returns(owned))]
pub extern "C" fn ruin_code_extensions_new() -> *mut RuinCodeExtensions {
    guard(std::ptr::null_mut(), || {
        Ok(Box::into_raw(Box::new(RuinCodeExtensions {
            extensions: Arc::default(),
            out: String::new(),
            poisoned: false,
        })))
    })
}

/// Frees a set of extensions; null is fine. Documents keep what they were given.
///
/// # Safety
///
/// `extensions` is null or came from [`ruin_code_extensions_new`], and isn't used again.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_code_extensions_free(extensions: *mut RuinCodeExtensions) {
    // SAFETY: the caller promises it's null or live, and not used again.
    unsafe { free(extensions) }
}

/// Adds the languages, grammars and themes of a VS Code extension, whose `package.json` is `package`. `read` is asked
/// for the files that it names, during this call.
///
/// What it can read is added. Files that it can't make it fail with
/// [`RUIN_ERROR_FORMAT`](crate::ffi::RUIN_ERROR_FORMAT), and `ruin_last_error` says which. Add all of them before
/// giving any to a document: after that it fails with [`RUIN_ERROR_STATE`](crate::ffi::RUIN_ERROR_STATE).
///
/// # Safety
///
/// `extensions` is null or live, `package` is readable for its length, and `read` may be called with `data` until this
/// returns.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_code_extensions_add(
    extensions: *mut RuinCodeExtensions,
    package: RuinStr,
    read: RuinCodeRead,
    data: *mut c_void,
) -> RuinStatus {
    // SAFETY: the caller promises a live handle and readable text.
    unsafe {
        with_status(extensions, |e| {
            let package = utf8(package, "package")?;
            let read = read.ok_or_else(|| Fail::null("read"))?;
            let extensions = Arc::get_mut(&mut e.extensions).ok_or_else(|| {
                let why = "a document has these extensions: add each one before giving them to any";
                Fail::new(RUIN_ERROR_STATE, why)
            })?;
            let out = &mut e.out;
            let added = extensions.add(package, |path| {
                let mut text = RuinString::from(String::new());
                // The callback has the path and the string for this call alone, and the caller promises the callback.
                read(keep(out, path), &mut text, data).then_some(text.value)
            });
            added.map_err(|wrong| Fail::new(RUIN_ERROR_FORMAT, wrong.join("\n")))
        })
    }
}

/// The id of the language that a file is in by its name: `rust` for `src/main.rs`. Empty when none of the extensions has
/// one for it. Valid until the next call on the set.
///
/// # Safety
///
/// `extensions` is null or live, and `file_name` is readable for its length.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_code_extensions_language_of(
    extensions: *mut RuinCodeExtensions,
    file_name: RuinStr,
) -> RuinStr {
    // SAFETY: the caller promises a live handle and readable text.
    unsafe {
        with(extensions, RuinStr::EMPTY, |e| {
            let language = e.extensions.of_file(utf8(file_name, "file_name")?);
            Ok(language.map_or(RuinStr::EMPTY, |l| keep(&mut e.out, &l.id)))
        })
    }
}

/// Gives a document's code editors the languages and themes of `extensions`, which it shares: the handle can be freed, or
/// given to other documents. Null takes them away.
///
/// # Safety
///
/// `doc` and `extensions` are each null or live.
#[unsafe(no_mangle)]
#[cfg_attr(abi, optional(extensions))]
pub unsafe extern "C" fn ruin_document_set_code_extensions(
    doc: *mut RuinDocument,
    extensions: *mut RuinCodeExtensions,
) -> RuinChange {
    // SAFETY: the caller promises that both are null or live.
    unsafe {
        with_change(doc, |d| {
            let extensions = if extensions.is_null() {
                Arc::default()
            } else {
                handle(extensions)?.extensions.clone()
            };
            Ok(d.doc.set_code_extensions(extensions))
        })
    }
}

/// A code editor for `text`, bound both ways, with VS Code's keys, several cursors and undo. Read the text after the frame
/// with `ruin_string_get`. Text set elsewhere is a newly opened file to it. Size it with CSS on `.ru-code` (20 lines
/// tall by default).
///
/// # Safety
///
/// `ui` is the current callback's builder. `label` and the options' strings are readable for their lengths, what
/// `suggesting` points to is readable, and `text` is a live, exclusively used string handle. No pointers are retained.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_ui_code_editor(
    ui: *mut RuinUi,
    label: RuinStr,
    text: *mut RuinString,
    options: RuinCodeOptions,
) -> RuinUiResponse {
    // SAFETY: the caller supplies the scoped builder, live string and readable text described above.
    unsafe {
        with_ui(ui, RuinUiResponse::default(), |ui, _error| {
            let text = handle(text)?;
            let suggesting = options.suggesting.as_ref().map(|s| suggesting(s)).transpose()?;
            let shown = CodeOptions::new(utf8(options.language, "options.language")?)
                .theme(utf8(options.theme, "options.theme")?)
                .read_only(options.read_only);
            let shown = CodeOptions {
                suggesting: suggesting.as_ref(),
                answers: (options.answers != 0).then(|| answers(options.answers)).transpose()?,
                minimap: if options.no_minimap {
                    Minimap::Hidden
                } else {
                    Minimap::Shown
                },
                sticky_lines: match options.sticky_lines {
                    _ if options.no_sticky_scroll => Some(0),
                    0 => None,
                    lines => Some(lines),
                },
                ..shown
            };
            Ok(ui.code_editor(string(label)?, &mut text.value, shown).into())
        })
    }
}
