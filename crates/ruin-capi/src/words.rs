//! The words Ruin puts on a page itself ("Copy", "Close", "Search"), in the player's language: go through the lines of
//! [`ruin_document_words`] once the page is open, and when the language changes, and give each with
//! [`ruin_document_set_word`]. [`ruin_document_set_language`] says which language that is.

use ruin::Document;

use crate::document::RuinDocument;
use crate::ffi::{Fail, RuinChange, RuinStr, utf8, with_change};

/// Says `to` in place of `word`, one of [`ruin_document_words`], wherever Ruin puts it on this page by itself: the "Close"
/// of a dock's tab, the "Paste" of the menu over selected text, the "Done" of the on-screen keyboard, and what a screen
/// reader or a narrator says of a control. What's on the page already changes with it. `{1}` and `{2}` in a word are where a
/// number or a name goes. Fails with `RUIN_ERROR_RANGE` for a word that isn't one of them.
///
/// # Safety
///
/// `doc` is live, and `word` and `to` are readable for their lengths.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_set_word(doc: *mut RuinDocument, word: RuinStr, to: RuinStr) -> RuinChange {
    // SAFETY: the caller promises it's null or live, and that the strings are readable for their lengths.
    unsafe {
        with_change(doc, |d| {
            let (word, to) = (utf8(word, "word")?, utf8(to, "to")?);
            match d.doc.set_word(word, to) {
                ruin::Change::Failed(_) => Err(Fail::range(format!("Ruin has no word {word:?}"))),
                change => Ok(change),
            }
        })
    }
}

/// Says that the page is in `language` now, whatever its markup says: `de`, `pt-BR` or `zh-Hant`, or with an underscore for
/// the hyphen. `:lang()`, quotation marks, line breaks, the shapes of letters and the voice a screen reader picks go by it, and
/// a page in a language that reads from the right, such as Arabic or Hebrew, is laid out from the right. An empty text gives
/// the page back what it says itself. Call it with the language of the words you give the page.
///
/// It sets `lang` and `dir` on the `html` element, or on every outermost element of a page without one: call it again when
/// you add another. A part of the page with a `lang` or `dir` of its own keeps it. `RUIN_ERROR_RANGE` for what isn't a
/// language's name.
///
/// # Safety
///
/// `doc` is live, and `language` is readable for its length.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_set_language(
    doc: *mut RuinDocument,
    language: *const c_char,
    language_len: usize,
) -> RuinStatus {
    // SAFETY: the caller promises it's null or live, and that the string is readable for its length.
    unsafe {
        with_status(doc, |d| {
            let language = utf8(language, language_len, "language")?;
            match d.doc.set_language(language) {
                ruin::Change::Failed(_) => Err(Fail::range(format!("{language:?} isn't the name of a language"))),
                _ => Ok(()),
            }
        })
    }
}

/// Every word that Ruin says itself, in English, a line each: which is also what [`ruin_document_set_word`] calls it by.
/// Valid for as long as the library is loaded.
#[unsafe(no_mangle)]
#[cfg_attr(abi, fails(never), returns(forever))]
pub extern "C" fn ruin_document_words() -> RuinStr {
    static WORDS: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| {
        let mut out = Document::words().collect::<Vec<_>>().join("\n");
        out.push('\0');
        out
    });
    RuinStr::of_terminated(&WORDS)
}
